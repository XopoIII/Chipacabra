//! Interactive terminal UI built on ratatui.

mod app;
mod format;
mod i18n;
mod model;
mod sort;
mod theme;
mod ui;
mod worker;

use std::io::stdout;
use std::time::Duration;

use anyhow::Result;
use chipacabra_core::aur::{AurOutcomeKind, AurSession, SessionExit};
use chipacabra_core::config::Profile;
use chipacabra_core::providers::ProviderError;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind,
};
use ratatui::crossterm::execute;
use ratatui::widgets::TableState;

use app::App;
use model::{AurHandoff, HitMap};

/// How often the event loop wakes up to poll worker events and redraw.
const FRAME_INTERVAL: Duration = Duration::from_millis(100);

/// Runs the interactive UI until the user quits.
///
/// # Errors
/// Returns an error when the terminal cannot be initialized or drawing fails.
pub(super) fn run(
    profile_path: &std::path::Path,
    profile: Profile,
    sync_error: Option<String>,
) -> Result<()> {
    let mut terminal = ratatui::try_init()?;
    let mut app = App::new(profile, profile_path.to_path_buf());
    app.hydrate_from_cache();
    if let Some(error) = sync_error {
        app.set_sync_error(error);
    }
    if app.mouse_enabled()
        && let Err(error) = execute!(stdout(), EnableMouseCapture)
    {
        app.set_mouse_error(Some(error.to_string()));
    }
    let result = event_loop(&mut terminal, &mut app);
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    if result.is_ok() && app.should_restart() {
        return restart_into_new_binary();
    }
    if let Some(path) = app.log_path() {
        println!("log: {}", path.display());
    }
    result
}

/// Re-launches the updated `cpc` executable with the original arguments.
fn restart_into_new_binary() -> Result<()> {
    let exe = std::env::current_exe()?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut command = std::process::Command::new(&exe);
    command.args(&args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        let error = command.exec();
        Err(anyhow::anyhow!(
            "failed to restart {}: {error}",
            exe.display()
        ))
    }
    #[cfg(not(unix))]
    {
        let status = command.status()?;
        if !status.success() {
            std::process::exit(status.code().unwrap_or(1));
        }
        Ok(())
    }
}

/// Draws frames, reads keyboard/mouse events and drains background events.
fn event_loop(terminal: &mut DefaultTerminal, app: &mut App) -> Result<()> {
    let mut table_states: [TableState; 6] = std::array::from_fn(|_| TableState::default());
    let mut hits = HitMap::default();
    app.start_check();
    loop {
        if app.take_needs_terminal_clear() {
            let _ = terminal.clear();
        }
        let sec_idx = app.section().number().saturating_sub(1).min(5);
        let visible = app.visible_count();
        table_states[sec_idx]
            .select((visible > 0).then_some(app.cursor().min(visible.saturating_sub(1))));
        let mut draw_bounds = ui::DrawBounds::default();
        terminal.draw(|frame| {
            draw_bounds = ui::draw(frame, app, &mut table_states[sec_idx], &mut hits);
        })?;
        app.hit_map = hits.clone();
        app.apply_draw_bounds(draw_bounds);
        app.tick();
        if event::poll(FRAME_INTERVAL)? {
            loop {
                handle_terminal_event(app)?;
                if !event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }
        if let Some(enabled) = app.take_mouse_change() {
            let capture = if enabled {
                execute!(stdout(), EnableMouseCapture)
            } else {
                execute!(stdout(), DisableMouseCapture)
            };
            match capture {
                Ok(()) => app.set_mouse_error(None),
                Err(error) => app.set_mouse_error(Some(error.to_string())),
            }
        }
        app.drain_events();
        if let Some(handoff) = app.take_aur_handoff() {
            run_aur_handoff(terminal, app, handoff)?;
        }
        if app.should_quit() {
            break;
        }
    }
    Ok(())
}

/// Suspends the TUI, runs one interactive AUR helper session in the real
/// terminal, then restores the TUI and applies the post-session summary.
fn run_aur_handoff(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    handoff: AurHandoff,
) -> Result<()> {
    use std::io::Write as _;
    let mouse = app.mouse_enabled();
    if mouse {
        let _ = execute!(stdout(), DisableMouseCapture);
    }
    ratatui::restore();
    println!("\nChipacabra: running {}", handoff.session.display);
    println!(
        "AUR packages are user-submitted build scripts run as your user. Review PKGBUILD changes in the helper; Chipacabra does not verify them.\n"
    );
    let _ = stdout().flush();
    let result = chipacabra_app::aur::run_session(
        &handoff.session,
        &handoff.requested,
        run_helper_in_terminal,
    );
    match &result {
        Ok(summary) => {
            for outcome in &summary.outcomes {
                let from = outcome.from.as_deref().unwrap_or("unknown");
                match outcome.kind {
                    AurOutcomeKind::Updated => {
                        println!("updated: {} ({from} -> {})", outcome.package, outcome.to);
                    }
                    AurOutcomeKind::Pending => println!("still pending: {}", outcome.package),
                    AurOutcomeKind::Failed => println!("failed: {}", outcome.package),
                    AurOutcomeKind::Cancelled => println!("cancelled: {}", outcome.package),
                }
            }
        }
        Err(error) => eprintln!("AUR session failed: {error}"),
    }
    println!("\nPress Enter to return to Chipacabra...");
    let _ = stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    *terminal = ratatui::try_init()?;
    let _ = terminal.clear();
    if mouse {
        let _ = execute!(stdout(), EnableMouseCapture);
    }
    match result {
        Ok(summary) => app.finish_aur_summary(summary),
        Err(error) => app.finish_aur_error(&error.to_string()),
    }
    Ok(())
}

/// Runs the chosen helper attached to the real terminal.
fn run_helper_in_terminal(session: &AurSession) -> Result<SessionExit, ProviderError> {
    let status = std::process::Command::new(session.program())
        .args(&session.args)
        .status()
        .map_err(|error| ProviderError::Unavailable(format!("{}: {error}", session.program())))?;
    if status.success() {
        Ok(SessionExit::success())
    } else {
        Ok(SessionExit::failed())
    }
}

/// Leaves the alternate screen to ask for administrator authorisation, then restores the UI.
pub(super) fn authorize_privileged(mouse_enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if chipacabra_core::linux_privilege::sudo_cached() {
            return Ok(());
        }
        if mouse_enabled {
            let _ = execute!(stdout(), DisableMouseCapture);
        }
        ratatui::restore();
        let result =
            chipacabra_core::linux_privilege::authorize().map_err(|error| error.to_string());
        let _ = ratatui::try_init();
        if mouse_enabled {
            let _ = execute!(stdout(), EnableMouseCapture);
        }
        result
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = mouse_enabled;
        Ok(())
    }
}

/// Elevates selected updates when any of them needs administrator rights.
pub(super) fn authorize_updates(
    updates: &[chipacabra_core::model::AppUpdate],
    mouse_enabled: bool,
) -> Result<(), String> {
    authorize_when(
        updates
            .iter()
            .any(|update| matches!(update.provider.as_str(), "linux" | "snap")),
        mouse_enabled,
    )
}

/// Elevates before cleaning Linux package leftovers.
pub(super) fn authorize_leftovers(
    items: &[chipacabra_app::cleanup::LeftoverChoice],
    mouse_enabled: bool,
) -> Result<(), String> {
    authorize_when(
        items.iter().any(|item| item.id.starts_with("linux:")),
        mouse_enabled,
    )
}

/// Elevates before running Linux maintenance actions.
pub(super) fn authorize_maintenance(
    actions: &[(String, String)],
    mouse_enabled: bool,
) -> Result<(), String> {
    authorize_when(
        actions.iter().any(|(provider, _)| provider == "linux"),
        mouse_enabled,
    )
}

/// Leaves the alternate screen when `required` selects a privileged operation.
pub(super) fn authorize_when(required: bool, mouse_enabled: bool) -> Result<(), String> {
    if required {
        authorize_privileged(mouse_enabled)
    } else {
        Ok(())
    }
}

/// Reads one terminal event and dispatches keyboard or mouse input.
fn handle_terminal_event(app: &mut App) -> Result<()> {
    match event::read()? {
        Event::Key(key) if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) => {
            app.on_key(key);
        }
        Event::Mouse(mouse) => {
            app.on_mouse(mouse);
        }
        _ => {}
    }
    Ok(())
}
