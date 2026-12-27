//! Discovery of standalone command-line tools on the user's `PATH`.
//!
//! GUI applications and package-manager-owned tools are covered by the
//! platform scanners and language ecosystems. This module fills the remaining
//! gap: CLI binaries installed by curl scripts or standalone installers into
//! user-writable bin directories.

mod known;
mod probe;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::model::{AppMeta, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions};
use crate::process_env;

use probe::probe_version;

/// Known CLI display names paired with their GitHub release repositories.
pub(crate) fn known_repos() -> Vec<(&'static str, &'static str)> {
    [
        "Codex CLI",
        "Claude Code",
        "Gemini CLI",
        "OpenCode",
        "Aider",
    ]
    .into_iter()
    .filter_map(|name| known::known_repo(name).map(|repo| (name, repo)))
    .collect()
}

/// Built-in repository for a known CLI display name.
pub(crate) fn known_repo(name: &str) -> Option<&'static str> {
    known::known_repo(name)
}

/// Maximum executables inspected per directory (deterministic alphabetical cap).
const MAX_PER_DIR: usize = 400;

/// Standalone CLI tools installed in user-accessible locations.
pub(crate) fn installed_apps() -> Vec<InstalledApp> {
    scan_dirs(&process_env::path_dirs())
}

/// Scans an explicit list of directories; used by tests.
fn scan_dirs(dirs: &[PathBuf]) -> Vec<InstalledApp> {
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    let mut apps = Vec::new();
    for dir in dirs {
        if !is_scan_dir(dir) || !dir.is_dir() {
            continue;
        }
        let mut names: Vec<PathBuf> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect();
        names.sort();
        for path in names.into_iter().take(MAX_PER_DIR) {
            if !is_candidate(&path) {
                continue;
            }
            let real = canonical_path(&path);
            if is_managed_path(&real) || is_npm_shim(&path) {
                continue;
            }
            if !seen.insert(real.clone()) {
                continue;
            }
            if let Some(app) = build_app(&path, &real) {
                apps.push(app);
            }
        }
    }
    apps.sort_by(|left, right| left.entry_id.cmp(&right.entry_id));
    apps
}

/// Canonical path without the Windows verbatim `\\?\` prefix.
fn canonical_path(path: &Path) -> PathBuf {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    {
        let text = resolved.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    resolved
}

/// Builds one CLI inventory row, probing `--version` with a short timeout.
fn build_app(display_path: &Path, real: &Path) -> Option<InstalledApp> {
    let stem = file_stem(display_path)?;
    if is_ignored_name(&stem) {
        return None;
    }
    let name = known::friendly_name(&stem).unwrap_or_else(|| stem.clone());
    let version = probe_version(real).and_then(|text| probe::parse_version(&text));
    let id_path = real.to_string_lossy().replace('\\', "/").to_lowercase();
    Some(InstalledApp {
        entry_id: EntryId::new(format!("cli:{id_path}")),
        name,
        publisher: None,
        version: version.as_deref().map(crate::version::AppVersion::parse),
        reported_versions: ReportedVersions {
            installer: version,
            executable: None,
        },
        source: InstallSource::CliTool,
        install: InstallInfo {
            location: real.parent().map(Path::to_path_buf),
            executable: Some(real.to_path_buf()),
            exe: None,
        },
        uninstall: None,
        meta: AppMeta {
            cli: true,
            ..AppMeta::default()
        },
    })
}

/// File stem without the executable extension.
fn file_stem(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_string_lossy();
    let mut stem = name.to_string();
    if cfg!(windows) {
        let lower = name.to_ascii_lowercase();
        for extension in [".exe", ".cmd", ".bat", ".com"] {
            if lower.ends_with(extension) {
                stem.truncate(name.len() - extension.len());
                break;
            }
        }
    }
    (!stem.is_empty()).then_some(stem)
}

/// Names chipacabra itself or OS placeholders should not list.
fn is_ignored_name(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "cpc" | "chipacabra" | "chipacabra-gui" | "uninstall" | "node" | "npm" | "npx" | "corepack"
    ) || lower.starts_with('.')
}

/// Whether `path` is an executable file candidate for CLI inventory.
fn is_candidate(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(windows)]
    {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                matches!(
                    extension.to_ascii_lowercase().as_str(),
                    "exe" | "cmd" | "bat" | "com"
                )
            })
    }
}

/// Whether a `PATH` directory is a CLI tool location safe to scan.
///
/// OS/vendor directories, installed GUI application folders and Microsoft
/// Store execution aliases are skipped so the scanner never probes system
/// utilities or launches GUI programs.
fn is_scan_dir(dir: &Path) -> bool {
    if is_system_dir(dir) {
        return false;
    }
    let text = dir.to_string_lossy().replace('\\', "/");
    let lower = text.to_ascii_lowercase();
    #[cfg(windows)]
    {
        if lower.contains("/program files")
            || lower.contains("/programdata/")
            || lower.contains("/windowsapps/")
            || lower.contains("/windows/")
        {
            return false;
        }
        if lower.contains("/appdata/local/programs/") && !lower.ends_with("/scripts") {
            return false;
        }
        lower.ends_with("/bin")
            || lower.contains("/bin/")
            || lower.ends_with("/scripts")
            || lower.ends_with("/links")
            || lower.contains("/npm")
            || lower.contains("/pnpm")
            || lower.contains("/scoop/shims")
            || lower.ends_with("/shims")
    }
    #[cfg(not(windows))]
    {
        !lower.contains("/applications/") && !lower.contains(".app/")
    }
}

/// System directories that only contain OS-provided utilities.
fn is_system_dir(dir: &Path) -> bool {
    let text = dir.to_string_lossy().replace('\\', "/");
    #[cfg(windows)]
    {
        let lower = text.to_ascii_lowercase();
        lower.contains("/windows/")
            || lower.ends_with("/windows")
            || lower.contains("/winsxs/")
            || lower.contains("/system32")
    }
    #[cfg(not(windows))]
    {
        matches!(
            text.as_str(),
            "/bin" | "/sbin" | "/usr/bin" | "/usr/sbin" | "/usr/libexec" | "/System" | "/usr/lib"
        ) || text.starts_with("/System/")
    }
}

/// Whether the real target is owned by a package manager with its own scanner.
fn is_managed_path(real: &Path) -> bool {
    let text = real
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    [
        "/cellar/",
        "/caskroom/",
        "/homebrew/",
        "/linuxbrew/",
        "/macports/",
        "/node_modules/",
        "/pipx/venvs/",
        "/uv/tools/",
        "/.cargo/bin/",
        "/go/bin/",
        "/.nvm/",
        "/.volta/bin/",
        "/.bun/",
        "/.local/share/pnpm/",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

/// Whether `path` is an npm-style shim next to a `node_modules` tree.
fn is_npm_shim(path: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    parent.join("node_modules").is_dir()
}

#[cfg(test)]
mod tests {
    use super::{file_stem, is_managed_path, is_scan_dir, is_system_dir, scan_dirs};
    use std::path::Path;

    #[test]
    fn scans_standalone_cli_and_probes_its_version() {
        let dir = std::env::temp_dir()
            .join(format!("chipacabra-cli-scan-{}", std::process::id()))
            .join("bin");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        #[cfg(windows)]
        let path = dir.join("codex.cmd");
        #[cfg(windows)]
        std::fs::write(&path, "@echo off\r\necho codex-cli 0.50.0\r\n").expect("write shim");
        #[cfg(not(windows))]
        let path = dir.join("codex");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::write(&path, "#!/bin/sh\necho codex-cli 0.50.0\n").expect("write script");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        let apps = scan_dirs(std::slice::from_ref(&dir));
        let _ = std::fs::remove_dir_all(&dir);
        let app = apps
            .iter()
            .find(|app| app.name == "Codex CLI")
            .expect("codex app");
        assert!(app.meta.cli);
        assert_eq!(
            app.version.as_ref().map(ToString::to_string),
            Some("0.50.0".to_owned())
        );
        assert!(app.install.executable.is_some());
    }

    #[test]
    fn strips_windows_executable_extensions() {
        if cfg!(windows) {
            assert_eq!(
                file_stem(Path::new(r"C:\bin\codex.cmd")).as_deref(),
                Some("codex")
            );
            assert_eq!(
                file_stem(Path::new(r"C:\bin\codex.exe")).as_deref(),
                Some("codex")
            );
        } else {
            assert_eq!(
                file_stem(Path::new("/usr/local/bin/codex")).as_deref(),
                Some("codex")
            );
        }
    }

    #[test]
    fn skips_managed_and_system_locations() {
        assert!(is_managed_path(Path::new(
            "/opt/homebrew/Cellar/codex/0.1/bin/codex"
        )));
        assert!(is_managed_path(Path::new(
            "/usr/lib/node_modules/@openai/codex/bin/codex.js"
        )));
        assert!(!is_managed_path(Path::new("/home/user/.local/bin/codex")));
        if cfg!(unix) {
            assert!(is_system_dir(Path::new("/usr/bin")));
            assert!(!is_system_dir(Path::new("/usr/local/bin")));
        }
        if cfg!(windows) {
            assert!(!is_scan_dir(Path::new(
                r"C:\Program Files\Microsoft MPI\Bin"
            )));
            assert!(!is_scan_dir(Path::new(r"C:\Windows\system32")));
            assert!(!is_scan_dir(Path::new(
                r"C:\Users\me\AppData\Local\Microsoft\WindowsApps"
            )));
            assert!(!is_scan_dir(Path::new(
                r"C:\Users\me\AppData\Local\Programs\Zed\bin"
            )));
            assert!(is_scan_dir(Path::new(r"C:\Users\me\.local\bin")));
            assert!(is_scan_dir(Path::new(r"C:\Users\me\.antigravity\bin")));
            assert!(is_scan_dir(Path::new(
                r"C:\Users\me\AppData\Local\Programs\Python\Python314\Scripts"
            )));
        }
    }
}
