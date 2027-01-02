//! macOS autostart inventory: launchd plists and the BTM database.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{
    StartupEntry, StartupReport, StartupScope, StartupSource, StartupState, StartupTrigger,
    join_command, push_warning_message,
};

mod actions;
pub(crate) use actions::perform;
mod btm;
mod extras;
#[cfg(test)]
use extras::parse_system_extensions;
use extras::{scan_cron, scan_system_extensions};
#[cfg(test)]
mod tests;
use crate::providers::process::run_command;

/// Result of `launchctl list` for one label.
#[derive(Debug, Clone, Copy, Default)]
struct LiveJob {
    pid: Option<u32>,
    last_exit: Option<i32>,
}

/// Runs the basic or detailed scan.
pub(super) fn scan(detailed: bool) -> StartupReport {
    let mut warnings = Vec::new();
    let mut warning_messages = Vec::new();
    let mut entries = Vec::new();

    let disabled = launchctl_disabled();
    let live = launchctl_jobs();

    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut dirs: Vec<(PathBuf, StartupScope, bool, bool)> = vec![
        (
            PathBuf::from("/Library/LaunchAgents"),
            StartupScope::Machine,
            false,
            false,
        ),
        (
            PathBuf::from("/Library/LaunchDaemons"),
            StartupScope::Machine,
            false,
            true,
        ),
        (
            PathBuf::from("/System/Library/LaunchAgents"),
            StartupScope::Machine,
            true,
            false,
        ),
        (
            PathBuf::from("/System/Library/LaunchDaemons"),
            StartupScope::Machine,
            true,
            true,
        ),
    ];
    if let Some(home) = home.as_ref() {
        dirs.insert(
            0,
            (
                home.join("Library/LaunchAgents"),
                StartupScope::User,
                false,
                false,
            ),
        );
    }

    for (dir, scope, system, daemon) in dirs {
        let Ok(read) = std::fs::read_dir(&dir) else {
            continue;
        };
        for item in read.flatten() {
            let path = item.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("plist") {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if let Some(entry) = parse_launchd_plist(
                &bytes,
                &path,
                scope,
                system,
                daemon,
                disabled.as_ref(),
                &live,
            ) {
                entries.push(entry);
            }
        }
    }

    entries.extend(scan_system_extensions());
    entries.extend(scan_cron());

    if detailed {
        match read_btm() {
            Ok(dump) => btm::merge_btm(&mut entries, &dump),
            Err(error) if error == "elevation cancelled" => {}
            Err(error) => {
                let fallback = format!("detailed BTM scan failed: {error}");
                push_warning_message(
                    &mut warnings,
                    &mut warning_messages,
                    crate::i18n::TextMessage::new("startup.warning.btmFailed", fallback)
                        .with_param("error", error),
                );
            }
        }
    } else {
        push_warning_message(
            &mut warnings,
            &mut warning_messages,
            crate::i18n::TextMessage::new(
                "startup.warning.btmNeedsDetailed",
                "login items and background items from the BTM database need a detailed scan (administrator rights)",
            ),
        );
    }

    StartupReport {
        entries,
        warnings,
        warning_messages,
        detailed,
    }
}

/// Parses one launchd plist into an entry.
#[cfg(any(target_os = "macos", test))]
#[expect(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "one plist parser handles every launchd trigger key and state source"
)]
fn parse_launchd_plist(
    bytes: &[u8],
    path: &Path,
    scope: StartupScope,
    system: bool,
    daemon: bool,
    disabled: Option<&BTreeMap<String, bool>>,
    live: &BTreeMap<String, LiveJob>,
) -> Option<StartupEntry> {
    let value = plist::Value::from_reader(std::io::Cursor::new(bytes)).ok()?;
    let dict = value.as_dictionary()?;
    let label = dict
        .get("Label")
        .and_then(plist::Value::as_string)
        .map(str::trim)
        .filter(|label| !label.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::to_owned)
        })?;

    let program = dict
        .get("Program")
        .and_then(plist::Value::as_string)
        .map(str::trim)
        .filter(|program| !program.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            dict.get("ProgramArguments")
                .and_then(plist::Value::as_array)
                .and_then(|arguments| arguments.first())
                .and_then(plist::Value::as_string)
                .map(str::trim)
                .filter(|program| !program.is_empty())
                .map(str::to_owned)
        });
    let arguments: Vec<String> = dict
        .get("ProgramArguments")
        .and_then(plist::Value::as_array)
        .map_or_else(Vec::new, |arguments| {
            arguments
                .iter()
                .skip(1)
                .filter_map(plist::Value::as_string)
                .map(str::to_owned)
                .collect()
        });
    let command = program
        .as_deref()
        .map_or_else(String::new, |program| join_command(program, &arguments));

    let mut details = Vec::new();
    let run_at_load = dict
        .get("RunAtLoad")
        .and_then(plist::Value::as_boolean)
        .unwrap_or(false);
    let keep_alive = match dict.get("KeepAlive") {
        Some(plist::Value::Boolean(value)) => *value,
        Some(plist::Value::Dictionary(map)) => !map.is_empty(),
        _ => false,
    };
    if run_at_load {
        details.push("RunAtLoad".to_owned());
    }
    if keep_alive {
        details.push("KeepAlive".to_owned());
    }
    let periodic = dict.contains_key("StartInterval") || dict.contains_key("StartCalendarInterval");
    if let Some(interval) = dict
        .get("StartInterval")
        .and_then(plist::Value::as_signed_integer)
        .or_else(|| {
            dict.get("StartInterval")
                .and_then(plist::Value::as_unsigned_integer)
                .and_then(|value| i64::try_from(value).ok())
        })
    {
        details.push(format!("every {interval}s"));
    } else if dict.contains_key("StartCalendarInterval") {
        details.push("calendar schedule".to_owned());
    }
    let watched = dict
        .get("WatchPaths")
        .or_else(|| dict.get("QueueDirectories"))
        .is_some();
    if watched {
        details.push("watch paths".to_owned());
    }
    let on_demand = dict.contains_key("MachServices")
        || dict.contains_key("LaunchEvents")
        || dict.contains_key("Sockets")
        || dict.contains_key("PathState");
    if dict.contains_key("MachServices") {
        details.push("Mach service".to_owned());
    }
    if dict.contains_key("LaunchEvents") {
        details.push("launch event".to_owned());
    }
    if dict.contains_key("Sockets") {
        details.push("socket".to_owned());
    }
    if dict
        .get("StartOnMount")
        .and_then(plist::Value::as_boolean)
        .unwrap_or(false)
    {
        details.push("on mount".to_owned());
    }

    let trigger = if run_at_load || keep_alive {
        if daemon {
            StartupTrigger::Boot
        } else {
            StartupTrigger::Login
        }
    } else if periodic {
        StartupTrigger::Periodic
    } else if watched || on_demand {
        StartupTrigger::OnDemand
    } else if dict
        .get("StartOnMount")
        .and_then(plist::Value::as_boolean)
        .unwrap_or(false)
    {
        StartupTrigger::Boot
    } else {
        StartupTrigger::Unknown
    };

    let plist_disabled = dict
        .get("Disabled")
        .and_then(plist::Value::as_boolean)
        .unwrap_or(false);
    let override_disabled = disabled.and_then(|map| map.get(&label).copied());
    let state = if plist_disabled || override_disabled == Some(true) {
        StartupState::Disabled
    } else {
        StartupState::Enabled
    };

    let mut entry = StartupEntry::new(
        format!("launchd:{}", path.display()),
        label.clone(),
        if daemon {
            StartupSource::LaunchDaemon
        } else {
            StartupSource::LaunchAgent
        },
        scope,
        trigger,
        path.display().to_string(),
        command,
    );
    entry.program = program;
    entry.detail = details.join(", ");
    entry.state = state;
    entry.advanced = system;
    entry.system = system || label.starts_with("com.apple.");
    if let Some(job) = live.get(&label) {
        entry.live = Some(match (job.pid, job.last_exit) {
            (Some(pid), _) => format!("running (PID {pid})"),
            (None, Some(code)) if code != 0 => format!("not running (last exit {code})"),
            _ => "not running".to_owned(),
        });
        entry.running = Some(job.pid.is_some());
    } else {
        entry.running = Some(false);
    }
    let manageable = !system && !label.starts_with("com.apple.");
    entry.can_toggle = manageable;
    entry.can_stop = manageable;
    entry.can_start = manageable;
    entry.can_delete = manageable;
    Some(entry.detect_orphan())
}

/// Current numeric user id.
#[cfg(any(target_os = "macos", test))]
pub(super) fn current_uid() -> Option<String> {
    run_command("id", &["-u"], Duration::from_secs(5))
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

/// Runs `launchctl print-disabled` for the GUI and system domains.
#[cfg(target_os = "macos")]
fn launchctl_disabled() -> Option<BTreeMap<String, bool>> {
    let uid = current_uid()?;
    let mut map = BTreeMap::new();
    if let Ok(output) = run_command(
        "launchctl",
        &["print-disabled", &format!("gui/{uid}")],
        Duration::from_secs(10),
    ) && output.status.success()
    {
        parse_print_disabled(&String::from_utf8_lossy(&output.stdout), &mut map);
    }
    if let Ok(output) = run_command(
        "launchctl",
        &["print-disabled", "system"],
        Duration::from_secs(10),
    ) && output.status.success()
    {
        parse_print_disabled(&String::from_utf8_lossy(&output.stdout), &mut map);
    }
    (!map.is_empty()).then_some(map)
}

/// Parses `"label" => true|false` lines from `launchctl print-disabled`.
#[cfg(any(target_os = "macos", test))]
fn parse_print_disabled(text: &str, out: &mut BTreeMap<String, bool>) {
    for line in text.lines() {
        let Some((left, right)) = line.split_once("=>") else {
            continue;
        };
        let label = left.trim().trim_matches('"').trim();
        if label.is_empty() {
            continue;
        }
        let value = right.trim().to_ascii_lowercase();
        let disabled = value.starts_with("true") || value.starts_with("disabled");
        out.insert(label.to_owned(), disabled);
    }
}

/// Reads live job state from `launchctl list`.
#[cfg(target_os = "macos")]
fn launchctl_jobs() -> BTreeMap<String, LiveJob> {
    let mut map = BTreeMap::new();
    let Ok(output) = run_command("launchctl", &["list"], Duration::from_secs(10)) else {
        return map;
    };
    if !output.status.success() {
        return map;
    }
    parse_launchctl_list(&String::from_utf8_lossy(&output.stdout), &mut map);
    map
}

/// Parses PID/status/label rows from `launchctl list`.
#[cfg(any(target_os = "macos", test))]
fn parse_launchctl_list(text: &str, out: &mut BTreeMap<String, LiveJob>) {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(pid), Some(status), Some(label)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if label == "Label" {
            continue;
        }
        let pid = pid.parse::<u32>().ok().filter(|pid| *pid > 0);
        let last_exit = status.parse::<i32>().ok();
        out.insert(label.to_owned(), LiveJob { pid, last_exit });
    }
}

/// Runs `sfltool dumpbtm` with administrator rights.
#[cfg(target_os = "macos")]
fn read_btm() -> Result<String, String> {
    let output = crate::privilege::run_admin_command("sfltool dumpbtm", Duration::from_secs(120))
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(crate::privilege::admin_error_message(
            &output,
            "sfltool dumpbtm",
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
