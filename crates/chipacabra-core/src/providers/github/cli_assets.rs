//! OS- and architecture-aware selection of standalone CLI assets in GitHub releases.

use super::assets::arch_preference;
use super::client::{Asset, Release};

/// Picks a raw binary or archive asset that contains a CLI executable for this OS/arch.
pub(super) fn select_cli_asset<'a>(
    release: &'a Release,
    pattern: Option<&str>,
    command: &str,
) -> Option<&'a Asset> {
    select_cli_asset_for(
        release,
        pattern,
        command,
        current_os(),
        crate::config::platform_arch(),
    )
}

/// Picks a CLI asset for an explicit `(target_os, target_arch)`; used by tests.
fn select_cli_asset_for<'a>(
    release: &'a Release,
    pattern: Option<&str>,
    command: &str,
    target_os: &str,
    target_arch: &str,
) -> Option<&'a Asset> {
    release
        .assets
        .iter()
        .filter(|asset| is_cli_asset_for(&asset.name, command, target_os))
        .filter(|asset| pattern.is_none_or(|pattern| asset.name.contains(pattern)))
        .min_by_key(|asset| {
            (
                os_preference(&asset.name, target_os),
                arch_preference_for(&asset.name, target_arch),
                libc_preference(&asset.name, target_os),
                archive_preference(&asset.name, target_os),
                asset.name.as_str(),
            )
        })
}

/// Canonical host OS name used for CLI asset matching.
fn current_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(windows) {
        "windows"
    } else {
        "other"
    }
}

/// Case-insensitive suffix check without a lowercase allocation.
pub(super) fn has_suffix(name: &str, suffix: &str) -> bool {
    name.len() >= suffix.len()
        && name.as_bytes()[name.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
}

/// Whether an asset is a supported compressed archive.
fn is_archive(name: &str) -> bool {
    [".tar.gz", ".tgz", ".zip", ".gz"]
        .iter()
        .any(|suffix| has_suffix(name, suffix))
}

/// Whether an asset name contains a desktop/GUI marker rather than a CLI binary.
fn is_desktop_asset(lower: &str) -> bool {
    lower.contains("-desktop-")
        || lower.contains("_desktop_")
        || lower.contains("-gui-")
        || lower.contains("_gui_")
}

/// OS classification tokens inside a release asset name.
fn asset_os_flags(lower: &str) -> (bool, bool, bool) {
    let mac = lower.contains("darwin")
        || lower.contains("macos")
        || lower.contains("apple")
        || lower.contains("-osx")
        || lower.contains("_osx")
        || lower.contains("-mac-")
        || lower.contains("_mac_");
    let linux = lower.contains("linux") || lower.contains("musl") || lower.contains("-gnu");
    let windows = lower.contains("windows")
        || lower.contains("win32")
        || lower.contains("win64")
        || lower.contains("msvc")
        || lower.contains("mingw")
        || lower.contains("-win-")
        || lower.contains("_win_")
        || has_suffix(lower, ".exe");
    (mac, linux, windows)
}

/// Whether an asset can be installed as a CLI executable on `target_os`.
fn is_cli_asset_for(name: &str, command: &str, target_os: &str) -> bool {
    if [
        ".sha256",
        ".sha256sum",
        ".sha512",
        ".sig",
        ".sigstore",
        ".asc",
        ".pem",
        ".bundle",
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
        ".apk",
        ".sh",
        ".ps1",
        ".zst",
        ".tar.xz",
        ".tar.bz2",
        ".xz",
        ".bz2",
    ]
    .iter()
    .any(|suffix| has_suffix(name, suffix))
    {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    if is_desktop_asset(&lower) {
        return false;
    }
    let (mac, linux, windows) = asset_os_flags(&lower);
    let incompatible = match target_os {
        "macos" => linux || windows || (!mac && !is_archive(&lower)),
        "linux" => mac || windows || (!linux && !is_archive(&lower)),
        "windows" => mac || linux,
        _ => false,
    };
    if incompatible {
        return false;
    }
    let command_lower = command.to_ascii_lowercase();
    let command_lower = command_lower.strip_suffix(".exe").unwrap_or(&command_lower);
    if !command_lower.is_empty() && !lower.contains(command_lower) {
        return false;
    }
    is_archive(&lower) || target_os != "windows" || has_suffix(&lower, ".exe")
}

/// Lower is better: prefer assets explicitly tagged for `target_os`.
fn os_preference(name: &str, target_os: &str) -> u8 {
    let lower = name.to_ascii_lowercase();
    let (mac, linux, windows) = asset_os_flags(&lower);
    let exact = match target_os {
        "macos" => mac,
        "linux" => linux,
        "windows" => windows,
        _ => false,
    };
    u8::from(!exact)
}

/// Lower is better: prefer an asset matching `target_arch`.
fn arch_preference_for(name: &str, target_arch: &str) -> u8 {
    if target_arch == crate::config::platform_arch() {
        return arch_preference(name);
    }
    let lowered = name.to_ascii_lowercase();
    let arm = lowered.contains("arm64") || lowered.contains("aarch64");
    let x86 = lowered.contains("x64")
        || lowered.contains("x86_64")
        || lowered.contains("amd64")
        || lowered.contains("intel");
    let universal = lowered.contains("universal");
    match target_arch {
        "aarch64" => {
            if arm || universal {
                0
            } else if x86 {
                2
            } else {
                1
            }
        }
        "x86_64" => {
            if x86 || universal {
                0
            } else if arm {
                2
            } else {
                1
            }
        }
        _ => 0,
    }
}

/// Lower is better: avoid baseline/musl fallbacks when a standard build exists.
fn libc_preference(name: &str, target_os: &str) -> u8 {
    let lower = name.to_ascii_lowercase();
    let mut score = 0_u8;
    if lower.contains("baseline") {
        score = score.saturating_add(1);
    }
    if target_os == "linux" && lower.contains("musl") {
        score = score.saturating_add(2);
    }
    score
}

/// Lower is better: prefer `.tar.gz`/`.zip` on Unix and raw `.exe`/`.zip` on Windows.
fn archive_preference(name: &str, target_os: &str) -> u8 {
    if target_os == "windows" {
        if has_suffix(name, ".exe") {
            0
        } else if has_suffix(name, ".zip") {
            1
        } else {
            2
        }
    } else if has_suffix(name, ".tar.gz") || has_suffix(name, ".tgz") {
        0
    } else if has_suffix(name, ".zip") {
        1
    } else if has_suffix(name, ".gz") {
        2
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::{is_cli_asset_for, select_cli_asset_for};
    use crate::providers::github::client::{Asset, Release};

    fn asset(name: &str) -> Asset {
        Asset {
            name: name.to_owned(),
            browser_download_url: format!("https://example.invalid/{name}"),
            digest: Some("sha256:00".to_owned()),
        }
    }

    fn release(names: &[&str]) -> Release {
        Release {
            tag_name: "v1.0.0".to_owned(),
            assets: names.iter().map(|name| asset(name)).collect(),
            published_at: None,
            body: None,
            prerelease: false,
            html_url: None,
        }
    }

    #[test]
    fn selects_platform_cli_assets() {
        assert!(is_cli_asset_for(
            "codex-x86_64-pc-windows-msvc.exe",
            "codex.exe",
            "windows"
        ));
        assert!(!is_cli_asset_for(
            "codex-aarch64-pc-windows-msvc.exe",
            "codex",
            "macos"
        ));
        assert!(is_cli_asset_for(
            "codex-aarch64-apple-darwin.tar.gz",
            "codex",
            "macos"
        ));
        assert!(!is_cli_asset_for(
            "codex-aarch64-apple-darwin.zst",
            "codex",
            "macos"
        ));
        assert!(!is_cli_asset_for(
            "codex-x86_64-apple-darwin.dmg",
            "codex",
            "macos"
        ));
        assert!(!is_cli_asset_for(
            "argument-comment-lint-aarch64-apple-darwin.tar.gz",
            "codex",
            "macos"
        ));
        assert!(!is_cli_asset_for(
            "opencode-desktop-mac-arm64.zip",
            "opencode",
            "macos"
        ));
    }

    #[test]
    fn selects_exact_assets_for_codex_claude_and_opencode() {
        let codex = release(&[
            "argument-comment-lint-aarch64-apple-darwin.tar.gz",
            "codex",
            "codex-aarch64-apple-darwin.dmg",
            "codex-aarch64-apple-darwin.tar.gz",
            "codex-aarch64-apple-darwin.zst",
            "codex-aarch64-pc-windows-msvc.exe",
            "codex-x86_64-apple-darwin.tar.gz",
            "codex-x86_64-unknown-linux-gnu.tar.gz",
        ]);
        assert_eq!(
            select_cli_asset_for(&codex, None, "codex", "macos", "aarch64")
                .map(|item| item.name.as_str()),
            Some("codex-aarch64-apple-darwin.tar.gz")
        );
        assert_eq!(
            select_cli_asset_for(&codex, None, "codex", "linux", "x86_64")
                .map(|item| item.name.as_str()),
            Some("codex-x86_64-unknown-linux-gnu.tar.gz")
        );

        let claude = release(&[
            "claude-darwin-arm64.tar.gz",
            "claude-darwin-x64.tar.gz",
            "claude-linux-arm64-musl.tar.gz",
            "claude-linux-arm64.tar.gz",
            "claude-linux-x64.tar.gz",
            "claude-win32-arm64.zip",
            "claude-win32-x64.zip",
            "SHASUMS256.txt",
        ]);
        assert_eq!(
            select_cli_asset_for(&claude, None, "claude", "macos", "aarch64")
                .map(|item| item.name.as_str()),
            Some("claude-darwin-arm64.tar.gz")
        );
        assert_eq!(
            select_cli_asset_for(&claude, None, "claude", "linux", "aarch64")
                .map(|item| item.name.as_str()),
            Some("claude-linux-arm64.tar.gz")
        );
        assert_eq!(
            select_cli_asset_for(&claude, None, "claude", "windows", "x86_64")
                .map(|item| item.name.as_str()),
            Some("claude-win32-x64.zip")
        );

        let opencode = release(&[
            "opencode-darwin-arm64.zip",
            "opencode-darwin-x64-baseline.zip",
            "opencode-darwin-x64.zip",
            "opencode-desktop-mac-arm64.dmg",
            "opencode-desktop-mac-arm64.zip",
            "opencode-desktop-win-arm64.exe",
            "opencode-linux-arm64.tar.gz",
        ]);
        assert_eq!(
            select_cli_asset_for(&opencode, None, "opencode", "macos", "aarch64")
                .map(|item| item.name.as_str()),
            Some("opencode-darwin-arm64.zip")
        );
        assert_eq!(
            select_cli_asset_for(&opencode, None, "opencode", "macos", "x86_64")
                .map(|item| item.name.as_str()),
            Some("opencode-darwin-x64.zip")
        );

        let kimi = release(&[
            "kimi-code-darwin-arm64.tar.gz",
            "kimi-code-win32-arm64.zip",
            "kimi-code-win32-x64.zip",
            "kimi-code-win32-x64.zip.sha256",
            "manifest.json",
        ]);
        assert_eq!(
            select_cli_asset_for(&kimi, None, "kimi", "windows", "x86_64")
                .map(|item| item.name.as_str()),
            Some("kimi-code-win32-x64.zip")
        );
        let chai = release(&[
            "chai-darwin-arm64.tar.gz",
            "chai-windows-x86_64.zip",
            "checksums.txt",
            "install.ps1",
        ]);
        assert_eq!(
            select_cli_asset_for(&chai, None, "chai", "windows", "x86_64")
                .map(|item| item.name.as_str()),
            Some("chai-windows-x86_64.zip")
        );
        let fd = release(&[
            "fd-v10.5.2-aarch64-apple-darwin.tar.gz",
            "fd-v10.5.2-x86_64-pc-windows-msvc.zip",
        ]);
        assert_eq!(
            select_cli_asset_for(&fd, None, "fd", "windows", "x86_64")
                .map(|item| item.name.as_str()),
            Some("fd-v10.5.2-x86_64-pc-windows-msvc.zip")
        );
    }
}
