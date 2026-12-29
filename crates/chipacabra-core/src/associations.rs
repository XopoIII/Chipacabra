//! Read-only Windows file-association diagnostics and dead handler detection.
//!
//! The scanner never writes `UserChoice` or changes default handlers. It only
//! inspects per-user extension handlers and reports dead per-user `ProgID`s that
//! can be quarantined as leftovers.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Why an association handler looks broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssociationIssue {
    /// The `ProgID` registered for the extension no longer exists.
    MissingProgId,
    /// The `ProgID` exists but has no `shell\open\command`.
    MissingCommand,
    /// The registered command points to a missing executable.
    MissingExecutable,
}

/// One effective per-user file-association handler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationHandler {
    /// File extension with leading dot, for example `.md`.
    pub extension: String,
    /// Effective `ProgID` from the user's `UserChoice`.
    pub prog_id: String,
    /// Registered executable extracted from the open command, when parsed.
    pub executable: Option<PathBuf>,
    /// Raw open command when registered.
    pub command: Option<String>,
    /// Whether the executable currently exists on disk.
    pub executable_exists: bool,
    /// Problem found with this handler, when any.
    pub issue: Option<AssociationIssue>,
}

/// A per-user `ProgID` whose command points to a missing executable and which
/// is not referenced by any current `UserChoice`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrphanedAssociation {
    /// `ProgID` key name.
    pub prog_id: String,
    /// Full registry key path suitable for `reg export` / `reg delete`.
    pub key_path: String,
    /// Registered open command.
    pub command: String,
    /// Missing executable path parsed from the command.
    pub executable: PathBuf,
}

/// Result of one read-only association scan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationReport {
    /// Effective per-user handlers sorted by extension.
    pub handlers: Vec<AssociationHandler>,
    /// Dead per-user `ProgID`s sorted by `ProgID`.
    pub orphaned: Vec<OrphanedAssociation>,
}

impl AssociationReport {
    /// Number of handlers with a detected issue.
    #[must_use]
    pub fn issue_count(&self) -> usize {
        self.handlers
            .iter()
            .filter(|handler| handler.issue.is_some())
            .count()
    }
}

/// Scans current-user file associations without modifying the registry.
#[must_use]
pub fn report() -> AssociationReport {
    #[cfg(windows)]
    {
        report_windows()
    }
    #[cfg(not(windows))]
    {
        AssociationReport::default()
    }
}

/// Extracts an executable path from a Windows shell open command.
#[cfg(any(windows, test))]
pub(crate) fn executable_from_command(command: &str) -> Option<PathBuf> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return None;
    }
    let raw = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("").trim()
    } else {
        let lower = trimmed.to_ascii_lowercase();
        if let Some(position) = lower.find(".exe") {
            trimmed.get(..position + 4).unwrap_or(trimmed).trim()
        } else {
            trimmed.split_whitespace().next().unwrap_or("").trim()
        }
    };
    if raw.is_empty() {
        return None;
    }
    let expanded = expand_env(raw);
    let path = PathBuf::from(&expanded);
    let bytes = expanded.as_bytes();
    let windows_drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    (windows_drive || path.is_absolute()).then_some(path)
}

/// Expands `%VAR%` environment references case-insensitively.
#[cfg(any(windows, test))]
fn expand_env(text: &str) -> String {
    let mut expanded = text.to_owned();
    let mut guard = 0;
    while let Some(start) = expanded.find('%') {
        guard += 1;
        if guard > 32 {
            break;
        }
        let Some(offset) = expanded[start + 1..].find('%') else {
            break;
        };
        let end = start + 1 + offset;
        let name = expanded[start + 1..end].to_owned();
        let value = std::env::vars()
            .find_map(|(key, value)| key.eq_ignore_ascii_case(&name).then_some(value));
        if let Some(value) = value {
            expanded.replace_range(start..=end, &value);
        } else {
            break;
        }
    }
    expanded
}

#[cfg(windows)]
fn report_windows() -> AssociationReport {
    use std::collections::BTreeSet;

    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

    const FILE_EXTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts";

    let mut handlers = Vec::new();
    let mut referenced: BTreeSet<String> = BTreeSet::new();

    if let Ok(ext_root) = CURRENT_USER.open(FILE_EXTS) {
        let mut extensions: Vec<String> = match ext_root.keys() {
            Ok(keys) => keys.collect(),
            Err(_) => Vec::new(),
        };
        extensions.sort();
        for extension in extensions {
            let Ok(ext_key) = ext_root.open(&extension) else {
                continue;
            };
            let Ok(choice) = ext_key.open("UserChoice") else {
                continue;
            };
            let Some(prog_id) = choice
                .get_string("ProgId")
                .ok()
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
            else {
                continue;
            };
            referenced.insert(prog_id.to_ascii_lowercase());
            let (command, prog_id_found) = resolve_command(&prog_id, CURRENT_USER, LOCAL_MACHINE);
            let executable = command.as_deref().and_then(executable_from_command);
            let executable_exists = executable.as_ref().is_some_and(|path| path.is_file());
            let system_managed = prog_id.starts_with("AppX") || prog_id.starts_with("Windows.");
            let issue = if system_managed {
                None
            } else if !prog_id_found {
                Some(AssociationIssue::MissingProgId)
            } else if command.is_none() {
                Some(AssociationIssue::MissingCommand)
            } else if !executable_exists {
                Some(AssociationIssue::MissingExecutable)
            } else {
                None
            };
            handlers.push(AssociationHandler {
                extension,
                prog_id,
                executable,
                command,
                executable_exists,
                issue,
            });
        }
    }

    let orphaned = collect_orphaned(&referenced);
    AssociationReport { handlers, orphaned }
}

/// Finds dead per-user `ProgID`s not referenced by any current `UserChoice`.
#[cfg(windows)]
fn collect_orphaned(referenced: &std::collections::BTreeSet<String>) -> Vec<OrphanedAssociation> {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

    const CLASSES: &str = r"Software\Classes";

    let Ok(classes) = CURRENT_USER.open(CLASSES) else {
        return Vec::new();
    };
    let mut prog_ids: Vec<String> = match classes.keys() {
        Ok(keys) => keys.collect(),
        Err(_) => return Vec::new(),
    };
    prog_ids.sort();
    let mut orphaned = Vec::new();
    for prog_id in prog_ids {
        if prog_id.starts_with('.') || referenced.contains(&prog_id.to_ascii_lowercase()) {
            continue;
        }
        let Ok(prog_key) = classes.open(&prog_id) else {
            continue;
        };
        let Ok(command_key) = prog_key.open(r"shell\open\command") else {
            continue;
        };
        let Ok(command) = command_key.get_string("") else {
            continue;
        };
        let command = command.trim().to_owned();
        let Some(executable) = executable_from_command(&command) else {
            continue;
        };
        if executable.is_file() {
            continue;
        }
        // A working machine-wide handler under HKLM:Classes keeps the ProgID alive.
        if let Ok(machine_key) =
            LOCAL_MACHINE.open(format!(r"{CLASSES}\{prog_id}\shell\open\command"))
            && let Ok(machine_command) = machine_key.get_string("")
            && executable_from_command(&machine_command).is_some_and(|path| path.is_file())
        {
            continue;
        }
        orphaned.push(OrphanedAssociation {
            key_path: format!(r"HKCU\{CLASSES}\{prog_id}"),
            prog_id,
            command,
            executable,
        });
    }
    orphaned.sort_by(|left, right| {
        left.prog_id
            .to_ascii_lowercase()
            .cmp(&right.prog_id.to_ascii_lowercase())
            .then_with(|| left.prog_id.cmp(&right.prog_id))
    });
    orphaned
}

/// Resolves the open command of `prog_id` from HKCU then HKLM classes.
#[cfg(windows)]
fn resolve_command(
    prog_id: &str,
    current_user: &windows_registry::Key,
    local_machine: &windows_registry::Key,
) -> (Option<String>, bool) {
    for hive in [current_user, local_machine] {
        let Ok(prog_key) = hive.open(format!(r"Software\Classes\{prog_id}")) else {
            continue;
        };
        let Ok(command_key) = prog_key.open(r"shell\open\command") else {
            return (None, true);
        };
        let command = command_key
            .get_string("")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        return (command, true);
    }
    (None, false)
}

#[cfg(test)]
mod tests {
    use super::executable_from_command;
    use std::path::PathBuf;

    #[test]
    fn parses_quoted_and_unquoted_commands() {
        assert_eq!(
            executable_from_command(r#""C:\Program Files\App\app.exe" "%1""#),
            Some(PathBuf::from(r"C:\Program Files\App\app.exe"))
        );
        assert_eq!(
            executable_from_command(r"C:\Apps\app.exe --open %1"),
            Some(PathBuf::from(r"C:\Apps\app.exe"))
        );
        assert_eq!(executable_from_command("notepad.exe %1"), None);
        assert_eq!(executable_from_command(""), None);
    }

    #[test]
    fn expands_environment_variables_in_commands() {
        let command = r#""%SystemRoot%\System32\notepad.exe" "%1""#;
        let parsed = executable_from_command(command);
        if let Ok(root) = std::env::var("SystemRoot") {
            assert_eq!(
                parsed,
                Some(PathBuf::from(root).join("System32").join("notepad.exe"))
            );
        } else {
            assert!(parsed.is_none());
        }
    }
}
