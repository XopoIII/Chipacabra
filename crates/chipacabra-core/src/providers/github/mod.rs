//! The GitHub Releases provider.
//!
//! Profile rules map an installed application to a repository. The provider
//! asks the API for the latest release, compares versions and can download,
//! verify and run the installer asset.

mod assets;
mod cli_assets;
pub(crate) mod cli_install;
pub mod client;
pub mod gist;
mod tags;
mod update;

use assets::{is_installer, select_asset};
use tags::{
    installed_version_for_release, release_date, release_tag_candidates, release_version,
    tag_prefix,
};

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Serialize;

use crate::config::AppRule;
use crate::matching::{self, RepoMatch};
use crate::model::{AppUpdate, InstalledApp, Scope};
use crate::providers::{Provider, ProviderCheck, ProviderError};
use crate::scan::normalize;
use client::{GithubClient, Release, RepoInfo};

/// The GitHub Releases provider.
#[derive(Debug)]
pub struct Github {
    client: GithubClient,
    rules: Vec<AppRule>,
    builtin_cli_names: BTreeSet<String>,
}

/// Validated repository information shown when adding a source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoPreview {
    /// Canonical `owner/name`.
    pub full_name: String,
    /// Repository description.
    pub description: Option<String>,
    /// Star count.
    pub stars: u64,
    /// HTML URL.
    pub html_url: Option<String>,
    /// Primary language.
    pub language: Option<String>,
    /// Last push timestamp.
    pub pushed_at: Option<String>,
    /// Whether the repository is archived.
    pub archived: bool,
    /// Whether the repository is a fork.
    pub fork: bool,
    /// Latest release tag, when one exists.
    pub latest_tag: Option<String>,
    /// Latest release date, when published.
    pub latest_released: Option<String>,
    /// Installer assets for the current platform.
    pub compatible_assets: Vec<String>,
    /// Asset that would be installed automatically.
    pub selected_asset: Option<String>,
    /// Non-fatal warning about the release or repository.
    pub warning: Option<String>,
}

impl Github {
    /// Creates the provider from profile rules; other providers' rules are ignored.
    pub fn new(rules: Vec<AppRule>, cache_dir: PathBuf, token: Option<String>) -> Self {
        Self::build(rules, GithubClient::new(cache_dir, token))
    }

    /// Creates the provider using configured endpoints.
    pub fn with_network(
        rules: Vec<AppRule>,
        cache_dir: PathBuf,
        token: Option<String>,
        network: &crate::network::Network,
    ) -> Self {
        Self::build(
            rules,
            GithubClient::with_api_base(cache_dir, token, network.github_api()),
        )
    }

    /// Shared provider construction with a prepared API client.
    fn build(rules: Vec<AppRule>, client: GithubClient) -> Self {
        let mut rules: Vec<AppRule> = rules
            .into_iter()
            .filter(|rule| rule.provider == "github")
            .collect();
        let mut builtin_cli_names = BTreeSet::new();
        for known in crate::cli::known_repos() {
            let normalized = normalize::name(known.name);
            if rules
                .iter()
                .any(|rule| normalize::name(&rule.name) == normalized)
            {
                continue;
            }
            builtin_cli_names.insert(normalized);
            rules.push(known_cli_rule(known.name, known.repo, known.tag_prefix));
        }
        Self {
            client,
            rules,
            builtin_cli_names,
        }
    }

    /// Searches GitHub for repositories that could host the app's releases.
    ///
    /// # Errors
    /// Returns [`ProviderError`] when the GitHub search request fails.
    pub fn suggest(&self, app: &InstalledApp) -> Result<Vec<RepoMatch>, ProviderError> {
        let mut by_name: BTreeMap<String, matching::RepoCandidate> = BTreeMap::new();
        for query in matching::search_queries(app) {
            for candidate in self.client.search_repositories(&query)? {
                by_name
                    .entry(candidate.full_name.clone())
                    .or_insert(candidate);
            }
            let merged: Vec<_> = by_name.values().cloned().collect();
            let ranked = matching::rank(app, &merged);
            if matching::pick(&ranked).is_some() {
                return Ok(ranked);
            }
        }
        let merged: Vec<_> = by_name.values().cloned().collect();
        Ok(matching::rank(app, &merged))
    }

    /// Validates a repository and previews its latest release for this platform.
    pub fn preview_repo(&self, package: &str) -> Result<RepoPreview, ProviderError> {
        let info = self.client.repo(package)?;
        let (release, error) = match self.client.latest_release(package) {
            Ok(release) => (Some(release), None),
            Err(error) => (None, Some(error)),
        };
        Ok(build_preview(&info, release.as_ref(), error.as_ref()))
    }

    /// Looks up the publication date of the installed version, best effort.
    ///
    /// Tries the common `v<version>` and `<version>` tags plus any tag prefix
    /// seen on the latest release (such as `rust-v<version>`); a missing tag or
    /// a failed request just leaves the date absent.
    fn installed_release_date(
        &self,
        package: &str,
        version: &str,
        latest_tag: &str,
    ) -> Option<String> {
        let base = version.split('+').next().unwrap_or(version);
        let tags = release_tag_candidates(base, version, tag_prefix(latest_tag));
        for tag in tags {
            if let Ok(release) = self.client.release_by_tag(package, &tag)
                && let Some(date) = release_date(&release)
            {
                return Some(date);
            }
        }
        None
    }
}

/// Selects the newest stable release whose tag starts with `prefix`.
fn latest_release_for_prefix(releases: Vec<Release>, prefix: &str) -> Option<Release> {
    releases
        .into_iter()
        .filter(|release| !release.prerelease && release.tag_name.starts_with(prefix))
        .max_by(|left, right| {
            release_version(&left.tag_name)
                .cmp_deterministic(&release_version(&right.tag_name))
                .then_with(|| left.tag_name.cmp(&right.tag_name))
        })
}

/// Built-in rule for a well-known standalone CLI tool.
fn known_cli_rule(name: &str, repo: &str, tag_prefix: Option<&str>) -> AppRule {
    AppRule {
        name: name.to_owned(),
        provider: "github".to_owned(),
        id: repo.to_owned(),
        source: None,
        context: None,
        tag_prefix: tag_prefix.map(str::to_owned),
        pin: None,
        asset: None,
        silent_args: None,
        sha256: None,
        skip: Vec::new(),
        skip_until: BTreeMap::new(),
        major_only: None,
        auto: false,
        assets: BTreeMap::new(),
        distro: None,
    }
}

/// Builds the repository preview from metadata and an optional release.
fn build_preview(
    info: &RepoInfo,
    release: Option<&Release>,
    error: Option<&ProviderError>,
) -> RepoPreview {
    let (latest_tag, latest_released, compatible_assets, selected_asset, warning) = match (
        release, error,
    ) {
        (Some(release), _) => {
            let mut compatible: Vec<String> = release
                .assets
                .iter()
                .filter(|asset| is_installer(&asset.name))
                .map(|asset| asset.name.clone())
                .collect();
            let repo_stem = info
                .full_name
                .rsplit('/')
                .next()
                .unwrap_or(info.full_name.as_str());
            let selected = select_asset(release, None)
                .or_else(|| cli_assets::select_cli_asset(release, None, repo_stem))
                .or_else(|| cli_assets::select_cli_asset(release, None, ""))
                .map(|asset| asset.name.clone());
            if compatible.is_empty()
                && let Some(cli_asset) = &selected
            {
                compatible.push(cli_asset.clone());
            }
            let warning = if selected.is_none() {
                Some("the latest release has no installer asset for this platform".to_owned())
            } else if info.archived {
                Some("the repository is archived".to_owned())
            } else {
                None
            };
            let date = release_date(release);
            (
                Some(release.tag_name.clone()),
                date,
                compatible,
                selected,
                warning,
            )
        }
        (None, Some(ProviderError::NoRelease(message))) => (
            None,
            None,
            Vec::new(),
            None,
            Some(format!(
                "{message}; choose a repository that publishes GitHub releases with installer assets"
            )),
        ),
        (None, Some(error)) => (
            None,
            None,
            Vec::new(),
            None,
            Some(format!("no latest release could be loaded: {error}")),
        ),
        (None, None) => (
            None,
            None,
            Vec::new(),
            None,
            Some("no latest release could be loaded".to_owned()),
        ),
    };
    RepoPreview {
        full_name: info.full_name.clone(),
        description: info.description.clone(),
        stars: info.stars,
        html_url: info.html_url.clone(),
        language: info.language.clone(),
        pushed_at: info.pushed_at.clone(),
        archived: info.archived,
        fork: info.fork,
        latest_tag,
        latest_released,
        compatible_assets,
        selected_asset,
        warning,
    }
}

impl Github {
    /// Returns the latest release for a rule, honoring an optional tag prefix
    /// used by repositories that publish several products.
    fn latest_release_for_rule(&self, rule: &AppRule) -> Result<Release, ProviderError> {
        let prefix = rule
            .tag_prefix
            .as_deref()
            .map(str::trim)
            .filter(|p| !p.is_empty());
        let Some(prefix) = prefix else {
            return self.client.latest_release(&rule.id);
        };
        latest_release_for_prefix(self.client.releases(&rule.id)?, prefix).ok_or_else(|| {
            ProviderError::NoRelease(format!(
                "github {} has no stable release with tag prefix {prefix:?}",
                rule.id
            ))
        })
    }

    /// Checks host rules, excluding rules scoped to a WSL distribution.
    pub(crate) fn check_host(&self, apps: &[InstalledApp]) -> ProviderCheck {
        let mut found = ProviderCheck::default();
        let host_rules: Vec<AppRule> = self
            .rules
            .iter()
            .filter(|rule| rule.distro.is_none())
            .cloned()
            .collect();
        self.check_rules(&host_rules, apps, None, &mut found);
        found
    }

    /// Checks rules scoped to WSL distributions against their package inventories.
    #[cfg(windows)]
    pub(crate) fn check_wsl(&self) -> ProviderCheck {
        let mut found = ProviderCheck::default();
        let mut by_distro: BTreeMap<String, Vec<AppRule>> = BTreeMap::new();
        for rule in &self.rules {
            if let Some(distro) = &rule.distro {
                by_distro
                    .entry(distro.clone())
                    .or_default()
                    .push(rule.clone());
            }
        }
        for (distro, rules) in by_distro {
            let wsl_apps = crate::wsl::installed_apps_in(&distro);
            self.check_rules(&rules, &wsl_apps, Some(&distro), &mut found);
        }
        found
    }

    /// Checks one set of rules against an inventory in a single scope.
    fn check_rules(
        &self,
        rules: &[AppRule],
        apps: &[InstalledApp],
        distro: Option<&str>,
        found: &mut ProviderCheck,
    ) {
        let mut inventory: BTreeMap<String, Vec<&InstalledApp>> = BTreeMap::new();
        for app in apps {
            inventory
                .entry(normalize::name(&app.name))
                .or_default()
                .push(app);
        }
        let active: Vec<&AppRule> = rules.iter().filter(|rule| rule.pin.is_none()).collect();
        let parts =
            super::parallel::map(&active, |_, rule| self.check_rule(rule, &inventory, distro));
        for part in parts {
            found.updates.extend(part.updates);
            found.errors.extend(part.errors);
            found.leftovers.extend(part.leftovers);
            found.hints.extend(part.hints);
        }
    }

    /// Checks one GitHub rule against an inventory.
    fn check_rule(
        &self,
        rule: &AppRule,
        inventory: &BTreeMap<String, Vec<&InstalledApp>>,
        distro: Option<&str>,
    ) -> ProviderCheck {
        let mut found = ProviderCheck::default();
        let key = normalize::name(&rule.name);
        let Some(matches) = inventory.get(&key) else {
            return found;
        };
        let app = if self.builtin_cli_names.contains(&key) {
            matches
                .iter()
                .copied()
                .find(|app| crate::cli::known_repo_for_app(app) == Some(rule.id.as_str()))
        } else {
            matches.first().copied()
        };
        let Some(app) = app else {
            return found;
        };
        let release = match self.latest_release_for_rule(rule) {
            Ok(release) => release,
            Err(error) => {
                found.errors.push(error);
                return found;
            }
        };
        let available = release_version(&release.tag_name);
        let installed = installed_version_for_release(
            app.version.as_ref(),
            app.meta.bundle_version.as_deref(),
            &available,
        );
        let newer = installed
            .as_ref()
            .is_none_or(|installed| installed < &available);
        if newer {
            let current_released = installed.as_ref().and_then(|installed| {
                self.installed_release_date(&rule.id, installed.as_str(), &release.tag_name)
            });
            let available_released = release_date(&release);
            let mut updated_app = (*app).clone();
            updated_app.version.clone_from(&installed);
            let scope = distro.map_or(Scope::Host, |distro| Scope::Wsl {
                distro: distro.to_owned(),
            });
            found.updates.push(AppUpdate {
                app: updated_app,
                package: rule.id.clone(),
                available: available.as_str().to_owned(),
                provider: "github".to_owned(),
                source: distro.map(|_| "github".to_owned()),
                current_released,
                available_released,
                release_notes: release
                    .body
                    .as_deref()
                    .map(str::trim)
                    .filter(|body| !body.is_empty())
                    .map(str::to_owned),
                release_url: release.html_url.clone(),
                scope,
                devel: false,
            });
        }
        found
    }
}

impl Provider for Github {
    fn id(&self) -> &'static str {
        "github"
    }

    fn check(&self, apps: &[InstalledApp]) -> ProviderCheck {
        let found = self.check_host(apps);
        #[cfg(windows)]
        let found = {
            let mut found = found;
            let scoped = self.check_wsl();
            found.updates.extend(scoped.updates);
            found.errors.extend(scoped.errors);
            found.leftovers.extend(scoped.leftovers);
            found
        };
        found
    }

    fn update(&self, update: &AppUpdate) -> Result<(), ProviderError> {
        let mut ignore = |_event: crate::progress::ProgressEvent| {};
        update::install_update(self, update, &mut ignore)
    }

    fn update_with_progress(
        &self,
        update: &AppUpdate,
        progress: crate::progress::ProgressSink<'_>,
    ) -> Result<(), ProviderError> {
        update::install_update(self, update, progress)
    }
}

#[cfg(test)]
mod tests;
