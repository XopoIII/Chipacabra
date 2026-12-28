//! Cross-platform installation of verified Chipacabra desktop GUI updates
//! invoked from the CLI or TUI.

use std::path::{Path, PathBuf};

use super::SelfUpdateError;
use super::locate::{GuiInstallKind, InstalledGui};
use super::manifest::MAX_ASSET_BYTES;

/// Installs a verified desktop GUI update over an existing installation.
///
/// The caller must already have verified the manifest signature and SHA-256
/// checksum of `bytes` against the signed manifest.
pub fn install_gui_package(
    installed: &InstalledGui,
    asset_name: &str,
    bytes: &[u8],
    new_version: &str,
) -> Result<(), SelfUpdateError> {
    if bytes.len() as u64 > MAX_ASSET_BYTES {
        return Err(SelfUpdateError::TooLarge("GUI update archive"));
    }
    match installed.kind {
        GuiInstallKind::MacAppBundle => install_macos_bundle(&installed.path, asset_name, bytes)?,
        GuiInstallKind::WindowsNsis => install_windows_nsis(bytes)?,
        GuiInstallKind::LinuxStandalone => {
            let binary = super::extract_gui_binary(asset_name, bytes)?;
            super::install_gui_binary_at(&installed.path, &binary)?;
        }
        GuiInstallKind::LinuxDeb => install_linux_deb(bytes)?,
        GuiInstallKind::LinuxAppImage => {
            super::install_gui_binary_at(&installed.path, bytes)?;
        }
    }
    record_gui_version(new_version);
    Ok(())
}

/// Records the newly installed GUI version in local GUI settings.
fn record_gui_version(version: &str) {
    let mut settings = crate::gui_settings::load();
    settings.gui_version = Some(version.to_owned());
    let _ = crate::gui_settings::save(&settings);
}

/// Extracts a verified macOS `.app.tar.gz` archive into a temp directory,
/// safely validating every tar entry path before writing.
#[cfg(any(target_os = "macos", test))]
fn extract_macos_app_archive(bytes: &[u8], dest: &Path) -> Result<PathBuf, SelfUpdateError> {
    let decoder = flate2::read::GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| SelfUpdateError::Archive(format!("cannot read tar archive: {error}")))?;
    let mut total_bytes = 0u64;
    for entry in entries {
        let mut entry = entry
            .map_err(|error| SelfUpdateError::Archive(format!("invalid tar entry: {error}")))?;
        let rel = entry
            .path()
            .map_err(|error| SelfUpdateError::Archive(format!("invalid tar path: {error}")))?
            .into_owned();
        if !is_safe_relative_path(&rel) {
            return Err(SelfUpdateError::Archive(format!(
                "refusing unsafe archive path: {}",
                rel.display()
            )));
        }
        total_bytes = total_bytes.saturating_add(entry.size());
        if total_bytes > MAX_ASSET_BYTES.saturating_mul(2) {
            return Err(SelfUpdateError::TooLarge("extracted macOS app bundle"));
        }
        let target = dest.join(&rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                SelfUpdateError::Io(format!("cannot create {}: {error}", parent.display()))
            })?;
        }
        entry.unpack(&target).map_err(|error| {
            SelfUpdateError::Archive(format!("cannot unpack {}: {error}", rel.display()))
        })?;
    }
    let bundle = dest.join("Chipacabra.app");
    if !bundle.join("Contents/MacOS/chipacabra-gui").is_file() {
        return Err(SelfUpdateError::Archive(
            "archive does not contain a runnable Chipacabra.app".to_owned(),
        ));
    }
    Ok(bundle)
}

/// Whether `path` contains only relative normal/current-dir components.
#[cfg(any(target_os = "macos", test))]
fn is_safe_relative_path(path: &Path) -> bool {
    !path.is_absolute()
        && path.components().all(|component| {
            matches!(
                component,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

/// Installs a verified `.app.tar.gz` over an existing `Chipacabra.app` bundle.
#[cfg(target_os = "macos")]
fn install_macos_bundle(
    destination: &Path,
    asset_name: &str,
    bytes: &[u8],
) -> Result<(), SelfUpdateError> {
    if !asset_name.to_ascii_lowercase().ends_with(".tar.gz") {
        return Err(SelfUpdateError::Archive(format!(
            "unsupported macOS GUI archive format: {asset_name}"
        )));
    }
    let work = unique_temp_dir("chipacabra-gui-update")?;
    let result = extract_macos_app_archive(bytes, &work).and_then(|extracted| {
        quit_macos_gui();
        replace_macos_bundle(&extracted, destination)
    });
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Non-macOS stub for [`install_macos_bundle`].
#[cfg(not(target_os = "macos"))]
fn install_macos_bundle(
    _destination: &Path,
    _asset_name: &str,
    _bytes: &[u8],
) -> Result<(), SelfUpdateError> {
    Err(SelfUpdateError::UnsupportedPlatform)
}

/// Politely asks a running Chipacabra desktop app to quit before replacing it.
#[cfg(target_os = "macos")]
fn quit_macos_gui() {
    let _ = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", r#"tell application id "dev.chipacabra.gui" to quit"#])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    std::thread::sleep(std::time::Duration::from_millis(600));
}

/// Replaces `destination` with `extracted`, escalating only when necessary.
#[cfg(target_os = "macos")]
fn replace_macos_bundle(extracted: &Path, destination: &Path) -> Result<(), SelfUpdateError> {
    let Some(parent) = destination.parent() else {
        return Err(SelfUpdateError::Replace(
            "destination app bundle has no parent directory".to_owned(),
        ));
    };
    if replace_bundle_direct(extracted, destination, parent).is_err() {
        replace_bundle_elevated(extracted, destination, parent)?;
    }
    refresh_macos_launch_services(destination);
    Ok(())
}

/// Replaces the bundle directly when the user has write access to `parent`.
#[cfg(target_os = "macos")]
fn replace_bundle_direct(
    extracted: &Path,
    destination: &Path,
    parent: &Path,
) -> Result<(), SelfUpdateError> {
    let backup = parent.join(format!(".Chipacabra.app.old-{}", std::process::id()));
    let had_old = destination.exists();
    if had_old {
        let _ = std::fs::remove_dir_all(&backup);
        std::fs::rename(destination, &backup)
            .map_err(|error| SelfUpdateError::Replace(error.to_string()))?;
    }
    let status = std::process::Command::new("/usr/bin/ditto")
        .arg(extracted)
        .arg(destination)
        .status();
    match status {
        Ok(exit) if exit.success() => {
            let _ = std::process::Command::new("/usr/bin/xattr")
                .args(["-dr", "com.apple.quarantine"])
                .arg(destination)
                .status();
            if had_old {
                let _ = std::fs::remove_dir_all(&backup);
            }
            Ok(())
        }
        other => {
            let _ = std::fs::remove_dir_all(destination);
            if had_old {
                let _ = std::fs::rename(&backup, destination);
            }
            Err(SelfUpdateError::Replace(format!(
                "ditto failed replacing {}: {other:?}",
                destination.display()
            )))
        }
    }
}

/// Replaces the bundle with administrator privileges (Touch ID or password).
#[cfg(target_os = "macos")]
fn replace_bundle_elevated(
    extracted: &Path,
    destination: &Path,
    parent: &Path,
) -> Result<(), SelfUpdateError> {
    let src = crate::privilege::shell_quote(&extracted.to_string_lossy());
    let dst = crate::privilege::shell_quote(&destination.to_string_lossy());
    let dir = crate::privilege::shell_quote(&parent.to_string_lossy());
    let script = format!(
        "/bin/mkdir -p {dir} && /bin/rm -rf {dst} && /usr/bin/ditto {src} {dst} && (/usr/bin/xattr -dr com.apple.quarantine {dst} 2>/dev/null || true)"
    );
    let output = crate::privilege::run_admin_command(&script, std::time::Duration::from_mins(2))
        .map_err(|error| SelfUpdateError::Replace(error.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(SelfUpdateError::Replace(format!(
            "cannot replace {}: {}",
            destination.display(),
            stderr.trim()
        )));
    }
    Ok(())
}

/// Refreshes macOS `LaunchServices` registration after replacing the bundle.
#[cfg(target_os = "macos")]
fn refresh_macos_launch_services(destination: &Path) {
    const LSREGISTER: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
    if Path::new(LSREGISTER).is_file() {
        let _ = std::process::Command::new(LSREGISTER)
            .arg("-f")
            .arg(destination)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// Runs the verified NSIS installer silently (`/S`) on Windows.
#[cfg(windows)]
fn install_windows_nsis(bytes: &[u8]) -> Result<(), SelfUpdateError> {
    use std::os::windows::process::CommandExt as _;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let work = unique_temp_dir("chipacabra-gui-update")?;
    let installer = work.join("chipacabra-setup.exe");
    let write_res = std::fs::write(&installer, bytes)
        .map_err(|error| SelfUpdateError::Io(format!("cannot write installer: {error}")));
    let outcome = write_res.and_then(|()| {
        let status = std::process::Command::new(&installer)
            .args(["/S", "/UPDATE"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|error| SelfUpdateError::Replace(format!("cannot run installer: {error}")))?;
        if status.success() {
            Ok(())
        } else {
            Err(SelfUpdateError::Replace(format!(
                "desktop installer exited with {status}"
            )))
        }
    });
    let _ = std::fs::remove_dir_all(&work);
    outcome
}

/// Non-Windows stub for [`install_windows_nsis`].
#[cfg(not(windows))]
fn install_windows_nsis(_bytes: &[u8]) -> Result<(), SelfUpdateError> {
    Err(SelfUpdateError::UnsupportedPlatform)
}

/// Installs a verified `.deb` package on Linux via `sudo`/`pkexec dpkg -i`.
#[cfg(target_os = "linux")]
fn install_linux_deb(bytes: &[u8]) -> Result<(), SelfUpdateError> {
    let work = unique_temp_dir("chipacabra-gui-update")?;
    let deb = work.join("chipacabra-gui.deb");
    let write_res = std::fs::write(&deb, bytes)
        .map_err(|error| SelfUpdateError::Io(format!("cannot write .deb: {error}")));
    let outcome = write_res.and_then(|()| {
        let deb_str = deb.to_string_lossy().into_owned();
        let output = crate::linux_privilege::run_root(
            "dpkg",
            &["-i", &deb_str],
            &[],
            std::time::Duration::from_mins(5),
        )
        .map_err(|error| SelfUpdateError::Replace(error.to_string()))?;
        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(SelfUpdateError::Replace(format!(
                "dpkg -i failed: {}",
                stderr.trim()
            )))
        }
    });
    let _ = std::fs::remove_dir_all(&work);
    outcome
}

/// Non-Linux stub for [`install_linux_deb`].
#[cfg(not(target_os = "linux"))]
fn install_linux_deb(_bytes: &[u8]) -> Result<(), SelfUpdateError> {
    Err(SelfUpdateError::UnsupportedPlatform)
}

/// Creates a unique temporary working directory for staging a GUI update.
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
fn unique_temp_dir(prefix: &str) -> Result<PathBuf, SelfUpdateError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| {
        SelfUpdateError::Io(format!("cannot create {}: {error}", dir.display()))
    })?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::{extract_macos_app_archive, is_safe_relative_path};
    use std::path::Path;

    fn tar_gz(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        {
            let mut builder = tar::Builder::new(&mut encoder);
            for (name, data) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(data.len() as u64);
                header.set_mode(0o755);
                header.set_cksum();
                builder
                    .append_data(&mut header, name, *data)
                    .expect("tar entry");
            }
            builder.finish().expect("tar finishes");
        }
        encoder.finish().expect("gzip finishes")
    }

    #[test]
    fn rejects_traversal_paths_and_extracts_valid_macos_bundle() {
        assert!(is_safe_relative_path(Path::new(
            "Chipacabra.app/Contents/MacOS/chipacabra-gui"
        )));
        assert!(!is_safe_relative_path(Path::new("../evil")));
        assert!(!is_safe_relative_path(Path::new("/etc/passwd")));

        let archive = tar_gz(&[
            ("Chipacabra.app/Contents/Info.plist", b"<plist/>"),
            ("Chipacabra.app/Contents/MacOS/chipacabra-gui", b"bin"),
        ]);
        let dest = std::env::temp_dir().join(format!(
            "chipacabra-gui-extract-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(&dest).expect("dest creates");
        let bundle = extract_macos_app_archive(&archive, &dest).expect("bundle extracts");
        assert!(bundle.join("Contents/MacOS/chipacabra-gui").is_file());
        let _ = std::fs::remove_dir_all(&dest);
    }
}
