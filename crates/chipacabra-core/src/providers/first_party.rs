//! First-party release indexes for macOS applications without a Sparkle or
//! GitHub Releases feed.
//!
//! VLC and Blender publish versioned macOS disk images and SHA-256 files from
//! their official download indexes. This provider discovers the newest stable
//! release for the current CPU architecture, verifies the published checksum
//! and installs the bundle through the shared macOS signature checks.

use std::time::Duration;

use sha2::{Digest as _, Sha256};

use crate::macos_apps::{BuiltinSource, FirstPartyApp};
use crate::model::{AppUpdate, InstalledApp, Scope};
use crate::progress::{InstallStage, ProgressEvent, ProgressSink};
use crate::providers::{Provider, ProviderCheck, ProviderError};
use crate::version::AppVersion;

/// Timeout for index and checksum requests.
const METADATA_TIMEOUT: Duration = Duration::from_secs(30);

/// Timeout for downloading an application archive.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(15);

/// Maximum accepted archive size (Blender is around 360 MiB).
const MAX_DOWNLOAD_BYTES: u64 = 800 * 1024 * 1024;

/// User-Agent sent to vendor index endpoints.
const USER_AGENT: &str = "chipacabra";

/// The first-party macOS release provider.
#[derive(Debug)]
pub struct FirstParty {
    agent: ureq::Agent,
}

/// One selected release archive from a vendor index.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ReleaseAsset {
    /// Stable version offered by the index.
    version: String,
    /// File name of the macOS disk image.
    filename: String,
    /// Absolute HTTPS download URL.
    url: String,
    /// Absolute HTTPS URL of the published SHA-256 file.
    sha256_url: String,
    /// Release notes or download page, when known.
    release_url: Option<String>,
}

impl FirstParty {
    /// Creates the provider with its HTTP client.
    pub fn new() -> Self {
        Self {
            agent: crate::network::agent_status(METADATA_TIMEOUT),
        }
    }

    /// Checks one installed application against its vendor index.
    fn check_app(
        &self,
        kind: FirstPartyApp,
        app: &InstalledApp,
    ) -> Result<Option<AppUpdate>, ProviderError> {
        let asset = self.resolve(kind)?;
        let available = AppVersion::parse(&asset.version);
        if available.as_str().is_empty() {
            return Ok(None);
        }
        let newer = app
            .version
            .as_ref()
            .is_none_or(|installed| installed < &available);
        if !newer {
            return Ok(None);
        }
        Ok(Some(AppUpdate {
            app: app.clone(),
            package: kind.package().to_owned(),
            available: asset.version,
            provider: "firstparty".to_owned(),
            source: Some(kind.package().to_owned()),
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: asset.release_url,
            scope: Scope::Host,
            devel: false,
        }))
    }

    /// Resolves the latest compatible release from the vendor index.
    fn resolve(&self, kind: FirstPartyApp) -> Result<ReleaseAsset, ProviderError> {
        match kind {
            FirstPartyApp::Vlc => self.resolve_vlc(),
            FirstPartyApp::Blender => self.resolve_blender(),
        }
    }

    /// Resolves the newest VLC macOS disk image from its download listing.
    fn resolve_vlc(&self) -> Result<ReleaseAsset, ProviderError> {
        let base = FirstPartyApp::Vlc.index_url();
        let html = self.fetch_text(base)?;
        let (version, filename) = parse_vlc_index(&html, crate::config::platform_arch())
            .ok_or_else(|| {
                ProviderError::Unavailable("firstparty vlc: no macOS release in index".to_owned())
            })?;
        let url = format!("{base}{filename}");
        let sha256_url = format!("{url}.sha256");
        Ok(ReleaseAsset {
            version,
            filename,
            url,
            sha256_url,
            release_url: None,
        })
    }

    /// Resolves the newest Blender macOS disk image from its release tree.
    fn resolve_blender(&self) -> Result<ReleaseAsset, ProviderError> {
        let base = FirstPartyApp::Blender.index_url();
        let root = self.fetch_text(base)?;
        let arch = crate::config::platform_arch();
        for directory in parse_blender_directories(&root).into_iter().take(4) {
            let directory_url = format!("{base}{directory}/");
            let html = self.fetch_text(&directory_url)?;
            let Some((version, filename)) = parse_blender_directory(&html, arch) else {
                continue;
            };
            let url = format!("{directory_url}{filename}");
            let sha256_url = format!("{directory_url}blender-{version}.sha256");
            let (major, minor) = version.split_once('.').map_or(("", ""), |(major, rest)| {
                (major, rest.split('.').next().unwrap_or(""))
            });
            let release_url = (!major.is_empty() && !minor.is_empty())
                .then(|| format!("https://www.blender.org/download/releases/{major}-{minor}/"));
            return Ok(ReleaseAsset {
                version,
                filename,
                url,
                sha256_url,
                release_url,
            });
        }
        Err(ProviderError::Unavailable(
            "firstparty blender: no macOS release in index".to_owned(),
        ))
    }

    /// Fetches a small text resource from a fixed official index.
    fn fetch_text(&self, url: &str) -> Result<String, ProviderError> {
        let mut response = self
            .agent
            .get(url)
            .header("User-Agent", USER_AGENT)
            .call()
            .map_err(|error| ProviderError::Unavailable(format!("firstparty {url}: {error}")))?;
        if !response.status().is_success() {
            return Err(ProviderError::Unavailable(format!(
                "firstparty {url}: HTTP {}",
                response.status().as_u16()
            )));
        }
        response
            .body_mut()
            .read_to_string()
            .map_err(|error| ProviderError::Unavailable(format!("firstparty {url}: {error}")))
    }

    /// Downloads one archive while streaming progress events.
    fn download(url: &str, progress: ProgressSink<'_>) -> Result<Vec<u8>, ProviderError> {
        let agent = crate::network::agent_status(DOWNLOAD_TIMEOUT);
        let mut response = agent
            .get(url)
            .header("User-Agent", USER_AGENT)
            .call()
            .map_err(|error| ProviderError::Unavailable(format!("firstparty {url}: {error}")))?;
        if !response.status().is_success() {
            return Err(ProviderError::Unavailable(format!(
                "firstparty {url}: HTTP {}",
                response.status().as_u16()
            )));
        }
        crate::download::read_body_with_progress(
            response.body_mut(),
            MAX_DOWNLOAD_BYTES,
            &mut |sample| {
                progress(ProgressEvent::downloading(sample));
            },
        )
        .map_err(|error| ProviderError::Unavailable(format!("firstparty {url}: {error}")))
    }

    /// Downloads, verifies and installs one vendor release.
    fn install(&self, update: &AppUpdate, progress: ProgressSink<'_>) -> Result<(), ProviderError> {
        let kind = match update.package.as_str() {
            "vlc" => FirstPartyApp::Vlc,
            "blender" => FirstPartyApp::Blender,
            other => {
                return Err(ProviderError::Unavailable(format!(
                    "firstparty: unsupported package {other}"
                )));
            }
        };
        let asset = self.resolve(kind)?;
        progress(ProgressEvent::stage(InstallStage::Downloading));
        let bytes = Self::download(&asset.url, progress)?;
        progress(ProgressEvent::stage(InstallStage::Verifying));
        let checksum = self.fetch_text(&asset.sha256_url)?;
        let expected = parse_sha256(&checksum, Some(&asset.filename)).ok_or_else(|| {
            ProviderError::Unavailable(format!(
                "firstparty {}: missing SHA-256 for {}",
                kind.package(),
                asset.filename
            ))
        })?;
        verify_sha256(&bytes, &expected)?;
        let destination = update.app.meta.bundle_path.as_deref().or(update
            .app
            .install
            .location
            .as_deref());
        progress(ProgressEvent::stage(InstallStage::Installing));
        crate::providers::mac_install::install_archive(
            &asset.filename,
            &bytes,
            destination,
            update.app.meta.bundle_id.as_deref(),
            Some((
                update,
                crate::trust::EvidenceSet {
                    sha256: true,
                    ..crate::trust::EvidenceSet::default()
                },
            )),
        )
    }
}

impl Default for FirstParty {
    fn default() -> Self {
        Self::new()
    }
}

impl Provider for FirstParty {
    fn id(&self) -> &'static str {
        "firstparty"
    }

    fn check(&self, apps: &[InstalledApp]) -> ProviderCheck {
        let mut found = ProviderCheck::default();
        for app in apps {
            let Some(BuiltinSource::FirstParty(kind)) = crate::macos_apps::source_for(app) else {
                continue;
            };
            match self.check_app(kind, app) {
                Ok(Some(update)) => found.updates.push(update),
                Ok(None) => {}
                Err(error) => found.errors.push(error),
            }
        }
        found
    }

    fn update(&self, update: &AppUpdate) -> Result<(), ProviderError> {
        let mut ignore = |_event: ProgressEvent| {};
        self.update_with_progress(update, &mut ignore)
    }

    fn update_with_progress(
        &self,
        update: &AppUpdate,
        progress: ProgressSink<'_>,
    ) -> Result<(), ProviderError> {
        self.install(update, progress)
    }
}

/// Extracts `href` values from the simple HTML directory listings used by
/// vendor download indexes.
fn hrefs(html: &str) -> Vec<&str> {
    html.split("href=\"")
        .skip(1)
        .filter_map(|chunk| chunk.split('"').next())
        .collect()
}

/// Whether a file name is a plain asset name without path traversal.
fn safe_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
        && !name.contains("..")
}

/// Whether a version string is a stable dotted numeric release.
fn stable_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() >= 2
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

/// Rank for an architecture token (`0` is best, `None` means incompatible).
fn architecture_rank(token: &str, arch: &str) -> Option<u8> {
    let lowered = token.to_ascii_lowercase();
    let arm = lowered.contains("arm64") || lowered.contains("aarch64");
    let x86 = lowered.contains("x86_64") || lowered == "x64" || lowered.contains("intel");
    let universal = lowered.contains("universal");
    match arch {
        "aarch64" => {
            if arm {
                Some(0)
            } else if universal {
                Some(1)
            } else {
                None
            }
        }
        "x86_64" => {
            if x86 {
                Some(0)
            } else if universal {
                Some(1)
            } else {
                None
            }
        }
        _ => universal.then_some(0),
    }
}

/// Selects the best `(version, filename)` candidate, preferring a newer
/// version and then the lower architecture rank.
fn best_candidate(candidates: Vec<(String, u8, String)>) -> Option<(String, String)> {
    candidates
        .into_iter()
        .max_by(|left, right| {
            AppVersion::parse(&left.0)
                .cmp(&AppVersion::parse(&right.0))
                .then_with(|| right.1.cmp(&left.1))
                .then_with(|| right.2.cmp(&left.2))
        })
        .map(|(version, _, filename)| (version, filename))
}

/// Parses VLC's macOS download listing into its newest compatible asset.
fn parse_vlc_index(html: &str, arch: &str) -> Option<(String, String)> {
    let mut candidates = Vec::new();
    for link in hrefs(html) {
        let Some(stem) = link.strip_suffix(".dmg") else {
            continue;
        };
        let Some(rest) = stem.strip_prefix("vlc-") else {
            continue;
        };
        let Some((version, token)) = rest.rsplit_once('-') else {
            continue;
        };
        if !stable_version(version) || !safe_filename(link) {
            continue;
        }
        let Some(rank) = architecture_rank(token, arch) else {
            continue;
        };
        candidates.push((version.to_owned(), rank, link.to_owned()));
    }
    best_candidate(candidates)
}

/// Parses Blender's release-root listing into directory names, newest first.
fn parse_blender_directories(html: &str) -> Vec<String> {
    let mut directories: Vec<(u32, u32, String)> = Vec::new();
    for link in hrefs(html) {
        let Some(name) = link.strip_suffix('/') else {
            continue;
        };
        let Some(rest) = name.strip_prefix("Blender") else {
            continue;
        };
        let Some((major, minor)) = rest.split_once('.') else {
            continue;
        };
        let (Ok(major), Ok(minor)) = (major.parse(), minor.parse()) else {
            continue;
        };
        if safe_filename(name) {
            directories.push((major, minor, name.to_owned()));
        }
    }
    directories.sort_by(|left, right| {
        (right.0, right.1)
            .cmp(&(left.0, left.1))
            .then_with(|| left.2.cmp(&right.2))
    });
    directories.into_iter().map(|(_, _, name)| name).collect()
}

/// Parses one Blender release directory into its newest compatible asset.
fn parse_blender_directory(html: &str, arch: &str) -> Option<(String, String)> {
    let mut candidates = Vec::new();
    for link in hrefs(html) {
        let is_dmg = std::path::Path::new(link)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("dmg"));
        if !safe_filename(link) || !is_dmg {
            continue;
        }
        let Some(rest) = link.strip_prefix("blender-") else {
            continue;
        };
        let Some((version, tail)) = rest.split_once("-macos") else {
            continue;
        };
        if !stable_version(version) {
            continue;
        }
        let Some(token) = tail
            .strip_prefix('-')
            .and_then(|tail| tail.strip_suffix(".dmg"))
        else {
            continue;
        };
        let Some(rank) = architecture_rank(token, arch) else {
            continue;
        };
        candidates.push((version.to_owned(), rank, link.to_owned()));
    }
    best_candidate(candidates)
}

/// Extracts a SHA-256 hash for `expected_filename` from a checksum file.
fn parse_sha256(text: &str, expected_filename: Option<&str>) -> Option<String> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        if hash.len() != 64 || !hash.chars().all(|ch| ch.is_ascii_hexdigit()) {
            continue;
        }
        if let Some(expected) = expected_filename {
            let Some(file) = parts.next() else {
                continue;
            };
            if file.trim_start_matches('*') != expected {
                continue;
            }
        }
        return Some(hash.to_ascii_lowercase());
    }
    None
}

/// Verifies a downloaded archive against an expected hex SHA-256 digest.
fn verify_sha256(bytes: &[u8], expected: &str) -> Result<(), ProviderError> {
    let actual = Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
            out
        });
    if actual == expected.to_ascii_lowercase() {
        Ok(())
    } else {
        Err(ProviderError::ChecksumMismatch {
            expected: expected.to_owned(),
            actual,
        })
    }
}

#[cfg(test)]
#[path = "first_party_tests.rs"]
mod tests;
