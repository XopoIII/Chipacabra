//! Parsing and formatting of `chipacabra://` deep links.
//!
//! Supported forms:
//!
//! - `chipacabra://check` - open the updates view and run a check.
//! - `chipacabra://update/<provider>/<package>` - focus one offered update.
//!
//! Both the desktop GUI and the `cpc open` automation helper use this module
//! so URL validation and canonical formatting stay in one place.

use std::fmt::{self, Write as _};

use serde::{Deserialize, Serialize};

/// URL scheme used by Chipacabra deep links.
pub const SCHEME: &str = "chipacabra";

/// Maximum accepted package identifier length after decoding.
const MAX_PACKAGE_LEN: usize = 512;

/// Maximum accepted provider identifier length.
const MAX_PROVIDER_LEN: usize = 64;

/// One validated Chipacabra deep-link action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum DeepLink {
    /// Open the updates view and run a fresh check.
    Check,
    /// Focus a specific offered update identified by provider and package id.
    Update {
        /// Provider identifier, for example `winget`, `brew` or `github`.
        provider: String,
        /// Provider package id or repository, for example `Discord.Discord`.
        package: String,
    },
}

impl DeepLink {
    /// Parses a `chipacabra://` URL; returns `None` for other schemes or malformed input.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim();
        let (scheme, rest) = trimmed.split_once("://")?;
        if !scheme.eq_ignore_ascii_case(SCHEME) {
            return None;
        }
        let rest = rest.split(['?', '#']).next().unwrap_or(rest);
        let rest = rest.trim_matches('/');
        if rest.is_empty() {
            return None;
        }
        let (action, tail) = rest.split_once('/').unwrap_or((rest, ""));
        match action.to_ascii_lowercase().as_str() {
            "check" if tail.is_empty() => Some(Self::Check),
            "update" => {
                let (provider_raw, package_raw) = tail.split_once('/')?;
                let provider = decode_part(provider_raw)?.to_ascii_lowercase();
                let package = decode_part(package_raw)?;
                Self::update(&provider, &package)
            }
            _ => None,
        }
    }

    /// Builds a validated update link, normalizing the provider to lower case.
    #[must_use]
    pub fn update(provider: &str, package: &str) -> Option<Self> {
        let provider = provider.trim().to_ascii_lowercase();
        let package = package.trim();
        if !valid_provider(&provider) || !valid_package(package) {
            return None;
        }
        Some(Self::Update {
            provider,
            package: package.to_owned(),
        })
    }

    /// Formats the canonical `chipacabra://` URL.
    #[must_use]
    pub fn to_url(&self) -> String {
        match self {
            Self::Check => format!("{SCHEME}://check"),
            Self::Update { provider, package } => format!(
                "{SCHEME}://update/{}/{}",
                encode_part(provider, false),
                encode_part(package, true)
            ),
        }
    }
}

impl fmt::Display for DeepLink {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_url())
    }
}

/// Parses a `chipacabra://` URL into a [`DeepLink`].
#[must_use]
pub fn parse_deep_link(input: &str) -> Option<DeepLink> {
    DeepLink::parse(input)
}

/// Formats a [`DeepLink`] as its canonical URL.
#[must_use]
pub fn format_deep_link(link: &DeepLink) -> String {
    link.to_url()
}

/// Whether a provider id is safe and recognized as an identifier token.
fn valid_provider(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_PROVIDER_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

/// Whether a package id is non-empty and free of whitespace/control characters.
fn valid_package(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_PACKAGE_LEN
        && !value
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
}

/// Percent-encodes a URL part, optionally preserving `/` separators.
fn encode_part(value: &str, keep_slash: bool) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'@')
            || (keep_slash && byte == b'/')
        {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Percent-decodes a URL part; invalid escapes or UTF-8 return `None`.
fn decode_part(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = hex_value(*bytes.get(index + 1)?)?;
            let low = hex_value(*bytes.get(index + 2)?)?;
            decoded.push(high * 16 + low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// Converts one hexadecimal digit to its value.
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
#[path = "deep_link_tests.rs"]
mod tests;
