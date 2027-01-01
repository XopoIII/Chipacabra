//! macOS BTM (Background Task Management) dump parsing and merging.

use super::super::{StartupEntry, StartupScope, StartupSource, StartupState, StartupTrigger};
/// One parsed BTM record.
#[cfg(any(target_os = "macos", test))]
#[derive(Debug, Clone, Default)]
pub(super) struct BtmRecord {
    uid: String,
    uuid: String,
    name: String,
    developer: Option<String>,
    team: Option<String>,
    kind: String,
    disposition: String,
    url: Option<String>,
    executable: Option<String>,
    identifier: Option<String>,
}

/// Parses `sfltool dumpbtm` output into records.
#[cfg(any(target_os = "macos", test))]
pub(super) fn parse_btm(text: &str) -> Vec<BtmRecord> {
    let mut records = Vec::new();
    let mut current_uid = String::new();
    let mut current: Option<BtmRecord> = None;
    let flush = |record: &mut Option<BtmRecord>, records: &mut Vec<BtmRecord>| {
        if let Some(record) = record.take()
            && (!record.name.is_empty() || record.identifier.is_some())
        {
            records.push(record);
        }
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Records for UID") {
            flush(&mut current, &mut records);
            current_uid.clear();
            current_uid.push_str(
                rest.split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .trim_end_matches(':'),
            );
            continue;
        }
        if trimmed.starts_with('#') && trimmed.contains("UUID:") {
            flush(&mut current, &mut records);
            let uuid = trimmed
                .split_once("UUID:")
                .map_or_default(|(_, value)| value.trim().to_owned());
            current = Some(BtmRecord {
                uid: current_uid.clone(),
                uuid,
                ..BtmRecord::default()
            });
            continue;
        }
        let Some(record) = current.as_mut() else {
            continue;
        };
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        let value = (!value.is_empty() && value != "(null)").then(|| value.to_owned());
        match key.as_str() {
            "name" => record.name = value.clone().unwrap_or_default(),
            "developer name" => record.developer = value,
            "team identifier" => record.team = value,
            "type" => record.kind = value.unwrap_or_default(),
            "disposition" => record.disposition = value.unwrap_or_default(),
            "identifier" | "indentifier" => record.identifier = value,
            "url" => record.url = value,
            "executable path" => record.executable = value,
            _ => {}
        }
    }
    flush(&mut current, &mut records);
    records
}

/// Decodes `file://` URLs from BTM records.
#[cfg(any(target_os = "macos", test))]
pub(super) fn file_url_path(url: &str) -> String {
    let raw = url.strip_prefix("file://").unwrap_or(url);
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(character) = chars.next() {
        if character == '%'
            && let (Some(high), Some(low)) = (chars.next(), chars.next())
            && let Ok(byte) = u8::from_str_radix(&format!("{high}{low}"), 16)
        {
            out.push(char::from(byte));
        } else {
            out.push(character);
        }
    }
    out
}

/// Merges BTM records into entries collected from launchd directories.
#[cfg(any(target_os = "macos", test))]
#[expect(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "BTM records merge into launchd entries and add missing records in one pass"
)]
pub(super) fn merge_btm(entries: &mut Vec<StartupEntry>, dump: &str) {
    for record in parse_btm(dump) {
        let disposition = record.disposition.to_ascii_lowercase();
        let disabled = disposition.contains("disabled") || disposition.contains("disallowed");
        let state = if disabled {
            StartupState::Disabled
        } else if disposition.contains("enabled") || disposition.contains("allowed") {
            StartupState::Enabled
        } else {
            StartupState::Unknown
        };
        let kind = record.kind.to_ascii_lowercase();
        let url_path = record.url.as_deref().map(file_url_path);
        let existing = entries.iter_mut().find(|entry| {
            url_path
                .as_deref()
                .is_some_and(|path| entry.location == path)
                || (!record.name.is_empty()
                    && entry.name == record.name
                    && entry.source != StartupSource::LaunchAgent
                    && entry.source != StartupSource::LaunchDaemon)
                || entry.name == record.name
                    && entry.location == url_path.clone().unwrap_or_default()
        });
        if let Some(entry) = existing {
            if state == StartupState::Disabled || entry.state == StartupState::Enabled {
                entry.state = state;
            }
            entry.hidden |= !disposition.contains("visible");
            if entry.publisher.is_none() {
                entry.publisher.clone_from(&record.developer);
            }
            let btm = format!(
                "BTM: {}{} [{}{}]",
                if record.kind.is_empty() {
                    "background item"
                } else {
                    record.kind.as_str()
                },
                record
                    .team
                    .as_deref()
                    .map_or_else(String::new, |team| format!(", team {team}")),
                disposition.trim_matches(['[', ']']),
                if disabled { ", off" } else { "" }
            );
            if !entry.detail.contains("BTM:") {
                if entry.detail.is_empty() {
                    entry.detail = btm;
                } else {
                    entry.detail = format!("{}; {btm}", entry.detail);
                }
            }
            continue;
        }
        let source = if kind.contains("agent") {
            StartupSource::LaunchAgent
        } else if kind.contains("daemon") {
            StartupSource::LaunchDaemon
        } else if kind.contains("app") || kind.contains("login") {
            StartupSource::LoginItem
        } else {
            StartupSource::Other
        };
        let uid: i64 = record.uid.parse().unwrap_or(0);
        let scope = if uid < 0 {
            StartupScope::Machine
        } else {
            StartupScope::User
        };
        let name = if record.name.is_empty() {
            record
                .identifier
                .clone()
                .unwrap_or_else(|| record.uuid.clone())
        } else {
            record.name.clone()
        };
        let location = url_path
            .clone()
            .unwrap_or_else(|| record.url.clone().unwrap_or_default());
        let command = record
            .executable
            .clone()
            .or_else(|| record.identifier.clone())
            .unwrap_or_else(|| location.clone());
        let trigger = match source {
            StartupSource::LaunchDaemon => StartupTrigger::Boot,
            StartupSource::LaunchAgent | StartupSource::LoginItem => StartupTrigger::Login,
            _ => StartupTrigger::Unknown,
        };
        let mut entry = StartupEntry::new(
            format!(
                "btm:{}",
                if record.uuid.is_empty() {
                    format!("{name}|{location}")
                } else {
                    record.uuid.clone()
                }
            ),
            name,
            source,
            scope,
            trigger,
            location.clone(),
            command,
        );
        entry.state = state;
        entry.hidden = !disposition.contains("visible");
        entry.system = location.starts_with("/System/") || entry.name.starts_with("com.apple.");
        entry.advanced = entry.system;
        entry.publisher = record.developer;
        entry.program = record.executable.filter(|path| path.starts_with('/'));
        entry.detail = format!(
            "BTM: {}{} [{}]",
            if record.kind.is_empty() {
                "background item"
            } else {
                record.kind.as_str()
            },
            record
                .team
                .as_deref()
                .map_or_else(String::new, |team| format!(", team {team}")),
            disposition.trim_matches(['[', ']'])
        );
        entries.push(entry.detect_orphan());
    }
}

#[cfg(test)]
mod tests {
    use super::{file_url_path, merge_btm, parse_btm};
    use crate::autostart::{
        StartupEntry, StartupScope, StartupSource, StartupState, StartupTrigger,
    };

    #[test]
    fn parses_btm_dump_and_merges_entries() {
        let dump = "\
========================
Records for UID 501 : 682D46F7-0B3D-4439-9602-F02250338E0D
========================
#1 UUID: 68D88F8B-A750-4A4D-AD31-520E2436FE9F
Name: Example Agent
Developer Name: Example Corp
Team Identifier: ABCDEFGHIJ
Type: agent (0x20)
Disposition: [enabled allowed visible notified] (11)
Identifier: com.example.agent
URL: file:///Users/me/Library/LaunchAgents/com.example.agent.plist
Executable Path: /Applications/Example.app/Contents/MacOS/helper
========================
Records for UID -2 : FFFFEEEE-DDDD-CCCC-BBBB-AAAAFFFFFFFE
========================
#2 UUID: 17A60CB8-537A-44D1-A6F8-2EBD22439076
Name: Example Daemon
Developer Name: (null)
Team Identifier: ABCDEFGHIJ
Type: daemon (0x10)
Disposition: [enabled disallowed visible notified] (9)
URL: Contents/Library/LaunchDaemons/com.example.daemon.plist
Executable Path: Contents/Resources/helperd
";
        let records = parse_btm(dump);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].uid, "501");
        assert_eq!(records[0].developer.as_deref(), Some("Example Corp"));
        assert_eq!(records[1].uid, "-2");
        assert_eq!(
            file_url_path("file:///Users/me/My%20App/com.example.plist"),
            "/Users/me/My App/com.example.plist"
        );

        let mut entries = vec![{
            let mut entry = StartupEntry::new(
                "launchd:/Users/me/Library/LaunchAgents/com.example.agent.plist",
                "com.example.agent",
                StartupSource::LaunchAgent,
                StartupScope::User,
                StartupTrigger::Login,
                "/Users/me/Library/LaunchAgents/com.example.agent.plist",
                "helper",
            );
            entry.program = Some("/Applications/Example.app/Contents/MacOS/helper".to_owned());
            entry
        }];
        merge_btm(&mut entries, dump);
        assert_eq!(entries.len(), 2);
        let merged = entries
            .iter()
            .find(|entry| entry.id.starts_with("launchd:"))
            .expect("launchd entry");
        assert_eq!(merged.publisher.as_deref(), Some("Example Corp"));
        assert!(merged.detail.contains("BTM:"));
        let daemon = entries
            .iter()
            .find(|entry| entry.id.starts_with("btm:"))
            .expect("btm daemon");
        assert_eq!(daemon.state, StartupState::Disabled);
        assert_eq!(daemon.source, StartupSource::LaunchDaemon);
        assert_eq!(daemon.scope, StartupScope::Machine);
    }
}
