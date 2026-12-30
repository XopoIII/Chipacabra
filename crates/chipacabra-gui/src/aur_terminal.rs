//! Embedded PTY terminal sessions for interactive AUR helper updates.
//!
//! The helper runs as the regular user inside a pseudoterminal. Output is
//! streamed to the webview and never persisted by the backend.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use chipacabra_app::aur as aur_app;
use chipacabra_core::aur::{AurHelper, AurOutcomeKind, AurSession, SessionExit};
use chipacabra_core::cancel::CancelToken;
use chipacabra_core::model::{AppUpdate, update_key};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::Serialize;
use tauri::{AppHandle, Manager as _, State};

use crate::AppState;
use crate::aur_terminal_gate::{self, OutputGate, TerminalCompletion};
use crate::operations::OperationHandle;

/// Active pseudoterminal handles for one running helper session.
struct ActiveTerminal {
    /// Master side used for window-size changes.
    master: Box<dyn MasterPty + Send>,
    /// Writer used to forward keyboard input to the helper.
    writer: Box<dyn Write + Send>,
    /// Independent process killer used on cancel or close.
    killer: Box<dyn ChildKiller + Send + Sync>,
    /// Cancellation token observed by the waiter thread.
    cancel: CancelToken,
    /// Output gate buffering events until the webview attaches listeners.
    gate: OutputGate,
}

impl std::fmt::Debug for ActiveTerminal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ActiveTerminal")
            .finish_non_exhaustive()
    }
}

/// Managed state holding the single active AUR terminal session, if any.
#[derive(Debug, Clone, Default)]
pub(crate) struct AurTerminalState {
    inner: Arc<Mutex<Option<ActiveTerminal>>>,
    last_gate: Arc<Mutex<Option<OutputGate>>>,
}

/// Installed and selected AUR helpers shown in the GUI picker.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AurHelpersView {
    /// Installed helper ids in deterministic order.
    pub(crate) installed: Vec<String>,
    /// Saved helper id, when set and valid.
    pub(crate) saved: Option<String>,
    /// Helper that would be used for a check or a single-helper action.
    pub(crate) selected: Option<String>,
}

/// Details returned when an AUR helper terminal session starts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AurSessionStart {
    /// Operation id the webview can pass to `cancel_operation`.
    pub(crate) operation_id: String,
    /// Helper program running the session.
    pub(crate) helper: String,
    /// Human-readable command preview.
    pub(crate) display: String,
    /// Package names requested by the session.
    pub(crate) packages: Vec<String>,
    /// Whether this is the explicit "update all AUR" action.
    pub(crate) all: bool,
}

/// Lists installed AUR helpers and the currently saved selection.
#[tauri::command]
pub(crate) fn aur_helpers() -> AurHelpersView {
    let installed: Vec<AurHelper> = aur_app::installed_helpers();
    let saved = chipacabra_core::gui_settings::load()
        .aur_helper
        .filter(|raw| AurHelper::parse(raw).is_some());
    let selected = chipacabra_core::aur::select_for_check(saved.as_deref())
        .map(|selection| selection.helper.id().to_owned());
    AurHelpersView {
        installed: installed
            .iter()
            .map(|helper| helper.id().to_owned())
            .collect(),
        saved,
        selected,
    }
}

/// Saves the preferred AUR helper in machine-local settings.
///
/// # Errors
/// Returns a message for an unknown helper id or an unwritable settings file.
#[tauri::command]
pub(crate) fn aur_set_helper(helper: String) -> Result<(), String> {
    let parsed = AurHelper::parse(&helper)
        .ok_or_else(|| format!("unknown AUR helper {helper:?} (supported: paru, yay, pikaur)"))?;
    aur_app::save_helper_preference(parsed)
}

/// Selects the updates and opens a PTY session for the chosen AUR helper.
///
/// # Errors
/// Returns a message when no updates match, several helpers are installed
/// without a choice, another session is running, or the helper cannot start.
#[tauri::command]
#[expect(
    clippy::too_many_arguments,
    reason = "Tauri commands receive explicit parameters and managed state"
)]
pub(crate) async fn aur_session_start(
    profile_path: Option<String>,
    keys: Vec<String>,
    all: bool,
    helper: Option<String>,
    cols: u16,
    rows: u16,
    app: AppHandle,
    state: State<'_, AppState>,
    terminal: State<'_, AurTerminalState>,
) -> Result<AurSessionStart, String> {
    let _ = profile_path;
    if cfg!(not(target_os = "linux")) {
        return Err("AUR updates are only available on Arch Linux hosts".to_owned());
    }
    aur_app::ensure_not_root().map_err(|error| error.to_string())?;
    let updates = select_session_updates(&state, &keys, all)?;
    let selection = aur_app::select_helper(helper.as_deref()).map_err(|error| error.to_string())?;
    let session = if all {
        aur_app::all_session(&selection)
    } else {
        aur_app::selected_session(&selection, &updates).map_err(|error| error.to_string())?
    };
    let claims = crate::operations::update_claims(&updates);
    let label = format!("AUR update via {}", session.program());
    let operation = state
        .operations
        .begin("install", &label, claims, Some(&app))?;
    let operation_id = operation.id().to_owned();
    let token = operation.token();
    spawn_terminal(
        &session, &updates, &app, &terminal, token, operation, cols, rows,
    )?;
    Ok(AurSessionStart {
        operation_id,
        helper: session.program().to_owned(),
        display: session.display.clone(),
        packages: updates
            .iter()
            .map(|update| update.package.clone())
            .collect(),
        all,
    })
}

/// Forwards keyboard input from the webview terminal to the running helper.
///
/// # Errors
/// Returns a message when the terminal state is poisoned or the write fails.
#[tauri::command]
pub(crate) fn aur_terminal_write(
    data: String,
    terminal: State<'_, AurTerminalState>,
) -> Result<(), String> {
    let mut guard = terminal
        .inner
        .lock()
        .map_err(|_| "AUR terminal state is poisoned".to_owned())?;
    if let Some(active) = guard.as_mut() {
        active
            .writer
            .write_all(data.as_bytes())
            .map_err(|error| format!("terminal write failed: {error}"))?;
        active
            .writer
            .flush()
            .map_err(|error| format!("terminal flush failed: {error}"))?;
    }
    Ok(())
}

/// Updates the pseudoterminal window size.
///
/// # Errors
/// Returns a message when the terminal state is poisoned or resize fails.
#[tauri::command]
pub(crate) fn aur_terminal_resize(
    cols: u16,
    rows: u16,
    terminal: State<'_, AurTerminalState>,
) -> Result<(), String> {
    let guard = terminal
        .inner
        .lock()
        .map_err(|_| "AUR terminal state is poisoned".to_owned())?;
    if let Some(active) = guard.as_ref() {
        active
            .master
            .resize(pty_size(cols, rows))
            .map_err(|error| format!("terminal resize failed: {error}"))?;
    }
    Ok(())
}

/// Flushes buffered PTY output and completion events once the webview attaches.
#[tauri::command]
pub(crate) fn aur_terminal_attach(app: AppHandle, terminal: State<'_, AurTerminalState>) {
    let gate = terminal
        .inner
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(|active| active.gate.clone()))
        .or_else(|| {
            terminal
                .last_gate
                .lock()
                .ok()
                .and_then(|mut guard| guard.take())
        });
    if let Some(gate) = gate {
        gate.attach(&app);
    }
}

/// Cancels the running helper session and closes its pseudoterminal.
#[tauri::command]
pub(crate) fn aur_terminal_close(terminal: State<'_, AurTerminalState>) {
    stop_terminal(&terminal);
}

/// Stops the active AUR terminal session, if any.
fn stop_terminal(terminal: &AurTerminalState) {
    if let Ok(mut guard) = terminal.inner.lock()
        && let Some(active) = guard.as_mut()
    {
        active.cancel.request();
        let _ = active.killer.kill();
    }
}

/// Kills any active AUR helper child before the GUI process exits.
pub(crate) fn shutdown(app: &AppHandle) {
    if let Some(terminal) = app.try_state::<AurTerminalState>() {
        stop_terminal(&terminal);
    }
}

/// Selects AUR updates for a session, rejecting stale or non-AUR keys.
fn select_session_updates(
    state: &State<'_, AppState>,
    keys: &[String],
    all: bool,
) -> Result<Vec<AppUpdate>, String> {
    let cached = state
        .updates
        .lock()
        .map_err(|_| "update cache is poisoned".to_owned())?;
    let updates: Vec<AppUpdate> = if all {
        cached
            .iter()
            .filter(|update| update.provider == chipacabra_core::aur::PROVIDER_ID)
            .filter(|update| !update.is_pending_reboot())
            .cloned()
            .collect()
    } else {
        let selected: Vec<AppUpdate> = cached
            .iter()
            .filter(|update| keys.contains(&update_key(update)))
            .cloned()
            .collect();
        if selected.len() != keys.len() {
            return Err("some selected updates are no longer available; run a check again".into());
        }
        if selected
            .iter()
            .any(|update| update.provider != chipacabra_core::aur::PROVIDER_ID)
        {
            return Err(
                "AUR session only accepts AUR updates; run repository updates first".into(),
            );
        }
        selected
    };
    if updates.is_empty() {
        return Err("no outdated AUR packages selected".to_owned());
    }
    Ok(updates)
}

/// Clamps a terminal size to a usable minimum.
fn pty_size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.max(5),
        cols: cols.max(20),
        pixel_width: 0,
        pixel_height: 0,
    }
}

/// Opens the PTY, spawns the helper and starts reader and waiter threads.
#[expect(
    clippy::too_many_arguments,
    reason = "PTY setup keeps the session, operation guard and terminal size together"
)]
fn spawn_terminal(
    session: &AurSession,
    requested: &[AppUpdate],
    app: &AppHandle,
    terminal: &State<'_, AurTerminalState>,
    token: CancelToken,
    operation: OperationHandle,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    let mut guard = terminal
        .inner
        .lock()
        .map_err(|_| "AUR terminal state is poisoned".to_owned())?;
    if guard.is_some() {
        return Err("another AUR helper session is already running".to_owned());
    }
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(pty_size(cols, rows))
        .map_err(|error| format!("cannot open terminal: {error}"))?;
    let mut command = CommandBuilder::new(session.program());
    command.args(&session.args);
    aur_terminal_gate::apply_host_env(&mut command);
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    if let Some(home) = std::env::var_os("HOME") {
        command.cwd(home);
    }
    let mut child = pair
        .slave
        .spawn_command(command)
        .map_err(|error| format!("cannot start {}: {error}", session.program()))?;
    drop(pair.slave);
    let reader = pair
        .master
        .try_clone_reader()
        .map_err(|error| format!("cannot read from terminal: {error}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|error| format!("cannot write to terminal: {error}"))?;
    let killer = child.clone_killer();
    let gate = OutputGate::default();
    if let Ok(mut last) = terminal.last_gate.lock() {
        *last = Some(gate.clone());
    }
    *guard = Some(ActiveTerminal {
        master: pair.master,
        writer,
        killer,
        cancel: token.clone(),
        gate: gate.clone(),
    });
    drop(guard);

    let reader_app = app.clone();
    let reader_gate = gate.clone();
    thread::spawn(move || stream_output(reader_app, reader, reader_gate));

    let waiter_app = app.clone();
    let waiter_token = token;
    let waiter_inner = terminal.inner.clone();
    let waiter_gate = gate;
    let session_owned = session.clone();
    let requested_owned = requested.to_vec();
    thread::spawn(move || {
        let exit = wait_for_exit(&mut *child, &waiter_token);
        if let Ok(mut guard) = waiter_inner.lock() {
            let _ = guard.take();
        }
        let result =
            aur_app::run_session(&session_owned, &requested_owned, move |_session| Ok(exit));
        match result {
            Ok(summary) => {
                emit_outcome_results(&waiter_app, &summary);
                waiter_gate.finish(&waiter_app, TerminalCompletion::Finished(summary));
            }
            Err(error) => {
                waiter_gate.finish(&waiter_app, TerminalCompletion::Failed(error.to_string()));
            }
        }
        drop(operation);
    });
    Ok(())
}

/// Streams pseudoterminal output bytes to the webview without storing them.
fn stream_output(app: AppHandle, mut reader: Box<dyn Read + Send>, gate: OutputGate) {
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => gate.push_output(&app, buffer[..count].to_vec()),
        }
    }
}

/// Waits for the helper process, killing it when cancellation is requested.
fn wait_for_exit(
    child: &mut (dyn portable_pty::Child + Send + Sync),
    token: &CancelToken,
) -> SessionExit {
    let mut cancelled = false;
    loop {
        if token.is_requested() {
            let _ = child.kill();
            cancelled = true;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                return if cancelled {
                    SessionExit::cancelled()
                } else if status.success() {
                    SessionExit::success()
                } else {
                    SessionExit::failed()
                };
            }
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(_) => return SessionExit::failed(),
        }
    }
}

/// Emits per-package install results so the webview updates cached rows.
fn emit_outcome_results(app: &AppHandle, summary: &aur_app::AurSessionSummary) {
    for outcome in &summary.outcomes {
        let (ok, error) = match outcome.kind {
            AurOutcomeKind::Updated => (true, None),
            AurOutcomeKind::Failed => (
                false,
                Some("AUR helper session did not update the package".to_owned()),
            ),
            AurOutcomeKind::Pending | AurOutcomeKind::Cancelled => continue,
        };
        let result = crate::install::InstallResult {
            package: outcome.package.clone(),
            name: outcome.name.clone(),
            key: format!("aur:{}", outcome.package),
            ok,
            error,
            blockers: Vec::new(),
            elapsed_ms: 0,
        };
        crate::install::emit_install_result(app, result);
    }
}

#[cfg(test)]
mod tests {
    use super::{AurHelpersView, pty_size};

    #[test]
    fn clamps_terminal_size_and_serializes_helper_view() {
        let size = pty_size(5, 1);
        assert_eq!(size.cols, 20);
        assert_eq!(size.rows, 5);
        let view = AurHelpersView {
            installed: vec!["paru".to_owned()],
            saved: None,
            selected: Some("paru".to_owned()),
        };
        let json = serde_json::to_value(view).expect("view serializes");
        assert_eq!(json["installed"][0], "paru");
        assert_eq!(json["selected"], "paru");
    }

    #[test]
    fn formats_display_command_for_reference() {
        let session = chipacabra_core::aur::AurSession::all(chipacabra_core::aur::AurHelper::Paru);
        assert_eq!(
            chipacabra_core::aur::format_command("paru", &session.args),
            "paru -Sua"
        );
    }
}
