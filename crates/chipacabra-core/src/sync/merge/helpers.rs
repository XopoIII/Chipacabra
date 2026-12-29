//! Helper functions for three-way profile merging.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::{AppRule, Profile};
use crate::version::AppVersion;

use super::RuleKey;

/// Three-way merge of per-platform asset overrides, key by key.
pub(super) fn merge_assets(
    base: Option<&AppRule>,
    local: &AppRule,
    remote: &AppRule,
    label: &str,
    conflicts: &mut Vec<String>,
) -> BTreeMap<String, String> {
    let mut keys = BTreeSet::new();
    for rule in [base, Some(local), Some(remote)].into_iter().flatten() {
        keys.extend(rule.assets.keys().cloned());
    }
    let mut merged = BTreeMap::new();
    for key in keys {
        let base_value = base
            .and_then(|rule| rule.assets.get(&key))
            .map(String::as_str);
        let local_value = local.assets.get(&key).map(String::as_str);
        let remote_value = remote.assets.get(&key).map(String::as_str);
        let value = if local_value == remote_value {
            local_value
        } else if local_value == base_value {
            remote_value
        } else if remote_value == base_value {
            local_value
        } else {
            conflicts.push(format!(
                "{label}: assets.{key} differs (local {local_value:?}, remote {remote_value:?})"
            ));
            local_value
        };
        if let Some(value) = value {
            merged.insert(key, value.to_owned());
        }
    }
    merged
}

/// Three-way merge of the `auto` flag; a real conflict is reported.
pub(super) fn merge_auto(
    base: Option<&AppRule>,
    local: &AppRule,
    remote: &AppRule,
    label: &str,
    conflicts: &mut Vec<String>,
) -> bool {
    let base = base.is_some_and(|rule| rule.auto);
    if local.auto == remote.auto {
        local.auto
    } else if local.auto == base {
        remote.auto
    } else if remote.auto == base {
        local.auto
    } else {
        conflicts.push(format!("{label}: auto differs"));
        local.auto
    }
}

/// Three-way merge of the optional per-rule major-only override.
pub(super) fn merge_major_only(
    base: Option<&AppRule>,
    local: &AppRule,
    remote: &AppRule,
    label: &str,
    conflicts: &mut Vec<String>,
) -> Option<bool> {
    let base = base.and_then(|rule| rule.major_only);
    if local.major_only == remote.major_only {
        local.major_only
    } else if local.major_only == base {
        remote.major_only
    } else if remote.major_only == base {
        local.major_only
    } else {
        conflicts.push(format!("{label}: major_only differs"));
        local.major_only
    }
}

/// Unions timed skips from all three sides; the later end date wins for the
/// same semantic version.
pub(super) fn union_skip_until(
    base: Option<&AppRule>,
    local: Option<&AppRule>,
    remote: Option<&AppRule>,
) -> BTreeMap<String, String> {
    let mut merged: Vec<(String, String)> = Vec::new();
    for (version, until) in [base, local, remote]
        .into_iter()
        .flatten()
        .flat_map(|rule| rule.skip_until.iter())
    {
        let parsed = AppVersion::parse(version);
        if let Some((_, existing)) = merged
            .iter_mut()
            .find(|(known, _)| AppVersion::parse(known) == parsed)
        {
            if until.as_str() > existing.as_str() {
                existing.clone_from(until);
            }
        } else {
            merged.push((version.clone(), until.clone()));
        }
    }
    merged.sort();
    merged.into_iter().collect()
}

/// Unions skipped versions from all three sides without duplicates.
pub(super) fn union_skip(
    base: Option<&AppRule>,
    local: Option<&AppRule>,
    remote: Option<&AppRule>,
) -> Vec<String> {
    let mut skip: Vec<String> = Vec::new();
    for version in [base, local, remote]
        .into_iter()
        .flatten()
        .flat_map(|rule| rule.skip.iter())
    {
        let parsed = AppVersion::parse(version);
        if !skip
            .iter()
            .any(|existing| AppVersion::parse(existing) == parsed)
        {
            skip.push(version.clone());
        }
    }
    skip
}

/// Indexes rules by their `(name, provider, distro)` identity.
pub(super) fn index(profile: &Profile) -> BTreeMap<RuleKey, AppRule> {
    let mut map = BTreeMap::new();
    for rule in &profile.apps {
        map.insert(
            RuleKey {
                name: rule.name.clone(),
                provider: rule.provider.clone(),
                distro: rule.distro.clone(),
            },
            rule.clone(),
        );
    }
    map
}
