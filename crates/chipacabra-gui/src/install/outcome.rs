//! History records, cache cleanup and result payloads for install operations.

use chipacabra_core::i18n::TextMessage;
use chipacabra_core::model::AppUpdate;
use chipacabra_core::providers::ProviderError;
use tauri::{AppHandle, Emitter as _, Manager as _};

use crate::install::InstallResult;
use crate::{AppState, tray, update_key};

/// Appends one installation result to `history.json`.
pub(crate) fn append_install_history(update: Option<&AppUpdate>, result: &InstallResult) {
    let (detail, message) = if result.ok {
        success_detail(update, result)
    } else {
        let error = result
            .error
            .clone()
            .unwrap_or_else(|| "update failed".to_owned());
        (error.clone(), TextMessage::new("", error))
    };
    let entry = chipacabra_core::state::HistoryEntry::new(
        "install",
        &result.name,
        Some(&result.package),
        result.ok,
        detail,
    )
    .with_detail_message(message);
    let _ = chipacabra_core::state::append_history(&entry);
}

/// Drops the cached update and emits the result event to the webview.
pub(crate) fn emit_install_result(app: &AppHandle, result: InstallResult) {
    if result.ok {
        forget_cached_update(app, &result.key);
    }
    let _ = app.emit("install-result", result);
}

/// Records history, cache update and event for one finished installation.
pub(crate) fn record_install_result(
    app: &AppHandle,
    update: Option<&AppUpdate>,
    result: InstallResult,
) {
    append_install_history(update, &result);
    emit_install_result(app, result);
}

/// Formats enriched success detail for history and its translated message.
fn success_detail(update: Option<&AppUpdate>, result: &InstallResult) -> (String, TextMessage) {
    let seconds = result.elapsed_ms / 1000;
    let Some(update) = update else {
        let detail = format!("updated in {seconds}s");
        let message = TextMessage::new("history.detail.updated", detail.clone())
            .with_param("seconds", seconds.to_string());
        return (detail, message);
    };
    let from = update
        .app
        .version
        .as_ref()
        .map_or_else(|| "unknown".to_owned(), ToString::to_string);
    let to = update.available.clone();
    let detail = format!("updated {from} -> {to} in {seconds}s");
    let message = TextMessage::new("history.detail.updatedVersion", detail.clone())
        .with_param("from", from)
        .with_param("to", to)
        .with_param("seconds", seconds.to_string());
    (detail, message)
}

/// Drops an updated package from the cache and refreshes the tray counter.
fn forget_cached_update(app: &AppHandle, key: &str) {
    let state = app.state::<AppState>();
    if let Ok(mut cached) = state.updates.lock() {
        cached.retain(|update| update_key(update) != key);
    }
    if let Ok(mut system) = state.system_updates.lock() {
        system.retain(|update| update_key(update) != key);
    }
    tray::set_count(app, state.total_update_count());
    crate::check_cache::remove_update(&state, key);
}

/// Whether a failed update can plausibly be fixed by closing processes.
pub(super) fn error_allows_blockers(error: &ProviderError) -> bool {
    matches!(error, ProviderError::CommandFailed { .. })
}

/// Builds the result payload for one update.
pub(crate) fn result_for(
    update: &AppUpdate,
    result: Result<(), String>,
    detect_blockers: bool,
    elapsed_ms: u64,
) -> InstallResult {
    let (ok, error, blockers) = match result {
        Ok(()) => (true, None, Vec::new()),
        Err(message) => (
            false,
            Some(message),
            if detect_blockers {
                chipacabra_core::blockers::detect(update)
            } else {
                Vec::new()
            },
        ),
    };
    InstallResult {
        package: update.package.clone(),
        name: update.app.name.clone(),
        key: update_key(update),
        ok,
        error,
        blockers,
        elapsed_ms,
    }
}
