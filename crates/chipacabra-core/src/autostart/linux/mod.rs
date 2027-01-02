//! Linux autostart inventory: systemd units, XDG autostart, cron and rc.local.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{
    StartupEntry, StartupReport, StartupScope, StartupSource, StartupState, StartupTrigger,
    command_program, parse_crontab, push_warning_message,
};
use crate::providers::process::run_command;

mod actions;
#[cfg(test)]
mod tests;
pub(crate) use actions::perform;

/// Runs the basic or detailed scan.
pub(super) fn scan(detailed: bool) -> StartupReport {
    let mut warnings = Vec::new();
    let mut warning_messages = Vec::new();
    let mut entries = Vec::new();
    entries.extend(scan_systemd(false));
    entries.extend(scan_systemd(true));
    entries.extend(scan_xdg());
    if detailed {
        entries.extend(scan_cron());
        entries.extend(scan_rc_local());
    } else {
        push_warning_message(
            &mut warnings,
            &mut warning_messages,
            crate::i18n::TextMessage::new(
                "startup.warning.linuxDetailed",
                "cron jobs and rc.local are included by a detailed scan",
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

/// Lists enabled systemd units from the system or user manager.
#[expect(
    clippy::too_many_lines,
    reason = "collects unit files, live state and capabilities in one scan"
)]
fn scan_systemd(user: bool) -> Vec<StartupEntry> {
    let mut args = vec![
        "list-unit-files",
        "--type=service,timer,socket,path",
        "--state=enabled",
        "--state=disabled",
        "--no-legend",
        "--no-pager",
    ];
    if user {
        args.insert(0, "--user");
    }
    let Ok(output) = run_command("systemctl", &args, Duration::from_secs(20)) else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let running = running_units(user);
    let mut entries = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(unit), Some(state)) = (parts.next(), parts.next()) else {
            continue;
        };
        let enabled = state.starts_with("enabled");
        if !enabled && !state.starts_with("disabled") {
            continue;
        }
        let path = find_unit_file(unit, user);
        let config_owned = path.as_ref().is_some_and(|path| {
            let text = path.display().to_string();
            text.starts_with("/etc/systemd/") || text.contains("/.config/systemd/user/")
        });
        if !enabled && !config_owned {
            continue;
        }
        let content = path
            .as_ref()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        let description = unit_key(&content, "Description");
        let exec = unit_exec_start(&content);
        let program = exec.as_deref().and_then(command_program);
        let extension = unit.rsplit_once('.').map_or("", |(_, extension)| extension);
        let mut trigger = if extension.eq_ignore_ascii_case("timer") {
            StartupTrigger::Periodic
        } else if extension.eq_ignore_ascii_case("socket") || extension.eq_ignore_ascii_case("path")
        {
            StartupTrigger::OnDemand
        } else if user {
            StartupTrigger::Login
        } else {
            StartupTrigger::Boot
        };
        if unit.ends_with(".service")
            && content.contains("Type=oneshot")
            && content.contains("RemainAfterExit=no")
        {
            trigger = StartupTrigger::OnDemand;
        }
        let name = description.unwrap_or_else(|| unit.to_owned());
        let mut entry = StartupEntry::new(
            format!("systemd:{}:{unit}", if user { "user" } else { "system" }),
            name,
            StartupSource::SystemdUnit,
            if user {
                StartupScope::User
            } else {
                StartupScope::Machine
            },
            trigger,
            path.as_ref()
                .map_or_else(|| unit.to_owned(), |path| path.display().to_string()),
            exec.unwrap_or_else(|| unit.to_owned()),
        );
        entry.program = program;
        entry.state = if enabled {
            StartupState::Enabled
        } else {
            StartupState::Disabled
        };
        entry.system = !user;
        entry.can_toggle = content.contains("[Install]");
        entry.can_stop = true;
        entry.can_start = true;
        entry.can_delete = config_owned;
        entry.running = running.get(unit).copied().or(Some(false));
        entry.detail = format!(
            "{unit}{}",
            if content.is_empty() {
                String::new()
            } else {
                format!(
                    " (unit file: {})",
                    path.as_ref()
                        .map_or_else(String::new, |path| path.display().to_string())
                )
            }
        );
        entries.push(entry.detect_orphan());
    }
    entries
}

/// Lists currently active units from the system or user manager.
fn running_units(user: bool) -> BTreeMap<String, bool> {
    let mut args = vec![
        "list-units",
        "--all",
        "--plain",
        "--no-legend",
        "--no-pager",
    ];
    if user {
        args.insert(0, "--user");
    }
    let Ok(output) = run_command("systemctl", &args, Duration::from_secs(20)) else {
        return BTreeMap::new();
    };
    if !output.status.success() {
        return BTreeMap::new();
    }
    let mut map = BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut parts = line.split_whitespace();
        let (Some(unit), Some(load), Some(active)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let _ = load;
        map.insert(unit.to_owned(), active == "active");
    }
    map
}

/// Finds the unit file for a systemd unit name.
fn find_unit_file(unit: &str, user: bool) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if user {
        if let Some(home) = std::env::var_os("HOME") {
            candidates.push(PathBuf::from(home).join(".config/systemd/user").join(unit));
        }
        candidates.push(PathBuf::from("/etc/systemd/user").join(unit));
        candidates.push(PathBuf::from("/usr/lib/systemd/user").join(unit));
        candidates.push(PathBuf::from("/usr/local/lib/systemd/user").join(unit));
    } else {
        candidates.push(PathBuf::from("/etc/systemd/system").join(unit));
        candidates.push(PathBuf::from("/run/systemd/system").join(unit));
        candidates.push(PathBuf::from("/usr/lib/systemd/system").join(unit));
        candidates.push(PathBuf::from("/lib/systemd/system").join(unit));
        candidates.push(PathBuf::from("/usr/local/lib/systemd/system").join(unit));
    }
    candidates.into_iter().find(|path| path.is_file())
}

/// Reads one key from a systemd unit file.
fn unit_key(content: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    content.lines().find_map(|line| {
        line.trim()
            .strip_prefix(&prefix)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

/// Reads and normalizes `ExecStart=` from a systemd unit file.
fn unit_exec_start(content: &str) -> Option<String> {
    let prefix = "ExecStart=";
    let raw = content.lines().find_map(|line| {
        line.trim()
            .strip_prefix(prefix)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    })?;
    let raw = raw.trim_start_matches(['-', '@', '+', '!', ':']);
    Some(raw.trim().to_owned())
}

/// Scans XDG autostart `.desktop` files, with user files overriding system ones.
fn scan_xdg() -> Vec<StartupEntry> {
    let mut dirs: Vec<(PathBuf, StartupScope, bool)> = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        let config_home =
            std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
        dirs.push((config_home.join("autostart"), StartupScope::User, false));
    }
    if let Some(config_dirs) = std::env::var_os("XDG_CONFIG_DIRS") {
        for dir in std::env::split_paths(&config_dirs) {
            if !dir.as_os_str().is_empty() {
                dirs.push((dir.join("autostart"), StartupScope::Machine, true));
            }
        }
    }
    dirs.push((
        PathBuf::from("/etc/xdg/autostart"),
        StartupScope::Machine,
        true,
    ));
    dirs.push((
        PathBuf::from("/usr/share/gnome/autostart"),
        StartupScope::Machine,
        true,
    ));
    scan_xdg_in(&dirs)
}

/// Scans XDG autostart `.desktop` files across an ordered list of directories.
///
/// Earlier directories take precedence over later ones when two files share
/// the same basename, matching the XDG Autostart specification.
fn scan_xdg_in(dirs: &[(PathBuf, StartupScope, bool)]) -> Vec<StartupEntry> {
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    for (dir, scope, system) in dirs {
        let Ok(read) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = read.flatten().map(|item| item.path()).collect();
        paths.sort();
        for path in paths {
            if path.extension().and_then(|ext| ext.to_str()) != Some("desktop") {
                continue;
            }
            let Some(file_name) = path
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
            else {
                continue;
            };
            if !seen.insert(file_name) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if let Some(entry) = parse_desktop_entry(&text, &path, *scope, *system) {
                entries.push(entry);
            }
        }
    }
    entries
}

/// Parses one XDG autostart `.desktop` file.
fn parse_desktop_entry(
    text: &str,
    path: &Path,
    scope: StartupScope,
    system: bool,
) -> Option<StartupEntry> {
    let mut values = BTreeMap::new();
    let mut in_desktop_entry = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_desktop_entry = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=')
            && matches!(
                key.trim(),
                "Name"
                    | "Exec"
                    | "Hidden"
                    | "NoDisplay"
                    | "OnlyShowIn"
                    | "NotShowIn"
                    | "X-GNOME-Autostart-enabled"
                    | "Terminal"
                    | "Comment"
            )
        {
            values.insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    let exec = values.get("Exec").cloned()?;
    if exec.is_empty() {
        return None;
    }
    let hidden = values
        .get("Hidden")
        .is_some_and(|value| value.as_str() == "true");
    let no_display = values
        .get("NoDisplay")
        .is_some_and(|value| value.as_str() == "true");
    let gnome_disabled = values
        .get("X-GNOME-Autostart-enabled")
        .is_some_and(|value| value.eq_ignore_ascii_case("false"));
    let name = values
        .get("Name")
        .cloned()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or("desktop entry")
                .to_owned()
        });
    let program = desktop_exec_program(&exec);
    let mut entry = StartupEntry::new(
        format!("xdg:{}", path.display()),
        name,
        StartupSource::XdgAutostart,
        scope,
        StartupTrigger::Login,
        path.display().to_string(),
        exec,
    );
    entry.program = program;
    entry.state = if hidden || gnome_disabled {
        StartupState::Disabled
    } else {
        StartupState::Enabled
    };
    entry.hidden = hidden || no_display;
    entry.system = system;
    entry.can_toggle = true;
    entry.can_delete = true;
    let mut details = Vec::new();
    if let Some(comment) = values.get("Comment") {
        details.push(comment.clone());
    }
    if let Some(only) = values.get("OnlyShowIn") {
        details.push(format!("OnlyShowIn={only}"));
    }
    if let Some(not) = values.get("NotShowIn") {
        details.push(format!("NotShowIn={not}"));
    }
    if values
        .get("Terminal")
        .is_some_and(|value| value.as_str() == "true")
    {
        details.push("terminal".to_owned());
    }
    entry.detail = details.join("; ");
    Some(entry.detect_orphan())
}

/// Returns the program from an XDG `Exec=` value, skipping `env` assignments.
fn desktop_exec_program(exec: &str) -> Option<String> {
    let tokens: Vec<&str> = exec.split_whitespace().collect();
    let first = tokens.first().copied()?;
    if Path::new(first).file_name().and_then(|name| name.to_str()) == Some("env") {
        for token in tokens.iter().skip(1) {
            if !token.contains('=') && !token.starts_with('-') {
                return Some((*token).to_owned());
            }
        }
        return None;
    }
    command_program(exec)
}

/// Scans system and user crontabs for `@reboot` jobs.
fn scan_cron() -> Vec<StartupEntry> {
    let mut entries = Vec::new();
    if let Ok(text) = std::fs::read_to_string("/etc/crontab") {
        entries.extend(parse_crontab(&text, "/etc/crontab", StartupScope::Machine));
    }
    if let Ok(read) = std::fs::read_dir("/etc/cron.d") {
        for item in read.flatten() {
            let path = item.path();
            if path.is_file()
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                entries.extend(parse_crontab(
                    &text,
                    &path.display().to_string(),
                    StartupScope::Machine,
                ));
            }
        }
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

/// Scans `/etc/rc.local` commands.
fn scan_rc_local() -> Vec<StartupEntry> {
    let path = Path::new("/etc/rc.local");
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed == "exit 0"
            || trimmed.starts_with("#!/")
        {
            continue;
        }
        let program = command_program(trimmed);
        let mut entry = StartupEntry::new(
            format!("rc-local:{index}"),
            format!("rc.local: {}", super::truncate(trimmed, 60)),
            StartupSource::ShellProfile,
            StartupScope::Machine,
            StartupTrigger::Boot,
            path.display().to_string(),
            trimmed,
        );
        entry.program = program;
        entry.advanced = true;
        entry.hidden = true;
        entry.can_delete = true;
        entries.push(entry.detect_orphan());
    }
    entries
}
