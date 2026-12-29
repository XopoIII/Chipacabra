//! Interactive AUR helper sessions and post-session outcomes.
//!
//! AUR package updates are never executed non-interactively. A session is a
//! single helper invocation with the selected package names (or the explicit
//! all-AUR mode); the frontend attaches it to a terminal and reports the exit
//! status back.

use serde::{Deserialize, Serialize};

use crate::model::AppUpdate;
use crate::providers::ProviderError;

use super::helpers::AurHelper;

/// What a helper session should update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AurMode {
    /// Update exactly these already-installed AUR packages in one invocation.
    Selected(Vec<String>),
    /// Update every outdated AUR package (separate explicit action).
    All,
}

/// One validated helper invocation ready to run in a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AurSession {
    /// Helper that runs the session.
    pub helper: AurHelper,
    /// What the session updates.
    pub mode: AurMode,
    /// Arguments passed to the helper as separate argv entries.
    pub args: Vec<String>,
    /// Human-readable command preview.
    pub display: String,
}

impl AurSession {
    /// Builds a session updating the given package names.
    ///
    /// Names are validated, sorted and deduplicated so the helper receives one
    /// deterministic invocation.
    ///
    /// # Errors
    /// Returns [`ProviderError`] when the list is empty or contains an unsafe
    /// package name.
    pub fn selected(helper: AurHelper, packages: &[String]) -> Result<Self, ProviderError> {
        let mut names: Vec<String> = packages.iter().map(|name| name.trim().to_owned()).collect();
        names.sort();
        names.dedup();
        if names.is_empty() {
            return Err(ProviderError::Unavailable(
                "no AUR packages selected".to_owned(),
            ));
        }
        if let Some(bad) = names
            .iter()
            .find(|name| !crate::system::valid_package_name(name))
        {
            return Err(ProviderError::Unavailable(format!(
                "invalid AUR package name {bad:?}"
            )));
        }
        let args = helper.selected_args(&names);
        let display = format_command(helper.id(), &args);
        Ok(Self {
            helper,
            mode: AurMode::Selected(names),
            args,
            display,
        })
    }

    /// Builds the explicit "update all AUR" session.
    #[must_use]
    pub fn all(helper: AurHelper) -> Self {
        let args: Vec<String> = helper
            .all_args()
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect();
        let display = format_command(helper.id(), &args);
        Self {
            helper,
            mode: AurMode::All,
            args,
            display,
        }
    }

    /// Program name to execute.
    #[must_use]
    pub fn program(&self) -> &'static str {
        self.helper.id()
    }

    /// Package names requested by this session (empty for all-AUR mode).
    #[must_use]
    pub fn packages(&self) -> &[String] {
        match &self.mode {
            AurMode::Selected(names) => names,
            AurMode::All => &[],
        }
    }
}

/// Formats a command preview with shell-safe quoting.
#[must_use]
pub fn format_command(program: &str, args: &[String]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(program.to_owned());
    for arg in args {
        let safe = !arg.is_empty()
            && arg.chars().all(|character| {
                character.is_ascii_alphanumeric() || "-_./+=:@".contains(character)
            });
        if safe {
            parts.push(arg.clone());
        } else {
            parts.push(format!("'{}'", arg.replace('\'', "'\\''")));
        }
    }
    parts.join(" ")
}

/// How one requested AUR package ended after a helper session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AurOutcomeKind {
    /// The package is no longer reported as outdated.
    Updated,
    /// Still outdated; the user likely skipped it in the helper review.
    Pending,
    /// The session failed and the package is still outdated.
    Failed,
    /// The user cancelled the session.
    Cancelled,
}

/// Result for one package after a helper session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AurOutcome {
    /// Package name.
    pub package: String,
    /// Display name.
    pub name: String,
    /// Installed version before the session.
    pub from: Option<String>,
    /// Version offered before the session.
    pub to: String,
    /// Outcome kind.
    pub kind: AurOutcomeKind,
}

/// Computes per-package outcomes by comparing the requested updates with the
/// packages still reported as outdated after the session.
#[must_use]
pub fn summarize_outcomes(
    requested: &[AppUpdate],
    pending_after: &std::collections::BTreeSet<String>,
    exit_ok: bool,
    cancelled: bool,
) -> Vec<AurOutcome> {
    let mut outcomes: Vec<AurOutcome> = requested
        .iter()
        .map(|update| {
            let still_pending = pending_after.contains(&update.package);
            let kind = if !still_pending {
                AurOutcomeKind::Updated
            } else if cancelled {
                AurOutcomeKind::Cancelled
            } else if exit_ok {
                AurOutcomeKind::Pending
            } else {
                AurOutcomeKind::Failed
            };
            AurOutcome {
                package: update.package.clone(),
                name: update.app.name.clone(),
                from: update.app.version.as_ref().map(ToString::to_string),
                to: update.available.clone(),
                kind,
            }
        })
        .collect();
    outcomes.sort_by(|left, right| left.package.cmp(&right.package));
    outcomes
}

/// Exit status reported by the frontend that ran a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionExit {
    /// Whether the helper exited successfully.
    pub success: bool,
    /// Whether the user cancelled the session from the frontend.
    pub cancelled: bool,
}

impl SessionExit {
    /// Successful helper exit.
    #[must_use]
    pub const fn success() -> Self {
        Self {
            success: true,
            cancelled: false,
        }
    }

    /// Helper failed or exited non-zero.
    #[must_use]
    pub const fn failed() -> Self {
        Self {
            success: false,
            cancelled: false,
        }
    }

    /// User cancelled the session.
    #[must_use]
    pub const fn cancelled() -> Self {
        Self {
            success: false,
            cancelled: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AurMode, AurOutcomeKind, AurSession, SessionExit, summarize_outcomes};
    use crate::aur::helpers::AurHelper;
    use crate::model::{AppMeta, AppUpdate, EntryId};
    use crate::model::{
        InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope, VersionSource,
    };
    use crate::version::AppVersion;
    use std::collections::BTreeSet;

    fn update(package: &str) -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new(format!("linux:aur:{package}")),
                name: package.to_owned(),
                publisher: None,
                version: Some(AppVersion::parse("1.0-1")),
                reported_versions: ReportedVersions {
                    installer: Some("1.0-1".to_owned()),
                    executable: None,
                },
                source: InstallSource::SystemPackage,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta {
                    linux_package: Some(package.to_owned()),
                    version_source: Some(VersionSource::SystemManager),
                    ..AppMeta::default()
                },
            },
            package: package.to_owned(),
            available: "1.1-1".to_owned(),
            provider: "aur".to_owned(),
            source: Some("paru".to_owned()),
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        }
    }

    #[test]
    fn builds_one_selected_session_for_all_names() {
        let session = AurSession::selected(
            AurHelper::Yay,
            &["b".to_owned(), "a".to_owned(), "a".to_owned()],
        )
        .expect("valid names");
        assert_eq!(
            session.args,
            vec!["-S".to_owned(), "a".to_owned(), "b".to_owned()]
        );
        assert_eq!(session.display, "yay -S a b");
        assert_eq!(session.packages(), ["a", "b"]);
        assert!(AurSession::selected(AurHelper::Paru, &[]).is_err());
        assert!(AurSession::selected(AurHelper::Paru, &["-Syu".to_owned()]).is_err());
    }

    #[test]
    fn all_mode_is_a_separate_explicit_session() {
        let session = AurSession::all(AurHelper::Pikaur);
        assert_eq!(session.mode, AurMode::All);
        assert_eq!(session.display, "pikaur -Sua");
        assert_eq!(session.packages(), Vec::<String>::new());
        assert!(SessionExit::success().success);
    }

    #[test]
    fn summarizes_updated_pending_failed_and_cancelled() {
        let updates = vec![update("a"), update("b")];
        let pending = BTreeSet::from(["b".to_owned()]);
        let ok = summarize_outcomes(&updates, &pending, true, false);
        assert_eq!(ok[0].kind, AurOutcomeKind::Updated);
        assert_eq!(ok[1].kind, AurOutcomeKind::Pending);
        let failed = summarize_outcomes(&updates, &pending, false, false);
        assert_eq!(failed[1].kind, AurOutcomeKind::Failed);
        let cancelled = summarize_outcomes(&updates, &pending, false, true);
        assert_eq!(cancelled[1].kind, AurOutcomeKind::Cancelled);
    }
}
