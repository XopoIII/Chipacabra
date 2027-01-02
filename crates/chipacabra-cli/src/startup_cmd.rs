//! Read-only autostart inventory command.

use anyhow::Result;
use chipacabra_core::autostart::{
    StartupAction, StartupDeleteOptions, StartupReport, perform_action, scan_with,
};

/// Lists autostart entries, optionally including advanced/system sources or
/// running the detailed scan that may ask for administrator rights.
pub(crate) fn run(advanced: bool, detailed: bool, json: bool) -> Result<()> {
    let report = scan_with(detailed);
    let entries: Vec<_> = report
        .entries
        .iter()
        .filter(|entry| advanced || (!entry.advanced && !entry.system))
        .cloned()
        .collect();
    let filtered = StartupReport {
        entries,
        warnings: report.warnings.clone(),
        warning_messages: report.warning_messages.clone(),
        detailed: report.detailed,
    };
    if json {
        crate::json_output::print_json("startup", &filtered)?;
        return Ok(());
    }
    for entry in &filtered.entries {
        let mut flags = Vec::new();
        if entry.advanced {
            flags.push("advanced");
        }
        if entry.system {
            flags.push("system");
        }
        if entry.hidden {
            flags.push("hidden");
        }
        if entry.orphaned {
            flags.push("orphaned");
        }
        println!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            entry.name,
            entry.source.key(),
            entry.state.key(),
            entry.trigger.key(),
            match entry.scope {
                chipacabra_core::autostart::StartupScope::User => "user",
                chipacabra_core::autostart::StartupScope::Machine => "machine",
            },
            flags.join(","),
            entry.program.as_deref().unwrap_or(""),
            entry.location,
        );
    }
    for warning in &filtered.warnings {
        eprintln!("warning: {warning}");
    }
    println!(
        "summary: {} entry(s), {} enabled{}",
        filtered.entries.len(),
        filtered.enabled_count(),
        if filtered.detailed { " (detailed)" } else { "" }
    );
    Ok(())
}

/// Performs one stop/start/enable/disable/delete action and prints the result.
pub(crate) fn action(action: &str, id: &str, clean_related: bool, json: bool) -> Result<()> {
    let (core_action, options) = match action {
        "stop" => (StartupAction::Stop, StartupDeleteOptions::default()),
        "start" => (StartupAction::Start, StartupDeleteOptions::default()),
        "disable" => (StartupAction::Disable, StartupDeleteOptions::default()),
        "enable" => (StartupAction::Enable, StartupDeleteOptions::default()),
        "delete" => (
            StartupAction::Delete,
            StartupDeleteOptions { clean_related },
        ),
        other => anyhow::bail!("unknown startup action: {other}"),
    };
    let result = perform_action(id, core_action, &options).map_err(anyhow::Error::msg)?;
    if json {
        crate::json_output::print_json("startup-action", &result)?;
        return Ok(());
    }
    println!(
        "{} {}: {}",
        result.action,
        result.name,
        if result.removed_paths.is_empty() && result.removed_registry_keys.is_empty() {
            "ok".to_owned()
        } else {
            format!(
                "removed {} path(s), {} registry key(s)",
                result.removed_paths.len(),
                result.removed_registry_keys.len()
            )
        }
    );
    for path in &result.removed_paths {
        println!("removed: {path}");
    }
    for key in &result.removed_registry_keys {
        println!("removed registry: {key}");
    }
    for note in &result.notes {
        println!("{note}");
    }
    for warning in &result.warnings {
        eprintln!("warning: {warning}");
    }
    if let Some(quarantine_id) = &result.quarantine_id {
        println!("quarantine: {quarantine_id}");
    }
    Ok(())
}
