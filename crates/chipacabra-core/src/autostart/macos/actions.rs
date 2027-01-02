//! macOS autostart actions (launchctl enable/disable, stop/start and delete).

use super::super::StartupEntry;
use super::current_uid;
use std::path::Path;

/// Executes one autostart action on macOS.
#[cfg(target_os = "macos")]
#[expect(
    clippy::too_many_lines,
    reason = "one action dispatcher handles every launchd verb with shared domain logic"
)]
pub(crate) fn perform(
    entry: &StartupEntry,
    action: crate::autostart::StartupAction,
) -> Result<crate::autostart::actions::ActionOutcome, String> {
    use std::time::Duration;

    use crate::autostart::{StartupAction, StartupScope, StartupSource, StartupState};
    use crate::providers::process::run_command;

    const TIMEOUT: Duration = Duration::from_secs(60);
    let uid = current_uid().ok_or_else(|| "cannot determine the current user id".to_owned())?;
    let is_daemon = entry.source == StartupSource::LaunchDaemon;
    let admin = is_daemon && entry.scope == StartupScope::Machine;
    let domain = if admin {
        "system".to_owned()
    } else {
        format!("gui/{uid}")
    };
    let label = entry.name.clone();
    let target = format!("{domain}/{label}");
    let run_launchctl = |args: &[&str]| -> Result<std::process::Output, String> {
        run_command("launchctl", args, TIMEOUT).map_err(|error| error.to_string())
    };
    let run_admin = |command: &str| -> Result<std::process::Output, String> {
        crate::privilege::run_admin_command(command, TIMEOUT).map_err(|error| error.to_string())
    };
    let quote = crate::privilege::shell_quote;

    match action {
        StartupAction::Disable | StartupAction::Enable => {
            if !matches!(
                entry.source,
                StartupSource::LaunchAgent | StartupSource::LaunchDaemon
            ) {
                return Err("only launchd jobs support native enable/disable".to_owned());
            }
            let verb = if action == StartupAction::Disable {
                "disable"
            } else {
                "enable"
            };
            if admin {
                let output = run_admin(&format!("launchctl {verb} {}", quote(&target)))?;
                ensure_admin_success(&output, verb, &target)?;
            } else {
                let output = run_launchctl(&[verb, &target])?;
                ensure_success(&output, verb, &target)?;
            }
            crate::autostart::actions::assert_state(entry, action)?;
            Ok(crate::autostart::actions::ActionOutcome {
                notes: vec![format!(
                    "{} {}",
                    if action == StartupAction::Disable {
                        "disabled"
                    } else {
                        "enabled"
                    },
                    label
                )],
                ..crate::autostart::actions::ActionOutcome::default()
            })
        }
        StartupAction::Stop => {
            if admin {
                let output = run_admin(&format!("launchctl bootout {}", quote(&target)))?;
                if !output.status.success() && entry.running != Some(false) {
                    return Err(admin_command_error("launchctl bootout", &target, &output));
                }
            } else {
                let output = run_launchctl(&["bootout", &target])?;
                if !output.status.success() && entry.running != Some(false) {
                    return Err(command_error("launchctl bootout", &target, &output));
                }
            }
            Ok(crate::autostart::actions::ActionOutcome {
                notes: vec![format!("stopped {label}")],
                ..crate::autostart::actions::ActionOutcome::default()
            })
        }
        StartupAction::Start => {
            if entry.state == StartupState::Disabled {
                return Err("enable the entry before starting it".to_owned());
            }
            if !Path::new(&entry.location)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("plist"))
                || !Path::new(&entry.location).is_file()
            {
                return Err("launchd plist path is not available".to_owned());
            }
            if admin {
                let command = format!(
                    "launchctl bootstrap {domain} {} || launchctl kickstart -k {}",
                    quote(&entry.location),
                    quote(&target)
                );
                let output = run_admin(&command)?;
                if !output.status.success() {
                    return Err(admin_command_error("launchctl bootstrap", &target, &output));
                }
            } else {
                let bootstrap = run_launchctl(&["bootstrap", &domain, &entry.location])?;
                if bootstrap.status.success() {
                    let _ = run_launchctl(&["kickstart", "-k", &target]);
                } else {
                    let kickstart = run_launchctl(&["kickstart", "-k", &target])?;
                    if !kickstart.status.success() {
                        return Err(command_error(
                            "launchctl bootstrap/kickstart",
                            &target,
                            &kickstart,
                        ));
                    }
                }
            }
            Ok(crate::autostart::actions::ActionOutcome {
                notes: vec![format!("started {label}")],
                ..crate::autostart::actions::ActionOutcome::default()
            })
        }
        StartupAction::Delete => {
            if !Path::new(&entry.location)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("plist"))
            {
                return Err("only plist-backed launchd entries can be deleted directly".to_owned());
            }
            let path = Path::new(&entry.location);
            if !path.exists() {
                return Err("autostart plist no longer exists".to_owned());
            }
            let file_uid = std::os::unix::fs::MetadataExt::uid(
                &std::fs::symlink_metadata(path).map_err(|error| error.to_string())?,
            );
            let parent_uid = path
                .parent()
                .and_then(|parent| std::fs::symlink_metadata(parent).ok())
                .map(|meta| std::os::unix::fs::MetadataExt::uid(&meta));
            let needs_file_admin = file_uid == 0 || parent_uid == Some(0);

            let mut session = crate::quarantine::Session::new(&entry.name)
                .map_err(|error| format!("cannot create quarantine session: {error}"))?;
            if admin || needs_file_admin {
                // Unload user-domain agents unprivileged before elevating for the file.
                if !admin {
                    let _ = run_launchctl(&["bootout", &target]);
                }
                let (destination, stored) = session.file_path_for(path);
                let owner = destination
                    .parent()
                    .and_then(|dir| std::fs::symlink_metadata(dir).ok())
                    .map(|meta| {
                        format!(
                            "{}:{}",
                            std::os::unix::fs::MetadataExt::uid(&meta),
                            std::os::unix::fs::MetadataExt::gid(&meta)
                        )
                    });
                let command = build_delete_command(
                    admin.then_some(target.as_str()),
                    &entry.location,
                    &destination.display().to_string(),
                    owner.as_deref(),
                );
                let output = run_admin(&command)?;
                ensure_admin_success(&output, "delete", &entry.location)?;
                session.record_file(path, stored);
            } else {
                let _ = run_launchctl(&["bootout", &target]);
                session
                    .quarantine_path(path)
                    .map_err(|error| format!("cannot quarantine {}: {error}", path.display()))?;
            }
            let quarantine_id = session.finish().map_err(|error| error.to_string())?;
            Ok(crate::autostart::actions::ActionOutcome {
                removed_paths: vec![path.to_path_buf()],
                quarantine_id,
                notes: vec![format!("removed {}", path.display())],
                ..crate::autostart::actions::ActionOutcome::default()
            })
        }
    }
}

/// Builds a single elevated shell script that unloads (for system daemons),
/// copies the plist to quarantine with user ownership, and removes the original.
#[cfg(any(target_os = "macos", test))]
fn build_delete_command(
    bootout_target: Option<&str>,
    source: &str,
    destination: &str,
    owner: Option<&str>,
) -> String {
    let quote = crate::privilege::shell_quote;
    let src = quote(source);
    let dst = quote(destination);
    let mut parts = Vec::new();
    if let Some(target) = bootout_target {
        parts.push(format!(
            "launchctl bootout {} >/dev/null 2>&1 || true",
            quote(target)
        ));
    }
    let copy_and_remove = match owner {
        Some(owner) => format!(
            "/bin/cp -p {src} {dst} && /usr/sbin/chown {} {dst} && /bin/rm -f {src}",
            quote(owner)
        ),
        None => format!("/bin/cp -p {src} {dst} && /bin/rm -f {src}"),
    };
    parts.push(copy_and_remove);
    parts.join("; ")
}

/// Formats a failed elevated command output, preserving canonical cancellation.
#[cfg(target_os = "macos")]
fn admin_command_error(command: &str, target: &str, output: &std::process::Output) -> String {
    let detail = crate::privilege::admin_error_message(output, command);
    if detail == "elevation cancelled" {
        return detail;
    }
    format!("{command} {target} failed: {detail}")
}

/// Converts a failed elevated command output into an error.
#[cfg(target_os = "macos")]
fn ensure_admin_success(
    output: &std::process::Output,
    command: &str,
    target: &str,
) -> Result<(), String> {
    if output.status.success() {
        Ok(())
    } else {
        Err(admin_command_error(command, target, output))
    }
}

/// Formats a failed launchctl output.
#[cfg(target_os = "macos")]
fn command_error(command: &str, target: &str, output: &std::process::Output) -> String {
    let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let detail = if detail.is_empty() { stdout } else { detail };
    if detail.is_empty() {
        format!("{command} {target} failed with {}", output.status)
    } else {
        format!("{command} {target} failed: {detail}")
    }
}

/// Converts a failed command output into an error.
#[cfg(target_os = "macos")]
fn ensure_success(
    output: &std::process::Output,
    command: &str,
    target: &str,
) -> Result<(), String> {
    if output.status.success() {
        Ok(())
    } else {
        Err(command_error(command, target, output))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::build_delete_command;

    #[test]
    fn combines_daemon_bootout_quarantine_chown_and_remove_into_one_command() {
        let script = build_delete_command(
            Some("system/com.example.helper"),
            "/Library/LaunchDaemons/com.example.helper.plist",
            "/tmp/quarantine/file-0",
            Some("501:20"),
        );
        assert!(script.starts_with(
            "launchctl bootout 'system/com.example.helper' >/dev/null 2>&1 || true; "
        ));
        assert!(script.contains(
            "/bin/cp -p '/Library/LaunchDaemons/com.example.helper.plist' '/tmp/quarantine/file-0'"
        ));
        assert!(script.contains("/usr/sbin/chown '501:20' '/tmp/quarantine/file-0'"));
        assert!(script.ends_with("/bin/rm -f '/Library/LaunchDaemons/com.example.helper.plist'"));
    }

    #[test]
    fn omits_bootout_for_machine_launch_agents() {
        let script = build_delete_command(
            None,
            "/Library/LaunchAgents/com.example.agent.plist",
            "/tmp/quarantine/file-0",
            Some("501:20"),
        );
        assert!(!script.contains("launchctl bootout"));
        assert!(script.contains("/usr/sbin/chown '501:20' '/tmp/quarantine/file-0'"));
    }
}
