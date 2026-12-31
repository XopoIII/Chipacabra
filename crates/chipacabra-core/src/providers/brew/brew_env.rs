//! Homebrew executable discovery and quiet command environment.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::model::AppUpdate;
use crate::providers::ProviderError;

use super::failure_detail;

/// Homebrew executable used for checks when an update has no recorded path.
///
/// Prefers the native Apple Silicon prefix over a legacy Intel installation
/// regardless of the inherited `PATH`, then falls back to `PATH` discovery.
pub fn program() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let preferred = if cfg!(target_arch = "aarch64") {
            "/opt/homebrew/bin/brew"
        } else {
            "/usr/local/bin/brew"
        };
        if Path::new(preferred).is_file() {
            return PathBuf::from(preferred);
        }
    }
    crate::process_env::find_program("brew").unwrap_or_else(|| PathBuf::from("brew"))
}

/// Homebrew executable owning an update, when the scan recorded one.
pub(super) fn program_for(update: &AppUpdate) -> PathBuf {
    update.app.meta.brew_path.clone().unwrap_or_else(program)
}

/// Homebrew prefix (`/opt/homebrew`, `/usr/local`, ...) for a brew executable.
pub fn prefix(program: &Path) -> PathBuf {
    program
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from("/usr/local"), Path::to_path_buf)
}

/// Whether any of `needles` occurs in `haystack`.
pub(super) fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

/// Homebrew's cache directory, honoring `HOMEBREW_CACHE`.
pub(super) fn homebrew_cache_dir() -> Option<PathBuf> {
    if let Some(cache) = std::env::var_os("HOMEBREW_CACHE")
        && !cache.is_empty()
    {
        return Some(PathBuf::from(cache));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Caches/Homebrew"))
}

/// Total size of regular files under `root`; missing paths count as zero.
pub(super) fn directory_size(root: &Path) -> u64 {
    let mut total = 0_u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                stack.push(entry.path());
            } else if metadata.is_file() {
                total = total.saturating_add(metadata.len());
            }
        }
    }
    total
}

/// Keeps Homebrew quiet and non-interactive.
///
/// `brew outdated` keeps Homebrew's own auto-update enabled so its formula
/// metadata and the Homebrew installation refresh on brew's daily schedule.
/// Explicit upgrades leave it off to avoid extra network work.
pub(super) fn prepare_env(command: &mut Command, allow_auto_update: bool) {
    if allow_auto_update {
        command.env_remove("HOMEBREW_NO_AUTO_UPDATE");
    } else {
        command.env("HOMEBREW_NO_AUTO_UPDATE", "1");
    }
    command
        .env("HOMEBREW_NO_ENV_HINTS", "1")
        .env("HOMEBREW_NO_INSTALL_CLEANUP", "1")
        .env("HOMEBREW_NO_ANALYTICS", "1")
        .env("NONINTERACTIVE", "1");
}

/// Turns a non-zero command result into a provider error.
pub(super) fn failed_output(program: &str, output: &Output) -> ProviderError {
    ProviderError::CommandFailed {
        program: program.to_owned(),
        status: output.status.to_string(),
        stderr: failure_detail(&output.stdout, &output.stderr),
    }
}
