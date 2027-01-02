//! Windows command executable extraction and PowerShell scheduled-task parsing.
//!
//! Pure parsers live here so they are unit-testable on every host.

use std::path::Path;

use super::{
    StartupEntry, StartupScope, StartupSource, StartupState, StartupTrigger, command_program,
    expand_env_vars_for_windows,
};

/// Known Windows executable/script extensions used when resolving unquoted
/// command lines that contain spaces.
const WINDOWS_EXE_EXTENSIONS: &[&str] = &[
    ".exe", ".com", ".bat", ".cmd", ".msi", ".msc", ".sys", ".dll", ".vbs", ".ps1", ".scr",
];

/// Extracts the executable path from a Windows command line.
///
/// Handles quoted paths (`"C:\Program Files\App\app.exe" --flag`), unquoted
/// paths with spaces that exist on disk (`C:\Program Files\Ditto\Ditto.exe`),
/// and unquoted paths with spaces whose executable carries a standard Windows
/// extension (`C:\Program Files\Missing App\app.exe /silent`).
pub(crate) fn windows_command_program(command: &str) -> Option<String> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('"') {
        let program = rest.split('"').next().unwrap_or_default().trim();
        return (!program.is_empty()).then(|| program.to_owned());
    }
    if !trimmed.contains(char::is_whitespace) {
        return Some(trimmed.to_owned());
    }
    if Path::new(trimmed).is_file() {
        return Some(trimmed.to_owned());
    }
    let mut split_points: Vec<usize> = trimmed
        .char_indices()
        .filter(|(_, ch)| ch.is_whitespace())
        .map(|(index, _)| index)
        .collect();
    split_points.push(trimmed.len());
    for &end in split_points.iter().rev() {
        let candidate = trimmed[..end].trim();
        if !candidate.is_empty() && Path::new(candidate).is_file() {
            return Some(candidate.to_owned());
        }
    }
    for &end in &split_points {
        let candidate = trimmed[..end].trim();
        let lower = candidate.to_ascii_lowercase();
        if WINDOWS_EXE_EXTENSIONS
            .iter()
            .any(|ext| lower.ends_with(ext))
        {
            return Some(candidate.to_owned());
        }
    }
    command_program(trimmed)
}

/// Normalizes a Windows command/path using an explicit `%SystemRoot%` value.
pub(crate) fn normalize_windows_command_with_root(raw: &str, system_root: &str) -> String {
    let expanded = expand_env_vars_for_windows(raw.trim());
    let expanded =
        replace_prefix_ignore_case(&expanded, "\\SystemRoot\\", &format!("{system_root}\\"));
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
        format!("{system_root}\\{expanded}")
    } else {
        expanded
    }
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

/// Parses JSON emitted by the PowerShell `Get-ScheduledTask` query.
#[expect(
    clippy::too_many_lines,
    reason = "parses all task action, trigger, principal and state fields in one pass"
)]
pub(crate) fn parse_scheduled_tasks_json(text: &str, system_root: &str) -> Vec<StartupEntry> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let Ok(document) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return Vec::new();
    };
    let items: Vec<&serde_json::Value> = match &document {
        serde_json::Value::Array(array) => array.iter().collect(),
        serde_json::Value::Object(_) => vec![&document],
        _ => return Vec::new(),
    };

    let mut entries = Vec::new();
    for item in items {
        let Some(task_name) = str_field(item, "name") else {
            continue;
        };
        let raw_path = str_field(item, "path").unwrap_or_default();
        let clean_path = raw_path.trim_matches('\\');
        let display = if clean_path.is_empty() {
            task_name.clone()
        } else {
            format!("{clean_path}\\{task_name}")
        };

        let execute = str_field(item, "execute");
        let arguments = str_field(item, "arguments").unwrap_or_default();
        let class_id = str_field(item, "classId");
        let (normalized_exec, program) = if let Some(execute) = execute {
            let normalized = normalize_windows_command_with_root(&execute, system_root);
            let program = windows_command_program(&normalized);
            (normalized, program)
        } else if let Some(class_id) = class_id {
            (format!("COM handler {class_id}"), None)
        } else {
            continue;
        };
        let command = if arguments.is_empty() {
            normalized_exec
        } else {
            format!("{normalized_exec} {arguments}")
        };

        let raw_state = str_field(item, "state").unwrap_or_default();
        let hidden = item
            .get("hidden")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        let settings_enabled = item
            .get("enabled")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        let user = str_field(item, "user");

        let (trigger, trigger_names, total_triggers, enabled_triggers) =
            parse_ps_triggers(item.get("triggers"));
        let state = if raw_state.eq_ignore_ascii_case("Disabled")
            || !settings_enabled
            || (total_triggers > 0 && enabled_triggers == 0)
        {
            StartupState::Disabled
        } else {
            StartupState::Enabled
        };

        let is_user_scope = user.as_deref().is_some_and(|principal| {
            let upper = principal.to_ascii_uppercase();
            !matches!(
                upper.as_str(),
                "SYSTEM"
                    | "LOCAL SERVICE"
                    | "NETWORK SERVICE"
                    | "NT AUTHORITY\\SYSTEM"
                    | "NT AUTHORITY\\LOCAL SERVICE"
                    | "NT AUTHORITY\\NETWORK SERVICE"
                    | "S-1-5-18"
                    | "S-1-5-19"
                    | "S-1-5-20"
            )
        });
        let scope = if is_user_scope {
            StartupScope::User
        } else {
            StartupScope::Machine
        };
        let mut entry = StartupEntry::new(
            format!("task:{}", display.to_ascii_lowercase()),
            display.clone(),
            StartupSource::ScheduledTask,
            scope,
            trigger,
            format!("\\{display}"),
            command,
        );
        entry.program = program;
        entry.state = state;
        entry.hidden = hidden;
        entry.system = display.to_ascii_lowercase().starts_with("microsoft\\");
        entry.can_toggle = true;
        entry.can_stop = true;
        entry.can_start = true;
        entry.can_delete = true;
        entry.running = Some(raw_state.eq_ignore_ascii_case("Running"));
        let mut details = trigger_names;
        if let Some(user) = user.as_deref() {
            details.push(format!("user {user}"));
        }
        if hidden {
            details.push("hidden task".to_owned());
        }
        entry.detail = details.join("; ");
        entries.push(entry.detect_orphan());
    }
    entries
}

/// Reads a trimmed non-empty string field from a JSON object.
fn str_field(value: &serde_json::Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Extracts primary trigger, display names and enabled counts from task triggers JSON.
fn parse_ps_triggers(
    raw: Option<&serde_json::Value>,
) -> (StartupTrigger, Vec<String>, usize, usize) {
    let list: Vec<&serde_json::Value> = match raw {
        Some(serde_json::Value::Array(items)) => items.iter().collect(),
        Some(item @ serde_json::Value::Object(_)) => vec![item],
        _ => Vec::new(),
    };
    let mut trigger = StartupTrigger::Unknown;
    let mut names = Vec::new();
    let mut total = 0usize;
    let mut enabled_count = 0usize;
    for item in list {
        let Some(kind_name) = str_field(item, "kind") else {
            continue;
        };
        total += 1;
        let enabled = item
            .get("enabled")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        if enabled {
            enabled_count += 1;
        }
        let short = kind_name
            .strip_prefix("MSFT_Task")
            .unwrap_or(&kind_name)
            .trim_end_matches("Trigger")
            .to_owned();
        let kind = match short.as_str() {
            "Boot" => StartupTrigger::Boot,
            "Logon" => StartupTrigger::Login,
            "Calendar" | "Time" | "Daily" | "Monthly" | "MonthlyDOW" | "Weekly" | "Idle" => {
                StartupTrigger::Periodic
            }
            "Event" | "Registration" | "SessionStateChange" => StartupTrigger::OnDemand,
            _ => StartupTrigger::Unknown,
        };
        if enabled && trigger_rank(kind) > trigger_rank(trigger) {
            trigger = kind;
        }
        if !short.is_empty() && !names.contains(&short) {
            names.push(short);
        }
    }
    (trigger, names, total, enabled_count)
}

/// Priority ordering for task triggers when a task has several triggers.
fn trigger_rank(trigger: StartupTrigger) -> u8 {
    match trigger {
        StartupTrigger::Boot => 4,
        StartupTrigger::Login => 3,
        StartupTrigger::Periodic => 2,
        StartupTrigger::OnDemand => 1,
        StartupTrigger::Unknown | StartupTrigger::Shell => 0,
    }
}

/// Maps one Unicode scalar value back to its single Windows-1252 byte, if any.
fn cp1252_byte(ch: char) -> Option<u8> {
    let code = u32::from(ch);
    if code <= 0x7F || (0xA0..=0xFF).contains(&code) {
        return u8::try_from(code).ok();
    }
    match ch {
        '\u{20AC}' => Some(0x80),
        '\u{201A}' => Some(0x82),
        '\u{0192}' => Some(0x83),
        '\u{201E}' => Some(0x84),
        '\u{2026}' => Some(0x85),
        '\u{2020}' => Some(0x86),
        '\u{2021}' => Some(0x87),
        '\u{02C6}' => Some(0x88),
        '\u{2030}' => Some(0x89),
        '\u{0160}' => Some(0x8A),
        '\u{2039}' => Some(0x8B),
        '\u{0152}' => Some(0x8C),
        '\u{017D}' => Some(0x8E),
        '\u{2018}' => Some(0x91),
        '\u{2019}' => Some(0x92),
        '\u{201C}' => Some(0x93),
        '\u{201D}' => Some(0x94),
        '\u{2022}' => Some(0x95),
        '\u{2013}' => Some(0x96),
        '\u{2014}' => Some(0x97),
        '\u{02DC}' => Some(0x98),
        '\u{2122}' => Some(0x99),
        '\u{0161}' => Some(0x9A),
        '\u{203A}' => Some(0x9B),
        '\u{0153}' => Some(0x9C),
        '\u{017E}' => Some(0x9E),
        '\u{0178}' => Some(0x9F),
        _ => None,
    }
}

/// Repairs Windows registry display strings where UTF-8 bytes were written as
/// Windows-1252 (classic mojibake from older installers).
///
/// Genuine Unicode (Cyrillic, CJK, symbols) and valid Western European text
/// are returned unchanged.
pub(crate) fn repair_cp1252_utf8(text: &str) -> String {
    if text.is_ascii() {
        return text.to_owned();
    }
    let Some(bytes) = text.chars().map(cp1252_byte).collect::<Option<Vec<u8>>>() else {
        return text.to_owned();
    };
    let Ok(decoded) = String::from_utf8(bytes) else {
        return text.to_owned();
    };
    if decoded.chars().count() < text.chars().count()
        && !decoded
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\t' | '\n' | '\r'))
    {
        decoded
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_scheduled_tasks_json, repair_cp1252_utf8, windows_command_program};
    use crate::autostart::{StartupScope, StartupSource, StartupState, StartupTrigger};

    #[test]
    fn repairs_cp1252_misdecoded_utf8_without_corrupting_valid_text() {
        let mojibake = "\u{00D0}\u{00A1}\u{00D0}\u{00BB}\u{00D1}\u{0192}\u{00D0}\u{00B6}\u{00D0}\u{00B1}\u{00D0}\u{00B0} Google Update (gupdate)";
        let expected = "\u{0421}\u{043B}\u{0443}\u{0436}\u{0431}\u{0430} Google Update (gupdate)";
        assert_eq!(repair_cp1252_utf8(mojibake), expected);

        let trademark = "Intel\u{00AE} Graphics Software";
        assert_eq!(repair_cp1252_utf8(trademark), trademark);

        let genuine = "\u{0421}\u{0435}\u{0440}\u{0432}\u{0438}\u{0441} Google Updater";
        assert_eq!(repair_cp1252_utf8(genuine), genuine);

        let accented = "Caf\u{00E9} r\u{00E9}sum\u{00E9}";
        assert_eq!(repair_cp1252_utf8(accented), accented);
    }

    #[test]
    fn extracts_unquoted_windows_paths_with_spaces() {
        assert_eq!(
            windows_command_program(r"C:\Program Files\Ditto\Ditto.exe").as_deref(),
            Some(r"C:\Program Files\Ditto\Ditto.exe")
        );
        assert_eq!(
            windows_command_program(r"C:\Program Files\AmneziaVPN\AmneziaVPN-service.exe --run")
                .as_deref(),
            Some(r"C:\Program Files\AmneziaVPN\AmneziaVPN-service.exe")
        );
        assert_eq!(
            windows_command_program(r#""C:\Program Files\App\app.exe" --minimized"#).as_deref(),
            Some(r"C:\Program Files\App\app.exe")
        );
        assert_eq!(
            windows_command_program("powershell.exe -NoProfile -File test.ps1").as_deref(),
            Some("powershell.exe")
        );
    }

    #[test]
    fn parses_powershell_scheduled_tasks_json() {
        let json = r#"[
          {
            "path": "\\chipacabra\\",
            "name": "auto",
            "state": "Ready",
            "hidden": false,
            "enabled": true,
            "user": "DESKTOP\\alice",
            "execute": "\"C:\\Program Files\\Chipacabra\\cpc.exe\"",
            "arguments": "auto --mode notify",
            "classId": null,
            "triggers": [{"kind": "MSFT_TaskDailyTrigger", "enabled": true}]
          },
          {
            "path": "\\Microsoft\\Windows\\Update\\",
            "name": "Scan",
            "state": "Running",
            "hidden": true,
            "enabled": true,
            "user": "SYSTEM",
            "execute": "C:\\Program Files\\Update\\scan.exe",
            "arguments": "",
            "classId": null,
            "triggers": [
              {"kind": "MSFT_TaskBootTrigger", "enabled": true},
              {"kind": "MSFT_TaskLogonTrigger", "enabled": false}
            ]
          },
          {
            "path": "\\",
            "name": "DisabledTask",
            "state": "Disabled",
            "hidden": false,
            "enabled": false,
            "user": "NT AUTHORITY\\SYSTEM",
            "execute": null,
            "arguments": null,
            "classId": "{1234}",
            "triggers": []
          }
        ]"#;
        let entries = parse_scheduled_tasks_json(json, r"C:\Windows");
        assert_eq!(entries.len(), 3);

        assert_eq!(entries[0].id, r"task:chipacabra\auto");
        assert_eq!(entries[0].source, StartupSource::ScheduledTask);
        assert_eq!(entries[0].scope, StartupScope::User);
        assert_eq!(entries[0].trigger, StartupTrigger::Periodic);
        assert_eq!(entries[0].state, StartupState::Enabled);
        assert_eq!(entries[0].running, Some(false));
        assert!(!entries[0].system);
        assert_eq!(
            entries[0].program.as_deref(),
            Some(r"C:\Program Files\Chipacabra\cpc.exe")
        );

        assert_eq!(entries[1].id, r"task:microsoft\windows\update\scan");
        assert_eq!(entries[1].scope, StartupScope::Machine);
        assert_eq!(entries[1].trigger, StartupTrigger::Boot);
        assert_eq!(entries[1].running, Some(true));
        assert!(entries[1].system);
        assert!(entries[1].hidden);

        assert_eq!(entries[2].id, "task:disabledtask");
        assert_eq!(entries[2].state, StartupState::Disabled);
        assert_eq!(entries[2].command, "COM handler {1234}");
    }
}
