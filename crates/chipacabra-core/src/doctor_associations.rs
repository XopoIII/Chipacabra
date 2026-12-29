//! File-association diagnostics row for `cpc doctor`.

use super::Check;

/// Reports broken per-user file associations and cleanable dead handlers.
#[cfg(windows)]
pub(super) fn check_associations() -> Check {
    let report = crate::associations::report();
    let issues = report.issue_count();
    let dead = report.orphaned.len();
    if issues == 0 && dead == 0 {
        return Check::new(
            "associations",
            "File associations",
            "ok",
            format!(
                "{} user handler(s) checked; no dead associations found",
                report.handlers.len()
            ),
        );
    }
    let mut parts = Vec::new();
    if issues > 0 {
        parts.push(format!(
            "{issues} broken handler(s); run cpc associations for details"
        ));
    }
    if dead > 0 {
        parts.push(format!(
            "{dead} dead handler ProgID(s); clean them with cpc leftovers"
        ));
    }
    Check::new(
        "associations",
        "File associations",
        "warn",
        parts.join("; "),
    )
}

/// File-association diagnostics are Windows-only.
#[cfg(not(windows))]
pub(super) fn check_associations() -> Check {
    Check::new(
        "associations",
        "File associations",
        "ok",
        "not applicable on this platform",
    )
}
