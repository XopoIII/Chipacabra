//! Discovery of package registry configuration on the machine.
//!
//! npm and pip read their own user configuration automatically, so registries
//! discovered here are reported as supported. Cargo's version check only talks
//! to the crates.io-compatible endpoint configured in `[network]`; custom Cargo
//! registries and source replacements are flagged as unsupported.

use std::path::{Path, PathBuf};

use serde::Serialize;

/// One registry or mirror found in machine-local package manager configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiscoveredRegistry {
    /// Ecosystem identifier: `npm`, `pip` or `cargo`.
    pub(crate) ecosystem: String,
    /// Registry name (`default`, `@scope`, registry table key or replacement name).
    pub(crate) name: String,
    /// Configured URL or source location, when present.
    pub(crate) url: Option<String>,
    /// Configuration file path or `env:VAR` source.
    pub(crate) origin: String,
    /// Whether Chipacabra checks and updates packages from this registry.
    pub(crate) supported: bool,
}

/// Environment lookup used by registry discovery (injectable for fixtures).
type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Discovers npm, pip and Cargo registries configured for the current user.
pub(crate) fn discover_registries() -> Vec<DiscoveredRegistry> {
    discover_registries_in(&|name| std::env::var(name).ok())
}

/// Fixture-testable registry discovery using an injected environment.
pub(crate) fn discover_registries_in(env: EnvLookup<'_>) -> Vec<DiscoveredRegistry> {
    let mut found = Vec::new();
    let home = env("HOME")
        .or_else(|| env("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(home) = home.as_deref() {
        let npmrc = env("NPM_CONFIG_USERCONFIG").map_or_else(|| home.join(".npmrc"), PathBuf::from);
        collect_npm_file(&npmrc, &mut found);
        for path in pip_config_paths(home, env) {
            collect_pip_file(&path, &mut found);
        }
        let cargo_home = env("CARGO_HOME").map_or_else(|| home.join(".cargo"), PathBuf::from);
        collect_cargo_file(&cargo_home.join("config.toml"), &mut found);
        collect_cargo_file(&cargo_home.join("config"), &mut found);
    }
    for (key, environment) in [
        ("NPM_CONFIG_REGISTRY", "npm"),
        ("npm_config_registry", "npm"),
    ] {
        if let Some(url) = env(key).and_then(|value| non_empty(&value)) {
            push(
                &mut found,
                environment,
                "default",
                Some(url.as_str()),
                &format!("env:{key}"),
                true,
            );
        }
    }
    for key in ["PIP_INDEX_URL", "PIP_EXTRA_INDEX_URL"] {
        if let Some(url) = env(key).and_then(|value| non_empty(&value)) {
            let name = if key == "PIP_INDEX_URL" {
                "index-url"
            } else {
                "extra-index-url"
            };
            push(
                &mut found,
                "pip",
                name,
                Some(url.as_str()),
                &format!("env:{key}"),
                true,
            );
        }
    }
    found.sort_by(|left, right| {
        left.ecosystem
            .cmp(&right.ecosystem)
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.origin.cmp(&right.origin))
            .then_with(|| left.url.cmp(&right.url))
    });
    found.dedup();
    found
}

/// Adds one discovered registry when it has a non-empty URL.
fn push(
    found: &mut Vec<DiscoveredRegistry>,
    ecosystem: &str,
    name: &str,
    url: Option<&str>,
    origin: &str,
    supported: bool,
) {
    let Some(url) = url.and_then(non_empty) else {
        return;
    };
    found.push(DiscoveredRegistry {
        ecosystem: ecosystem.to_owned(),
        name: name.to_owned(),
        url: Some(url),
        origin: origin.to_owned(),
        supported,
    });
}

/// Trims whitespace and surrounding matching quotes from a configured value.
fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        })
        .unwrap_or(trimmed)
        .trim();
    (!unquoted.is_empty()).then(|| unquoted.to_owned())
}

/// Standard pip configuration files for the current platform.
fn pip_config_paths(home: &Path, env: EnvLookup<'_>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(path) = env("PIP_CONFIG_FILE") {
        paths.push(PathBuf::from(path));
    }
    if let Some(xdg) = env("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
    {
        paths.push(xdg.join("pip/pip.conf"));
    }
    paths.push(home.join(".config/pip/pip.conf"));
    paths.push(home.join(".pip/pip.conf"));
    #[cfg(target_os = "macos")]
    paths.push(home.join("Library/Application Support/pip/pip.conf"));
    #[cfg(windows)]
    paths.push(home.join("pip/pip.ini"));
    if let Some(app_data) = env("APPDATA") {
        paths.push(PathBuf::from(app_data).join("pip/pip.ini"));
    }
    paths
}

/// Parses `key = value` lines from an npmrc file.
fn collect_npm_file(path: &Path, found: &mut Vec<DiscoveredRegistry>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let origin = path.display().to_string();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.eq_ignore_ascii_case("registry") {
            push(found, "npm", "default", Some(value), &origin, true);
        } else if let Some(scope) = key.strip_suffix(":registry")
            && scope.starts_with('@')
            && !scope.contains(char::is_whitespace)
        {
            push(found, "npm", scope, Some(value), &origin, true);
        }
    }
}

/// Parses pip configuration files for `index-url` and `extra-index-url`.
fn collect_pip_file(path: &Path, found: &mut Vec<DiscoveredRegistry>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let origin = path.display().to_string();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with(';')
            || line.starts_with('[')
        {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        if matches!(key.as_str(), "index-url" | "extra-index-url") {
            push(found, "pip", &key, Some(value), &origin, true);
        }
    }
}

/// Parses Cargo configuration for custom registries and crates.io replacement.
fn collect_cargo_file(path: &Path, found: &mut Vec<DiscoveredRegistry>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let Ok(value) = toml::from_str::<toml::Value>(&text) else {
        return;
    };
    let origin = path.display().to_string();
    if let Some(registries) = value.get("registries").and_then(toml::Value::as_table) {
        for (name, table) in registries {
            let url = table.get("index").and_then(toml::Value::as_str);
            push(
                found,
                "cargo",
                &format!("registry:{name}"),
                url,
                &origin,
                false,
            );
        }
    }
    if let Some(sources) = value.get("source").and_then(toml::Value::as_table)
        && let Some(crates_io) = sources.get("crates-io").and_then(toml::Value::as_table)
        && let Some(replacement_name) = crates_io.get("replace-with").and_then(toml::Value::as_str)
    {
        let replacement = sources
            .get(replacement_name)
            .and_then(toml::Value::as_table);
        let url = ["registry", "local-registry", "directory", "git"]
            .iter()
            .find_map(|key| {
                replacement
                    .and_then(|table| table.get(*key))
                    .and_then(toml::Value::as_str)
            })
            .or(Some("(configured source)"));
        push(
            found,
            "cargo",
            &format!("crates-io-replacement:{replacement_name}"),
            url,
            &origin,
            false,
        );
    }
}

#[cfg(test)]
#[path = "registries_tests.rs"]
mod tests;
