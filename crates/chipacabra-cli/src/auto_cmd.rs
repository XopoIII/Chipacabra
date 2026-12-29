//! Unattended (`cpc auto`) runs with allow/block lists, contexts and audit logs.

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use chipacabra_app::{AppEvent, CheckMode, OperationContext};
use chipacabra_core::automation::{self, ScheduleMode};
use chipacabra_core::config::Profile;
use chipacabra_core::gui_settings::{self, GuiSettings};
use chipacabra_core::model::{AppUpdate, update_key};
use chipacabra_core::oplog::OperationLog;
use chipacabra_core::policy;
use chipacabra_core::unattended::{
    self, AutoDecision, Privilege, UnattendedLists, evaluate_update,
};

/// Options for `cpc auto`.
pub(crate) struct AutoOptions {
    pub(crate) mode: String,
    pub(crate) dry_run: bool,
    pub(crate) silent: bool,
    pub(crate) log: Option<PathBuf>,
    pub(crate) include_list: Option<PathBuf>,
    pub(crate) exclude_list: Option<PathBuf>,
}

/// Runs an unattended check or update, or previews its effective decisions.
pub(crate) fn run(profile_path: &Path, options: AutoOptions) -> Result<()> {
    let mode =
        ScheduleMode::parse(&options.mode).ok_or_else(|| anyhow!("mode must be notify or auto"))?;
    let lists = UnattendedLists::load(
        profile_path,
        options.include_list.as_deref(),
        options.exclude_list.as_deref(),
    )
    .map_err(|error| anyhow!(error.to_string()))?;
    if options.dry_run {
        return dry_run(profile_path, &lists, mode, options.silent);
    }
    let sync_error = chipacabra_app::profile::auto_sync(profile_path);
    if !options.silent {
        crate::commands::print_sync_warning(sync_error.as_deref());
    }
    let profile = Profile::load_or_default_merged(profile_path)?;
    let mut log = open_log(options.log.as_deref())?;
    log_record(
        &mut log,
        &format!(
            "start auto mode={} profile={} include-list={} exclude-list={}",
            mode.as_str(),
            profile_path.display(),
            lists.include_path.display(),
            lists.exclude_path.display()
        ),
    );
    let privilege = unattended::current_privilege();
    log_record(&mut log, &format!("privilege: {}", privilege.as_str()));
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    let _ = crate::commands::snapshot_from_results(&results).save();
    for error in &results.errors {
        eprintln!("error: {error}");
        log_record(&mut log, &format!("provider error: {error}"));
    }
    let settings = gui_settings::load();
    let decisions = evaluate_all(&profile, &lists, &results, privilege, &settings);
    if mode == ScheduleMode::Auto {
        let eligible = eligible_updates(&results, &decisions);
        let outcome = run_auto(
            &profile,
            &eligible,
            &decisions,
            &results,
            &mut log,
            options.silent,
        );
        finish_log(&mut log, options.silent);
        outcome?;
        if !results.errors.is_empty() {
            bail!("{} provider(s) failed", results.errors.len());
        }
        return Ok(());
    }
    run_notify(&results, &decisions, &mut log, options.silent);
    finish_log(&mut log, options.silent);
    if !results.errors.is_empty() {
        bail!("{} provider(s) failed", results.errors.len());
    }
    if active_update_count(&decisions) == 0 {
        Ok(())
    } else {
        std::process::exit(10);
    }
}

/// Evaluates every offered update against lists, rules, policy and context.
fn evaluate_all(
    profile: &Profile,
    lists: &UnattendedLists,
    results: &chipacabra_app::CheckResults,
    privilege: Privilege,
    settings: &GuiSettings,
) -> Vec<AutoDecision> {
    let today = policy::today_days();
    results
        .updates
        .iter()
        .map(|update| {
            let mut decision = evaluate_update(
                profile,
                lists,
                update,
                results.hints.get(&update_key(update)),
                today,
                privilege,
            );
            if settings.provider_ignored(&update.provider) {
                decision.eligible = false;
                decision.source = None;
                "ignored-provider".clone_into(&mut decision.reason);
                decision.detail =
                    format!("provider {} is ignored in local settings", update.provider);
            }
            decision
        })
        .collect()
}

/// Number of offered updates that are not excluded by an ignored provider.
fn active_update_count(decisions: &[AutoDecision]) -> usize {
    decisions
        .iter()
        .filter(|decision| decision.reason != "ignored-provider")
        .count()
}

/// Collects eligible update clones.
fn eligible_updates(
    results: &chipacabra_app::CheckResults,
    decisions: &[AutoDecision],
) -> Vec<AppUpdate> {
    results
        .updates
        .iter()
        .zip(decisions)
        .filter(|(_, decision)| decision.eligible)
        .map(|(update, _)| update.clone())
        .collect()
}

/// Previews effective lists, rules and per-update decisions.
fn dry_run(
    profile_path: &Path,
    lists: &UnattendedLists,
    mode: ScheduleMode,
    silent: bool,
) -> Result<()> {
    let profile = Profile::load_or_default_merged(profile_path)?;
    let privilege = unattended::current_privilege();
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    let settings = gui_settings::load();
    let decisions = evaluate_all(&profile, lists, &results, privilege, &settings);
    if !silent {
        print!(
            "{}",
            format_dry_run(&profile, lists, mode, privilege, &results, &decisions)
        );
    }
    if !results.errors.is_empty() {
        bail!("{} provider(s) failed", results.errors.len());
    }
    Ok(())
}

/// Formats effective rules, context and decisions for `cpc auto --dry-run`.
fn format_dry_run(
    profile: &Profile,
    lists: &UnattendedLists,
    mode: ScheduleMode,
    privilege: Privilege,
    results: &chipacabra_app::CheckResults,
    decisions: &[AutoDecision],
) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    let _ = writeln!(out, "mode: {}", mode.as_str());
    let _ = writeln!(out, "privilege: {}", privilege.as_str());
    let _ = writeln!(
        out,
        "include-list: {} ({} pattern(s))",
        lists.include_path.display(),
        lists.included.len()
    );
    for pattern in &lists.included {
        let _ = writeln!(out, "  include: {pattern}");
    }
    let _ = writeln!(
        out,
        "exclude-list: {} ({} pattern(s))",
        lists.exclude_path.display(),
        lists.excluded.len()
    );
    for pattern in &lists.excluded {
        let _ = writeln!(out, "  exclude: {pattern}");
    }
    let rules: Vec<&chipacabra_core::config::AppRule> = profile
        .apps
        .iter()
        .filter(|rule| rule.auto || rule.context.is_some())
        .collect();
    if rules.is_empty() {
        out.push_str("rules: none (no auto = true or execution-context rules)\n");
    } else {
        out.push_str("rules:\n");
        for rule in rules {
            let _ = writeln!(
                out,
                "  {}{} ({}/{} {}) context={}",
                if rule.auto { "auto " } else { "" },
                rule.name,
                rule.provider,
                rule.id,
                rule.distro.as_deref().unwrap_or("host"),
                rule.context.unwrap_or_default().as_str()
            );
        }
    }
    for (update, decision) in results.updates.iter().zip(decisions) {
        let _ = writeln!(out, "{}", decision_line(update, decision));
    }
    let eligible = decisions
        .iter()
        .filter(|decision| decision.eligible)
        .count();
    let _ = writeln!(
        out,
        "summary: {eligible} eligible, {} offered, {} provider error(s)",
        results.updates.len(),
        results.errors.len()
    );
    out
}

/// Formats one update decision for dry-run output and logs.
fn decision_line(update: &AppUpdate, decision: &AutoDecision) -> String {
    let label = if decision.eligible { "ALLOW" } else { "SKIP" };
    let outcome = if decision.eligible {
        format!(
            "source={}\t{}",
            decision.source.as_deref().unwrap_or("-"),
            decision.detail
        )
    } else {
        format!("{}: {}", decision.reason, decision.detail)
    };
    format!(
        "{label}\t{}\t{}\t[{}]\tcontext={}\t{outcome}",
        update.app.name, update.package, update.provider, decision.context
    )
}

/// Logs all decisions before an unattended auto run.
fn log_decisions(
    log: &mut Option<OperationLog>,
    updates: &[AppUpdate],
    decisions: &[AutoDecision],
) {
    for (update, decision) in updates.iter().zip(decisions) {
        log_record(log, &decision_line(update, decision));
    }
}

/// Runs the `auto` mode batch for eligible updates.
fn run_auto(
    profile: &Profile,
    eligibility: &[AppUpdate],
    decisions: &[AutoDecision],
    results: &chipacabra_app::CheckResults,
    log: &mut Option<OperationLog>,
    silent: bool,
) -> Result<()> {
    log_decisions(log, &results.updates, decisions);
    if eligibility.is_empty() {
        log_record(log, "no eligible updates");
        return Ok(());
    }
    log_record(
        log,
        &format!("installing {} eligible update(s)", eligibility.len()),
    );
    let context = OperationContext::new();
    let mut sink = |event: AppEvent| {
        if let AppEvent::InstallResult(result) = event {
            if result.ok {
                log_record(log, &format!("done: {}", result.package));
                if !silent {
                    println!("done: {}", result.package);
                }
            } else {
                let message = format!(
                    "failed: {} ({}): {}",
                    result.name,
                    result.package,
                    result.error.as_deref().unwrap_or("unknown error")
                );
                log_record(log, &message);
                if !silent {
                    eprintln!("{message}");
                }
            }
        }
    };
    let summary = chipacabra_app::install::install_batch(profile, eligibility, &context, &mut sink);
    drop(sink);
    if let Some(path) = &summary.log_path {
        log_record(log, &format!("install log: {path}"));
    }
    let body = if summary.failed == 0 {
        format!("Installed {} update(s)", summary.succeeded)
    } else if summary.succeeded == 0 {
        format!("Failed to install {} update(s)", summary.failed)
    } else {
        format!("Installed {}, failed {}", summary.succeeded, summary.failed)
    };
    log_record(log, &format!("result: {body}"));
    if !silent {
        let _ = automation::notify("Chipacabra", &body);
    }
    if summary.failed > 0 {
        bail!("{} upgrade(s) failed", summary.failed);
    }
    Ok(())
}

/// Logs and optionally notifies about updates in `notify` mode.
fn run_notify(
    results: &chipacabra_app::CheckResults,
    decisions: &[AutoDecision],
    log: &mut Option<OperationLog>,
    silent: bool,
) {
    log_decisions(log, &results.updates, decisions);
    let notified: Vec<&AppUpdate> = results
        .updates
        .iter()
        .zip(decisions)
        .filter(|(_, decision)| decision.reason != "ignored-provider")
        .map(|(update, _)| update)
        .collect();
    if notified.is_empty() {
        log_record(log, "no updates available");
        return;
    }
    let count = notified.len();
    let names: Vec<&str> = notified
        .iter()
        .take(3)
        .map(|update| update.app.name.as_str())
        .collect();
    let mut body = names.join(", ");
    if count > 3 {
        body = format!("{body} and {} more", count - 3);
    }
    log_record(log, &format!("{count} update(s) available: {body}"));
    if !silent {
        let _ = automation::notify(
            &format!(
                "{count} update{} available",
                if count == 1 { "" } else { "s" }
            ),
            &body,
        );
    }
}

/// Creates the audit log at an explicit path or in the cache log directory.
fn open_log(path: Option<&Path>) -> Result<Option<OperationLog>> {
    match path {
        Some(path) => OperationLog::create_at(path)
            .map(Some)
            .map_err(|error| anyhow!("cannot open log {}: {error}", path.display())),
        None => Ok(OperationLog::create().ok()),
    }
}

/// Records one line in the audit log when available.
fn log_record(log: &mut Option<OperationLog>, line: &str) {
    if let Some(log) = log.as_mut() {
        log.record(line);
    }
}

/// Prints the audit log path unless silent.
fn finish_log(log: &mut Option<OperationLog>, silent: bool) {
    if !silent && let Some(log) = log.as_ref() {
        println!("log: {}", log.path().display());
    }
}

#[cfg(test)]
mod tests {
    use super::{AutoDecision, format_dry_run};
    use chipacabra_core::automation::ScheduleMode;
    use chipacabra_core::config::{AppRule, ExecutionContext, Profile};
    use chipacabra_core::model::{
        AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
        Scope,
    };
    use chipacabra_core::unattended::{Privilege, UnattendedLists, evaluate_update};

    fn update() -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new("winget:7zip.7zip"),
                name: "7-Zip".to_owned(),
                publisher: None,
                version: None,
                reported_versions: ReportedVersions::default(),
                source: InstallSource::PackageManager,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta::default(),
            },
            package: "7zip.7zip".to_owned(),
            available: "26.02".to_owned(),
            provider: "winget".to_owned(),
            source: None,
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        }
    }

    #[test]
    fn dry_run_text_shows_lists_effective_rules_and_context() {
        let profile = Profile {
            apps: vec![AppRule {
                name: "7-Zip".to_owned(),
                provider: "winget".to_owned(),
                id: "7zip.7zip".to_owned(),
                source: None,
                context: Some(ExecutionContext::Elevated),
                tag_prefix: None,
                pin: None,
                asset: None,
                silent_args: None,
                sha256: None,
                skip: Vec::new(),
                skip_until: std::collections::BTreeMap::new(),
                major_only: None,
                auto: true,
                assets: std::collections::BTreeMap::new(),
                distro: None,
            }],
            ..Profile::default()
        };
        let lists = UnattendedLists {
            include_path: std::path::PathBuf::from("included_apps.txt"),
            exclude_path: std::path::PathBuf::from("excluded_apps.txt"),
            included: vec!["Mozilla*".to_owned()],
            excluded: vec!["Firefox".to_owned()],
        };
        let item = update();
        let decision = evaluate_update(&profile, &lists, &item, None, 0, Privilege::User);
        let results = chipacabra_app::CheckResults {
            updates: vec![item],
            ..chipacabra_app::CheckResults::default()
        };
        let decisions: Vec<AutoDecision> = vec![decision];
        let text = format_dry_run(
            &profile,
            &lists,
            ScheduleMode::Auto,
            Privilege::User,
            &results,
            &decisions,
        );
        assert!(text.contains("include-list: included_apps.txt (1 pattern(s))"));
        assert!(text.contains("  include: Mozilla*"));
        assert!(text.contains("  exclude: Firefox"));
        assert!(text.contains("auto 7-Zip (winget/7zip.7zip host) context=elevated"));
        assert!(text.contains("SKIP\t7-Zip\t7zip.7zip\t[winget]\tcontext=elevated"));
        assert!(text.contains("context-unavailable"));
        assert!(text.contains("summary: 0 eligible, 1 offered, 0 provider error(s)"));
    }
}

#[cfg(test)]
#[path = "auto_ignored_tests.rs"]
mod ignored_tests;
