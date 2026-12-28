//! Direct-manifest update provider for standalone CLIs not hosted on GitHub Releases.
//!
//! Currently covers Google Antigravity CLI (`agy`) using its official platform
//! JSON manifest (`version`, `url`, `sha512`), verifying the HTTPS origin and
//! SHA-512 checksum before atomically replacing the binary.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest as _, Sha512};

use crate::cache::{self, HttpCacheEntry};
use crate::model::{AppUpdate, InstalledApp, Scope};
use crate::progress::{InstallStage, ProgressEvent, ProgressSink};
use crate::providers::github::cli_install::{extract_binary, replace_binary};
use crate::providers::{Provider, ProviderCheck, ProviderError};
use crate::version::AppVersion;

/// Timeout for manifest metadata requests.
const METADATA_TIMEOUT: Duration = Duration::from_secs(20);

/// Timeout for downloading a standalone CLI payload.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(15);

/// Maximum accepted manifest response size (64 KiB).
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;

/// Maximum accepted downloaded CLI archive/binary size (512 MiB).
const MAX_PAYLOAD_BYTES: u64 = 512 * 1024 * 1024;

/// Official Antigravity CLI release manifest base URL.
const AGY_MANIFEST_BASE: &str =
    "https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests";

/// Allowed HTTPS prefix for Antigravity CLI download payloads.
const AGY_ALLOWED_PREFIX: &str =
    "https://storage.googleapis.com/antigravity-public/antigravity-cli/";

/// Public changelog link shown in update details.
const AGY_CHANGELOG_URL: &str = "https://antigravity.google/docs/changelog/?tab=cli";

/// User-Agent sent to manifest and download endpoints.
const USER_AGENT: &str = "chipacabra";

/// Provider for standalone CLI tools with first-party release manifests.
#[derive(Debug)]
pub struct CliDirect {
    cache_dir: PathBuf,
}

/// Platform release manifest published by the Antigravity CLI updater.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct AgyManifest {
    version: String,
    url: String,
    sha512: String,
}

impl CliDirect {
    /// Creates the provider using `cache_dir` for HTTP `ETag` caching.
    pub fn new(cache_dir: PathBuf) -> Self {
        Self { cache_dir }
    }

    /// Checks one installed Antigravity CLI entry against the live manifest.
    fn check_agy(&self, app: &InstalledApp) -> ProviderCheck {
        let mut found = ProviderCheck::default();
        let Some(platform) = agy_platform_key() else {
            return found;
        };
        let manifest = match self.fetch_agy_manifest(platform) {
            Ok(manifest) => manifest,
            Err(error) => {
                found.errors.push(error);
                return found;
            }
        };
        let available = AppVersion::parse(&manifest.version);
        if available.as_str().is_empty() {
            return found;
        }
        let newer = app
            .version
            .as_ref()
            .is_none_or(|installed| installed < &available);
        if newer {
            found.updates.push(AppUpdate {
                app: app.clone(),
                package: "agy".to_owned(),
                available: manifest.version,
                provider: "cli".to_owned(),
                source: Some("antigravity".to_owned()),
                current_released: None,
                available_released: None,
                release_notes: None,
                release_url: Some(AGY_CHANGELOG_URL.to_owned()),
                scope: Scope::Host,
            });
        }
        found
    }

    /// Downloads, verifies SHA-512 and atomically installs the latest `agy`.
    fn install_agy(
        &self,
        update: &AppUpdate,
        progress: ProgressSink<'_>,
    ) -> Result<(), ProviderError> {
        let platform = agy_platform_key().ok_or_else(|| {
            ProviderError::Unavailable(
                "Antigravity CLI has no release for this platform".to_owned(),
            )
        })?;
        let manifest = self.fetch_agy_manifest(platform)?;
        validate_agy_manifest(&manifest)?;
        let target = update.app.install.executable.as_deref().ok_or_else(|| {
            ProviderError::Unavailable("CLI executable path is unknown".to_owned())
        })?;
        ensure_agy_target(target)?;
        let bytes = download_with_progress(&manifest.url, &mut *progress)?;
        progress(ProgressEvent::stage(InstallStage::Verifying));
        verify_sha512(&bytes, &manifest.sha512)?;
        let asset_name = asset_name_from_url(&manifest.url);
        let payload = extract_binary(asset_name, &bytes, "antigravity")?;
        progress(ProgressEvent::stage(InstallStage::Installing));
        replace_binary(target, &payload)
    }

    /// Fetches and parses the Antigravity CLI manifest with `ETag` caching.
    fn fetch_agy_manifest(&self, platform: &str) -> Result<AgyManifest, ProviderError> {
        let url = format!("{AGY_MANIFEST_BASE}/{platform}.json");
        let cache_path = self
            .cache_dir
            .join("cli-direct")
            .join(format!("agy-{platform}.json"));
        let body = fetch_cached_json(&url, &cache_path, "antigravity cli")?;
        let manifest: AgyManifest = serde_json::from_str(&body).map_err(|error| {
            ProviderError::Unavailable(format!("antigravity cli: invalid manifest: {error}"))
        })?;
        validate_agy_manifest(&manifest)?;
        Ok(manifest)
    }
}

impl Provider for CliDirect {
    fn id(&self) -> &'static str {
        "cli"
    }

    fn check(&self, apps: &[InstalledApp]) -> ProviderCheck {
        let mut found = ProviderCheck::default();
        for app in apps {
            if !app.meta.cli {
                continue;
            }
            if crate::cli::direct_cli_id_for_app(app) == Some("agy") {
                let part = self.check_agy(app);
                found.updates.extend(part.updates);
                found.errors.extend(part.errors);
                found.leftovers.extend(part.leftovers);
                found.hints.extend(part.hints);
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
        match update.package.as_str() {
            "agy" => self.install_agy(update, progress),
            other => Err(ProviderError::Unavailable(format!(
                "cli: unsupported standalone package {other}"
            ))),
        }
    }
}

/// Refuses to replace any executable that is not named `agy`.
fn ensure_agy_target(target: &Path) -> Result<(), ProviderError> {
    if crate::cli::executable_stem(target).as_deref() != Some("agy") {
        return Err(ProviderError::Unavailable(format!(
            "refusing to replace non-agy executable {}",
            target.display()
        )));
    }
    Ok(())
}

/// Platform key expected by the Antigravity CLI manifest endpoint.
fn agy_platform_key() -> Option<&'static str> {
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(windows) {
        "windows"
    } else {
        return None;
    };
    let arch = match crate::config::platform_arch() {
        "aarch64" => "arm64",
        "x86_64" => "amd64",
        _ => return None,
    };
    Some(match (os, arch) {
        ("darwin", "arm64") => "darwin_arm64",
        ("darwin", "amd64") => "darwin_amd64",
        ("linux", "arm64") => "linux_arm64",
        ("linux", "amd64") => "linux_amd64",
        ("windows", "arm64") => "windows_arm64",
        ("windows", "amd64") => "windows_amd64",
        _ => return None,
    })
}

/// Validates manifest URL origin and SHA-512 hex syntax.
fn validate_agy_manifest(manifest: &AgyManifest) -> Result<(), ProviderError> {
    if !manifest.url.starts_with(AGY_ALLOWED_PREFIX) {
        return Err(ProviderError::Unverified {
            file: manifest.url.clone(),
            reason: "URL is outside the official Antigravity CLI release bucket".to_owned(),
        });
    }
    let hash = manifest.sha512.trim();
    if hash.len() != 128 || !hash.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(ProviderError::Unavailable(
            "antigravity cli: manifest has an invalid SHA-512 checksum".to_owned(),
        ));
    }
    Ok(())
}

/// Extracts the file name portion of a release URL, stripping query strings.
fn asset_name_from_url(url: &str) -> &str {
    let clean = url.split(['?', '#']).next().unwrap_or(url);
    clean.rsplit('/').next().unwrap_or("agy")
}

/// Verifies a SHA-512 hex digest against `bytes`.
fn verify_sha512(bytes: &[u8], expected: &str) -> Result<(), ProviderError> {
    let expected = expected
        .trim()
        .strip_prefix("sha512:")
        .unwrap_or(expected.trim())
        .to_ascii_lowercase();
    let actual = Sha512::digest(bytes)
        .iter()
        .fold(String::with_capacity(128), |mut out, byte| {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
            out
        });
    if actual == expected {
        Ok(())
    } else {
        Err(ProviderError::ChecksumMismatch { expected, actual })
    }
}

/// Fetches a JSON document with `ETag` revalidation.
fn fetch_cached_json(url: &str, cache_path: &Path, label: &str) -> Result<String, ProviderError> {
    let cached = cache::load(cache_path);
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(METADATA_TIMEOUT))
        .http_status_as_error(false)
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut request = agent.get(url).header("User-Agent", USER_AGENT);
    if let Some(etag) = cached.as_ref().and_then(|entry| entry.etag.as_deref()) {
        request = request.header("If-None-Match", etag);
    }
    let mut response = request
        .call()
        .map_err(|error| ProviderError::Unavailable(format!("{label}: {error}")))?;
    let status = response.status();
    if status == ureq::http::StatusCode::NOT_MODIFIED {
        return cached.map(|entry| entry.body).ok_or_else(|| {
            ProviderError::Unavailable(format!("{label}: 304 without a cached body"))
        });
    }
    if !status.is_success() {
        return Err(ProviderError::Unavailable(format!(
            "{label}: HTTP {}",
            status.as_u16()
        )));
    }
    let etag = response
        .headers()
        .get("etag")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = crate::download::read_body_with_progress(
        response.body_mut(),
        MAX_MANIFEST_BYTES,
        &mut |_| {},
    )
    .map_err(|error| ProviderError::Unavailable(format!("{label}: {error}")))?;
    let body = String::from_utf8(bytes).map_err(|error| {
        ProviderError::Unavailable(format!("{label}: non-UTF-8 response: {error}"))
    })?;
    let _ = cache::store(
        cache_path,
        &HttpCacheEntry {
            etag,
            body: body.clone(),
        },
    );
    Ok(body)
}

/// Downloads a payload while streaming progress events.
fn download_with_progress(url: &str, progress: ProgressSink<'_>) -> Result<Vec<u8>, ProviderError> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .http_status_as_error(false)
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|error| ProviderError::Unavailable(format!("antigravity cli: {error}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(ProviderError::Unavailable(format!(
            "antigravity cli download: HTTP {}",
            status.as_u16()
        )));
    }
    crate::download::read_body_with_progress(
        response.body_mut(),
        MAX_PAYLOAD_BYTES,
        &mut |sample| {
            progress(ProgressEvent::downloading(sample));
        },
    )
    .map_err(|error| ProviderError::Unavailable(format!("antigravity cli download: {error}")))
}

#[cfg(test)]
mod tests {
    use super::{
        AgyManifest, agy_platform_key, asset_name_from_url, ensure_agy_target,
        validate_agy_manifest, verify_sha512,
    };
    use crate::providers::ProviderError;
    use sha2::{Digest as _, Sha512};
    use std::path::Path;

    #[test]
    fn refuses_to_replace_non_agy_executable() {
        #[cfg(windows)]
        let (agy, foreign) = (
            Path::new(r"C:\Users\me\AppData\Local\agy\bin\agy.exe"),
            Path::new(r"C:\Users\me\.antigravity\bin\antigravity.exe"),
        );
        #[cfg(not(windows))]
        let (agy, foreign) = (
            Path::new("/Users/me/.local/bin/agy"),
            Path::new("/Users/me/.antigravity/bin/antigravity"),
        );
        assert!(ensure_agy_target(agy).is_ok());
        assert!(ensure_agy_target(foreign).is_err());
    }

    #[test]
    fn validates_agy_manifest_origin_and_sha512() {
        let valid = AgyManifest {
            version: "1.6.4".to_owned(),
            url: "https://storage.googleapis.com/antigravity-public/antigravity-cli/1.6.4-1/darwin-arm/cli_mac_arm64.tar.gz".to_owned(),
            sha512: "a".repeat(128),
        };
        assert!(validate_agy_manifest(&valid).is_ok());
        assert_eq!(asset_name_from_url(&valid.url), "cli_mac_arm64.tar.gz");

        let bad_url = AgyManifest {
            url: "https://evil.example/cli_mac_arm64.tar.gz".to_owned(),
            ..valid.clone()
        };
        assert!(matches!(
            validate_agy_manifest(&bad_url),
            Err(ProviderError::Unverified { .. })
        ));

        let bad_hash = AgyManifest {
            sha512: "short".to_owned(),
            ..valid
        };
        assert!(validate_agy_manifest(&bad_hash).is_err());
    }

    #[test]
    fn verifies_sha512_checksums() {
        let payload = b"antigravity-cli-binary";
        let digest =
            Sha512::digest(payload)
                .iter()
                .fold(String::with_capacity(128), |mut out, byte| {
                    use std::fmt::Write as _;
                    let _ = write!(out, "{byte:02x}");
                    out
                });
        assert!(verify_sha512(payload, &digest).is_ok());
        assert!(verify_sha512(payload, &format!("sha512:{digest}")).is_ok());
        assert!(matches!(
            verify_sha512(payload, &"0".repeat(128)),
            Err(ProviderError::ChecksumMismatch { .. })
        ));
    }

    #[test]
    fn resolves_current_platform_key() {
        if cfg!(any(target_os = "macos", target_os = "linux", windows)) {
            assert!(agy_platform_key().is_some());
        }
    }
}
