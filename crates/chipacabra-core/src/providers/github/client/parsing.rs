//! Parsing helpers for GitHub release API responses.

use super::Release;
use crate::providers::ProviderError;

/// Parses a latest-release response; a missing endpoint means no published release.
pub(crate) fn parse_latest_release(
    package: &str,
    body: Option<String>,
) -> Result<Release, ProviderError> {
    match body {
        Some(body) => parse_release(package, &body),
        None => Err(ProviderError::NoRelease(format!(
            "github {package} has no published releases"
        ))),
    }
}

/// Parses a release response, naming the package in errors.
pub(crate) fn parse_release(package: &str, body: &str) -> Result<Release, ProviderError> {
    serde_json::from_str(body).map_err(|error| {
        ProviderError::Unavailable(format!("github {package}: invalid response: {error}"))
    })
}

/// Parses a releases-list response, naming the package in errors.
pub(super) fn parse_releases(package: &str, body: &str) -> Result<Vec<Release>, ProviderError> {
    serde_json::from_str(body).map_err(|error| {
        ProviderError::Unavailable(format!(
            "github {package}: invalid releases response: {error}"
        ))
    })
}
