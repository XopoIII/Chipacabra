//! Windows Run keys, Startup folders, scheduled tasks and services.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::super::windows_parse::parse_task_xml;
use super::super::windows_tasks::{repair_cp1252_utf8, windows_command_program};
use super::super::{
    StartupEntry, StartupScope, StartupSource, StartupState, StartupTrigger, join_command,
    push_warning,
};
use super::{
    WindowsLive, approved_map, expand_env_vars, normalize_command, read_text_file, split_arguments,
    string, system_root,
};
use crate::providers::process::run_command;

/// Scans `Run`, `RunOnce` and policy Run registry values.
#[expect(
    clippy::too_many_lines,
    clippy::type_complexity,
    reason = "handles every Run/RunOnce hive and approval key from one registry table"
)]
pub(super) fn scan_run_keys(entries: &mut Vec<StartupEntry>) {
    let policies = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run";
    let user_approved = approved_map(
        CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
    );
    let machine_approved = approved_map(
        LOCAL_MACHINE,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
    );
    let machine_approved32 = approved_map(
        LOCAL_MACHINE,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
    );

    let specs: [(&str, &Key, &str, StartupSource, StartupScope, bool, bool); 8] = [
        (
            "HKCU",
            CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            StartupSource::RegistryRun,
            StartupScope::User,
            false,
            false,
        ),
        (
            "HKCU",
            CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
            StartupSource::RegistryRunOnce,
            StartupScope::User,
            false,
            false,
        ),
        (
            "HKLM",
            LOCAL_MACHINE,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            StartupSource::RegistryRun,
            StartupScope::Machine,
            false,
            false,
        ),
        (
            "HKLM",
            LOCAL_MACHINE,
            r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
            StartupSource::RegistryRunOnce,
            StartupScope::Machine,
            false,
            false,
        ),
        (
            "HKLM",
            LOCAL_MACHINE,
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
            StartupSource::RegistryRun,
            StartupScope::Machine,
            true,
            false,
        ),
        (
            "HKLM",
            LOCAL_MACHINE,
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce",
            StartupSource::RegistryRunOnce,
            StartupScope::Machine,
            true,
            false,
        ),
        (
            "HKCU",
            CURRENT_USER,
            policies,
            StartupSource::RegistryRun,
            StartupScope::User,
            false,
            true,
        ),
        (
            "HKLM",
            LOCAL_MACHINE,
            policies,
            StartupSource::RegistryRun,
            StartupScope::Machine,
            false,
            true,
        ),
    ];

    for (hive_name, hive, path, source, scope, is_32, advanced) in specs {
        let Ok(key) = hive.open(path) else {
            continue;
        };
        let Ok(values) = key.values() else {
            continue;
        };
        for (name, value) in values {
            let Ok(command) = String::try_from(value) else {
                continue;
            };
            let command = command.trim().to_owned();
            if name.trim().is_empty() || command.is_empty() {
                continue;
            }
            let normalized = normalize_command(&command);
            let program = windows_command_program(&normalized);
            let approved = match (scope, source, is_32) {
                (StartupScope::User, StartupSource::RegistryRun, _) => {
                    user_approved.get(&name.to_ascii_lowercase())
                }
                (StartupScope::Machine, StartupSource::RegistryRun, true) => {
                    machine_approved32.get(&name.to_ascii_lowercase())
                }
                (StartupScope::Machine, StartupSource::RegistryRun, false) => {
                    machine_approved.get(&name.to_ascii_lowercase())
                }
                _ => None,
            };
            let state = approved.copied().unwrap_or(StartupState::Enabled);
            let mut entry = StartupEntry::new(
                format!("run:{}:{path}\\{name}", hive_name.to_ascii_lowercase()),
                name.clone(),
                source,
                scope,
                StartupTrigger::Login,
                format!("{hive_name}\\{path}\\{name}"),
                normalized,
            );
            entry.program = program;
            entry.state = state;
            entry.advanced = advanced;
            entry.can_toggle = source == StartupSource::RegistryRun && !advanced;
            entry.can_delete = true;
            entry.detail = match source {
                StartupSource::RegistryRunOnce => "runs once at next logon".to_owned(),
                _ if advanced => "policy Run value".to_owned(),
                _ => String::new(),
            };
            entries.push(entry.detect_orphan());
        }
    }
}

/// Resolves `.lnk` shortcuts in both Startup folders through the Windows Shell.
fn startup_shortcuts() -> BTreeMap<String, (String, String)> {
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dirs = @(
  (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup'),
  (Join-Path $env:PROGRAMDATA 'Microsoft\Windows\Start Menu\Programs\Startup')
)
$shell = New-Object -ComObject WScript.Shell
foreach ($dir in $dirs) {
  if (-not (Test-Path -LiteralPath $dir)) { continue }
  Get-ChildItem -LiteralPath $dir -Filter *.lnk -ErrorAction SilentlyContinue | ForEach-Object {
    try {
      $shortcut = $shell.CreateShortcut($_.FullName)
      if ($shortcut.TargetPath) {
        Write-Output ($_.FullName + "`t" + $shortcut.TargetPath + "`t" + $shortcut.Arguments)
      }
    } catch {}
  }
}
"#;
    let mut map = BTreeMap::new();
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
        return map;
    };
    if !output.status.success() {
        return map;
    }
    let text = crate::text::decode_console(&output.stdout);
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(path), Some(target)) = (parts.next(), parts.next()) else {
            continue;
        };
        let args = parts.next().unwrap_or_default().trim().to_owned();
        let (path, target) = (path.trim(), target.trim());
        if !path.is_empty() && !target.is_empty() {
            map.insert(path.to_ascii_lowercase(), (target.to_owned(), args));
        }
    }
    map
}

/// Scans both Startup folders and their `StartupApproved` state.
pub(super) fn scan_startup_folders(entries: &mut Vec<StartupEntry>, _warnings: &mut Vec<String>) {
    let shortcuts = startup_shortcuts();
    let user = std::env::var_os("APPDATA").map(PathBuf::from);
    let common = std::env::var_os("PROGRAMDATA").map(PathBuf::from);
    let user_approved = approved_map(
        CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
    );
    let machine_approved = approved_map(
        LOCAL_MACHINE,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
    );

    let folders = [
        (user, StartupScope::User, "user", &user_approved),
        (common, StartupScope::Machine, "common", &machine_approved),
    ];
    for (base, scope, label, approved) in folders {
        let Some(base) = base else { continue };
        let dir = base
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup");
        let Ok(read) = std::fs::read_dir(&dir) else {
            continue;
        };
        for item in read.flatten() {
            let path = item.path();
            if !path.is_file() {
                continue;
            }
            let file_name = item.file_name().to_string_lossy().into_owned();
            if file_name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let (program, command) = shortcuts
                .get(&path.to_string_lossy().to_ascii_lowercase())
                .map_or_else(
                    || {
                        let target = path.to_string_lossy().into_owned();
                        (target.clone(), target)
                    },
                    |(target, args)| {
                        let command = join_command(target, &split_arguments(args));
                        let program = expand_env_vars(target);
                        (program, command)
                    },
                );
            let name = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or(&file_name)
                .to_owned();
            let mut entry = StartupEntry::new(
                format!("startup-folder:{label}:{}", path.display()),
                name,
                StartupSource::StartupFolder,
                scope,
                StartupTrigger::Login,
                path.display().to_string(),
                command,
            );
            entry.program = Some(program);
            entry.state = approved
                .get(&file_name.to_ascii_lowercase())
                .copied()
                .unwrap_or(StartupState::Enabled);
            entry.can_toggle = true;
            entry.can_delete = true;
            entries.push(entry.detect_orphan());
        }
    }
}

/// Recursively collects files under a directory.
fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for item in read.flatten() {
        let path = item.path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// Scans Task Scheduler definitions via PowerShell, falling back to `System32\Tasks` XML files.
pub(super) fn scan_tasks(
    entries: &mut Vec<StartupEntry>,
    warnings: &mut Vec<String>,
    live: &WindowsLive,
) {
    if live.tasks_loaded {
        entries.extend(live.scheduled_tasks.iter().cloned());
        return;
    }
    let root = PathBuf::from(system_root()).join("System32").join("Tasks");
    let mut files = Vec::new();
    files_under(&root, &mut files);
    files.sort();
    let mut unreadable = 0usize;
    for file in files {
        let Some(text) = read_text_file(&file) else {
            unreadable += 1;
            continue;
        };
        let Some(task) = parse_task_xml(&text) else {
            continue;
        };
        let Ok(relative) = file.strip_prefix(&root) else {
            continue;
        };
        let relative = relative
            .components()
            .map(|component| component.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\\");
        let display = relative.trim_end_matches(".xml").to_owned();
        let normalized = normalize_command(&task.command);
        let program = windows_command_program(&normalized);
        let command = if task.arguments.is_empty() {
            normalized
        } else {
            format!("{normalized} {}", task.arguments)
        };
        let mut entry = StartupEntry::new(
            format!("task:{}", display.to_ascii_lowercase()),
            display.clone(),
            StartupSource::ScheduledTask,
            if task
                .user
                .as_deref()
                .is_some_and(|user| !user.eq_ignore_ascii_case("SYSTEM"))
            {
                StartupScope::User
            } else {
                StartupScope::Machine
            },
            task.trigger,
            format!("\\{display}"),
            command,
        );
        entry.program = program;
        entry.state = task.state;
        entry.hidden = task.hidden;
        entry.system = display.to_ascii_lowercase().starts_with("microsoft\\");
        entry.can_toggle = true;
        entry.can_stop = true;
        entry.can_start = true;
        entry.can_delete = true;
        entry.running = live.tasks.get(&display.to_ascii_lowercase()).copied();
        let mut details: Vec<String> = task.trigger_names.clone();
        if let Some(user) = task.user.as_deref() {
            details.push(format!("user {user}"));
        }
        if task.hidden {
            details.push("hidden task".to_owned());
        }
        entry.detail = details.join("; ");
        entries.push(entry.detect_orphan());
    }
    if unreadable > 0 {
        push_warning(
            warnings,
            format!(
                "{unreadable} scheduled task file(s) could not be read (administrator rights may be required)"
            ),
        );
    }
}

/// Scans auto-start and disabled services and drivers.
pub(super) fn scan_services(entries: &mut Vec<StartupEntry>, live: &WindowsLive) {
    let Ok(services) = LOCAL_MACHINE.open(r"SYSTEM\CurrentControlSet\Services") else {
        return;
    };
    let Ok(keys) = services.keys() else {
        return;
    };
    for name in keys {
        let Ok(key) = services.open(&name) else {
            continue;
        };
        let Ok(start) = key.get_u32("Start") else {
            continue;
        };
        if matches!(start, 3) || start > 4 {
            continue;
        }
        let Ok(service_type) = key.get_u32("Type") else {
            continue;
        };
        let is_driver = matches!(service_type & 0x0f, 0x01 | 0x02);
        let Some(image) = string(&key, "ImagePath") else {
            continue;
        };
        let normalized = normalize_command(&image);
        let program = windows_command_program(&normalized);
        let display = string(&key, "DisplayName")
            .filter(|value| !value.starts_with('@'))
            .map_or_else(|| name.clone(), |value| repair_cp1252_utf8(&value));
        let delayed = key
            .get_u32("DelayedAutostart")
            .is_ok_and(|value| value == 1);
        let start_label = match start {
            0 => "boot start",
            1 => "system start",
            2 if delayed => "automatic (delayed)",
            4 => "disabled",
            _ => "automatic",
        };
        let display_differs = display != name;
        let is_system = program.as_deref().is_some_and(|path| {
            path.to_ascii_lowercase()
                .contains(&format!("{}\\", system_root().to_ascii_lowercase()))
        });
        let mut entry = StartupEntry::new(
            format!("service:{}", name.to_ascii_lowercase()),
            display,
            if is_driver {
                StartupSource::Driver
            } else {
                StartupSource::Service
            },
            StartupScope::Machine,
            StartupTrigger::Boot,
            format!(r"HKLM\SYSTEM\CurrentControlSet\Services\{name}"),
            normalized,
        );
        entry.program = program;
        entry.state = if start == 4 {
            StartupState::Disabled
        } else {
            StartupState::Enabled
        };
        entry.system = is_system;
        entry.can_toggle = true;
        entry.can_stop = !is_driver;
        entry.can_start = !is_driver;
        entry.can_delete = true;
        entry.running = if is_driver {
            None
        } else {
            live.services.get(&name.to_ascii_lowercase()).copied()
        };
        entry.detail = format!(
            "{}; {}{}",
            start_label,
            if is_driver { "driver" } else { "service" },
            if display_differs {
                format!("; key {name}")
            } else {
                String::new()
            }
        );
        entries.push(entry.detect_orphan());
    }
}
