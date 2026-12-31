//! Upgrade plan for the macOS first-party release index provider.

use super::{
    UpgradePlan, mechanism_direct, verify_codesign_gatekeeper, verify_publisher_continuity,
    verify_sha256,
};
use crate::model::AppUpdate;

/// Plan for a first-party vendor release index on macOS.
pub(super) fn plan_firstparty(update: &AppUpdate) -> UpgradePlan {
    let source = format!("official {} release index", update.app.name);
    UpgradePlan {
        command: None,
        mechanism: mechanism_direct(&source),
        verification: vec![
            verify_sha256(false),
            verify_codesign_gatekeeper(),
            verify_publisher_continuity(),
        ],
        requires_admin: false,
    }
}
