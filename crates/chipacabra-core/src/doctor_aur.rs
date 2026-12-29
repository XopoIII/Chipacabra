//! Linux AUR helper diagnostics for `cpc doctor`.

use super::Check;

/// Reports which AUR helpers are installed and which one is selected.
pub(super) fn check_aur_helpers() -> Check {
    let installed = crate::aur::detect_helpers();
    let preferred = crate::gui_settings::load().aur_helper;
    if installed.is_empty() {
        return Check {
            id: "aur".to_owned(),
            label: "AUR helpers".to_owned(),
            status: "warn".to_owned(),
            detail: "none installed (optional: paru, yay or pikaur)".to_owned(),
        };
    }
    let selected =
        crate::aur::select_for_check(preferred.as_deref()).map(|selection| selection.helper);
    let detail = match selected {
        Some(helper) => format!(
            "{} installed; selected: {} (interactive only, not used unattended)",
            crate::aur::helpers::helper_list(&installed),
            helper.id()
        ),
        None => format!("{} installed", crate::aur::helpers::helper_list(&installed)),
    };
    Check {
        id: "aur".to_owned(),
        label: "AUR helpers".to_owned(),
        status: "ok".to_owned(),
        detail,
    }
}
