//! Provider check orchestration, split into host and WSL2 passes.

use std::collections::BTreeSet;

use crate::config::Profile;
use crate::model::{AppUpdate, InstalledApp};
use crate::scan;
use crate::scan::normalize;

use super::CheckReport;
use super::check_providers::{ProviderFilter, run_provider_stages};
#[cfg(windows)]
pub(super) use super::check_stages::extend;
#[cfg(windows)]
use super::github_provider;
use super::remove::provider_priority;
use super::unmanaged_apps_with_updates;
use super::up_to_date::up_to_date_apps;

/// Splits scanned apps into live entries and orphan names that must not get updates.
pub(super) fn split_inventory(apps: Vec<InstalledApp>) -> (Vec<InstalledApp>, BTreeSet<String>) {
    let live_names: BTreeSet<String> = apps
        .iter()
        .filter(|app| !app.meta.orphaned)
        .map(|app| normalize::name(&app.name))
        .collect();
    let orphan_names: BTreeSet<String> = apps
        .iter()
        .filter(|app| app.meta.orphaned)
        .map(|app| normalize::name(&app.name))
        .filter(|name| !live_names.contains(name))
        .collect();
    let live = apps.into_iter().filter(|app| !app.meta.orphaned).collect();
    (live, orphan_names)
}

/// Checks every configured provider against the scanned inventory.
pub fn check(profile: &Profile) -> CheckReport {
    check_with_progress(profile, |_, _| {})
}

/// Checks every configured provider, reporting the current stage and an
/// approximate percentage through `progress`.
///
/// Stage names reflect what is actually running on this system: Windows lists
/// winget, WSL and Windows Update drivers, macOS lists Homebrew, the Mac App
/// Store and Sparkle feeds.
pub fn check_with_progress<F>(profile: &Profile, mut progress: F) -> CheckReport
where
    F: FnMut(&str, u8),
{
    crate::timeouts::scope_check(&profile.timeouts, || {
        progress("Scanning installed applications", 4);
        let scanned = scan::installed_apps();
        progress("Looking for leftover files", 12);
        let leftovers = crate::leftovers::scan(&scanned);
        let (apps, orphan_names) = split_inventory(scanned);
        let github = profile.apps.iter().any(|rule| rule.provider == "github")
            || has_known_github_source(&apps);
        let direct_cli = has_direct_cli(&apps);
        let mut report = CheckReport {
            leftovers,
            ..CheckReport::default()
        };
        run_provider_stages(
            profile,
            &apps,
            github,
            direct_cli,
            true,
            ProviderFilter::All,
            &mut report,
            &mut progress,
        );
        progress("Listing installed system packages", 94);
        populate_system_packages(&mut report);
        progress("Combining results", 96);
        finalize_report(profile, &apps, &orphan_names, &mut report);
        enrich_osv(profile, &mut report);
        progress("Finishing up", 100);
        report
    })
}

/// Fills the Linux system package inventory when running on a Linux host.
fn populate_system_packages(report: &mut CheckReport) {
    #[cfg(target_os = "linux")]
    {
        report.system_packages = crate::providers::linux_system::installed_packages();
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = report;
    }
}

/// Checks every host provider, excluding WSL2 distributions and their rules.
///
/// Used by the GUI so installed host applications are shown before the slower
/// WSL2 background check finishes.
pub fn check_host_with_progress<F>(profile: &Profile, mut progress: F) -> CheckReport
where
    F: FnMut(&str, u8),
{
    crate::timeouts::scope_check(&profile.timeouts, || {
        progress("Scanning installed applications", 4);
        let scanned = scan::installed_apps();
        progress("Looking for leftover files", 12);
        let leftovers = crate::leftovers::scan(&scanned);
        let (apps, orphan_names) = split_inventory(scanned);
        let github = profile
            .apps
            .iter()
            .any(|rule| rule.provider == "github" && rule.distro.is_none())
            || has_known_github_source(&apps);
        let direct_cli = has_direct_cli(&apps);
        let mut report = CheckReport {
            leftovers,
            ..CheckReport::default()
        };
        run_provider_stages(
            profile,
            &apps,
            github,
            direct_cli,
            false,
            ProviderFilter::All,
            &mut report,
            &mut progress,
        );
        populate_system_packages(&mut report);
        progress("Combining results", 96);
        finalize_report(profile, &apps, &orphan_names, &mut report);
        enrich_osv(profile, &mut report);
        progress("Finishing up", 100);
        report
    })
}

/// Checks host application providers, excluding operating-system updates.
///
/// Used by the GUI so the Updates tab and system section finish independently.
pub fn check_host_apps_with_progress<F>(profile: &Profile, mut progress: F) -> CheckReport
where
    F: FnMut(&str, u8),
{
    crate::timeouts::scope_check(&profile.timeouts, || {
        progress("Scanning installed applications", 4);
        let scanned = scan::installed_apps();
        progress("Looking for leftover files", 12);
        let leftovers = crate::leftovers::scan(&scanned);
        let (apps, orphan_names) = split_inventory(scanned);
        let github = profile
            .apps
            .iter()
            .any(|rule| rule.provider == "github" && rule.distro.is_none())
            || has_known_github_source(&apps);
        let direct_cli = has_direct_cli(&apps);
        let mut report = CheckReport {
            leftovers,
            ..CheckReport::default()
        };
        run_provider_stages(
            profile,
            &apps,
            github,
            direct_cli,
            false,
            ProviderFilter::Application,
            &mut report,
            &mut progress,
        );
        populate_system_packages(&mut report);
        progress("Combining results", 96);
        finalize_report(profile, &apps, &orphan_names, &mut report);
        enrich_osv(profile, &mut report);
        progress("Finishing up", 100);
        report
    })
}

/// Checks operating-system update providers without scanning user apps.
pub fn check_system_with_progress<F>(profile: &Profile, mut progress: F) -> CheckReport
where
    F: FnMut(&str, u8),
{
    crate::timeouts::scope_check(&profile.timeouts, || {
        progress("Checking system updates", 10);
        let mut report = CheckReport::default();
        run_provider_stages(
            profile,
            &[],
            false,
            false,
            false,
            ProviderFilter::System,
            &mut report,
            &mut progress,
        );
        progress("Combining results", 96);
        combine_report(profile, &BTreeSet::new(), &mut report);
        enrich_osv(profile, &mut report);
        progress("Finishing up", 100);
        report
    })
}

/// Checks only WSL2 packages and WSL-scoped GitHub rules.
pub fn check_wsl(profile: &Profile) -> CheckReport {
    check_wsl_with_progress(profile, |_, _| {})
}

/// Checks only WSL2 packages and WSL-scoped GitHub rules, reporting progress.
pub fn check_wsl_with_progress<F>(profile: &Profile, mut progress: F) -> CheckReport
where
    F: FnMut(&str, u8),
{
    crate::timeouts::scope_check(&profile.timeouts, || {
        let mut report = CheckReport::default();
        #[cfg(windows)]
        {
            extend(
                &mut report,
                crate::wsl::check_with_progress(|label, percent| progress(label, percent)),
            );
            progress("Listing installed WSL2 packages", 92);
            report.wsl_packages = crate::wsl::installed_packages();
            if profile
                .apps
                .iter()
                .any(|rule| rule.provider == "github" && rule.distro.is_some())
            {
                progress("Checking WSL2 GitHub releases", 94);
                match github_provider(profile) {
                    Ok(provider) => extend(&mut report, provider.check_wsl()),
                    Err(error) => report.errors.push(error),
                }
            }
        }
        progress("Combining WSL2 results", 96);
        combine_report(profile, &BTreeSet::new(), &mut report);
        enrich_osv(profile, &mut report);
        progress("Finishing WSL2 check", 100);
        report
    })
}

/// Whether the host inventory contains an application covered by a built-in GitHub source.
fn has_known_github_source(apps: &[InstalledApp]) -> bool {
    let cli = apps
        .iter()
        .any(|app| crate::cli::known_repo_for_app(app).is_some());
    #[cfg(target_os = "macos")]
    {
        cli || crate::macos_apps::has_github_source(apps)
    }
    #[cfg(not(target_os = "macos"))]
    {
        cli
    }
}

/// Whether the host inventory contains a standalone CLI covered by a direct manifest.
fn has_direct_cli(apps: &[InstalledApp]) -> bool {
    apps.iter()
        .any(|app| crate::cli::direct_cli_id_for_app(app).is_some())
}

/// Optionally enriches a report with OSV advisory comparisons.
fn enrich_osv(profile: &Profile, report: &mut CheckReport) {
    if profile.policy.security_advisories != Some(true) {
        return;
    }
    let network = match crate::network::Network::resolve(&profile.network) {
        Ok(network) => network,
        Err(error) => {
            report.warnings.push(error.to_string());
            return;
        }
    };
    let warnings =
        crate::osv::enrich_with_network(&report.updates, &mut report.hints, None, &network);
    report.warnings.extend(warnings);
}

/// Sorts results, splits skipped versions and records host coverage lists.
fn finalize_report(
    profile: &Profile,
    apps: &[InstalledApp],
    orphan_names: &BTreeSet<String>,
    report: &mut CheckReport,
) {
    let newer_than_source = combine_report(profile, orphan_names, report);
    report.unmanaged = unmanaged_apps_with_updates(profile, apps, &report.updates, &report.skipped);
    report.up_to_date = up_to_date_apps(
        profile,
        apps,
        &report.updates,
        &report.skipped,
        &newer_than_source,
        &report.unmanaged,
    );
}

/// Sorts leftovers and updates, splits skipped versions from offered ones and
/// returns offered updates that would downgrade the installed application.
fn combine_report(
    profile: &Profile,
    orphan_names: &BTreeSet<String>,
    report: &mut CheckReport,
) -> Vec<AppUpdate> {
    report.leftovers.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
    // Winget reports packages from stale uninstall entries; never offer those.
    report.updates.retain(|update| {
        update.is_system()
            || !update.scope.is_host()
            || !orphan_names.contains(&normalize::name(&update.app.name))
    });
    // Never offer a downgrade when the source reports an older version than
    // the installed application (for example stale cask metadata).
    let mut newer_than_source = Vec::new();
    report.updates.retain(|update| {
        if update.would_downgrade() {
            newer_than_source.push(update.clone());
            false
        } else {
            true
        }
    });
    // One update per installed application: provider priority decides which
    // source wins when two of them see the same newer version.
    report.updates.sort_by(|left, right| {
        provider_priority(&left.provider)
            .cmp(&provider_priority(&right.provider))
            .then_with(|| normalize::name(&left.app.name).cmp(&normalize::name(&right.app.name)))
            .then_with(|| left.package.cmp(&right.package))
            .then_with(|| left.provider.cmp(&right.provider))
            .then_with(|| left.app.entry_id.cmp(&right.app.entry_id))
            .then_with(|| {
                crate::version::AppVersion::parse(&right.available)
                    .cmp(&crate::version::AppVersion::parse(&left.available))
            })
            .then_with(|| right.available.cmp(&left.available))
    });
    let mut seen_entries = BTreeSet::new();
    report
        .updates
        .retain(|update| seen_entries.insert(update.app.entry_id.clone()));
    let (skipped, active) = split_skipped(profile, std::mem::take(&mut report.updates));
    report.updates = active;
    report.skipped = skipped;
    let history = crate::state::load_history();
    crate::state::apply_last_updated(&mut report.updates, &history);
    crate::state::apply_last_updated(&mut report.skipped, &history);
    newer_than_source
}

/// Partitions offered updates into skipped/filtered and active lists,
/// preserving order.
pub(super) fn split_skipped(
    profile: &Profile,
    updates: Vec<AppUpdate>,
) -> (Vec<AppUpdate>, Vec<AppUpdate>) {
    let today = crate::policy::today_days();
    updates
        .into_iter()
        .partition(|update| profile.withholds_update_at(update, today))
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
