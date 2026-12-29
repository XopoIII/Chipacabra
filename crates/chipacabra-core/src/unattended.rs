//! Unattended-run allow/block lists, execution contexts and privilege checks.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::config::{ExecutionContext, Profile};
use crate::model::AppUpdate;
use crate::policy::UpdateHints;
use crate::scan::normalize;

/// Default allow-list file name next to the active profile.
pub const INCLUDED_APPS_FILE: &str = "included_apps.txt";
/// Default block-list file name next to the active profile.
pub const EXCLUDED_APPS_FILE: &str = "excluded_apps.txt";

/// Error while loading plain-text unattended lists.
#[derive(Debug, thiserror::Error)]
pub enum ListError {
    /// A list file could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
}

/// Plain-text allow and block lists for unattended runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnattendedLists {
    /// Inspected include-list path.
    pub include_path: PathBuf,
    /// Inspected exclude-list path.
    pub exclude_path: PathBuf,
    /// Include patterns in file order.
    pub included: Vec<String>,
    /// Exclude patterns in file order.
    pub excluded: Vec<String>,
}

impl UnattendedLists {
    /// Default list paths next to `profile_path`.
    pub fn default_paths(profile_path: &Path) -> (PathBuf, PathBuf) {
        let dir = profile_path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        (dir.join(INCLUDED_APPS_FILE), dir.join(EXCLUDED_APPS_FILE))
    }

    /// Loads lists from explicit paths or from the profile directory.
    ///
    /// Missing default files are treated as empty lists; a missing explicit
    /// override or an unreadable file is an error.
    ///
    /// # Errors
    /// Returns [`ListError::Io`] when a file cannot be read.
    pub fn load(
        profile_path: &Path,
        include_override: Option<&Path>,
        exclude_override: Option<&Path>,
    ) -> Result<Self, ListError> {
        let (default_include, default_exclude) = Self::default_paths(profile_path);
        let include_path = include_override.map_or(default_include, Path::to_path_buf);
        let exclude_path = exclude_override.map_or(default_exclude, Path::to_path_buf);
        let included = load_patterns(&include_path, include_override.is_some())?;
        let excluded = load_patterns(&exclude_path, exclude_override.is_some())?;
        Ok(Self {
            include_path,
            exclude_path,
            included,
            excluded,
        })
    }

    /// First include pattern matching `update`, when any.
    pub fn included_match<'a>(&'a self, update: &AppUpdate) -> Option<&'a str> {
        self.included
            .iter()
            .find(|pattern| update_matches_pattern(pattern, update))
            .map(String::as_str)
    }

    /// First exclude pattern matching `update`, when any.
    pub fn excluded_match<'a>(&'a self, update: &AppUpdate) -> Option<&'a str> {
        self.excluded
            .iter()
            .find(|pattern| update_matches_pattern(pattern, update))
            .map(String::as_str)
    }
}

/// Parses list-file lines, trimming whitespace and skipping blank/comment lines.
pub fn parse_patterns(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Loads one list file; a missing default file is empty.
fn load_patterns(path: &Path, required: bool) -> Result<Vec<String>, ListError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(parse_patterns(&text)),
        Err(source) if !required && source.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(ListError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Whether `update` matches a name or package pattern (case-insensitive).
fn update_matches_pattern(pattern: &str, update: &AppUpdate) -> bool {
    wildcard_match(pattern, &update.app.name)
        || wildcard_match(pattern, &normalize::name(&update.app.name))
        || wildcard_match(pattern, &update.package)
}

/// Case-insensitive full-string wildcard match supporting `*` and `?`.
pub fn wildcard_match(pattern: &str, value: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let value: Vec<char> = value.to_lowercase().chars().collect();
    let (mut pi, mut vi) = (0, 0);
    let mut star = None;
    let mut mark = 0;
    while vi < value.len() {
        if pi < pattern.len() && (pattern[pi] == '?' || pattern[pi] == value[vi]) {
            pi += 1;
            vi += 1;
        } else if pi < pattern.len() && pattern[pi] == '*' {
            star = Some(pi);
            pi += 1;
            mark = vi;
        } else if let Some(index) = star {
            pi = index + 1;
            mark += 1;
            vi = mark;
        } else {
            return false;
        }
    }
    while pi < pattern.len() && pattern[pi] == '*' {
        pi += 1;
    }
    pi == pattern.len()
}

/// Privilege available to the current process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Privilege {
    /// Normal user privileges.
    User,
    /// Administrator, elevated token or cached sudo authorization.
    Elevated,
    /// Windows SYSTEM or Unix root.
    System,
}

impl Privilege {
    /// Lowercase name used in previews and logs.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Elevated => "elevated",
            Self::System => "system",
        }
    }
}

/// Detects the privilege available to the current process.
pub fn current_privilege() -> Privilege {
    #[cfg(windows)]
    {
        let username = std::env::var("USERNAME").ok();
        match crate::providers::process::run_command(
            "whoami",
            &["/groups"],
            std::time::Duration::from_secs(5),
        ) {
            Ok(output) if output.status.success() => {
                let text = crate::text::decode_console(&output.stdout);
                parse_windows_privilege(&text, username.as_deref())
            }
            _ => parse_windows_privilege("", username.as_deref()),
        }
    }
    #[cfg(target_os = "linux")]
    {
        if crate::linux_privilege::is_root() {
            Privilege::System
        } else if crate::linux_privilege::sudo_cached() {
            Privilege::Elevated
        } else {
            Privilege::User
        }
    }
    #[cfg(target_os = "macos")]
    {
        let uid = crate::providers::process::run_command(
            "id",
            &["-u"],
            std::time::Duration::from_secs(5),
        )
        .ok()
        .filter(|output| output.status.success())
        .map(|output| {
            crate::text::decode_console(&output.stdout)
                .trim()
                .to_owned()
        });
        if uid.as_deref() == Some("0") {
            Privilege::System
        } else if crate::providers::process::run_command(
            "sudo",
            &["-n", "true"],
            std::time::Duration::from_secs(5),
        )
        .is_ok_and(|output| output.status.success())
        {
            Privilege::Elevated
        } else {
            Privilege::User
        }
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        Privilege::User
    }
}

/// Parses `whoami /groups` output into a privilege level.
#[cfg(any(windows, test))]
fn parse_windows_privilege(text: &str, username: Option<&str>) -> Privilege {
    if username.is_some_and(|name| name.eq_ignore_ascii_case("SYSTEM")) || text.contains("S-1-5-18")
    {
        return Privilege::System;
    }
    if text.contains("S-1-16-12288") || text.contains("S-1-16-16384") {
        return Privilege::Elevated;
    }
    Privilege::User
}

/// Whether the current privilege satisfies `context`.
pub fn context_available(context: ExecutionContext, privilege: Privilege) -> bool {
    match context {
        ExecutionContext::User => true,
        ExecutionContext::Elevated => privilege != Privilege::User,
        ExecutionContext::System => privilege == Privilege::System,
    }
}

/// Validates the requested execution context before a provider update runs.
///
/// `user` is always allowed and preserves the previous behavior. `elevated`
/// and `system` fail with a clear error instead of escalating silently when
/// the provider does not support them or the required privilege is absent.
///
/// # Errors
/// Returns [`crate::providers::ProviderError`] when the context is unsupported
/// or the current process does not have the required privilege.
pub fn ensure_execution_context(
    profile: &Profile,
    update: &AppUpdate,
) -> Result<ExecutionContext, crate::providers::ProviderError> {
    let context = profile.execution_context_for_update(update);
    if context == ExecutionContext::User {
        return Ok(context);
    }
    if !provider_supports_context(&update.provider, context) {
        return Err(crate::providers::ProviderError::Unavailable(format!(
            "execution context {context} is not supported for provider {}",
            update.provider
        )));
    }
    let privilege = current_privilege();
    if !context_available(context, privilege) {
        let required = match context {
            ExecutionContext::Elevated => "administrator/elevated privileges",
            ExecutionContext::System => "Windows SYSTEM or root",
            ExecutionContext::User => "the current user",
        };
        return Err(crate::providers::ProviderError::Unauthorized(format!(
            "execution context {context} requires elevation with {required}; current privilege is {}",
            privilege.as_str()
        )));
    }
    Ok(context)
}

/// Whether `provider` can honor the requested execution context.
pub fn provider_supports_context(provider: &str, context: ExecutionContext) -> bool {
    if provider == "aur" {
        return false;
    }
    match context {
        ExecutionContext::User => true,
        ExecutionContext::Elevated => matches!(
            provider,
            "linux"
                | "snap"
                | "firmware"
                | "windows-update"
                | "drivers"
                | "macos-update"
                | "winget"
                | "msstore"
                | "chocolatey"
                | "macports"
                | "appstore"
                | "brew"
                | "flatpak-runtime"
        ),
        ExecutionContext::System => matches!(
            provider,
            "windows-update"
                | "drivers"
                | "winget"
                | "msstore"
                | "chocolatey"
                | "linux"
                | "snap"
                | "firmware"
                | "flatpak-runtime"
        ),
    }
}

/// Effective unattended decision for one offered update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoDecision {
    /// Whether the update may be installed unattended.
    pub eligible: bool,
    /// Allowlisting source (`toml` or `include-list`) when matched.
    pub source: Option<String>,
    /// Effective execution context.
    pub context: ExecutionContext,
    /// Whether the provider supports the requested context.
    pub context_supported: bool,
    /// Whether the current process satisfies the requested context.
    pub context_available: bool,
    /// Stable machine-friendly reason code.
    pub reason: String,
    /// Human-readable detail for previews and audit logs.
    pub detail: String,
}

/// Evaluates one update against lists, TOML rules, policy and context.
pub fn evaluate_update(
    profile: &Profile,
    lists: &UnattendedLists,
    update: &AppUpdate,
    hints: Option<&UpdateHints>,
    today_days: i64,
    privilege: Privilege,
) -> AutoDecision {
    let context = profile.execution_context_for_update(update);
    let context_supported = provider_supports_context(&update.provider, context);
    let context_satisfied = context_available(context, privilege);
    let mut decision = AutoDecision {
        eligible: false,
        source: None,
        context,
        context_supported,
        context_available: context_satisfied,
        reason: String::new(),
        detail: String::new(),
    };
    if update.provider == "aur" {
        "interactive-only".clone_into(&mut decision.reason);
        "AUR packages are built and reviewed in an interactive terminal session"
            .clone_into(&mut decision.detail);
        return decision;
    }
    if let Some(pattern) = lists.excluded_match(update) {
        "excluded".clone_into(&mut decision.reason);
        decision.detail = format!("excluded by pattern {pattern:?}");
        return decision;
    }
    let source_detail = if profile.has_auto_rule(update) {
        decision.source = Some("toml".to_owned());
        "auto = true rule".to_owned()
    } else if let Some(pattern) = lists.included_match(update) {
        decision.source = Some("include-list".to_owned());
        format!("included by pattern {pattern:?}")
    } else {
        "not-allowlisted".clone_into(&mut decision.reason);
        "no auto = true rule and no include-list match".clone_into(&mut decision.detail);
        return decision;
    };
    if profile.filters_major_only(update) {
        "major-only".clone_into(&mut decision.reason);
        "withheld by a major-only update filter".clone_into(&mut decision.detail);
        return decision;
    }
    if !crate::policy::allows_auto(&profile.policy, update, hints, today_days) {
        "policy".clone_into(&mut decision.reason);
        "blocked by [policy] cooldown or major-version limits".clone_into(&mut decision.detail);
        return decision;
    }
    if !context_supported {
        "context-unsupported".clone_into(&mut decision.reason);
        decision.detail = format!(
            "execution context {context} is not supported for provider {}",
            update.provider
        );
        return decision;
    }
    if !context_satisfied {
        "context-unavailable".clone_into(&mut decision.reason);
        decision.detail = match context {
            ExecutionContext::User => String::new(),
            ExecutionContext::Elevated => format!(
                "execution context elevated requires administrator/elevated privileges; current privilege is {}",
                privilege.as_str()
            ),
            ExecutionContext::System => format!(
                "execution context system requires Windows SYSTEM or root; current privilege is {}",
                privilege.as_str()
            ),
        };
        return decision;
    }
    decision.eligible = true;
    "allowed".clone_into(&mut decision.reason);
    decision.detail = source_detail;
    decision
}

#[cfg(test)]
mod tests;
