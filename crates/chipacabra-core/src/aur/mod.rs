//! Arch User Repository (AUR) updates delegated to an installed AUR helper.
//!
//! Chipacabra never builds AUR packages itself and never runs a helper
//! non-interactively. It checks outdated packages through the selected helper
//! and starts one interactive helper session for a batch of selected packages
//! or for the explicit all-AUR action.

pub mod helpers;
pub mod query;
pub mod rpc;
pub mod session;

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use crate::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, PackageSourceKind,
    ReportedVersions, Scope, VersionSource,
};
use crate::providers::{ProviderCheck, ProviderError, process};
use crate::version::AppVersion;

pub use helpers::{
    AurHelper, HelperSelection, detect_helpers, select_for_action, select_for_check,
};
pub use query::{AurUpdate, is_vcs_package, parse_query};
pub use session::{
    AurMode, AurOutcome, AurOutcomeKind, AurSession, SessionExit, format_command,
    summarize_outcomes,
};

/// Provider identifier stored in updates.
pub const PROVIDER_ID: &str = "aur";

/// Message returned when an AUR update is attempted outside a terminal session.
pub const INTERACTIVE_REQUIRED: &str =
    "AUR updates require an interactive terminal and the selected AUR helper";

/// Timeout for the `pacman -Qmq` foreign-package probe.
const FOREIGN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// Checks outdated AUR packages through the selected helper.
///
/// Returns no updates when no supported helper is installed.
#[must_use]
pub fn check(preferred: Option<&str>) -> ProviderCheck {
    #[cfg(target_os = "linux")]
    if let Err(error) = crate::linux_privilege::ensure_not_root() {
        return ProviderCheck::failed(error);
    }
    let Some(selection) = select_for_check(preferred) else {
        return ProviderCheck::default();
    };
    match query_updates(selection.helper) {
        Ok(items) => {
            let mut updates: Vec<AppUpdate> = items
                .into_iter()
                .map(|item| build_update(selection.helper, item))
                .collect();
            updates.sort_by(|left, right| {
                left.package
                    .cmp(&right.package)
                    .then_with(|| left.app.entry_id.cmp(&right.app.entry_id))
            });
            ProviderCheck {
                updates,
                ..ProviderCheck::default()
            }
        }
        Err(error) => ProviderCheck::failed(error),
    }
}

/// Runs the helper query and parses outdated AUR packages.
///
/// # Errors
/// Returns [`ProviderError`] when the helper cannot be started, times out, or
/// fails with a non-empty stderr and no parsable rows.
pub fn query_updates(helper: AurHelper) -> Result<Vec<AurUpdate>, ProviderError> {
    let output = helper.query()?;
    let updates = parse_query(&crate::text::decode_console(&output.stdout));
    if output.status.success() || !updates.is_empty() {
        return Ok(updates);
    }
    let stderr = crate::text::decode_console(&output.stderr);
    if stderr.trim().is_empty() {
        // Helpers exit non-zero with no rows when everything is current.
        return Ok(Vec::new());
    }
    Err(ProviderError::CommandFailed {
        program: format!("{} {}", helper.id(), helper.query_args().join(" ")),
        status: output.status.to_string(),
        stderr: stderr.trim().to_owned(),
    })
}

/// Re-queries pending AUR package names after a helper session.
///
/// # Errors
/// Returns [`ProviderError`] when the helper query fails.
pub fn pending_packages(helper: AurHelper) -> Result<BTreeSet<String>, ProviderError> {
    Ok(query_updates(helper)?
        .into_iter()
        .map(|item| item.package)
        .collect())
}

/// Lists names of foreign (not repository-owned) pacman packages.
///
/// Returns an empty list when pacman is unavailable or fails; callers treat
/// this as best-effort inventory metadata.
#[must_use]
pub fn foreign_packages() -> Vec<String> {
    let mut command = Command::new("pacman");
    command.args(["-Qmq"]).env("LC_ALL", "C");
    let Ok(output) = process::run(command, FOREIGN_TIMEOUT) else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let mut names: Vec<String> = crate::text::decode_console(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| crate::system::valid_package_name(line))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Classifies foreign package names as AUR, local or unknown.
#[must_use]
pub fn classify_foreign(names: &[String]) -> BTreeMap<String, PackageSourceKind> {
    rpc::classify_foreign(names)
}

/// Builds one update row for an outdated AUR package.
fn build_update(helper: AurHelper, item: AurUpdate) -> AppUpdate {
    let app = InstalledApp {
        entry_id: EntryId::new(format!("linux:aur:{}", item.package)),
        name: item.package.clone(),
        publisher: None,
        version: item.installed.as_deref().map(AppVersion::parse),
        reported_versions: ReportedVersions {
            installer: item.installed.clone(),
            executable: None,
        },
        source: InstallSource::SystemPackage,
        install: InstallInfo::default(),
        uninstall: None,
        meta: AppMeta {
            linux_package: Some(item.package.clone()),
            version_source: item
                .installed
                .as_ref()
                .map(|_| VersionSource::SystemManager),
            package_source: Some(PackageSourceKind::Aur),
            ..AppMeta::default()
        },
    };
    AppUpdate {
        app,
        package: item.package,
        available: item.available,
        provider: PROVIDER_ID.to_owned(),
        source: Some(helper.id().to_owned()),
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: Scope::Host,
        devel: item.devel,
    }
}

#[cfg(test)]
mod tests {
    use super::{PROVIDER_ID, build_update};
    use crate::aur::helpers::AurHelper;
    use crate::aur::query::AurUpdate;
    use crate::model::{PackageSourceKind, VersionSource};

    #[test]
    fn builds_aur_update_rows_with_source_and_devel_flag() {
        let update = build_update(
            AurHelper::Paru,
            AurUpdate {
                package: "foo-git".to_owned(),
                installed: Some("r1.abc-1".to_owned()),
                available: "r1.abc-1".to_owned(),
                devel: true,
            },
        );
        assert_eq!(update.provider, PROVIDER_ID);
        assert_eq!(update.source.as_deref(), Some("paru"));
        assert_eq!(update.app.entry_id.as_str(), "linux:aur:foo-git");
        assert_eq!(update.app.meta.package_source, Some(PackageSourceKind::Aur));
        assert_eq!(
            update.app.meta.version_source,
            Some(VersionSource::SystemManager)
        );
        assert!(update.devel);
        assert_eq!(update.available, "r1.abc-1");
    }
}
