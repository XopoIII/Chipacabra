//! Interactive AUR helper sessions orchestrated for CLI, TUI and GUI.
//!
//! Frontends split AUR updates out of the regular install batch, run repository
//! updates first, then hand one [`AurSession`] to a terminal runner (real TTY or
//! embedded PTY) and receive a verified per-package outcome summary.

use std::collections::BTreeSet;

use chipacabra_core::aur::{
    AurHelper, AurMode, AurOutcome, AurOutcomeKind, AurSession, HelperSelection, SessionExit,
    summarize_outcomes,
};
use chipacabra_core::model::AppUpdate;
use chipacabra_core::oplog::OperationLog;
use chipacabra_core::providers::ProviderError;
use chipacabra_core::state::HistoryEntry;
use serde::Serialize;

/// Summary of one interactive AUR helper session.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AurSessionSummary {
    /// Helper that ran.
    pub helper: String,
    /// Whether the session updated the whole AUR.
    pub all: bool,
    /// Per-package outcomes.
    pub outcomes: Vec<AurOutcome>,
    /// Path of the operation log, when one was created.
    pub log_path: Option<String>,
}

impl AurSessionSummary {
    /// Number of requested packages that are no longer outdated.
    #[must_use]
    pub fn updated(&self) -> usize {
        self.count(AurOutcomeKind::Updated)
    }

    /// Number of requested packages the user left pending in the helper.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.count(AurOutcomeKind::Pending)
    }

    /// Number of requested packages that failed.
    #[must_use]
    pub fn failed(&self) -> usize {
        self.count(AurOutcomeKind::Failed)
    }

    /// Whether the session was cancelled.
    #[must_use]
    pub fn cancelled(&self) -> bool {
        self.count(AurOutcomeKind::Cancelled) > 0
    }

    /// Counts outcomes of one kind.
    fn count(&self, kind: AurOutcomeKind) -> usize {
        self.outcomes
            .iter()
            .filter(|outcome| outcome.kind == kind)
            .count()
    }
}

/// Splits updates into AUR updates and regular updates, keeping order.
#[must_use]
pub fn split_updates(updates: &[AppUpdate]) -> (Vec<AppUpdate>, Vec<AppUpdate>) {
    updates
        .iter()
        .cloned()
        .partition(|update| update.provider == chipacabra_core::aur::PROVIDER_ID)
}

/// Returns the installed helpers so a frontend can offer a picker.
#[must_use]
pub fn installed_helpers() -> Vec<AurHelper> {
    chipacabra_core::aur::detect_helpers()
}

/// Resolves the helper for an update action using an explicit override,
/// the saved preference, or the only installed helper.
///
/// # Errors
/// Returns [`ProviderError`] when no helper is installed or several are
/// installed without an explicit or saved choice.
pub fn select_helper(explicit: Option<&str>) -> Result<HelperSelection, ProviderError> {
    let installed = installed_helpers();
    if installed.is_empty() {
        return chipacabra_core::aur::select_for_action(None);
    }
    if let Some(helper) = explicit {
        return chipacabra_core::aur::select_for_action(Some(helper));
    }
    let saved = chipacabra_core::gui_settings::load().aur_helper;
    let usable_saved =
        saved.filter(|raw| AurHelper::parse(raw).is_some_and(|helper| installed.contains(&helper)));
    chipacabra_core::aur::select_for_action(usable_saved.as_deref())
}

/// Saves the chosen helper in machine-local settings.
///
/// # Errors
/// Returns a message when the settings file cannot be written.
pub fn save_helper_preference(helper: AurHelper) -> Result<(), String> {
    let mut settings = chipacabra_core::gui_settings::load();
    settings.aur_helper = Some(helper.id().to_owned());
    chipacabra_core::gui_settings::save(&settings)
}

/// Builds one selected-update session for the given AUR updates.
///
/// # Errors
/// Returns [`ProviderError`] when the package list is empty or invalid.
pub fn selected_session(
    selection: &HelperSelection,
    updates: &[AppUpdate],
) -> Result<AurSession, ProviderError> {
    let names: Vec<String> = updates
        .iter()
        .filter(|update| update.provider == chipacabra_core::aur::PROVIDER_ID)
        .map(|update| update.package.clone())
        .collect();
    AurSession::selected(selection.helper, &names)
}

/// Builds the explicit "update all AUR" session.
#[must_use]
pub fn all_session(selection: &HelperSelection) -> AurSession {
    AurSession::all(selection.helper)
}

/// Refuses to run an AUR helper when the current process has root privileges.
///
/// # Errors
/// Returns [`ProviderError::Unavailable`] when running as root on Linux.
pub fn ensure_not_root() -> Result<(), ProviderError> {
    if is_root() {
        return Err(ProviderError::Unavailable(
            "refusing to run an AUR helper as root; run Chipacabra as the regular user".to_owned(),
        ));
    }
    Ok(())
}

/// Runs one interactive helper session through `runner`, then re-queries the
/// helper to determine what actually changed.
///
/// # Errors
/// Returns [`ProviderError`] when Chipacabra runs as root, the runner cannot
/// start the helper, or the session could not be recorded.
pub fn run_session<F>(
    session: &AurSession,
    requested: &[AppUpdate],
    runner: F,
) -> Result<AurSessionSummary, ProviderError>
where
    F: FnOnce(&AurSession) -> Result<SessionExit, ProviderError>,
{
    ensure_not_root()?;
    let mut log = OperationLog::create().ok();
    if let Some(log) = log.as_mut() {
        log.record(&format!(
            "start AUR session: {} ({} package(s))",
            session.display,
            requested.len()
        ));
    }
    let exit = match runner(session) {
        Ok(exit) => exit,
        Err(error) => {
            if let Some(log) = log.as_mut() {
                log.record(&format!("AUR session failed: {error}"));
            }
            return Err(error);
        }
    };
    let pending_after =
        chipacabra_core::aur::pending_packages(session.helper).unwrap_or_else(|_| {
            requested
                .iter()
                .map(|update| update.package.clone())
                .collect::<BTreeSet<String>>()
        });
    let outcomes = summarize_outcomes(requested, &pending_after, exit.success, exit.cancelled);
    if let Some(log) = log.as_mut() {
        log.record(&format!(
            "AUR session finished: success={} cancelled={}",
            exit.success, exit.cancelled
        ));
        for outcome in &outcomes {
            log.record(&format!(
                "{}: {:?} ({} -> {})",
                outcome.package,
                outcome.kind,
                outcome.from.as_deref().unwrap_or("unknown"),
                outcome.to
            ));
        }
    }
    record_history(&outcomes);
    Ok(AurSessionSummary {
        helper: session.helper.id().to_owned(),
        all: session.mode == AurMode::All,
        outcomes,
        log_path: log.as_ref().map(|log| log.path().display().to_string()),
    })
}

/// Whether AUR helpers would run with root privileges.
fn is_root() -> bool {
    #[cfg(target_os = "linux")]
    {
        chipacabra_core::linux_privilege::is_root()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Records an interactive AUR session in the machine operation history.
fn record_history(outcomes: &[AurOutcome]) {
    for outcome in outcomes {
        match outcome.kind {
            AurOutcomeKind::Updated => {
                let from = outcome.from.as_deref().unwrap_or("unknown");
                let detail = format!(
                    "updated {from} -> {} via AUR helper in an interactive session",
                    outcome.to
                );
                let entry = HistoryEntry::new(
                    "install",
                    &outcome.name,
                    Some(&outcome.package),
                    true,
                    detail,
                );
                let _ = chipacabra_core::state::append_history(&entry);
            }
            AurOutcomeKind::Failed => {
                let detail = format!(
                    "AUR helper session failed while updating {} (still outdated at {})",
                    outcome.package, outcome.to
                );
                let entry = HistoryEntry::new(
                    "install",
                    &outcome.name,
                    Some(&outcome.package),
                    false,
                    detail,
                );
                let _ = chipacabra_core::state::append_history(&entry);
            }
            AurOutcomeKind::Pending | AurOutcomeKind::Cancelled => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::split_updates;
    use chipacabra_core::model::{
        AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
        Scope,
    };

    fn update(provider: &str, package: &str) -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new(format!("{provider}:{package}")),
                name: package.to_owned(),
                publisher: None,
                version: None,
                reported_versions: ReportedVersions::default(),
                source: InstallSource::SystemPackage,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta::default(),
            },
            package: package.to_owned(),
            available: "2".to_owned(),
            provider: provider.to_owned(),
            source: None,
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        }
    }

    #[test]
    fn splits_aur_from_regular_updates_preserving_order() {
        let updates = vec![
            update("linux", "bash"),
            update("aur", "yay"),
            update("flatpak", "org.example.App"),
            update("aur", "paru"),
        ];
        let (aur, regular) = split_updates(&updates);
        assert_eq!(
            aur.iter().map(|u| u.package.as_str()).collect::<Vec<_>>(),
            ["yay", "paru"]
        );
        assert_eq!(
            regular
                .iter()
                .map(|u| u.package.as_str())
                .collect::<Vec<_>>(),
            ["bash", "org.example.App"]
        );
    }
}
