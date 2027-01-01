//! Preview of a source rule before the profile is changed.

use serde::Serialize;

use super::hint::metadata_repo_hint;
use super::packages::valid_package_id;
use super::{LearnError, parse_repo_ref, synthetic_app};
use crate::config::Profile;
use crate::matching::{self, RepoCandidate};
use crate::model::{AppUpdate, InstalledApp, Scope};
use crate::ops::UpgradePlan;
use crate::providers::github::RepoPreview;
use crate::scan::normalize;

/// Preview of a source rule, including match confidence and the install plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnPreview {
    /// Provider that would be saved: `github`, `winget` or `msstore`.
    pub provider: String,
    /// Canonical rule id (repository `owner/name` or package id).
    pub id: String,
    /// Whether a host rule with the same name and provider already exists.
    pub existing: bool,
    /// Current id of the existing rule, when there is one.
    pub existing_rule_id: Option<String>,
    /// Heuristic match score between 0 and 100, when it can be computed.
    pub confidence: Option<i32>,
    /// Confidence bucket (`high`, `medium`, `low`), when a score exists.
    pub confidence_level: Option<String>,
    /// How confidence was obtained: `metadata`, `heuristic`, `package` or `manual`.
    pub confidence_source: String,
    /// Installed version of the application, when known.
    pub installed_version: Option<String>,
    /// Version or release tag the source currently offers, when known.
    pub offered_version: Option<String>,
    /// Whether the installed version is newer than the source's offered version.
    pub installed_newer_than_offered: bool,
    /// GitHub repository preview, for GitHub sources.
    pub repo: Option<RepoPreview>,
    /// Deterministic execution and verification plan for the new rule.
    pub plan: UpgradePlan,
}

/// Builds a preview for one candidate provider and id.
///
/// # Errors
/// Returns [`LearnError`] when the provider or id is invalid or the GitHub
/// preview request fails.
pub fn learn_preview(
    profile: &Profile,
    apps: &[InstalledApp],
    name: &str,
    provider: &str,
    id: &str,
) -> Result<LearnPreview, LearnError> {
    match provider {
        "github" => {
            let repo = parse_repo_ref(id).ok_or_else(|| LearnError::InvalidRepo(id.to_owned()))?;
            let preview = super::preview_github_with_profile(profile, &repo)?;
            Ok(build_github_preview(profile, apps, name, preview))
        }
        "winget" | "msstore" => {
            let id = id.trim();
            if !valid_package_id(id) {
                return Err(LearnError::InvalidRepo(id.to_owned()));
            }
            Ok(build_package_preview(profile, apps, name, provider, id))
        }
        _ => Err(LearnError::InvalidRepo(id.to_owned())),
    }
}

/// Builds a GitHub preview from an already fetched repository preview.
pub fn build_github_preview(
    profile: &Profile,
    apps: &[InstalledApp],
    name: &str,
    preview: RepoPreview,
) -> LearnPreview {
    let installed = installed_app(apps, name);
    let existing = profile.find(name, "github");
    let (confidence, confidence_source) = match installed {
        Some(app)
            if metadata_repo_hint(app)
                .is_some_and(|hint| hint.eq_ignore_ascii_case(&preview.full_name)) =>
        {
            (Some(100), "metadata")
        }
        Some(app) => {
            let candidate = RepoCandidate {
                full_name: preview.full_name.clone(),
                description: preview.description.clone(),
                stars: preview.stars,
                archived: preview.archived,
                fork: preview.fork,
                language: preview.language.clone(),
                pushed_at: preview.pushed_at.clone(),
                updated_at: None,
                html_url: preview.html_url.clone(),
            };
            (Some(matching::score(app, &candidate)), "heuristic")
        }
        None => (None, "manual"),
    };
    let update = synthetic_update(
        apps,
        name,
        "github",
        &preview.full_name,
        preview.latest_tag.clone().unwrap_or_default(),
    );
    let installed_version = installed_version(installed);
    let offered_version = preview.latest_tag.clone();
    let installed_newer_than_offered = installed_version
        .as_deref()
        .zip(offered_version.as_deref())
        .is_some_and(|(installed, offered)| {
            let installed = crate::version::AppVersion::parse(installed);
            let offered = crate::version::AppVersion::parse(offered);
            installed.numeric_cmp(&offered) == Some(std::cmp::Ordering::Greater)
        });
    LearnPreview {
        provider: "github".to_owned(),
        id: preview.full_name.clone(),
        existing: existing.is_some(),
        existing_rule_id: existing.map(|rule| rule.id.clone()),
        confidence,
        confidence_level: confidence
            .map(matching::confidence_level)
            .map(str::to_owned),
        confidence_source: confidence_source.to_owned(),
        installed_version,
        offered_version,
        installed_newer_than_offered,
        plan: crate::ops::upgrade_plan(profile, &update),
        repo: Some(preview),
    }
}

/// Builds a package-manager rule preview without a network lookup.
fn build_package_preview(
    profile: &Profile,
    apps: &[InstalledApp],
    name: &str,
    provider: &str,
    id: &str,
) -> LearnPreview {
    let installed = installed_app(apps, name);
    let existing = profile.find(name, provider);
    let update = synthetic_update(
        apps,
        name,
        provider,
        id,
        installed_version(installed).unwrap_or_default(),
    );
    LearnPreview {
        provider: provider.to_owned(),
        id: id.to_owned(),
        existing: existing.is_some(),
        existing_rule_id: existing.map(|rule| rule.id.clone()),
        confidence: None,
        confidence_level: None,
        confidence_source: "package".to_owned(),
        installed_version: installed_version(installed),
        offered_version: None,
        installed_newer_than_offered: false,
        repo: None,
        plan: crate::ops::upgrade_plan(profile, &update),
    }
}

/// Installed application matching `name`, when present in the inventory.
fn installed_app<'a>(apps: &'a [InstalledApp], name: &str) -> Option<&'a InstalledApp> {
    let wanted = normalize::name(name);
    apps.iter().find(|app| normalize::name(&app.name) == wanted)
}

/// Installed version as a display string.
fn installed_version(app: Option<&InstalledApp>) -> Option<String> {
    app.and_then(|app| app.version.as_ref())
        .map(ToString::to_string)
}

/// Synthetic update used only to build the deterministic upgrade plan.
fn synthetic_update(
    apps: &[InstalledApp],
    name: &str,
    provider: &str,
    package: &str,
    available: String,
) -> AppUpdate {
    let app = installed_app(apps, name)
        .cloned()
        .unwrap_or_else(|| synthetic_app(name));
    AppUpdate {
        app,
        package: package.to_owned(),
        available,
        provider: provider.to_owned(),
        source: None,
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: Scope::Host,
        devel: false,
    }
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
