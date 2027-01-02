//! State types for the Find Source workflow.

use chipacabra_app::views::ProfileRuleView;
use chipacabra_core::matching;
use chipacabra_core::ops::PackageCandidate;
use chipacabra_core::providers::github::RepoPreview;

/// Whether a successful `learn` action pushes the profile to Gist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum GistPush {
    /// Push after writing the rule.
    Enabled,
    /// Do not touch Gist (used by isolated tests).
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "selected only by isolated tests")
    )]
    Disabled,
}

/// Interactive source selection state for an unmanaged application.
#[derive(Debug)]
pub(in crate::tui) enum LearnState {
    /// Background search in progress.
    Searching {
        /// Application name.
        app_name: String,
    },
    /// Ranked GitHub and package-manager candidates.
    Candidates {
        /// Application name.
        app_name: String,
        /// Ranked repository candidates.
        matches: Vec<matching::RepoMatch>,
        /// Ranked package-manager candidates.
        packages: Vec<PackageCandidate>,
        /// Highlighted candidate index over repositories then packages.
        cursor: usize,
    },
    /// Background release preview in progress.
    Previewing {
        /// Application name.
        app_name: String,
        /// Repository being previewed.
        repo: String,
    },
    /// Verified release preview with compatible asset picker.
    Preview {
        /// Application name.
        app_name: String,
        /// Repository preview returned by GitHub.
        preview: Box<RepoPreview>,
        /// Currently installed application version, when known.
        installed_version: Option<String>,
        /// Existing profile rule covering this app, when present.
        existing_rule: Option<ProfileRuleView>,
        /// Heuristic match score (when opened from ranked candidates).
        match_score: Option<i32>,
        /// Selected asset index (`0` = auto, `1..=N` = specific asset).
        asset_cursor: usize,
        /// Validation or save error, when any.
        error: Option<String>,
    },
    /// Background save of the chosen rule.
    Saving {
        /// Application name.
        app_name: String,
        /// Human-readable target source.
        source: String,
    },
    /// Optional custom asset substring for a selected GitHub repository.
    Asset {
        /// Application name.
        app_name: String,
        /// Selected repository (`owner/repo`).
        repo: String,
        /// Current asset input.
        input: String,
        /// Validation error to show under the input.
        error: Option<String>,
    },
    /// Manual repository URL or `owner/repo` input.
    Manual {
        /// Application name.
        app_name: String,
        /// Current input line.
        input: String,
        /// Validation error to show under the input.
        error: Option<String>,
    },
}
