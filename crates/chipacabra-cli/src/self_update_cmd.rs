//! CLI command for checking and installing updates of Chipacabra (`cpc` and
//! any installed desktop GUI).

use anyhow::{Context as _, Result};
use chipacabra_app::self_update::{FullUpdatePlan, UpdateComponent, UpdateStage};

use crate::actions_cmds::ensure_confirmed;

/// Which components `cpc self-update` should target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateScope {
    /// Update both `cpc` CLI and any installed desktop GUI.
    Full,
    /// Update only the `cpc` CLI binary.
    CliOnly,
}

/// CLI flags controlling `cpc self-update`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SelfUpdateOptions {
    /// Only report whether an update is available (exit 10 when yes).
    pub(crate) check_only: bool,
    /// Skip interactive confirmation prompt.
    pub(crate) yes: bool,
    /// Scope of components to update.
    pub(crate) scope: UpdateScope,
    /// Emit machine-readable JSON output.
    pub(crate) json: bool,
}

/// Runs `cpc self-update`; `--check` only reports availability.
pub(crate) fn run(options: SelfUpdateOptions) -> Result<()> {
    let SelfUpdateOptions {
        check_only,
        yes,
        scope,
        json,
    } = options;
    let current = env!("CARGO_PKG_VERSION");
    if scope == UpdateScope::CliOnly {
        return run_cli_only(current, check_only, yes, json);
    }
    let Some(plan) =
        chipacabra_app::self_update::check_full_from_cli(current).map_err(anyhow::Error::msg)?
    else {
        print_up_to_date(current, json)?;
        return Ok(());
    };
    print_plan(current, &plan, json)?;
    if check_only {
        std::process::exit(10);
    }
    let prompt = format!("download and install Chipacabra {}?", plan.version());
    ensure_confirmed(yes, &prompt)?;
    let outcome = chipacabra_app::self_update::install_full_from_cli(&plan, &mut |event| {
        if !json && matches!(event.stage, UpdateStage::Installing) {
            let label = match event.component {
                UpdateComponent::Gui => "Chipacabra GUI",
                UpdateComponent::Cli => "cpc CLI",
            };
            eprintln!(
                "[{}/{}] installing {label} {}...",
                event.step, event.total_steps, event.version
            );
        }
    })
    .map_err(anyhow::Error::msg)
    .context("cannot install update")?;

    if json {
        crate::json_output::print_json(
            "self-update",
            &serde_json::json!({
                "installed": true,
                "previousVersion": current,
                "version": outcome.version,
                "cliUpdated": outcome.cli_updated,
                "guiUpdated": outcome.gui_updated,
            }),
        )?;
    } else {
        println!("installed Chipacabra {}", outcome.version);
    }
    Ok(())
}

/// Runs a CLI-only update when `--cli-only` is passed.
fn run_cli_only(current: &str, check_only: bool, yes: bool, json: bool) -> Result<()> {
    let Some(update) =
        chipacabra_app::self_update::check_cli(current).map_err(anyhow::Error::msg)?
    else {
        print_up_to_date(current, json)?;
        return Ok(());
    };
    if json {
        crate::json_output::print_json(
            "self-update",
            &serde_json::json!({
                "currentVersion": current,
                "updateAvailable": true,
                "availableVersion": update.version(),
                "asset": update.asset.name,
                "assetSize": update.asset.size,
                "sha256": update.asset.sha256,
                "target": update.target,
            }),
        )?;
    } else {
        println!(
            "update available: cpc {current} -> {} ({})",
            update.version(),
            update.asset.name
        );
    }
    if check_only {
        std::process::exit(10);
    }
    let prompt = format!("download and install cpc {}?", update.version());
    ensure_confirmed(yes, &prompt)?;
    if !json {
        eprintln!("downloading {}...", update.asset.name);
    }
    chipacabra_app::self_update::install_cli(&update, &mut |_| {})
        .map_err(anyhow::Error::msg)
        .context("cannot install update")?;
    if json {
        crate::json_output::print_json(
            "self-update",
            &serde_json::json!({
                "installed": true,
                "previousVersion": current,
                "version": update.version(),
                "cliUpdated": true,
                "guiUpdated": false,
            }),
        )?;
    } else {
        println!("installed cpc {}", update.version());
    }
    Ok(())
}

/// Prints the up-to-date message in plain text or JSON.
fn print_up_to_date(current: &str, json: bool) -> Result<()> {
    if json {
        crate::json_output::print_json(
            "self-update",
            &serde_json::json!({
                "currentVersion": current,
                "updateAvailable": false,
            }),
        )?;
    } else {
        println!("cpc {current} is up to date");
    }
    Ok(())
}

/// Prints the discovered full update plan in plain text or JSON.
fn print_plan(current: &str, plan: &FullUpdatePlan, json: bool) -> Result<()> {
    if json {
        let cli_asset = plan.cli.as_ref().map(|cli| &cli.asset);
        let gui_asset = plan.gui.as_ref().map(|gui| &gui.update.asset);
        crate::json_output::print_json(
            "self-update",
            &serde_json::json!({
                "currentVersion": current,
                "updateAvailable": true,
                "availableVersion": plan.version(),
                "asset": cli_asset.map(|a| a.name.as_str()),
                "assetSize": cli_asset.and_then(|a| a.size),
                "sha256": cli_asset.map(|a| a.sha256.as_str()),
                "target": plan.cli.as_ref().map(|cli| cli.target.as_str()),
                "guiAsset": gui_asset.map(|a| a.name.as_str()),
                "guiPath": plan.gui.as_ref().map(|g| g.installed.path.display().to_string()),
            }),
        )?;
    } else {
        println!(
            "update available: Chipacabra {current} -> {}",
            plan.version()
        );
        if let Some(gui) = &plan.gui {
            println!(
                "  gui: {} ({})",
                gui.update.asset.name,
                gui.installed.path.display()
            );
        }
        if let Some(cli) = &plan.cli {
            println!("  cli: {}", cli.asset.name);
        }
    }
    Ok(())
}
