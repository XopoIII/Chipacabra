//! Upgrade plan entry for AUR packages updated by an interactive helper.

use crate::i18n::TextMessage;
use crate::model::AppUpdate;

use super::plan::{UpgradePlan, mechanism_delegated};

/// Plan for an AUR package updated by the selected helper in a terminal.
///
/// AUR packages are unverified user-submitted build scripts; the helper shows
/// the PKGBUILD and asks for confirmation inside its interactive session.
pub(super) fn plan_aur(update: &AppUpdate) -> UpgradePlan {
    let helper = update
        .source
        .as_deref()
        .filter(|source| crate::aur::AurHelper::parse(source).is_some())
        .unwrap_or("paru");
    let args = ["-S".to_owned(), update.package.clone()];
    UpgradePlan {
        command: Some(crate::aur::format_command(helper, &args)),
        mechanism: mechanism_delegated(helper),
        verification: vec![TextMessage::new(
            "plan.verify.aurHelperReview",
            "AUR PKGBUILD is reviewed inside the helper's interactive session (not verified by Chipacabra)",
        )],
        requires_admin: false,
    }
}
