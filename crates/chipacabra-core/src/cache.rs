//! Machine-local cache for HTTP validators and response bodies.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A cached HTTP response: the validator and the body.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpCacheEntry {
    /// `ETag` validator returned by the server.
    pub etag: Option<String>,
    /// Response body as text.
    pub body: String,
}

/// Known cache and state entries left in the legacy Windows cache directory.
#[cfg(windows)]
const LEGACY_CACHE_ENTRIES: &[&str] = &[
    "active-operation.json",
    "appstore",
    "apps.toml",
    "cli-direct",
    "github",
    "github-token",
    "gui-settings.json",
    "history.json",
    "icons",
    "journals",
    "last-check.json",
    "logs",
    "osv.json",
    "profile-sync",
    "profile-sync-gist",
    "quarantine",
    "sparkle",
    "trust.json",
];

/// The directory where chipacabra keeps machine-local cache files.
pub fn cache_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("chipacabra-cache");
    }
    platform_cache_dir().join("chipacabra")
}

/// Moves state out of the old Windows cache location shared with the NSIS
/// installation directory.
///
/// Older Windows builds stored cache, history, quarantine and the default
/// profile in `%LOCALAPPDATA%\chipacabra`, which is the same directory as the
/// desktop app installation (`%LOCALAPPDATA%\Chipacabra`). Only recognized
/// cache entries are moved; application binaries and the uninstaller stay put.
pub fn migrate_legacy_location() {
    #[cfg(windows)]
    {
        let Some(legacy) = legacy_cache_dir() else {
            return;
        };
        let destination = cache_dir();
        if destination
            .read_dir()
            .is_ok_and(|mut entries| entries.next().is_some())
            || !legacy.is_dir()
        {
            return;
        }
        let mut prepared = false;
        for name in LEGACY_CACHE_ENTRIES {
            let source = legacy.join(name);
            if !source.exists() {
                continue;
            }
            if !prepared {
                if std::fs::create_dir_all(&destination).is_err() {
                    return;
                }
                prepared = true;
            }
            let target = destination.join(name);
            if target.exists() {
                continue;
            }
            let _ = std::fs::rename(&source, &target);
        }
    }
}

/// Legacy Windows cache directory inside the per-user installation folder.
#[cfg(windows)]
fn legacy_cache_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join("chipacabra"))
}

/// Reads a cache entry; a missing or unreadable file is simply a miss.
pub fn load(path: &Path) -> Option<HttpCacheEntry> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Writes a cache entry, creating parent directories.
///
/// # Errors
/// Returns the I/O error when the entry cannot be written.
pub fn store(path: &Path, entry: &HttpCacheEntry) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec(entry).map_err(std::io::Error::other)?;
    std::fs::write(path, bytes)
}

/// The platform's cache directory.
fn platform_cache_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local);
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join("Library").join("Caches");
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
            return PathBuf::from(xdg);
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".cache");
        }
    }
    std::env::temp_dir()
}

#[cfg(test)]
mod tests {
    use super::{HttpCacheEntry, load, store};

    #[test]
    fn stores_and_loads_an_entry() {
        let dir = std::env::temp_dir().join(format!("chipacabra-cache-{}", std::process::id()));
        let path = dir.join("entry.json");
        let entry = HttpCacheEntry {
            etag: Some("\"abc\"".to_owned()),
            body: "{}".to_owned(),
        };

        store(&path, &entry).expect("cache entry writes");
        let loaded = load(&path).expect("cache entry reads");

        assert_eq!(loaded.etag.as_deref(), Some("\"abc\""));
        assert_eq!(loaded.body, "{}");
        std::fs::remove_dir_all(dir).expect("temp dir cleans up");
    }

    #[test]
    fn missing_files_are_a_miss() {
        assert!(load(std::path::Path::new("definitely-not-there.json")).is_none());
    }
}
