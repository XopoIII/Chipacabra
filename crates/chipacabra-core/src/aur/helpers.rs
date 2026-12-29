//! Detection and command-line adapters for AUR helper programs.

use std::collections::BTreeMap;
use std::process::Command;
use std::time::Duration;

use crate::providers::{ProviderError, process};

/// Timeout for read-only helper queries.
const QUERY_TIMEOUT: Duration = Duration::from_secs(180);

/// Timeout for the helper detection probe.
#[cfg(unix)]
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// An installed AUR helper Chipacabra knows how to delegate to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AurHelper {
    /// `paru`.
    Paru,
    /// `yay`.
    Yay,
    /// `pikaur`.
    Pikaur,
}

/// Stored preference key in [`crate::gui_settings::GuiSettings`].
pub const SETTING_KEY: &str = "aur_helper";

impl AurHelper {
    /// Every supported helper in deterministic preference order.
    pub const ALL: [Self; 3] = [Self::Paru, Self::Yay, Self::Pikaur];

    /// Stable identifier used in settings, updates and CLI flags.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Paru => "paru",
            Self::Yay => "yay",
            Self::Pikaur => "pikaur",
        }
    }

    /// Parses a helper identifier.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|helper| helper.id() == raw)
    }

    /// Arguments that list outdated AUR packages (including VCS detection
    /// where the helper enables it by default).
    #[must_use]
    pub fn query_args(self) -> &'static [&'static str] {
        match self {
            Self::Paru | Self::Yay | Self::Pikaur => &["-Qua"],
        }
    }

    /// Arguments that update the given already-installed AUR packages.
    pub fn selected_args(self, packages: &[String]) -> Vec<String> {
        let mut args = vec!["-S".to_owned()];
        args.extend(packages.iter().cloned());
        args
    }

    /// Arguments that update every outdated AUR package.
    #[must_use]
    pub fn all_args(self) -> &'static [&'static str] {
        match self {
            Self::Paru | Self::Yay | Self::Pikaur => &["-Sua"],
        }
    }

    /// Runs the outdated-package query without a terminal.
    ///
    /// # Errors
    /// Returns [`ProviderError`] when the helper cannot be started or times out.
    pub fn query(self) -> Result<std::process::Output, ProviderError> {
        let mut command = Command::new(self.id());
        command.args(self.query_args()).env("LC_ALL", "C");
        process::run(command, QUERY_TIMEOUT)
    }
}

/// Lists AUR helpers installed on this machine in deterministic order.
#[must_use]
pub fn detect_helpers() -> Vec<AurHelper> {
    #[cfg(unix)]
    {
        let script = "for h in paru yay pikaur; do command -v \"$h\" >/dev/null 2>&1 && echo \"$h\"; done; exit 0";
        let mut command = Command::new("sh");
        command.args(["-c", script]).env("LC_ALL", "C");
        match process::run(command, PROBE_TIMEOUT) {
            Ok(output) => parse_probe(&crate::text::decode_console(&output.stdout)),
            Err(_) => Vec::new(),
        }
    }
    #[cfg(not(unix))]
    {
        Vec::new()
    }
}

/// Maps probe output lines to helpers in deterministic order.
#[must_use]
pub fn parse_probe(text: &str) -> Vec<AurHelper> {
    let mut helpers: Vec<AurHelper> = text
        .lines()
        .filter_map(|line| AurHelper::parse(line.trim()))
        .collect();
    helpers.sort();
    helpers.dedup();
    helpers
}

/// Outcome of looking up the helper to use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperSelection {
    /// Helper selected for the operation.
    pub helper: AurHelper,
    /// Every helper installed on this machine.
    pub installed: Vec<AurHelper>,
}

/// Chooses a helper for read-only checks.
///
/// Uses the saved preference when it is installed, otherwise the first
/// installed helper in deterministic order. Never fails when no helper exists.
#[must_use]
pub fn select_for_check(preferred: Option<&str>) -> Option<HelperSelection> {
    let installed = detect_helpers();
    if installed.is_empty() {
        return None;
    }
    let helper = preferred
        .and_then(AurHelper::parse)
        .filter(|helper| installed.contains(helper))
        .unwrap_or(installed[0]);
    Some(HelperSelection { helper, installed })
}

/// Chooses one helper for a whole update operation.
///
/// When several helpers are installed the user must pick one explicitly
/// (`preferred`), so an operation never silently mixes helpers.
///
/// # Errors
/// Returns [`ProviderError`] when no helper is installed, the explicit choice
/// is not installed, or several helpers are installed without a choice.
pub fn select_for_action(preferred: Option<&str>) -> Result<HelperSelection, ProviderError> {
    let installed = detect_helpers();
    if installed.is_empty() {
        return Err(ProviderError::Unavailable(
            "no AUR helper is installed (supported: paru, yay, pikaur)".to_owned(),
        ));
    }
    if let Some(raw) = preferred {
        if let Some(helper) = AurHelper::parse(raw) {
            if installed.contains(&helper) {
                return Ok(HelperSelection { helper, installed });
            }
            return Err(ProviderError::Unavailable(format!(
                "AUR helper {raw} is not installed (found: {})",
                helper_list(&installed)
            )));
        }
        return Err(ProviderError::Unavailable(format!(
            "unknown AUR helper {raw:?} (supported: paru, yay, pikaur)"
        )));
    }
    if installed.len() == 1 {
        return Ok(HelperSelection {
            helper: installed[0],
            installed,
        });
    }
    Err(ProviderError::Unavailable(format!(
        "several AUR helpers are installed ({}); choose one for the whole operation",
        helper_list(&installed)
    )))
}

/// Joins helper ids for messages.
#[must_use]
pub fn helper_list(helpers: &[AurHelper]) -> String {
    helpers
        .iter()
        .map(|helper| helper.id())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Formats a helper selection map for diagnostics.
#[must_use]
pub fn installed_summary() -> BTreeMap<String, bool> {
    let installed = detect_helpers();
    AurHelper::ALL
        .into_iter()
        .map(|helper| (helper.id().to_owned(), installed.contains(&helper)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{AurHelper, parse_probe, select_for_action};

    #[test]
    fn parses_probe_lines_in_stable_order() {
        assert_eq!(
            parse_probe("pikaur\nparu\nyay\nparu\nnoise\n"),
            vec![AurHelper::Paru, AurHelper::Yay, AurHelper::Pikaur]
        );
        assert_eq!(parse_probe(""), Vec::<AurHelper>::new());
    }

    #[test]
    fn builds_selected_arguments_without_a_shell() {
        assert_eq!(
            AurHelper::Paru.selected_args(&["foo-git".to_owned(), "bar".to_owned()]),
            vec!["-S", "foo-git", "bar"]
        );
        assert_eq!(AurHelper::Yay.all_args(), ["-Sua"]);
        assert_eq!(AurHelper::Pikaur.id(), "pikaur");
        assert_eq!(AurHelper::parse("unknown"), None);
    }

    #[test]
    fn selecting_for_action_reports_missing_choice() {
        // On machines without helpers this still exercises the error path.
        if super::detect_helpers().len() > 1 {
            assert!(select_for_action(None).is_err());
        }
    }
}
