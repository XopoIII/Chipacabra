//! Reversible stop/start, enable/disable and delete actions for autostart entries.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
use super::StartupState;
use super::{StartupEntry, scan_with};

/// One requested mutation on an autostart entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupAction {
    /// Stop the process/service now.
    Stop,
    /// Start the process/service now.
    Start,
    /// Prevent the entry from starting at boot/login.
    Disable,
    /// Allow the entry to start at boot/login again.
    Enable,
    /// Delete the registration (with quarantine backup).
    Delete,
}

impl StartupAction {
    /// Short stable label for identifiers and UI.
    pub fn key(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Start => "start",
            Self::Disable => "disable",
            Self::Enable => "enable",
            Self::Delete => "delete",
        }
    }
}

/// Options for [`perform_action`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupDeleteOptions {
    /// Also quarantine leftovers and app data related to the entry.
    pub clean_related: bool,
}

/// Result of one autostart action.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupActionResult {
    /// Entry identifier.
    pub id: String,
    /// Entry name.
    pub name: String,
    /// Action that was executed.
    pub action: String,
    /// Quarantined files or directories.
    pub removed_paths: Vec<String>,
    /// Quarantined registry keys or values.
    pub removed_registry_keys: Vec<String>,
    /// Quarantine operation id created by the action, when any.
    pub quarantine_id: Option<String>,
    /// Informational notes.
    pub notes: Vec<String>,
    /// Non-fatal warnings.
    pub warnings: Vec<String>,
}

/// Internal outcome returned by platform implementations.
#[derive(Debug, Clone, Default)]
pub(crate) struct ActionOutcome {
    pub(crate) removed_paths: Vec<PathBuf>,
    pub(crate) removed_registry_keys: Vec<String>,
    pub(crate) quarantine_id: Option<String>,
    pub(crate) notes: Vec<String>,
    pub(crate) warnings: Vec<String>,
}

/// Executes one autostart action by entry id.
///
/// # Errors
/// Returns a message when the entry is unknown, the platform rejects the
/// action, administrator authorisation fails or the OS command fails.
pub fn perform_action(
    id: &str,
    action: StartupAction,
    options: &StartupDeleteOptions,
) -> Result<StartupActionResult, String> {
    let report = scan_with(false);
    let entry = report.entries.iter().find(|entry| entry.id == id).cloned();
    let entry = match entry {
        Some(entry) => entry,
        None if needs_detailed_lookup(id) => scan_with(true)
            .entries
            .into_iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| "autostart entry was not found; refresh the list".to_owned())?,
        None => return Err("autostart entry was not found; refresh the list".to_owned()),
    };
    perform_on_entry(&entry, action, *options)
}

/// Executes one action against an already resolved entry.
pub(crate) fn perform_on_entry(
    entry: &StartupEntry,
    action: StartupAction,
    options: StartupDeleteOptions,
) -> Result<StartupActionResult, String> {
    if matches!(action, StartupAction::Disable | StartupAction::Enable) && !entry.can_toggle {
        return Err("this entry has no native enable/disable switch".to_owned());
    }
    if action == StartupAction::Stop && !entry.can_stop {
        return Err("this entry cannot be stopped".to_owned());
    }
    if action == StartupAction::Start && !entry.can_start {
        return Err("this entry cannot be started".to_owned());
    }
    if action == StartupAction::Delete && !entry.can_delete {
        return Err("safe deletion is not supported for this entry".to_owned());
    }
    #[cfg(target_os = "macos")]
    let outcome = super::macos::perform(entry, action)?;
    #[cfg(windows)]
    let outcome = super::windows::perform(entry, action)?;
    #[cfg(target_os = "linux")]
    let outcome = super::linux::perform(entry, action)?;
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    let outcome: ActionOutcome = {
        let _ = (entry, action);
        return Err("autostart actions are not supported on this platform".to_owned());
    };

    let mut result = StartupActionResult {
        id: entry.id.clone(),
        name: entry.name.clone(),
        action: action.key().to_owned(),
        removed_paths: outcome
            .removed_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        removed_registry_keys: outcome.removed_registry_keys,
        quarantine_id: outcome.quarantine_id,
        notes: outcome.notes,
        warnings: outcome.warnings,
    };
    if action == StartupAction::Delete && options.clean_related {
        clean_related(entry, &mut result);
    }
    Ok(result)
}

/// Whether an entry id only appears in a detailed scan.
fn needs_detailed_lookup(id: &str) -> bool {
    id.starts_with("btm:") || id.starts_with("cron:") || id.starts_with("rc-local:")
}

/// Reconciles the current state after a toggle/stop/start.
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
pub(crate) fn assert_state(entry: &StartupEntry, action: StartupAction) -> Result<(), String> {
    let report = scan_with(false);
    let current = report
        .entries
        .iter()
        .find(|item| item.id == entry.id)
        .or_else(|| {
            if entry.source != super::StartupSource::XdgAutostart {
                return None;
            }
            let file_name = std::path::Path::new(&entry.location).file_name()?;
            report.entries.iter().find(|item| {
                item.source == super::StartupSource::XdgAutostart
                    && std::path::Path::new(&item.location).file_name() == Some(file_name)
            })
        });
    let Some(current) = current else {
        return Ok(());
    };
    match action {
        StartupAction::Disable if current.state != StartupState::Disabled => {
            Err("the OS still reports this entry as enabled".to_owned())
        }
        StartupAction::Enable if current.state == StartupState::Disabled => {
            Err("the OS still reports this entry as disabled".to_owned())
        }
        _ => Ok(()),
    }
}

/// Cleans leftovers related to the deleted entry (best effort).
fn clean_related(entry: &StartupEntry, result: &mut StartupActionResult) {
    let apps = crate::scan::installed_apps();
    let items = crate::leftovers::scan(&apps);
    let tokens = related_tokens(entry);
    if tokens.is_empty() {
        return;
    }
    let mut cleaned = 0usize;
    #[cfg(target_os = "macos")]
    let mut elevated_plists: Vec<(String, PathBuf)> = Vec::new();
    for item in items {
        if item.risk == crate::leftovers::LeftoverRisk::Risky {
            continue;
        }
        let haystack = format!(
            "{}\n{}\n{}",
            item.name.to_lowercase(),
            item.id.to_lowercase(),
            item.path.as_ref().map_or_else(String::new, |path| path
                .display()
                .to_string()
                .to_lowercase())
        );
        if !tokens.iter().any(|token| haystack.contains(token)) {
            continue;
        }
        #[cfg(target_os = "macos")]
        if item.id.starts_with("autostart:")
            && let Some(path) = item.path.as_ref()
            && std::fs::symlink_metadata(path)
                .is_ok_and(|meta| std::os::unix::fs::MetadataExt::uid(&meta) == 0)
        {
            elevated_plists.push((item.name, path.clone()));
            continue;
        }
        match crate::leftovers::clean_with(&item.id, false) {
            Ok(outcome) => {
                cleaned += 1;
                result.removed_paths.extend(
                    outcome
                        .removed_paths
                        .iter()
                        .map(|path| path.display().to_string()),
                );
                result
                    .removed_registry_keys
                    .extend(outcome.removed_registry_keys);
                result.warnings.extend(outcome.warnings);
            }
            Err(error) => result.warnings.push(format!("{}: {error}", item.name)),
        }
    }
    #[cfg(target_os = "macos")]
    if !elevated_plists.is_empty() {
        let paths: Vec<PathBuf> = elevated_plists
            .iter()
            .map(|(_, path)| path.clone())
            .collect();
        match crate::leftovers::clean_macos_autostart_batch(&paths) {
            Ok(()) => {
                cleaned += paths.len();
                result
                    .removed_paths
                    .extend(paths.iter().map(|path| path.display().to_string()));
            }
            Err(error) => {
                let names: Vec<&str> = elevated_plists
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect();
                result
                    .warnings
                    .push(format!("{}: {error}", names.join(", ")));
            }
        }
    }
    if cleaned > 0 {
        result
            .notes
            .push(format!("cleaned {cleaned} related leftover(s)"));
    }
}

/// Distinct meaningful words from the entry name and program path.
fn related_tokens(entry: &StartupEntry) -> Vec<String> {
    const STOP: &[&str] = &[
        "application",
        "support",
        "library",
        "program",
        "files",
        "programdata",
        "system32",
        "windows",
        "contents",
        "resources",
        "macos",
        "launchagents",
        "launchdaemons",
        "system",
        "local",
        "common",
        "bin",
        "usr",
        "etc",
        "helper",
        "daemon",
        "agent",
        "service",
        "system",
        "software",
        "startup",
        "autostart",
        "update",
        "updater",
    ];
    let mut text = format!(
        "{} {}",
        entry.name,
        entry.program.as_deref().unwrap_or_default()
    );
    if let Some(publisher) = entry.publisher.as_deref() {
        text.push(' ');
        text.push_str(publisher);
    }
    let mut tokens = Vec::new();
    for raw in text.split(|character: char| !character.is_ascii_alphanumeric()) {
        let token = raw.to_ascii_lowercase();
        if token.len() < 4 || STOP.contains(&token.as_str()) || tokens.contains(&token) {
            continue;
        }
        tokens.push(token);
        if tokens.len() >= 8 {
            break;
        }
    }
    tokens
}
