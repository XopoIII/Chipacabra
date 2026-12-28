//! Personal profile (`apps.toml`) loading and saving.
//!
//! The profile is machine-local state: it describes which applications to
//! track, how to match them and which versions to pin. It is never committed
//! to the project repository.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::{AppUpdate, Scope};
use crate::scan::normalize;
use crate::version::AppVersion;

mod discovery;

pub use discovery::{
    DROPIN_DIR_NAME, IgnoredEntry, MergeConflict, ProfileDiagnostics, ProfileOrigin,
    ResolvedProfile, dropin_dir, inspect_profile, resolve_profile, resolve_profile_with,
};

/// A personal profile: which applications to track and how.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// Explicit mappings and overrides.
    #[serde(default)]
    pub apps: Vec<AppRule>,
    /// Optional automatic-update policy.
    #[serde(default, skip_serializing_if = "crate::policy::Policy::is_default")]
    pub policy: crate::policy::Policy,
    /// Optional machine-local mirrors and endpoint overrides.
    #[serde(
        default,
        skip_serializing_if = "crate::network::NetworkConfig::is_default"
    )]
    pub network: crate::network::NetworkConfig,
}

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
fn scope_matches(distro: Option<&str>, scope: &Scope) -> bool {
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

    /// Whether `version` is skipped by this rule.
    pub fn skips(&self, version: &str) -> bool {
        let offered = AppVersion::parse(version);
        self.skip
            .iter()
            .any(|skipped| AppVersion::parse(skipped) == offered)
    }
}

/// Error while loading a profile.
#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    /// The file could not be read.
    #[error("cannot read profile {path}: {source}")]
    Io {
        /// Path that failed.
        path: String,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// The file is not valid TOML or does not match the schema.
    #[error("cannot parse profile: {0}")]
    Parse(#[from] toml::de::Error),
    /// The profile could not be serialized or written.
    #[error("cannot write profile {path}: {source}")]
    Save {
        /// Path that failed.
        path: String,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// The profile could not be serialized.
    #[error("cannot serialize profile: {0}")]
    Serialize(#[from] toml::ser::Error),
    /// A profile file could not be expanded or parsed.
    #[error("cannot load profile {path}: {message}")]
    File {
        /// Path of the failing file.
        path: String,
        /// Underlying error description.
        message: String,
    },
    /// A `${NAME}` reference uses a variable that is not set.
    #[error("undefined environment variable {variable} in {context}")]
    UndefinedEnv {
        /// Missing variable name.
        variable: String,
        /// Profile field containing the reference.
        context: String,
    },
    /// A `${NAME}` reference is malformed.
    #[error("invalid environment expansion in {context}: {message}")]
    EnvSyntax {
        /// Profile field containing the reference.
        context: String,
        /// What is wrong with the reference.
        message: String,
    },
    /// The `[network]` endpoint overrides are invalid.
    #[error("{0}")]
    Network(#[from] crate::network::NetworkError),
}

impl Profile {
    /// Loads a profile from a TOML file.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the file cannot be read or parsed.
    pub fn load(path: &Path) -> Result<Self, ProfileError> {
        let text = std::fs::read_to_string(path).map_err(|source| ProfileError::Io {
            path: path.display().to_string(),
            source,
        })?;
        discovery::parse_profile_text(&text, &|name| std::env::var(name).ok())
    }

    /// Loads a profile, treating a missing file as an empty one.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the file exists but cannot be read or parsed.
    pub fn load_or_default(path: &Path) -> Result<Self, ProfileError> {
        if path.exists() {
            Self::load(path)
        } else {
            Ok(Self::default())
        }
    }

    /// Writes the profile as TOML.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the profile cannot be serialized or written.
    pub fn save(&self, path: &Path) -> Result<(), ProfileError> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent).map_err(|source| ProfileError::Save {
                path: path.display().to_string(),
                source,
            })?;
        }
        let text = toml::to_string_pretty(self)?;
        std::fs::write(path, text).map_err(|source| ProfileError::Save {
            path: path.display().to_string(),
            source,
        })
    }

    /// Finds a host rule by application name and provider.
    pub fn find(&self, name: &str, provider: &str) -> Option<&AppRule> {
        self.apps
            .iter()
            .find(|rule| rule.name == name && rule.provider == provider && rule.distro.is_none())
    }

    /// Whether `update`'s offered version is skipped by a profile rule.
    ///
    /// A rule applies when the provider matches and either the application
    /// name or the package id matches the update.
    pub fn skips_update(&self, update: &AppUpdate) -> bool {
        let offered = AppVersion::parse(&update.available);
        self.apps.iter().any(|rule| {
            rule.provider == update.provider
                && scope_matches(rule.distro.as_deref(), &update.scope)
                && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                    || rule.id.eq_ignore_ascii_case(&update.package))
                && rule
                    .skip
                    .iter()
                    .any(|skipped| AppVersion::parse(skipped) == offered)
        })
    }

    /// Whether `update` may be installed by an unattended `--auto` run.
    pub fn allows_auto(&self, update: &AppUpdate) -> bool {
        self.allows_auto_with(update, None, crate::policy::today_days())
    }

    /// Whether `update` may be installed automatically under policy hints.
    pub fn allows_auto_with(
        &self,
        update: &AppUpdate,
        hints: Option<&crate::policy::UpdateHints>,
        today_days: i64,
    ) -> bool {
        self.has_auto_rule(update)
            && crate::policy::allows_auto(&self.policy, update, hints, today_days)
    }

    /// Whether an `auto = true` profile rule matches `update`.
    pub fn has_auto_rule(&self, update: &AppUpdate) -> bool {
        self.apps.iter().any(|rule| {
            rule.auto
                && rule.provider == update.provider
                && scope_matches(rule.distro.as_deref(), &update.scope)
                && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                    || rule.id.eq_ignore_ascii_case(&update.package))
        })
    }

    /// Execution context of the rule matching `update`.
    ///
    /// An exact package-id match wins over a display-name match; when no
    /// matching rule sets a context the safe `user` default applies.
    pub fn execution_context_for_update(&self, update: &AppUpdate) -> ExecutionContext {
        let mut by_name = None;
        for rule in &self.apps {
            if rule.provider != update.provider
                || !scope_matches(rule.distro.as_deref(), &update.scope)
            {
                continue;
            }
            let id_match = rule.id.eq_ignore_ascii_case(&update.package);
            let name_match = normalize::name(&rule.name) == normalize::name(&update.app.name);
            if !id_match && !name_match {
                continue;
            }
            let Some(context) = rule.context else {
                continue;
            };
            if id_match {
                return context;
            }
            by_name.get_or_insert(context);
        }
        by_name.unwrap_or_default()
    }

    /// Remembers `update`'s offered version as skipped for this application.
    ///
    /// Existing rule fields are preserved; a new rule is created for
    /// provider-discovered updates.
    pub fn skip_update(&mut self, update: &AppUpdate) {
        let distro = update.scope.wsl_distro();
        let existing = self
            .apps
            .iter()
            .find(|rule| {
                rule.name == update.app.name
                    && rule.provider == update.provider
                    && rule.distro.as_deref() == distro
            })
            .cloned();
        let mut rule = existing.unwrap_or_else(|| AppRule {
            name: update.app.name.clone(),
            provider: update.provider.clone(),
            id: update.package.clone(),
            source: None,
            context: None,
            tag_prefix: None,
            pin: None,
            asset: None,
            silent_args: None,
            sha256: None,
            skip: Vec::new(),
            auto: false,
            assets: BTreeMap::new(),
            distro: distro.map(str::to_owned),
        });
        if rule.id.is_empty() {
            rule.id.clone_from(&update.package);
        }
        if !rule.skips(&update.available) {
            rule.skip.push(update.available.clone());
        }
        self.upsert(rule);
    }

    /// Removes one offered version from the skip lists of matching rules.
    ///
    /// Returns whether any rule changed.
    pub fn unskip_update(&mut self, update: &AppUpdate) -> bool {
        let offered = AppVersion::parse(&update.available);
        let mut changed = false;
        for rule in &mut self.apps {
            if rule.provider == update.provider
                && scope_matches(rule.distro.as_deref(), &update.scope)
                && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                    || rule.id.eq_ignore_ascii_case(&update.package))
            {
                let before = rule.skip.len();
                rule.skip
                    .retain(|skipped| AppVersion::parse(skipped) != offered);
                changed |= rule.skip.len() != before;
            }
        }
        changed
    }

    /// Clears skip lists for rules matching `package` by id (case-insensitive).
    ///
    /// Returns the number of rules changed.
    pub fn unskip_package(&mut self, package: &str) -> usize {
        let mut changed = 0;
        for rule in &mut self.apps {
            if rule.id.eq_ignore_ascii_case(package) && !rule.skip.is_empty() {
                rule.skip.clear();
                changed += 1;
            }
        }
        changed
    }

    /// Inserts a rule, replacing an existing rule with the same name, provider and scope.
    pub fn upsert(&mut self, rule: AppRule) {
        if let Some(existing) = self.apps.iter_mut().find(|existing| {
            existing.name == rule.name
                && existing.provider == rule.provider
                && existing.distro == rule.distro
        }) {
            *existing = rule;
        } else {
            self.apps.push(rule);
        }
    }
}

#[cfg(test)]
mod tests;
