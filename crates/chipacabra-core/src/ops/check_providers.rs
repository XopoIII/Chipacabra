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

/// Runs every configured provider stage, optionally including WSL2.
#[expect(
    clippy::too_many_lines,
    reason = "one place lists every platform provider stage and its label"
)]
pub(super) fn run_provider_stages<F>(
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
    let provider_count = 6 + ecosystem_count + usize::from(github) + usize::from(direct_cli);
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
        let winget = Winget::new(profile);
        let roblox = Roblox::new();
        let scoop = Scoop;
        let chocolatey = Chocolatey;
        let msstore = MsStore::new(profile);
        let wsl = Wsl;
        let drivers = Drivers;
        let windows_update = WindowsUpdate;
        let mut tasks = vec![
            StageTask {
                label: "Checking winget packages",
                provider: &winget,
            },
            StageTask {
                label: "Checking Roblox updates",
                provider: &roblox,
            },
            StageTask {
                label: "Checking Scoop packages",
                provider: &scoop,
            },
            StageTask {
                label: "Checking Chocolatey packages",
                provider: &chocolatey,
            },
            StageTask {
                label: "Checking Microsoft Store packages",
                provider: &msstore,
            },
        ];
        if include_wsl {
            tasks.push(StageTask {
                label: "Checking WSL2 packages",
                provider: &wsl,
            });
        }
        tasks.push(StageTask {
            label: "Checking Windows Update drivers",
            provider: &drivers,
        });
        tasks.push(StageTask {
            label: "Checking Windows Update",
            provider: &windows_update,
        });
        runner.check_parallel(&tasks, apps, report);
    }
    #[cfg(target_os = "linux")]
    {
        let linux = LinuxSystem;
        let aur = Aur;
        let flatpak = Flatpak;
        let snap = Snap;
        let firmware = Firmware;
        let flatpak_runtime = FlatpakRuntime;
        let tasks = [
            StageTask {
                label: "Checking Linux system packages",
                provider: &linux,
            },
            StageTask {
                label: "Checking AUR packages",
                provider: &aur,
            },
            StageTask {
                label: "Checking Flatpak applications",
                provider: &flatpak,
            },
            StageTask {
                label: "Checking Snap packages",
                provider: &snap,
            },
            StageTask {
                label: "Checking firmware updates",
                provider: &firmware,
            },
            StageTask {
                label: "Checking Flatpak runtimes",
                provider: &flatpak_runtime,
            },
        ];
        runner.check_parallel(&tasks, apps, report);
    }
    #[cfg(target_os = "macos")]
    {
        let brew = Brew;
        let macports = MacPorts;
        let cache_dir = cache::cache_dir();
        let appstore = AppStore::new(cache_dir.clone());
        let sparkle = Sparkle::new(cache_dir);
        let firstparty = FirstParty::new();
        let macos_update = MacOsUpdate;
        let tasks = [
            StageTask {
                label: "Checking Homebrew packages",
                provider: &brew,
            },
            StageTask {
                label: "Checking MacPorts packages",
                provider: &macports,
            },
            StageTask {
                label: "Checking the Mac App Store",
                provider: &appstore,
            },
            StageTask {
                label: "Checking Sparkle updates",
                provider: &sparkle,
            },
            StageTask {
                label: "Checking official app releases",
                provider: &firstparty,
            },
            StageTask {
                label: "Checking macOS software updates",
                provider: &macos_update,
            },
        ];
        runner.check_parallel(&tasks, apps, report);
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
pub(super) fn run_cli_and_github_stages<F: FnMut(&str, u8)>(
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
pub(super) fn run_ecosystem_stages<F: FnMut(&str, u8)>(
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
    let providers: Vec<EcosystemProvider> = ECOSYSTEM_STAGES
        .iter()
        .map(|(ecosystem, _)| EcosystemProvider::new(ecosystem, network.clone()))
        .collect();
    let tasks: Vec<StageTask<'_>> = ECOSYSTEM_STAGES
        .iter()
        .zip(&providers)
        .map(|((_, label), provider)| StageTask { label, provider })
        .collect();
    runner.check_parallel(&tasks, apps, report);
}
