//! Best-effort AUR metadata lookup for classifying installed packages.
//!
//! Updates come only from the selected AUR helper. This module answers one
//! narrower question for the installed package inventory: does a foreign
//! package name exist in the AUR, or was it built locally?

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::cache;
use crate::model::PackageSourceKind;

/// Cache lifetime for AUR name lookups.
const TTL_SECS: u64 = 6 * 3600;

/// Maximum package names per AUR RPC request.
const MAX_BATCH: usize = 100;

/// Timeout for the inventory classification lookup.
const RPC_TIMEOUT: Duration = Duration::from_secs(5);

/// AUR RPC v5 information endpoint.
const AUR_INFO_URL: &str = "https://aur.archlinux.org/rpc/v5/info";

/// One cached name lookup.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheEntry {
    /// Whether the name exists in the AUR.
    exists: bool,
    /// Unix timestamp of the successful lookup.
    checked_at: u64,
}

/// On-disk cache of AUR name lookups.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct InfoCache {
    /// Lookup result by package name.
    #[serde(default)]
    entries: BTreeMap<String, CacheEntry>,
}

/// Classifies foreign packages as AUR, local or unknown.
///
/// Never fails: when the lookup is unavailable, fresh or stale cached results
/// are used and everything else stays [`PackageSourceKind::Foreign`].
#[must_use]
pub fn classify_foreign(names: &[String]) -> BTreeMap<String, PackageSourceKind> {
    let mut result = BTreeMap::new();
    if names.is_empty() {
        return result;
    }
    let path = cache_path();
    let mut info = load_cache(&path);
    let now = crate::state::now_unix();
    let mut pending = Vec::new();
    for name in names {
        if let Some(entry) = info.entries.get(name)
            && now.saturating_sub(entry.checked_at) < TTL_SECS
        {
            result.insert(name.clone(), kind_for(entry.exists));
            continue;
        }
        if crate::system::valid_package_name(name) {
            pending.push(name.clone());
        } else {
            result.insert(name.clone(), PackageSourceKind::Foreign);
        }
    }
    if !pending.is_empty() {
        match fetch_existing(&pending) {
            Ok(existing) => {
                for name in &pending {
                    let exists = existing.contains(name);
                    info.entries.insert(
                        name.clone(),
                        CacheEntry {
                            exists,
                            checked_at: now,
                        },
                    );
                    result.insert(name.clone(), kind_for(exists));
                }
                save_cache(&path, &info);
            }
            Err(_) => {
                for name in pending {
                    let kind = info
                        .entries
                        .get(&name)
                        .map_or(PackageSourceKind::Foreign, |entry| kind_for(entry.exists));
                    result.insert(name, kind);
                }
            }
        }
    }
    result
}

/// Maps an existence flag to a package source kind.
fn kind_for(exists: bool) -> PackageSourceKind {
    if exists {
        PackageSourceKind::Aur
    } else {
        PackageSourceKind::Local
    }
}

/// Path of the AUR lookup cache file.
fn cache_path() -> std::path::PathBuf {
    cache::cache_dir().join("aur-info.json")
}

/// Loads the cache, ignoring missing or corrupt files.
fn load_cache(path: &std::path::Path) -> InfoCache {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Saves the cache best-effort, pruning entries older than a week.
fn save_cache(path: &std::path::Path, cache: &InfoCache) {
    let now = crate::state::now_unix();
    let mut pruned = cache.clone();
    pruned
        .entries
        .retain(|_, entry| now.saturating_sub(entry.checked_at) < TTL_SECS * 28);
    if let Some(parent) = path.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return;
    }
    if let Ok(text) = serde_json::to_string(&pruned) {
        let _ = std::fs::write(path, text);
    }
}

/// Queries AUR RPC for the subset of names that exist.
fn fetch_existing(names: &[String]) -> Result<BTreeSet<String>, String> {
    let agent = crate::network::agent_status(RPC_TIMEOUT);
    let mut existing = BTreeSet::new();
    for chunk in names.chunks(MAX_BATCH) {
        let url = info_url(chunk);
        let mut response = agent
            .get(&url)
            .header("User-Agent", "chipacabra")
            .call()
            .map_err(|error| format!("AUR RPC request failed: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("AUR RPC returned {}", response.status()));
        }
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|error| format!("AUR RPC response could not be read: {error}"))?;
        existing.extend(parse_info_names(&body)?);
    }
    Ok(existing)
}

/// Builds an AUR RPC information URL for a batch of package names.
#[must_use]
pub fn info_url(names: &[String]) -> String {
    let mut url = String::from(AUR_INFO_URL);
    for (index, name) in names.iter().enumerate() {
        url.push(if index == 0 { '?' } else { '&' });
        url.push_str("arg[]=");
        url.push_str(&percent_encode(name));
    }
    url
}

/// Percent-encodes a package name for a query string.
#[must_use]
pub fn percent_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Parses package names from an AUR RPC `info` response.
///
/// # Errors
/// Returns a message when the response is not valid AUR RPC JSON.
pub fn parse_info_names(body: &str) -> Result<BTreeSet<String>, String> {
    #[derive(Deserialize)]
    struct InfoResponse {
        #[serde(default)]
        results: Vec<InfoResult>,
    }
    #[derive(Deserialize)]
    struct InfoResult {
        #[serde(rename = "Name")]
        name: String,
    }
    let parsed: InfoResponse =
        serde_json::from_str(body).map_err(|error| format!("AUR RPC JSON error: {error}"))?;
    Ok(parsed.results.into_iter().map(|item| item.name).collect())
}

#[cfg(test)]
mod tests {
    use super::{info_url, parse_info_names, percent_encode};
    use std::collections::BTreeSet;

    #[test]
    fn builds_rpc_url_with_encoded_names() {
        assert_eq!(
            info_url(&["foo".to_owned(), "gtk+-git".to_owned()]),
            "https://aur.archlinux.org/rpc/v5/info?arg[]=foo&arg[]=gtk%2B-git"
        );
        assert_eq!(percent_encode("a b"), "a%20b");
    }

    #[test]
    fn parses_rpc_results() {
        let names = parse_info_names(
            r#"{"resultcount":2,"results":[{"Name":"yay","Version":"12.4"},{"Name":"paru"}]}"#,
        )
        .expect("valid fixture");
        assert_eq!(names, BTreeSet::from(["paru".to_owned(), "yay".to_owned()]));
        assert!(parse_info_names("not json").is_err());
    }
}
