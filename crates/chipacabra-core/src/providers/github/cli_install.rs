//! Replacing a standalone CLI executable from a GitHub release asset.

use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::config::AppRule;
use crate::model::AppUpdate;
use crate::progress::{InstallStage, ProgressEvent, ProgressSink};
use crate::providers::ProviderError;
use crate::providers::process::{ProcessEvent, run_observed};

use super::Github;
use super::assets::verify_sha256;
use super::cli_assets::{has_suffix, select_cli_asset};
use super::client::Release;

/// Maximum extracted CLI binary size (512 MiB).
const MAX_BINARY_BYTES: u64 = 512 * 1024 * 1024;

/// Timeout for built-in CLI self-updaters (`codex update`, `claude update`).
const SELF_UPDATE_TIMEOUT: Duration = Duration::from_mins(10);

/// Downloads, verifies and atomically replaces one standalone CLI binary.
///
/// Self-managed versioned installations (such as Codex standalone packages or
/// Claude Code native version directories) delegate to the tool's own `update`
/// command so symlinks and sibling helpers stay consistent.
pub(super) fn install_cli_update(
    provider: &Github,
    rule: &AppRule,
    update: &AppUpdate,
    release: &Release,
    progress: ProgressSink<'_>,
) -> Result<(), ProviderError> {
    let target =
        update.app.install.executable.as_deref().ok_or_else(|| {
            ProviderError::Unavailable("CLI executable path is unknown".to_owned())
        })?;
    if should_run_builtin_updater(target) {
        return run_builtin_updater(target, progress);
    }
    let command = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(update.app.name.as_str())
        .to_owned();
    let asset = select_cli_asset(release, rule.asset_pattern(), &command).ok_or_else(|| {
        ProviderError::Unavailable(format!(
            "github {}: no standalone CLI asset for this platform",
            rule.id
        ))
    })?;
    let bytes = provider
        .client
        .download_with_progress(asset, &mut *progress)?;
    progress(ProgressEvent::stage(InstallStage::Verifying));
    let expected = rule.sha256.as_deref().or(asset.digest.as_deref());
    if expected.is_none() {
        return Err(ProviderError::Unavailable(format!(
            "github {}: CLI updates require a sha256 rule or asset digest",
            rule.id
        )));
    }
    verify_sha256(&bytes, expected)?;
    let payload = extract_binary(&asset.name, &bytes, &command)?;
    progress(ProgressEvent::stage(InstallStage::Installing));
    replace_binary(target, &payload)
}

/// Whether `target` (or its canonical symlink destination) belongs to a
/// versioned self-managed CLI layout that ships its own `update` subcommand.
fn should_run_builtin_updater(target: &Path) -> bool {
    let resolved = std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    is_versioned_cli_layout(&resolved)
}

/// Pure path classifier for versioned self-managed CLI installations.
fn is_versioned_cli_layout(resolved: &Path) -> bool {
    let text = resolved
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    text.contains("/.codex/packages/standalone/") || text.contains("/.local/share/claude/versions/")
}

/// Runs `<cli> update` with live progress reporting.
fn run_builtin_updater(target: &Path, progress: ProgressSink<'_>) -> Result<(), ProviderError> {
    progress(ProgressEvent::stage(InstallStage::Installing));
    let mut command = Command::new(target);
    command.arg("update");
    let program = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("cli")
        .to_owned();
    let output = run_observed(command, SELF_UPDATE_TIMEOUT, |event| {
        if let ProcessEvent::Output { bytes } = event {
            let text = crate::text::decode_console(bytes);
            if let Some(line) = text.lines().rev().find(|line| !line.trim().is_empty()) {
                progress(
                    ProgressEvent::stage(InstallStage::Installing)
                        .with_detail(line.trim().to_owned()),
                );
            }
        }
    })?;
    if !output.status.success() {
        let stderr = crate::text::decode_console(&output.stderr)
            .trim()
            .to_owned();
        let detail = if stderr.is_empty() {
            crate::text::decode_console(&output.stdout)
                .trim()
                .to_owned()
        } else {
            stderr
        };
        return Err(ProviderError::CommandFailed {
            program,
            status: output.status.to_string(),
            stderr: detail,
        });
    }
    Ok(())
}

/// Extracts the CLI binary from a raw asset, `.tar.gz`, `.zip` or `.gz`.
pub(crate) fn extract_binary(
    asset_name: &str,
    bytes: &[u8],
    command: &str,
) -> Result<Vec<u8>, ProviderError> {
    if has_suffix(asset_name, ".tar.gz") || has_suffix(asset_name, ".tgz") {
        extract_tar_gz(bytes, command)
    } else if has_suffix(asset_name, ".zip") {
        extract_zip(bytes, command)
    } else if has_suffix(asset_name, ".gz") {
        let mut decoder = flate2::read::GzDecoder::new(bytes);
        read_bounded(&mut decoder)
    } else {
        Ok(bytes.to_vec())
    }
}

/// Reads a bounded payload from an archive entry.
fn read_bounded<R: Read>(reader: &mut R) -> Result<Vec<u8>, ProviderError> {
    let mut output = Vec::new();
    reader
        .take(MAX_BINARY_BYTES.saturating_add(1))
        .read_to_end(&mut output)
        .map_err(|error| {
            ProviderError::Unavailable(format!("cannot extract CLI asset: {error}"))
        })?;
    if output.len() as u64 > MAX_BINARY_BYTES {
        return Err(ProviderError::Unavailable(
            "CLI asset is too large".to_owned(),
        ));
    }
    Ok(output)
}

/// Whether an archive entry name looks like the requested command.
fn matches_command(name: &str, command: &str) -> bool {
    let file = Path::new(name)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(name);
    let file_lower = file.to_ascii_lowercase();
    let file_stem = file_lower.strip_suffix(".exe").unwrap_or(&file_lower);
    let cmd_lower = command.to_ascii_lowercase();
    let cmd_stem = cmd_lower.strip_suffix(".exe").unwrap_or(&cmd_lower);
    file_stem == cmd_stem
        || file_stem.starts_with(&format!("{cmd_stem}-"))
        || file_stem.starts_with(&format!("{cmd_stem}_"))
}

/// Extracts the matching (or first regular) file from a tar.gz archive.
fn extract_tar_gz(bytes: &[u8], command: &str) -> Result<Vec<u8>, ProviderError> {
    let decoder = flate2::read::GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| ProviderError::Unavailable(format!("cannot read tar archive: {error}")))?;
    let mut fallback: Option<Vec<u8>> = None;
    for entry in entries {
        let mut entry = entry
            .map_err(|error| ProviderError::Unavailable(format!("invalid tar entry: {error}")))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry
            .path()
            .map_err(|error| ProviderError::Unavailable(format!("invalid tar path: {error}")))?
            .into_owned();
        let name = path.to_string_lossy();
        let data = read_bounded(&mut entry)?;
        if matches_command(&name, command) {
            return Ok(data);
        }
        if fallback.is_none() && is_plain_archive_file(&path) {
            fallback = Some(data);
        }
    }
    fallback
        .ok_or_else(|| ProviderError::Unavailable(format!("archive does not contain {command}")))
}

/// Extracts the matching (or first regular) file from a zip archive.
fn extract_zip(bytes: &[u8], command: &str) -> Result<Vec<u8>, ProviderError> {
    let reader = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|error| ProviderError::Unavailable(format!("cannot read zip archive: {error}")))?;
    let mut fallback: Option<Vec<u8>> = None;
    for index in 0..archive.len() {
        let mut file = archive
            .by_index(index)
            .map_err(|error| ProviderError::Unavailable(format!("invalid zip entry: {error}")))?;
        if !file.is_file() {
            continue;
        }
        let name = file
            .name()
            .map_err(|error| ProviderError::Unavailable(format!("invalid zip name: {error}")))?
            .into_owned();
        let data = read_bounded(&mut file)?;
        if matches_command(&name, command) {
            return Ok(data);
        }
        if fallback.is_none() && is_plain_archive_file(Path::new(&name)) {
            fallback = Some(data);
        }
    }
    fallback
        .ok_or_else(|| ProviderError::Unavailable(format!("archive does not contain {command}")))
}

/// Whether an archive entry looks like an executable rather than docs or license files.
fn is_plain_archive_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    if name.starts_with('.') {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "license" | "copying" | "notice" | "readme" | "changelog" | "authors"
    ) {
        return false;
    }
    ![".txt", ".md", ".json", ".sha256", ".sig", ".man", ".1"]
        .iter()
        .any(|suffix| has_suffix(name, suffix))
}

/// Atomically replaces `target` with `payload`, preserving executable permissions.
pub(crate) fn replace_binary(target: &Path, payload: &[u8]) -> Result<(), ProviderError> {
    let parent = target.parent().ok_or_else(|| {
        ProviderError::Unavailable(format!("invalid CLI target path: {}", target.display()))
    })?;
    std::fs::create_dir_all(parent).map_err(|error| {
        ProviderError::Unavailable(format!("create {}: {error}", parent.display()))
    })?;
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("cli");
    let temp = parent.join(format!(
        ".{file_name}.chipacabra-new-{}",
        std::process::id()
    ));
    write_executable(&temp, payload)?;
    if let Err(error) = swap_binary(&temp, target) {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    clear_quarantine(target);
    Ok(())
}

/// Removes macOS quarantine extended attribute if present (best effort).
fn clear_quarantine(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("/usr/bin/xattr")
            .args(["-d", "com.apple.quarantine"])
            .arg(path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
    }
}

/// Writes a temporary executable file.
fn write_executable(path: &Path, payload: &[u8]) -> Result<(), ProviderError> {
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .map_err(|error| {
            ProviderError::Unavailable(format!("write {}: {error}", path.display()))
        })?;
    file.write_all(payload).map_err(|error| {
        ProviderError::Unavailable(format!("write {}: {error}", path.display()))
    })?;
    file.sync_all().ok();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(
            |error| ProviderError::Unavailable(format!("chmod {}: {error}", path.display())),
        )?;
    }
    Ok(())
}

/// Replaces `target` with `temp`, using a backup dance on Windows.
fn swap_binary(temp: &Path, target: &Path) -> Result<(), ProviderError> {
    #[cfg(not(windows))]
    {
        std::fs::rename(temp, target).map_err(|error| {
            ProviderError::Unavailable(format!("replace {}: {error}", target.display()))
        })
    }
    #[cfg(windows)]
    {
        let backup = target.with_extension(format!("chipacabra-old-{}", std::process::id()));
        let had_target = target.exists();
        if had_target {
            std::fs::rename(target, &backup).map_err(|error| {
                ProviderError::Unavailable(format!("move {}: {error}", target.display()))
            })?;
        }
        if let Err(error) = std::fs::rename(temp, target) {
            if had_target {
                let _ = std::fs::rename(&backup, target);
            }
            return Err(ProviderError::Unavailable(format!(
                "replace {}: {error}",
                target.display()
            )));
        }
        if had_target {
            let _ = std::fs::remove_file(backup);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{extract_binary, is_plain_archive_file, is_versioned_cli_layout, matches_command};

    #[test]
    fn matches_archive_entry_names_and_ignores_docs() {
        assert!(matches_command("codex-aarch64/bin/codex", "codex"));
        assert!(matches_command("codex-aarch64-apple-darwin", "codex"));
        assert!(matches_command("codex.exe", "codex.exe"));
        assert!(!matches_command("README.md", "codex"));
        assert!(!is_plain_archive_file(Path::new("LICENSE")));
        assert!(!is_plain_archive_file(Path::new("README")));
        assert!(is_plain_archive_file(Path::new("bin/codex")));
    }

    #[test]
    fn detects_versioned_cli_layouts() {
        assert!(is_versioned_cli_layout(Path::new(
            "/Users/me/.codex/packages/standalone/releases/0.180.0/bin/codex"
        )));
        assert!(is_versioned_cli_layout(Path::new(
            "/Users/me/.local/share/claude/versions/2.1.358"
        )));
        assert!(!is_versioned_cli_layout(Path::new(
            "/Users/me/.local/bin/codex"
        )));
    }

    #[test]
    fn raw_asset_is_returned_as_is() {
        assert_eq!(
            extract_binary("codex.exe", b"binary", "codex.exe").expect("raw"),
            b"binary"
        );
    }
}
