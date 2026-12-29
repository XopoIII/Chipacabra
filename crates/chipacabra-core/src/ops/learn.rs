//! Unmanaged-app detection and GitHub rule learning.

use super::github_provider;
use crate::config::{AppRule, Profile};
use crate::matching::{self, RepoMatch};
use crate::model::InstalledApp;
use crate::providers::ProviderError;
use crate::scan::normalize;
use hint::metadata_repo_hint;

mod hint;
mod packages;
mod preview;
mod unmanaged;

pub use preview::{LearnPreview, build_github_preview, learn_preview};
pub use unmanaged::{
    UnmanagedApp, unmanaged_apps, unmanaged_apps_with_updates, unmanaged_details, unmanaged_reason,
    unmanaged_reason_message,
};

/// Error from looking up or adding a GitHub rule for an application.
#[derive(Debug)]
pub enum LearnError {
    /// GitHub returned no plausible repository.
    NoMatch,
    /// Several candidates tied closely enough that a human should choose.
    Ambiguous(Vec<RepoMatch>),
    /// The GitHub request itself failed.
    Provider(ProviderError),
    /// The supplied repository reference is not `owner/repo` or a GitHub URL.
    InvalidRepo(String),
}

impl std::fmt::Display for LearnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoMatch => f.write_str("no GitHub repository looks like this application"),
            Self::Ambiguous(_) => f.write_str("ambiguous GitHub repository match"),
            Self::Provider(error) => write!(f, "{error}"),
            Self::InvalidRepo(raw) => {
                write!(
                    f,
                    "invalid GitHub repository: {raw:?}; use owner/repo or a GitHub URL"
                )
            }
        }
    }
}

impl std::error::Error for LearnError {}

/// Result of learning a GitHub rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearnResult {
    /// Repository rule written to the profile.
    pub repo: String,
    /// Whether the repository was picked automatically by heuristic search.
    pub matched: bool,
    /// Whether the repository came from the app's bundled update metadata.
    pub from_metadata: bool,
}

/// Adds or updates a GitHub rule in `profile`.
///
/// Without `repo`, searches GitHub and accepts only a confident match.
/// Existing rule fields (`pin`, `skip`, `asset`, `silent_args`, `sha256`) are
/// preserved when the caller omits the matching arguments.
///
/// # Errors
/// Returns [`LearnError`] when the search fails, finds no match or is ambiguous.
pub fn learn_github(
    profile: &mut Profile,
    apps: &[InstalledApp],
    name: &str,
    repo: Option<&str>,
    asset: Option<&str>,
    silent_args: Option<&str>,
) -> Result<LearnResult, LearnError> {
    let network = profile.network.clone();
    learn_github_with_network(profile, &network, apps, name, repo, asset, silent_args)
}

/// Adds or updates a GitHub rule in `profile` using `network` for API lookups.
///
/// Separate `network` lets callers load only the main profile for saving while
/// still honoring `[network]` overrides merged from `apps.d` drop-ins.
pub fn learn_github_with_network(
    profile: &mut Profile,
    network: &crate::network::NetworkConfig,
    apps: &[InstalledApp],
    name: &str,
    repo: Option<&str>,
    asset: Option<&str>,
    silent_args: Option<&str>,
) -> Result<LearnResult, LearnError> {
    let normalized = normalize::name(name);
    let installed = apps
        .iter()
        .find(|app| normalize::name(&app.name) == normalized);
    let lookup_profile = Profile {
        network: network.clone(),
        ..profile.clone()
    };
    let (repo, matched, from_metadata) = if let Some(repo) = repo {
        let parsed =
            parse_repo_ref(repo).ok_or_else(|| LearnError::InvalidRepo(repo.to_owned()))?;
        (parsed, false, false)
    } else if let Some(hint) = installed.and_then(metadata_repo_hint)
        && let Ok(provider) = github_provider(&lookup_profile)
        && let Ok(preview) = provider.preview_repo(&hint)
        && preview.latest_tag.is_some()
        && preview.selected_asset.is_some()
    {
        (preview.full_name, true, true)
    } else {
        let matches = search_github(&lookup_profile, apps, name)?;
        if let Some(best) = matching::pick(&matches) {
            (best.candidate.full_name.clone(), true, false)
        } else if matches.is_empty() {
            return Err(LearnError::NoMatch);
        } else {
            return Err(LearnError::Ambiguous(matches));
        }
    };
    let existing = profile.find(name, "github").cloned();
    let mut assets = existing
        .as_ref()
        .map_or_else(std::collections::BTreeMap::new, |rule| rule.assets.clone());
    if let Some(asset) = asset.map(str::trim).filter(|asset| !asset.is_empty()) {
        assets.insert(crate::config::platform_key(), asset.to_owned());
    }
    let rule = AppRule {
        name: name.to_owned(),
        provider: "github".to_owned(),
        id: repo.clone(),
        source: existing.as_ref().and_then(|rule| rule.source.clone()),
        context: existing.as_ref().and_then(|rule| rule.context),
        tag_prefix: existing.as_ref().and_then(|rule| rule.tag_prefix.clone()),
        pin: existing.as_ref().and_then(|rule| rule.pin.clone()),
        asset: existing.as_ref().and_then(|rule| rule.asset.clone()),
        silent_args: silent_args
            .map(str::to_owned)
            .or_else(|| existing.as_ref().and_then(|rule| rule.silent_args.clone())),
        sha256: existing.as_ref().and_then(|rule| rule.sha256.clone()),
        skip: existing
            .as_ref()
            .map_or_else(Vec::new, |rule| rule.skip.clone()),
        skip_until: existing
            .as_ref()
            .map_or_else(std::collections::BTreeMap::new, |rule| {
                rule.skip_until.clone()
            }),
        major_only: existing.as_ref().and_then(|rule| rule.major_only),
        auto: existing.as_ref().is_some_and(|rule| rule.auto),
        assets,
        distro: None,
    };
    profile.upsert(rule);
    Ok(LearnResult {
        repo,
        matched,
        from_metadata,
    })
}

/// Searches GitHub repositories for an installed application by display name.
///
/// # Errors
/// Returns [`LearnError::Provider`] when the GitHub search request fails.
pub fn search_github(
    profile: &Profile,
    apps: &[InstalledApp],
    name: &str,
) -> Result<Vec<RepoMatch>, LearnError> {
    let normalized = normalize::name(name);
    let app = apps
        .iter()
        .find(|app| normalize::name(&app.name) == normalized)
        .cloned()
        .unwrap_or_else(|| synthetic_app(name));
    let provider = github_provider(profile).map_err(LearnError::Provider)?;
    if let Some(hint) = metadata_repo_hint(&app)
        && let Ok(preview) = provider.preview_repo(&hint)
    {
        let candidate = matching::RepoCandidate {
            full_name: preview.full_name,
            description: preview.description,
            stars: preview.stars,
            archived: preview.archived,
            fork: preview.fork,
            language: preview.language,
            pushed_at: preview.pushed_at,
            updated_at: None,
            html_url: preview.html_url,
        };
        return Ok(vec![RepoMatch {
            candidate,
            score: 100,
        }]);
    }
    provider.suggest(&app).map_err(LearnError::Provider)
}

#[cfg(test)]
pub(super) use packages::parse_search_table;
pub use packages::{PackageCandidate, learn_package, search_winget};

/// Validates a repository reference and previews its latest release.
///
/// # Errors
/// Returns [`LearnError::InvalidRepo`] for malformed references and
/// [`LearnError::Provider`] when the GitHub request fails.
pub fn preview_github(input: &str) -> Result<crate::providers::github::RepoPreview, LearnError> {
    preview_github_with_profile(&Profile::default(), input)
}

/// Validates a repository reference and previews its latest release using
/// `profile`'s configured `[network]` endpoints.
pub fn preview_github_with_profile(
    profile: &Profile,
    input: &str,
) -> Result<crate::providers::github::RepoPreview, LearnError> {
    let repo = parse_repo_ref(input).ok_or_else(|| LearnError::InvalidRepo(input.to_owned()))?;
    github_provider(profile)
        .map_err(LearnError::Provider)?
        .preview_repo(&repo)
        .map_err(LearnError::Provider)
}

/// Parses `owner/repo` or a GitHub URL into a canonical `owner/repo` reference.
pub fn parse_repo_ref(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let path = lower
        .find("github.com/")
        .map_or(trimmed, |index| &trimmed[index + "github.com/".len()..]);
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    let owner = parts[0];
    let repo = parts[1].strip_suffix(".git").unwrap_or(parts[1]);
    let valid_owner = !owner.is_empty()
        && owner
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-');
    let valid_repo = !repo.is_empty()
        && repo != "."
        && repo != ".."
        && repo.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        });
    (valid_owner && valid_repo).then(|| format!("{owner}/{repo}"))
}

/// An entry standing in for an application that is not installed here.
pub(super) fn synthetic_app(name: &str) -> InstalledApp {
    InstalledApp {
        entry_id: crate::model::EntryId::new("learn"),
        name: name.to_owned(),
        publisher: None,
        version: None,
        reported_versions: crate::model::ReportedVersions::default(),
        source: crate::model::InstallSource::PackageManager,
        install: crate::model::InstallInfo::default(),
        uninstall: None,
        meta: crate::model::AppMeta::default(),
    }
}

#[cfg(test)]
mod tests;
