//! Secondary macOS autostart sources: system extensions and cron `@reboot`.

use std::time::Duration;

use super::super::{
    StartupEntry, StartupScope, StartupSource, StartupState, StartupTrigger, parse_crontab,
};
use crate::providers::process::run_command;

/// Reads system extensions and kernel extensions visible to the user.
#[cfg(target_os = "macos")]
pub(super) fn scan_system_extensions() -> Vec<StartupEntry> {
    let mut entries = Vec::new();
    if let Ok(output) = run_command("systemextensionsctl", &["list"], Duration::from_secs(10))
        && output.status.success()
    {
        entries.extend(parse_system_extensions(&String::from_utf8_lossy(
            &output.stdout,
        )));
    }
    entries
}

/// Parses `systemextensionsctl list` rows with an activation state.
#[cfg(any(target_os = "macos", test))]
pub(super) fn parse_system_extensions(text: &str) -> Vec<StartupEntry> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let Some((before, state)) = line.split_once('[') else {
            continue;
        };
        let lower = state.to_ascii_lowercase();
        let enabled = lower.contains("activated enabled");
        if !enabled && !lower.contains("waiting") && !lower.contains("terminated") {
            continue;
        }
        let parts: Vec<&str> = before.split_whitespace().collect();
        let Some(version_index) = parts.iter().position(|part| part.contains('(')) else {
            continue;
        };
        if version_index < 1 {
            continue;
        }
        let bundle = parts[version_index - 1];
        let team = version_index
            .checked_sub(2)
            .and_then(|index| parts.get(index).copied())
            .filter(|_| !bundle.starts_with('('));
        let name = parts
            .get(version_index + 1..)
            .map(|rest| rest.join(" "))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| bundle.to_owned());
        let state = if enabled {
            StartupState::Enabled
        } else {
            StartupState::Disabled
        };
        let mut entry = StartupEntry::new(
            format!("system-extension:{bundle}"),
            name,
            StartupSource::SystemExtension,
            StartupScope::Machine,
            StartupTrigger::Boot,
            bundle,
            bundle,
        );
        entry.state = state;
        entry.advanced = true;
        entry.detail = format!(
            "system extension{}; {}",
            team.map_or_else(String::new, |team| format!(", team {team}")),
            state.key()
        );
        entries.push(entry);
    }
    entries
}

/// Reads cron `@reboot` entries from the system crontab and the user crontab.
#[cfg(target_os = "macos")]
pub(super) fn scan_cron() -> Vec<StartupEntry> {
    let mut entries = Vec::new();
    if let Ok(text) = std::fs::read_to_string("/etc/crontab") {
        entries.extend(parse_crontab(&text, "/etc/crontab", StartupScope::Machine));
    }
    if let Ok(output) = run_command("crontab", &["-l"], Duration::from_secs(5))
        && output.status.success()
    {
        entries.extend(parse_crontab(
            &String::from_utf8_lossy(&output.stdout),
            "crontab -l",
            StartupScope::User,
        ));
    }
    entries
}
