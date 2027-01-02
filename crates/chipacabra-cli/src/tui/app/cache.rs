//! Local disk cache for instant TUI startup hydration.
//!
//! Saves the last merged [`CheckResults`] to `<cache>/tui-cache.json` so the
//! TUI renders updates, apps and leftovers immediately on launch while a fresh
//! provider check runs in the background. Falls back to `last-check.json`
//! (`CheckSnapshot`) when no TUI cache exists yet.

use std::path::PathBuf;

use chipacabra_app::CheckResults;
use chipacabra_core::cache::cache_dir;
use chipacabra_core::state::CheckSnapshot;

/// Path of the TUI check cache file.
fn cache_path() -> PathBuf {
    cache_dir().join("tui-cache.json")
}

/// Loads cached check results for cold-start hydration, if present and valid.
pub(super) fn load_cached_results() -> Option<CheckResults> {
    if let Ok(text) = std::fs::read_to_string(cache_path())
        && let Ok(results) = serde_json::from_str::<CheckResults>(&text)
    {
        return Some(results);
    }
    let snapshot = CheckSnapshot::load()?;
    Some(CheckResults {
        checked_at: snapshot.checked_at,
        updates: snapshot.updates,
        skipped: Vec::new(),
        up_to_date: Vec::new(),
        errors: snapshot.errors,
        leftovers: snapshot.leftovers,
        unmanaged: snapshot.unmanaged,
        wsl_packages: Vec::new(),
        system_packages: Vec::new(),
        sync_error: None,
        hints: std::collections::BTreeMap::new(),
        security: snapshot.security,
        warnings: snapshot.warnings,
    })
}

/// Persists merged check results for the next TUI start.
pub(super) fn save_cached_results(results: &CheckResults) {
    let path = cache_path();
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(bytes) = serde_json::to_vec(results) {
        let _ = std::fs::write(path, bytes);
    }
}
