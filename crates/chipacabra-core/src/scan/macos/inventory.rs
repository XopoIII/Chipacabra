//! External inventory helpers for the macOS scanner: `system_profiler`,
//! Spotlight, Homebrew metadata, installer receipts and App Store ids.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::model::{
    AppMeta, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, VersionSource,
};
use crate::providers::process::run;
use crate::scan::normalize;
use crate::version::AppVersion;

/// Timeout for inventory helper commands.
const TOOL_TIMEOUT: Duration = Duration::from_secs(30);

/// Timeout for `system_profiler`, which takes a few seconds on a busy Mac.
const PROFILER_TIMEOUT: Duration = Duration::from_secs(25);

/// Upper bound on receipts inspected through `pkgutil --files`.
const MAX_RECEIPTS: usize = 150;

/// Runs a prepared helper tool and returns its stdout when it succeeds.
fn tool_output(mut command: std::process::Command, timeout: Duration) -> Option<String> {
    let program = command.get_program().to_string_lossy();
    let is_brew = program == "brew" || program.ends_with("/brew");
    if is_brew {
        command
            .env("HOMEBREW_NO_AUTO_UPDATE", "1")
            .env("HOMEBREW_NO_ENV_HINTS", "1")
            .env("HOMEBREW_NO_ANALYTICS", "1")
            .env("NONINTERACTIVE", "1");
    }
    let output = run(command, timeout).ok()?;
    if !output.status.success() {
        return None;
    }
    Some(crate::text::decode_console(&output.stdout).into_owned())
}

/// Runs a helper tool with arguments and returns its stdout when it succeeds.
fn tool(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut command = std::process::Command::new(program);
    command.args(args);
    tool_output(command, timeout)
}

/// Applications reported by `system_profiler SPApplicationsDataType -json`.
pub(super) fn system_profiler_inventory() -> BTreeSet<PathBuf> {
    let Some(text) = tool(
        "/usr/sbin/system_profiler",
        &["SPApplicationsDataType", "-json"],
        PROFILER_TIMEOUT,
    ) else {
        return BTreeSet::new();
    };
    parse_system_profiler(&text)
}

/// Parses the JSON printed by `system_profiler`.
pub(super) fn parse_system_profiler(text: &str) -> BTreeSet<PathBuf> {
    #[derive(Deserialize)]
    struct Row {
        #[serde(default)]
        path: Option<String>,
    }
    #[derive(Deserialize)]
    struct Document {
        #[serde(rename = "SPApplicationsDataType", default)]
        apps: Vec<Row>,
    }
    let Ok(document) = serde_json::from_str::<Document>(text) else {
        return BTreeSet::new();
    };
    document
        .apps
        .into_iter()
        .filter_map(|row| row.path)
        .filter(|path| {
            Path::new(path)
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
        })
        .map(PathBuf::from)
        .collect()
}

/// Application bundles indexed by Spotlight.
pub(super) fn spotlight_bundles() -> BTreeSet<PathBuf> {
    let Some(text) = tool(
        "/usr/bin/mdfind",
        &["kMDItemContentType == 'com.apple.application-bundle'"],
        TOOL_TIMEOUT,
    ) else {
        return BTreeSet::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| {
            !line.is_empty()
                && Path::new(line)
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
        })
        .map(PathBuf::from)
        .collect()
}

/// Homebrew casks and formulae installed on the machine.
#[derive(Debug, Default)]
pub(super) struct BrewInventory {
    /// Exact Homebrew executable that produced this inventory.
    pub(super) program: Option<PathBuf>,
    /// Cask token, version and application names the cask installs.
    pub(super) casks: Vec<BrewCask>,
    /// Installed formulae.
    pub(super) formulae: Vec<BrewFormula>,
}

/// One installed Homebrew cask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BrewCask {
    /// Cask token, for example `google-chrome`.
    pub(super) token: String,
    /// Tap that provides the cask, for example `homebrew/cask` or `owner/repo`.
    pub(super) tap: Option<String>,
    /// Latest installed version string.
    pub(super) version: Option<String>,
    /// Install date (`YYYY-MM-DD`) from Homebrew metadata, when known.
    pub(super) install_date: Option<String>,
    /// `.app` bundle file names installed by the cask.
    pub(super) app_names: Vec<String>,
}

/// One installed Homebrew formula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BrewFormula {
    /// Formula name.
    pub(super) name: String,
    /// Tap that provides the formula, for example `homebrew/core` or `owner/repo`.
    pub(super) tap: Option<String>,
    /// Installed version.
    pub(super) version: Option<String>,
    /// Install date (`YYYY-MM-DD`) from Homebrew metadata, when known.
    pub(super) install_date: Option<String>,
}

/// Queries Homebrew for installed casks and formulae; missing brew is fine.
pub(super) fn brew_inventory() -> BrewInventory {
    let program = crate::providers::brew::program();
    let program_text = program.to_string_lossy();
    let Some(text) = tool(
        &program_text,
        &["info", "--json=v2", "--installed", "--cask"],
        Duration::from_secs(60),
    ) else {
        return BrewInventory::default();
    };
    let mut inventory = parse_brew_casks(&text);
    inventory.program = Some(program.clone());
    if let Some(formulae_text) = tool(
        &program_text,
        &["info", "--json=v2", "--installed"],
        Duration::from_secs(60),
    ) {
        inventory.formulae = parse_brew_formulae(&formulae_text);
    }
    inventory
}

/// Parses `brew info --json=v2 --installed --cask`.
pub(super) fn parse_brew_casks(text: &str) -> BrewInventory {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return BrewInventory::default();
    };
    let mut casks = Vec::new();
    if let Some(items) = value.get("casks").and_then(serde_json::Value::as_array) {
        for item in items {
            let Some(token) = item.get("token").and_then(serde_json::Value::as_str) else {
                continue;
            };
            // `version` is the latest cask version from the tap; the installed
            // bundle's version lives in `installed` (casks like ngrok have no
            // `.app`, so this is the only accurate installed version).
            let version = item
                .get("installed")
                .and_then(serde_json::Value::as_str)
                .and_then(normalize::non_empty)
                .or_else(|| {
                    item.get("version")
                        .and_then(serde_json::Value::as_str)
                        .and_then(normalize::non_empty)
                });
            let app_names = cask_app_names(item);
            let tap = item
                .get("tap")
                .and_then(serde_json::Value::as_str)
                .and_then(normalize::non_empty);
            let install_date = item
                .get("installed_time")
                .and_then(serde_json::Value::as_u64)
                .filter(|secs| *secs > 0)
                .map(crate::text::format_unix_date);
            casks.push(BrewCask {
                token: token.to_owned(),
                tap,
                version,
                install_date,
                app_names,
            });
        }
    }
    BrewInventory {
        program: None,
        casks,
        formulae: Vec::new(),
    }
}

/// Application bundle names installed by one cask artifact list.
fn cask_app_names(item: &serde_json::Value) -> Vec<String> {
    let Some(artifacts) = item.get("artifacts").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for artifact in artifacts {
        let Some(apps) = artifact.get("app") else {
            continue;
        };
        match apps {
            serde_json::Value::Array(values) => {
                names.extend(
                    values
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned),
                );
            }
            serde_json::Value::String(name) => names.push(name.clone()),
            _ => {}
        }
    }
    names
}

/// Parses `brew info --json=v2 --installed` formulae.
pub(super) fn parse_brew_formulae(text: &str) -> Vec<BrewFormula> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(items) = value.get("formulae").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let name = item.get("name").and_then(serde_json::Value::as_str)?;
            let linked = item
                .get("linked_keg")
                .and_then(serde_json::Value::as_str)
                .and_then(normalize::non_empty);
            let version = linked.or_else(|| {
                item.get("installed")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|installed| installed.last())
                    .and_then(|entry| entry.get("version"))
                    .and_then(serde_json::Value::as_str)
                    .and_then(normalize::non_empty)
            });
            let tap = item
                .get("tap")
                .and_then(serde_json::Value::as_str)
                .and_then(normalize::non_empty);
            let install_date = item
                .get("installed")
                .and_then(serde_json::Value::as_array)
                .and_then(|installed| installed.last())
                .and_then(|entry| entry.get("time"))
                .and_then(serde_json::Value::as_u64)
                .filter(|secs| *secs > 0)
                .map(crate::text::format_unix_date);
            Some(BrewFormula {
                name: name.to_owned(),
                tap,
                version,
                install_date,
            })
        })
        .collect()
}

/// Applies a parsed Homebrew inventory to scanned apps (fixture-testable).
pub(super) fn apply_brew_inventory(apps: &mut Vec<InstalledApp>, inventory: &BrewInventory) {
    let mut matched_tokens = BTreeSet::new();
    for app in apps.iter_mut() {
        let Some(bundle) = app.meta.bundle_path.clone() else {
            continue;
        };
        let Some(file_name) = bundle.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if let Some(cask) = inventory.casks.iter().find(|cask| {
            cask.app_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(file_name))
        }) {
            app.source = InstallSource::HomebrewCask;
            app.meta.cask_token = Some(cask.token.clone());
            app.meta.brew_tap.clone_from(&cask.tap);
            app.meta.brew_path.clone_from(&inventory.program);
            if cask.install_date.is_some() {
                app.meta.install_date.clone_from(&cask.install_date);
            }
            if app.version.is_none() {
                app.version = cask.version.as_deref().map(AppVersion::parse);
                app.meta.version_source = app.version.as_ref().map(|_| VersionSource::ManagerJson);
            }
            matched_tokens.insert(cask.token.clone());
        }
    }
    for cask in &inventory.casks {
        if matched_tokens.contains(&cask.token) {
            continue;
        }
        apps.push(InstalledApp {
            entry_id: EntryId::new(format!("brew:cask:{}", cask.token)),
            name: cask.token.clone(),
            publisher: None,
            version: cask.version.as_deref().map(AppVersion::parse),
            reported_versions: ReportedVersions {
                installer: cask.version.clone(),
                executable: None,
            },
            source: InstallSource::PackageManager,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta {
                cask_token: Some(cask.token.clone()),
                brew_tap: cask.tap.clone(),
                brew_path: inventory.program.clone(),
                version_source: Some(VersionSource::ManagerJson),
                install_date: cask.install_date.clone(),
                ..AppMeta::default()
            },
        });
    }
    for formula in &inventory.formulae {
        apps.push(InstalledApp {
            entry_id: EntryId::new(format!("brew:formula:{}", formula.name)),
            name: formula.name.clone(),
            publisher: None,
            version: formula.version.as_deref().map(AppVersion::parse),
            reported_versions: ReportedVersions {
                installer: formula.version.clone(),
                executable: None,
            },
            source: InstallSource::PackageManager,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta {
                formula: Some(formula.name.clone()),
                brew_tap: formula.tap.clone(),
                brew_path: inventory.program.clone(),
                version_source: Some(VersionSource::ManagerJson),
                install_date: formula.install_date.clone(),
                ..AppMeta::default()
            },
        });
    }
}

/// Attaches third-party `pkgutil` receipts whose files live inside an app.
pub(super) fn attach_receipts(apps: &mut [InstalledApp]) {
    let Some(listing) = tool("/usr/sbin/pkgutil", &["--pkgs"], TOOL_TIMEOUT) else {
        return;
    };
    let receipts: Vec<String> = listing
        .lines()
        .map(str::trim)
        .filter(|id| {
            !id.is_empty() && !id.starts_with("com.apple.") && !id.starts_with("com.apple-")
        })
        .take(MAX_RECEIPTS)
        .map(str::to_owned)
        .collect();
    if receipts.is_empty() {
        return;
    }

    let files = crate::providers::parallel::map(&receipts, |_, receipt| {
        tool(
            "/usr/sbin/pkgutil",
            &["--files", receipt],
            Duration::from_secs(10),
        )
        .map_or_default(|files| files.lines().map(str::to_owned).collect::<Vec<_>>())
    });
    let owners: BTreeMap<String, Vec<String>> = receipts.into_iter().zip(files).collect();

    for app in apps.iter_mut() {
        let Some(bundle) = app.meta.bundle_path.clone() else {
            continue;
        };
        let bundle_text = bundle.to_string_lossy().trim_start_matches('/').to_owned();
        let bundle_prefix = format!("{bundle_text}/");
        let bundle_id = app.meta.bundle_id.clone();
        for (receipt, files) in &owners {
            let owns_files = files
                .iter()
                .any(|file| file == &bundle_text || file.starts_with(&bundle_prefix));
            let owns_id = bundle_id
                .as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(receipt));
            if owns_files || owns_id {
                app.meta.receipts.push(receipt.clone());
            }
        }
        if !app.meta.receipts.is_empty() && app.source == InstallSource::MacApplication {
            app.source = InstallSource::PkgInstaller;
        }
    }
}

/// Fills Mac App Store ADAM ids for receipt-bearing applications.
pub(super) fn fill_adam_ids(apps: &mut [InstalledApp]) {
    let pending: Vec<(usize, String)> = apps
        .iter()
        .enumerate()
        .filter(|(_, app)| app.source == InstallSource::MacAppStore && app.meta.adam_id.is_none())
        .filter_map(|(index, app)| {
            app.meta
                .bundle_path
                .as_deref()
                .and_then(Path::to_str)
                .map(|path| (index, path.to_owned()))
        })
        .collect();
    let ids = crate::providers::parallel::map(&pending, |_, (_, path)| {
        tool(
            "/usr/bin/mdls",
            &["-name", "kMDItemAppStoreAdamID", "-raw", path],
            Duration::from_secs(5),
        )
        .and_then(|text| text.trim().parse::<u64>().ok())
        .filter(|id| *id > 0)
    });
    for ((index, _), id) in pending.into_iter().zip(ids) {
        if let Some(id) = id
            && let Some(app) = apps.get_mut(index)
        {
            app.meta.adam_id = Some(id);
        }
    }
}
