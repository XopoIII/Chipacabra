//! Provider stage lists and parallel check execution.

use crate::cache;
use crate::config::Profile;
use crate::model::InstalledApp;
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
#[cfg(target_os = "macos")]
use crate::providers::first_party::FirstParty;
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
#[cfg(windows)]
use crate::wsl::Wsl;

use super::CheckReport;
use super::check_stages::{GithubHost, StageRunner, StageTask};
use super::github_provider;

/// Which provider families a check run should include.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProviderFilter {
    /// Every provider (CLI/TUI and full checks).
    All,
    /// Application and ecosystem providers only.
    Application,
    /// Operating-system update providers only.
    System,
}

impl ProviderFilter {
    /// Whether application providers are included.
    fn apps(self) -> bool {
        matches!(self, Self::All | Self::Application)
    }

    /// Whether system providers are included.
    fn system(self) -> bool {
        matches!(self, Self::All | Self::System)
    }
}

/// Host language-ecosystem update checks in deterministic order.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const ECOSYSTEM_STAGES: [(&str, &str); 7] = [
    ("npm", "Checking npm packages"),
    ("nvm", "Checking Node.js versions"),
    ("cargo", "Checking Cargo packages"),
    ("pip", "Checking Python packages"),
    ("pipx", "Checking pipx applications"),
    ("gem", "Checking Ruby gems"),
    ("go", "Checking Go tools"),
];

/// Runs every configured provider stage selected by `filter`.
///
/// All selected managers run through one bounded worker pool so slow network
/// providers do not block faster local managers behind separate phases.
#[expect(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "one place lists every platform provider stage and its label"
)]
pub(super) fn run_provider_stages<F>(
    profile: &Profile,
    apps: &[InstalledApp],
    github: bool,
    direct_cli: bool,
    include_wsl: bool,
    filter: ProviderFilter,
    report: &mut CheckReport,
    progress: &mut F,
) where
    F: FnMut(&str, u8),
{
    let mut tasks: Vec<StageTask<'_>> = Vec::new();

    #[cfg(windows)]
    let (winget, roblox, scoop, chocolatey, msstore, wsl, drivers, windows_update) = (
        Winget::new(profile),
        Roblox::new(),
        Scoop,
        Chocolatey,
        MsStore::new(profile),
        Wsl,
        Drivers,
        WindowsUpdate,
    );
    #[cfg(windows)]
    {
        if filter.apps() {
            tasks.push(StageTask {
                label: "Checking winget packages",
                provider: &winget,
            });
            tasks.push(StageTask {
                label: "Checking Roblox updates",
                provider: &roblox,
            });
            tasks.push(StageTask {
                label: "Checking Scoop packages",
                provider: &scoop,
            });
            tasks.push(StageTask {
                label: "Checking Chocolatey packages",
                provider: &chocolatey,
            });
            tasks.push(StageTask {
                label: "Checking Microsoft Store packages",
                provider: &msstore,
            });
            if include_wsl {
                tasks.push(StageTask {
                    label: "Checking WSL2 packages",
                    provider: &wsl,
                });
            }
        }
        if filter.system() {
            tasks.push(StageTask {
                label: "Checking Windows Update drivers",
                provider: &drivers,
            });
            tasks.push(StageTask {
                label: "Checking Windows Update",
                provider: &windows_update,
            });
        }
    }
    #[cfg(target_os = "linux")]
    let (linux, aur, flatpak, snap, firmware, flatpak_runtime) =
        (LinuxSystem, Aur, Flatpak, Snap, Firmware, FlatpakRuntime);
    #[cfg(target_os = "linux")]
    {
        if filter.apps() {
            tasks.push(StageTask {
                label: "Checking Flatpak applications",
                provider: &flatpak,
            });
            tasks.push(StageTask {
                label: "Checking Snap packages",
                provider: &snap,
            });
        }
        if filter.system() {
            tasks.push(StageTask {
                label: "Checking Linux system packages",
                provider: &linux,
            });
            tasks.push(StageTask {
                label: "Checking AUR packages",
                provider: &aur,
            });
            tasks.push(StageTask {
                label: "Checking firmware updates",
                provider: &firmware,
            });
            tasks.push(StageTask {
                label: "Checking Flatpak runtimes",
                provider: &flatpak_runtime,
            });
        }
    }
    #[cfg(target_os = "macos")]
    let (brew, macports, appstore, sparkle, firstparty, macos_update) = {
        let cache_dir = cache::cache_dir();
        (
            Brew,
            MacPorts,
            AppStore::new(cache_dir.clone()),
            Sparkle::new(cache_dir),
            FirstParty::new(),
            MacOsUpdate,
        )
    };
    #[cfg(target_os = "macos")]
    {
        if filter.apps() {
            tasks.push(StageTask {
                label: "Checking Homebrew packages",
                provider: &brew,
            });
            tasks.push(StageTask {
                label: "Checking MacPorts packages",
                provider: &macports,
            });
            tasks.push(StageTask {
                label: "Checking the Mac App Store",
                provider: &appstore,
            });
            tasks.push(StageTask {
                label: "Checking Sparkle updates",
                provider: &sparkle,
            });
            tasks.push(StageTask {
                label: "Checking official app releases",
                provider: &firstparty,
            });
        }
        if filter.system() {
            tasks.push(StageTask {
                label: "Checking macOS software updates",
                provider: &macos_update,
            });
        }
    }

    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    let ecosystem_providers: Vec<EcosystemProvider> = if filter.apps() {
        match crate::network::Network::resolve(&profile.network) {
            Ok(network) => ECOSYSTEM_STAGES
                .iter()
                .map(|(ecosystem, _)| EcosystemProvider::new(ecosystem, network.clone()))
                .collect(),
            Err(error) => {
                report
                    .errors
                    .push(crate::providers::ProviderError::Unavailable(
                        error.to_string(),
                    ));
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    for (provider, (_, label)) in ecosystem_providers.iter().zip(ECOSYSTEM_STAGES.iter()) {
        tasks.push(StageTask { label, provider });
    }

    let cli = (filter.apps() && direct_cli).then(|| CliDirect::new(cache::cache_dir()));
    if let Some(cli) = cli.as_ref() {
        tasks.push(StageTask {
            label: "Checking standalone CLI tools",
            provider: cli,
        });
    }

    let mut github_owned = None;
    let mut github_host = None;
    if filter.apps() && github {
        match github_provider(profile) {
            Ok(provider) if include_wsl => github_owned = Some(provider),
            Ok(provider) => github_host = Some(GithubHost(provider)),
            Err(error) => report.errors.push(error),
        }
    }
    if let Some(provider) = github_owned.as_ref() {
        tasks.push(StageTask {
            label: "Checking GitHub releases",
            provider,
        });
    }
    if let Some(provider) = github_host.as_ref() {
        tasks.push(StageTask {
            label: "Checking GitHub releases",
            provider,
        });
    }

    if tasks.is_empty() {
        return;
    }
    let mut runner = StageRunner {
        progress,
        step: 0,
        provider_count: tasks.len(),
    };
    runner.check_parallel(&tasks, apps, report);
}
