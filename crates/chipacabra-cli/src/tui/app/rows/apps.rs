//! Application rows for the Apps section.

use std::collections::BTreeSet;

use chipacabra_app::keys::{unmanaged_as_update, unmanaged_key};
use chipacabra_app::{CheckResults, up_to_date_as_update, up_to_date_key, update_key};
use chipacabra_core::model::{AppUpdate, InstalledApp};

use super::{NO_SOURCE_PROVIDER, matches_name_or_package};
use crate::tui::i18n::{Locale, t, t_message};
use crate::tui::model::AppsSubTab;

/// One application row from the Apps section.
#[derive(Debug, Clone)]
pub(in crate::tui) struct AppRow {
    /// Stable uninstall key for managed or uninstallable unmanaged applications.
    pub key: Option<String>,
    /// Synthetic update used for details and uninstall.
    pub update: Option<AppUpdate>,
    /// Installed application.
    pub app: InstalledApp,
    /// Localization key for the display kind (`apps.kind*`).
    pub kind: &'static str,
    /// Provider or source label.
    pub source: String,
    /// Underlying provider name for chip styling.
    pub provider: String,
    /// Whether this application has a managed update source (false = No source).
    pub has_source: bool,
    /// Reason an application has no update source.
    pub reason: Option<String>,
    /// Source-offered version when the installed version is newer than the source.
    pub newer_than_source: Option<String>,
}

impl AppRow {
    /// Whether the application is covered by an update provider/rule.
    pub(in crate::tui) fn managed(&self) -> bool {
        self.has_source
    }

    /// Whether the row can be selected and uninstalled.
    pub(in crate::tui) fn uninstallable(&self) -> bool {
        self.key.is_some()
    }
}

/// Appends up-to-date host application rows.
fn push_up_to_date_rows(
    results: &CheckResults,
    needle: &str,
    provider_filters: &BTreeSet<String>,
    rows: &mut Vec<AppRow>,
) {
    for item in &results.up_to_date {
        if !provider_filters.is_empty() && !provider_filters.contains(&item.provider) {
            continue;
        }
        let update = up_to_date_as_update(item);
        let key = up_to_date_key(
            &item.provider,
            item.source.as_deref(),
            item.app.entry_id.as_str(),
        );
        let source = item.source.as_ref().map_or_else(
            || item.provider.clone(),
            |source| format!("{} · {source}", item.provider),
        );
        let kind = if item.newer_than_source.is_some() {
            "apps.kindNewerThanSource"
        } else {
            "apps.kindUpToDate"
        };
        if matches_name_or_package(
            needle,
            &item.app.name,
            item.source.as_deref().unwrap_or(&update.package),
        ) {
            rows.push(AppRow {
                key: Some(key),
                update: Some(update),
                app: item.app.clone(),
                kind,
                source,
                provider: item.provider.clone(),
                has_source: true,
                reason: None,
                newer_than_source: item.newer_than_source.clone(),
            });
        }
    }
}

/// Appends installed WSL2 package rows.
fn push_wsl_app_rows(results: &CheckResults, needle: &str, rows: &mut Vec<AppRow>) {
    for update in &results.wsl_packages {
        let key = update_key(update);
        let distro = update.scope.wsl_distro().unwrap_or("WSL");
        let manager = update.source.as_deref().unwrap_or(&update.provider);
        let source = format!("wsl:{distro} · {manager}");
        let has_update = results
            .updates
            .iter()
            .chain(&results.skipped)
            .any(|candidate| update_key(candidate) == key);
        let kind = if has_update {
            "apps.kindWslUpdate"
        } else {
            "apps.kindWslPackage"
        };
        if matches_name_or_package(needle, &update.app.name, &update.package) {
            rows.push(AppRow {
                key: Some(key),
                update: Some(update.clone()),
                app: update.app.clone(),
                kind,
                source,
                provider: "wsl".to_owned(),
                has_source: true,
                reason: None,
                newer_than_source: None,
            });
        }
    }
}

/// Appends installed Linux system package rows.
fn push_system_app_rows(results: &CheckResults, needle: &str, rows: &mut Vec<AppRow>) {
    for update in &results.system_packages {
        let key = update_key(update);
        let manager = update.source.as_deref().unwrap_or(&update.provider);
        let source = format!("linux \u{00b7} {manager}");
        let has_update = results
            .updates
            .iter()
            .chain(&results.skipped)
            .any(|candidate| update_key(candidate) == key);
        let kind = if has_update {
            "apps.kindSystemUpdate"
        } else {
            "apps.kindSystemPackage"
        };
        if matches_name_or_package(needle, &update.app.name, &update.package) {
            rows.push(AppRow {
                key: Some(key),
                update: Some(update.clone()),
                app: update.app.clone(),
                kind,
                source,
                provider: "linux".to_owned(),
                has_source: true,
                reason: None,
                newer_than_source: None,
            });
        }
    }
}

/// Appends unmanaged application rows without an update source.
fn push_unmanaged_rows(
    results: &CheckResults,
    needle: &str,
    locale: Locale,
    rows: &mut Vec<AppRow>,
) {
    for app in &results.unmanaged {
        let reason_msg = chipacabra_core::ops::unmanaged_reason_message(app);
        let reason = t_message(locale, &reason_msg);
        let source = app
            .publisher
            .clone()
            .unwrap_or_else(|| t(locale, "apps.kindNoSource").to_owned());
        let kind = "apps.kindNoSource";
        let can_remove = chipacabra_core::uninstall::plan::can_uninstall(app);
        if matches_name_or_package(needle, &app.name, "") {
            rows.push(AppRow {
                key: can_remove.then(|| unmanaged_key(app.entry_id.as_str())),
                update: can_remove.then(|| unmanaged_as_update(app)),
                app: app.clone(),
                kind,
                source,
                provider: "unmanaged".to_owned(),
                has_source: false,
                reason: Some(reason),
                newer_than_source: None,
            });
        }
    }
}

/// Builds visible application rows respecting `AppsSubTab` and `provider_filters`.
pub(in crate::tui) fn app_rows(
    results: &CheckResults,
    filter: &str,
    sub_tab: AppsSubTab,
    provider_filters: &BTreeSet<String>,
    locale: Locale,
) -> Vec<AppRow> {
    let needle = filter.to_lowercase();
    let mut rows = Vec::new();
    let no_filter = provider_filters.is_empty();

    let has_host_provider = no_filter
        || provider_filters
            .iter()
            .any(|p| p != "wsl" && p != NO_SOURCE_PROVIDER);
    if matches!(sub_tab, AppsSubTab::All | AppsSubTab::UpToDate) && has_host_provider {
        push_up_to_date_rows(results, &needle, provider_filters, &mut rows);
    }

    let show_wsl = matches!(sub_tab, AppsSubTab::All | AppsSubTab::Wsl)
        && (no_filter || provider_filters.contains("wsl"));
    if show_wsl {
        push_wsl_app_rows(results, &needle, &mut rows);
    }

    let show_system = matches!(sub_tab, AppsSubTab::All | AppsSubTab::Wsl)
        && (no_filter || provider_filters.contains("linux"));
    if show_system {
        push_system_app_rows(results, &needle, &mut rows);
    }

    let show_unmanaged = matches!(sub_tab, AppsSubTab::All | AppsSubTab::Unmanaged)
        && (no_filter || provider_filters.contains(NO_SOURCE_PROVIDER));
    if show_unmanaged {
        push_unmanaged_rows(results, &needle, locale, &mut rows);
    }

    rows
}
