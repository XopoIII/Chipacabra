//! Windows autostart inventory: registry Run keys, Startup folders, tasks,
//! services, Winlogon hooks, WMI subscriptions and shell extension points.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use windows_registry::Key;

use super::windows_parse::parse_startup_approved;
use super::{StartupReport, StartupState};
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

/// Replaces a case-insensitive ASCII prefix.
fn replace_prefix_ignore_case(text: &str, prefix: &str, replacement: &str) -> String {
    if text
        .as_bytes()
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix.as_bytes()))
    {
        format!("{replacement}{}", &text[prefix.len()..])
    } else {
        text.to_owned()
    }
}

/// System root directory (`C:\Windows`).
pub(super) fn system_root() -> String {
    std::env::var("SystemRoot")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| r"C:\Windows".to_owned())
}

/// Expands and normalizes a Windows command/path.
pub(super) fn normalize_command(raw: &str) -> String {
    let expanded = expand_env_vars(raw.trim());
    let expanded =
        replace_prefix_ignore_case(&expanded, "\\SystemRoot\\", &format!("{}\\", system_root()));
    let expanded = expanded
        .strip_prefix("\\??\\")
        .unwrap_or(&expanded)
        .to_owned();
    let system32_prefix = b"system32\\";
    if expanded
        .as_bytes()
        .get(..system32_prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(system32_prefix))
    {
        format!("{}\\{}", system_root(), expanded)
    } else {
        expanded
    }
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

/// Live running state for services and scheduled tasks.
#[derive(Debug, Default)]
pub(super) struct WindowsLive {
    pub(super) services: BTreeMap<String, bool>,
    pub(super) tasks: BTreeMap<String, bool>,
}

/// Queries live service and task state in one PowerShell call.
pub(super) fn live_states() -> WindowsLive {
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
Get-Service | ForEach-Object {
  $running = if ($_.Status -eq 'Running') { '1' } else { '0' }
  Write-Output ("S`t" + $_.Name + "`t" + $running)
}
Get-ScheduledTask | ForEach-Object {
  $path = $_.TaskPath.TrimEnd('\').TrimStart('\')
  $full = if ($path) { $path + '\' + $_.TaskName } else { $_.TaskName }
  $running = if ($_.State -eq 'Running') { '1' } else { '0' }
  Write-Output ("T`t" + $full + "`t" + $running)
}
"#;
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
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(kind), Some(name), Some(running)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let running = running.trim() == "1";
        match kind.trim() {
            "S" => {
                live.services
                    .insert(name.trim().to_ascii_lowercase(), running);
            }
            "T" => {
                live.tasks.insert(name.trim().to_ascii_lowercase(), running);
            }
            _ => {}
        }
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
