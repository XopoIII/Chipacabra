//! Shared `--provider`, `--only` and `--exclude` filters for CLI commands.

use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::model::AppUpdate;
use clap::Args;

/// Filtering options shared by `check`, `upgrade` and `maintenance`.
///
/// `--provider` restricts the source, `--only` requires at least one matching
/// package/action id or provider id, and `--exclude` removes matches. Include
/// filters intersect; `--exclude` always wins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Args)]
pub(crate) struct UpdateFilter {
    /// Only consider updates/actions from these providers (repeatable).
    #[arg(long = "provider", value_name = "PROVIDER")]
    pub(crate) providers: Vec<String>,
    /// Only consider these package, action or provider ids (repeatable).
    #[arg(long = "only", value_name = "ID")]
    pub(crate) only: Vec<String>,
    /// Exclude these package, action or provider ids (repeatable).
    #[arg(long = "exclude", value_name = "ID")]
    pub(crate) exclude: Vec<String>,
}

fn clean_values(values: &[String]) -> impl Iterator<Item = &str> {
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
}

/// Normalizes provider and id values for case-insensitive comparisons.
fn normalized(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn provider_matches_update(update: &AppUpdate, needle: &str) -> bool {
    let needle = normalized(needle);
    if needle.is_empty() {
        return false;
    }
    let provider = normalized(&update.provider);
    if needle == provider {
        return true;
    }
    if let Some(distro) = update.scope.wsl_distro() {
        let distro = normalized(distro);
        return needle == "wsl"
            || needle == format!("wsl:{distro}")
            || needle == format!("{provider}:{distro}");
    }
    false
}

fn id_matches_update(update: &AppUpdate, needle: &str) -> bool {
    let needle = normalized(needle);
    if needle.is_empty() {
        return false;
    }
    normalized(&update.package) == needle || provider_matches_update(update, &needle)
}

fn provider_matches_action(action: &MaintenanceAction, needle: &str) -> bool {
    let needle = normalized(needle);
    if needle.is_empty() {
        return false;
    }
    let provider = normalized(&action.provider);
    if needle == provider {
        return true;
    }
    if let Some(target) = &action.target {
        let target = normalized(target);
        return needle == "wsl"
            || needle == format!("wsl:{target}")
            || needle == format!("{provider}:{target}");
    }
    false
}

fn id_matches_action(action: &MaintenanceAction, needle: &str) -> bool {
    let needle = normalized(needle);
    if needle.is_empty() {
        return false;
    }
    normalized(&action.id) == needle || provider_matches_action(action, &needle)
}

impl UpdateFilter {
    /// Whether any filter was supplied.
    pub(crate) fn is_active(&self) -> bool {
        clean_values(&self.providers).next().is_some()
            || clean_values(&self.only).next().is_some()
            || clean_values(&self.exclude).next().is_some()
    }

    /// Whether an update passes all filters.
    pub(crate) fn allows_update(&self, update: &AppUpdate) -> bool {
        if clean_values(&self.providers).next().is_some()
            && !clean_values(&self.providers).any(|value| provider_matches_update(update, value))
        {
            return false;
        }
        if clean_values(&self.only).next().is_some()
            && !clean_values(&self.only).any(|value| id_matches_update(update, value))
        {
            return false;
        }
        if clean_values(&self.exclude).any(|value| id_matches_update(update, value)) {
            return false;
        }
        true
    }

    /// Whether a maintenance action passes all filters.
    pub(crate) fn allows_maintenance(&self, action: &MaintenanceAction) -> bool {
        if clean_values(&self.providers).next().is_some()
            && !clean_values(&self.providers).any(|value| provider_matches_action(action, value))
        {
            return false;
        }
        if clean_values(&self.only).next().is_some()
            && !clean_values(&self.only).any(|value| id_matches_action(action, value))
        {
            return false;
        }
        if clean_values(&self.exclude).any(|value| id_matches_action(action, value)) {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::UpdateFilter;
    use chipacabra_core::maintenance::MaintenanceAction;
    use chipacabra_core::model::{
        AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
        Scope,
    };
    use chipacabra_core::version::AppVersion;

    fn update(package: &str, provider: &str, scope: Scope) -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new(format!("{provider}:{package}")),
                name: package.to_owned(),
                publisher: None,
                version: Some(AppVersion::parse("1.0")),
                reported_versions: ReportedVersions::default(),
                source: InstallSource::PackageManager,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta::default(),
            },
            package: package.to_owned(),
            available: "2.0".to_owned(),
            provider: provider.to_owned(),
            source: None,
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope,
            devel: false,
        }
    }

    fn action(id: &str, provider: &str, target: Option<&str>) -> MaintenanceAction {
        MaintenanceAction {
            id: id.to_owned(),
            provider: provider.to_owned(),
            target: target.map(str::to_owned),
            kind: "cache".to_owned(),
            title_key: String::new(),
            description_key: String::new(),
            command: None,
            paths: Vec::new(),
            path_details: Vec::new(),
            size_bytes: None,
            requires_admin: false,
        }
    }

    #[test]
    fn filters_updates_by_provider_package_and_wsl_scope() {
        let winget = update("7zip.7zip", "winget", Scope::Host);
        let wsl = update(
            "curl",
            "linux",
            Scope::Wsl {
                distro: "Ubuntu".to_owned(),
            },
        );
        let filter = UpdateFilter {
            providers: vec!["winget".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(filter.allows_update(&winget));
        assert!(!filter.allows_update(&wsl));

        let filter = UpdateFilter {
            providers: vec!["wsl".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(!filter.allows_update(&winget));
        assert!(filter.allows_update(&wsl));

        let filter = UpdateFilter {
            providers: vec!["linux:ubuntu".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(filter.allows_update(&wsl));

        let filter = UpdateFilter {
            only: vec!["7zip.7zip".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(filter.allows_update(&winget));
        assert!(!filter.allows_update(&wsl));

        let filter = UpdateFilter {
            only: vec!["winget".to_owned()],
            exclude: vec!["7zip.7zip".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(!filter.allows_update(&winget));
        assert!(!filter.allows_update(&wsl));
    }

    #[test]
    fn include_filters_intersect_and_exclude_wins() {
        let winget = update("7zip.7zip", "winget", Scope::Host);
        let brew = update("jq", "brew", Scope::Host);
        let filter = UpdateFilter {
            providers: vec!["winget".to_owned()],
            only: vec!["brew".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(!filter.allows_update(&winget));
        assert!(!filter.allows_update(&brew));

        let filter = UpdateFilter {
            only: vec!["jq".to_owned()],
            exclude: vec!["brew".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(!filter.allows_update(&brew));
        assert!(filter.is_active());
    }

    #[test]
    fn filters_maintenance_actions_by_id_and_provider() {
        let cleanup = action("brew.cleanup", "brew", None);
        let wsl = action("wsl.cache", "linux", Some("Ubuntu"));
        let filter = UpdateFilter {
            only: vec!["brew.cleanup".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(filter.allows_maintenance(&cleanup));
        assert!(!filter.allows_maintenance(&wsl));

        let filter = UpdateFilter {
            only: vec!["wsl:ubuntu".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(filter.allows_maintenance(&wsl));
        assert!(!filter.allows_maintenance(&cleanup));

        let filter = UpdateFilter {
            exclude: vec!["brew".to_owned()],
            ..UpdateFilter::default()
        };
        assert!(!filter.allows_maintenance(&cleanup));
        assert!(filter.allows_maintenance(&wsl));
    }
}
