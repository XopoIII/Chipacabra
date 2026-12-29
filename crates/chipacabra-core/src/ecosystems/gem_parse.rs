//! Pure parsing helpers for RubyGems command output.

use std::collections::{BTreeMap, BTreeSet};

use super::GemOutdated;
use crate::version::AppVersion;

/// Whether a gem name is safe to pass as one argument.
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && !name.starts_with('-')
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
}

/// Parses `gem list --local` lines (`name (version, ...)`).
pub(crate) fn parse_installed(text: &str) -> Vec<(String, String)> {
    let mut gems = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((name, rest)) = line.split_once('(') else {
            continue;
        };
        let name = name.trim();
        let Some(versions) = rest.strip_suffix(')') else {
            continue;
        };
        if !valid_name(name) {
            continue;
        }
        let best = versions
            .split(',')
            .map(clean_version_token)
            .filter(|version| !version.is_empty())
            .max_by(|left, right| AppVersion::parse(left).cmp(&AppVersion::parse(right)));
        if let Some(version) = best {
            gems.push((name.to_owned(), version.to_owned()));
        }
    }
    gems.sort_by(|left, right| left.0.cmp(&right.0));
    gems
}

/// Strips the `default:` marker and platform suffix `RubyGems` adds to versions.
fn clean_version_token(version: &str) -> &str {
    let version = version.trim();
    let without_default = version.strip_prefix("default:").map_or(version, str::trim);
    without_default.split_whitespace().next().unwrap_or("")
}

/// Names of gems installed only as bundled Ruby default gems.
///
/// Updating default gems can silently diverge from the installed Ruby, so the
/// provider does not offer them by default.
pub(crate) fn parse_default_only(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((name, rest)) = line.split_once('(') else {
            continue;
        };
        let name = name.trim();
        let Some(versions) = rest.strip_suffix(')') else {
            continue;
        };
        if !valid_name(name) {
            continue;
        }
        let tokens: Vec<&str> = versions
            .split(',')
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .collect();
        if !tokens.is_empty() && tokens.iter().all(|token| token.starts_with("default:")) {
            names.insert(name.to_owned());
        }
    }
    names
}

/// Removes updates for default-only gems from the offered list.
pub(crate) fn filter_default_only(
    items: Vec<GemOutdated>,
    default_only: &BTreeSet<String>,
) -> Vec<GemOutdated> {
    items
        .into_iter()
        .filter(|item| !default_only.contains(&item.name))
        .collect()
}

/// Parses `gem outdated` lines (`name (installed < available)`).
pub(crate) fn parse_outdated(text: &str) -> Vec<GemOutdated> {
    let mut items = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((name, rest)) = line.split_once('(') else {
            continue;
        };
        let name = name.trim();
        let Some(versions) = rest.strip_suffix(')') else {
            continue;
        };
        let Some((installed, available)) = versions.split_once('<') else {
            continue;
        };
        let installed = clean_version_token(installed);
        let available = clean_version_token(available);
        if !valid_name(name)
            || installed.is_empty()
            || available.is_empty()
            || AppVersion::parse(installed) >= AppVersion::parse(available)
        {
            continue;
        }
        items.push(GemOutdated {
            name: name.to_owned(),
            installed: installed.to_owned(),
            available: available.to_owned(),
            required_by: Vec::new(),
        });
    }
    items.sort_by(|left, right| left.name.cmp(&right.name));
    items
}

/// Parses `gem dependency --local` into `dependency -> requiring gems`.
///
/// Only runtime dependencies are recorded; entries marked `, development` are
/// skipped. The map is deterministic (sorted keys and sorted requiring gems).
pub(crate) fn parse_dependency_graph(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut parent: Option<String> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Gem ") {
            parent = parse_spec_header(rest.trim());
            continue;
        }
        if !line.chars().next().is_some_and(char::is_whitespace) {
            continue;
        }
        let Some(parent_name) = parent.as_deref() else {
            continue;
        };
        let trimmed = line.trim();
        if trimmed.contains(", development)") {
            continue;
        }
        let Some(dependency) = trimmed.split_whitespace().next() else {
            continue;
        };
        if !valid_name(dependency) || dependency == parent_name {
            continue;
        }
        graph
            .entry(dependency.to_owned())
            .or_default()
            .insert(parent_name.to_owned());
    }
    graph
        .into_iter()
        .map(|(dependency, parents)| (dependency, parents.into_iter().collect()))
        .collect()
}

/// Splits a `gem dependency` header `name-version[-platform]` into the gem name.
fn parse_spec_header(header: &str) -> Option<String> {
    let mut dotted = None;
    let mut fallback = None;
    for (index, _) in header.match_indices('-') {
        let name = &header[..index];
        let rest = &header[index + 1..];
        let token = rest.split('-').next().unwrap_or("");
        if !valid_name(name) || !token.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            continue;
        }
        if token.contains('.') {
            if dotted.is_none() {
                dotted = Some(name);
            }
        } else if fallback.is_none() {
            fallback = Some(name);
        }
    }
    dotted.or(fallback).map(str::to_owned)
}

/// Annotates outdated gems with the installed gems that require them.
pub(crate) fn annotate_required_by(
    items: &mut [GemOutdated],
    graph: &BTreeMap<String, Vec<String>>,
) {
    for item in items {
        item.required_by = graph.get(&item.name).cloned().unwrap_or_default();
    }
}
