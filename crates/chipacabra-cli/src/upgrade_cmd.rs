//! `cpc upgrade` implementation with filters, batch policy and summaries.

use std::path::Path;

use anyhow::{Result, bail};
use chipacabra_app::{AppEvent, CheckMode, OperationContext};
use chipacabra_core::config::Profile;
use chipacabra_core::model::update_key;
use chipacabra_core::policy;

use crate::filters::UpdateFilter;
use crate::json_output;

/// Options controlling `cpc upgrade`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "options mirror the independent CLI flags of cpc upgrade"
)]
pub(crate) struct UpgradeOptions<'a> {
    pub(crate) id: Option<&'a str>,
    pub(crate) all: bool,
    pub(crate) auto: bool,
    pub(crate) dry_run: bool,
    pub(crate) json: bool,
    pub(crate) close_blockers: bool,
    pub(crate) yes: bool,
    pub(crate) stop_on_error: bool,
    pub(crate) filter: &'a UpdateFilter,
}

/// Installs selected updates (or prints the exact execution plan on `--dry-run`).
pub(crate) fn upgrade(profile_path: &Path, options: UpgradeOptions<'_>) -> Result<()> {
    if !options.all && !options.auto && options.id.is_none() {
        bail!("pass --id <package>, --all or --auto");
    }
    let profile = Profile::load_or_default_merged(profile_path)?;
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    let selected = select_updates(&profile, &results, &options);
    let known_total = results
        .updates
        .iter()
        .chain(&results.skipped)
        .filter(|update| options.filter.allows_update(update))
        .count();
    if options.dry_run {
        let items = crate::upgrade_plan::build_items(&profile, &selected);
        if items.is_empty() && results.errors.is_empty() {
            if options.json {
                json_output::print_json("upgrade", &Vec::<serde_json::Value>::new())?;
            } else {
                println!("nothing to upgrade");
            }
            return Ok(());
        }
        if items.is_empty() && !results.errors.is_empty() {
            bail!("cannot check every provider");
        }
        if options.json {
            let values = crate::upgrade_plan::items_json(&items)?;
            json_output::print_json("upgrade", &values)?;
        } else {
            crate::upgrade_plan::print_plan_text(&items);
        }
        return Ok(());
    }
    if selected.is_empty() {
        if !results.errors.is_empty() {
            bail!("cannot check every provider");
        }
        if options.json {
            print_summary(&UpgradeSummary::empty(known_total), true)?;
        } else {
            println!("nothing to upgrade");
        }
        return Ok(());
    }
    authorize_privileged_updates(&selected)?;
    let selected_count = selected.len();
    let json = options.json;
    let (summary, result_rows) = execute_batch(&profile, &selected, &options, &context);
    let attempted = summary.succeeded + summary.failed;
    let skipped = known_total.saturating_sub(attempted);
    let summary = UpgradeSummary {
        selected: selected_count,
        total: known_total,
        succeeded: summary.succeeded,
        failed: summary.failed,
        skipped,
        cancelled: summary.cancelled,
        log_path: summary.log_path,
        results: result_rows,
    };
    print_summary(&summary, json)?;
    if summary.failed > 0 {
        bail!("{} upgrade(s) failed", summary.failed);
    }
    Ok(())
}

/// Runs the selected update batch and collects machine-readable results.
fn execute_batch(
    profile: &Profile,
    selected: &[chipacabra_core::model::AppUpdate],
    options: &UpgradeOptions<'_>,
    context: &OperationContext,
) -> (chipacabra_app::InstallSummary, Vec<serde_json::Value>) {
    let json = options.json;
    let mut result_rows: Vec<serde_json::Value> = Vec::new();
    let mut sink = |event: AppEvent| match event {
        AppEvent::InstallProgress(progress) => {
            if !json {
                println!("upgrading {} ({})", progress.name, progress.package);
            }
        }
        AppEvent::InstallResult(result) => {
            if json {
                result_rows.push(serde_json::json!({
                    "name": result.name,
                    "package": result.package,
                    "ok": result.ok,
                    "error": result.error,
                    "blockers": result.blockers,
                    "elapsedMs": result.elapsed_ms,
                }));
            } else if result.ok {
                println!("done: {}", result.package);
            } else {
                eprintln!(
                    "failed: {} ({}): {}",
                    result.name,
                    result.package,
                    result.error.as_deref().unwrap_or("unknown error")
                );
                if !result.blockers.is_empty() {
                    eprintln!("{}", chipacabra_core::blockers::message(&result.blockers));
                }
            }
        }
        _ => {}
    };
    let close_blockers = options.close_blockers || options.yes;
    let mut confirm_blockers = |blockers: &[chipacabra_core::blockers::Blocker]| {
        let message = format!(
            "blocked by: {}",
            chipacabra_core::blockers::describe(blockers)
        );
        if json {
            eprintln!("{message}");
        } else {
            println!("{message}");
        }
        let should_close = close_blockers || crate::commands::confirm_close_blockers();
        if !should_close {
            eprintln!("hint: close the blocking process and retry, or pass --close-blockers");
        }
        should_close
    };
    let policy = chipacabra_app::install::InstallBatchPolicy {
        stop_on_error: options.stop_on_error,
        preflight_blockers: true,
    };
    let summary = chipacabra_app::install::install_batch_with_blockers_and_policy(
        profile,
        selected,
        context,
        &mut sink,
        &mut confirm_blockers,
        policy,
    );
    drop(sink);
    (summary, result_rows)
}

/// Asks for one administrator authorisation before a privileged Linux batch.
fn authorize_privileged_updates(updates: &[chipacabra_core::model::AppUpdate]) -> Result<()> {
    #[cfg(target_os = "linux")]
    if updates
        .iter()
        .any(|update| matches!(update.provider.as_str(), "linux" | "snap" | "firmware"))
    {
        chipacabra_core::linux_privilege::authorize()
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = updates;
    Ok(())
}

/// Picks updates matching selection flags, shared filters and reboot state.
fn select_updates(
    profile: &Profile,
    results: &chipacabra_app::CheckResults,
    options: &UpgradeOptions<'_>,
) -> Vec<chipacabra_core::model::AppUpdate> {
    let today = policy::today_days();
    let mut selected = Vec::new();
    for update in &results.updates {
        if !options.filter.allows_update(update) {
            continue;
        }
        let allowed_auto =
            profile.allows_auto_with(update, results.hints.get(&update_key(update)), today);
        let matched = options.all
            || (options.auto && allowed_auto)
            || options.id == Some(update.package.as_str());
        if !matched {
            continue;
        }
        if update.is_pending_reboot() {
            if !options.json {
                println!(
                    "restart pending: {} ({}) is already installed — restart to finish",
                    update.app.name, update.package
                );
            }
            continue;
        }
        selected.push(update.clone());
    }
    selected
}

/// Serializable batch summary for `cpc upgrade`.
struct UpgradeSummary {
    selected: usize,
    total: usize,
    succeeded: usize,
    failed: usize,
    skipped: usize,
    cancelled: bool,
    log_path: Option<String>,
    results: Vec<serde_json::Value>,
}

impl UpgradeSummary {
    fn empty(total: usize) -> Self {
        Self {
            selected: 0,
            total,
            succeeded: 0,
            failed: 0,
            skipped: total,
            cancelled: false,
            log_path: None,
            results: Vec::new(),
        }
    }
}

fn print_summary(summary: &UpgradeSummary, json: bool) -> Result<()> {
    if json {
        json_output::print_json(
            "upgrade",
            &serde_json::json!({
                "selected": summary.selected,
                "total": summary.total,
                "succeeded": summary.succeeded,
                "failed": summary.failed,
                "skipped": summary.skipped,
                "cancelled": summary.cancelled,
                "logPath": summary.log_path,
                "results": summary.results,
            }),
        )?;
    } else {
        println!(
            "summary: {} succeeded, {} failed, {} skipped",
            summary.succeeded, summary.failed, summary.skipped
        );
        if let Some(log) = &summary.log_path {
            println!("log: {log}");
        }
    }
    Ok(())
}
