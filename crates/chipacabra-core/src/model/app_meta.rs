//! Platform metadata attached to scanned applications.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::is_false;
use super::{PackageSourceKind, VersionSource};

/// Platform metadata that complements [`InstalledApp`].
///
/// All fields are optional and serialized flattened, so a `cpc scan --json`
/// entry carries them next to the core fields.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppMeta {
    /// Homebrew tap that owns the installed cask or formula (`homebrew/core`, `owner/repo`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brew_tap: Option<String>,
    /// Exact Homebrew executable that owns the installed cask or formula.
    ///
    /// Keeps checks, upgrades and uninstalls on the same Homebrew prefix even
    /// when several installations exist (for example Apple Silicon
    /// `/opt/homebrew` and an old Intel `/usr/local`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brew_path: Option<PathBuf>,
    /// Scoop bucket that provided the installed package (`main`, `extras`, custom bucket).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scoop_bucket: Option<String>,
    /// macOS bundle identifier (`CFBundleIdentifier`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    /// Installer receipts (`pkgutil --pkgs`) that own files of this app.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub receipts: Vec<String>,
    /// Homebrew cask token when the app came from a cask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cask_token: Option<String>,
    /// Homebrew formula name for command-line packages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    /// Mac App Store ADAM id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adam_id: Option<u64>,
    /// Sparkle appcast URL from `SUFeedURL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sparkle_feed: Option<String>,
    /// Sparkle `EdDSA` public key from `SUPublicEDKey`, in `base64`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sparkle_public_key: Option<String>,
    /// Google updater endpoint from `KSUpdateURL` in `Info.plist`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ks_update_url: Option<String>,
    /// `CFBundleVersion` (build number) when it differs from the short version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_version: Option<String>,
    /// App group identifiers from the code signature entitlements.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub group_ids: Vec<String>,
    /// Path of the `.app` bundle this entry describes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_path: Option<PathBuf>,
    /// Whether the uninstall entry is orphaned: its recorded files are gone.
    #[serde(default, skip_serializing_if = "is_false")]
    pub orphaned: bool,
    /// Scoop package name when the application is managed by Scoop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scoop_package: Option<String>,
    /// Chocolatey package id when the application is managed by Chocolatey.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chocolatey_package: Option<String>,
    /// `MacPorts` port name when the application belongs to a port.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macports_port: Option<String>,
    /// Language package ecosystem that owns this entry (`npm`, `nvm`, `cargo`, `pip`, `pipx`, `gem`, `go`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<String>,
    /// Package identifier inside the ecosystem (npm package, crate, Python distribution, gem or Go module).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem_package: Option<String>,
    /// Variant inside the ecosystem, such as the nvm-managed Node version directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem_target: Option<String>,
    /// XDG desktop-entry id (file name without `.desktop`) on Linux.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop_id: Option<String>,
    /// Path of the `.desktop` file that described this application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop_file: Option<PathBuf>,
    /// Flatpak application id (`org.example.App`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flatpak_id: Option<String>,
    /// Snap package name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snap_name: Option<String>,
    /// Icon name as written in a desktop entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Linux distribution package that owns the desktop entry, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linux_package: Option<String>,
    /// Whether this entry is a command-line tool rather than a GUI app.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cli: bool,
    /// Where the installed version came from, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_source: Option<VersionSource>,
    /// Where a Linux distribution package (or package update) came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_source: Option<PackageSourceKind>,
    /// Install date reported by installer or package metadata (`YYYY-MM-DD`), when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_date: Option<String>,
    /// Unix timestamp of the last successful Chipacabra update for this app, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<u64>,
    /// Installed gems that declare this gem as a runtime dependency.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_by: Vec<String>,
}
