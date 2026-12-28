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

/// Known CLI display names paired with their GitHub release repositories
/// and optional release tag prefixes.
pub(crate) fn known_repos() -> Vec<known::KnownRepo> {
    known::known_repo_rules().collect()
}

/// Lowercased executable stem for a CLI path, without the Windows extension.
pub(crate) fn executable_stem(path: &Path) -> Option<String> {
    file_stem(path).map(|stem| stem.to_ascii_lowercase())
}

/// Executable stem of a discovered CLI application.
fn app_stem(app: &InstalledApp) -> Option<String> {
    if !app.meta.cli {
        return None;
    }
    executable_stem(app.install.executable.as_deref()?)
}

/// Built-in GitHub repository covering a discovered CLI application.
pub(crate) fn known_repo_for_app(app: &InstalledApp) -> Option<&'static str> {
    known::known_repo_for_stem(&app_stem(app)?).map(|rule| rule.repo)
}

/// Built-in direct-manifest identifier covering a discovered CLI application.
pub(crate) fn direct_cli_id_for_app(app: &InstalledApp) -> Option<&'static str> {
    known::direct_cli_id_for_stem(&app_stem(app)?)
}

/// Whether a discovered CLI application is covered by a built-in update source.
pub(crate) fn is_known_managed(app: &InstalledApp) -> bool {
    known_repo_for_app(app).is_some() || direct_cli_id_for_app(app).is_some()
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
    let mut seen_stems: BTreeSet<String> = BTreeSet::new();
    let managed_cargo_bins = crate::ecosystems::cargo::managed_bin_paths();
    let mut candidates: Vec<(PathBuf, PathBuf)> = Vec::new();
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
            let Some(stem) = file_stem(&path) else {
                continue;
            };
            if is_ignored_name(&stem) {
                continue;
            }
            let real = canonical_path(&path);
            if is_managed_path(&real)
                || is_npm_shim(&path)
                || is_ruby_gem_binstub(&real)
                || managed_cargo_bins.contains(&normalized_path(&real))
            {
                continue;
            }
            if !seen.insert(real.clone()) || !seen_stems.insert(stem.to_ascii_lowercase()) {
                continue;
            }
            candidates.push((path, real));
        }
    }
    let mut apps: Vec<InstalledApp> =
        crate::providers::parallel::map(&candidates, |_, (display_path, real)| {
            build_app(display_path, real)
        })
        .into_iter()
        .flatten()
        .collect();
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

/// Lowercase slash-separated path key for set lookups.
fn normalized_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase()
}

/// Whether `real` lives inside a versioned self-managed CLI layout whose
/// user-facing symlink on `PATH` is the stable entry point.
fn is_versioned_self_managed(real: &Path) -> bool {
    let text = real
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    text.contains("/.codex/packages/standalone/") || text.contains("/.local/share/claude/versions/")
}

/// Builds one CLI inventory row, probing `--version` with a short timeout.
fn build_app(display_path: &Path, real: &Path) -> Option<InstalledApp> {
    let stem = file_stem(display_path)?;
    if is_ignored_name(&stem) {
        return None;
    }
    let exec_path = if is_versioned_self_managed(real) {
        display_path
    } else {
        real
    };
    let name = known::friendly_name(&stem).unwrap_or_else(|| stem.clone());
    let version = probe_version(exec_path).and_then(|text| probe::parse_version(&text));
    let id_path = exec_path
        .to_string_lossy()
        .replace('\\', "/")
        .to_lowercase();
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
            location: exec_path.parent().map(Path::to_path_buf),
            executable: Some(exec_path.to_path_buf()),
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

/// Names chipacabra itself, internal helpers, backups or OS placeholders should not list.
fn is_ignored_name(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "cpc"
            | "chipacabra"
            | "chipacabra-gui"
            | "uninstall"
            | "node"
            | "npm"
            | "npx"
            | "corepack"
            | "codex-code-mode-host"
            | "opensc-uninstall"
            // Rust toolchain proxies; managed by rustup, not standalone tools.
            | "cargo"
            | "cargo-clippy"
            | "cargo-fmt"
            | "cargo-miri"
            | "clippy-driver"
            | "rls"
            | "rust-analyzer"
            | "rust-gdb"
            | "rust-gdbgui"
            | "rust-lldb"
            | "rustc"
            | "rustdoc"
            | "rustfmt"
            | "rustup"
    ) || lower.starts_with('.')
        || Path::new(&lower)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| matches!(ext, "previous" | "bak" | "old"))
        || lower.ends_with("-uninstall")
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
/// OS/vendor directories, installed GUI application folders, package-manager
/// bin directories and Microsoft Store execution aliases are skipped so the
/// scanner never probes system utilities or launches GUI programs.
fn is_scan_dir(dir: &Path) -> bool {
    if is_system_dir(dir) || is_managed_path(dir) {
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
        !lower.contains("/applications/")
            && !lower.contains(".app/")
            && !lower.contains("/.gemini/antigravity-cli/bin")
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
            || text.starts_with("/Library/")
            || text.starts_with("/var/run/com.apple.security.cryptexd/")
            || text.starts_with("/private/var/run/com.apple.security.cryptexd/")
            || text.contains("/usr/appleinternal/")
    }
}

/// Whether the real target is owned by a package manager, GUI bundle, OS
/// framework or toolchain manager with its own scanner.
fn is_managed_path(real: &Path) -> bool {
    let mut text = real
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    if !text.ends_with('/') {
        text.push('/');
    }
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
        "/rustup/toolchains/",
        "/.cache/opencode/bin/",
        "/go/bin/",
        "/.nvm/",
        "/.volta/bin/",
        "/.bun/",
        "/.local/share/pnpm/",
        "/.rokit/bin/",
        "/.rustup/",
        "/.pyenv/",
        "/.rbenv/",
        "/.asdf/",
        "/.mise/",
        "/.gemini/antigravity-cli/bin/",
        "/microsoft/winget/packages/",
        "/microsoft/winget/links/",
        "/applications/",
        ".app/",
        "/library/apple/",
        "/library/opensc/",
        "/library/frameworks/",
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

/// Whether `path` is a `RubyGems` binstub already tracked by the `gem` ecosystem.
fn is_ruby_gem_binstub(path: &Path) -> bool {
    #[cfg(unix)]
    {
        let Ok(metadata) = std::fs::metadata(path) else {
            return false;
        };
        if metadata.len() == 0 || metadata.len() > 4096 {
            return false;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return false;
        };
        text.starts_with("#!")
            && (text.contains("Gem.activate_bin_path") || text.contains("Gem.bin_path"))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

#[cfg(test)]
mod tests;
