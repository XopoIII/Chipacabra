//! Formatting and JSON serialization for `cpc upgrade --dry-run` and `cpc show`.

use anyhow::Result;
use chipacabra_core::config::Profile;
use chipacabra_core::model::{AppUpdate, Scope};
use chipacabra_core::ops::{self, UpgradePlan};
use serde_json::{Value, json};

/// One planned upgrade entry printed by `cpc upgrade --dry-run`.
#[derive(Debug)]
pub(crate) struct UpgradePlanItem {
    /// Display name of the installed application.
    pub(crate) name: String,
    /// Provider-specific package identifier.
    pub(crate) package: String,
    /// Provider identifier.
    pub(crate) provider: String,
    /// Currently installed version, when known.
    pub(crate) installed: Option<String>,
    /// Offered version.
    pub(crate) available: String,
    /// Host or WSL scope.
    pub(crate) scope: Scope,
    /// Execution and verification plan.
    pub(crate) plan: UpgradePlan,
}

impl UpgradePlanItem {
    /// Converts this plan entry into a camelCase JSON value.
    fn to_json(&self) -> Result<Value> {
        Ok(json!({
            "name": self.name,
            "package": self.package,
            "provider": self.provider,
            "installed": self.installed,
            "available": self.available,
            "scope": self.scope,
            "plan": self.plan,
        }))
    }
}

/// Builds dry-run entries for every selected update.
pub(crate) fn build_items(profile: &Profile, updates: &[AppUpdate]) -> Vec<UpgradePlanItem> {
    updates
        .iter()
        .map(|update| UpgradePlanItem {
            name: update.app.name.clone(),
            package: update.package.clone(),
            provider: update.provider.clone(),
            installed: update.app.version.as_ref().map(ToString::to_string),
            available: update.available.clone(),
            scope: update.scope.clone(),
            plan: ops::upgrade_plan(profile, update),
        })
        .collect()
}

/// Builds one dry-run entry for a batched interactive AUR helper session.
pub(crate) fn build_aur_session_item(
    session: &chipacabra_core::aur::AurSession,
    updates: &[AppUpdate],
) -> UpgradePlanItem {
    use chipacabra_core::aur::AurMode;
    let names: Vec<&str> = updates
        .iter()
        .map(|update| update.package.as_str())
        .collect();
    let (name, available) = match session.mode {
        AurMode::All => (
            format!("Update all AUR ({} package(s))", updates.len()),
            "all outdated AUR packages".to_owned(),
        ),
        AurMode::Selected(_) => (
            format!("AUR session ({} package(s))", updates.len()),
            format!("{} package(s)", updates.len()),
        ),
    };
    let helper = session.program();
    UpgradePlanItem {
        name,
        package: names.join(" "),
        provider: "aur".to_owned(),
        installed: None,
        available,
        scope: Scope::Host,
        plan: UpgradePlan {
            command: Some(session.display.clone()),
            mechanism: chipacabra_core::i18n::TextMessage::new(
                "plan.mechanism.delegated",
                format!("Delegated to {helper}"),
            )
            .with_param("tool", helper),
            verification: vec![chipacabra_core::i18n::TextMessage::new(
                "plan.verify.aurHelperReview",
                "AUR PKGBUILD is reviewed inside the helper's interactive session (not verified by Chipacabra)",
            )],
            requires_admin: false,
        },
    }
}

/// Serializes dry-run plan items as JSON values.
pub(crate) fn items_json(items: &[UpgradePlanItem]) -> Result<Vec<Value>> {
    items.iter().map(UpgradePlanItem::to_json).collect()
}

/// Prints a dry-run upgrade plan in plain text.
pub(crate) fn print_plan_text(items: &[UpgradePlanItem]) {
    print!("{}", format_plan_text(items));
}

/// Formats dry-run plan items as deterministic, auditable plain text.
pub(crate) fn format_plan_text(items: &[UpgradePlanItem]) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let installed = item.installed.as_deref().unwrap_or("unknown");
        let provider = item.scope.wsl_distro().map_or_else(
            || item.provider.clone(),
            |distro| format!("{}:{distro}", item.provider),
        );
        let _ = writeln!(
            out,
            "{} ({})  {installed} -> {}  [{provider}]",
            item.name, item.package, item.available
        );
        if let Some(command) = &item.plan.command {
            let _ = writeln!(out, "  command: {command}");
        } else {
            let _ = writeln!(out, "  mechanism: {}", item.plan.mechanism.fallback);
        }
        if item.plan.requires_admin {
            out.push_str("  elevation: administrator privileges required\n");
        }
        if !item.plan.verification.is_empty() {
            let checks: Vec<&str> = item
                .plan
                .verification
                .iter()
                .map(|msg| msg.fallback.as_str())
                .collect();
            let _ = writeln!(out, "  verification: {}", checks.join("; "));
        }
    }
    out
}

/// Prints the execution and verification lines inside `cpc show <package>`.
pub(crate) fn print_show_plan(plan: &UpgradePlan) {
    if let Some(command) = &plan.command {
        println!("command: {command}");
    } else {
        println!("mechanism: {}", plan.mechanism.fallback);
    }
    if plan.requires_admin {
        println!("elevation: administrator privileges required");
    }
    if !plan.verification.is_empty() {
        let checks: Vec<&str> = plan
            .verification
            .iter()
            .map(|msg| msg.fallback.as_str())
            .collect();
        println!("verification: {}", checks.join("; "));
    }
}

#[cfg(test)]
mod tests {
    use super::{build_items, format_plan_text};
    use chipacabra_core::config::Profile;
    use chipacabra_core::model::{
        AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
        Scope,
    };
    use chipacabra_core::version::AppVersion;

    #[test]
    fn formats_winget_dry_run_plan_with_command_and_verification() {
        let update = AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new("winget:7zip.7zip"),
                name: "7-Zip".to_owned(),
                publisher: None,
                version: Some(AppVersion::parse("24.09")),
                reported_versions: ReportedVersions::default(),
                source: InstallSource::PackageManager,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta::default(),
            },
            package: "7zip.7zip".to_owned(),
            available: "26.02".to_owned(),
            provider: "winget".to_owned(),
            source: Some("winget".to_owned()),
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        };
        let items = build_items(&Profile::default(), &[update]);
        let text = format_plan_text(&items);
        assert!(text.contains("7-Zip (7zip.7zip)  24.09 -> 26.02  [winget]"));
        assert!(text.contains("command: winget upgrade --id 7zip.7zip --exact --source winget"));
        assert!(text.contains("verification: Delegated to winget"));
        let json = items[0].to_json().expect("json serializes");
        assert_eq!(json["plan"]["requiresAdmin"], false);
        assert!(json["plan"]["command"].as_str().is_some());
    }

    #[test]
    fn formats_one_batched_aur_session_plan_item() {
        use super::build_aur_session_item;
        use chipacabra_core::aur::{AurHelper, AurSession};
        let updates: Vec<AppUpdate> = ["foo-git", "yay"]
            .into_iter()
            .map(|package| AppUpdate {
                app: InstalledApp {
                    entry_id: EntryId::new(format!("linux:aur:{package}")),
                    name: package.to_owned(),
                    publisher: None,
                    version: None,
                    reported_versions: ReportedVersions::default(),
                    source: InstallSource::SystemPackage,
                    install: InstallInfo::default(),
                    uninstall: None,
                    meta: AppMeta::default(),
                },
                package: package.to_owned(),
                available: "1.0-1".to_owned(),
                provider: "aur".to_owned(),
                source: Some("paru".to_owned()),
                current_released: None,
                available_released: None,
                release_notes: None,
                release_url: None,
                scope: Scope::Host,
                devel: package == "foo-git",
            })
            .collect();
        let session =
            AurSession::selected(AurHelper::Paru, &["yay".to_owned(), "foo-git".to_owned()])
                .expect("session builds");
        let item = build_aur_session_item(&session, &updates);
        let text = format_plan_text(&[item]);
        assert!(text.contains("AUR session (2 package(s))"));
        assert!(text.contains("command: paru -S foo-git yay"));
        assert!(text.contains("not verified by Chipacabra"));
        assert!(!text.contains("elevation:"));
    }
}
