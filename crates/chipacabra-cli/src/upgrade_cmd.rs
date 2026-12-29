//! `cpc upgrade` implementation with filters, batch policy and summaries.

use std::io::IsTerminal;
use std::path::Path;

use anyhow::{Result, bail};
use chipacabra_app::aur as aur_app;
use chipacabra_app::{CheckMode, CheckResults, OperationContext};
use chipacabra_core::aur::AurSession;
use chipacabra_core::config::Profile;
use chipacabra_core::model::{AppUpdate, update_key};
use chipacabra_core::policy;

use crate::filters::UpdateFilter;
use crate::json_output;
use crate::upgrade_aur::{
    aur_error_rows, aur_result_rows, aur_skipped_rows, print_aur_outcomes, run_helper_in_terminal,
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
    let settings = chipacabra_core::gui_settings::load();
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    let selected_all: Vec<AppUpdate> = if options.aur_all {
        all_aur_updates(&results)
    } else {
        select_updates(&profile, &results, &options, &settings)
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
    let skipped_rows = filter_noninteractive_aur(&mut aur_updates, &options)?;
    let selected_count = regular.len() + aur_updates.len();
    if selected_count == 0 && skipped_rows.is_empty() {
        return finish_empty(&results, &options, known_total);
    }
    let session = build_session(&aur_updates, &options)?;
    let mut batch = execute_upgrade(
        &profile,
        profile_path,
        &regular,
        &aur_updates,
        session,
        &options,
        &context,
    )?;
    if !skipped_rows.is_empty() {
        let mut rows = skipped_rows;
        rows.extend(batch.result_rows);
        batch.result_rows = rows;
    }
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
) -> Result<Vec<serde_json::Value>> {
    if aur_updates.is_empty() || interactive_terminal() {
        return Ok(Vec::new());
    }
    if options.aur_all || options.id.is_some() {
        bail!("AUR updates require an interactive terminal (interactive-required)");
    }
    let skipped = if options.json {
        aur_skipped_rows(aur_updates)
    } else {
        Vec::new()
    };
    for update in aur_updates.iter() {
        eprintln!(
            "skipping AUR update {}: interactive terminal required",
            update.package
        );
    }
    aur_updates.clear();
    Ok(skipped)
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
    profile_path: &Path,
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
        let (summary, rows) = crate::upgrade_batch::run_batch(
            profile,
            profile_path,
            regular,
            options.close_blockers || options.yes,
            options.stop_on_error,
            options.json,
            context,
        )?;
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
    settings: &chipacabra_core::gui_settings::GuiSettings,
) -> Vec<AppUpdate> {
    let today = policy::today_days();
    let mut selected = Vec::new();
    for update in &results.updates {
        if !options.filter.allows_update(update) {
            continue;
        }
        let allowed_auto =
            profile.allows_auto_with(update, results.hints.get(&update_key(update)), today);
        if !selection_allowed(
            &update.provider,
            &update.package,
            options,
            allowed_auto,
            settings,
        ) {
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

/// Whether one update passes bulk selection flags while honoring ignored providers.
fn selection_allowed(
    provider: &str,
    package: &str,
    options: &UpgradeOptions<'_>,
    allowed_auto: bool,
    settings: &chipacabra_core::gui_settings::GuiSettings,
) -> bool {
    let explicit_id = options.id == Some(package);
    let explicit_provider = options
        .filter
        .providers
        .iter()
        .any(|candidate| candidate.trim().eq_ignore_ascii_case(provider));
    let ignored = !explicit_id && !explicit_provider && settings.provider_ignored(provider);
    explicit_id || (!ignored && (options.all || (options.auto && allowed_auto)))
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

#[cfg(test)]
mod tests {
    use super::{UpgradeOptions, selection_allowed};
    use chipacabra_core::gui_settings::GuiSettings;

    fn options<'a>(
        id: Option<&'a str>,
        all: bool,
        auto: bool,
        filter: &'a crate::filters::UpdateFilter,
    ) -> UpgradeOptions<'a> {
        UpgradeOptions {
            id,
            all,
            auto,
            aur_all: false,
            aur_helper: None,
            dry_run: false,
            json: false,
            close_blockers: false,
            yes: false,
            stop_on_error: false,
            filter,
        }
    }

    #[test]
    fn ignored_provider_is_excluded_from_bulk_but_explicit_selection_wins() {
        let ignored = GuiSettings {
            ignored_providers: vec!["gem".to_owned()],
            ..GuiSettings::default()
        };
        let empty = crate::filters::UpdateFilter::default();
        let all = options(None, true, false, &empty);
        assert!(!selection_allowed("gem", "rake", &all, false, &ignored));
        assert!(selection_allowed(
            "winget", "Git.Git", &all, false, &ignored
        ));
        let explicit_id = options(Some("rake"), false, false, &empty);
        assert!(selection_allowed(
            "gem",
            "rake",
            &explicit_id,
            false,
            &ignored
        ));
        let provider_filter = crate::filters::UpdateFilter {
            providers: vec!["gem".to_owned()],
            ..crate::filters::UpdateFilter::default()
        };
        let explicit_provider = options(None, true, false, &provider_filter);
        assert!(selection_allowed(
            "gem",
            "rake",
            &explicit_provider,
            false,
            &ignored
        ));
        let auto = options(None, false, true, &empty);
        assert!(!selection_allowed("gem", "rake", &auto, true, &ignored));
        assert!(selection_allowed(
            "winget", "Git.Git", &auto, true, &ignored
        ));
    }
}
