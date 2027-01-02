//! Windows autostart actions (toggle, stop/start and delete dispatch).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use windows_registry::LOCAL_MACHINE;

use super::super::{StartupEntry, StartupScope, StartupSource};
use crate::autostart::StartupAction;
use crate::autostart::actions::{ActionOutcome, assert_state};
use crate::providers::process::run_command;

/// Executes one autostart action on Windows.
pub(crate) fn perform(
    entry: &StartupEntry,
    action: StartupAction,
) -> Result<ActionOutcome, String> {
    match action {
        StartupAction::Disable => set_enabled(entry, false),
        StartupAction::Enable => set_enabled(entry, true),
        StartupAction::Stop => service_or_task_control(entry, false),
        StartupAction::Start => service_or_task_control(entry, true),
        StartupAction::Delete => super::delete::delete_entry(entry),
    }
}

/// Escapes a value for a PowerShell single-quoted literal.
pub(super) fn ps(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// Runs an elevated PowerShell script and returns its output.
pub(super) fn elevated(script: &str) -> Result<String, String> {
    crate::elevate::run_script(script, Duration::from_secs(120))
}

/// Runs one command and turns a failed exit status into an error.
pub(super) fn run_checked(program: &str, args: &[&str]) -> Result<String, String> {
    let output = run_command(program, args, Duration::from_secs(60))
        .map_err(|error| format!("{program} failed: {error}"))?;
    if output.status.success() {
        Ok(crate::text::decode_console(&output.stdout).into_owned())
    } else {
        let stderr = crate::text::decode_console(&output.stderr)
            .trim()
            .to_owned();
        Err(if stderr.is_empty() {
            format!("{program} failed with {}", output.status)
        } else {
            format!("{program} failed: {stderr}")
        })
    }
}

/// Runs `reg add` directly or elevated for machine scopes.
fn reg_add(
    hive_is_machine: bool,
    key: &str,
    name: Option<&str>,
    kind: &str,
    data: &str,
) -> Result<(), String> {
    if hive_is_machine {
        let mut command = format!("& reg.exe add {} /f", ps(key));
        if let Some(name) = name {
            command = format!(
                "& reg.exe add {} /v {} /t {kind} /d {data} /f",
                ps(key),
                ps(name)
            );
        }
        elevated(&format!(
            "{command} | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'reg add failed' }}"
        ))?;
        return Ok(());
    }
    let mut args = vec!["add", key];
    if let Some(name) = name {
        args.extend(["/v", name, "/t", kind, "/d", data]);
    }
    args.extend(["/f"]);
    run_checked("reg", &args).map(|_| ())
}

/// Sets or clears the native enable switch for an entry.
#[expect(
    clippy::too_many_lines,
    reason = "handles every Windows toggle source in one dispatch"
)]
fn set_enabled(entry: &StartupEntry, enabled: bool) -> Result<ActionOutcome, String> {
    let mut outcome = ActionOutcome::default();
    match entry.source {
        StartupSource::RegistryRun
        | StartupSource::RegistryRunOnce
        | StartupSource::StartupFolder => {
            if !matches!(entry.source, StartupSource::StartupFolder)
                && entry.source == StartupSource::RegistryRunOnce
            {
                return Err("RunOnce entries cannot be toggled".to_owned());
            }
            let machine =
                entry.scope == StartupScope::Machine || entry.location.starts_with("HKLM\\");
            let (approved_path, value_name) = if entry.source == StartupSource::StartupFolder {
                let file_name = Path::new(&entry.location)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or(&entry.name)
                    .to_owned();
                (
                    if machine {
                        r"HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder".to_owned()
                    } else {
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder".to_owned()
                    },
                    file_name,
                )
            } else {
                let hive = if machine { "HKLM" } else { "HKCU" };
                let suffix = if entry.location.contains("WOW6432Node") {
                    "Run32"
                } else {
                    "Run"
                };
                (
                    format!(
                        r"{hive}\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\{suffix}"
                    ),
                    entry.name.clone(),
                )
            };
            let data = if enabled {
                "020000000000000000000000"
            } else {
                "030000000000000000000000"
            };
            reg_add(
                machine,
                &approved_path,
                Some(&value_name),
                "REG_BINARY",
                data,
            )?;
            outcome.notes.push(format!(
                "{} {}",
                if enabled { "enabled" } else { "disabled" },
                entry.name
            ));
        }
        StartupSource::ScheduledTask => {
            let full = task_full_name(&entry.name);
            let flag = if enabled { "/ENABLE" } else { "/DISABLE" };
            if entry.scope == StartupScope::Machine {
                elevated(&format!(
                    "& schtasks.exe /Change /TN {} {flag} | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'schtasks change failed' }}",
                    ps(&full)
                ))?;
            } else {
                run_checked("schtasks", &["/Change", "/TN", &full, flag])?;
            }
            outcome.notes.push(format!(
                "{} {}",
                if enabled { "enabled" } else { "disabled" },
                entry.name
            ));
        }
        StartupSource::Service | StartupSource::Driver => {
            let name = service_name(entry);
            let state = load_service_state();
            if enabled {
                let start = state.get(&name).copied().unwrap_or(2);
                set_service_start(&name, start)?;
            } else {
                let current = service_start_value(&name).unwrap_or(2);
                if current != 4 {
                    save_service_state(&name, current)?;
                }
                set_service_start(&name, 4)?;
            }
            outcome.notes.push(format!(
                "{} service {}",
                if enabled { "enabled" } else { "disabled" },
                name
            ));
        }
        _ => return Err("this source has no native enable/disable switch".to_owned()),
    }
    assert_state(
        entry,
        if enabled {
            StartupAction::Enable
        } else {
            StartupAction::Disable
        },
    )?;
    Ok(outcome)
}

/// Full Task Scheduler name with a leading backslash.
pub(super) fn task_full_name(display: &str) -> String {
    if display.starts_with('\\') {
        display.to_owned()
    } else {
        format!("\\{display}")
    }
}

/// Service key name from the entry id.
pub(super) fn service_name(entry: &StartupEntry) -> String {
    entry
        .id
        .strip_prefix("service:")
        .unwrap_or(&entry.name)
        .to_owned()
}

/// Reads the current `Start` value of a service.
fn service_start_value(name: &str) -> Option<u32> {
    let key = LOCAL_MACHINE
        .open(format!(r"SYSTEM\CurrentControlSet\Services\{name}"))
        .ok()?;
    key.get_u32("Start").ok()
}

/// Persists the previous service start type for re-enabling.
fn service_state_path() -> PathBuf {
    crate::cache::cache_dir().join("autostart-service-state.json")
}

fn load_service_state() -> BTreeMap<String, u32> {
    std::fs::read_to_string(service_state_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_service_state(name: &str, start: u32) -> Result<(), String> {
    let mut state = load_service_state();
    state.insert(name.to_ascii_lowercase(), start);
    if let Some(parent) = service_state_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text = serde_json::to_string_pretty(&state).map_err(|error| error.to_string())?;
    std::fs::write(service_state_path(), text).map_err(|error| error.to_string())
}

/// Writes a service `Start` value through an elevated script.
fn set_service_start(name: &str, start: u32) -> Result<(), String> {
    let path = format!(r"HKLM:\SYSTEM\CurrentControlSet\Services\{name}");
    elevated(&format!(
        "Set-ItemProperty -LiteralPath {} -Name Start -Value {start} -Type DWord -ErrorAction Stop",
        ps(&path)
    ))
    .map(|_| ())
}

/// Stops or starts a service or scheduled task.
fn service_or_task_control(entry: &StartupEntry, start: bool) -> Result<ActionOutcome, String> {
    let mut outcome = ActionOutcome::default();
    match entry.source {
        StartupSource::Service => {
            let name = service_name(entry);
            let verb = if start {
                "Start-Service"
            } else {
                "Stop-Service"
            };
            let force = if start { "" } else { " -Force" };
            elevated(&format!(
                "{verb} -Name {} -ErrorAction Stop{force}",
                ps(&name)
            ))?;
            outcome.notes.push(format!(
                "{} service {}",
                if start { "started" } else { "stopped" },
                name
            ));
        }
        StartupSource::ScheduledTask => {
            let full = task_full_name(&entry.name);
            let verb = if start { "/Run" } else { "/End" };
            if entry.scope == StartupScope::Machine {
                elevated(&format!(
                    "& schtasks.exe {verb} /TN {} | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'schtasks {verb} failed' }}",
                    ps(&full)
                ))?;
            } else {
                run_checked("schtasks", &[verb, "/TN", &full])?;
            }
            outcome.notes.push(format!(
                "{} task {}",
                if start { "started" } else { "stopped" },
                entry.name
            ));
        }
        _ => return Err("this entry cannot be stopped or started".to_owned()),
    }
    Ok(outcome)
}
