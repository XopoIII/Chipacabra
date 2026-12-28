//! Tauri commands for searching and previewing update sources.

use chipacabra_core::config::Profile;
use chipacabra_core::ops;
use serde::Serialize;

use crate::resolve_profile;

/// One GitHub repository candidate shown in the Find source dialog.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SourceCandidateView {
    /// Canonical `owner/name`.
    full_name: String,
    /// Repository description.
    description: Option<String>,
    /// Star count.
    stars: u64,
    /// Primary language.
    language: Option<String>,
    /// Last push timestamp.
    pushed_at: Option<String>,
    /// Whether the repository is archived.
    archived: bool,
    /// Whether the repository is a fork.
    fork: bool,
    /// HTML URL of the repository.
    html_url: String,
}

impl SourceCandidateView {
    fn from_match(matched: &chipacabra_core::matching::RepoMatch) -> Self {
        let candidate = &matched.candidate;
        Self {
            full_name: candidate.full_name.clone(),
            description: candidate.description.clone(),
            stars: candidate.stars,
            language: candidate.language.clone(),
            pushed_at: candidate.pushed_at.clone(),
            archived: candidate.archived,
            fork: candidate.fork,
            html_url: candidate
                .html_url
                .clone()
                .unwrap_or_else(|| format!("https://github.com/{}", candidate.full_name)),
        }
    }
}

/// Searches GitHub for repositories that could host an application.
#[tauri::command]
pub(crate) async fn search_sources(
    profile_path: Option<String>,
    name: String,
) -> Result<Vec<SourceCandidateView>, String> {
    let path = resolve_profile(profile_path);
    tauri::async_runtime::spawn_blocking(move || {
        let profile = Profile::load_or_default_merged(&path).unwrap_or_default();
        let apps = chipacabra_core::scan::installed_apps();
        let matches = chipacabra_app::updates::search_github(&profile, &apps, &name)
            .map_err(|error| error.to_string())?;
        Ok::<_, String>(
            matches
                .iter()
                .map(SourceCandidateView::from_match)
                .collect(),
        )
    })
    .await
    .map_err(|error| format!("source search task failed: {error}"))?
}

/// Searches winget/msstore packages that could update an application.
#[tauri::command]
pub(crate) async fn search_package_sources(
    name: String,
) -> Result<Vec<ops::PackageCandidate>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        chipacabra_app::updates::search_package_sources(&name).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("package search task failed: {error}"))?
}

/// Validates a repository URL or `owner/repo` and previews its latest release.
#[tauri::command]
pub(crate) async fn preview_source(
    profile_path: Option<String>,
    repo: String,
) -> Result<chipacabra_core::providers::github::RepoPreview, String> {
    let path = resolve_profile(profile_path);
    tauri::async_runtime::spawn_blocking(move || {
        let profile = Profile::load_or_default_merged(&path).unwrap_or_default();
        chipacabra_app::updates::preview_github_with_profile(&profile, &repo)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("source preview task failed: {error}"))?
}
