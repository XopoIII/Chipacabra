//! Deciding which updates run through the elevated Windows helper.

use chipacabra_core::model::AppUpdate;

use super::InstallSummary;

/// Splits selected updates into elevated machine-wide work and direct
/// user-scope work.
pub(super) fn partition_updates(
    updates: &[AppUpdate],
    mode: Option<&str>,
) -> (Vec<AppUpdate>, Vec<AppUpdate>) {
    chipacabra_core::elevate::partition_updates(updates, mode)
}

/// Adds another batch summary into the combined result.
pub(super) fn merge_summary(into: &mut InstallSummary, other: InstallSummary) {
    into.succeeded = into.succeeded.saturating_add(other.succeeded);
    into.failed = into.failed.saturating_add(other.failed);
    into.cancelled |= other.cancelled;
    if other.log_path.is_some() {
        into.log_path = other.log_path;
    }
}
