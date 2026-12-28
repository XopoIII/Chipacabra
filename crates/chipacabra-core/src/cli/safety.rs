//! Safety filters for standalone CLI probing and discovery.
//!
//! Probing runs every candidate executable with `--version`, so names that
//! look like uninstallers, installers, updaters or Chipacabra itself must be
//! rejected before anything is spawned. Candidate paths inside Chipacabra's
//! own installation directory are rejected as well.

use std::path::{Component, Path};

/// Known executable stems that are never standalone CLI tools.
const IGNORED_STEMS: &[&str] = &[
    "cpc",
    "chipacabra",
    "chipacabra-gui",
    "uninstall",
    "node",
    "npm",
    "npx",
    "corepack",
    "codex-code-mode-host",
    "opensc-uninstall",
    // Rust toolchain proxies; managed by rustup, not standalone tools.
    "cargo",
    "cargo-clippy",
    "cargo-fmt",
    "cargo-miri",
    "clippy-driver",
    "rls",
    "rust-analyzer",
    "rust-gdb",
    "rust-gdbgui",
    "rust-lldb",
    "rustc",
    "rustdoc",
    "rustfmt",
    "rustup",
];

/// Whether `stem` names an executable that must never be probed or listed.
pub(super) fn is_ignored_name(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    if IGNORED_STEMS.contains(&lower.as_str()) {
        return true;
    }
    if lower.starts_with('.')
        || Path::new(&lower)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| matches!(ext, "previous" | "bak" | "old"))
    {
        return true;
    }
    // Uninstallers, installers and updaters are not CLI tools. Running one
    // with `--version` can uninstall an application or modify the system.
    lower.contains("uninstall")
        || lower.starts_with("unins")
        || lower.starts_with("uninst")
        || lower.contains("chipacabra")
        || lower.starts_with("cpc-")
        || is_helper_name(&lower)
}

/// Whether a stem looks like a setup, update or maintenance helper.
fn is_helper_name(lower: &str) -> bool {
    let prefixed = |prefix: &str| {
        lower == prefix
            || lower.starts_with(&format!("{prefix}-"))
            || lower.starts_with(&format!("{prefix}_"))
    };
    prefixed("setup")
        || prefixed("install")
        || lower.starts_with("installer")
        || prefixed("update")
        || lower.starts_with("updater")
        || prefixed("maintenance")
        || prefixed("repair")
        || prefixed("remove")
        || prefixed("helper")
        || lower.starts_with("crashpad")
        || lower.starts_with("crashreport")
}

/// Whether `path` is Chipacabra itself or lies inside its own installation.
pub(super) fn is_own_path(path: &Path) -> bool {
    if has_own_component(path) {
        return true;
    }
    let resolved = super::canonical_path(path);
    if has_own_component(&resolved) {
        return true;
    }
    same_as_current_exe(&resolved)
}

/// Whether any path component names Chipacabra's installation directory.
fn has_own_component(path: &Path) -> bool {
    path.components().any(|component| match component {
        Component::Normal(part) => part.to_str().is_some_and(|part| {
            let lower = part.to_ascii_lowercase();
            matches!(lower.as_str(), "chipacabra" | "chipacabra.app")
        }),
        _ => false,
    })
}

/// Whether `path` is the currently running executable.
fn same_as_current_exe(path: &Path) -> bool {
    let Ok(current) = std::env::current_exe() else {
        return false;
    };
    let current = super::canonical_path(&current);
    paths_equal(&current, path)
}

/// Compares two canonical paths using platform case rules.
fn paths_equal(left: &Path, right: &Path) -> bool {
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

#[cfg(test)]
mod tests {
    use super::{is_ignored_name, is_own_path};
    use std::path::Path;

    #[test]
    fn rejects_uninstallers_installers_and_own_names() {
        for name in [
            "unins000",
            "uninst",
            "uninstaller",
            "Uninstall Chipacabra",
            "foo-uninstall",
            "setup",
            "setup-x64",
            "installer",
            "install-helper",
            "update",
            "updater",
            "maintenance",
            "repair",
            "crashpad_handler",
            "chipacabra-update",
            "cpc-helper",
        ] {
            assert!(is_ignored_name(name), "{name} must be ignored");
        }
        for name in ["codex", "claude", "fd", "ripgrep"] {
            assert!(!is_ignored_name(name), "{name} must stay visible");
        }
    }

    #[test]
    fn rejects_paths_inside_own_installation() {
        assert!(is_own_path(Path::new(
            r"C:\Users\me\AppData\Local\Chipacabra\uninstall.exe"
        )));
        assert!(is_own_path(Path::new(
            r"C:\Users\me\AppData\Local\Programs\chipacabra\cpc.exe"
        )));
        assert!(is_own_path(Path::new("/opt/tools/chipacabra/bin/tool")));
        assert!(!is_own_path(Path::new("/home/me/.local/bin/other")));
    }
}
