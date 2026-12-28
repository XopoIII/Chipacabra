//! Parsing and HTTP status helpers for GitHub API responses.

use serde::Deserialize;

use super::Release;
use crate::matching::RepoCandidate;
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

/// Parses a GitHub repository search response.
pub(super) fn parsed_search(body: &str, query: &str) -> Result<Vec<RepoCandidate>, ProviderError> {
    #[derive(Deserialize)]
    struct SearchResponse {
        #[serde(default)]
        items: Vec<RepoCandidate>,
    }
    let parsed: SearchResponse = serde_json::from_str(body).map_err(|error| {
        ProviderError::Unavailable(format!(
            "github search {query:?}: invalid response: {error}"
        ))
    })?;
    Ok(parsed.items)
}

/// Maps a non-success GitHub HTTP status to a user-facing error.
pub(crate) fn status_error(
    status: u16,
    headers: &ureq::http::HeaderMap,
    context: &str,
) -> ProviderError {
    if status == 401 {
        return ProviderError::Unauthorized(format!(
            "{context}: GitHub token is missing, invalid or expired"
        ));
    }
    let remaining = header_number(headers, "x-ratelimit-remaining");
    let reset = header_number(headers, "x-ratelimit-reset");
    let retry_after = header_number(headers, "retry-after");
    if status == 429 || (status == 403 && (remaining == Some(0) || retry_after.is_some())) {
        let suffix = reset.map_or_else(String::new, |epoch| {
            format!("; resets at {}", format_reset(epoch))
        });
        return ProviderError::RateLimited(format!("{context}{suffix}"));
    }
    if status == 404 {
        return ProviderError::NotFound(context.to_owned());
    }
    ProviderError::Unavailable(format!("{context}: HTTP {status}"))
}

/// Reads a numeric response header.
fn header_number(headers: &ureq::http::HeaderMap, name: &str) -> Option<u64> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse().ok())
}

/// Formats a Unix timestamp as UTC `HH:MM`.
pub fn format_reset(epoch: u64) -> String {
    let seconds = epoch % 86_400;
    format!("{:02}:{:02} UTC", seconds / 3600, (seconds % 3600) / 60)
}
