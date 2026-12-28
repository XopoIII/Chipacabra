//! Audit logging of per-rule execution contexts during install batches.

use chipacabra_core::config::Profile;
use chipacabra_core::model::AppUpdate;
use chipacabra_core::oplog::OperationLog;
use chipacabra_core::unattended::{Privilege, context_available, provider_supports_context};

/// Records one item's requested context, provider support and active privilege.
pub(super) fn log_execution_context(
    profile: &Profile,
    update: &AppUpdate,
    label: &str,
    log: &mut Option<OperationLog>,
    privilege: Privilege,
) {
    let context = profile.execution_context_for_update(update);
    let supported = provider_supports_context(&update.provider, context);
    let available = context_available(context, privilege);
    if let Some(log) = log.as_mut() {
        log.record(&format!(
            "context {label}: {} (provider {}, supported {supported}, available {available}, active {})",
            context.as_str(),
            update.provider,
            privilege.as_str()
        ));
    }
}
