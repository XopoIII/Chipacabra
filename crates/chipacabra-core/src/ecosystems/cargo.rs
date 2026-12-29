//! Cargo-installed binaries and crates.io update checks.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::model::AppUpdate;
use crate::providers::ProviderError;
use crate::version::AppVersion;

use super::command::{HTTP_TIMEOUT, UPDATE_TIMEOUT, failed, find_program, get_text, run_tool};
use super::{EcosystemCheck, InstalledPackage, OutdatedPackage, package_entry_id};

/// Cargo compiles from source, so heavy binaries can take far longer than
/// package-manager installs.
const CARGO_UPDATE_TIMEOUT: Duration = Duration::from_mins(60);

/// One crate installed with `cargo install`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CrateInstall {
    /// Crate name.
    pub(crate) name: String,
    /// Installed version.
    pub(crate) version: String,
    /// Cargo source string, when recorded.
    pub(crate) source: Option<String>,
    /// Features the crate was installed with.
    pub(crate) features: Vec<String>,
    /// Executable file names installed by this crate.
    pub(crate) bins: Vec<String>,
    /// Whether the crate was installed with all features.
    pub(crate) all_features: bool,
    /// Whether default features were disabled.
    pub(crate) no_default_features: bool,
}

/// Cargo home directory (`CARGO_HOME` or `~/.cargo`).
fn cargo_home() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("CARGO_HOME") {
        return Some(PathBuf::from(home));
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".cargo"))
}

/// Reads installed crates from the Cargo metadata files on the host.
pub(crate) fn read_metadata() -> Vec<CrateInstall> {
    let Some(home) = cargo_home() else {
        return Vec::new();
    };
    read_metadata_in(&home)
}

/// Reads installed crates from `.crates2.json` or `.crates.toml` in `home`.
pub(crate) fn read_metadata_in(home: &Path) -> Vec<CrateInstall> {
    let json = home.join(".crates2.json");
    if let Ok(text) = std::fs::read_to_string(&json) {
        return parse_crates_metadata(&text);
    }
    let toml = home.join(".crates.toml");
    match std::fs::read_to_string(toml) {
        Ok(text) => parse_crates_metadata(&text),
        Err(_) => Vec::new(),
    }
}

/// Parses `.crates2.json` or `.crates.toml` metadata.
pub(crate) fn parse_crates_metadata(text: &str) -> Vec<CrateInstall> {
    let trimmed = text.trim();
    let mut installs: Vec<CrateInstall> = if trimmed.starts_with('{') {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            return Vec::new();
        };
        let Some(entries) = value.get("installs").and_then(serde_json::Value::as_object) else {
            return Vec::new();
        };
        entries
            .iter()
            .filter_map(|(key, entry)| {
                let mut install = parse_install_key(key)?;
                if let Some(features) = entry.get("features").and_then(serde_json::Value::as_array)
                {
                    install.features = features
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned)
                        .collect();
                }
                install.all_features = entry
                    .get("all_features")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                install.no_default_features = entry
                    .get("no_default_features")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                if let Some(bins) = entry.get("bins").and_then(serde_json::Value::as_array) {
                    install.bins = bins
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned)
                        .collect();
                }
                Some(install)
            })
            .collect()
    } else {
        parse_toml_keys(trimmed)
            .iter()
            .filter_map(|key| parse_install_key(key))
            .collect()
    };
    installs.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then(left.version.cmp(&right.version))
    });
    installs
        .dedup_by(|later, earlier| later.name == earlier.name && later.version == earlier.version);
    installs
}

/// Extracts keys from the `[v1]` table of `.crates.toml`.
fn parse_toml_keys(text: &str) -> Vec<String> {
    let Ok(value) = toml::from_str::<toml::Value>(text) else {
        return Vec::new();
    };
    value
        .get("v1")
        .and_then(toml::Value::as_table)
        .map_or_else(Vec::new, |table| table.keys().cloned().collect())
}

/// Parses one `"name version (source)"` metadata key.
pub(crate) fn parse_install_key(key: &str) -> Option<CrateInstall> {
    let key = key.trim();
    let mut fields = key.splitn(3, char::is_whitespace);
    let name = fields.next()?.trim();
    let version = fields.next()?.trim();
    let source = fields.next().map(str::trim).filter(|rest| !rest.is_empty());
    if !valid_crate_name(name) || version.is_empty() {
        return None;
    }
    let source = source.map(|rest| {
        rest.strip_prefix('(')
            .and_then(|value| value.strip_suffix(')'))
            .unwrap_or(rest)
            .trim()
            .to_owned()
    });
    Some(CrateInstall {
        name: name.to_owned(),
        version: version.to_owned(),
        source,
        features: Vec::new(),
        bins: Vec::new(),
        all_features: false,
        no_default_features: false,
    })
}

/// Whether a crate name is safe to pass to Cargo and the crates.io API.
pub(crate) fn valid_crate_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('-')
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

/// Target identifier for a Cargo install: `None` for crates.io, source otherwise.
fn crate_target(source: Option<&str>) -> Option<String> {
    match source {
        None => None,
        Some(source)
            if source.contains("crates.io") || source.contains("rust-lang/crates.io-index") =>
        {
            None
        }
        Some(source) => Some(source.to_owned()),
    }
}

/// Parses the latest version from the crates.io crate document.
pub(crate) fn parse_latest_version(text: &str) -> Result<Option<String>, serde_json::Error> {
    let value: serde_json::Value = serde_json::from_str(text)?;
    let latest = value
        .get("crate")
        .and_then(|entry| {
            entry
                .get("max_stable_version")
                .and_then(serde_json::Value::as_str)
                .filter(|version| !version.trim().is_empty())
                .or_else(|| {
                    entry
                        .get("max_version")
                        .and_then(serde_json::Value::as_str)
                        .filter(|version| !version.trim().is_empty())
                })
        })
        .map(str::to_owned);
    Ok(latest)
}

/// Installed crates on the host, with executable paths inside Cargo's `bin`.
pub(crate) fn installed() -> Vec<InstalledPackage> {
    let Some(home) = cargo_home() else {
        return Vec::new();
    };
    let bin_dir = home.join("bin");
    read_metadata_in(&home)
        .into_iter()
        .map(|install| {
            let executable = install.bins.first().map(|bin| bin_dir.join(bin));
            let location = executable.as_ref().map(|_| bin_dir.clone());
            let mut package = installed_package(&install);
            package.location = location;
            package.executable = executable;
            package
        })
        .collect()
}

/// Canonical lowercase paths of binaries owned by `cargo install`.
pub(crate) fn managed_bin_paths() -> std::collections::BTreeSet<String> {
    let Some(home) = cargo_home() else {
        return std::collections::BTreeSet::new();
    };
    let dir = home.join("bin");
    read_metadata_in(&home)
        .into_iter()
        .flat_map(|install| install.bins)
        .map(|bin| normalize_bin_path(&dir.join(bin)))
        .collect()
}

/// Normalized path key for comparing executable paths.
fn normalize_bin_path(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    let resolved = {
        let mut text = resolved.to_string_lossy().into_owned();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            text = format!(r"\\{rest}");
        } else if let Some(rest) = text.strip_prefix(r"\\?\") {
            text = rest.to_owned();
        }
        text
    };
    #[cfg(not(windows))]
    let resolved = resolved.to_string_lossy().into_owned();
    resolved.replace('\\', "/").to_ascii_lowercase()
}

/// Builds the inventory row for one parsed Cargo install.
fn installed_package(install: &CrateInstall) -> InstalledPackage {
    InstalledPackage {
        name: install.name.clone(),
        entry_id: package_entry_id(
            "cargo",
            crate_target(install.source.as_deref()).as_deref(),
            &install.name,
        ),
        package: install.name.clone(),
        version: Some(install.version.clone()),
        target: crate_target(install.source.as_deref()),
        location: None,
        executable: None,
    }
}

/// Converts parsed Cargo metadata into inventory rows (used by WSL scans).
#[cfg(windows)]
pub(crate) fn installed_from(installs: Vec<CrateInstall>) -> Vec<InstalledPackage> {
    installs.iter().map(installed_package).collect()
}

/// Checks registry-installed crates against the configured crates.io endpoint.
pub(crate) fn check(network: &crate::network::Network) -> EcosystemCheck {
    check_installs_with(read_metadata(), network)
}

/// Checks parsed Cargo installs against the public crates.io endpoint.
#[cfg(windows)]
pub(crate) fn check_installs(installs: Vec<CrateInstall>) -> EcosystemCheck {
    check_installs_with(installs, &crate::network::Network::default())
}

/// Checks parsed Cargo installs against configured crates.io endpoints.
pub(crate) fn check_installs_with(
    installs: Vec<CrateInstall>,
    network: &crate::network::Network,
) -> EcosystemCheck {
    let mut found = EcosystemCheck::default();
    let mut skipped = Vec::new();
    for install in installs {
        if let Some(target) = crate_target(install.source.as_deref()) {
            skipped.push((install.name, target));
            continue;
        }
        let url = network.cargo_crate_url(&install.name);
        let body = match get_text(&url, HTTP_TIMEOUT) {
            Ok(body) => body,
            Err(error) if error.contains("HTTP 404") => continue,
            Err(error) => {
                found.errors.push(ProviderError::Unavailable(format!(
                    "crates.io {}: {error}",
                    install.name
                )));
                break;
            }
        };
        let Ok(Some(available)) = parse_latest_version(&body) else {
            continue;
        };
        if AppVersion::parse(&install.version) >= AppVersion::parse(&available) {
            continue;
        }
        found.updates.push(OutdatedPackage {
            name: install.name.clone(),
            entry_id: package_entry_id("cargo", None, &install.name),
            package: install.name,
            installed: Some(install.version),
            available,
            target: None,
            location: None,
            executable: None,
            required_by: Vec::new(),
        });
    }
    if !skipped.is_empty() {
        skipped.sort();
        let list = skipped
            .iter()
            .map(|(name, source)| format!("{name} ({source})"))
            .collect::<Vec<_>>()
            .join("; ");
        found.errors.push(ProviderError::Unavailable(format!(
            "cargo: custom or git sources are not checked automatically: {list}"
        )));
    }
    found
}

/// Builds `cargo install` arguments for one crate, preserving install features.
fn install_args(
    name: &str,
    target: Option<&str>,
    install: Option<&CrateInstall>,
) -> Result<Vec<String>, ProviderError> {
    let mut args: Vec<String> = vec!["install".to_owned(), "--force".to_owned()];
    if let Some(target) = target {
        if let Some(url) = target.strip_prefix("git+") {
            let url = url.split('#').next().unwrap_or(url);
            args.push("--git".to_owned());
            args.push(url.to_owned());
        } else {
            return Err(ProviderError::Unavailable(format!(
                "cargo: source {target:?} cannot be updated automatically"
            )));
        }
    }
    if let Some(install) = install {
        if install.all_features {
            args.push("--all-features".to_owned());
        }
        if install.no_default_features {
            args.push("--no-default-features".to_owned());
        }
        if !install.features.is_empty() {
            args.push("--features".to_owned());
            args.push(install.features.join(","));
        }
    }
    args.push(name.to_owned());
    Ok(args)
}

/// Reinstalls one crate at its latest version.
pub(crate) fn update(update: &AppUpdate) -> Result<(), ProviderError> {
    let name = update.package.as_str();
    if !valid_crate_name(name) {
        return Err(ProviderError::Unavailable(format!(
            "cargo: invalid crate name {name:?}"
        )));
    }
    let program = find_program("cargo")
        .ok_or_else(|| ProviderError::Unavailable("cargo is not available".to_owned()))?;
    let target = update.app.meta.ecosystem_target.as_deref();
    let existing = read_metadata().into_iter().find(|install| {
        install.name == name && crate_target(install.source.as_deref()).as_deref() == target
    });
    let args = install_args(name, target, existing.as_ref())?;
    let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(output) = run_tool(&program, &borrowed, CARGO_UPDATE_TIMEOUT)? else {
        return Err(ProviderError::Unavailable(
            "cargo is not available".to_owned(),
        ));
    };
    if !output.status.success() {
        return Err(failed("cargo install", &output));
    }
    let updated = read_metadata().into_iter().any(|install| {
        install.name == name
            && crate_target(install.source.as_deref()).as_deref() == target
            && AppVersion::parse(&install.version) >= AppVersion::parse(&update.available)
    });
    if !updated {
        return Err(ProviderError::Unavailable(format!(
            "cargo install reported success, but {name} is still not version {}",
            update.available
        )));
    }
    Ok(())
}

/// Removes one installed crate.
pub(crate) fn uninstall(update: &AppUpdate) -> Result<(), ProviderError> {
    let name = update.package.as_str();
    if !valid_crate_name(name) {
        return Err(ProviderError::Unavailable(format!(
            "cargo: invalid crate name {name:?}"
        )));
    }
    let program = find_program("cargo")
        .ok_or_else(|| ProviderError::Unavailable("cargo is not available".to_owned()))?;
    let Some(output) = run_tool(&program, &["uninstall", name], UPDATE_TIMEOUT)? else {
        return Err(ProviderError::Unavailable(
            "cargo is not available".to_owned(),
        ));
    };
    if output.status.success() {
        Ok(())
    } else {
        Err(failed("cargo uninstall", &output))
    }
}

/// Command preview for uninstalling one crate.
pub(crate) fn uninstall_preview(update: &AppUpdate) -> Option<String> {
    Some(format!("cargo uninstall {}", update.package))
}

#[cfg(test)]
#[path = "cargo_tests.rs"]
mod tests;
