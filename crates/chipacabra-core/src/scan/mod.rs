//! Discovery of installed applications.

pub mod dedupe;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod macos;
pub mod normalize;
#[cfg(windows)]
pub mod windows;

use crate::model::InstalledApp;

/// Discovers applications installed on this machine.
///
/// Entries are deduplicated by their stable [`InstalledApp::entry_id`] and
/// returned in a deterministic order. Platforms without a scanner yet return
/// an empty list.
pub fn installed_apps() -> Vec<InstalledApp> {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    {
        let (mut apps, ecosystem_apps, cli_apps) = std::thread::scope(|scope| {
            let platform = scope.spawn(platform_installed_apps);
            let ecosystem = scope.spawn(crate::ecosystems::installed_host_apps);
            let cli = scope.spawn(crate::cli::installed_apps);
            (
                platform.join().unwrap_or_default(),
                ecosystem.join().unwrap_or_default(),
                cli.join().unwrap_or_default(),
            )
        });
        // Entries are merged later by `EntryId`, so a CLI package is never
        // hidden by a GUI application that happens to share its display name.
        apps.extend(ecosystem_apps);
        apps.extend(cli_apps);
        dedupe::dedupe(apps)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        dedupe::dedupe(Vec::new())
    }
}

/// Runs the platform-specific scanner for the current operating system.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn platform_installed_apps() -> Vec<InstalledApp> {
    #[cfg(windows)]
    {
        windows::installed_apps()
    }
    #[cfg(target_os = "macos")]
    {
        macos::installed_apps()
    }
    #[cfg(target_os = "linux")]
    {
        linux::installed_apps()
    }
}
