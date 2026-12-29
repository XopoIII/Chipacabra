//! Deterministic merging of profile files and `apps.d` drop-ins.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::{AppRule, Profile};
use super::MergeConflict;

/// Merges one profile file into the accumulated profile, recording conflicts.
#[expect(
    clippy::too_many_lines,
    reason = "one place lists every merged top-level field and its source"
)]
pub(super) fn merge_profile(
    target: &mut Profile,
    incoming: Profile,
    source: &Path,
    rule_sources: &mut BTreeMap<String, PathBuf>,
    field_sources: &mut BTreeMap<String, PathBuf>,
    conflicts: &mut Vec<MergeConflict>,
) {
    for rule in incoming.apps {
        let key = rule_key(&rule);
        if let Some(kept) = rule_sources.get(&key)
            && kept != source
        {
            conflicts.push(MergeConflict {
                target: format!("app {:?} ({})", rule.name, rule.provider),
                kept: kept.clone(),
                ignored: source.to_path_buf(),
            });
            continue;
        }
        rule_sources
            .entry(key)
            .or_insert_with(|| source.to_path_buf());
        target.apps.push(rule);
    }
    let policy = incoming.policy;
    merge_field(
        "policy.auto_cooldown_days",
        &mut target.policy.auto_cooldown_days,
        policy.auto_cooldown_days,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "policy.auto_major_upgrades",
        &mut target.policy.auto_major_upgrades,
        policy.auto_major_upgrades,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "policy.major_only",
        &mut target.policy.major_only,
        policy.major_only,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "policy.security_advisories",
        &mut target.policy.security_advisories,
        policy.security_advisories,
        source,
        field_sources,
        conflicts,
    );
    let network = incoming.network;
    merge_field(
        "network.github_api",
        &mut target.network.github_api,
        network.github_api,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "network.npm_registry",
        &mut target.network.npm_registry,
        network.npm_registry,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "network.pip_index",
        &mut target.network.pip_index,
        network.pip_index,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "network.pypi_json",
        &mut target.network.pypi_json,
        network.pypi_json,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "network.cargo_registry",
        &mut target.network.cargo_registry,
        network.cargo_registry,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "network.go_proxy",
        &mut target.network.go_proxy,
        network.go_proxy,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "network.osv_api",
        &mut target.network.osv_api,
        network.osv_api,
        source,
        field_sources,
        conflicts,
    );
    let timeouts = incoming.timeouts;
    merge_field(
        "timeouts.check_seconds",
        &mut target.timeouts.check_seconds,
        timeouts.check_seconds,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "timeouts.install_seconds",
        &mut target.timeouts.install_seconds,
        timeouts.install_seconds,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "timeouts.http_seconds",
        &mut target.timeouts.http_seconds,
        timeouts.http_seconds,
        source,
        field_sources,
        conflicts,
    );
    merge_field(
        "timeouts.retries",
        &mut target.timeouts.retries,
        timeouts.retries,
        source,
        field_sources,
        conflicts,
    );
}

/// Stable identity of a rule across profile files.
fn rule_key(rule: &AppRule) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}",
        rule.name,
        rule.provider,
        rule.distro.as_deref().unwrap_or("")
    )
}

/// Merges one optional scalar field, keeping the first definition on conflict.
fn merge_field<T: PartialEq>(
    name: &str,
    slot: &mut Option<T>,
    value: Option<T>,
    source: &Path,
    sources: &mut BTreeMap<String, PathBuf>,
    conflicts: &mut Vec<MergeConflict>,
) {
    let Some(value) = value else {
        return;
    };
    if let Some(existing) = slot.as_ref() {
        if *existing != value
            && let Some(kept) = sources.get(name)
            && kept != source
        {
            conflicts.push(MergeConflict {
                target: name.to_owned(),
                kept: kept.clone(),
                ignored: source.to_path_buf(),
            });
        }
        return;
    }
    *slot = Some(value);
    sources.insert(name.to_owned(), source.to_path_buf());
}
