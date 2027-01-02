//! Linux autostart actions for systemd units, XDG entries, cron and rc.local.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::super::{StartupEntry, StartupSource};
use crate::providers::process::run_command;

/// Executes one autostart action on Linux.
pub(crate) fn perform(
    entry: &StartupEntry,
    action: crate::autostart::StartupAction,
) -> Result<crate::autostart::actions::ActionOutcome, String> {
    use crate::autostart::StartupAction;

    match action {
        StartupAction::Disable => set_enabled(entry, false),
        StartupAction::Enable => set_enabled(entry, true),
        StartupAction::Stop => systemd_or_process_control(entry, false),
        StartupAction::Start => systemd_or_process_control(entry, true),
        StartupAction::Delete => delete_entry(entry),
    }
}

/// Unit name from a systemd entry id.
fn systemd_unit(entry: &StartupEntry) -> Option<(String, bool)> {
    let rest = entry.id.strip_prefix("systemd:")?;
    let (scope, unit) = rest.split_once(':')?;
    Some((unit.to_owned(), scope == "user"))
}

/// Runs `systemctl` as the user manager or through the root helper.
fn systemctl(user: bool, args: &[&str]) -> Result<std::process::Output, String> {
    let mut command_args: Vec<&str> = Vec::new();
    if user {
        command_args.push("--user");
    }
    command_args.extend_from_slice(args);
    if user {
        run_command("systemctl", &command_args, Duration::from_secs(60))
            .map_err(|error| format!("systemctl failed: {error}"))
    } else {
        let output = crate::linux_privilege::run_root(
            "systemctl",
            &command_args,
            &[],
            Duration::from_secs(120),
        )
        .map_err(|error| format!("systemctl failed: {error}"))?;
        Ok(output)
    }
}

/// Turns a failed command output into an error.
fn ensure_systemctl(output: std::process::Output, verb: &str, unit: &str) -> Result<(), String> {
    if output.status.success() {
        Ok(())
    } else {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(format!("systemctl {verb} {unit} failed: {detail}"))
    }
}

/// Toggles a systemd unit or an XDG autostart entry.
fn set_enabled(
    entry: &StartupEntry,
    enabled: bool,
) -> Result<crate::autostart::actions::ActionOutcome, String> {
    let mut outcome = crate::autostart::actions::ActionOutcome::default();
    if let Some((unit, user)) = systemd_unit(entry) {
        let verb = if enabled { "enable" } else { "disable" };
        let output = systemctl(user, &[verb, &unit])?;
        ensure_systemctl(output, verb, &unit)?;
        outcome.notes.push(format!("{verb}d {unit}"));
    } else if entry.source == StartupSource::XdgAutostart {
        set_xdg_hidden(entry, !enabled)?;
        outcome.notes.push(format!(
            "{} {}",
            if enabled { "enabled" } else { "disabled" },
            entry.name
        ));
    } else {
        return Err("this source has no native enable/disable switch".to_owned());
    }
    crate::autostart::actions::assert_state(
        entry,
        if enabled {
            crate::autostart::StartupAction::Enable
        } else {
            crate::autostart::StartupAction::Disable
        },
    )?;
    Ok(outcome)
}

/// Stops or starts a systemd unit.
fn systemd_or_process_control(
    entry: &StartupEntry,
    start: bool,
) -> Result<crate::autostart::actions::ActionOutcome, String> {
    let Some((unit, user)) = systemd_unit(entry) else {
        return Err("this entry cannot be stopped or started".to_owned());
    };
    let verb = if start { "start" } else { "stop" };
    let past = if start { "started" } else { "stopped" };
    let output = systemctl(user, &[verb, &unit])?;
    ensure_systemctl(output, verb, &unit)?;
    Ok(crate::autostart::actions::ActionOutcome {
        notes: vec![format!("{past} {unit}")],
        ..crate::autostart::actions::ActionOutcome::default()
    })
}

/// User XDG autostart directory.
fn xdg_user_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|dir| dir.join("autostart"))
}

/// Sets Hidden=true/false in the user desktop file or a user override.
fn set_xdg_hidden(entry: &StartupEntry, hidden: bool) -> Result<(), String> {
    let source = Path::new(&entry.location);
    let user_dir =
        xdg_user_dir().ok_or_else(|| "cannot locate the XDG config directory".to_owned())?;
    let content = std::fs::read_to_string(source).unwrap_or_default();
    let file_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "invalid desktop entry path".to_owned())?;
    let user_file = user_dir.join(file_name);
    let is_user_file = source.starts_with(&user_dir);
    let _ = std::fs::create_dir_all(&user_dir);
    if !hidden && !is_user_file && user_file.exists() {
        let _ = std::fs::remove_file(&user_file);
        return Ok(());
    }
    let target = if is_user_file {
        source.to_path_buf()
    } else {
        user_file
    };
    let base = if hidden && !is_user_file {
        content
    } else if target.exists() {
        std::fs::read_to_string(&target).unwrap_or(content)
    } else {
        content
    };
    let updated = rewrite_desktop_hidden(&base, hidden);
    std::fs::write(&target, updated)
        .map_err(|error| format!("cannot write {}: {error}", target.display()))
}

/// Rewrites the `Hidden=` and GNOME autostart keys in a desktop entry.
fn rewrite_desktop_hidden(text: &str, hidden: bool) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut found_hidden = false;
    let mut found_gnome = false;
    for line in &mut lines {
        if line.starts_with("Hidden=") {
            *line = format!("Hidden={hidden}");
            found_hidden = true;
        } else if line.starts_with("X-GNOME-Autostart-enabled=") {
            *line = format!("X-GNOME-Autostart-enabled={}", !hidden);
            found_gnome = true;
        }
    }
    if !found_hidden || !found_gnome {
        let insertion = lines
            .iter()
            .position(|line| line.trim() == "[Desktop Entry]")
            .map_or(0, |index| index + 1);
        let mut added = Vec::new();
        if !found_hidden {
            added.push(format!("Hidden={hidden}"));
        }
        if !found_gnome {
            added.push(format!("X-GNOME-Autostart-enabled={}", !hidden));
        }
        for (offset, line) in added.into_iter().enumerate() {
            lines.insert(insertion + offset, line);
        }
    }
    let mut output = lines.join("\n");
    output.push('\n');
    output
}

/// Deletes a systemd unit file, an XDG entry, cron line or rc.local line.
#[expect(
    clippy::too_many_lines,
    reason = "handles all deletable Linux autostart sources"
)]
fn delete_entry(entry: &StartupEntry) -> Result<crate::autostart::actions::ActionOutcome, String> {
    let mut outcome = crate::autostart::actions::ActionOutcome::default();
    if let Some((unit, user)) = systemd_unit(entry) {
        let _ = systemctl(user, &["stop", &unit]);
        let _ = systemctl(user, &["disable", &unit]);
        let path = PathBuf::from(&entry.location);
        if !path.is_file() {
            return Err("unit file no longer exists".to_owned());
        }
        let mut session = crate::quarantine::Session::new(&entry.name)
            .map_err(|error| format!("cannot create quarantine session: {error}"))?;
        let root_owned = std::os::unix::fs::MetadataExt::uid(
            &std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?,
        ) == 0;
        if root_owned {
            let (destination, stored) = session.file_path_for(&path);
            let output = crate::linux_privilege::run_root(
                "cp",
                &[
                    "-p",
                    &path.display().to_string(),
                    &destination.display().to_string(),
                ],
                &[],
                Duration::from_secs(60),
            )
            .map_err(|error| error.to_string())?;
            if !output.status.success() {
                return Err("cannot back up unit file".to_owned());
            }
            let output = crate::linux_privilege::run_root(
                "rm",
                &["-f", &path.display().to_string()],
                &[],
                Duration::from_secs(60),
            )
            .map_err(|error| error.to_string())?;
            if !output.status.success() {
                return Err("cannot remove unit file".to_owned());
            }
            session.record_file(&path, stored);
        } else {
            session
                .quarantine_path(&path)
                .map_err(|error| format!("cannot quarantine {}: {error}", path.display()))?;
        }
        let _ = systemctl(user, &["daemon-reload"]);
        outcome.removed_paths.push(path);
        outcome.quarantine_id = session.finish().map_err(|error| error.to_string())?;
        return Ok(outcome);
    }
    if entry.source == StartupSource::XdgAutostart {
        let path = PathBuf::from(&entry.location);
        let user_dir = xdg_user_dir();
        let is_user_file = user_dir.as_ref().is_some_and(|dir| path.starts_with(dir));
        if is_user_file {
            let mut session = crate::quarantine::Session::new(&entry.name)
                .map_err(|error| format!("cannot create quarantine session: {error}"))?;
            session
                .quarantine_path(&path)
                .map_err(|error| format!("cannot quarantine {}: {error}", path.display()))?;
            outcome.removed_paths.push(path);
            outcome.quarantine_id = session.finish().map_err(|error| error.to_string())?;
        } else {
            set_xdg_hidden(entry, true)?;
            outcome.notes.push(
                "created a Hidden=true user override for the system desktop entry".to_owned(),
            );
        }
        return Ok(outcome);
    }
    if entry.source == StartupSource::Cron || entry.source == StartupSource::ShellProfile {
        let (path, line_index) = delete_line_target(entry)?;
        let mut session = crate::quarantine::Session::new(&entry.name)
            .map_err(|error| format!("cannot create quarantine session: {error}"))?;
        let (destination, stored) = session.file_path_for(&path);
        let root_owned = std::os::unix::fs::MetadataExt::uid(
            &std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?,
        ) == 0;
        if root_owned {
            let output = crate::linux_privilege::run_root(
                "cp",
                &[
                    "-p",
                    &path.display().to_string(),
                    &destination.display().to_string(),
                ],
                &[],
                Duration::from_secs(60),
            )
            .map_err(|error| error.to_string())?;
            if !output.status.success() {
                return Err("cannot back up file".to_owned());
            }
            let expr = format!("{}d", line_index + 1);
            let output = crate::linux_privilege::run_root(
                "sed",
                &["-i", &expr, &path.display().to_string()],
                &[],
                Duration::from_secs(60),
            )
            .map_err(|error| error.to_string())?;
            if !output.status.success() {
                return Err("cannot edit file".to_owned());
            }
        } else {
            std::fs::copy(&path, &destination).map_err(|error| error.to_string())?;
            let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
            let mut lines: Vec<&str> = text.lines().collect();
            if line_index >= lines.len() {
                return Err("line no longer exists".to_owned());
            }
            lines.remove(line_index);
            let mut updated = lines.join("\n");
            updated.push('\n');
            std::fs::write(&path, updated).map_err(|error| error.to_string())?;
        }
        session.record_file(&path, stored);
        outcome.removed_paths.push(path);
        outcome.quarantine_id = session.finish().map_err(|error| error.to_string())?;
        return Ok(outcome);
    }
    Err("deletion is not supported for this source".to_owned())
}

/// Resolves the file path and zero-based line index for a cron/rc.local entry.
fn delete_line_target(entry: &StartupEntry) -> Result<(PathBuf, usize), String> {
    if let Some(rest) = entry.id.strip_prefix("rc-local:") {
        let index = rest
            .parse::<usize>()
            .map_err(|_| "invalid rc.local entry".to_owned())?;
        return Ok((PathBuf::from("/etc/rc.local"), index));
    }
    let rest = entry
        .id
        .strip_prefix("cron:")
        .ok_or_else(|| "invalid cron entry".to_owned())?;
    let (location, index) = rest
        .rsplit_once(':')
        .ok_or_else(|| "invalid cron entry".to_owned())?;
    if location == "crontab -l" {
        return Err("editing the user crontab is not supported".to_owned());
    }
    let index = index
        .parse::<usize>()
        .map_err(|_| "invalid cron entry".to_owned())?;
    Ok((PathBuf::from(location), index))
}
