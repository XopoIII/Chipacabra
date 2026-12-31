//! In-process cache of the last check views, used when the webview window is
//! recreated after closing or minimizing to the tray.
//!
//! Views are stored as JSON values so local mutations (skip, unskip, install,
//! uninstall) can patch them without rebuilding the whole view from raw
//! provider data, matching what the webview already did locally.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use crate::{AppState, CheckView};

/// On-disk copy of the last check views so a cold start can show data
/// immediately while fresh checks run in the background.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiskCache {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wsl: Option<String>,
    #[serde(default)]
    saved_at: u64,
}

fn disk_path() -> std::path::PathBuf {
    chipacabra_core::cache::cache_dir().join("gui-cache.json")
}

/// Writes the current in-memory views to disk (no-op in unit tests).
fn persist(state: &AppState) {
    if cfg!(test) {
        return;
    }
    let app = state
        .cached_views
        .lock()
        .ok()
        .and_then(|cached| cached.first().cloned());
    let wsl = state
        .cached_views
        .lock()
        .ok()
        .and_then(|cached| cached.get(1).cloned());
    let system = state
        .cached_system_view
        .lock()
        .ok()
        .and_then(|cached| cached.clone());
    if app.is_none() && wsl.is_none() && system.is_none() {
        let _ = std::fs::remove_file(disk_path());
        return;
    }
    let cache = DiskCache {
        app,
        system,
        wsl,
        saved_at: chipacabra_core::state::now_unix(),
    };
    if let Some(parent) = disk_path().parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return;
    }
    if let Ok(json) = serde_json::to_string(&cache) {
        let _ = std::fs::write(disk_path(), json);
    }
}

/// Loads persisted views into the in-memory slots; returns whether disk was used.
fn load_disk(state: &AppState) -> bool {
    if cfg!(test) {
        return false;
    }
    let Ok(text) = std::fs::read_to_string(disk_path()) else {
        return false;
    };
    let Ok(cache) = serde_json::from_str::<DiskCache>(&text) else {
        return false;
    };
    let mut views = Vec::new();
    if let Some(app) = cache.app {
        views.push(app);
    }
    if let Some(wsl) = cache.wsl {
        if views.is_empty() {
            views.push(String::new());
        }
        views.push(wsl);
    }
    if views.is_empty() && cache.system.is_none() {
        return false;
    }
    if let Ok(mut cached) = state.cached_views.lock() {
        *cached = views;
    }
    if let Ok(mut system) = state.cached_system_view.lock() {
        *system = cache.system;
    }
    true
}

/// Replaces the cached views with the main host check result.
pub(crate) fn store_main_view(state: &AppState, view: &CheckView) -> Result<(), String> {
    let json = serde_json::to_string(view).map_err(|error| error.to_string())?;
    {
        let mut cached = state
            .cached_views
            .lock()
            .map_err(|_| "check view cache is poisoned".to_owned())?;
        *cached = vec![json];
    }
    persist(state);
    Ok(())
}

/// Replaces the cached system-update view with an independent result.
pub(crate) fn store_system_view(state: &AppState, view: &CheckView) -> Result<(), String> {
    let json = serde_json::to_string(view).map_err(|error| error.to_string())?;
    {
        let mut cached = state
            .cached_system_view
            .lock()
            .map_err(|_| "system view cache is poisoned".to_owned())?;
        *cached = Some(json);
    }
    persist(state);
    Ok(())
}

/// Records the follow-up WSL2 check view when it belongs to the current check.
pub(crate) fn store_wsl_view(state: &AppState, view: &CheckView) -> Result<(), String> {
    let json = serde_json::to_string(view).map_err(|error| error.to_string())?;
    {
        let mut cached = state
            .cached_views
            .lock()
            .map_err(|_| "check view cache is poisoned".to_owned())?;
        if cached.len() >= 2 {
            cached[1] = json;
        } else {
            if cached.is_empty() {
                cached.push(String::new());
            }
            cached.push(json);
        }
    }
    persist(state);
    Ok(())
}

/// Drops cached views so the next window open runs a fresh check.
pub(crate) fn invalidate(state: &AppState) {
    if let Ok(mut cached) = state.cached_views.lock() {
        cached.clear();
    }
    if let Ok(mut system) = state.cached_system_view.lock() {
        *system = None;
    }
    if !cfg!(test) {
        let _ = std::fs::remove_file(disk_path());
    }
}

/// Builds a frontend view value with optional hydration markers.
fn annotated(json: &str, system: bool, stale: bool) -> Option<Value> {
    if json.is_empty() {
        return None;
    }
    let mut value: Value = serde_json::from_str(json).ok()?;
    if let Some(object) = value.as_object_mut() {
        if system {
            object.insert("section".to_owned(), Value::String("system".to_owned()));
        }
        if stale {
            object.insert("stale".to_owned(), Value::Bool(true));
        }
    }
    Some(value)
}

/// Returns the cached check views (main first, then WSL2/system when present).
///
/// Views loaded from disk on a cold start are marked `stale` so the webview
/// can render them immediately and still refresh in the background.
#[tauri::command]
pub(crate) fn cached_check_views(state: State<'_, AppState>) -> Vec<Value> {
    let mut stale = false;
    let in_memory_empty = match state.cached_views.lock() {
        Ok(cached) => cached.is_empty(),
        Err(_) => true,
    };
    let system_empty = match state.cached_system_view.lock() {
        Ok(cached) => cached.is_none(),
        Err(_) => true,
    };
    if in_memory_empty && system_empty {
        stale = load_disk(&state);
    }
    let Ok(cached) = state.cached_views.lock() else {
        return Vec::new();
    };
    let mut values: Vec<Value> = cached
        .iter()
        .filter_map(|json| annotated(json, false, stale))
        .collect();
    if let Ok(system) = state.cached_system_view.lock()
        && let Some(json) = system.as_deref()
        && let Some(value) = annotated(json, true, stale)
    {
        values.push(value);
    }
    values
}

/// Removes a matching update from every cached view (successful install).
pub(crate) fn remove_update(state: &AppState, key: &str) {
    mutate_views(state, |view| {
        retain_updates(view, "updates", |entry| !update_matches(entry, key));
        retain_updates(view, "skipped", |entry| !update_matches(entry, key));
    });
}

/// Moves a matching update from `updates` to `skipped`.
pub(crate) fn skip_update(state: &AppState, key: &str) {
    mutate_views(state, |view| {
        let moved = take_update(view, "updates", key);
        if let Some(entry) = moved
            && let Some(skipped) = view.get_mut("skipped").and_then(Value::as_array_mut)
        {
            skipped.push(entry);
        }
    });
}

/// Moves a matching update from `skipped` back to `updates`.
pub(crate) fn unskip_update(state: &AppState, key: &str) {
    mutate_views(state, |view| {
        let moved = take_update(view, "skipped", key);
        if let Some(entry) = moved
            && let Some(updates) = view.get_mut("updates").and_then(Value::as_array_mut)
        {
            updates.push(entry);
        }
    });
}

/// Removes an uninstalled application from every cached list.
pub(crate) fn remove_application(state: &AppState, key: &str) {
    mutate_views(state, |view| {
        retain_updates(view, "updates", |entry| !update_matches(entry, key));
        retain_updates(view, "skipped", |entry| !update_matches(entry, key));
        for field in ["upToDate", "wslApps", "unmanaged", "leftovers"] {
            retain_updates(view, field, |entry| !entry_key_matches(entry, key));
        }
    });
}

/// Applies `patch` to every cached view and stores the result back as JSON.
fn mutate_views(state: &AppState, patch: impl Fn(&mut Value)) {
    {
        let Ok(mut cached) = state.cached_views.lock() else {
            return;
        };
        for slot in cached.iter_mut() {
            let Ok(mut view) = serde_json::from_str::<Value>(slot) else {
                continue;
            };
            patch(&mut view);
            if let Ok(json) = serde_json::to_string(&view) {
                *slot = json;
            }
        }
    }
    if let Ok(mut system) = state.cached_system_view.lock()
        && let Some(slot) = system.as_mut()
        && let Ok(mut view) = serde_json::from_str::<Value>(slot)
    {
        patch(&mut view);
        if let Ok(json) = serde_json::to_string(&view) {
            *slot = json;
        }
    }
    persist(state);
}

/// Removes matching elements from one array field of a cached view.
fn retain_updates(view: &mut Value, field: &str, keep: impl Fn(&Value) -> bool) {
    if let Some(items) = view.get_mut(field).and_then(Value::as_array_mut) {
        items.retain(|entry| keep(entry));
    }
}

/// Removes and returns the first matching update from one array field.
fn take_update(view: &mut Value, field: &str, key: &str) -> Option<Value> {
    let items = view.get_mut(field).and_then(Value::as_array_mut)?;
    let index = items.iter().position(|entry| update_matches(entry, key))?;
    Some(items.remove(index))
}

/// Mirrors the webview `keyOf` formatting for a serialized update view.
fn update_json_key(entry: &Value) -> Option<String> {
    let provider = entry.get("provider")?.as_str()?;
    let package = entry.get("package")?.as_str()?;
    let target = entry
        .get("target")
        .and_then(Value::as_str)
        .map_or_else(String::new, |target| format!("@{target}"));
    if let Some(distro) = entry
        .get("wslDistro")
        .and_then(Value::as_str)
        .filter(|distro| !distro.is_empty())
    {
        let manager = entry.get("manager").and_then(Value::as_str).unwrap_or("");
        Some(format!("{provider}:{distro}:{manager}:{package}{target}"))
    } else {
        Some(format!("{provider}:{package}{target}"))
    }
}

/// Whether a serialized update matches the requested update key.
fn update_matches(entry: &Value, key: &str) -> bool {
    update_json_key(entry).is_some_and(|candidate| candidate == key)
}

/// Whether a serialized item with a `key` field matches the requested key.
fn entry_key_matches(entry: &Value, key: &str) -> bool {
    entry.get("key").and_then(Value::as_str) == Some(key)
}

#[cfg(test)]
mod tests {
    use super::{
        invalidate, remove_application, remove_update, skip_update, unskip_update, update_json_key,
        update_matches,
    };
    use crate::AppState;

    fn state_with(views: &[serde_json::Value]) -> AppState {
        let state = AppState::default();
        let mut cached = state.cached_views.lock().expect("cache lock");
        *cached = views.iter().map(ToString::to_string).collect();
        drop(cached);
        state
    }

    fn cached_json(state: &AppState) -> Vec<serde_json::Value> {
        let cached = state.cached_views.lock().expect("cache lock");
        cached
            .iter()
            .map(|json| serde_json::from_str(json).expect("cached view parses"))
            .collect()
    }

    fn sample_view() -> serde_json::Value {
        serde_json::json!({
            "updates": [
                { "provider": "winget", "package": "Git.Git", "name": "Git", "target": null },
                { "provider": "npm", "package": "typescript", "name": "TypeScript", "target": "v22.0.0" }
            ],
            "skipped": [],
            "upToDate": [{ "key": "uptodate:brew:ghostty", "name": "Ghostty" }],
            "wslApps": [{ "key": "wsl:Ubuntu:apt:curl", "name": "curl" }],
            "unmanaged": [{ "key": "unmanaged:appx:amnezia", "name": "AmneziaVPN" }],
            "leftovers": [],
            "errors": [],
            "syncError": null,
            "checkId": 1,
            "wslPending": false
        })
    }

    #[test]
    fn moves_updates_between_active_and_skipped_lists() {
        let state = state_with(&[sample_view()]);
        skip_update(&state, "npm:typescript@v22.0.0");
        let view = &cached_json(&state)[0];
        assert_eq!(view["updates"].as_array().expect("updates").len(), 1);
        assert_eq!(view["skipped"].as_array().expect("skipped").len(), 1);
        assert_eq!(view["skipped"][0]["package"], "typescript");

        unskip_update(&state, "npm:typescript@v22.0.0");
        let view = &cached_json(&state)[0];
        assert_eq!(view["updates"].as_array().expect("updates").len(), 2);
        assert_eq!(view["skipped"].as_array().expect("skipped").len(), 0);
    }

    #[test]
    fn removes_installed_and_uninstalled_items_across_views() {
        let state = state_with(&[sample_view(), sample_view()]);
        remove_update(&state, "winget:Git.Git");
        remove_application(&state, "wsl:Ubuntu:apt:curl");
        remove_application(&state, "uptodate:brew:ghostty");
        for view in cached_json(&state) {
            let updates = view["updates"].as_array().expect("updates");
            assert_eq!(updates.len(), 1);
            assert_eq!(updates[0]["package"], "typescript");
            assert_eq!(view["wslApps"].as_array().expect("wsl apps").len(), 0);
            assert_eq!(view["upToDate"].as_array().expect("up to date").len(), 0);
        }
    }

    #[test]
    fn invalidates_cached_views_for_full_refresh() {
        let state = state_with(&[sample_view()]);
        invalidate(&state);
        assert_eq!(cached_json(&state).len(), 0);
    }

    #[test]
    fn builds_host_and_wsl_update_keys_like_the_webview() {
        let host = serde_json::json!({
            "provider": "winget",
            "package": "Git.Git",
            "wslDistro": null,
            "target": null,
        });
        assert_eq!(update_json_key(&host).as_deref(), Some("winget:Git.Git"));

        let targeted = serde_json::json!({
            "provider": "npm",
            "package": "typescript",
            "target": "v22.0.0",
        });
        assert_eq!(
            update_json_key(&targeted).as_deref(),
            Some("npm:typescript@v22.0.0")
        );

        let wsl = serde_json::json!({
            "provider": "wsl",
            "package": "curl",
            "wslDistro": "Ubuntu",
            "manager": "apt",
            "target": null,
        });
        assert_eq!(
            update_json_key(&wsl).as_deref(),
            Some("wsl:Ubuntu:apt:curl")
        );
        assert!(update_matches(&wsl, "wsl:Ubuntu:apt:curl"));
        assert!(!update_matches(&host, "winget:Other"));
    }
}
