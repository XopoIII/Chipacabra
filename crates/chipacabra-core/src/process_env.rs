//! PATH augmentation for providers launched from GUI or scheduler contexts.
//!
//! Applications started from Finder or a desktop launcher inherit a minimal
//! `PATH` that omits Homebrew, user-local tools and language package managers.
//! Every child command built by chipacabra therefore receives a merged `PATH`
//! with the standard tool locations appended.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// Merges the current `PATH` with standard tool directories.
pub(crate) fn path_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map_or_else(Vec::new, |path| std::env::split_paths(&path).collect());
    for dir in extra_dirs() {
        if !dirs.iter().any(|existing| same_dir(existing, &dir)) {
            dirs.push(dir);
        }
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

#[cfg(test)]
mod tests {
    use super::path_dirs;

    #[test]
    fn path_dirs_are_stable_and_include_user_bin() {
        let first = path_dirs();
        let second = path_dirs();
        assert_eq!(first, second);
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
        if let Some(home) = home {
            let expected = std::path::PathBuf::from(home).join(".local/bin");
            assert!(first.contains(&expected));
        }
    }
}
