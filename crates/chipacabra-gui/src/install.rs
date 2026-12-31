//! Installing selected updates with progress events and history recording.

use std::time::Instant;

use chipacabra_core::config::Profile;
use chipacabra_core::journal::ActiveBatch;
use chipacabra_core::model::AppUpdate;
use chipacabra_core::oplog::OperationLog;
use chipacabra_core::ops;
use chipacabra_core::progress::{ProgressEvent, ProgressSink};
use chipacabra_core::providers::ProviderError;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::{AppState, load_profile, resolve_profile, update_key};

use outcome::error_allows_blockers;

#[cfg(target_os = "macos")]
mod appstore;
mod elevation;
mod outcome;

pub(crate) use outcome::{
    append_install_history, emit_install_result, record_install_result, result_for,
};

/// Prefix returned when the user declines the single UAC prompt.
pub(crate) const ELEVATION_CANCELLED: &str = "elevation cancelled";

/// Progress event emitted before each installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallProgress {
    /// Index of the item being installed.
    pub(crate) done: usize,
    /// Total number of selected items.
    pub(crate) total: usize,
    /// Display name of the item.
    pub(crate) name: String,
    /// Package id of the item.
    pub(crate) package: String,
    /// Unique update key including scope.
    pub(crate) key: String,
}

/// Intra-item progress event (download, verification or installation phase).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallStageEvent {
    /// Index of the item being installed.
    pub(crate) done: usize,
    /// Total number of selected items.
    pub(crate) total: usize,
    /// Display name of the item.
    pub(crate) name: String,
    /// Package id of the item.
    pub(crate) package: String,
    /// Unique update key including scope.
    pub(crate) key: String,
    /// Stage identifier (`downloading`, `verifying`, `installing`, ...).
    pub(crate) stage: String,
    /// Bytes downloaded so far.
    pub(crate) downloaded: Option<u64>,
    /// Total bytes expected.
    pub(crate) total_bytes: Option<u64>,
    /// Transfer rate in bytes per second.
    pub(crate) bytes_per_second: Option<u64>,
    /// Optional status detail such as a retry notice.
    pub(crate) detail: Option<String>,
}

/// Result event emitted after each installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallResult {
    /// Package id of the item.
    pub(crate) package: String,
    /// Display name of the item.
    pub(crate) name: String,
    /// Unique update key including scope.
    pub(crate) key: String,
    /// Whether the installation succeeded.
    pub(crate) ok: bool,
    /// Failure message, when it failed.
    pub(crate) error: Option<String>,
    /// Processes that appear to block this update, when detected.
    pub(crate) blockers: Vec<chipacabra_core::blockers::Blocker>,
    /// How long the item took in milliseconds.
    pub(crate) elapsed_ms: u64,
}

/// One notification produced while installing updates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum InstallEvent {
    /// Emitted before an item starts installing.
    Progress(InstallProgress),
    /// Emitted while an item downloads or installs.
    Stage(InstallStageEvent),
    /// Emitted after an item finishes.
    Result(InstallResult),
}

/// Summary of one install run.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallSummary {
    /// Items installed successfully.
    pub(crate) succeeded: usize,
    /// Items that failed.
    pub(crate) failed: usize,
    /// Path of the operation log, when one was created.
    pub(crate) log_path: Option<String>,
    /// Whether the user stopped the batch before it finished.
    pub(crate) cancelled: bool,
}

/// Selects requested updates from both the app and system caches.
fn selected_updates(
    state: &State<'_, AppState>,
    keys: &[String],
) -> Result<Vec<AppUpdate>, String> {
    let mut selected = Vec::new();
    {
        let cached = state
            .updates
            .lock()
            .map_err(|_| "update cache is poisoned".to_owned())?;
        selected.extend(
            cached
                .iter()
                .filter(|update| keys.contains(&update_key(update)))
                .cloned(),
        );
    }
    {
        let system = state
            .system_updates
            .lock()
            .map_err(|_| "system update cache is poisoned".to_owned())?;
        selected.extend(
            system
                .iter()
                .filter(|update| keys.contains(&update_key(update)))
                .cloned(),
        );
    }
    Ok(selected)
}

/// Installs the selected updates and reports progress through events.
#[tauri::command]
pub(crate) async fn install_updates(
    profile_path: Option<String>,
    keys: Vec<String>,
    elevate_mode: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<InstallSummary, String> {
    let selected = selected_updates(&state, &keys)?;
    if selected.is_empty() {
        return Err("no updates selected; run a check first".to_owned());
    }
    let claims = crate::operations::update_claims(&selected);
    let label = format!("updating {} update(s)", selected.len());
    let handle = state
        .operations
        .begin("install", &label, claims, Some(&app))?;
    let token = handle.token();
    let path = resolve_profile(profile_path);
    let initial_progress = selected.first().map(|update| InstallProgress {
        done: 0,
        total: selected.len(),
        name: update.app.name.clone(),
        package: update.package.clone(),
        key: update_key(update),
    });
    if let Some(progress) = initial_progress {
        crate::elevated_resume::record_active_install_progress(&app, progress, None);
    }
    let finish_app = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        struct ActiveInstallGuard(AppHandle);
        impl Drop for ActiveInstallGuard {
            fn drop(&mut self) {
                crate::elevated_resume::clear_active_install(&self.0);
            }
        }
        let _guard = ActiveInstallGuard(app.clone());
        let context = chipacabra_app::OperationContext::with_token(token);
        let profile = load_profile(&path)?;
        context.scope(|| {
            let (elevated, direct) =
                elevation::partition_updates(&selected, elevate_mode.as_deref());
            let mut combined = InstallSummary {
                succeeded: 0,
                failed: 0,
                log_path: None,
                cancelled: false,
            };
            if !elevated.is_empty() {
                let summary =
                    match crate::elevated_install::install_elevated(&path, &elevated, &app) {
                        Ok(summary) => summary,
                        Err(crate::elevated_install::ElevatedInstallError::Cancelled) => {
                            return Err(format!(
                                "{ELEVATION_CANCELLED}: administrator authorisation was cancelled"
                            ));
                        }
                        Err(crate::elevated_install::ElevatedInstallError::Failed(message)) => {
                            return Err(message);
                        }
                    };
                elevation::merge_summary(&mut combined, summary);
            }
            if !combined.cancelled && !direct.is_empty() {
                let summary = install_selected(&profile, &direct, &app);
                elevation::merge_summary(&mut combined, summary);
            }
            Ok(combined)
        })
    })
    .await
    .map_err(|error| format!("install task failed: {error}"))?;
    let finished = match &result {
        Ok(summary) => crate::elevated_resume::InstallBatchFinished {
            succeeded: summary.succeeded,
            failed: summary.failed,
            log_path: summary.log_path.clone(),
        },
        Err(_) => crate::elevated_resume::InstallBatchFinished {
            succeeded: 0,
            failed: 0,
            log_path: None,
        },
    };
    let _ = finish_app.emit("install-batch-finished", finished);
    result
}

/// Installs updates one by one, logging and emitting progress events.
pub(crate) fn install_selected(
    profile: &Profile,
    updates: &[AppUpdate],
    app: &AppHandle,
) -> InstallSummary {
    #[cfg(target_os = "macos")]
    if updates.iter().any(|update| update.provider == "appstore") {
        return appstore::install_selected(profile, updates, app);
    }
    let mut log = OperationLog::create().ok();
    let log_path = log.as_ref().map(|log| log.path().display().to_string());
    let mut journal = ActiveBatch::new_scoped("install", log_path.clone(), updates.len());
    let _ = journal.save();
    let summary = install_with(
        profile,
        updates,
        log.as_mut(),
        ops::install_with_progress,
        |event| match &event {
            InstallEvent::Progress(progress) => {
                journal.current = Some(format!("{} ({})", progress.name, progress.package));
                let _ = journal.save();
                crate::elevated_resume::record_active_install_progress(
                    app,
                    progress.clone(),
                    log_path.clone(),
                );
                let _ = app.emit("install-progress", progress.clone());
            }
            InstallEvent::Stage(stage) => {
                crate::elevated_resume::record_active_install_stage(app, stage.clone());
                let _ = app.emit("install-stage", stage.clone());
            }
            InstallEvent::Result(result) => {
                journal.current = None;
                journal.completed = journal.completed.saturating_add(1);
                let _ = journal.save();
                let update = updates
                    .iter()
                    .find(|update| update_key(update) == result.key);
                record_install_result(app, update, result.clone());
            }
        },
    );
    journal.remove_file();
    InstallSummary {
        succeeded: summary.succeeded,
        failed: summary.failed,
        log_path,
        cancelled: summary.cancelled,
    }
}

/// Runs each installation, logging and notifying the caller around every item.
///
/// A failed installation is recorded and the next item still runs.
#[expect(
    clippy::too_many_lines,
    reason = "the install loop keeps progress, cancellation and result handling together"
)]
pub(crate) fn install_with<F, N>(
    profile: &Profile,
    updates: &[AppUpdate],
    mut log: Option<&mut OperationLog>,
    mut install: F,
    mut notify: N,
) -> InstallSummary
where
    F: FnMut(&Profile, &AppUpdate, ProgressSink<'_>) -> Result<(), ProviderError>,
    N: FnMut(InstallEvent),
{
    let total = updates.len();
    if let Some(log) = log.as_mut() {
        log.record(&format!("start installing {total} update(s)"));
    }
    let mut succeeded = 0usize;
    let mut failed = 0usize;
    let mut cancelled = false;
    for (index, update) in updates.iter().enumerate() {
        if chipacabra_core::cancel::is_requested() {
            cancelled = true;
            break;
        }
        let label = format!("{} ({})", update.app.name, update.package);
        let key = update_key(update);
        notify(InstallEvent::Progress(InstallProgress {
            done: index,
            total,
            name: update.app.name.clone(),
            package: update.package.clone(),
            key: key.clone(),
        }));
        if let Some(log) = log.as_mut() {
            log.record(&format!("{}/{total} installing {label}", index + 1));
        }
        let started = Instant::now();
        let mut last_stage: Option<&'static str> = None;
        let mut last_detail: Option<String> = None;
        let outcome = {
            let mut progress = |event: ProgressEvent| {
                let stage_name = event.stage.as_str();
                let stage_changed = last_stage != Some(stage_name);
                if stage_changed {
                    last_stage = Some(stage_name);
                }
                let detail_changed = event
                    .detail
                    .as_deref()
                    .is_some_and(|detail| last_detail.as_deref() != Some(detail));
                if detail_changed {
                    last_detail.clone_from(&event.detail);
                }
                let detail = detail_changed.then_some(event.detail.as_deref()).flatten();
                record_progress_log(
                    log.as_deref_mut(),
                    &label,
                    stage_changed,
                    stage_name,
                    detail,
                );
                notify(InstallEvent::Stage(InstallStageEvent {
                    done: index,
                    total,
                    name: update.app.name.clone(),
                    package: update.package.clone(),
                    key: key.clone(),
                    stage: stage_name.to_owned(),
                    downloaded: event.downloaded,
                    total_bytes: event.total,
                    bytes_per_second: event.bytes_per_second,
                    detail: event.detail,
                }));
            };
            install(profile, update, &mut progress)
        };
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let seconds = elapsed_ms / 1000;
        if matches!(outcome, Err(ProviderError::Cancelled)) {
            cancelled = true;
            if let Some(log) = log.as_mut() {
                log.record(&format!("cancelled {label} ({seconds}s)"));
            }
            break;
        }
        match outcome {
            Ok(()) => {
                succeeded += 1;
                if let Some(log) = log.as_mut() {
                    log.record(&format!("ok {label} ({seconds}s)"));
                }
                notify(InstallEvent::Result(result_for(
                    update,
                    Ok(()),
                    false,
                    elapsed_ms,
                )));
            }
            Err(error) => {
                failed += 1;
                let detect_blockers = error_allows_blockers(&error);
                let message = error.to_string();
                if let Some(log) = log.as_mut() {
                    log.record(&format!("failed {label}: {message} ({seconds}s)"));
                }
                notify(InstallEvent::Result(result_for(
                    update,
                    Err(message),
                    detect_blockers,
                    elapsed_ms,
                )));
            }
        }
    }
    if let Some(log) = log.as_mut() {
        if cancelled {
            log.record(&format!(
                "cancelled after {} of {total} update(s)",
                succeeded + failed
            ));
        } else {
            log.record(&format!("finished: {succeeded} succeeded, {failed} failed"));
        }
    }
    InstallSummary {
        succeeded,
        failed,
        log_path: None,
        cancelled,
    }
}

/// Appends stage transition and retry lines to the operation log.
fn record_progress_log(
    log: Option<&mut OperationLog>,
    label: &str,
    stage_changed: bool,
    stage_name: &str,
    detail: Option<&str>,
) {
    let Some(log) = log else {
        return;
    };
    if stage_changed {
        log.record(&format!("{label}: {stage_name}"));
    }
    if let Some(detail) = detail {
        log.record(&format!("{label}: {detail}"));
    }
}
