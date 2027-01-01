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
                ensure_success(output, verb, &target)?;
            } else {
                let output = run_launchctl(&[verb, &target])?;
                ensure_success(output, verb, &target)?;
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
                    return Err(command_error("launchctl bootout", &target, &output));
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
                    return Err(command_error("launchctl bootstrap", &target, &output));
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
            // Unload best-effort before removing the file.
            if admin {
                let _ = run_admin(&format!("launchctl bootout {}", quote(&target)));
            } else {
                let _ = run_launchctl(&["bootout", &target]);
            }
            let mut session = crate::quarantine::Session::new(&entry.name)
                .map_err(|error| format!("cannot create quarantine session: {error}"))?;
            let root_owned = std::os::unix::fs::MetadataExt::uid(
                &std::fs::symlink_metadata(path).map_err(|error| error.to_string())?,
            );
            if root_owned == 0 {
                let (destination, stored) = session.file_path_for(path);
                let command = format!(
                    "cp -p {} {} && rm -f {}",
                    quote(&entry.location),
                    quote(&destination.display().to_string()),
                    quote(&entry.location)
                );
                let output = run_admin(&command)?;
                ensure_success(output, "delete", &entry.location)?;
                session.record_file(path, stored);
            } else {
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
fn ensure_success(output: std::process::Output, command: &str, target: &str) -> Result<(), String> {
    if output.status.success() {
        Ok(())
    } else {
        Err(command_error(command, target, &output))
    }
}
