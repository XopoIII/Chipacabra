//! Discovery of installed `cpc` CLI and desktop GUI binaries across OSes.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// Timeout for querying an installed `cpc --version`.
const VERSION_TIMEOUT: Duration = Duration::from_secs(8);

/// File name of the installed `cpc` executable on Windows.
#[cfg(windows)]
const CLI_BINARY_NAME: &str = "cpc.exe";

/// File name of the installed `cpc` executable on Unix platforms.
#[cfg(not(windows))]
const CLI_BINARY_NAME: &str = "cpc";

/// Creation flag that hides the console window of a spawned helper process.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// An installed `cpc` executable found on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledCli {
    /// Absolute path of the `cpc` executable.
    pub path: PathBuf,
    /// Version reported by `cpc --version`.
    pub version: String,
}

/// Packaging format of an installed Chipacabra desktop GUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuiInstallKind {
    /// macOS `.app` bundle (typically `/Applications/Chipacabra.app`).
    MacAppBundle,
    /// Windows NSIS installation under `%LOCALAPPDATA%\Chipacabra`.
    WindowsNsis,
    /// Standalone Linux binary installed by `install.sh`.
    LinuxStandalone,
    /// Debian/Ubuntu `.deb` package managed by `dpkg`.
    LinuxDeb,
    /// Portable Linux `AppImage` executable.
    LinuxAppImage,
}

impl GuiInstallKind {
    /// Returns the `guiAssets` manifest platform key for this installation kind.
    #[must_use]
    pub fn manifest_platform(self) -> &'static str {
        match self {
            Self::MacAppBundle => {
                if cfg!(target_arch = "aarch64") {
                    "darwin-aarch64"
                } else if cfg!(target_arch = "x86_64") {
                    "darwin-x86_64"
                } else {
                    ""
                }
            }
            Self::WindowsNsis => {
                if cfg!(target_arch = "x86_64") {
                    "windows-x86_64"
                } else {
                    ""
                }
            }
            Self::LinuxStandalone => {
                if cfg!(target_arch = "x86_64") {
                    "linux-x86_64"
                } else {
                    ""
                }
            }
            Self::LinuxDeb => {
                if cfg!(target_arch = "x86_64") {
                    "linux-x86_64-deb"
                } else {
                    ""
                }
            }
            Self::LinuxAppImage => {
                if cfg!(target_arch = "x86_64") {
                    "linux-x86_64-appimage"
                } else {
                    ""
                }
            }
        }
    }
}

/// An installed Chipacabra desktop GUI found on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledGui {
    /// Packaging kind used to select the matching update asset and installer.
    pub kind: GuiInstallKind,
    /// Bundle, executable, or package location on disk.
    pub path: PathBuf,
    /// Detected installed version, when known.
    pub version: Option<String>,
}

/// Finds the installed `cpc` executable path next to the running binary,
/// in its default install directory, or on `PATH`.
#[must_use]
pub fn locate_cli_path() -> Option<PathBuf> {
    cli_candidates()
        .into_iter()
        .find(|candidate| candidate.is_file())
        .or_else(|| {
            path_entries()
                .into_iter()
                .map(|directory| directory.join(CLI_BINARY_NAME))
                .find(|candidate| candidate.is_file())
        })
}

/// Locates the installed `cpc` executable and reads its version.
pub fn locate_cli() -> Result<Option<InstalledCli>, String> {
    let Some(path) = locate_cli_path() else {
        return Ok(None);
    };
    let version = cli_version(&path)?;
    Ok(Some(InstalledCli { path, version }))
}

/// Well-known install locations for the `cpc` executable.
fn cli_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(directory) = exe.parent()
    {
        candidates.push(directory.join(CLI_BINARY_NAME));
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local)
                    .join("Programs")
                    .join("chipacabra")
                    .join(CLI_BINARY_NAME),
            );
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            candidates.push(
                PathBuf::from(home)
                    .join(".local")
                    .join("bin")
                    .join(CLI_BINARY_NAME),
            );
        }
    }
    candidates
}

/// Directories listed in `PATH`.
fn path_entries() -> Vec<PathBuf> {
    std::env::var_os("PATH").map_or_default(|paths| std::env::split_paths(&paths).collect())
}

/// Reads the version reported by `path --version` with a short timeout.
pub fn cli_version(path: &Path) -> Result<String, String> {
    let executable = path.to_path_buf();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut command = std::process::Command::new(&executable);
        crate::process_env::apply_host_env(&mut command);
        command
            .arg("--version")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let result = command
            .output()
            .map_err(|error| format!("cannot run {}: {error}", executable.display()));
        let _ = sender.send(result);
    });
    let output = receiver
        .recv_timeout(VERSION_TIMEOUT)
        .map_err(|_| format!("{} --version timed out", path.display()))??;
    if !output.status.success() {
        return Err(format!(
            "{} --version exited with {}",
            path.display(),
            output.status
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_cli_version(&text)
        .ok_or_else(|| format!("unexpected cpc --version output: {}", text.trim()))
}

/// Extracts the version from `cpc --version` output such as `cpc 0.19.1`.
#[must_use]
pub fn parse_cli_version(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let version = line.trim().strip_prefix("cpc ")?.trim();
        if version.is_empty() || version.contains(char::is_whitespace) {
            return None;
        }
        Some(version.to_owned())
    })
}

/// Discovers an installed Chipacabra desktop GUI on the current OS.
#[must_use]
pub fn locate_gui() -> Option<InstalledGui> {
    #[cfg(target_os = "macos")]
    {
        locate_gui_macos()
    }
    #[cfg(windows)]
    {
        locate_gui_windows()
    }
    #[cfg(target_os = "linux")]
    {
        locate_gui_linux()
    }
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    {
        None
    }
}

/// Finds `Chipacabra.app` in `/Applications` or `~/Applications`.
#[cfg(target_os = "macos")]
fn locate_gui_macos() -> Option<InstalledGui> {
    let mut candidates = vec![PathBuf::from("/Applications/Chipacabra.app")];
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join("Applications/Chipacabra.app"));
    }
    for bundle in candidates {
        if bundle.join("Contents/MacOS/chipacabra-gui").is_file() {
            let version = read_macos_bundle_version(&bundle);
            return Some(InstalledGui {
                kind: GuiInstallKind::MacAppBundle,
                path: bundle,
                version,
            });
        }
    }
    None
}

/// Reads `CFBundleShortVersionString` from a macOS `.app` bundle's `Info.plist`.
#[cfg(any(target_os = "macos", test))]
fn read_macos_bundle_version(bundle: &Path) -> Option<String> {
    let plist_path = bundle.join("Contents/Info.plist");
    let value = plist::Value::from_file(plist_path).ok()?;
    let dict = value.as_dictionary()?;
    dict.get("CFBundleShortVersionString")
        .and_then(plist::Value::as_string)
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .map(str::to_owned)
}

/// Finds the NSIS desktop installation via the user Uninstall registry key
/// or `%LOCALAPPDATA%\Chipacabra`.
#[cfg(windows)]
fn locate_gui_windows() -> Option<InstalledGui> {
    use windows_registry::CURRENT_USER;

    const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Chipacabra";
    let mut install_dir = None;
    let mut version = None;
    if let Ok(key) = CURRENT_USER.open(UNINSTALL_KEY) {
        if let Ok(location) = key.get_string("InstallLocation") {
            let trimmed = location.trim().trim_matches('"');
            if !trimmed.is_empty() {
                install_dir = Some(PathBuf::from(trimmed));
            }
        }
        if let Ok(display) = key.get_string("DisplayVersion") {
            let trimmed = display.trim();
            if !trimmed.is_empty() {
                version = Some(trimmed.to_owned());
            }
        }
    }
    let dir = install_dir.or_else(|| {
        std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join("Chipacabra"))
    })?;
    let exe = dir.join("chipacabra-gui.exe");
    if !exe.is_file() {
        return None;
    }
    if version.is_none() {
        version = crate::gui_settings::load().gui_version;
    }
    Some(InstalledGui {
        kind: GuiInstallKind::WindowsNsis,
        path: exe,
        version,
    })
}

/// Finds a Linux desktop installation (`.deb`, standalone binary, or `AppImage`).
#[cfg(target_os = "linux")]
fn locate_gui_linux() -> Option<InstalledGui> {
    if let Some(deb) = locate_linux_deb() {
        return Some(deb);
    }
    if let Some(appimage) = locate_linux_appimage() {
        return Some(appimage);
    }
    locate_linux_standalone()
}

/// Checks whether a `.deb` package for Chipacabra is installed via `dpkg-query`.
#[cfg(target_os = "linux")]
fn locate_linux_deb() -> Option<InstalledGui> {
    for package in ["chipacabra", "chipacabra-gui"] {
        let output = crate::providers::process::run_command(
            "dpkg-query",
            &["-W", "-f=${Status}\t${Version}\n", package],
            Duration::from_secs(5),
        )
        .ok()?;
        if !output.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        if let Some(version) = parse_dpkg_installed_version(&text) {
            return Some(InstalledGui {
                kind: GuiInstallKind::LinuxDeb,
                path: PathBuf::from(format!("/usr/bin/{package}")),
                version: Some(version),
            });
        }
    }
    None
}

/// Parses `dpkg-query` output `"install ok installed\t0.23.5-1"` into `"0.23.5"`.
#[cfg(any(target_os = "linux", test))]
fn parse_dpkg_installed_version(output: &str) -> Option<String> {
    let line = output.lines().next()?.trim();
    let (status, raw_version) = line.split_once('\t')?;
    if !status.contains("install ok installed") {
        return None;
    }
    let trimmed = raw_version.trim();
    let base = trimmed.split_once('-').map_or(trimmed, |(left, _)| left);
    let base = base.split_once(':').map_or(base, |(_, right)| right);
    (!base.is_empty()).then(|| base.to_owned())
}

/// Checks `$APPIMAGE` or standard user paths for an installed `AppImage`.
#[cfg(target_os = "linux")]
fn locate_linux_appimage() -> Option<InstalledGui> {
    let mut candidates = Vec::new();
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        candidates.push(PathBuf::from(appimage));
    }
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        candidates.push(home.join(".local/bin/Chipacabra-x86_64.AppImage"));
        candidates.push(home.join(".local/bin/Chipacabra.AppImage"));
        candidates.push(home.join("Applications/Chipacabra-x86_64.AppImage"));
        candidates.push(home.join("Applications/Chipacabra.AppImage"));
    }
    for path in candidates {
        if path.is_file() {
            return Some(InstalledGui {
                kind: GuiInstallKind::LinuxAppImage,
                path,
                version: crate::gui_settings::load().gui_version,
            });
        }
    }
    None
}

/// Finds a standalone `chipacabra-gui` binary installed by `install.sh`.
#[cfg(target_os = "linux")]
fn locate_linux_standalone() -> Option<InstalledGui> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("chipacabra-gui"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join(".local/bin/chipacabra-gui"));
    }
    for path in candidates {
        if path.is_file() && !super::is_development_binary(&path) {
            return Some(InstalledGui {
                kind: GuiInstallKind::LinuxStandalone,
                path,
                version: crate::gui_settings::load().gui_version,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{parse_cli_version, parse_dpkg_installed_version, read_macos_bundle_version};

    #[test]
    fn parses_cpc_version_output() {
        assert_eq!(parse_cli_version("cpc 0.19.1\n").as_deref(), Some("0.19.1"));
        assert_eq!(
            parse_cli_version("warning line\r\n  cpc 1.2.3  \r\n").as_deref(),
            Some("1.2.3")
        );
        assert_eq!(parse_cli_version("chipacabra 0.19.1"), None);
        assert_eq!(parse_cli_version("cpc "), None);
        assert_eq!(parse_cli_version("cpc 0.19.1 extra"), None);
    }

    #[test]
    fn parses_dpkg_installed_version_string() {
        assert_eq!(
            parse_dpkg_installed_version("install ok installed\t0.23.5\n").as_deref(),
            Some("0.23.5")
        );
        assert_eq!(
            parse_dpkg_installed_version("install ok installed\t1:0.23.5-2\n").as_deref(),
            Some("0.23.5")
        );
        assert_eq!(
            parse_dpkg_installed_version("deinstall ok config-files\t0.23.5\n"),
            None
        );
    }

    #[test]
    fn reads_bundle_version_from_info_plist() {
        let root =
            std::env::temp_dir().join(format!("chipacabra-locate-plist-{}", std::process::id()));
        let contents = root.join("Chipacabra.app/Contents");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&contents).expect("dirs create");
        std::fs::write(
            contents.join("Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleShortVersionString</key>
  <string>0.23.5</string>
</dict></plist>"#,
        )
        .expect("plist writes");
        assert_eq!(
            read_macos_bundle_version(&root.join("Chipacabra.app")).as_deref(),
            Some("0.23.5")
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
