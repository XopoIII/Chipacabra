//! Release tag parsing, candidate lookup and version comparison helpers.

use crate::version::AppVersion;

use super::client::Release;

/// Builds ordered candidate release tags for an installed version.
pub(super) fn release_tag_candidates(
    base: &str,
    version: &str,
    prefix: Option<&str>,
) -> Vec<String> {
    let mut tags = Vec::new();
    let mut push = |tag: String| {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    };
    for candidate in [base, version] {
        if let Some(prefix) = prefix {
            push(format!("{prefix}v{candidate}"));
            push(format!("{prefix}{candidate}"));
        }
        push(format!("v{candidate}"));
        push(candidate.to_owned());
    }
    tags
}

/// Returns a tag prefix such as `rust-` or `cli/` when `tag` wraps a version.
pub(super) fn tag_prefix(tag: &str) -> Option<&str> {
    let trimmed = tag.trim();
    for separator in ['-', '/', '@'] {
        if let Some((head, tail)) = trimmed.rsplit_once(separator) {
            let candidate = tail.trim();
            let numeric = candidate
                .strip_prefix(['v', 'V'])
                .unwrap_or(candidate)
                .starts_with(|c: char| c.is_ascii_digit());
            if numeric && !head.is_empty() {
                return Some(&trimmed[..=head.len()]);
            }
        }
    }
    None
}

/// Parses a release tag into a version, stripping prefixes such as
/// `rust-v0.50.0`, `cli/v1.2.3` or `@scope/package@2.0.0`.
pub(super) fn release_version(tag: &str) -> AppVersion {
    let trimmed = tag.trim();
    for separator in ['-', '/', '@'] {
        if let Some((_, tail)) = trimmed.rsplit_once(separator) {
            let candidate = tail.trim();
            let numeric = candidate
                .strip_prefix(['v', 'V'])
                .unwrap_or(candidate)
                .starts_with(|c: char| c.is_ascii_digit());
            if numeric {
                return AppVersion::parse(candidate);
            }
        }
    }
    AppVersion::parse(trimmed)
}

/// Compares the installed version to a GitHub release tag.
///
/// macOS bundles often report a short marketing version and a numeric build
/// separately (`5.1.1` + `10`) while the release tag concatenates them
/// (`5.1.1.10`). When the tag extends the short version with a numeric suffix
/// matching that build convention, compare against the composite version too.
pub(super) fn installed_version_for_release(
    version: Option<&AppVersion>,
    bundle_version: Option<&str>,
    available: &AppVersion,
) -> Option<AppVersion> {
    let installed = version?;
    let Some(build) = bundle_version.map(str::trim).filter(|build| {
        !build.is_empty()
            && build
                .split('.')
                .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
    }) else {
        return Some(installed.clone());
    };
    let base = installed
        .as_str()
        .trim()
        .strip_prefix(['v', 'V'])
        .unwrap_or(installed.as_str().trim());
    if base == build || base.ends_with(&format!(".{build}")) {
        return Some(installed.clone());
    }
    let available_text = available
        .as_str()
        .trim()
        .strip_prefix(['v', 'V'])
        .unwrap_or(available.as_str().trim());
    let uses_build_suffix = available_text
        .strip_prefix(base)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|suffix| {
            !suffix.is_empty()
                && suffix
                    .split('.')
                    .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
        });
    if uses_build_suffix {
        Some(AppVersion::parse(&format!("{base}.{build}")))
    } else {
        Some(installed.clone())
    }
}

/// Publication date (`YYYY-MM-DD`) of a release, when GitHub reported one.
pub(super) fn release_date(release: &Release) -> Option<String> {
    let stamp = release.published_at.as_deref()?;
    let date = stamp.get(..10)?;
    let bytes = date.as_bytes();
    let valid = bytes.len() == 10
        && bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    valid.then(|| date.to_owned())
}
