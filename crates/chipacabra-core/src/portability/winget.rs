//! `winget export`/`winget import` compatible package list documents.

use serde::{Deserialize, Serialize};

use crate::config::Profile;

use super::PortabilityError;

/// Winget package list schema written by exports.
pub const WINGET_SCHEMA: &str = "https://aka.ms/winget-packages.schema.2.0.json";

/// One package listed by `winget list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WingetPackage {
    /// Package identifier, for example `7zip.7zip`.
    pub id: String,
    /// Display name reported by winget.
    pub name: String,
    /// Source name (`winget` or `msstore`).
    pub source: String,
}

/// Winget package list document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WingetExportDocument {
    /// Schema URL.
    #[serde(rename = "$schema", default = "default_schema")]
    pub schema: String,
    /// Source groups with their packages.
    #[serde(rename = "Sources", default)]
    pub sources: Vec<WingetSource>,
    /// Optional winget version that generated the file; omitted by exports.
    #[serde(
        rename = "WinGetVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub winget_version: Option<String>,
    /// Optional creation timestamp; omitted by deterministic exports.
    #[serde(
        rename = "CreationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub creation_date: Option<String>,
}

/// One package source and its packages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WingetSource {
    /// Packages belonging to this source.
    #[serde(rename = "Packages", default)]
    pub packages: Vec<WingetPackageRef>,
    /// Source metadata.
    #[serde(rename = "SourceDetails", default)]
    pub details: WingetSourceDetails,
}

/// Source metadata required by the winget schema.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WingetSourceDetails {
    /// Source argument, such as the winget CDN URL.
    #[serde(rename = "Argument", default)]
    pub argument: String,
    /// Source identifier.
    #[serde(rename = "Identifier", default)]
    pub identifier: String,
    /// Source name (`winget` or `msstore`).
    #[serde(rename = "Name", default)]
    pub name: String,
    /// Source type.
    #[serde(rename = "Type", default)]
    pub source_type: String,
}

impl WingetSourceDetails {
    /// Details of the default winget community source.
    pub(crate) fn winget() -> Self {
        Self {
            argument: "https://cdn.winget.microsoft.com/cache".to_owned(),
            identifier: "Microsoft.Winget.Source_8wekyb3d8bbwe".to_owned(),
            name: "winget".to_owned(),
            source_type: "Microsoft.PreIndexed.Package".to_owned(),
        }
    }
}

/// One package entry in a winget package list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WingetPackageRef {
    /// Winget package identifier.
    #[serde(rename = "PackageIdentifier")]
    pub package_identifier: String,
}

/// Default schema URL for documents without one.
fn default_schema() -> String {
    WINGET_SCHEMA.to_owned()
}

/// Builds a winget package list from installed winget packages and profile rules.
pub(crate) fn build_document(
    profile: &Profile,
    packages: &[WingetPackage],
) -> WingetExportDocument {
    let mut ids: Vec<String> = packages
        .iter()
        .filter(|package| package.source.eq_ignore_ascii_case("winget"))
        .map(|package| package.id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect();
    ids.extend(
        profile
            .apps
            .iter()
            .filter(|rule| rule.provider == "winget")
            .map(|rule| rule.id.trim().to_owned())
            .filter(|id| !id.is_empty()),
    );
    ids.sort_by(|left, right| {
        left.to_ascii_lowercase()
            .cmp(&right.to_ascii_lowercase())
            .then_with(|| left.cmp(right))
    });
    ids.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    let packages: Vec<WingetPackageRef> = ids
        .into_iter()
        .map(|package_identifier| WingetPackageRef { package_identifier })
        .collect();
    let sources = if packages.is_empty() {
        Vec::new()
    } else {
        vec![WingetSource {
            packages,
            details: WingetSourceDetails::winget(),
        }]
    };
    WingetExportDocument {
        schema: WINGET_SCHEMA.to_owned(),
        sources,
        winget_version: None,
        creation_date: None,
    }
}

/// Parses a winget package list document.
///
/// # Errors
/// Returns [`PortabilityError::Json`] when the document is not valid JSON.
pub fn parse_winget(text: &str) -> Result<WingetExportDocument, PortabilityError> {
    serde_json::from_str(text).map_err(|error| {
        PortabilityError::Invalid(format!("cannot parse winget package list: {error}"))
    })
}

/// Renders a winget package list document as pretty JSON.
///
/// # Errors
/// Returns [`PortabilityError::Json`] when serialization fails.
pub fn render_winget(document: &WingetExportDocument) -> Result<String, PortabilityError> {
    Ok(serde_json::to_string_pretty(document)?)
}
