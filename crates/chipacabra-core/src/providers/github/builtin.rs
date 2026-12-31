//! Built-in GitHub Releases rules for CLIs and known macOS applications.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::AppRule;
use crate::scan::normalize;

/// Built-in rule names indexed for matching against installed applications.
#[derive(Debug)]
pub(super) struct BuiltinRules {
    /// Normalized names of built-in standalone CLI rules.
    pub(super) cli_names: BTreeSet<String>,
    /// Normalized macOS app rule name -> `(bundle id, repository)`.
    #[cfg(target_os = "macos")]
    pub(super) macos_apps: BTreeMap<String, (&'static str, &'static str)>,
}

impl BuiltinRules {
    /// Appends built-in rules not already covered by a user rule.
    pub(super) fn new(rules: &mut Vec<AppRule>) -> Self {
        let mut cli_names = BTreeSet::new();
        for known in crate::cli::known_repos() {
            let normalized = normalize::name(known.name);
            if has_rule(rules, &normalized) {
                continue;
            }
            cli_names.insert(normalized);
            rules.push(builtin_rule(known.name, known.repo, known.tag_prefix));
        }
        #[cfg(target_os = "macos")]
        let macos_apps = {
            let mut macos_apps = BTreeMap::new();
            for known in crate::macos_apps::github_apps() {
                let normalized = normalize::name(known.name);
                if has_rule(rules, &normalized) || macos_apps.contains_key(&normalized) {
                    continue;
                }
                let crate::macos_apps::BuiltinSource::GitHub { repo } = known.source else {
                    continue;
                };
                macos_apps.insert(normalized, (known.bundle_id, repo));
                rules.push(builtin_rule(known.name, repo, None));
            }
            macos_apps
        };
        Self {
            cli_names,
            #[cfg(target_os = "macos")]
            macos_apps,
        }
    }
}

/// Whether a rule with the normalized name already exists.
fn has_rule(rules: &[AppRule], normalized: &str) -> bool {
    rules
        .iter()
        .any(|rule| normalize::name(&rule.name) == normalized)
}

/// Built-in rule for a well-known standalone CLI or macOS application.
fn builtin_rule(name: &str, repo: &str, tag_prefix: Option<&str>) -> AppRule {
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
