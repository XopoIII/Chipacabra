//! macOS cleanup for orphaned `LaunchAgents` and `LaunchDaemons`.

use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::leftovers::{LeftoverOutcome, quarantine_remove};
use crate::privilege::{admin_error_message, run_admin_command, shell_quote};

use super::scan;

/// Removes one orphaned launchd plist, asking for administrator rights when needed.
pub(super) fn clean_macos(id: &str) -> Result<LeftoverOutcome, String> {
    let item = scan()
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| "leftover was not found; refresh the list".to_owned())?;
    let Some(path) = item.path.clone() else {
        return Err("leftover has no path".to_owned());
    };
    remove_item(&item.name, &path)?;
    Ok(LeftoverOutcome {
        name: item.name,
        removed_paths: vec![path],
        removed_registry_keys: Vec::new(),
        removed_packages: Vec::new(),
        notes: Vec::new(),
        warnings: Vec::new(),
    })
}

/// Quarantines a user-owned file or removes a root-owned one with admin rights.
///
/// A failed quarantine keeps the file in place; there is no silent permanent
/// deletion fallback for user-owned autostart entries.
fn remove_item(name: &str, path: &Path) -> Result<(), String> {
    let root_owned = std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.uid() == 0);
    if root_owned {
        return remove_with_admin(path);
    }
    quarantine_remove(name, path)
        .map_err(|error| format!("cannot quarantine {}: {error}; item kept", path.display()))
}

/// Deletes a protected file through the elevated macOS runner.
fn remove_with_admin(path: &Path) -> Result<(), String> {
    remove_many_with_admin(&[path.to_path_buf()])
}

/// Deletes one or more protected files in a single elevated macOS command.
pub(crate) fn remove_many_with_admin(paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let quoted: Vec<String> = paths
        .iter()
        .map(|path| shell_quote(&path.to_string_lossy()))
        .collect();
    let command = format!("/bin/rm -f -- {}", quoted.join(" "));
    let output =
        run_admin_command(&command, Duration::from_mins(2)).map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(admin_error_message(&output, "rm"));
    }
    for path in paths {
        if std::fs::symlink_metadata(path).is_ok() {
            return Err(format!(
                "administrator command did not remove {}",
                path.display()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::clean_macos;

    #[test]
    fn reports_unknown_autostart_ids() {
        let error = clean_macos("autostart:/nonexistent/missing.plist")
            .expect_err("missing leftover is rejected");
        assert!(error.contains("leftover was not found"));
    }
}
