//! Replacing a standalone CLI executable from a GitHub release asset.

use std::io::Read;
use std::path::Path;

use crate::config::AppRule;
use crate::model::AppUpdate;
use crate::progress::{InstallStage, ProgressEvent, ProgressSink};
use crate::providers::ProviderError;

use super::Github;
use super::assets::{arch_preference, verify_sha256};
use super::client::{Asset, Release};

/// Maximum extracted CLI binary size (256 MiB).
const MAX_BINARY_BYTES: u64 = 256 * 1024 * 1024;

/// Downloads, verifies and atomically replaces one standalone CLI binary.
pub(super) fn install_cli_update(
    provider: &Github,
    rule: &AppRule,
    update: &AppUpdate,
    release: &Release,
    progress: ProgressSink<'_>,
) -> Result<(), ProviderError> {
    let command = update
        .app
        .install
        .executable
        .as_deref()
        .and_then(|path| path.file_name())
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
    let target =
        update.app.install.executable.as_deref().ok_or_else(|| {
            ProviderError::Unavailable("CLI executable path is unknown".to_owned())
        })?;
    progress(ProgressEvent::stage(InstallStage::Installing));
    replace_binary(target, &payload)
}

/// Picks a raw binary or archive asset that contains a CLI executable.
fn select_cli_asset<'a>(
    release: &'a Release,
    pattern: Option<&str>,
    command: &str,
) -> Option<&'a Asset> {
    release
        .assets
        .iter()
        .filter(|asset| is_cli_asset(&asset.name, command))
        .filter(|asset| pattern.is_none_or(|pattern| asset.name.contains(pattern)))
        .min_by_key(|asset| {
            (
                arch_preference(&asset.name),
                raw_preference(&asset.name),
                asset.name.as_str(),
            )
        })
}

/// Case-insensitive suffix check without a lowercase allocation.
fn has_suffix(name: &str, suffix: &str) -> bool {
    name.len() >= suffix.len()
        && name.as_bytes()[name.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
}

/// Whether an asset is a compressed archive.
fn is_archive(name: &str) -> bool {
    [".tar.gz", ".tgz", ".zip", ".gz"]
        .iter()
        .any(|suffix| has_suffix(name, suffix))
}

/// Whether an asset can be installed as a CLI executable.
fn is_cli_asset(name: &str, command: &str) -> bool {
    if [
        ".sha256",
        ".sha256sum",
        ".sha512",
        ".sig",
        ".asc",
        ".sbom",
        ".spdx",
        ".json",
        ".txt",
        ".md",
        ".dmg",
        ".pkg",
        ".msi",
        ".deb",
        ".rpm",
        ".appimage",
        ".sh",
        ".ps1",
    ]
    .iter()
    .any(|suffix| has_suffix(name, suffix))
    {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    let command_lower = command.to_ascii_lowercase();
    let command_lower = command_lower.strip_suffix(".exe").unwrap_or(&command_lower);
    is_archive(&lower) || lower.contains(command_lower)
}

/// Lower is better: a raw executable needs no extraction.
fn raw_preference(name: &str) -> u8 {
    u8::from(is_archive(name))
}

/// Extracts the CLI binary from a raw asset, `.tar.gz`, `.zip` or `.gz`.
fn extract_binary(asset_name: &str, bytes: &[u8], command: &str) -> Result<Vec<u8>, ProviderError> {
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
    let file = file.strip_suffix(".exe").unwrap_or(file);
    file.eq_ignore_ascii_case(command)
        || file
            .strip_suffix(".exe")
            .is_some_and(|_| file.eq_ignore_ascii_case(command))
        || command
            .strip_suffix(".exe")
            .is_some_and(|stem| file.eq_ignore_ascii_case(stem))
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

/// Whether an archive entry looks like an executable rather than docs.
fn is_plain_archive_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    if name.starts_with('.') {
        return false;
    }
    ![".txt", ".md", ".json", ".sha256", ".sig"]
        .iter()
        .any(|suffix| has_suffix(name, suffix))
}

/// Atomically replaces `target` with `payload`, preserving executable permissions.
fn replace_binary(target: &Path, payload: &[u8]) -> Result<(), ProviderError> {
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
    Ok(())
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
    use super::{extract_binary, is_cli_asset, matches_command};

    #[test]
    fn selects_platform_cli_assets() {
        assert!(is_cli_asset(
            "codex-x86_64-pc-windows-msvc.exe",
            "codex.exe"
        ));
        assert!(is_cli_asset("codex-aarch64-apple-darwin.tar.gz", "codex"));
        assert!(!is_cli_asset("codex-x86_64-apple-darwin.dmg", "codex"));
        assert!(!is_cli_asset(
            "codex-x86_64-pc-windows-msvc.exe.sha256",
            "codex"
        ));
    }

    #[test]
    fn matches_archive_entry_names() {
        assert!(matches_command("codex-aarch64/bin/codex", "codex"));
        assert!(matches_command("codex.exe", "codex.exe"));
        assert!(!matches_command("README.md", "codex"));
    }

    #[test]
    fn raw_asset_is_returned_as_is() {
        assert_eq!(
            extract_binary("codex.exe", b"binary", "codex.exe").expect("raw"),
            b"binary"
        );
    }
}
