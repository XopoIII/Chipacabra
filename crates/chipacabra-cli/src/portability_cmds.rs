//! `cpc export` and `cpc import` commands.

use std::io::Read as _;
use std::path::Path;

use anyhow::{Context as _, Result, anyhow};
use chipacabra_core::config::Profile;
use chipacabra_core::portability::{self, ExportInput, Format, ImportContext, ImportPlan};

use crate::cli::InterchangeFormat;

/// Exports installed software and profile rules in one deterministic format.
pub(crate) fn run_export(
    format: InterchangeFormat,
    output: Option<&Path>,
    profile_path: &Path,
) -> Result<()> {
    let format = Format::from(format);
    let profile = Profile::load_or_default_merged(profile_path)?;
    let apps = chipacabra_app::updates::installed_apps();
    let winget_packages = match format {
        Format::Json | Format::Winget => chipacabra_core::providers::winget::listed_packages(),
        Format::Brewfile => Vec::new(),
    };
    let brew_taps = match format {
        Format::Brewfile => chipacabra_core::providers::brew::installed_taps(),
        Format::Json | Format::Winget => Vec::new(),
    };
    let input = ExportInput {
        profile: &profile,
        apps: &apps,
        winget_packages: &winget_packages,
        brew_taps: &brew_taps,
    };
    let text = portability::export(format, &input).map_err(|error| anyhow!(error.to_string()))?;
    if let Some(path) = output {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        std::fs::write(path, format!("{text}\n"))
            .with_context(|| format!("cannot write {}", path.display()))?;
    } else {
        println!("{text}");
    }
    Ok(())
}

/// Previews and optionally applies an export file to the main profile.
pub(crate) fn run_import(
    format: InterchangeFormat,
    file: &str,
    dry_run: bool,
    yes: bool,
    json: bool,
    profile_path: &Path,
) -> Result<()> {
    let format = Format::from(format);
    let text = read_input(file)?;
    let main = Profile::load_or_default(profile_path)?;
    let merged = Profile::load_or_default_merged(profile_path)?;
    let (apps, winget_packages) = if format == Format::Winget {
        (
            chipacabra_app::updates::installed_apps(),
            chipacabra_core::providers::winget::listed_packages(),
        )
    } else {
        (Vec::new(), Vec::new())
    };
    let context = ImportContext {
        profile: &merged,
        apps: &apps,
        winget_packages: &winget_packages,
    };
    let plan = portability::plan_import(format, &text, &context)
        .map_err(|error| anyhow!(error.to_string()))?;
    if dry_run {
        if json {
            print_import_json(false, &plan)?;
        } else {
            print_import_plan(&plan);
            println!("dry run: no changes written");
        }
        return Ok(());
    }
    if !plan.has_changes() {
        if json {
            print_import_json(false, &plan)?;
        } else {
            print_import_plan(&plan);
            println!("nothing to import");
        }
        return Ok(());
    }
    if !json {
        print_import_plan(&plan);
    }
    let changes = plan.additions.len() + policy_change_count(&plan);
    crate::actions_cmds::ensure_confirmed(
        yes,
        &format!("apply {changes} change(s) to {}?", profile_path.display()),
    )?;
    let mut updated = main;
    portability::apply_import(&mut updated, &plan);
    updated.save(profile_path)?;
    if json {
        print_import_json(true, &plan)?;
    } else {
        println!(
            "imported: {} rule(s) added, {} unchanged, {} conflict(s), {} skipped",
            plan.additions.len(),
            plan.unchanged.len(),
            plan.conflicts.len(),
            plan.skipped.len()
        );
    }
    Ok(())
}

/// Reads an import file or standard input.
fn read_input(file: &str) -> Result<String> {
    if file == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| anyhow!("cannot read standard input: {error}"))?;
        return Ok(text);
    }
    std::fs::read_to_string(file).map_err(|error| anyhow!("cannot read {file}: {error}"))
}

/// Prints the import envelope with the applied flag.
fn print_import_json(applied: bool, plan: &ImportPlan) -> Result<()> {
    let value = serde_json::json!({
        "applied": applied,
        "plan": plan,
    });
    crate::json_output::print_json("import", &value)
}

/// Counts policy fields the plan would fill in.
fn policy_change_count(plan: &ImportPlan) -> usize {
    usize::from(plan.policy.auto_cooldown_days.is_some())
        + usize::from(plan.policy.auto_major_upgrades.is_some())
        + usize::from(plan.policy.major_only.is_some())
        + usize::from(plan.policy.security_advisories.is_some())
}

/// Prints a human-readable import preview.
fn print_import_plan(plan: &ImportPlan) {
    println!("format: {}", plan.format.as_str());
    if !plan.additions.is_empty() {
        println!("add: {} rule(s)", plan.additions.len());
        for rule in &plan.additions {
            println!("  + {}", rule_line(rule));
        }
    }
    if !plan.conflicts.is_empty() {
        println!(
            "conflicts: {} rule(s), local definitions kept",
            plan.conflicts.len()
        );
        for conflict in &plan.conflicts {
            println!("  ! {}", rule_line(&conflict.rule));
        }
    }
    if !plan.unchanged.is_empty() {
        println!("unchanged: {} rule(s)", plan.unchanged.len());
        for rule in &plan.unchanged {
            println!("  = {}", rule_line(rule));
        }
    }
    if !plan.policy.is_default() {
        println!("policy:");
        if let Some(days) = plan.policy.auto_cooldown_days {
            println!("  auto_cooldown_days = {days}");
        }
        if let Some(enabled) = plan.policy.auto_major_upgrades {
            println!("  auto_major_upgrades = {enabled}");
        }
        if let Some(enabled) = plan.policy.major_only {
            println!("  major_only = {enabled}");
        }
        if let Some(enabled) = plan.policy.security_advisories {
            println!("  security_advisories = {enabled}");
        }
    }
    if !plan.skipped.is_empty() {
        println!("skipped: {}", plan.skipped.len());
        for skip in &plan.skipped {
            println!("  - {}: {}", skip.entry, skip.reason);
        }
    }
    for note in &plan.notes {
        println!("note: {note}");
    }
}

/// Formats one rule for the import preview.
fn rule_line(rule: &chipacabra_core::config::AppRule) -> String {
    let source = rule
        .source
        .as_deref()
        .map_or_else(String::new, |source| format!(":{source}"));
    let distro = rule
        .distro
        .as_deref()
        .map_or_else(String::new, |distro| format!("@{distro}"));
    format!(
        "{} ({}/{}{source}{distro})",
        rule.name, rule.provider, rule.id
    )
}
