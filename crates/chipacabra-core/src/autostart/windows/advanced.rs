//! Windows Winlogon, Active Setup, `AppInit`, IFEO, WMI and shell extension sources.

use std::path::Path;
use std::time::Duration;

use windows_registry::{CLASSES_ROOT, CURRENT_USER, LOCAL_MACHINE};

use super::super::windows_parse::parse_wmi_subscriptions;
use super::super::windows_tasks::windows_command_program;
use super::super::{StartupEntry, StartupScope, StartupSource, StartupTrigger};
use super::{default_string, expand_env_vars, normalize_command, string, system_root};
use crate::providers::process::run_command;

/// Scans Winlogon shell/userinit and legacy Windows load/run values.
pub(super) fn scan_winlogon(entries: &mut Vec<StartupEntry>) {
    let key_path = r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon";
    if let Ok(key) = LOCAL_MACHINE.open(key_path) {
        let default_userinit = format!(
            "{}\\system32\\userinit.exe,",
            system_root().to_ascii_lowercase()
        );
        if let Some(shell) = string(&key, "Shell")
            && !shell.eq_ignore_ascii_case("explorer.exe")
        {
            entries.push(winlogon_entry(
                "Shell",
                "Winlogon Shell",
                key_path,
                &shell,
                StartupTrigger::Login,
            ));
        }
        if let Some(userinit) = string(&key, "Userinit")
            && !userinit.eq_ignore_ascii_case(&default_userinit)
            && !userinit.eq_ignore_ascii_case("userinit.exe,")
        {
            entries.push(winlogon_entry(
                "Userinit",
                "Winlogon Userinit",
                key_path,
                &userinit,
                StartupTrigger::Login,
            ));
        }
        for (value, label) in [
            ("AppSetup", "Winlogon AppSetup"),
            ("TaskMan", "Winlogon TaskMan"),
        ] {
            if let Some(command) = string(&key, value) {
                entries.push(winlogon_entry(
                    value,
                    label,
                    key_path,
                    &command,
                    StartupTrigger::Login,
                ));
            }
        }
    }
    let legacy_path = r"Software\Microsoft\Windows NT\CurrentVersion\Windows";
    if let Ok(key) = CURRENT_USER.open(legacy_path) {
        for (value, label, trigger) in [
            ("Load", "Windows Load", StartupTrigger::Login),
            ("Run", "Windows Run", StartupTrigger::Login),
        ] {
            if let Some(command) = string(&key, value) {
                entries.push(winlogon_entry(value, label, legacy_path, &command, trigger));
            }
        }
    }
}

/// Builds an advanced Winlogon/legacy entry.
fn winlogon_entry(
    value: &str,
    label: &str,
    key_path: &str,
    command: &str,
    trigger: StartupTrigger,
) -> StartupEntry {
    let normalized = normalize_command(command);
    let mut entry = StartupEntry::new(
        format!("winlogon:{value}"),
        label.to_owned(),
        StartupSource::Winlogon,
        if value == "Load" || value == "Run" {
            StartupScope::User
        } else {
            StartupScope::Machine
        },
        trigger,
        format!(r"Registry\{key_path}\{value}"),
        normalized.clone(),
    );
    entry.program = windows_command_program(&normalized);
    entry.advanced = true;
    entry.hidden = true;
    entry.can_delete = true;
    entry.detail = format!("value {value}");
    entry.detect_orphan()
}

/// Scans Active Setup `StubPath` entries.
pub(super) fn scan_active_setup(entries: &mut Vec<StartupEntry>) {
    let path = r"Software\Microsoft\Active Setup\Installed Components";
    let wow_path = r"Software\WOW6432Node\Microsoft\Active Setup\Installed Components";
    let specs = [
        ("HKCU", CURRENT_USER, path, StartupScope::User),
        ("HKLM", LOCAL_MACHINE, path, StartupScope::Machine),
        ("HKLM", LOCAL_MACHINE, wow_path, StartupScope::Machine),
    ];
    for (hive_name, hive, path, scope) in specs {
        let Ok(key) = hive.open(path) else {
            continue;
        };
        let Ok(subkeys) = key.keys() else {
            continue;
        };
        for name in subkeys {
            let Ok(component) = key.open(&name) else {
                continue;
            };
            let Some(command) = string(&component, "StubPath") else {
                continue;
            };
            let normalized = normalize_command(&command);
            let display = default_string(&component).unwrap_or_else(|| name.clone());
            let mut entry = StartupEntry::new(
                format!("active-setup:{}:{name}", hive_name.to_ascii_lowercase()),
                display,
                StartupSource::ActiveSetup,
                scope,
                StartupTrigger::Login,
                format!(r"{hive_name}\{path}\{name}"),
                normalized.clone(),
            );
            entry.program = windows_command_program(&normalized);
            entry.advanced = true;
            entry.hidden = true;
            entry.can_delete = true;
            entry.detail = format!("Active Setup component {name}");
            entries.push(entry.detect_orphan());
        }
    }
}

/// Scans `AppInit_DLLs` injection values.
pub(super) fn scan_appinit(entries: &mut Vec<StartupEntry>) {
    let paths = [
        r"Software\Microsoft\Windows NT\CurrentVersion\Windows",
        r"Software\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Windows",
    ];
    for path in paths {
        let Ok(key) = LOCAL_MACHINE.open(path) else {
            continue;
        };
        let dlls = string(&key, "AppInit_DLLs").unwrap_or_default();
        let loaded = key
            .get_u32("LoadAppInit_DLLs")
            .is_ok_and(|value| value != 0);
        if dlls.is_empty() || !loaded {
            continue;
        }
        let first = dlls
            .split([',', ' '])
            .map(str::trim)
            .find(|part| !part.is_empty())
            .unwrap_or(&dlls);
        let normalized = normalize_command(&dlls);
        let mut entry = StartupEntry::new(
            format!("appinit:{path}"),
            "AppInit_DLLs",
            StartupSource::AppInit,
            StartupScope::Machine,
            StartupTrigger::Shell,
            format!(r"HKLM\{path}"),
            normalized,
        );
        entry.program = Some(expand_env_vars(first));
        entry.advanced = true;
        entry.hidden = true;
        entry.can_delete = true;
        entry.detail = format!("DLLs: {dlls}");
        entries.push(entry);
    }
}

/// Scans `Image File Execution Options` debugger hijacks.
pub(super) fn scan_ifeo(entries: &mut Vec<StartupEntry>) {
    let paths = [
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Image File Execution Options",
    ];
    for path in paths {
        let Ok(key) = LOCAL_MACHINE.open(path) else {
            continue;
        };
        let Ok(subkeys) = key.keys() else {
            continue;
        };
        for name in subkeys {
            let Ok(frame) = key.open(&name) else {
                continue;
            };
            let Some(debugger) = string(&frame, "Debugger") else {
                continue;
            };
            let normalized = normalize_command(&debugger);
            let mut entry = StartupEntry::new(
                format!("ifeo:{name}"),
                format!("IFEO: {name}"),
                StartupSource::ImageHijack,
                StartupScope::Machine,
                StartupTrigger::OnDemand,
                format!(r"HKLM\{path}\{name}"),
                normalized.clone(),
            );
            entry.program = windows_command_program(&normalized);
            entry.advanced = true;
            entry.hidden = true;
            entry.can_delete = true;
            entry.detail = format!("debugger for {name}");
            entries.push(entry.detect_orphan());
        }
    }
}

/// Queries permanent WMI event subscriptions.
pub(super) fn scan_wmi(entries: &mut Vec<StartupEntry>, _warnings: &mut Vec<String>) {
    const SCRIPT: &str = r"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
$filters = @(Get-CimInstance -Namespace root/subscription -ClassName __EventFilter | Select-Object Name, Query)
$consumers = @(Get-CimInstance -Namespace root/subscription -ClassName __EventConsumer | Select-Object Name, @{n='Kind';e={$_.CimClass.CimClassName}}, CommandLineTemplate, ScriptText)
$bindings = @(Get-CimInstance -Namespace root/subscription -ClassName __FilterToConsumerBinding | ForEach-Object { @{ Filter = if ($_.Filter) { [string]$_.Filter.Name } else { '' }; Consumer = if ($_.Consumer) { [string]$_.Consumer.Name } else { '' } } })
@{ filters = $filters; consumers = $consumers; bindings = $bindings } | ConvertTo-Json -Depth 4 -Compress
";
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
        return;
    };
    if !output.status.success() {
        return;
    }
    let text = crate::text::decode_console(&output.stdout);
    entries.extend(parse_wmi_subscriptions(&text));
}

/// Resolves a COM CLSID to its `InprocServer32` DLL path.
fn resolve_clsid(raw: &str) -> Option<String> {
    let clsid = raw.trim().trim_matches('{').trim_matches('}');
    if clsid.is_empty() {
        return None;
    }
    let path = format!(r"CLSID\{{{clsid}}}\InprocServer32");
    let key = CLASSES_ROOT.open(path).ok()?;
    default_string(&key).map(|dll| expand_env_vars(&dll))
}

/// Scans common shell extension registration points.
#[expect(
    clippy::too_many_lines,
    reason = "enumerates all supported shell extension registration points"
)]
pub(super) fn scan_shell_extensions(entries: &mut Vec<StartupEntry>) {
    // Browser Helper Objects.
    for (hive_name, hive, scope) in [
        ("HKLM", LOCAL_MACHINE, StartupScope::Machine),
        ("HKCU", CURRENT_USER, StartupScope::User),
    ] {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Browser Helper Objects";
        if let Ok(key) = hive.open(path)
            && let Ok(subkeys) = key.keys()
        {
            for clsid in subkeys {
                let dll = resolve_clsid(&clsid);
                let mut entry = StartupEntry::new(
                    format!("shell:bho:{hive_name}:{clsid}"),
                    dll.as_deref()
                        .and_then(|dll| Path::new(dll).file_stem())
                        .and_then(|stem| stem.to_str())
                        .map_or_else(|| format!("BHO {clsid}"), str::to_owned),
                    StartupSource::ShellExtension,
                    scope,
                    StartupTrigger::Shell,
                    format!(r"{hive_name}\{path}\{clsid}"),
                    dll.clone().unwrap_or_else(|| clsid.clone()),
                );
                entry.program = dll;
                entry.advanced = true;
                entry.can_delete = true;
                entry.detail = format!("Browser Helper Object {clsid}");
                entries.push(entry.detect_orphan());
            }
        }
        // Shell icon overlay identifiers.
        let overlay_path =
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\ShellIconOverlayIdentifiers";
        if let Ok(key) = hive.open(overlay_path)
            && let Ok(subkeys) = key.keys()
        {
            for name in subkeys {
                let Ok(overlay) = key.open(&name) else {
                    continue;
                };
                let Some(clsid) = default_string(&overlay) else {
                    continue;
                };
                let dll = resolve_clsid(&clsid);
                let mut entry = StartupEntry::new(
                    format!("shell:overlay:{hive_name}:{name}"),
                    format!("Overlay icon {}", name.trim()),
                    StartupSource::ShellExtension,
                    scope,
                    StartupTrigger::Shell,
                    format!(r"{hive_name}\{overlay_path}\{name}"),
                    dll.clone().unwrap_or_else(|| clsid.clone()),
                );
                entry.program = dll;
                entry.advanced = true;
                entry.can_delete = true;
                entry.detail = format!("shell icon overlay {clsid}");
                entries.push(entry.detect_orphan());
            }
        }
    }
    // Shell service object delay load and shell execute hooks.
    let value_sources = [
        (
            LOCAL_MACHINE,
            "HKLM",
            StartupScope::Machine,
            r"Software\Microsoft\Windows\CurrentVersion\ShellServiceObjectDelayLoad",
            "Shell service object",
        ),
        (
            LOCAL_MACHINE,
            "HKLM",
            StartupScope::Machine,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\ShellExecuteHooks",
            "Shell execute hook",
        ),
        (
            LOCAL_MACHINE,
            "HKLM",
            StartupScope::Machine,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\SharedTaskScheduler",
            "Shared task scheduler",
        ),
    ];
    for (hive, hive_name, scope, path, label) in value_sources {
        let Ok(key) = hive.open(path) else {
            continue;
        };
        let Ok(values) = key.values() else {
            continue;
        };
        for (name, value) in values {
            let Ok(clsid) = String::try_from(value) else {
                continue;
            };
            let clsid = clsid.trim().trim_matches('"').to_owned();
            if clsid.is_empty() {
                continue;
            }
            let dll = resolve_clsid(&clsid);
            let display = if name.trim().is_empty() {
                format!("{label} {clsid}")
            } else {
                name.clone()
            };
            let mut entry = StartupEntry::new(
                format!("shell:{path}:{name}"),
                display,
                StartupSource::ShellExtension,
                scope,
                StartupTrigger::Shell,
                format!(r"{hive_name}\{path}\{name}"),
                dll.clone().unwrap_or_else(|| clsid.clone()),
            );
            entry.program = dll;
            entry.advanced = true;
            entry.can_delete = true;
            entry.detail = format!("{label} {clsid}");
            entries.push(entry.detect_orphan());
        }
    }
}
