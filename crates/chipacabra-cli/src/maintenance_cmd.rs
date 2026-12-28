//! Source cache maintenance command.

use anyhow::{Result, bail};
use chipacabra_app::{AppEvent, OperationContext};
use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::storage::human_bytes;

use crate::actions_cmds::{authorize_linux, ensure_confirmed};

/// Converts an action's command/paths into a readable preview line.
fn print_action(action: &MaintenanceAction) {
    let size = action
        .size_bytes
        .map_or_else(|| "unknown".to_owned(), human_bytes);
    let detail = action
        .command
        .clone()
        .or_else(|| (!action.paths.is_empty()).then(|| action.paths.join(", ")))
        .unwrap_or_default();
    println!(
        "{}\t{}\t{}\t{}\t{}",
        action.id, action.provider, action.kind, size, detail
    );
    if action.requires_admin {
        println!("{}\trequires administrator rights", action.id);
    }
}

/// Runs one maintenance action and prints its progress and result.
fn execute_maintenance(
    action: &MaintenanceAction,
    context: &OperationContext,
    json: bool,
) -> std::result::Result<chipacabra_app::MaintenanceSummary, String> {
    let mut sink = |event: AppEvent| {
        if let AppEvent::CleanupProgress(progress) = event {
            let current = progress
                .current
                .unwrap_or_else(|| format!("{} item(s)", progress.done));
            eprintln!(
                "{}: {current}",
                progress.action_id.as_deref().unwrap_or(&progress.label)
            );
        }
    };
    let summary = chipacabra_app::cleanup::run_maintenance(
        &action.provider,
        &action.id,
        None,
        context,
        &mut sink,
    )
    .map_err(|error| error.to_string())?;
    if !json {
        let freed = summary.freed_bytes.map_or_else(
            || format!("{} item(s)", summary.removed_items),
            |bytes| format!("{} item(s), {}", summary.removed_items, human_bytes(bytes)),
        );
        println!(
            "{}: {}",
            summary.action_id,
            if summary.cancelled {
                format!("cancelled ({freed})")
            } else {
                freed
            }
        );
    }
    Ok(summary)
}

/// Resolves base maintenance provider names from `--provider` filter values
/// (stripping `:target` suffixes such as `wsl:ubuntu` so `maintenance_plan`
/// discovers actions before `UpdateFilter::allows_maintenance` narrows them).
fn requested_providers(filter: &crate::filters::UpdateFilter) -> Vec<String> {
    if filter.providers.is_empty() {
        return chipacabra_app::cleanup::default_maintenance_providers();
    }
    let mut providers = Vec::new();
    for raw in &filter.providers {
        let base = raw
            .trim()
            .split(':')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !base.is_empty() && !providers.contains(&base) {
            providers.push(base);
        }
    }
    providers
}

/// Previews and optionally runs maintenance actions.
pub(crate) fn run_maintenance(
    filter: &crate::filters::UpdateFilter,
    dry_run: bool,
    yes: bool,
    json: bool,
) -> Result<()> {
    let providers = requested_providers(filter);
    let mut actions = chipacabra_app::cleanup::maintenance_plan(&providers);
    let had_only = filter.only.iter().any(|value| !value.trim().is_empty());
    actions.retain(|action| filter.allows_maintenance(action));
    if actions.is_empty() && had_only {
        bail!("no maintenance action matched --only");
    }
    if actions.is_empty() {
        bail!("no maintenance actions available for the selected providers");
    }
    if dry_run {
        if json {
            crate::json_output::print_json("maintenance", &actions)?;
        } else {
            for action in &actions {
                print_action(action);
            }
        }
        return Ok(());
    }
    if !json {
        for action in &actions {
            print_action(action);
        }
    }
    ensure_confirmed(yes, &format!("run {} cleanup action(s)?", actions.len()))?;
    authorize_linux(actions.iter().any(|action| action.requires_admin))?;
    let context = OperationContext::new();
    let mut summaries = Vec::new();
    let mut errors = Vec::new();
    for action in &actions {
        match execute_maintenance(action, &context, json) {
            Ok(summary) => summaries.push(summary),
            Err(error) => {
                if !json {
                    eprintln!("failed: {}/{}: {error}", action.provider, action.id);
                }
                errors.push(serde_json::json!({
                    "provider": action.provider,
                    "actionId": action.id,
                    "error": error,
                }));
            }
        }
    }
    if json {
        crate::json_output::print_json(
            "maintenance",
            &serde_json::json!({
                "results": summaries,
                "errors": errors,
            }),
        )?;
    }
    if !errors.is_empty() {
        bail!("{} maintenance action(s) failed", errors.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::requested_providers;
    use crate::filters::UpdateFilter;

    #[test]
    fn extracts_base_provider_names_for_scoped_filters() {
        let filter = UpdateFilter {
            providers: vec![
                "wsl:Ubuntu".to_owned(),
                "WSL:Debian".to_owned(),
                "brew".to_owned(),
            ],
            ..UpdateFilter::default()
        };
        assert_eq!(requested_providers(&filter), vec!["wsl", "brew"]);
    }
}
