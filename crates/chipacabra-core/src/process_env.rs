//! Child-process environment preparation for host commands.
//!
//! Applications started from Finder, a desktop launcher, or a Linux `AppImage`
//! inherit an environment that breaks external host tools:
//! - Minimal `PATH` omits Homebrew, user-local tools and language package
//!   managers, so every child command receives a merged `PATH`.
//! - A Linux `AppImage`'s `AppRun` injects `$APPDIR`-scoped `LD_LIBRARY_PATH`,
//!   `PYTHONHOME`, `PYTHONPATH`, `XDG_DATA_DIRS`, `GTK_*`, `GIO_MODULE_DIR`
//!   and related variables for the bundled GUI runtime. Inheriting those into
//!   host tools (`pacman`, `flatpak`, `fwupdmgr`, `pip`, `pipx`, `xdg-open`)
//!   causes dynamic-linker symbol errors and Python startup failures, so host
//!   child commands have `AppImage`-scoped entries stripped while the GUI
//!   process keeps its own environment untouched.

#[cfg(any(target_os = "linux", all(unix, test)))]
use std::ffi::OsStr;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Colon-separated path-list environment variables that `AppRun` and GTK
/// `AppImage` hooks prepend with `$APPDIR/...` entries.
#[cfg(any(target_os = "linux", all(unix, test)))]
const APPIMAGE_PATH_LIST_VARS: [&str; 9] = [
    "LD_LIBRARY_PATH",
    "PYTHONPATH",
    "XDG_DATA_DIRS",
    "PERLLIB",
    "GSETTINGS_SCHEMA_DIR",
    "QT_PLUGIN_PATH",
    "GST_PLUGIN_SYSTEM_PATH",
    "GST_PLUGIN_SYSTEM_PATH_1_0",
    "GI_TYPELIB_PATH",
];

/// Single-path environment variables that `AppRun` and GTK `AppImage` hooks
/// point inside `$APPDIR`.
#[cfg(any(target_os = "linux", all(unix, test)))]
const APPIMAGE_SINGLE_PATH_VARS: [&str; 7] = [
    "PYTHONHOME",
    "GTK_DATA_PREFIX",
    "GTK_EXE_PREFIX",
    "GTK_PATH",
    "GTK_IM_MODULE_FILE",
    "GDK_PIXBUF_MODULE_FILE",
    "GIO_MODULE_DIR",
];

/// Runtime metadata variables injected by the `AppImage` launcher that should
/// not leak into unrelated host tools.
#[cfg(any(target_os = "linux", all(unix, test)))]
const APPIMAGE_RUNTIME_VARS: [&str; 4] = ["APPDIR", "APPIMAGE", "ARGV0", "OWD"];

/// Standard user and package-manager directories to add to `PATH`.
fn extra_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let home = PathBuf::from(home);
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join("bin"));
        dirs.push(home.join(".opencode/bin"));
        dirs.push(home.join(".claude/bin"));
        dirs.push(home.join(".claude/local"));
        dirs.push(home.join(".codex/bin"));
        dirs.push(home.join(".cargo/bin"));
        dirs.push(home.join("go/bin"));
        dirs.push(home.join(".bun/bin"));
        dirs.push(home.join(".volta/bin"));
        dirs.push(home.join(".npm-global/bin"));
        dirs.push(home.join(".local/share/pnpm"));
        #[cfg(windows)]
        {
            if let Some(appdata) = std::env::var_os("APPDATA") {
                dirs.push(PathBuf::from(appdata).join("npm"));
            }
            if let Some(local) = std::env::var_os("LOCALAPPDATA") {
                let local = PathBuf::from(local);
                dirs.push(local.join("agy").join("bin"));
                dirs.push(local.join("pnpm"));
                dirs.push(local.join("Microsoft/WinGet/Links"));
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/opt/homebrew/sbin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
        dirs.push(PathBuf::from("/usr/local/sbin"));
    }
    #[cfg(all(not(target_os = "macos"), not(windows)))]
    {
        dirs.push(PathBuf::from("/usr/local/bin"));
        dirs.push(PathBuf::from("/home/linuxbrew/.linuxbrew/bin"));
    }
    dirs
}

/// Active Linux `AppImage` mount directory (`$APPDIR`), when running inside one.
#[cfg(target_os = "linux")]
fn active_appdir() -> Option<PathBuf> {
    std::env::var_os("APPDIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Non-Linux builds never run inside an `AppImage`.
#[cfg(not(target_os = "linux"))]
fn active_appdir() -> Option<PathBuf> {
    None
}

/// Whether `path` equals or lies inside `appdir` (ignoring redundant slashes).
#[cfg(any(target_os = "linux", all(unix, test)))]
fn is_within_appdir(path: &Path, appdir: &Path) -> bool {
    !path.as_os_str().is_empty() && path.starts_with(appdir)
}

/// Removes empty entries and entries pointing into `appdir` from a path-list value.
#[cfg(any(target_os = "linux", all(unix, test)))]
fn strip_appdir_from_path_list(value: &OsStr, appdir: &Path) -> Option<OsString> {
    let kept: Vec<PathBuf> = std::env::split_paths(value)
        .filter(|entry| !entry.as_os_str().is_empty() && !is_within_appdir(entry, appdir))
        .collect();
    (!kept.is_empty())
        .then(|| std::env::join_paths(kept).ok())
        .flatten()
}

/// Whether `command` already sets or removes `name` explicitly.
#[cfg(any(target_os = "linux", all(unix, test)))]
fn has_explicit_env(command: &Command, name: &str) -> bool {
    command
        .get_envs()
        .any(|(key, _)| key.to_string_lossy().eq_ignore_ascii_case(name))
}

/// Merges the current `PATH` with standard tool directories, stripping any
/// mounted `AppImage` `$APPDIR` entries on Linux.
pub(crate) fn path_dirs() -> Vec<PathBuf> {
    let appdir = active_appdir();
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map_or_else(Vec::new, |path| {
        std::env::split_paths(&path)
            .filter(|dir| {
                !dir.as_os_str().is_empty()
                    && appdir.as_deref().is_none_or(|root| !dir.starts_with(root))
            })
            .collect()
    });
    for dir in extra_dirs() {
        if !dirs.iter().any(|existing| same_dir(existing, &dir)) {
            dirs.push(dir);
        }
    }
    dirs
}

/// Returns host `XDG_DATA_DIRS` directories without any mounted `AppImage`
/// `$APPDIR` entries, falling back to the XDG default list when empty.
#[cfg(target_os = "linux")]
pub(crate) fn xdg_data_dirs() -> Vec<PathBuf> {
    xdg_data_dirs_from(
        std::env::var_os("XDG_DATA_DIRS").as_deref(),
        active_appdir().as_deref(),
    )
}

/// Pure implementation of `xdg_data_dirs` for tests.
#[cfg(any(target_os = "linux", all(unix, test)))]
fn xdg_data_dirs_from(raw: Option<&OsStr>, appdir: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(raw) = raw {
        for dir in std::env::split_paths(raw) {
            if dir.as_os_str().is_empty() {
                continue;
            }
            if appdir.is_some_and(|root| is_within_appdir(&dir, root)) {
                continue;
            }
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    if dirs.is_empty() {
        dirs.push(PathBuf::from("/usr/local/share"));
        dirs.push(PathBuf::from("/usr/share"));
    }
    dirs
}

/// Whether two path entries refer to the same directory on this platform.
fn same_dir(left: &Path, right: &Path) -> bool {
    #[cfg(windows)]
    {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

/// Joined `PATH` value for child commands.
pub(crate) fn merged_path() -> Option<OsString> {
    let dirs = path_dirs();
    (!dirs.is_empty())
        .then(|| std::env::join_paths(dirs).ok())
        .flatten()
}

/// Applies the merged `PATH` to one child command unless it already overrides
/// `PATH` explicitly.
pub(crate) fn apply_path(command: &mut Command) {
    let has_path = command
        .get_envs()
        .any(|(key, value)| value.is_some() && key.to_string_lossy().eq_ignore_ascii_case("PATH"));
    if has_path {
        return;
    }
    if let Some(path) = merged_path() {
        command.env("PATH", path);
    }
}

/// Sanitizes `AppImage`-injected variables on `command` using `lookup` for tests
/// and runtime execution.
#[cfg(any(target_os = "linux", all(unix, test)))]
fn sanitize_appimage_env_with<F>(command: &mut Command, appdir: &Path, lookup: F)
where
    F: Fn(&str) -> Option<OsString>,
{
    for var in APPIMAGE_PATH_LIST_VARS {
        if has_explicit_env(command, var) {
            continue;
        }
        let Some(value) = lookup(var) else {
            continue;
        };
        match strip_appdir_from_path_list(&value, appdir) {
            Some(cleaned) if cleaned != value => {
                command.env(var, cleaned);
            }
            Some(_) => {}
            None => {
                command.env_remove(var);
            }
        }
    }

    let mut cleared_pythonhome = false;
    let mut cleared_gtk_prefix = false;
    for var in APPIMAGE_SINGLE_PATH_VARS {
        if has_explicit_env(command, var) {
            continue;
        }
        let Some(value) = lookup(var) else {
            continue;
        };
        if is_within_appdir(Path::new(&value), appdir) {
            command.env_remove(var);
            if var == "PYTHONHOME" {
                cleared_pythonhome = true;
            } else if var == "GTK_DATA_PREFIX" {
                cleared_gtk_prefix = true;
            }
        }
    }

    if cleared_pythonhome
        && !has_explicit_env(command, "PYTHONDONTWRITEBYTECODE")
        && lookup("PYTHONDONTWRITEBYTECODE").is_some()
    {
        command.env_remove("PYTHONDONTWRITEBYTECODE");
    }

    if cleared_gtk_prefix
        && !has_explicit_env(command, "GTK_THEME")
        && lookup("APPIMAGE_GTK_THEME").is_none()
        && let Some(theme) = lookup("GTK_THEME")
        && matches!(theme.to_str(), Some("Adwaita:dark" | "Adwaita:light"))
    {
        command.env_remove("GTK_THEME");
    }

    for var in APPIMAGE_RUNTIME_VARS {
        if !has_explicit_env(command, var) && lookup(var).is_some() {
            command.env_remove(var);
        }
    }
}

/// Reads one environment variable by name for [`sanitize_appimage_env_with`].
#[cfg(target_os = "linux")]
fn read_env(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

/// Prepares an external host command with merged `PATH` and, when running from
/// a Linux `AppImage`, strips `AppImage`-scoped library, Python, GTK and XDG
/// environment variables so host binaries load host libraries.
pub fn apply_host_env(command: &mut Command) {
    apply_path(command);
    #[cfg(target_os = "linux")]
    if let Some(appdir) = active_appdir() {
        sanitize_appimage_env_with(command, &appdir, read_env);
    }
}

/// Returns the environment overrides (`Some`) and removals (`None`) that
/// [`apply_host_env`] applies to host child commands, for non-`std::process`
/// command builders such as PTY sessions.
#[must_use]
pub fn host_env_adjustments() -> Vec<(String, Option<OsString>)> {
    let mut probe = Command::new("");
    apply_host_env(&mut probe);
    probe
        .get_envs()
        .map(|(key, value)| {
            (
                key.to_string_lossy().into_owned(),
                value.map(ToOwned::to_owned),
            )
        })
        .collect()
}

/// Locates an executable in the merged host `PATH` directories.
#[must_use]
pub fn find_program(name: &str) -> Option<PathBuf> {
    path_dirs()
        .into_iter()
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::collections::BTreeMap;
    #[cfg(unix)]
    use std::ffi::{OsStr, OsString};
    #[cfg(unix)]
    use std::path::Path;
    use std::path::PathBuf;
    #[cfg(unix)]
    use std::process::Command;

    use super::path_dirs;
    #[cfg(unix)]
    use super::{sanitize_appimage_env_with, strip_appdir_from_path_list, xdg_data_dirs_from};

    #[test]
    fn path_dirs_are_stable_and_include_user_bin() {
        let first = path_dirs();
        let second = path_dirs();
        assert_eq!(first, second);
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
        if let Some(home) = home {
            let expected = PathBuf::from(home).join(".local/bin");
            assert!(first.contains(&expected));
        }
    }

    #[cfg(unix)]
    #[test]
    fn strips_appdir_and_empty_entries_from_path_lists() {
        let appdir = Path::new("/tmp/.mount_chipacgpnAGo");
        let only_appdir =
            OsStr::new("/tmp/.mount_chipacgpnAGo/usr/lib/:/tmp/.mount_chipacgpnAGo//usr/lib64/:");
        assert_eq!(strip_appdir_from_path_list(only_appdir, appdir), None);

        let mixed = OsStr::new(
            "/tmp/.mount_chipacgpnAGo/usr/lib/:/usr/local/lib:/tmp/.mount_chipacgpnAGo/lib/:",
        );
        assert_eq!(
            strip_appdir_from_path_list(mixed, appdir),
            Some(OsString::from("/usr/local/lib"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn sanitizes_appimage_env_without_clobbering_explicit_overrides() {
        let appdir = Path::new("/tmp/.mount_chipacgpnAGo");
        let mut fake_env: BTreeMap<&str, OsString> = BTreeMap::new();
        fake_env.insert("APPDIR", OsString::from("/tmp/.mount_chipacgpnAGo"));
        fake_env.insert(
            "APPIMAGE",
            OsString::from("/home/user/Chipacabra-x86_64.AppImage"),
        );
        fake_env.insert("ARGV0", OsString::from("./Chipacabra-x86_64.AppImage"));
        fake_env.insert("OWD", OsString::from("/home/user"));
        fake_env.insert(
            "LD_LIBRARY_PATH",
            OsString::from("/tmp/.mount_chipacgpnAGo/usr/lib/:/tmp/.mount_chipacgpnAGo/lib/:"),
        );
        fake_env.insert(
            "PYTHONHOME",
            OsString::from("/tmp/.mount_chipacgpnAGo/usr/"),
        );
        fake_env.insert(
            "PYTHONPATH",
            OsString::from("/tmp/.mount_chipacgpnAGo/usr/share/pyshared/:"),
        );
        fake_env.insert("PYTHONDONTWRITEBYTECODE", OsString::from("1"));
        fake_env.insert(
            "GTK_DATA_PREFIX",
            OsString::from("/tmp/.mount_chipacgpnAGo"),
        );
        fake_env.insert("GTK_THEME", OsString::from("Adwaita:dark"));
        fake_env.insert(
            "GIO_MODULE_DIR",
            OsString::from("/tmp/.mount_chipacgpnAGo//usr/lib/gio/modules"),
        );
        fake_env.insert(
            "XDG_DATA_DIRS",
            OsString::from("/tmp/.mount_chipacgpnAGo/usr/share:/usr/share:/usr/local/share"),
        );

        let mut command = Command::new("pacman");
        command.env("PYTHONPATH", "/custom/site");
        sanitize_appimage_env_with(&mut command, appdir, |key| fake_env.get(key).cloned());

        let envs: BTreeMap<String, Option<String>> = command
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|val| val.to_string_lossy().into_owned()),
                )
            })
            .collect();

        assert_eq!(envs.get("LD_LIBRARY_PATH"), Some(&None));
        assert_eq!(envs.get("PYTHONHOME"), Some(&None));
        assert_eq!(envs.get("PYTHONDONTWRITEBYTECODE"), Some(&None));
        assert_eq!(envs.get("GTK_DATA_PREFIX"), Some(&None));
        assert_eq!(envs.get("GTK_THEME"), Some(&None));
        assert_eq!(envs.get("GIO_MODULE_DIR"), Some(&None));
        assert_eq!(envs.get("APPDIR"), Some(&None));
        assert_eq!(envs.get("APPIMAGE"), Some(&None));
        assert_eq!(envs.get("ARGV0"), Some(&None));
        assert_eq!(envs.get("OWD"), Some(&None));
        assert_eq!(
            envs.get("PYTHONPATH"),
            Some(&Some("/custom/site".to_owned()))
        );
        assert_eq!(
            envs.get("XDG_DATA_DIRS"),
            Some(&Some("/usr/share:/usr/local/share".to_owned()))
        );
    }

    #[cfg(unix)]
    #[test]
    fn xdg_data_dirs_strips_appdir_and_falls_back_to_defaults() {
        let appdir = Path::new("/tmp/.mount_chipac");
        let dirs = xdg_data_dirs_from(
            Some(OsStr::new(
                "/tmp/.mount_chipac/usr/share:/usr/share:/usr/share:/usr/local/share",
            )),
            Some(appdir),
        );
        assert_eq!(
            dirs,
            vec![
                PathBuf::from("/usr/share"),
                PathBuf::from("/usr/local/share")
            ]
        );
        let fallback = xdg_data_dirs_from(
            Some(OsStr::new("/tmp/.mount_chipac/usr/share:")),
            Some(appdir),
        );
        assert_eq!(
            fallback,
            vec![
                PathBuf::from("/usr/local/share"),
                PathBuf::from("/usr/share")
            ]
        );
    }
}
