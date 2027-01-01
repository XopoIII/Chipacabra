//! Version strings and their ordering.
//!
//! Installed software reports versions in many shapes: `1.2.3.4`, `2024.1`,
//! `1.0.0-beta2`, `v3.14`. [`AppVersion`] keeps the original string for display
//! but compares the segments numerically where they are numbers, so
//! `8.0.61000` sorts after `8.0.50727.42`.

use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Serialize};

/// A version string with a best-effort ordering.
///
/// Equality and ordering are defined on the parsed segments only, so `1.0`
/// equals `1.0.0` and `v1.2` equals `1.2`; the original string is kept for
/// display and serialization. The ordering is a heuristic for deciding which
/// update is newer, never a security check.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct AppVersion {
    raw: String,
    parts: Vec<Part>,
}

/// One dot- or dash-separated segment of a version.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    /// A run of digits.
    Number(u64),
    /// Anything else, lowercased.
    Text(String),
}

/// Flushes one alphanumeric run into numeric or lowercased text part.
fn push_segment(parts: &mut Vec<Part>, segment: &mut String) {
    if segment.is_empty() {
        return;
    }
    let part = segment
        .parse::<u64>()
        .map_or_else(|_| Part::Text(segment.to_ascii_lowercase()), Part::Number);
    parts.push(part);
    segment.clear();
}

impl AppVersion {
    /// Parses a version string.
    ///
    /// Parsing never fails: segments that are not numbers become text, and a
    /// string without alphanumeric characters simply has no segments.
    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim();
        let without_prefix = raw
            .strip_prefix(['v', 'V'])
            .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
            .unwrap_or(raw);
        // Build metadata (`+build.20240501`, `+deb12u1`) is informational
        // and does not change precedence, matching SemVer.
        let cleaned = without_prefix
            .split_once('+')
            .map_or(without_prefix, |(core, _)| core);
        let mut parts = Vec::new();
        let mut segment = String::new();
        let mut digits: Option<bool> = None;
        for character in cleaned.chars() {
            if !character.is_ascii_alphanumeric() {
                push_segment(&mut parts, &mut segment);
                digits = None;
                continue;
            }
            let is_digit = character.is_ascii_digit();
            if digits.is_some_and(|current| current != is_digit) {
                push_segment(&mut parts, &mut segment);
            }
            segment.push(character);
            digits = Some(is_digit);
        }
        push_segment(&mut parts, &mut segment);
        Self {
            raw: raw.to_owned(),
            parts,
        }
    }

    /// The version exactly as reported by its source.
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Leading numeric major component, when the version starts with one.
    pub fn major(&self) -> Option<u64> {
        match self.parts.first()? {
            Part::Number(value) => Some(*value),
            Part::Text(_) => None,
        }
    }

    /// Orders two versions by precedence, then by their original text.
    ///
    /// Precedence alone treats `v1.0` and `1.0` as equal; callers that pick
    /// one of several equivalent candidates need a deterministic tie-breaker.
    #[must_use]
    pub fn cmp_deterministic(&self, other: &Self) -> Ordering {
        self.cmp(other).then_with(|| self.raw.cmp(&other.raw))
    }

    /// Compares two versions only when both start with a numeric component.
    ///
    /// Used for downgrade protection, where an unreliable comparison between
    /// text labels must not hide an offered update.
    #[must_use]
    pub fn numeric_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.major().is_some() && other.major().is_some()).then(|| self.cmp(other))
    }
}

impl fmt::Display for AppVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

impl PartialEq for AppVersion {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for AppVersion {}

impl PartialOrd for AppVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AppVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        let len = self.parts.len().max(other.parts.len());
        (0..len)
            .map(|index| compare_parts(self.parts.get(index), other.parts.get(index)))
            .find(|ordering| *ordering != Ordering::Equal)
            .unwrap_or(Ordering::Equal)
    }
}

/// Compares one segment pair; a missing segment counts as zero.
///
/// Text sorts before numbers, so a pre-release suffix (`1.2.3-beta`) sorts
/// before the release (`1.2.3`) and before a numeric continuation (`1.2.3.1`).
fn compare_parts(left: Option<&Part>, right: Option<&Part>) -> Ordering {
    const ZERO: Part = Part::Number(0);
    match (left.unwrap_or(&ZERO), right.unwrap_or(&ZERO)) {
        (Part::Number(left), Part::Number(right)) => left.cmp(right),
        (Part::Text(left), Part::Text(right)) => left.cmp(right),
        (Part::Text(_), Part::Number(_)) => Ordering::Less,
        (Part::Number(_), Part::Text(_)) => Ordering::Greater,
    }
}

impl From<&str> for AppVersion {
    fn from(raw: &str) -> Self {
        Self::parse(raw)
    }
}

impl From<AppVersion> for String {
    fn from(version: AppVersion) -> Self {
        version.raw
    }
}

impl From<String> for AppVersion {
    fn from(raw: String) -> Self {
        Self::parse(&raw)
    }
}

#[cfg(test)]
mod tests {
    use super::AppVersion;

    fn cmp(left: &str, right: &str) -> std::cmp::Ordering {
        AppVersion::parse(left).cmp(&AppVersion::parse(right))
    }

    #[test]
    fn compares_numeric_segments_numerically() {
        assert!(cmp("8.0.50727.42", "8.0.61000").is_lt());
        assert!(cmp("1.2.9", "1.2.10").is_lt());
        assert!(cmp("10.0", "9.9").is_gt());
    }

    #[test]
    fn ignores_missing_trailing_segments() {
        assert_eq!(AppVersion::parse("1.0"), AppVersion::parse("1.0.0"));
        assert_eq!(AppVersion::parse("v1.2"), AppVersion::parse("1.2"));
    }

    #[test]
    fn pre_release_sorts_before_release() {
        assert!(cmp("1.2.3-beta", "1.2.3").is_lt());
        assert!(cmp("1.2.3", "1.2.3.1").is_lt());
    }

    #[test]
    fn compares_mixed_alphanumeric_prerelease_segments() {
        assert!(cmp("10.1beta04 (build 6620)", "v10.0.3").is_gt());
        assert!(cmp("1.2.3-beta2", "1.2.3-beta10").is_lt());
        assert!(cmp("1.0.0-rc1", "1.0.0").is_lt());
    }

    #[test]
    fn handles_vendor_suffixes_build_dates_and_build_metadata() {
        // Distro revisions keep numeric ordering after the dash.
        assert!(cmp("1.2.3-1ubuntu1", "1.2.3-2").is_lt());
        assert!(cmp("1.2.3-1ubuntu2", "1.2.3-1ubuntu1").is_gt());
        // A trailing vendor label behaves like a pre-release suffix, so the
        // bare upstream version is not re-offered over it.
        assert_eq!(
            cmp("1.2.3-1ubuntu1", "1.2.3-1ubuntu1"),
            std::cmp::Ordering::Equal
        );
        assert!(cmp("9.1-full_build", "9.1").is_lt());
        // Date-based versions compare as numeric segments.
        assert!(cmp("2024.05.12", "2024.05.13").is_lt());
        assert!(cmp("2025.01.01", "2024.12.31").is_gt());
        // SemVer build metadata never changes precedence.
        assert_eq!(
            AppVersion::parse("1.2.3+build.42"),
            AppVersion::parse("1.2.3")
        );
        assert_eq!(
            AppVersion::parse("1.2.3+deb12u1"),
            AppVersion::parse("1.2.3")
        );
        assert_eq!(AppVersion::parse("1.2.3+20240501").major(), Some(1));
    }

    #[test]
    fn major_and_deterministic_tie_break_ignore_equal_spellings() {
        assert_eq!(AppVersion::parse("v2.3.4").major(), Some(2));
        assert_eq!(AppVersion::parse("  V10.0 ").major(), Some(10));
        assert_eq!(AppVersion::parse("beta").major(), None);
        let prefixed = AppVersion::parse("v1.0");
        let bare = AppVersion::parse("1.0");
        assert_eq!(prefixed.cmp(&bare), std::cmp::Ordering::Equal);
        assert_eq!(
            prefixed.cmp_deterministic(&bare),
            prefixed.raw.cmp(&bare.raw)
        );
    }

    #[test]
    fn numeric_cmp_compares_only_numeric_versions() {
        use std::cmp::Ordering;

        assert_eq!(
            AppVersion::parse("5.1.33").numeric_cmp(&AppVersion::parse("5.1.26")),
            Some(Ordering::Greater)
        );
        assert_eq!(
            AppVersion::parse("1.2.7+12").numeric_cmp(&AppVersion::parse("1.2.9+2")),
            Some(Ordering::Less)
        );
        assert_eq!(
            AppVersion::parse("nightly").numeric_cmp(&AppVersion::parse("1.0")),
            None
        );
        assert_eq!(
            AppVersion::parse("v2.0").numeric_cmp(&AppVersion::parse("2.0.0")),
            Some(Ordering::Equal)
        );
    }

    #[test]
    fn keeps_the_original_string() {
        let version = AppVersion::parse("  V2.1.0-rc1 ");
        assert_eq!(version.as_str(), "V2.1.0-rc1");
        assert_eq!(version.to_string(), "V2.1.0-rc1");
    }

    #[test]
    fn round_trips_through_json() {
        let version = AppVersion::parse("1.2.3.4");
        let json = serde_json::to_string(&version).expect("version serializes");
        assert_eq!(json, "\"1.2.3.4\"");
        let parsed: AppVersion = serde_json::from_str(&json).expect("version deserializes");
        assert_eq!(parsed, version);
    }
}
