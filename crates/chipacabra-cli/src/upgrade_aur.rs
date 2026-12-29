//! Formatting and execution helpers for interactive AUR helper sessions in `cpc upgrade`.

use std::process::Command;

use chipacabra_app::aur as aur_app;
use chipacabra_core::aur::{AurOutcomeKind, AurSession, SessionExit};
use chipacabra_core::model::AppUpdate;
use chipacabra_core::providers::ProviderError;

/// Runs the chosen helper attached to the calling terminal.
///
/// The helper keeps its own review, key import and sudo prompts; Chipacabra
/// neither captures nor persists its terminal output.
pub(crate) fn run_helper_in_terminal(session: &AurSession) -> Result<SessionExit, ProviderError> {
    let status = Command::new(session.program())
        .args(&session.args)
        .status()
        .map_err(|error| ProviderError::Unavailable(format!("{}: {error}", session.program())))?;
    if status.success() {
        Ok(SessionExit::success())
    } else {
        Ok(SessionExit::failed())
    }
}

/// Formats a per-package outcome kind for JSON output.
fn outcome_kind(kind: AurOutcomeKind) -> &'static str {
    match kind {
        AurOutcomeKind::Updated => "updated",
        AurOutcomeKind::Pending => "pending",
        AurOutcomeKind::Failed => "failed",
        AurOutcomeKind::Cancelled => "cancelled",
    }
}

/// Builds JSON result rows for one AUR helper session.
pub(crate) fn aur_result_rows(summary: &aur_app::AurSessionSummary) -> Vec<serde_json::Value> {
    summary
        .outcomes
        .iter()
        .map(|outcome| {
            serde_json::json!({
                "name": outcome.name,
                "package": outcome.package,
                "provider": "aur",
                "helper": summary.helper,
                "ok": outcome.kind == AurOutcomeKind::Updated,
                "kind": outcome_kind(outcome.kind),
                "error": (outcome.kind == AurOutcomeKind::Failed)
                    .then_some("AUR helper session did not update the package"),
                "blockers": Vec::<String>::new(),
                "elapsedMs": 0,
            })
        })
        .collect()
}

/// Builds JSON result rows for updates skipped because AUR needs a terminal.
pub(crate) fn aur_skipped_rows(updates: &[AppUpdate]) -> Vec<serde_json::Value> {
    updates
        .iter()
        .map(|update| {
            serde_json::json!({
                "name": update.app.name,
                "package": update.package,
                "provider": "aur",
                "ok": false,
                "kind": "skipped",
                "reason": "interactive-required",
                "error": "AUR updates require an interactive terminal (interactive-required)",
                "blockers": Vec::<String>::new(),
                "elapsedMs": 0,
            })
        })
        .collect()
}

/// Builds failed JSON rows when the helper could not be started or run.
pub(crate) fn aur_error_rows(updates: &[AppUpdate], error: &str) -> Vec<serde_json::Value> {
    updates
        .iter()
        .map(|update| {
            serde_json::json!({
                "name": update.app.name,
                "package": update.package,
                "provider": "aur",
                "ok": false,
                "kind": "failed",
                "error": error,
                "blockers": Vec::<String>::new(),
                "elapsedMs": 0,
            })
        })
        .collect()
}

/// Prints human-readable AUR session outcomes.
pub(crate) fn print_aur_outcomes(summary: &aur_app::AurSessionSummary) {
    for outcome in &summary.outcomes {
        let from = outcome.from.as_deref().unwrap_or("unknown");
        match outcome.kind {
            AurOutcomeKind::Updated => println!(
                "updated: {} ({from} -> {}) via {}",
                outcome.package, outcome.to, summary.helper
            ),
            AurOutcomeKind::Pending => println!(
                "still pending: {} (not updated by the helper)",
                outcome.package
            ),
            AurOutcomeKind::Failed => {
                eprintln!(
                    "failed: {} (still outdated after the helper session)",
                    outcome.package
                );
            }
            AurOutcomeKind::Cancelled => println!("cancelled: {}", outcome.package),
        }
    }
}
