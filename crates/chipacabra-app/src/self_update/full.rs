//! Full self-update planning and execution across installed CLI and desktop GUI
//! components.

use chipacabra_core::self_update::{
    AvailableUpdate, GuiInstallKind, InstalledGui, ManifestError, PUBLIC_KEY, ReleaseManifest,
    current_target, download_update_with_progress, extract_binary, fetch_manifest, install_binary,
    install_gui_package, locate_gui, select_gui_update, select_update,
};

use super::base_url;

/// Which installed Chipacabra component a step updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateComponent {
    /// Desktop GUI application.
    Gui,
    /// `cpc` CLI / TUI executable.
    Cli,
}

/// Active phase within one component update step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateStage {
    /// Downloading the verified release archive or installer.
    Downloading {
        /// Bytes downloaded so far.
        downloaded: u64,
        /// Total archive size when known.
        total: Option<u64>,
    },
    /// Extracting, verifying, and replacing the installed component.
    Installing,
}

/// Progress notification emitted while applying a [`FullUpdatePlan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateStepEvent {
    /// Component being updated in this step.
    pub component: UpdateComponent,
    /// Current download or install stage.
    pub stage: UpdateStage,
    /// 1-based step index.
    pub step: usize,
    /// Total number of steps in the plan.
    pub total_steps: usize,
    /// Target release version.
    pub version: String,
}

/// Planned desktop GUI update paired with the discovered installation on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiComponentUpdate {
    /// Existing desktop installation to replace.
    pub installed: InstalledGui,
    /// Signed release asset selected for that installation.
    pub update: AvailableUpdate,
}

/// Combined self-update plan covering `cpc` CLI and any installed desktop GUI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullUpdatePlan {
    /// Target release version.
    pub version: String,
    /// Release publication timestamp, when recorded.
    pub published_at: Option<String>,
    /// CLI update when the running `cpc` binary is behind the release.
    pub cli: Option<AvailableUpdate>,
    /// Desktop GUI update when an installed GUI was found and is behind.
    pub gui: Option<GuiComponentUpdate>,
}

impl FullUpdatePlan {
    /// Release version offered by this plan.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Number of component updates included in this plan.
    #[must_use]
    pub fn total_steps(&self) -> usize {
        usize::from(self.gui.is_some()) + usize::from(self.cli.is_some())
    }

    /// Combined download size in bytes when every planned asset reports its size.
    #[must_use]
    pub fn total_size(&self) -> Option<u64> {
        let mut total = 0u64;
        if let Some(gui) = &self.gui {
            total = total.checked_add(gui.update.asset.size?)?;
        }
        if let Some(cli) = &self.cli {
            total = total.checked_add(cli.asset.size?)?;
        }
        Some(total)
    }

    /// Whether executing this plan requires Linux root elevation (`dpkg -i`).
    #[must_use]
    pub fn needs_linux_sudo(&self) -> bool {
        self.gui
            .as_ref()
            .is_some_and(|gui| gui.installed.kind == GuiInstallKind::LinuxDeb)
    }
}

/// Result returned after completing a [`FullUpdatePlan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullInstallOutcome {
    /// Version installed.
    pub version: String,
    /// Whether the `cpc` CLI binary was replaced.
    pub cli_updated: bool,
    /// Whether the desktop GUI was updated.
    pub gui_updated: bool,
}

/// Checks the signed release manifest for updates to `cpc` and any installed GUI.
///
/// # Errors
/// Returns a stringified error when fetching or verifying the manifest fails.
pub fn check_full_from_cli(current_cli_version: &str) -> Result<Option<FullUpdatePlan>, String> {
    let target = current_target();
    if target.is_empty() {
        return Err("self-update is not supported on this platform".to_owned());
    }
    let manifest = fetch_manifest(PUBLIC_KEY, &base_url()).map_err(|error| error.to_string())?;
    let installed_gui = locate_gui();
    plan_from_manifest(manifest, current_cli_version, target, installed_gui)
}

/// Builds a [`FullUpdatePlan`] from a verified manifest and local discovery.
pub fn plan_from_manifest(
    manifest: ReleaseManifest,
    current_cli_version: &str,
    cli_target: &str,
    installed_gui: Option<InstalledGui>,
) -> Result<Option<FullUpdatePlan>, String> {
    let cli = match select_update(manifest.clone(), cli_target, current_cli_version) {
        Ok(update) => Some(update),
        Err(ManifestError::NoNewerVersion) => None,
        Err(error) => return Err(error.to_string()),
    };

    let gui = installed_gui.and_then(|installed| {
        let platform = installed.kind.manifest_platform();
        if platform.is_empty() {
            return None;
        }
        let current_gui = installed
            .version
            .as_deref()
            .or_else(|| cli.is_some().then_some(current_cli_version))?;
        select_gui_update(manifest.clone(), platform, current_gui)
            .ok()
            .map(|update| GuiComponentUpdate { installed, update })
    });

    if cli.is_none() && gui.is_none() {
        return Ok(None);
    }

    Ok(Some(FullUpdatePlan {
        version: manifest.version,
        published_at: manifest.published_at,
        cli,
        gui,
    }))
}

/// Downloads, verifies and installs every component in `plan`.
///
/// Desktop GUI is updated first so that replacing the running `cpc` binary is
/// always the final step before restarting the CLI/TUI.
pub fn install_full_from_cli(
    plan: &FullUpdatePlan,
    on_event: &mut dyn FnMut(UpdateStepEvent),
) -> Result<FullInstallOutcome, String> {
    let total_steps = plan.total_steps().max(1);
    let mut step = 0usize;
    let mut gui_updated = false;
    let mut cli_updated = false;

    if let Some(gui) = &plan.gui {
        step += 1;
        let version = gui.update.version().to_owned();
        on_event(UpdateStepEvent {
            component: UpdateComponent::Gui,
            stage: UpdateStage::Downloading {
                downloaded: 0,
                total: gui.update.asset.size,
            },
            step,
            total_steps,
            version: version.clone(),
        });
        let bytes = download_update_with_progress(&gui.update, &mut |downloaded, total| {
            on_event(UpdateStepEvent {
                component: UpdateComponent::Gui,
                stage: UpdateStage::Downloading { downloaded, total },
                step,
                total_steps,
                version: version.clone(),
            });
        })
        .map_err(|error| error.to_string())?;
        on_event(UpdateStepEvent {
            component: UpdateComponent::Gui,
            stage: UpdateStage::Installing,
            step,
            total_steps,
            version: version.clone(),
        });
        install_gui_package(&gui.installed, &gui.update.asset.name, &bytes, &version)
            .map_err(|error| error.to_string())?;
        gui_updated = true;
    }

    if let Some(cli) = &plan.cli {
        step += 1;
        let version = cli.version().to_owned();
        on_event(UpdateStepEvent {
            component: UpdateComponent::Cli,
            stage: UpdateStage::Downloading {
                downloaded: 0,
                total: cli.asset.size,
            },
            step,
            total_steps,
            version: version.clone(),
        });
        let bytes = download_update_with_progress(cli, &mut |downloaded, total| {
            on_event(UpdateStepEvent {
                component: UpdateComponent::Cli,
                stage: UpdateStage::Downloading { downloaded, total },
                step,
                total_steps,
                version: version.clone(),
            });
        })
        .map_err(|error| error.to_string())?;
        on_event(UpdateStepEvent {
            component: UpdateComponent::Cli,
            stage: UpdateStage::Installing,
            step,
            total_steps,
            version,
        });
        let binary = extract_binary(&cli.asset.name, &bytes).map_err(|error| error.to_string())?;
        install_binary(&binary).map_err(|error| error.to_string())?;
        cli_updated = true;
    }

    Ok(FullInstallOutcome {
        version: plan.version.clone(),
        cli_updated,
        gui_updated,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use chipacabra_core::self_update::{
        GuiInstallKind, InstalledGui, ManifestAsset, ReleaseManifest,
    };

    use super::plan_from_manifest;

    fn sample_manifest(version: &str) -> ReleaseManifest {
        let mut assets = BTreeMap::new();
        assets.insert(
            "aarch64-apple-darwin".to_owned(),
            ManifestAsset {
                name: "cpc-aarch64-apple-darwin.tar.gz".to_owned(),
                url: format!(
                    "https://github.com/Xopoiii/Chipacabra/releases/download/v{version}/cpc-aarch64-apple-darwin.tar.gz"
                ),
                sha256: "a".repeat(64),
                size: Some(1_000),
            },
        );
        let mut gui_assets = BTreeMap::new();
        for (platform, name) in [
            (
                "darwin-aarch64",
                "chipacabra-gui-aarch64-apple-darwin.app.tar.gz",
            ),
            (
                "darwin-x86_64",
                "chipacabra-gui-x86_64-apple-darwin.app.tar.gz",
            ),
            (
                "windows-x86_64",
                "chipacabra-gui-x86_64-pc-windows-msvc-setup.exe",
            ),
            (
                "linux-x86_64",
                "chipacabra-gui-x86_64-unknown-linux-gnu.tar.gz",
            ),
            (
                "linux-x86_64-deb",
                "chipacabra-gui-x86_64-unknown-linux-gnu.deb",
            ),
        ] {
            gui_assets.insert(
                platform.to_owned(),
                ManifestAsset {
                    name: name.to_owned(),
                    url: format!(
                        "https://github.com/Xopoiii/Chipacabra/releases/download/v{version}/{name}"
                    ),
                    sha256: "b".repeat(64),
                    size: Some(5_000),
                },
            );
        }
        ReleaseManifest {
            schema: 1,
            version: version.to_owned(),
            published_at: Some("2026-12-27".to_owned()),
            assets,
            gui_assets,
        }
    }

    fn current_os_gui(version: Option<&str>) -> InstalledGui {
        let kind = if cfg!(target_os = "macos") {
            GuiInstallKind::MacAppBundle
        } else if cfg!(windows) {
            GuiInstallKind::WindowsNsis
        } else {
            GuiInstallKind::LinuxStandalone
        };
        InstalledGui {
            kind,
            path: PathBuf::from("/Applications/Chipacabra.app"),
            version: version.map(str::to_owned),
        }
    }

    #[test]
    fn plans_both_cli_and_gui_when_both_are_outdated() {
        let plan = plan_from_manifest(
            sample_manifest("0.24.0"),
            "0.23.5",
            "aarch64-apple-darwin",
            Some(current_os_gui(Some("0.23.5"))),
        )
        .expect("plan builds")
        .expect("update available");
        assert_eq!(plan.version(), "0.24.0");
        assert!(plan.cli.is_some());
        assert!(plan.gui.is_some());
        assert_eq!(plan.total_steps(), 2);
        assert_eq!(plan.total_size(), Some(6_000));
    }

    #[test]
    fn plans_only_gui_when_cli_is_already_current() {
        let plan = plan_from_manifest(
            sample_manifest("0.24.0"),
            "0.24.0",
            "aarch64-apple-darwin",
            Some(current_os_gui(Some("0.23.5"))),
        )
        .expect("plan builds")
        .expect("gui update available");
        assert!(plan.cli.is_none());
        assert!(plan.gui.is_some());
        assert_eq!(plan.total_steps(), 1);
    }

    #[test]
    fn returns_none_when_both_components_are_up_to_date() {
        let plan = plan_from_manifest(
            sample_manifest("0.24.0"),
            "0.24.0",
            "aarch64-apple-darwin",
            Some(current_os_gui(Some("0.24.0"))),
        )
        .expect("plan builds");
        assert!(plan.is_none());
    }
}
