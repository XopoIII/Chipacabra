//! Windows autostart deletion with registry backups and service warnings.

use std::path::PathBuf;

use super::super::{StartupEntry, StartupScope, StartupSource};
use super::actions::{elevated, ps, run_checked, service_name, task_full_name};
use super::system_root;
use crate::autostart::actions::ActionOutcome;

/// Registry target for deletion: a whole key or one value.
enum RegistryTarget {
    Key(String),
    Value(String, String),
}

/// Infers the registry target represented by an entry.
fn registry_target(entry: &StartupEntry) -> Option<RegistryTarget> {
    match entry.source {
        StartupSource::RegistryRun | StartupSource::RegistryRunOnce => {
            let suffix = format!("\\{}", entry.name);
            let key = entry.location.strip_suffix(&suffix)?.to_owned();
            Some(RegistryTarget::Value(key, entry.name.clone()))
        }
        StartupSource::Winlogon => {
            let value = entry.location.rsplit('\\').next()?.to_owned();
            let hive = if matches!(value.as_str(), "Load" | "Run") {
                "HKCU"
            } else {
                "HKLM"
            };
            let path = if matches!(value.as_str(), "Load" | "Run") {
                r"Software\Microsoft\Windows NT\CurrentVersion\Windows"
            } else {
                r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon"
            };
            Some(RegistryTarget::Value(format!(r"{hive}\{path}"), value))
        }
        StartupSource::ActiveSetup => Some(RegistryTarget::Key(entry.location.clone())),
        StartupSource::AppInit => Some(RegistryTarget::Value(
            entry.location.clone(),
            "AppInit_DLLs".to_owned(),
        )),
        StartupSource::ImageHijack => Some(RegistryTarget::Value(
            entry.location.clone(),
            "Debugger".to_owned(),
        )),
        StartupSource::ShellExtension => {
            if entry.id.starts_with("shell:bho:") || entry.id.starts_with("shell:overlay:") {
                Some(RegistryTarget::Key(entry.location.clone()))
            } else {
                let (key, name) = entry.location.rsplit_once('\\')?;
                Some(RegistryTarget::Value(key.to_owned(), name.to_owned()))
            }
        }
        _ => None,
    }
}

/// Exports and deletes one registry value or key with a quarantine backup.
fn delete_registry_entry(
    entry: &StartupEntry,
    session: &mut crate::quarantine::Session,
    outcome: &mut ActionOutcome,
) -> Result<(), String> {
    let Some(target) = registry_target(entry) else {
        return Err("unsupported registry autostart source".to_owned());
    };
    let (backup_key, value_name) = match &target {
        RegistryTarget::Key(key) => (key.clone(), None),
        RegistryTarget::Value(key, name) => (key.clone(), Some(name.clone())),
    };
    let machine = backup_key.starts_with("HKLM\\");
    let (export_path, stored) = session.registry_export_path();
    let export_text = export_path.display().to_string();
    if machine {
        elevated(&format!(
            "& reg.exe export {} {} /y | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'reg export failed' }}",
            ps(&backup_key),
            ps(&export_text)
        ))?;
    } else {
        run_checked("reg", &["export", &backup_key, &export_text, "/y"])?;
    }
    session.record_registry(&backup_key, stored);
    let delete_result = if machine {
        let command = match &value_name {
            Some(name) => format!(
                "& reg.exe delete {} /v {} /f | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'reg delete failed' }}",
                ps(&backup_key),
                ps(name)
            ),
            None => format!(
                "& reg.exe delete {} /f | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'reg delete failed' }}",
                ps(&backup_key)
            ),
        };
        elevated(&command).map(|_| ())
    } else {
        let mut args = vec!["delete", backup_key.as_str()];
        if let Some(name) = &value_name {
            args.extend(["/v", name.as_str()]);
        }
        args.push("/f");
        run_checked("reg", &args).map(|_| ())
    };
    delete_result?;
    outcome
        .removed_registry_keys
        .push(if let Some(name) = value_name {
            format!("{backup_key}\\{name}")
        } else {
            backup_key
        });
    Ok(())
}

/// Deletes the entry registration with a quarantine backup.
pub(super) fn delete_entry(entry: &StartupEntry) -> Result<ActionOutcome, String> {
    let mut session = crate::quarantine::Session::new(&entry.name)
        .map_err(|error| format!("cannot create quarantine session: {error}"))?;
    let mut outcome = ActionOutcome::default();
    match entry.source {
        StartupSource::RegistryRun
        | StartupSource::RegistryRunOnce
        | StartupSource::Winlogon
        | StartupSource::ActiveSetup
        | StartupSource::AppInit
        | StartupSource::ImageHijack
        | StartupSource::ShellExtension => {
            delete_registry_entry(entry, &mut session, &mut outcome)?;
        }
        StartupSource::StartupFolder => {
            let path = PathBuf::from(&entry.location);
            if !path.is_file() {
                return Err("startup file no longer exists".to_owned());
            }
            let machine = entry.scope == StartupScope::Machine;
            if machine {
                let (destination, stored) = session.file_path_for(&path);
                elevated(&format!(
                    "Copy-Item -LiteralPath {} -Destination {} -Force -ErrorAction Stop; Remove-Item -LiteralPath {} -Force -ErrorAction Stop",
                    ps(&path.display().to_string()),
                    ps(&destination.display().to_string()),
                    ps(&path.display().to_string())
                ))?;
                session.record_file(&path, stored);
            } else {
                session
                    .quarantine_path(&path)
                    .map_err(|error| format!("cannot quarantine {}: {error}", path.display()))?;
            }
            outcome.removed_paths.push(path);
        }
        StartupSource::ScheduledTask => {
            let full = task_full_name(&entry.name);
            let xml = if entry.scope == StartupScope::Machine {
                elevated(&format!(
                    "& schtasks.exe /Query /TN {} /XML | Out-String",
                    ps(&full)
                ))?
            } else {
                run_checked("schtasks", &["/Query", "/TN", &full, "/XML"])?
            };
            let task_file = PathBuf::from(system_root())
                .join("System32")
                .join("Tasks")
                .join(entry.name.replace('\\', std::path::MAIN_SEPARATOR_STR));
            let (destination, stored) = session.file_path_for(&task_file);
            std::fs::write(&destination, xml.as_bytes())
                .map_err(|error| format!("cannot write task backup: {error}"))?;
            session.record_file(&task_file, stored);
            if entry.scope == StartupScope::Machine {
                elevated(&format!(
                    "& schtasks.exe /Delete /TN {} /F | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'schtasks delete failed' }}",
                    ps(&full)
                ))?;
            } else {
                run_checked("schtasks", &["/Delete", "/TN", &full, "/F"])?;
            }
            outcome.removed_paths.push(task_file);
        }
        StartupSource::Service | StartupSource::Driver => {
            let name = service_name(entry);
            let key = format!(r"HKLM\SYSTEM\CurrentControlSet\Services\{name}");
            let (export_path, stored) = session.registry_export_path();
            let export_text = export_path.display().to_string();
            elevated(&format!(
                "& reg.exe export {} {} /y | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'reg export failed' }}",
                ps(&key),
                ps(&export_text)
            ))?;
            session.record_registry(&key, stored);
            elevated(&format!(
                "$ErrorActionPreference = 'Continue'; & sc.exe stop {} | Out-Null; & sc.exe delete {} | Out-Null; if ($LASTEXITCODE -ne 0) {{ throw 'sc delete failed' }}",
                ps(&name),
                ps(&name)
            ))?;
            outcome.removed_registry_keys.push(key);
            outcome.warnings.push(format!(
                "deleted service {name}; a reboot may be required to finish removal"
            ));
        }
        _ => return Err("deletion is not supported for this source".to_owned()),
    }
    outcome.quarantine_id = session.finish().map_err(|error| error.to_string())?;
    Ok(outcome)
}
