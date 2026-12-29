//! Dead per-user Windows file-association handlers as cleanup leftovers.

use super::{Leftover, LeftoverOutcome};
#[cfg(windows)]
use super::{LeftoverKind, LeftoverRisk};

/// Scans dead per-user `ProgID`s; empty outside Windows.
pub(crate) fn scan() -> Vec<Leftover> {
    #[cfg(windows)]
    {
        crate::associations::report()
            .orphaned
            .into_iter()
            .map(|item| {
                let path_text = item.executable.display().to_string();
                let detail = format!(
                    "File association {} points to missing {}",
                    item.prog_id, path_text
                );
                let reason = format!("Handler executable does not exist: {path_text}");
                Leftover {
                    id: format!("association:{}", item.prog_id),
                    kind: LeftoverKind::OrphanedAssociation,
                    name: item.prog_id.clone(),
                    detail: detail.clone(),
                    path: None,
                    reason: reason.clone(),
                    size_bytes: 0,
                    risk: LeftoverRisk::Safe,
                    detail_message: Some(
                        crate::i18n::TextMessage::new(
                            "leftover.detail.orphanedAssociation",
                            detail,
                        )
                        .with_param("progId", item.prog_id)
                        .with_param("path", path_text.clone()),
                    ),
                    reason_message: Some(
                        crate::i18n::TextMessage::new(
                            "leftover.reason.orphanedAssociation",
                            reason,
                        )
                        .with_param("path", path_text),
                    ),
                }
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Removes one dead per-user `ProgID` after exporting it to quarantine.
pub(crate) fn clean(id: &str) -> Result<LeftoverOutcome, String> {
    #[cfg(windows)]
    {
        use std::time::Duration;

        use crate::providers::process::run_command;

        let item = scan()
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| "leftover was not found; refresh the list".to_owned())?;
        let prog_id = id
            .strip_prefix("association:")
            .ok_or_else(|| "unknown leftover".to_owned())?;
        let key = format!(r"HKCU\Software\Classes\{prog_id}");
        let mut session =
            crate::quarantine::Session::new(&item.name).map_err(|error| error.to_string())?;
        let (export_path, stored) = session.registry_export_path();
        let export_text = export_path.to_string_lossy().into_owned();
        let exported = run_command(
            "reg",
            &["export", &key, &export_text, "/y"],
            Duration::from_secs(10),
        )
        .map_err(|error| format!("cannot export association key {key}: {error}"))?;
        if !exported.status.success() {
            return Err(format!(
                "cannot export association key {key}: {}",
                crate::text::decode_console(&exported.stderr).trim()
            ));
        }
        session.record_registry(&key, stored);
        session.finish().map_err(|error| error.to_string())?;
        let output = run_command("reg", &["delete", &key, "/f"], Duration::from_secs(10))
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            Ok(LeftoverOutcome {
                name: item.name,
                removed_paths: Vec::new(),
                removed_registry_keys: vec![key],
                removed_packages: Vec::new(),
                notes: vec!["Moved to quarantine; cpc undo restores the registry key".to_owned()],
                warnings: Vec::new(),
            })
        } else {
            Err(format!(
                "cannot delete association key {key}: {}",
                crate::text::decode_console(&output.stderr).trim()
            ))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = id;
        Err("file association cleanup is only available on Windows".to_owned())
    }
}
