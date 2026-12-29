//! Provider check orchestration, split into host and WSL2 passes.

use std::collections::BTreeSet;

use crate::cache;
use crate::config::Profile;
use crate::model::{AppUpdate, InstalledApp};
#[cfg(target_os = "macos")]
use crate::providers::appstore::AppStore;
#[cfg(target_os = "linux")]
use crate::providers::aur::Aur;
#[cfg(target_os = "macos")]
use crate::providers::brew::Brew;
#[cfg(windows)]
use crate::providers::chocolatey::Chocolatey;
use crate::providers::cli_direct::CliDirect;
#[cfg(windows)]
use crate::providers::drivers::Drivers;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use crate::providers::ecosystem::EcosystemProvider;
#[cfg(target_os = "linux")]
use crate::providers::firmware::Firmware;
#[cfg(target_os = "linux")]
use crate::providers::flatpak::Flatpak;
#[cfg(target_os = "linux")]
use crate::providers::flatpak_runtime::FlatpakRuntime;
#[cfg(target_os = "linux")]
use crate::providers::linux_system::LinuxSystem;
#[cfg(target_os = "macos")]
use crate::providers::macos_update::MacOsUpdate;
#[cfg(target_os = "macos")]
use crate::providers::macports::MacPorts;
#[cfg(windows)]
use crate::providers::msstore::MsStore;
#[cfg(windows)]
use crate::providers::roblox::Roblox;
#[cfg(windows)]
use crate::providers::scoop::Scoop;
#[cfg(target_os = "linux")]
use crate::providers::snap::Snap;
#[cfg(target_os = "macos")]
use crate::providers::sparkle::Sparkle;
#[cfg(windows)]
use crate::providers::windows_update::WindowsUpdate;
#[cfg(windows)]
use crate::providers::winget::Winget;
use crate::scan;
use crate::scan::normalize;
#[cfg(windows)]
use crate::wsl::Wsl;

use super::CheckReport;
#[cfg(windows)]
pub(super) use super::check_stages::extend;
pub(super) use super::check_stages::{GithubHost, StageRunner};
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
    progress("Scanning installed applications", 4);
    let scanned = scan::installed_apps();
    progress("Looking for leftover files", 12);
    let leftovers = crate::leftovers::scan(&scanned);
    let (apps, orphan_names) = split_inventory(scanned);
    let github =
        profile.apps.iter().any(|rule| rule.provider == "github") || has_known_github_cli(&apps);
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
    progress("Scanning installed applications", 4);
    let scanned = scan::installed_apps();
    progress("Looking for leftover files", 12);
    let leftovers = crate::leftovers::scan(&scanned);
    let (apps, orphan_names) = split_inventory(scanned);
    let github = profile
        .apps
        .iter()
        .any(|rule| rule.provider == "github" && rule.distro.is_none())
        || has_known_github_cli(&apps);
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
        &mut report,
        &mut progress,
    );
    populate_system_packages(&mut report);
    progress("Combining results", 96);
    finalize_report(profile, &apps, &orphan_names, &mut report);
    enrich_osv(profile, &mut report);
    progress("Finishing up", 100);
    report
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
}

/// Whether the host inventory contains a standalone CLI covered by a built-in GitHub repo.
fn has_known_github_cli(apps: &[InstalledApp]) -> bool {
    apps.iter()
        .any(|app| crate::cli::known_repo_for_app(app).is_some())
}

/// Whether the host inventory contains a standalone CLI covered by a direct manifest.
fn has_direct_cli(apps: &[InstalledApp]) -> bool {
    apps.iter()
        .any(|app| crate::cli::direct_cli_id_for_app(app).is_some())
}

/// Runs every configured provider stage, optionally including WSL2.
fn run_provider_stages<F>(
    profile: &Profile,
    apps: &[InstalledApp],
    github: bool,
    direct_cli: bool,
    include_wsl: bool,
    report: &mut CheckReport,
    progress: &mut F,
) where
    F: FnMut(&str, u8),
{
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    let ecosystem_count = crate::ecosystems::HOST_ECOSYSTEMS.len();
    #[cfg(windows)]
    let provider_count = 7
        + usize::from(include_wsl)
        + ecosystem_count
        + usize::from(github)
        + usize::from(direct_cli);
    #[cfg(target_os = "macos")]
    let provider_count = 5 + ecosystem_count + usize::from(github) + usize::from(direct_cli);
    #[cfg(target_os = "linux")]
    let provider_count = 6 + ecosystem_count + usize::from(github) + usize::from(direct_cli);
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let provider_count = usize::from(github) + usize::from(direct_cli);
    let mut runner = StageRunner {
        progress,
        step: 0,
        provider_count: provider_count.max(1),
    };
    #[cfg(windows)]
    {
        runner.check(
            "Checking winget packages",
            &Winget::new(profile),
            apps,
            report,
        );
        runner.check("Checking Roblox updates", &Roblox::new(), apps, report);
        runner.check("Checking Scoop packages", &Scoop, apps, report);
        runner.check("Checking Chocolatey packages", &Chocolatey, apps, report);
        runner.check(
            "Checking Microsoft Store packages",
            &MsStore::new(profile),
            apps,
            report,
        );
        if include_wsl {
            runner.check("Checking WSL2 packages", &Wsl, apps, report);
        }
        runner.check("Checking Windows Update drivers", &Drivers, apps, report);
        runner.check("Checking Windows Update", &WindowsUpdate, apps, report);
    }
    #[cfg(target_os = "linux")]
    {
        runner.check("Checking Linux system packages", &LinuxSystem, apps, report);
        runner.check("Checking AUR packages", &Aur, apps, report);
        runner.check("Checking Flatpak applications", &Flatpak, apps, report);
        runner.check("Checking Snap packages", &Snap, apps, report);
        runner.check("Checking firmware updates", &Firmware, apps, report);
        runner.check("Checking Flatpak runtimes", &FlatpakRuntime, apps, report);
    }
    #[cfg(target_os = "macos")]
    {
        runner.check("Checking Homebrew packages", &Brew, apps, report);
        runner.check("Checking MacPorts packages", &MacPorts, apps, report);
        let cache_dir = cache::cache_dir();
        runner.check(
            "Checking the Mac App Store",
            &AppStore::new(cache_dir.clone()),
            apps,
            report,
        );
        runner.check(
            "Checking Sparkle updates",
            &Sparkle::new(cache_dir),
            apps,
            report,
        );
        runner.check(
            "Checking macOS software updates",
            &MacOsUpdate,
            apps,
            report,
        );
    }
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    run_ecosystem_stages(&mut runner, profile, apps, report);
    run_cli_and_github_stages(
        &mut runner,
        profile,
        apps,
        github,
        direct_cli,
        include_wsl,
        report,
    );
}

/// Runs standalone CLI and GitHub Releases stages when active.
fn run_cli_and_github_stages<F: FnMut(&str, u8)>(
    runner: &mut StageRunner<'_, F>,
    profile: &Profile,
    apps: &[InstalledApp],
    github: bool,
    direct_cli: bool,
    include_wsl: bool,
    report: &mut CheckReport,
) {
    if direct_cli {
        runner.check(
            "Checking standalone CLI tools",
            &CliDirect::new(cache::cache_dir()),
            apps,
            report,
        );
    }
    if github {
        match github_provider(profile) {
            Ok(provider) if include_wsl => {
                runner.check("Checking GitHub releases", &provider, apps, report);
            }
            Ok(provider) => {
                runner.check(
                    "Checking GitHub releases",
                    &GithubHost(provider),
                    apps,
                    report,
                );
            }
            Err(error) => report.errors.push(error),
        }
    }
}

/// Runs all host language-ecosystem update checks.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn run_ecosystem_stages<F: FnMut(&str, u8)>(
    runner: &mut StageRunner<'_, F>,
    profile: &Profile,
    apps: &[InstalledApp],
    report: &mut CheckReport,
) {
    const ECOSYSTEM_STAGES: [(&str, &str); 7] = [
        ("npm", "Checking npm packages"),
        ("nvm", "Checking Node.js versions"),
        ("cargo", "Checking Cargo packages"),
        ("pip", "Checking Python packages"),
        ("pipx", "Checking pipx applications"),
        ("gem", "Checking Ruby gems"),
        ("go", "Checking Go tools"),
    ];
    let network = match crate::network::Network::resolve(&profile.network) {
        Ok(network) => network,
        Err(error) => {
            report
                .errors
                .push(crate::providers::ProviderError::Unavailable(
                    error.to_string(),
                ));
            return;
        }
    };
    for (ecosystem, label) in ECOSYSTEM_STAGES {
        runner.check(
            label,
            &EcosystemProvider::new(ecosystem, network.clone()),
            apps,
            report,
        );
    }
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
    combine_report(profile, orphan_names, report);
    report.unmanaged = unmanaged_apps_with_updates(profile, apps, &report.updates, &report.skipped);
    report.up_to_date = up_to_date_apps(
        profile,
        apps,
        &report.updates,
        &report.skipped,
        &report.unmanaged,
    );
}

/// Sorts leftovers and updates, then splits skipped versions from offered ones.
fn combine_report(profile: &Profile, orphan_names: &BTreeSet<String>, report: &mut CheckReport) {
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
    // One update per installed application: provider priority decides which
    // source wins when two of them see the same newer version.
    report.updates.sort_by(|left, right| {
        provider_priority(&left.provider)
            .cmp(&provider_priority(&right.provider))
            .then_with(|| normalize::name(&left.app.name).cmp(&normalize::name(&right.app.name)))
            .then_with(|| left.package.cmp(&right.package))
            .then_with(|| left.provider.cmp(&right.provider))
            .then_with(|| left.app.entry_id.cmp(&right.app.entry_id))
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
}

/// Partitions offered updates into skipped and active lists, preserving order.
pub(super) fn split_skipped(
    profile: &Profile,
    updates: Vec<AppUpdate>,
) -> (Vec<AppUpdate>, Vec<AppUpdate>) {
    updates
        .into_iter()
        .partition(|update| !update.is_system() && profile.skips_update(update))
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
