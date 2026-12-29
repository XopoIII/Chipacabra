//! Update, skip and auto-run commands backed by `chipacabra-app`.

use std::path::Path;

use anyhow::{Result, bail};
use chipacabra_app::{CheckMode, CheckRequest, OperationContext};
use chipacabra_core::config::Profile;
use chipacabra_core::model::{InstalledApp, update_key};
use chipacabra_core::state::CheckSnapshot;
use chipacabra_core::version::AppVersion;

use crate::tools::leftover_kind_label;

pub(crate) fn scan(json: bool, unmanaged: bool, profile_path: &Path) -> Result<()> {
    let mut apps = chipacabra_app::updates::installed_apps();
    if unmanaged {
        let profile = Profile::load_or_default_merged(profile_path)?;
        apps = chipacabra_app::updates::unmanaged_apps(&profile, &apps);
    }
    if json {
        crate::json_output::print_json("scan", &apps)?;
    } else {
        for app in &apps {
            let version = app.version.as_ref().map_or("unknown", AppVersion::as_str);
            let source = source_label(app);
            let detail = app
                .meta
                .bundle_id
                .as_deref()
                .or(app.meta.cask_token.as_deref())
                .or(app.meta.formula.as_deref())
                .map_or_else(|| app.entry_id.to_string(), str::to_owned);
            println!("{}\t{version}\t{source}\t{detail}", app.name);
        }
    }
    Ok(())
}

/// Short label for how an application was discovered.
pub(crate) fn source_label(app: &InstalledApp) -> &'static str {
    use chipacabra_core::model::InstallSource;
    match app.source {
        InstallSource::MacApplication => "app",
        InstallSource::MacAppStore => "appstore",
        InstallSource::HomebrewCask => "cask",
        InstallSource::PkgInstaller => "pkg",
        InstallSource::PackageManager => {
            if app.meta.cask_token.is_some() {
                "cask"
            } else if app.meta.formula.is_some() {
                "brew"
            } else {
                "package"
            }
        }
        InstallSource::WindowsRegistry => "registry",
        InstallSource::ProgramFiles => "dir",
        InstallSource::LocalAppData => "local",
        InstallSource::AppxPackage => "appx",
        InstallSource::CliTool => "cli",
        InstallSource::WslPackage => "wsl",
        InstallSource::Driver => "driver",
        _ => "other",
    }
}

/// Prints a non-fatal profile sync warning.
pub(crate) fn print_sync_warning(error: Option<&str>) {
    if let Some(error) = error {
        eprintln!("warning: profile sync failed: {error}");
    }
}

/// Builds a legacy snapshot view from shared check results.
pub(crate) fn snapshot_from_results(results: &chipacabra_app::CheckResults) -> CheckSnapshot {
    CheckSnapshot {
        checked_at: results.checked_at,
        updates: results.updates.clone(),
        leftovers: results.leftovers.clone(),
        errors: results.errors.clone(),
        unmanaged: results.unmanaged.clone(),
        security: results.security.clone(),
        warnings: results.warnings.clone(),
    }
}

/// Checks every configured provider against the scanned inventory.
pub(crate) fn check(
    profile_path: &Path,
    filter: &crate::filters::UpdateFilter,
    json: bool,
) -> Result<()> {
    let context = OperationContext::new();
    let request = CheckRequest::all(profile_path.to_path_buf());
    let results =
        chipacabra_app::updates::check(&request, &context, &mut chipacabra_app::ignore_event)?;
    print_sync_warning(results.sync_error.as_deref());
    let mut snapshot = snapshot_from_results(&results);
    snapshot
        .updates
        .retain(|update| filter.allows_update(update));
    let _ = snapshot.save();
    if json {
        crate::json_output::print_json("check", &snapshot)?;
    } else {
        if results.updates.is_empty() {
            println!("everything is up to date");
        } else if snapshot.updates.is_empty() && filter.is_active() {
            println!("no updates match the selected filters");
        }
        for update in &snapshot.updates {
            let installed = update
                .app
                .version
                .as_ref()
                .map_or("unknown", AppVersion::as_str);
            let provider = update.scope.wsl_distro().map_or_else(
                || update.provider.clone(),
                |distro| format!("{}:{distro}", update.provider),
            );
            let status = if update.is_pending_reboot() {
                " · restart pending"
            } else if update.requires_restart() {
                " · restart required"
            } else {
                ""
            };
            println!(
                "{}\t{installed} -> {}\t{}\t[{provider}{status}]",
                update.app.name, update.available, update.package
            );
        }
        for leftover in &results.leftovers {
            let kind = leftover_kind_label(leftover.kind);
            println!("leftover\t{}\t{kind}\t{}", leftover.name, leftover.detail);
        }
    }
    for warning in &results.warnings {
        eprintln!("warning: {warning}");
    }
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    if !results.errors.is_empty() {
        bail!("{} provider(s) failed", results.errors.len());
    }
    if !snapshot.updates.is_empty() {
        // Script-friendly: 10 means updates are available.
        std::process::exit(10);
    }
    Ok(())
}

/// Prints release details and notes for one offered update.
pub(crate) fn show(profile_path: &Path, package: &str, json: bool) -> Result<()> {
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    let Some(update) = results
        .updates
        .iter()
        .find(|update| update.package == package)
    else {
        if !results.errors.is_empty() {
            bail!("cannot check every provider");
        }
        bail!("no update offered for package {package}");
    };
    let profile = Profile::load_or_default_merged(profile_path)?;
    let plan = chipacabra_core::ops::upgrade_plan(&profile, update);
    let security = results.security.get(&update_key(update));
    let blockers = chipacabra_app::updates::detect_blockers(update);
    let evidence = update.version_evidence();
    if json {
        let mut value = serde_json::to_value(update)?;
        if let Some(object) = value.as_object_mut() {
            object.insert("plan".to_owned(), serde_json::to_value(&plan)?);
            object.insert("blockers".to_owned(), serde_json::to_value(&blockers)?);
            object.insert(
                "versionEvidence".to_owned(),
                serde_json::to_value(&evidence)?,
            );
            object.insert("source".to_owned(), serde_json::to_value(&update.source)?);
            object.insert(
                "installDate".to_owned(),
                serde_json::to_value(&update.app.meta.install_date)?,
            );
            object.insert(
                "lastUpdated".to_owned(),
                serde_json::to_value(update.app.meta.last_updated)?,
            );
            if let Some(info) = security {
                object.insert("security".to_owned(), serde_json::to_value(info)?);
            }
        }
        crate::json_output::print_json("show", &value)?;
        return Ok(());
    }
    let installed = update
        .app
        .version
        .as_ref()
        .map_or("unknown", AppVersion::as_str);
    println!("{} ({})", update.app.name, update.provider);
    println!("installed: {installed}");
    println!("available: {}", update.available);
    println!("source: {}", update.source.as_deref().unwrap_or("unknown"));
    println!(
        "install date: {}",
        update.app.meta.install_date.as_deref().unwrap_or("unknown")
    );
    println!(
        "last updated: {}",
        update.app.meta.last_updated.map_or_else(
            || "unknown".to_owned(),
            chipacabra_core::text::format_unix_date
        )
    );
    println!(
        "version evidence: installed {} [{}], offered {} [{}]",
        installed,
        evidence
            .installed_source
            .map_or("unknown", |source| source.as_str()),
        evidence.offered_version,
        evidence.offered_source
    );
    if let Some(date) = &update.available_released {
        println!("released: {date}");
    }
    if let Some(url) = &update.release_url {
        println!("release: {url}");
    }
    crate::upgrade_plan::print_show_plan(&plan);
    if !blockers.is_empty() {
        println!("{}", chipacabra_core::blockers::message(&blockers));
    }
    if let Some(notes) = &update.release_notes {
        println!();
        println!(
            "{}",
            chipacabra_core::text::format_release_notes_plain(notes)
        );
    }
    if let Some(info) = security {
        print_security_info(info);
    }
    Ok(())
}

/// Prints advisory comparison details for `cpc show`.
fn print_security_info(info: &chipacabra_core::osv::SecurityInfo) {
    for (label, items) in [
        ("fixes", &info.fixes),
        ("still affects", &info.remaining),
        ("introduces", &info.introduced),
    ] {
        if !items.is_empty() {
            let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
            println!("security {label}: {}", ids.join(", "));
        }
    }
}

/// Parses `--until` as an absolute date or a relative `Nd`/`Nw` duration.
pub(crate) fn parse_skip_until(input: &str, today_days: i64) -> Result<String> {
    use chipacabra_core::policy::{format_date_days, parse_date_days};
    let trimmed = input.trim();
    if parse_date_days(trimmed).is_some() {
        return Ok(trimmed.to_owned());
    }
    let (digits, unit) = match trimmed.chars().last() {
        Some('d' | 'D') => (&trimmed[..trimmed.len() - 1], 1_i64),
        Some('w' | 'W') => (&trimmed[..trimmed.len() - 1], 7_i64),
        _ => {
            bail!("invalid --until value {input:?}: expected YYYY-MM-DD, Nd or Nw");
        }
    };
    let amount: u32 = digits.parse().map_err(|_| {
        anyhow::anyhow!("invalid --until value {input:?}: expected YYYY-MM-DD, Nd or Nw")
    })?;
    if amount == 0 {
        bail!("--until duration must be at least one day");
    }
    let until = today_days.saturating_add(i64::from(amount).saturating_mul(unit));
    Ok(format_date_days(until))
}

/// Skips the offered version of one update in the local profile.
pub(crate) fn skip(
    profile_path: &Path,
    package: &str,
    until: Option<&str>,
    days: Option<u32>,
) -> Result<()> {
    let context = OperationContext::new();
    let results = chipacabra_app::updates::check_silent(profile_path, CheckMode::All, &context)?;
    for error in &results.errors {
        eprintln!("error: {error}");
    }
    let Some(update) = results
        .updates
        .iter()
        .chain(&results.skipped)
        .find(|update| update.package == package)
    else {
        if !results.errors.is_empty() {
            bail!("cannot check every provider");
        }
        bail!("no update offered for package {package}");
    };
    if let Some(days) = days {
        let date = chipacabra_app::updates::skip_update_days(profile_path, update, days)?;
        println!(
            "skipped {} {} until {date}",
            update.app.name, update.available
        );
        return Ok(());
    }
    if let Some(input) = until {
        let date = parse_skip_until(input, chipacabra_core::policy::today_days())?;
        chipacabra_app::updates::skip_update_until(profile_path, update, &date)?;
        println!(
            "skipped {} {} until {date}",
            update.app.name, update.available
        );
        return Ok(());
    }
    chipacabra_app::updates::skip_update(profile_path, update)?;
    println!("skipped {} {}", update.app.name, update.available);
    Ok(())
}

/// Clears the skipped versions for one package.
pub(crate) fn unskip(profile_path: &Path, package: &str) -> Result<()> {
    let changed = chipacabra_app::updates::unskip_package(profile_path, package)?;
    if changed == 0 {
        bail!("no skipped versions for package {package}");
    }
    println!("unskipped {package}");
    Ok(())
}

/// Asks on an interactive terminal whether blocking processes may be closed.
pub(crate) fn confirm_close_blockers() -> bool {
    use std::io::{IsTerminal as _, Write as _};

    if !std::io::stdin().is_terminal() {
        return false;
    }
    eprint!("close them and retry? [y/N] ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_err() {
        return false;
    }
    matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}
