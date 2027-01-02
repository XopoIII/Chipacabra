//! Windows autostart inventory: registry Run keys, Startup folders, tasks,
//! services, Winlogon hooks, WMI subscriptions and shell extension points.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use windows_registry::Key;

use super::windows_parse::parse_startup_approved;
use super::windows_tasks::{normalize_windows_command_with_root, parse_scheduled_tasks_json};
use super::{StartupEntry, StartupReport, StartupState};
use crate::providers::process::run_command;

mod actions;
mod advanced;
mod delete;
mod logon;
pub(super) use super::expand_env_vars_for_windows as expand_env_vars;
pub(crate) use actions::perform;

/// Runs the basic or detailed scan.
pub(super) fn scan(_detailed: bool) -> StartupReport {
    let mut warnings = Vec::new();
    let mut entries = Vec::new();
    let live = live_states();

    logon::scan_run_keys(&mut entries);
    logon::scan_startup_folders(&mut entries, &mut warnings);
    logon::scan_tasks(&mut entries, &mut warnings, &live);
    logon::scan_services(&mut entries, &live);
    advanced::scan_winlogon(&mut entries);
    advanced::scan_active_setup(&mut entries);
    advanced::scan_appinit(&mut entries);
    advanced::scan_ifeo(&mut entries);
    advanced::scan_wmi(&mut entries, &mut warnings);
    advanced::scan_shell_extensions(&mut entries);

    StartupReport {
        entries,
        warnings,
        warning_messages: Vec::new(),
        detailed: false,
    }
}

/// Reads a `REG_SZ`/`REG_EXPAND_SZ` string value, trimming empties.
pub(super) fn string(key: &Key, name: &str) -> Option<String> {
    key.get_string(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// Reads the default (unnamed) string value.
pub(super) fn default_string(key: &Key) -> Option<String> {
    string(key, "")
}

/// Expands and normalizes a Windows command/path.
pub(super) fn normalize_command(raw: &str) -> String {
    normalize_windows_command_with_root(raw, &system_root())
}

/// Reads a possibly UTF-16LE task XML file.
pub(super) fn read_text_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|chunk| u16::from_le_bytes(*chunk))
            .collect();
        return Some(String::from_utf16_lossy(&units));
    }
    if bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0 {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|chunk| u16::from_le_bytes(*chunk))
            .collect();
        return Some(String::from_utf16_lossy(&units));
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Reads `StartupApproved` values into a lowercase-name map.
pub(super) fn approved_map(hive: &Key, path: &str) -> BTreeMap<String, StartupState> {
    let mut map = BTreeMap::new();
    let Ok(key) = hive.open(path) else {
        return map;
    };
    let Ok(values) = key.values() else {
        return map;
    };
    for (name, value) in values {
        map.insert(
            name.to_ascii_lowercase(),
            parse_startup_approved(value.as_ref()),
        );
    }
    map
}

/// Live running state for services and full PowerShell scheduled-task snapshot.
#[derive(Debug, Default)]
pub(super) struct WindowsLive {
    pub(super) services: BTreeMap<String, bool>,
    pub(super) tasks: BTreeMap<String, bool>,
    pub(super) scheduled_tasks: Vec<StartupEntry>,
    pub(super) tasks_loaded: bool,
}

/// System root directory (`C:\Windows`).
pub(super) fn system_root() -> String {
    std::env::var("SystemRoot")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| r"C:\Windows".to_owned())
}

/// Queries live service state and scheduled tasks in one PowerShell call.
pub(super) fn live_states() -> WindowsLive {
    const SCRIPT: &str = r"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
$services = @(Get-Service | ForEach-Object {
  @{ name = [string]$_.Name; running = ($_.Status -eq 'Running') }
})
$tasks = @(Get-ScheduledTask | ForEach-Object {
  $act = @($_.Actions) | Select-Object -First 1
  $trigs = @($_.Triggers | ForEach-Object {
    @{ kind = [string]$_.CimClass.CimClassName; enabled = [bool]$_.Enabled }
  })
  @{
    path = [string]$_.TaskPath
    name = [string]$_.TaskName
    state = [string]$_.State
    hidden = [bool]$_.Settings.Hidden
    enabled = [bool]$_.Settings.Enabled
    user = if ($_.Principal -and $_.Principal.UserId) { [string]$_.Principal.UserId } else { '' }
    execute = if ($act -and $act.Execute) { [string]$act.Execute } else { '' }
    arguments = if ($act -and $act.Arguments) { [string]$act.Arguments } else { '' }
    classId = if ($act -and $act.ClassId) { [string]$act.ClassId } else { '' }
    triggers = $trigs
  }
})
@{ services = $services; tasks = $tasks } | ConvertTo-Json -Depth 5 -Compress
";
    let mut live = WindowsLive::default();
    let Ok(output) = run_command(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            SCRIPT,
        ],
        Duration::from_secs(30),
    ) else {
        return live;
    };
    if !output.status.success() {
        return live;
    }
    let text = crate::text::decode_console(&output.stdout);
    let Ok(document) = serde_json::from_str::<serde_json::Value>(text.trim()) else {
        return live;
    };
    if let Some(services) = document
        .get("services")
        .and_then(serde_json::Value::as_array)
    {
        for service in services {
            if let Some(name) = service.get("name").and_then(serde_json::Value::as_str) {
                let running = service
                    .get("running")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                live.services
                    .insert(name.trim().to_ascii_lowercase(), running);
            }
        }
    }
    if let Some(tasks_value) = document.get("tasks")
        && let Ok(tasks_json) = serde_json::to_string(tasks_value)
    {
        live.scheduled_tasks = parse_scheduled_tasks_json(&tasks_json, &system_root());
        for entry in &live.scheduled_tasks {
            if let Some(running) = entry.running {
                live.tasks.insert(entry.name.to_ascii_lowercase(), running);
            }
        }
        live.tasks_loaded = !live.scheduled_tasks.is_empty();
    }
    live
}

/// Splits a Windows argument string on whitespace, keeping quoted groups.
pub(super) fn split_arguments(text: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for character in text.chars() {
        match character {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}
