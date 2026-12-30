//! Tauri commands for searching, previewing and removing update sources.

use chipacabra_core::config::Profile;
use chipacabra_core::ops;
use chipacabra_core::scan::normalize;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{AppState, UnmanagedView, resolve_profile};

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
    /// Heuristic match score between 0 and 100.
    score: i32,
    /// Match confidence bucket (`high`, `medium`, `low`).
    confidence_level: String,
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
            score: matched.score,
            confidence_level: chipacabra_core::matching::confidence_level(matched.score).to_owned(),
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

/// Validates a repository URL or package id and previews the resulting rule.
#[tauri::command]
pub(crate) async fn preview_source(
    profile_path: Option<String>,
    name: String,
    provider: String,
    id: String,
) -> Result<ops::LearnPreview, String> {
    let path = resolve_profile(profile_path);
    tauri::async_runtime::spawn_blocking(move || {
        let profile = Profile::load_or_default_merged(&path).unwrap_or_default();
        let apps = chipacabra_core::scan::installed_apps();
        ops::learn_preview(&profile, &apps, &name, &provider, &id)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("source preview task failed: {error}"))?
}

/// Removes a learned host rule and returns the app as unmanaged when it is uncovered now.
#[tauri::command]
pub(crate) async fn remove_source_rule(
    profile_path: Option<String>,
    name: String,
    provider: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<UnmanagedView>, String> {
    let path = resolve_profile(profile_path);
    let task_name = name.clone();
    let task_provider = provider.clone();
    let (removed_id, unmanaged) = tauri::async_runtime::spawn_blocking(move || {
        let mut profile = Profile::load_or_default(&path).map_err(|error| error.to_string())?;
        let removed_id = profile
            .find(&task_name, &task_provider)
            .map(|rule| rule.id.clone());
        if !profile.remove_rule(&task_name, &task_provider) {
            return Err(format!("no {task_provider} rule for {task_name:?}"));
        }
        profile.save(&path).map_err(|error| error.to_string())?;
        let _ = chipacabra_core::gist_sync::auto_sync(&path);
        let merged = Profile::load_or_default_merged(&path).unwrap_or(profile);
        let apps = chipacabra_core::scan::installed_apps();
        let key = normalize::coverage_key(&task_name);
        let unmanaged = ops::unmanaged_apps_with_updates(&merged, &apps, &[], &[])
            .into_iter()
            .find(|app| normalize::coverage_key(&app.name) == key)
            .map(|app| UnmanagedView::from_app(&app, ops::unmanaged_reason_message(&app)));
        Ok((removed_id, unmanaged))
    })
    .await
    .map_err(|error| format!("remove source task failed: {error}"))??;
    let key = normalize::coverage_key(&name);
    let removed = |update: &chipacabra_core::model::AppUpdate| {
        update.provider == provider
            && (normalize::coverage_key(&update.app.name) == key
                || removed_id
                    .as_deref()
                    .is_some_and(|id| update.package.eq_ignore_ascii_case(id)))
    };
    let remaining = {
        let mut cached = state
            .updates
            .lock()
            .map_err(|_| "update cache is poisoned".to_owned())?;
        let mut skipped = state
            .skipped
            .lock()
            .map_err(|_| "skipped update cache is poisoned".to_owned())?;
        let mut up_to_date = state
            .up_to_date
            .lock()
            .map_err(|_| "up-to-date cache is poisoned".to_owned())?;
        cached.retain(|update| !removed(update));
        skipped.retain(|update| !removed(update));
        up_to_date.retain(|item| {
            !(item.provider == provider && normalize::coverage_key(&item.app.name) == key)
        });
        cached.len()
    };
    crate::check_cache::invalidate(&state);
    crate::tray::set_count(&app, remaining);
    Ok(unmanaged)
}
