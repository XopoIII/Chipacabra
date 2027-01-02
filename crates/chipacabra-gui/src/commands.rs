//! Tauri commands for update skipping, quarantine undo, history, diagnostics and learning.

use chipacabra_core::config::Profile;
use chipacabra_core::ops;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::operations::ActiveOperationView;
use crate::{AppState, UpToDateView, UpdateView, resolve_profile, update_key};

pub(crate) mod skip;

/// Lists quarantined cleanup operations, oldest first.
#[tauri::command]
pub(crate) async fn quarantine_list() -> Result<Vec<chipacabra_core::quarantine::Manifest>, String>
{
    Ok(chipacabra_app::cleanup::quarantine_list())
}

/// Restores the newest (or a named) quarantined cleanup operation.
#[tauri::command]
pub(crate) async fn undo_quarantine(
    id: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<chipacabra_core::quarantine::UndoReport, String> {
    let handle = state.operations.begin(
        "undo",
        "restoring quarantined files",
        crate::operations::global_claims(),
        Some(&app),
    )?;
    let token = handle.token();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let context = chipacabra_app::OperationContext::with_token(token);
        chipacabra_app::cleanup::undo_quarantine(id.as_deref(), &context)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("undo task failed: {error}"))?;
    drop(handle);
    if result.is_ok() {
        crate::check_cache::invalidate(&state);
    }
    result
}

/// Executes one stop/start/enable/disable/delete action on an autostart entry.
#[tauri::command]
pub(crate) async fn startup_action(
    id: String,
    action: String,
    clean_related: bool,
) -> Result<chipacabra_core::autostart::StartupActionResult, String> {
    let parsed_action = match action.as_str() {
        "stop" => chipacabra_core::autostart::StartupAction::Stop,
        "start" => chipacabra_core::autostart::StartupAction::Start,
        "disable" => chipacabra_core::autostart::StartupAction::Disable,
        "enable" => chipacabra_core::autostart::StartupAction::Enable,
        "delete" => chipacabra_core::autostart::StartupAction::Delete,
        other => return Err(format!("unknown autostart action: {other}")),
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mut log = chipacabra_core::oplog::OperationLog::create().ok();
        if let Some(log) = log.as_mut() {
            log.record(&format!(
                "startup {} {} (clean_related={})",
                parsed_action.key(),
                id,
                clean_related
            ));
        }
        let outcome = chipacabra_core::autostart::perform_action(
            &id,
            parsed_action,
            &chipacabra_core::autostart::StartupDeleteOptions { clean_related },
        );
        match &outcome {
            Ok(result) => {
                if let Some(log) = log.as_mut() {
                    for path in &result.removed_paths {
                        log.record(&format!("removed: {path}"));
                    }
                    for note in &result.notes {
                        log.record(&format!("note: {note}"));
                    }
                    for warning in &result.warnings {
                        log.record(&format!("warning: {warning}"));
                    }
                    if let Some(qid) = result.quarantine_id.as_deref() {
                        log.record(&format!("quarantine: {qid}"));
                    }
                    log.record(&format!("ok {} ({})", result.name, result.action));
                }
                let detail = result
                    .notes
                    .first()
                    .cloned()
                    .unwrap_or_else(|| result.action.clone());
                let key = format!("startup.action.{}", result.action);
                let entry = chipacabra_core::state::HistoryEntry::new(
                    "startup",
                    &result.name,
                    None,
                    true,
                    detail.clone(),
                )
                .with_detail_message(chipacabra_core::i18n::TextMessage::new(&key, detail));
                let _ = chipacabra_core::state::append_history(&entry);
            }
            Err(error) => {
                if let Some(log) = log.as_mut() {
                    log.record(&format!("failed {} {}: {error}", parsed_action.key(), id));
                }
                if error != "elevation cancelled" {
                    let entry = chipacabra_core::state::HistoryEntry::new(
                        "startup",
                        &id,
                        None,
                        false,
                        error.clone(),
                    )
                    .with_detail_message(
                        chipacabra_core::i18n::TextMessage::new("", error.clone()),
                    );
                    let _ = chipacabra_core::state::append_history(&entry);
                }
            }
        }
        outcome
    })
    .await
    .map_err(|error| format!("autostart action task failed: {error}"))?
}

/// Runs a basic or detailed autostart inventory scan.
#[tauri::command]
pub(crate) async fn autostart_scan(
    detailed: bool,
) -> Result<chipacabra_core::autostart::StartupReport, String> {
    tauri::async_runtime::spawn_blocking(move || chipacabra_core::autostart::scan_with(detailed))
        .await
        .map_err(|error| format!("autostart scan task failed: {error}"))
}

/// Returns recorded operation history for the activity list.
#[tauri::command]
pub(crate) async fn operation_history() -> Result<Vec<chipacabra_core::state::HistoryEntry>, String>
{
    Ok(chipacabra_app::activity::history())
}

/// Returns active operations and their resource claims for the webview.
#[tauri::command]
pub(crate) fn active_operations(state: State<'_, AppState>) -> Vec<ActiveOperationView> {
    state.operations.active_views()
}

/// Requests cancellation of one active operation by id.
#[tauri::command]
pub(crate) fn cancel_operation(id: String, state: State<'_, AppState>) -> Result<bool, String> {
    let cancelled = state.operations.cancel(&id);
    if cancelled {
        let _ = crate::cancel_cmd::request_helper_cancel();
    }
    Ok(cancelled)
}

/// Returns the preferred system locale as a BCP 47 tag, when the OS reports one.
#[tauri::command]
pub(crate) fn system_locale() -> Option<String> {
    sys_locale::get_locale()
}

/// Runs environment diagnostics for the footer indicator.
#[tauri::command]
pub(crate) async fn doctor_checks() -> Result<Vec<crate::messages::DoctorCheckView>, String> {
    let path = resolve_profile(None);
    tauri::async_runtime::spawn_blocking(move || {
        chipacabra_app::diagnostics::doctor_checks(Some(&path))
            .iter()
            .map(crate::messages::doctor_check_view)
            .collect()
    })
    .await
    .map_err(|error| format!("doctor task failed: {error}"))
}

/// Result of saving a GitHub source and checking only that application.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LearnAppResult {
    /// Canonical repository reference saved in the profile.
    repo: String,
    /// Update offered by the new source, when a newer version exists.
    update: Option<UpdateView>,
    /// Update withheld because its offered version is skipped.
    skipped: Option<UpdateView>,
    /// Application covered by the new source with no newer version.
    up_to_date: Option<UpToDateView>,
    /// Failure of the targeted check after the source was saved.
    check_error: Option<String>,
}

/// Searches GitHub for a repository for an unmanaged app and remembers it.
///
/// The newly added rule is checked against the scan already done here, so the
/// UI does not need to rescan every provider and application afterwards.
#[tauri::command]
pub(crate) async fn learn_app(
    profile_path: Option<String>,
    name: String,
    repo: Option<String>,
    asset: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LearnAppResult, String> {
    let path = resolve_profile(profile_path);
    let app_name = name.clone();
    let (repo, update, skipped_update, up_to_date, check_error, effective) =
        tauri::async_runtime::spawn_blocking(move || {
            let merged =
                Profile::load_or_default_merged(&path).map_err(|error| error.to_string())?;
            let mut profile = Profile::load_or_default(&path).map_err(|error| error.to_string())?;
            let apps = chipacabra_core::scan::installed_apps();
            let result = ops::learn_github_with_network(
                &mut profile,
                &merged.network,
                &apps,
                &name,
                repo.as_deref(),
                asset.as_deref(),
                None,
            )
            .map_err(|error| match error {
                ops::LearnError::Ambiguous(matches) => {
                    let names = matches
                        .iter()
                        .take(3)
                        .map(|matched| matched.candidate.full_name.clone())
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("ambiguous GitHub match: {names}; use cpc learn \"{name}\" owner/repo")
                }
                other => other.to_string(),
            })?;
            profile.save(&path).map_err(|error| error.to_string())?;
            let _ = chipacabra_core::gist_sync::auto_sync(&path);
            let effective = Profile::load_or_default_merged(&path).unwrap_or(profile);
            let checked = ops::check_github_app(&effective, &apps, &name);
            let check_error = checked.errors.first().map(ToString::to_string);
            let (skipped_updates, active_updates): (Vec<_>, Vec<_>) = checked
                .updates
                .into_iter()
                .partition(|update| effective.skips_update(update));
            let update = active_updates.into_iter().next();
            let skipped_update = skipped_updates.into_iter().next();
            let up_to_date =
                if check_error.is_none() && update.is_none() && skipped_update.is_none() {
                    apps.iter().find(|app| app.name == name).map(|app| {
                        let (provider, source) = ops::managed_app_source(&effective, app);
                        ops::UpToDateApp {
                            app: app.clone(),
                            provider,
                            source,
                            newer_than_source: None,
                        }
                    })
                } else {
                    None
                };
            Ok::<_, String>((
                result.repo,
                update,
                skipped_update,
                up_to_date,
                check_error,
                effective,
            ))
        })
        .await
        .map_err(|error| format!("learn task failed: {error}"))??;
    finish_learn(
        repo,
        update,
        skipped_update,
        up_to_date,
        check_error,
        &effective,
        &app,
        &state,
        |cached| cached.provider == "github" && cached.app.name == app_name,
    )
}

/// Applies the learned-app check outcome to the cached GUI state and tray count.
#[expect(
    clippy::too_many_arguments,
    reason = "shared cache updater for learn commands"
)]
fn finish_learn<F>(
    repo: String,
    update: Option<chipacabra_core::model::AppUpdate>,
    skipped_update: Option<chipacabra_core::model::AppUpdate>,
    up_to_date: Option<ops::UpToDateApp>,
    check_error: Option<String>,
    profile: &Profile,
    app: &AppHandle,
    state: &State<'_, AppState>,
    is_stale: F,
) -> Result<LearnAppResult, String>
where
    F: Fn(&chipacabra_core::model::AppUpdate) -> bool,
{
    let update_view = update
        .as_ref()
        .map(|item| UpdateView::from_with_profile(item, profile));
    let skipped_view = skipped_update
        .as_ref()
        .map(|item| UpdateView::from_with_profile(item, profile));
    let up_to_date_view = up_to_date
        .as_ref()
        .map(|item| UpToDateView::from_with_profile(item, profile));
    let remaining = {
        let mut cached = state
            .updates
            .lock()
            .map_err(|_| "update cache is poisoned".to_owned())?;
        let mut skipped = state
            .skipped
            .lock()
            .map_err(|_| "skipped update cache is poisoned".to_owned())?;
        cached.retain(|item| !is_stale(item));
        skipped.retain(|item| !is_stale(item));
        if let Some(update) = update {
            cached.push(update);
        }
        if let Some(skipped_update) = skipped_update {
            skipped.push(skipped_update);
        }
        cached.len()
    };
    if let Some(item) = up_to_date {
        state.upsert_up_to_date(item);
    }
    crate::check_cache::invalidate(state);
    crate::tray::set_count(app, remaining);
    Ok(LearnAppResult {
        repo,
        update: update_view,
        skipped: skipped_view,
        up_to_date: up_to_date_view,
        check_error,
    })
}

/// Saves an explicit winget or Microsoft Store rule and checks that app.
#[tauri::command]
pub(crate) async fn learn_package_app(
    profile_path: Option<String>,
    name: String,
    provider: String,
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LearnAppResult, String> {
    let path = resolve_profile(profile_path);
    let app_name = name.clone();
    let (saved_id, provider_name, update, skipped_update, up_to_date, check_error, effective) =
        tauri::async_runtime::spawn_blocking(move || {
            let mut profile = Profile::load_or_default(&path).map_err(|error| error.to_string())?;
            let apps = chipacabra_core::scan::installed_apps();
            let saved_id = ops::learn_package(&mut profile, &name, &provider, &id)
                .map_err(|error| error.to_string())?;
            profile.save(&path).map_err(|error| error.to_string())?;
            let _ = chipacabra_core::gist_sync::auto_sync(&path);
            let effective = Profile::load_or_default_merged(&path).unwrap_or(profile);
            let checked = ops::check_package_app(&effective, &apps, &name);
            let check_error = checked.errors.first().map(ToString::to_string);
            let (skipped_updates, active_updates): (Vec<_>, Vec<_>) = checked
                .updates
                .into_iter()
                .partition(|update| effective.skips_update(update));
            let update = active_updates.into_iter().next();
            let skipped_update = skipped_updates.into_iter().next();
            let up_to_date = if check_error.is_none()
                && update.is_none()
                && skipped_update.is_none()
            {
                let key = chipacabra_core::scan::normalize::coverage_key(&name);
                apps.iter()
                    .find(|app| chipacabra_core::scan::normalize::coverage_key(&app.name) == key)
                    .map(|app| {
                        let (provider, source) = ops::managed_app_source(&effective, app);
                        ops::UpToDateApp {
                            app: app.clone(),
                            provider,
                            source,
                            newer_than_source: None,
                        }
                    })
            } else {
                None
            };
            Ok::<_, String>((
                saved_id,
                provider,
                update,
                skipped_update,
                up_to_date,
                check_error,
                effective,
            ))
        })
        .await
        .map_err(|error| format!("learn task failed: {error}"))??;
    let key = chipacabra_core::scan::normalize::coverage_key(&app_name);
    finish_learn(
        saved_id,
        update,
        skipped_update,
        up_to_date,
        check_error,
        &effective,
        &app,
        &state,
        |cached| {
            cached.provider == provider_name
                && chipacabra_core::scan::normalize::coverage_key(&cached.app.name) == key
        },
    )
}

/// Finds one cached update by key.
fn cached_update(state: &AppState, key: &str) -> Result<chipacabra_core::model::AppUpdate, String> {
    let cached = state
        .updates
        .lock()
        .map_err(|_| "update cache is poisoned".to_owned())?;
    cached
        .iter()
        .find(|update| update_key(update) == key)
        .cloned()
        .ok_or_else(|| "update is no longer available; run a check again".to_owned())
}

/// Detects processes blocking a cached update before it is installed.
#[tauri::command]
pub(crate) async fn detect_blockers(
    key: String,
    state: State<'_, AppState>,
) -> Result<Vec<chipacabra_core::blockers::Blocker>, String> {
    let update = cached_update(&state, &key)?;
    tauri::async_runtime::spawn_blocking(move || chipacabra_app::updates::detect_blockers(&update))
        .await
        .map_err(|error| format!("blocker detection task failed: {error}"))
}

/// Closes processes blocking a cached update so it can be retried.
#[tauri::command]
pub(crate) async fn close_blockers(key: String, state: State<'_, AppState>) -> Result<(), String> {
    let update = cached_update(&state, &key)?;
    tauri::async_runtime::spawn_blocking(move || {
        let blockers = chipacabra_app::updates::detect_blockers(&update);
        if blockers.is_empty() {
            return Err("no blocking processes were found".to_owned());
        }
        chipacabra_app::updates::close_blockers(&blockers).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("close blockers task failed: {error}"))?
}
