//! Network configuration: proxies, mirrors and configurable endpoints.
//!
//! Proxies are taken from the standard environment variables (`HTTPS_PROXY`,
//! `HTTP_PROXY`, `ALL_PROXY`, `NO_PROXY`, lower-case variants) by every HTTP
//! client built through [`agent`]/[`agent_status`]. On Windows, the per-user
//! system proxy is used when no proxy environment variable is set (via ureq's
//! `win-system-proxy` feature).
//!
//! Mirrors and endpoint overrides are configured in the profile:
//!
//! ```toml
//! [network]
//! github_api = "https://github.example.com/api/v3"
//! npm_registry = "https://registry.example.com"
//! pip_index = "https://pypi.example.com/simple"
//! pypi_json = "https://pypi.example.com/pypi"
//! cargo_registry = "https://crates.example.com/api/v1"
//! go_proxy = "https://goproxy.example.com"
//! osv_api = "https://osv.example.com"
//! ```
//!
//! Invalid or insecure endpoint values fail profile loading instead of falling
//! back to public defaults.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Public GitHub API base URL.
pub const DEFAULT_GITHUB_API: &str = "https://api.github.com";
/// Public npm registry base URL.
pub const DEFAULT_NPM_REGISTRY: &str = "https://registry.npmjs.org";
/// Public `PyPI` simple index URL.
pub const DEFAULT_PIP_INDEX: &str = "https://pypi.org/simple";
/// Public `PyPI` JSON metadata base URL.
pub const DEFAULT_PYPI_JSON: &str = "https://pypi.org/pypi";
/// Public crates.io API base URL.
pub const DEFAULT_CARGO_REGISTRY: &str = "https://crates.io/api/v1";
/// Public Go module proxy base URL.
pub const DEFAULT_GO_PROXY: &str = "https://proxy.golang.org";
/// Public OSV API base URL.
pub const DEFAULT_OSV_API: &str = "https://api.osv.dev";

/// Optional endpoint overrides from the profile `[network]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct NetworkConfig {
    /// GitHub API base URL (for GitHub Enterprise use `https://host/api/v3`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github_api: Option<String>,
    /// npm registry base URL passed as `npm_config_registry` to npm commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npm_registry: Option<String>,
    /// Python package index URL passed as `PIP_INDEX_URL` to pip and pipx.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pip_index: Option<String>,
    /// `PyPI` JSON metadata base URL used by direct pipx version lookups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pypi_json: Option<String>,
    /// crates.io-compatible API base URL used for Cargo version checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo_registry: Option<String>,
    /// Go module proxy base URL (`GOPROXY` during Go tool updates).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub go_proxy: Option<String>,
    /// OSV API base URL used for advisory lookups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub osv_api: Option<String>,
}

impl NetworkConfig {
    /// Whether no endpoint override is configured.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.github_api.is_none()
            && self.npm_registry.is_none()
            && self.pip_index.is_none()
            && self.pypi_json.is_none()
            && self.cargo_registry.is_none()
            && self.go_proxy.is_none()
            && self.osv_api.is_none()
    }
}

/// Resolved effective endpoints shown by `cpc doctor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveEndpoints {
    /// GitHub API base URL.
    pub github_api: String,
    /// npm registry base URL.
    pub npm_registry: String,
    /// Python simple index URL.
    pub pip_index: String,
    /// `PyPI` JSON metadata base URL.
    pub pypi_json: String,
    /// crates.io-compatible API base URL.
    pub cargo_registry: String,
    /// Go module proxy base URL.
    pub go_proxy: String,
    /// OSV API base URL.
    pub osv_api: String,
}

/// Resolved network configuration with validated endpoint overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Network {
    /// Effective endpoints with defaults applied.
    pub endpoints: EffectiveEndpoints,
    overrides: BTreeMap<&'static str, String>,
}

impl Default for Network {
    fn default() -> Self {
        Self {
            endpoints: EffectiveEndpoints {
                github_api: DEFAULT_GITHUB_API.to_owned(),
                npm_registry: DEFAULT_NPM_REGISTRY.to_owned(),
                pip_index: DEFAULT_PIP_INDEX.to_owned(),
                pypi_json: DEFAULT_PYPI_JSON.to_owned(),
                cargo_registry: DEFAULT_CARGO_REGISTRY.to_owned(),
                go_proxy: DEFAULT_GO_PROXY.to_owned(),
                osv_api: DEFAULT_OSV_API.to_owned(),
            },
            overrides: BTreeMap::new(),
        }
    }
}

/// Invalid endpoint in the profile `[network]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkError {
    /// Field name, for example `github_api`.
    pub field: &'static str,
    /// Validation failure.
    pub message: String,
}

impl fmt::Display for NetworkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "network.{} = invalid endpoint: {}",
            self.field, self.message
        )
    }
}

impl std::error::Error for NetworkError {}

impl Network {
    /// Validates endpoint overrides and fills in public defaults.
    ///
    /// # Errors
    /// Returns [`NetworkError`] for malformed, non-HTTP(S), credential-bearing
    /// or non-loopback plain-HTTP endpoint URLs.
    pub fn resolve(config: &NetworkConfig) -> Result<Self, NetworkError> {
        let mut network = Self::default();
        let pairs: [(&'static str, &Option<String>); 7] = [
            ("github_api", &config.github_api),
            ("npm_registry", &config.npm_registry),
            ("pip_index", &config.pip_index),
            ("pypi_json", &config.pypi_json),
            ("cargo_registry", &config.cargo_registry),
            ("go_proxy", &config.go_proxy),
            ("osv_api", &config.osv_api),
        ];
        for (field, value) in pairs {
            let Some(value) = value.as_deref() else {
                continue;
            };
            let normalized = normalize_endpoint(field, value)?;
            set_endpoint(&mut network.endpoints, field, &normalized);
            network.overrides.insert(field, normalized);
        }
        Ok(network)
    }

    /// GitHub API base URL.
    #[must_use]
    pub fn github_api(&self) -> &str {
        &self.endpoints.github_api
    }

    /// Joins a path onto the GitHub API base URL.
    #[must_use]
    pub fn github_url(&self, path: &str) -> String {
        join_url(&self.endpoints.github_api, path)
    }

    /// crates.io crate metadata URL.
    #[must_use]
    pub fn cargo_crate_url(&self, crate_name: &str) -> String {
        join_url(
            &self.endpoints.cargo_registry,
            &format!("crates/{crate_name}"),
        )
    }

    /// Go module proxy `@latest` URL for an escaped module path.
    #[must_use]
    pub fn go_latest_url(&self, escaped_module: &str) -> String {
        join_url(
            &self.endpoints.go_proxy,
            &format!("{escaped_module}/@latest"),
        )
    }

    /// `PyPI` JSON metadata URL for a package.
    #[must_use]
    pub fn pypi_json_url(&self, package: &str) -> String {
        join_url(&self.endpoints.pypi_json, &format!("{package}/json"))
    }

    /// Explicit npm registry override, when configured.
    #[must_use]
    pub fn npm_registry_override(&self) -> Option<&str> {
        self.overrides.get("npm_registry").map(String::as_str)
    }

    /// Explicit Python index override, when configured.
    #[must_use]
    pub fn pip_index_override(&self) -> Option<&str> {
        self.overrides.get("pip_index").map(String::as_str)
    }

    /// Explicit Go proxy override, when configured.
    #[must_use]
    pub fn go_proxy_override(&self) -> Option<&str> {
        self.overrides.get("go_proxy").map(String::as_str)
    }

    /// Environment variables to pass to an npm command for configured mirrors.
    #[must_use]
    pub fn npm_env(&self) -> Vec<(&'static str, &str)> {
        self.npm_registry_override()
            .map_or_else(Vec::new, |registry| vec![("npm_config_registry", registry)])
    }

    /// Environment variables to pass to pip or pipx for a configured index.
    #[must_use]
    pub fn pip_env(&self) -> Vec<(&'static str, &str)> {
        self.pip_index_override()
            .map_or_else(Vec::new, |index| vec![("PIP_INDEX_URL", index)])
    }

    /// Environment variables to pass to Go commands for a configured proxy.
    #[must_use]
    pub fn go_env(&self) -> Vec<(&'static str, &str)> {
        self.go_proxy_override()
            .map_or_else(Vec::new, |proxy| vec![("GOPROXY", proxy)])
    }
}

/// Assigns one resolved endpoint field.
fn set_endpoint(endpoints: &mut EffectiveEndpoints, field: &str, value: &str) {
    match field {
        "github_api" => value.clone_into(&mut endpoints.github_api),
        "npm_registry" => value.clone_into(&mut endpoints.npm_registry),
        "pip_index" => value.clone_into(&mut endpoints.pip_index),
        "pypi_json" => value.clone_into(&mut endpoints.pypi_json),
        "cargo_registry" => value.clone_into(&mut endpoints.cargo_registry),
        "go_proxy" => value.clone_into(&mut endpoints.go_proxy),
        "osv_api" => value.clone_into(&mut endpoints.osv_api),
        _ => {}
    }
}

/// Joins a base URL and a path with exactly one slash.
#[must_use]
pub fn join_url(base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

/// Validates and normalizes one endpoint URL.
fn normalize_endpoint(field: &'static str, value: &str) -> Result<String, NetworkError> {
    let trimmed = value.trim();
    let fail = |message: &str| NetworkError {
        field,
        message: message.to_owned(),
    };
    if trimmed.is_empty() {
        return Err(fail("URL is empty"));
    }
    if trimmed
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(fail("URL contains whitespace or control characters"));
    }
    let lower = trimmed.to_ascii_lowercase();
    let (scheme, rest) = if lower.starts_with("https://") {
        ("https", &trimmed[8..])
    } else if lower.starts_with("http://") {
        ("http", &trimmed[7..])
    } else {
        return Err(fail("URL must start with https://"));
    };
    if rest.contains('?') || rest.contains('#') {
        return Err(fail("URL must not contain a query or fragment"));
    }
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.is_empty() {
        return Err(fail("URL must contain a host"));
    }
    if authority.contains('@') {
        return Err(fail("URL must not embed credentials"));
    }
    let host = host_of(authority);
    if host.is_empty() {
        return Err(fail("URL must contain a host"));
    }
    if scheme == "http" && !is_loopback(host) {
        return Err(fail(
            "plain http:// is only allowed for localhost; use https://",
        ));
    }
    Ok(trimmed.trim_end_matches('/').to_owned())
}

/// Extracts the host portion from a URL authority (without userinfo).
fn host_of(authority: &str) -> &str {
    if let Some(rest) = authority.strip_prefix('[') {
        return rest.split(']').next().unwrap_or_default();
    }
    authority.split(':').next().unwrap_or_default()
}

/// Whether a host is a loopback address.
fn is_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "::1"
        || host.eq_ignore_ascii_case("localhost.")
}

/// Builds a ureq agent with proxy environment/system settings applied.
#[must_use]
pub fn agent(timeout: Duration) -> ureq::Agent {
    agent_config(timeout, true)
}

/// Builds a ureq agent that returns non-success responses without errors.
#[must_use]
pub fn agent_status(timeout: Duration) -> ureq::Agent {
    agent_config(timeout, false)
}

/// Shared agent configuration.
fn agent_config(timeout: Duration, status_as_error: bool) -> ureq::Agent {
    let timeout = crate::timeouts::http_timeout(timeout);
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(status_as_error)
        .proxy(ureq::Proxy::try_from_env())
        .build();
    ureq::Agent::new_with_config(config)
}

/// Builds an agent with an explicit proxy; used by tests to verify routing.
#[cfg(test)]
pub(crate) fn agent_with_proxy(timeout: Duration, proxy: ureq::Proxy) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .proxy(Some(proxy))
        .build();
    ureq::Agent::new_with_config(config)
}

/// Injects a proxy into an existing test agent.
#[cfg(test)]
pub(crate) fn proxy_from_url(url: &str) -> ureq::Proxy {
    ureq::Proxy::new(url).expect("test proxy URL is valid")
}

/// Human-readable summary of effective proxy environment settings.
#[must_use]
pub fn proxy_summary() -> String {
    proxy_summary_from(&|name| std::env::var(name).ok(), system_proxy().as_deref())
}

/// Pure proxy summary used by tests.
fn proxy_summary_from<E: Fn(&str) -> Option<String> + ?Sized>(
    env: &E,
    system: Option<&str>,
) -> String {
    let mut parts = Vec::new();
    for name in [
        "ALL_PROXY",
        "all_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ] {
        if let Some(value) = env(name).filter(|value| !value.trim().is_empty()) {
            parts.push(format!("{name}={}", mask_proxy_url(value.trim())));
            break;
        }
    }
    if let Some(no_proxy) = env("NO_PROXY")
        .or_else(|| env("no_proxy"))
        .filter(|value| !value.trim().is_empty())
    {
        parts.push(format!("NO_PROXY={}", no_proxy.trim()));
    }
    if parts.is_empty()
        && let Some(server) = system.filter(|server| !server.trim().is_empty())
    {
        parts.push(format!("system={}", mask_proxy_url(server.trim())));
    }
    if parts.is_empty() {
        "none (direct connections)".to_owned()
    } else {
        parts.join("; ")
    }
}

/// Hides embedded credentials in a proxy URL for diagnostics.
fn mask_proxy_url(value: &str) -> String {
    let Some(scheme_end) = value.find("://") else {
        return value.to_owned();
    };
    let prefix = &value[..scheme_end + 3];
    let rest = &value[scheme_end + 3..];
    match rest.find('@') {
        Some(at) => format!("{prefix}***{}", &rest[at..]),
        None => value.to_owned(),
    }
}

/// Per-user Windows system proxy, when enabled in Internet Settings.
#[cfg(windows)]
fn system_proxy() -> Option<String> {
    use windows_registry::CURRENT_USER;

    let key = CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
        .ok()?;
    if key.get_u32("ProxyEnable").ok() != Some(1) {
        return None;
    }
    key.get_string("ProxyServer").ok()
}

/// Non-Windows platforms only use environment proxies.
#[cfg(not(windows))]
fn system_proxy() -> Option<String> {
    None
}

#[cfg(test)]
mod tests;
