//! Import planning, validation and application for external documents.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::config::{AppRule, Profile};
use crate::model::InstalledApp;
use crate::policy::Policy;
use crate::scan::normalize;

use super::brewfile::{BrewfileEntry, parse_brewfile};
use super::winget::{WingetExportDocument, WingetPackage, parse_winget};
use super::{Format, PortabilityError, compare_rules, empty_rule, parse_export, sort_rules};

/// Context used to plan an import.
#[derive(Debug, Clone, Copy)]
pub struct ImportContext<'a> {
    /// Effective merged profile used for conflict detection.
    pub profile: &'a Profile,
    /// Installed applications used to map package ids to display names.
    pub apps: &'a [InstalledApp],
    /// Packages reported by `winget list`.
    pub winget_packages: &'a [WingetPackage],
}

/// Plan produced before writing imported rules to the main profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPlan {
    /// Input format.
    pub format: Format,
    /// Rules that will be added.
    pub additions: Vec<AppRule>,
    /// Rules already present with the same definition.
    pub unchanged: Vec<AppRule>,
    /// Rules whose name, provider and scope already exist with a different definition.
    pub conflicts: Vec<ImportConflict>,
    /// Policy fields that will be filled in; local values are never overwritten.
    pub policy: Policy,
    /// Entries that cannot be imported, with reasons.
    pub skipped: Vec<ImportSkip>,
    /// Informational notes such as Brewfile tap lines.
    pub notes: Vec<String>,
}

impl ImportPlan {
    /// Whether applying the plan changes the main profile.
    pub fn has_changes(&self) -> bool {
        !self.additions.is_empty() || !self.policy.is_default()
    }
}

/// One imported rule that conflicts with the existing profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportConflict {
    /// Rule from the import file.
    pub rule: AppRule,
    /// Why the local definition was kept.
    pub reason: String,
}

/// One import entry that was skipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSkip {
    /// Entry label or field name.
    pub entry: String,
    /// Why it was skipped.
    pub reason: String,
}

/// Parses an import document and resolves every entry into a deterministic plan.
///
/// # Errors
/// Returns [`PortabilityError`] when the document cannot be parsed.
pub fn plan_import(
    format: Format,
    text: &str,
    context: &ImportContext<'_>,
) -> Result<ImportPlan, PortabilityError> {
    match format {
        Format::Json => {
            let document = parse_export(text)?;
            Ok(finish_plan(
                format,
                document.profile.apps,
                document.profile.policy,
                context,
                Vec::new(),
                Vec::new(),
            ))
        }
        Format::Brewfile => {
            let entries = parse_brewfile(text)?;
            let (rules, notes) = rules_from_brewfile(&entries);
            Ok(finish_plan(
                format,
                rules,
                Policy::default(),
                context,
                Vec::new(),
                notes,
            ))
        }
        Format::Winget => {
            let document = parse_winget(text)?;
            let (rules, skipped) = rules_from_winget(&document, context);
            Ok(finish_plan(
                format,
                rules,
                Policy::default(),
                context,
                skipped,
                Vec::new(),
            ))
        }
    }
}

/// Applies a plan's additions and policy fields to a profile.
pub fn apply_import(profile: &mut Profile, plan: &ImportPlan) {
    for rule in &plan.additions {
        profile.upsert(rule.clone());
    }
    if let Some(days) = plan.policy.auto_cooldown_days {
        profile.policy.auto_cooldown_days = Some(days);
    }
    if let Some(enabled) = plan.policy.auto_major_upgrades {
        profile.policy.auto_major_upgrades = Some(enabled);
    }
    if let Some(enabled) = plan.policy.major_only {
        profile.policy.major_only = Some(enabled);
    }
    if let Some(enabled) = plan.policy.security_advisories {
        profile.policy.security_advisories = Some(enabled);
    }
}

/// Validates, deduplicates and compares rules against the profile.
fn finish_plan(
    format: Format,
    rules: Vec<AppRule>,
    imported_policy: Policy,
    context: &ImportContext<'_>,
    mut skipped: Vec<ImportSkip>,
    notes: Vec<String>,
) -> ImportPlan {
    let mut plan = ImportPlan {
        format,
        notes,
        ..ImportPlan::default()
    };
    let mut seen = BTreeMap::new();
    for rule in rules {
        if let Err(reason) = validate_rule(&rule) {
            skipped.push(ImportSkip {
                entry: rule_label(&rule),
                reason,
            });
            continue;
        }
        let key = rule_key(&rule);
        if let Some(previous) = seen.get(&key) {
            if previous != &rule {
                skipped.push(ImportSkip {
                    entry: rule_label(&rule),
                    reason: "duplicate rule in input with a different definition".to_owned(),
                });
            }
            continue;
        }
        seen.insert(key, rule);
    }
    for (_, rule) in seen {
        if let Some(existing) = context
            .profile
            .apps
            .iter()
            .find(|existing| same_key(existing, &rule))
        {
            if *existing == rule {
                plan.unchanged.push(rule);
            } else {
                plan.conflicts.push(ImportConflict {
                    rule,
                    reason: "profile already defines this rule differently; kept local rule"
                        .to_owned(),
                });
            }
        } else {
            plan.additions.push(rule);
        }
    }
    sort_rules(&mut plan.additions);
    sort_rules(&mut plan.unchanged);
    plan.conflicts.sort_by(|left, right| {
        compare_rules(&left.rule, &right.rule).then_with(|| left.reason.cmp(&right.reason))
    });
    plan.skipped = skipped;
    merge_policy(&mut plan, imported_policy, &context.profile.policy);
    plan.skipped.sort_by(|left, right| {
        left.entry
            .cmp(&right.entry)
            .then_with(|| left.reason.cmp(&right.reason))
    });
    plan
}

/// Fills missing policy fields and reports conflicting local values.
fn merge_policy(plan: &mut ImportPlan, imported: Policy, local: &Policy) {
    if let Some(value) = imported.auto_cooldown_days {
        match local.auto_cooldown_days {
            None => plan.policy.auto_cooldown_days = Some(value),
            Some(current) if current == value => {}
            Some(current) => {
                plan.skipped
                    .push(policy_skip("policy.auto_cooldown_days", current, value));
            }
        }
    }
    if let Some(value) = imported.auto_major_upgrades {
        match local.auto_major_upgrades {
            None => plan.policy.auto_major_upgrades = Some(value),
            Some(current) if current == value => {}
            Some(current) => {
                plan.skipped
                    .push(policy_skip("policy.auto_major_upgrades", current, value));
            }
        }
    }
    if let Some(value) = imported.major_only {
        match local.major_only {
            None => plan.policy.major_only = Some(value),
            Some(current) if current == value => {}
            Some(current) => {
                plan.skipped
                    .push(policy_skip("policy.major_only", current, value));
            }
        }
    }
    if let Some(value) = imported.security_advisories {
        match local.security_advisories {
            None => plan.policy.security_advisories = Some(value),
            Some(current) if current == value => {}
            Some(current) => {
                plan.skipped
                    .push(policy_skip("policy.security_advisories", current, value));
            }
        }
    }
}

/// Builds a skip entry for a conflicting policy field.
fn policy_skip<T: std::fmt::Display>(field: &str, local: T, imported: T) -> ImportSkip {
    ImportSkip {
        entry: field.to_owned(),
        reason: format!("profile already sets {local}; imported {imported} was not applied"),
    }
}

/// Validates one imported rule before it can be applied.
fn validate_rule(rule: &AppRule) -> Result<(), String> {
    if rule.name.trim().is_empty() {
        return Err("rule name is empty".to_owned());
    }
    if rule.name.chars().any(char::is_control) {
        return Err("rule name contains control characters".to_owned());
    }
    if !is_known_provider(&rule.provider) {
        return Err(format!("unsupported provider {:?}", rule.provider));
    }
    if rule.id.trim().is_empty() {
        return Err("rule id is empty".to_owned());
    }
    if rule.id.chars().any(char::is_whitespace) || rule.id.chars().any(char::is_control) {
        return Err("rule id contains whitespace or control characters".to_owned());
    }
    if let Some(source) = &rule.source
        && (source.trim().is_empty()
            || source.chars().any(|character| {
                !(character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
            }))
    {
        return Err(format!("invalid rule source {source:?}"));
    }
    if let Some(distro) = &rule.distro
        && (distro.trim().is_empty() || distro.chars().any(char::is_control))
    {
        return Err("invalid distro value".to_owned());
    }
    Ok(())
}

/// Known provider identifiers that may appear in profile rules.
fn is_known_provider(provider: &str) -> bool {
    matches!(
        provider,
        "appstore"
            | "aur"
            | "brew"
            | "cargo"
            | "chocolatey"
            | "cli"
            | "drivers"
            | "firmware"
            | "flatpak"
            | "flatpak-runtime"
            | "gem"
            | "github"
            | "go"
            | "linux"
            | "macos-update"
            | "macports"
            | "msstore"
            | "npm"
            | "nvm"
            | "pip"
            | "pipx"
            | "roblox"
            | "scoop"
            | "snap"
            | "sparkle"
            | "windows-update"
            | "winget"
            | "wsl"
    )
}

/// Stable identity of a rule for conflict detection.
fn rule_key(rule: &AppRule) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}",
        rule.name,
        rule.provider,
        rule.distro.as_deref().unwrap_or("")
    )
}

/// Whether two rules share the profile upsert key.
fn same_key(left: &AppRule, right: &AppRule) -> bool {
    left.name == right.name && left.provider == right.provider && left.distro == right.distro
}

/// Readable label for a skipped rule.
fn rule_label(rule: &AppRule) -> String {
    let name = if rule.name.trim().is_empty() {
        "(unnamed)"
    } else {
        rule.name.as_str()
    };
    let provider = if rule.provider.trim().is_empty() {
        "(no provider)"
    } else {
        rule.provider.as_str()
    };
    format!("{name} [{provider}]")
}

/// Converts Brewfile entries into profile rules and notes.
fn rules_from_brewfile(entries: &[BrewfileEntry]) -> (Vec<AppRule>, Vec<String>) {
    let mut rules = Vec::new();
    let mut notes = Vec::new();
    for entry in entries {
        match entry {
            BrewfileEntry::Tap(tap) => notes.push(format!(
                "tap {tap}: Homebrew taps are managed by brew; no profile rule created"
            )),
            BrewfileEntry::Brew(name) => {
                rules.push(empty_rule(name, "brew", name, Some("formula")));
            }
            BrewfileEntry::Cask(token) => {
                rules.push(empty_rule(token, "brew", token, Some("cask")));
            }
            BrewfileEntry::Mas { name, id } => {
                rules.push(empty_rule(name, "appstore", &id.to_string(), None));
            }
        }
    }
    (rules, notes)
}

/// Converts winget package entries into profile rules.
fn rules_from_winget(
    document: &WingetExportDocument,
    context: &ImportContext<'_>,
) -> (Vec<AppRule>, Vec<ImportSkip>) {
    let mut rules = Vec::new();
    let mut skipped = Vec::new();
    let names = package_names(context.winget_packages);
    for source in &document.sources {
        let provider = match source.details.name.to_ascii_lowercase().as_str() {
            "" | "winget" => "winget",
            "msstore" => "msstore",
            _ => {
                for package in &source.packages {
                    skipped.push(ImportSkip {
                        entry: format!("{} {}", source.details.name, package.package_identifier),
                        reason: format!(
                            "unsupported winget source {:?}; only winget and msstore are mapped",
                            source.details.name
                        ),
                    });
                }
                continue;
            }
        };
        for package in &source.packages {
            let id = package.package_identifier.trim();
            let entry = format!("{provider} {id}");
            if !valid_package_id(id) {
                skipped.push(ImportSkip {
                    entry,
                    reason: "invalid package identifier".to_owned(),
                });
                continue;
            }
            let name = resolve_package_name(id, context.apps, &names);
            rules.push(empty_rule(&name, provider, id, None));
        }
    }
    (rules, skipped)
}

/// Lowercase winget package ids mapped to display names.
fn package_names(packages: &[WingetPackage]) -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    for package in packages {
        let id = package.id.trim();
        let name = package.name.trim();
        if !id.is_empty() && !name.is_empty() {
            names
                .entry(id.to_ascii_lowercase())
                .or_insert_with(|| name.to_owned());
        }
    }
    names
}

/// Resolves the installed display name for an imported package id.
fn resolve_package_name(
    id: &str,
    apps: &[InstalledApp],
    names: &BTreeMap<String, String>,
) -> String {
    if let Some(listed) = names.get(&id.to_ascii_lowercase()) {
        if let Some(app) = find_matching_app(apps, listed) {
            return app.name.clone();
        }
        if let Some(app) = find_matching_app(apps, id) {
            return app.name.clone();
        }
        return listed.clone();
    }
    find_matching_app(apps, id).map_or_else(|| id.to_owned(), |app| app.name.clone())
}

/// Finds an installed application by normalized name or coverage key.
fn find_matching_app<'a>(apps: &'a [InstalledApp], name: &str) -> Option<&'a InstalledApp> {
    let exact = normalize::name(name);
    let key = normalize::coverage_key(name);
    apps.iter()
        .find(|app| normalize::name(&app.name) == exact)
        .or_else(|| {
            apps.iter()
                .find(|app| normalize::coverage_key(&app.name) == key)
        })
}

/// Whether a winget or msstore package id contains only safe characters.
fn valid_package_id(id: &str) -> bool {
    !id.is_empty()
        && !id.chars().any(char::is_whitespace)
        && id.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_' | '+')
        })
}
