//! Managed applications that have no offered update.

use std::collections::BTreeSet;

use crate::config::Profile;
use crate::model::{AppUpdate, InstalledApp};
use crate::scan::normalize;

/// Installed application covered by a source, with no newer version offered.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpToDateApp {
    /// Installed application as discovered.
    pub app: InstalledApp,
    /// Provider or source family covering the application.
    pub provider: String,
    /// Provider-specific package id or repository, when known.
    pub source: Option<String>,
    /// Version offered by the source when it is older than the installed app.
    ///
    /// Such offers are withheld to avoid a downgrade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newer_than_source: Option<String>,
}

/// Builds the up-to-date list from managed applications without offered updates.
pub(super) fn up_to_date_apps(
    profile: &Profile,
    apps: &[InstalledApp],
    updates: &[AppUpdate],
    skipped: &[AppUpdate],
    newer_than_source: &[AppUpdate],
    unmanaged: &[InstalledApp],
) -> Vec<UpToDateApp> {
    let unmanaged_names: BTreeSet<String> = unmanaged
        .iter()
        .map(|app| normalize::name(&app.name))
        .collect();
    let mut with_updates: BTreeSet<&str> = BTreeSet::new();
    for update in updates.iter().chain(skipped) {
        with_updates.insert(update.app.entry_id.as_str());
    }
    let mut newer_by_entry: std::collections::BTreeMap<&str, &str> =
        std::collections::BTreeMap::new();
    for update in newer_than_source {
        let entry = update.app.entry_id.as_str();
        let offered = update.available.as_str();
        let replace = newer_by_entry.get(entry).is_none_or(|existing| {
            crate::version::AppVersion::parse(existing) < crate::version::AppVersion::parse(offered)
        });
        if replace {
            newer_by_entry.insert(entry, offered);
        }
    }
    let mut result: Vec<UpToDateApp> = apps
        .iter()
        .filter(|app| {
            !unmanaged_names.contains(&normalize::name(&app.name))
                && !with_updates.contains(app.entry_id.as_str())
        })
        .map(|app| {
            let (provider, source) = managed_app_source(profile, app);
            UpToDateApp {
                app: app.clone(),
                provider,
                source,
                newer_than_source: newer_by_entry
                    .get(app.entry_id.as_str())
                    .map(|version| (*version).to_owned()),
            }
        })
        .collect();
    result.sort_by(|left, right| {
        normalize::name(&left.app.name)
            .cmp(&normalize::name(&right.app.name))
            .then_with(|| left.app.entry_id.cmp(&right.app.entry_id))
    });
    result
}

/// Provider and source identifier covering an installed application.
///
/// An explicit GitHub rule wins over platform provenance so a source the user
/// added is visible even when the app also came from a package manager.
pub fn managed_app_source(profile: &Profile, app: &InstalledApp) -> (String, Option<String>) {
    let normalized = normalize::name(&app.name);
    if let Some(rule) = profile.apps.iter().find(|rule| {
        rule.provider == "github"
            && rule.distro.is_none()
            && normalize::name(&rule.name) == normalized
    }) {
        return ("github".to_owned(), Some(rule.id.clone()));
    }
    if let Some(rule) = profile.apps.iter().find(|rule| {
        matches!(rule.provider.as_str(), "winget" | "msstore")
            && rule.distro.is_none()
            && (normalize::name(&rule.name) == normalized
                || normalize::coverage_key(&rule.name) == normalize::coverage_key(&app.name))
    }) {
        return (rule.provider.clone(), Some(rule.id.clone()));
    }
    if app.source == crate::model::InstallSource::WslPackage {
        return ("wsl".to_owned(), app.meta.ecosystem_package.clone());
    }
    if let Some(ecosystem) = &app.meta.ecosystem {
        return (ecosystem.clone(), app.meta.ecosystem_package.clone());
    }
    if let Some(repo) = crate::cli::known_repo_for_app(app) {
        return ("github".to_owned(), Some(repo.to_owned()));
    }
    if let Some(id) = crate::cli::direct_cli_id_for_app(app) {
        return ("cli".to_owned(), Some(id.to_owned()));
    }
    platform_app_source(app)
}

/// Platform provenance label for a managed application without a GitHub rule.
#[cfg(target_os = "macos")]
fn platform_app_source(app: &InstalledApp) -> (String, Option<String>) {
    use crate::model::InstallSource;

    if let Some(formula) = &app.meta.formula {
        return ("brew".to_owned(), Some(formula.clone()));
    }
    if let Some(cask) = &app.meta.cask_token {
        return ("brew".to_owned(), Some(cask.clone()));
    }
    if let Some(port) = &app.meta.macports_port {
        return ("macports".to_owned(), Some(port.clone()));
    }
    if app.source == InstallSource::MacAppStore || app.meta.adam_id.is_some() {
        return ("appstore".to_owned(), app.meta.bundle_id.clone());
    }
    if app.meta.sparkle_feed.is_some() {
        return ("sparkle".to_owned(), app.meta.bundle_id.clone());
    }
    if let Some(source) = crate::macos_apps::source_for(app) {
        return source.provider_source();
    }
    ("managed".to_owned(), None)
}

/// Windows packages without a GitHub rule are tracked through their manager.
#[cfg(windows)]
fn platform_app_source(app: &InstalledApp) -> (String, Option<String>) {
    if let Some(managed) = super::coverage::self_managed(app) {
        return (managed.provider.to_owned(), None);
    }
    if let Some((provider, source)) = crate::providers::roblox::managed_source(app) {
        return (provider.to_owned(), Some(source));
    }
    if let Some(package) = &app.meta.scoop_package {
        return ("scoop".to_owned(), Some(package.clone()));
    }
    if let Some(package) = &app.meta.chocolatey_package {
        return ("chocolatey".to_owned(), Some(package.clone()));
    }
    ("winget".to_owned(), None)
}

/// Linux packages without a GitHub rule are tracked through their origin.
#[cfg(target_os = "linux")]
fn platform_app_source(app: &InstalledApp) -> (String, Option<String>) {
    if let Some(id) = &app.meta.flatpak_id {
        return ("flatpak".to_owned(), Some(id.clone()));
    }
    if let Some(name) = &app.meta.snap_name {
        return ("snap".to_owned(), Some(name.clone()));
    }
    if let Some(package) = &app.meta.linux_package {
        return ("linux".to_owned(), Some(package.clone()));
    }
    ("managed".to_owned(), None)
}

/// Generic fallback for platforms without dedicated provenance metadata.
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn platform_app_source(_app: &InstalledApp) -> (String, Option<String>) {
    ("managed".to_owned(), None)
}
