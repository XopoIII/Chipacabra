//! Profile rules, execution context and asset platform helpers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::Scope;
use crate::policy::parse_date_days;
use crate::version::AppVersion;

/// Execution context requested for one profile rule.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExecutionContext {
    /// Install as the current user (the safe default).
    #[default]
    User,
    /// Require administrator or elevated privileges; never escalates silently.
    Elevated,
    /// Require a system-wide service context such as Windows SYSTEM or root.
    System,
}

impl ExecutionContext {
    /// Lowercase name used in profiles and previews.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Elevated => "elevated",
            Self::System => "system",
        }
    }

    /// Parses `user`, `elevated` or `system`.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "user" => Some(Self::User),
            "elevated" => Some(Self::Elevated),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

impl std::fmt::Display for ExecutionContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A single application rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    /// Display name of the installed application, as shown by `scan`.
    pub name: String,
    /// Provider identifier, for example `winget` or `github`.
    pub provider: String,
    /// Provider-specific package or repository identifier (`owner/repo` for github).
    pub id: String,
    /// Optional provider subtype, for example `cask` or `formula` for Homebrew rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Optional execution context; `None` means the safe `user` default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<ExecutionContext>,
    /// Release tag prefix for repositories that publish several products,
    /// for example `@scope/package@`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_prefix: Option<String>,
    /// Optional pinned version; updates are skipped while it is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
    /// Substring of the release asset to install, for example `-setup.exe`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// Arguments passed to the installer for a silent install.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub silent_args: Option<String>,
    /// Expected SHA-256 of the asset (hex), checked before running it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Offered versions to skip until a different version is released.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skip: Vec<String>,
    /// Offered versions to skip until a `YYYY-MM-DD` date (exclusive end).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skip_until: BTreeMap<String, String>,
    /// Whether only major-version updates are offered for this rule; overrides
    /// the global `[policy] major_only` setting when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major_only: Option<bool>,
    /// Whether unattended `--auto` runs may install updates for this rule.
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto: bool,
    /// Per-platform asset substrings keyed by `os-arch`, `os` or similar.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assets: BTreeMap<String, String>,
    /// WSL distribution targeted by the rule; absent means the host system.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distro: Option<String>,
}

/// Whether a rule with `distro` applies to an update in `scope`.
pub(super) fn scope_matches(distro: Option<&str>, scope: &Scope) -> bool {
    match scope {
        Scope::Host => distro.is_none(),
        Scope::Wsl {
            distro: update_distro,
        } => distro.is_none_or(|value| value == update_distro.as_str()),
    }
}

/// Serde helper that omits `false` flags.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde skip_serializing_if passes a reference"
)]
fn is_false(value: &bool) -> bool {
    !*value
}

/// Current operating system name used in asset keys.
pub fn platform_os() -> &'static str {
    std::env::consts::OS
}

/// Current CPU architecture name used in asset keys.
pub fn platform_arch() -> &'static str {
    std::env::consts::ARCH
}

/// Current `os-arch` asset key, for example `macos-aarch64`.
pub fn platform_key() -> String {
    format!("{}-{}", platform_os(), platform_arch())
}

impl AppRule {
    /// Asset substring for the current platform: exact `os-arch`, then `os`,
    /// then the legacy `asset` field.
    pub fn asset_pattern(&self) -> Option<&str> {
        let key = platform_key();
        self.assets
            .get(&key)
            .or_else(|| self.assets.get(platform_os()))
            .map(String::as_str)
            .or(self.asset.as_deref())
    }

    /// Whether `version` is skipped by this rule today.
    pub fn skips(&self, version: &str) -> bool {
        self.skips_at(version, crate::policy::today_days())
    }

    /// Whether `version` is skipped by this rule on `today_days` (Unix days).
    ///
    /// Permanent `skip` entries never expire; `skip_until` entries are
    /// exclusive at their `YYYY-MM-DD` end date so the version is offered
    /// again on that date.
    pub fn skips_at(&self, version: &str, today_days: i64) -> bool {
        let offered = AppVersion::parse(version);
        if self
            .skip
            .iter()
            .any(|skipped| AppVersion::parse(skipped) == offered)
        {
            return true;
        }
        self.skip_until.iter().any(|(skipped, until)| {
            AppVersion::parse(skipped) == offered
                && parse_date_days(until).is_some_and(|until_days| today_days < until_days)
        })
    }

    /// Latest active timed-skip end date for `version`, when present.
    pub fn skip_until_date(&self, version: &str, today_days: i64) -> Option<&str> {
        let offered = AppVersion::parse(version);
        self.skip_until
            .iter()
            .filter(|(skipped, _)| AppVersion::parse(skipped) == offered)
            .filter(|(_, until)| parse_date_days(until).is_some_and(|day| today_days < day))
            .map(|(_, until)| until.as_str())
            .max()
    }
}
