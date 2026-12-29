//! `cpc upgrade` implementation with filters, batch policy and summaries.

use std::io::IsTerminal;
use std::path::Path;

use anyhow::{Result, bail};
use chipacabra_app::aur as aur_app;
use chipacabra_app::{AppEvent, CheckMode, CheckResults, OperationContext};
use chipacabra_core::aur::AurSession;
use chipacabra_core::config::Profile;
use chipacabra_core::model::{AppUpdate, update_key};
use chipacabra_core::policy;

use crate::filters::UpdateFilter;
use crate::json_output;
use crate::upgrade_aur::{
    aur_error_rows, aur_result_rows, print_aur_outcomes, run_helper_in_terminal,
};

/// Options controlling `cpc upgrade`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "options mirror the independent CLI flags of cpc upgrade"
)]
pub(crate) struct UpgradeOptions<'a> {
    pub(crate) id: Option<&'a str>,
    pub(crate) all: bool,
    pub(crate) auto: bool,
    pub(crate) aur_all: bool,
    pub(crate) aur_helper: Option<&'a str>,
    pub(crate) dry_run: bool,
    pub(crate) json: bool,
    pub(crate) close_blockers: bool,
    pub(crate) yes: bool,
    pub(crate) stop_on_error: bool,
    pub(crate) filter: &'a UpdateFilter,
}

/// Installs selected updates (or prints the exact execution plan on `--dry-run`).
pub(crate) fn upgrade(profile_path: &Path, options: UpgradeOptions<'_>) -> Result<()> {
    if !options.all && !options.auto && options.id.is_none() && !options.aur_all {
        bail!("pass --id <package>, --all, --auto or --aur-all");
    }
    let profile = Profile::load_or_default_merged(profile_path)?;
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    let selected_all: Vec<AppUpdate> = if options.aur_all {
        all_aur_updates(&results)
    } else {
        select_updates(&profile, &results, &options)
    };
    let known_total = if options.aur_all {
        selected_all.len()
    } else {
        results
            .updates
            .iter()
            .chain(&results.skipped)
            .filter(|update| options.filter.allows_update(update))
            .count()
    };
    let (mut aur_updates, regular) = aur_app::split_updates(&selected_all);
    if options.dry_run {
        return run_dry_run(&profile, &regular, &aur_updates, &options, &results);
    }
    filter_noninteractive_aur(&mut aur_updates, &options)?;
    let selected_count = regular.len() + aur_updates.len();
    if selected_count == 0 {
        return finish_empty(&results, &options, known_total);
    }
    let session = build_session(&aur_updates, &options)?;
    let batch = execute_upgrade(
        &profile,
        &regular,
        &aur_updates,
        session,
        &options,
        &context,
    )?;
    let attempted = batch.succeeded + batch.failed;
    let summary = UpgradeSummary {
        selected: selected_count,
        total: known_total,
        succeeded: batch.succeeded,
        failed: batch.failed,
        skipped: known_total.saturating_sub(attempted),
        cancelled: batch.cancelled,
        log_path: batch.log_path,
        results: batch.result_rows,
    };
    print_summary(&summary, options.json)?;
    if summary.failed > 0 {
        bail!("{} upgrade(s) failed", summary.failed);
    }
    Ok(())
}

/// Handles the `--dry-run` plan output.
fn run_dry_run(
    profile: &Profile,
    regular: &[AppUpdate],
    aur_updates: &[AppUpdate],
    options: &UpgradeOptions<'_>,
    results: &CheckResults,
) -> Result<()> {
    let mut items = crate::upgrade_plan::build_items(profile, regular);
    if !aur_updates.is_empty() {
        let selection = aur_app::select_helper(options.aur_helper)?;
        let session = if options.aur_all {
            aur_app::all_session(&selection)
        } else {
            aur_app::selected_session(&selection, aur_updates)?
        };
        items.push(crate::upgrade_plan::build_aur_session_item(
            &session,
            aur_updates,
        ));
    }
    if items.is_empty() && results.errors.is_empty() {
        if options.json {
            json_output::print_json("upgrade", &Vec::<serde_json::Value>::new())?;
        } else {
            println!("nothing to upgrade");
        }
        return Ok(());
    }
    if items.is_empty() {
        bail!("cannot check every provider");
    }
    if options.json {
        let values = crate::upgrade_plan::items_json(&items)?;
        json_output::print_json("upgrade", &values)?;
    } else {
        crate::upgrade_plan::print_plan_text(&items);
    }
    Ok(())
}

/// Prints or emits the empty upgrade summary.
fn finish_empty(
    results: &CheckResults,
    options: &UpgradeOptions<'_>,
    known_total: usize,
) -> Result<()> {
    if !results.errors.is_empty() {
        bail!("cannot check every provider");
    }
    if options.json {
        print_summary(&UpgradeSummary::empty(known_total), true)?;
    } else {
        println!("nothing to upgrade");
    }
    Ok(())
}

/// Drops AUR updates when no interactive terminal is attached, failing for
/// explicit AUR requests and skipping them for broad selections.
fn filter_noninteractive_aur(
    aur_updates: &mut Vec<AppUpdate>,
    options: &UpgradeOptions<'_>,
) -> Result<()> {
    if aur_updates.is_empty() || interactive_terminal() {
        return Ok(());
    }
    if options.aur_all || options.id.is_some() {
        bail!("AUR updates require an interactive terminal (interactive-required)");
    }
    for update in aur_updates.iter() {
        eprintln!(
            "skipping AUR update {}: interactive terminal required",
            update.package
        );
    }
    aur_updates.clear();
    Ok(())
}

/// Builds the AUR helper session when AUR updates are selected.
fn build_session(
    aur_updates: &[AppUpdate],
    options: &UpgradeOptions<'_>,
) -> Result<Option<AurSession>> {
    if aur_updates.is_empty() {
        return Ok(None);
    }
    let selection = aur_app::select_helper(options.aur_helper)?;
    if options.aur_all {
        Ok(Some(aur_app::all_session(&selection)))
    } else {
        Ok(Some(aur_app::selected_session(&selection, aur_updates)?))
    }
}

/// Combined outcome of repository updates and one AUR helper session.
struct BatchOutcome {
    succeeded: usize,
    failed: usize,
    cancelled: bool,
    log_path: Option<String>,
    result_rows: Vec<serde_json::Value>,
}

/// Runs repository updates first, then the AUR helper session when the
/// repository step completed successfully.
fn execute_upgrade(
    profile: &Profile,
    regular: &[AppUpdate],
    aur_updates: &[AppUpdate],
    session: Option<AurSession>,
    options: &UpgradeOptions<'_>,
    context: &OperationContext,
) -> Result<BatchOutcome> {
    let mut outcome = BatchOutcome {
        succeeded: 0,
        failed: 0,
        cancelled: false,
        log_path: None,
        result_rows: Vec::new(),
    };
    if !regular.is_empty() {
        authorize_privileged_updates(regular)?;
        let (summary, rows) = execute_batch(profile, regular, options, context);
        outcome.succeeded = summary.succeeded;
        outcome.failed = summary.failed;
        outcome.cancelled = summary.cancelled;
        outcome.log_path = summary.log_path;
        outcome.result_rows = rows;
    }
    if let Some(session) = session {
        if outcome.failed > 0 || outcome.cancelled {
            eprintln!(
                "skipping AUR updates because repository updates did not complete successfully"
            );
        } else {
            run_aur_session(&mut outcome, &session, aur_updates, options)?;
        }
    }
    Ok(outcome)
}

/// Runs one interactive AUR helper session and merges its results.
fn run_aur_session(
    outcome: &mut BatchOutcome,
    session: &AurSession,
    aur_updates: &[AppUpdate],
    options: &UpgradeOptions<'_>,
) -> Result<()> {
    println!("running: {}", session.display);
    match aur_app::run_session(session, aur_updates, run_helper_in_terminal) {
        Ok(summary) => {
            outcome.succeeded += summary.updated();
            outcome.failed += summary.failed();
            outcome.cancelled |= summary.cancelled();
            if outcome.log_path.is_none() {
                outcome.log_path.clone_from(&summary.log_path);
            }
            if options.json {
                outcome.result_rows.extend(aur_result_rows(&summary));
            } else {
                print_aur_outcomes(&summary);
            }
        }
        Err(error) => {
            eprintln!("AUR session failed: {error}");
            outcome.failed += aur_updates.len();
            if options.json {
                outcome
                    .result_rows
                    .extend(aur_error_rows(aur_updates, &error.to_string()));
            }
        }
    }
    Ok(())
}

/// Selects every outdated AUR package from check results.
fn all_aur_updates(results: &CheckResults) -> Vec<AppUpdate> {
    results
        .updates
        .iter()
        .filter(|update| update.provider == chipacabra_core::aur::PROVIDER_ID)
        .filter(|update| !update.is_pending_reboot())
        .cloned()
        .collect()
}

/// Whether both standard streams are attached to an interactive terminal.
fn interactive_terminal() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// Runs the selected update batch and collects machine-readable results.
fn execute_batch(
    profile: &Profile,
    selected: &[AppUpdate],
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
fn authorize_privileged_updates(updates: &[AppUpdate]) -> Result<()> {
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
    results: &CheckResults,
    options: &UpgradeOptions<'_>,
) -> Vec<AppUpdate> {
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
