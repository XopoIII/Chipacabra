//! Deterministic sort modes for the Updates and System tables.

use std::cmp::Ordering;

use chipacabra_core::model::AppUpdate;

/// Sort mode cycled by the `S` key in Updates and System.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum UpdateSortMode {
    /// Backend provider priority and name order.
    #[default]
    Default,
    /// Normalized display name.
    Name,
    /// Installed version string, unknown last.
    Installed,
    /// Available version string.
    Available,
    /// Provider and source detail.
    Provider,
    /// Install date, newest first, unknown last.
    InstallDate,
    /// Last Chipacabra update, newest first, unknown last.
    LastUpdated,
}

impl UpdateSortMode {
    /// Next sort mode in the deterministic cycle.
    pub(super) fn next(self) -> Self {
        match self {
            Self::Default => Self::Name,
            Self::Name => Self::Installed,
            Self::Installed => Self::Available,
            Self::Available => Self::Provider,
            Self::Provider => Self::InstallDate,
            Self::InstallDate => Self::LastUpdated,
            Self::LastUpdated => Self::Default,
        }
    }

    /// Translation key for the status label.
    pub(super) fn label_key(self) -> &'static str {
        match self {
            Self::Default => "updates.sort.default",
            Self::Name => "updates.sort.name",
            Self::Installed => "updates.sort.installed",
            Self::Available => "updates.sort.available",
            Self::Provider => "updates.sort.provider",
            Self::InstallDate => "updates.sort.installDate",
            Self::LastUpdated => "updates.sort.lastUpdated",
        }
    }
}

fn text(left: &str, right: &str) -> Ordering {
    left.to_lowercase().cmp(&right.to_lowercase())
}

fn optional_asc(left: Option<&str>, right: Option<&str>) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => text(left, right),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn optional_desc(left: Option<&str>, right: Option<&str>) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => text(right, left),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Compares two updates for the requested sort mode.
///
/// Missing values always sort last and ties fall back to name, package, provider
/// and entry id, so output stays deterministic.
pub(super) fn compare_updates(
    left: &AppUpdate,
    right: &AppUpdate,
    mode: UpdateSortMode,
) -> Ordering {
    if mode == UpdateSortMode::Default {
        return Ordering::Equal;
    }
    let primary = match mode {
        UpdateSortMode::Default => Ordering::Equal,
        UpdateSortMode::Name => text(&left.app.name, &right.app.name),
        UpdateSortMode::Installed => optional_asc(
            left.app
                .version
                .as_ref()
                .map(ToString::to_string)
                .as_deref(),
            right
                .app
                .version
                .as_ref()
                .map(ToString::to_string)
                .as_deref(),
        ),
        UpdateSortMode::Available => text(&left.available, &right.available),
        UpdateSortMode::Provider => text(&left.provider, &right.provider).then_with(|| {
            text(
                left.source.as_deref().unwrap_or(""),
                right.source.as_deref().unwrap_or(""),
            )
        }),
        UpdateSortMode::InstallDate => optional_desc(
            left.app.meta.install_date.as_deref(),
            right.app.meta.install_date.as_deref(),
        ),
        UpdateSortMode::LastUpdated => {
            match (left.app.meta.last_updated, right.app.meta.last_updated) {
                (Some(left), Some(right)) => right.cmp(&left),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
        }
    };
    primary
        .then_with(|| text(&left.app.name, &right.app.name))
        .then_with(|| text(&left.package, &right.package))
        .then_with(|| text(&left.provider, &right.provider))
        .then_with(|| left.app.entry_id.cmp(&right.app.entry_id))
}

#[cfg(test)]
mod tests {
    use super::{UpdateSortMode, compare_updates};
    use chipacabra_core::model::{
        AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
        Scope,
    };
    use chipacabra_core::version::AppVersion;

    fn update(package: &str, name: &str, version: &str) -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new(format!("test:{package}")),
                name: name.to_owned(),
                publisher: None,
                version: Some(AppVersion::parse(version)),
                reported_versions: ReportedVersions::default(),
                source: InstallSource::PackageManager,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta::default(),
            },
            package: package.to_owned(),
            available: "2.0".to_owned(),
            provider: "winget".to_owned(),
            source: None,
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        }
    }

    #[test]
    fn cycles_through_every_mode() {
        let mut mode = UpdateSortMode::Default;
        for _ in 0..7 {
            mode = mode.next();
        }
        assert_eq!(mode, UpdateSortMode::Default);
        assert_eq!(UpdateSortMode::Name.next(), UpdateSortMode::Installed);
    }

    #[test]
    fn sorts_missing_dates_last_and_breaks_ties_deterministically() {
        let mut first = update("a", "Alpha", "1.0");
        first.app.meta.last_updated = Some(100);
        let mut second = update("b", "Beta", "0.9");
        second.app.meta.last_updated = Some(200);
        let third = update("c", "Gamma", "3.0");
        let mut updates = [third.clone(), first.clone(), second.clone()];
        updates.sort_by(|left, right| compare_updates(left, right, UpdateSortMode::LastUpdated));
        assert_eq!(
            updates
                .iter()
                .map(|update| update.package.as_str())
                .collect::<Vec<_>>(),
            ["b", "a", "c"]
        );
        updates.sort_by(|left, right| compare_updates(left, right, UpdateSortMode::Installed));
        assert_eq!(updates[0].package, "b");
        assert_eq!(updates[2].package, "c");
        assert_eq!(
            compare_updates(&first, &second, UpdateSortMode::Default),
            std::cmp::Ordering::Equal
        );
    }
}
