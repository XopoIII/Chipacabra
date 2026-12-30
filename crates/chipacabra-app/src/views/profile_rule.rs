//! Profile-rule provenance attached to update and up-to-date views.

use chipacabra_core::config::{AppRule, Profile};
use chipacabra_core::model::{AppUpdate, InstalledApp};
use chipacabra_core::scan::normalize;
use serde::Serialize;

/// Host profile rule that manages an application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRuleView {
    /// Rule display name.
    pub name: String,
    /// Rule provider (`github`, `winget`, `msstore`, ...).
    pub provider: String,
    /// Rule package id or repository.
    pub id: String,
    /// Optional WSL distribution scope.
    pub distro: Option<String>,
}

/// Finds the rule covering `update` under the same matching rules as skip lookups.
pub(super) fn rule_for_update(profile: &Profile, update: &AppUpdate) -> Option<ProfileRuleView> {
    let distro = update.scope.wsl_distro();
    let wanted = normalize::name(&update.app.name);
    profile
        .apps
        .iter()
        .find(|rule| {
            rule.provider == update.provider
                && rule.distro.as_deref() == distro
                && (rule.id.eq_ignore_ascii_case(&update.package)
                    || normalize::name(&rule.name) == wanted)
        })
        .map(view)
}

/// Finds the host rule covering an up-to-date application.
pub(super) fn rule_for_app(
    profile: &Profile,
    app: &InstalledApp,
    provider: &str,
    source: Option<&str>,
) -> Option<ProfileRuleView> {
    let wanted = normalize::name(&app.name);
    profile
        .apps
        .iter()
        .find(|rule| {
            rule.provider == provider
                && rule.distro.is_none()
                && (normalize::name(&rule.name) == wanted
                    || source.is_some_and(|source| rule.id.eq_ignore_ascii_case(source)))
        })
        .map(view)
}

/// Builds the serializable view from one rule.
fn view(rule: &AppRule) -> ProfileRuleView {
    ProfileRuleView {
        name: rule.name.clone(),
        provider: rule.provider.clone(),
        id: rule.id.clone(),
        distro: rule.distro.clone(),
    }
}
