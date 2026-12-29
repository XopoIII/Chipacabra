//! Export and import of installed software and profile rules.
//!
//! Exports are deterministic migration and backup artifacts; `cpc sync` and
//! Gist sync remain the transport for keeping profiles up to date between
//! machines. No timestamps or machine-local paths are written.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::config::{AppRule, Profile};
use crate::model::{InstallSource, InstalledApp};
use crate::policy::Policy;
use crate::scan::normalize;

mod brewfile;
mod import;
mod winget;

pub use brewfile::{BrewfileEntry, format_brewfile, parse_brewfile};
pub use import::{ImportContext, ImportPlan, apply_import, plan_import};
pub use winget::{
    WINGET_SCHEMA, WingetExportDocument, WingetPackage, WingetPackageRef, WingetSource,
    WingetSourceDetails, parse_winget, render_winget,
};

/// Schema identifier written to JSON exports.
pub const EXPORT_SCHEMA: &str = "chipacabra.export.v1";

/// Supported export and import formats.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Portable JSON document with profile rules and installed software.
    #[default]
    Json,
    /// Homebrew `brew bundle` compatible Brewfile.
    Brewfile,
    /// `winget export`/`winget import` compatible package list.
    Winget,
}

impl Format {
    /// Lowercase format name used by the CLI and JSON output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Brewfile => "brewfile",
            Self::Winget => "winget",
        }
    }
}

/// Error while parsing, validating or serializing an export or import.
#[derive(Debug, thiserror::Error)]
pub enum PortabilityError {
    /// A line of a textual format is invalid.
    #[error("line {line}: {message}")]
    Line {
        /// One-based line number.
        line: usize,
        /// What is wrong with the line.
        message: String,
    },
    /// A document or rule is invalid.
    #[error("{0}")]
    Invalid(String),
    /// JSON serialization or parsing failed.
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Data sources for one export.
#[derive(Debug, Clone, Copy)]
pub struct ExportInput<'a> {
    /// Active profile rules and policy.
    pub profile: &'a Profile,
    /// Installed applications from the scanner.
    pub apps: &'a [InstalledApp],
    /// Packages reported by `winget list`.
    pub winget_packages: &'a [WingetPackage],
    /// Installed Homebrew taps.
    pub brew_taps: &'a [String],
}

/// Exports installed software and profile rules in the requested format.
///
/// # Errors
/// Returns [`PortabilityError`] when the document cannot be serialized.
pub fn export(format: Format, input: &ExportInput<'_>) -> Result<String, PortabilityError> {
    match format {
        Format::Json => {
            let document = build_export_document(input);
            Ok(serde_json::to_string_pretty(&document)?)
        }
        Format::Brewfile => Ok(format_brewfile(&brewfile::entries_from(input))),
        Format::Winget => {
            let document = winget::build_document(input.profile, input.winget_packages);
            render_winget(&document)
        }
    }
}

/// Portable JSON export document (`chipacabra.export.v1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportDocument {
    /// Schema identifier, always [`EXPORT_SCHEMA`].
    pub schema: String,
    /// Portable profile rules and policy; `[network]` is machine-local and omitted.
    pub profile: ExportedProfile,
    /// Portable summary of installed software.
    #[serde(default)]
    pub installed: Vec<ExportedApp>,
}

/// Profile portion of a JSON export.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedProfile {
    /// Profile rules, sorted deterministically.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apps: Vec<AppRule>,
    /// Automatic-update policy.
    #[serde(default, skip_serializing_if = "Policy::is_default")]
    pub policy: Policy,
}

/// One portable installed-software entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedApp {
    /// Display name.
    pub name: String,
    /// Installed version, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Publisher, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Stable discovery source label.
    pub source: String,
    /// Identity metadata useful for matching on another machine.
    #[serde(default, skip_serializing_if = "PortableIdentifiers::is_empty")]
    pub identifiers: PortableIdentifiers,
}

/// Machine-readable identifiers attached to an exported application.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortableIdentifiers {
    /// Homebrew cask token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cask: Option<String>,
    /// Homebrew formula name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    /// macOS bundle identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    /// Mac App Store ADAM id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adam_id: Option<u64>,
    /// `MacPorts` port name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macports: Option<String>,
    /// Flatpak application id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flatpak: Option<String>,
    /// Snap package name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snap: Option<String>,
    /// Scoop package name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scoop: Option<String>,
    /// Chocolatey package id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chocolatey: Option<String>,
    /// Package ecosystem (`npm`, `cargo`, `pip`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<String>,
    /// Package name inside the ecosystem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem_package: Option<String>,
    /// Winget package identifier when `winget list` reports one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winget: Option<String>,
}

impl PortableIdentifiers {
    /// Whether no identifier is set.
    fn is_empty(&self) -> bool {
        self.cask.is_none()
            && self.formula.is_none()
            && self.bundle_id.is_none()
            && self.adam_id.is_none()
            && self.macports.is_none()
            && self.flatpak.is_none()
            && self.snap.is_none()
            && self.scoop.is_none()
            && self.chocolatey.is_none()
            && self.ecosystem.is_none()
            && self.ecosystem_package.is_none()
            && self.winget.is_none()
    }
}

/// Builds the deterministic JSON export document.
pub(crate) fn build_export_document(input: &ExportInput<'_>) -> ExportDocument {
    let winget = winget_lookup(input.winget_packages);
    let mut apps = Vec::with_capacity(input.apps.len());
    for app in input.apps {
        apps.push(exported_app(app, &winget));
    }
    apps.sort_by(|left, right| {
        normalize::name(&left.name)
            .cmp(&normalize::name(&right.name))
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.version.cmp(&right.version))
            .then_with(|| left.source.cmp(&right.source))
            .then_with(|| left.publisher.cmp(&right.publisher))
    });
    let mut rules = input.profile.apps.clone();
    sort_rules(&mut rules);
    ExportDocument {
        schema: EXPORT_SCHEMA.to_owned(),
        profile: ExportedProfile {
            apps: rules,
            policy: input.profile.policy,
        },
        installed: apps,
    }
}

/// Parses and validates a JSON export document.
pub fn parse_export(text: &str) -> Result<ExportDocument, PortabilityError> {
    let document: ExportDocument = serde_json::from_str(text)
        .map_err(|error| PortabilityError::Invalid(format!("cannot parse JSON export: {error}")))?;
    if document.schema != EXPORT_SCHEMA {
        return Err(PortabilityError::Invalid(format!(
            "unsupported export schema {:?}; expected {EXPORT_SCHEMA}",
            document.schema
        )));
    }
    Ok(document)
}

/// Maps normalized display names and coverage keys to winget package ids.
fn winget_lookup(packages: &[WingetPackage]) -> BTreeMap<String, String> {
    let mut sorted: Vec<&WingetPackage> = packages
        .iter()
        .filter(|package| package.source.eq_ignore_ascii_case("winget"))
        .collect();
    sorted.sort_by(|left, right| {
        left.id
            .to_ascii_lowercase()
            .cmp(&right.id.to_ascii_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    let mut lookup = BTreeMap::new();
    for package in sorted {
        let keys = [
            normalize::name(&package.name),
            normalize::coverage_key(&package.name),
        ];
        for key in keys {
            if !key.is_empty() {
                lookup.entry(key).or_insert_with(|| package.id.clone());
            }
        }
    }
    lookup
}

/// Builds one portable installed-software entry.
fn exported_app(app: &InstalledApp, winget: &BTreeMap<String, String>) -> ExportedApp {
    let winget_id = winget
        .get(&normalize::name(&app.name))
        .or_else(|| winget.get(&normalize::coverage_key(&app.name)))
        .cloned();
    ExportedApp {
        name: app.name.clone(),
        version: app.version.as_ref().map(ToString::to_string),
        publisher: app.publisher.clone(),
        source: install_source_label(app).to_owned(),
        identifiers: PortableIdentifiers {
            cask: app.meta.cask_token.clone(),
            formula: app.meta.formula.clone(),
            bundle_id: app.meta.bundle_id.clone(),
            adam_id: app.meta.adam_id,
            macports: app.meta.macports_port.clone(),
            flatpak: app.meta.flatpak_id.clone(),
            snap: app.meta.snap_name.clone(),
            scoop: app.meta.scoop_package.clone(),
            chocolatey: app.meta.chocolatey_package.clone(),
            ecosystem: app.meta.ecosystem.clone(),
            ecosystem_package: app.meta.ecosystem_package.clone(),
            winget: winget_id,
        },
    }
}

/// Stable source label for portable exports.
fn install_source_label(app: &InstalledApp) -> &'static str {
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
        InstallSource::LinuxDesktopEntry => "desktop",
        InstallSource::Flatpak => "flatpak",
        InstallSource::Snap => "snap",
        InstallSource::SystemPackage => "system",
    }
}

/// Compares two rules in deterministic export order.
pub(crate) fn compare_rules(left: &AppRule, right: &AppRule) -> std::cmp::Ordering {
    normalize::name(&left.name)
        .cmp(&normalize::name(&right.name))
        .then_with(|| left.name.cmp(&right.name))
        .then_with(|| left.provider.cmp(&right.provider))
        .then_with(|| left.distro.cmp(&right.distro))
        .then_with(|| {
            left.id
                .to_ascii_lowercase()
                .cmp(&right.id.to_ascii_lowercase())
        })
        .then_with(|| left.id.cmp(&right.id))
}

/// Sorts profile rules deterministically by normalized name and key fields.
pub(crate) fn sort_rules(rules: &mut [AppRule]) {
    rules.sort_by(compare_rules);
}

/// Builds an empty profile rule with no optional settings.
pub(crate) fn empty_rule(name: &str, provider: &str, id: &str, source: Option<&str>) -> AppRule {
    AppRule {
        name: name.to_owned(),
        provider: provider.to_owned(),
        id: id.to_owned(),
        source: source.map(str::to_owned),
        context: None,
        tag_prefix: None,
        pin: None,
        asset: None,
        silent_args: None,
        sha256: None,
        skip: Vec::new(),
        skip_until: BTreeMap::new(),
        major_only: None,
        auto: false,
        assets: BTreeMap::new(),
        distro: None,
    }
}

#[cfg(test)]
mod tests;
