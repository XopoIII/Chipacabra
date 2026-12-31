//! Personal profile (`apps.toml`) loading and saving.
//!
//! The profile is machine-local state: it describes which applications to
//! track, how to match them and which versions to pin. It is never committed
//! to the project repository.

use serde::{Deserialize, Serialize};

/// Current profile schema version written to disk.
pub const PROFILE_SCHEMA_VERSION: u32 = 2;

/// Schema version assumed for legacy profiles without a `schema` field.
const LEGACY_PROFILE_SCHEMA_VERSION: u32 = 1;

/// Serde default for profiles created before schema versioning.
fn default_profile_schema() -> u32 {
    LEGACY_PROFILE_SCHEMA_VERSION
}

/// A personal profile: which applications to track and how.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// Profile schema version; legacy profiles default to version 1 and are
    /// migrated to [`PROFILE_SCHEMA_VERSION`] when loaded.
    #[serde(default = "default_profile_schema")]
    pub schema: u32,
    /// Explicit mappings and overrides.
    #[serde(default)]
    pub apps: Vec<AppRule>,
    /// Optional automatic-update policy.
    #[serde(default, skip_serializing_if = "crate::policy::Policy::is_default")]
    pub policy: crate::policy::Policy,
    /// Optional machine-local mirrors and endpoint overrides.
    #[serde(
        default,
        skip_serializing_if = "crate::network::NetworkConfig::is_default"
    )]
    pub network: crate::network::NetworkConfig,
    /// Optional command/HTTP timeout overrides and retry policy.
    #[serde(
        default,
        skip_serializing_if = "crate::timeouts::TimeoutConfig::is_default"
    )]
    pub timeouts: crate::timeouts::TimeoutConfig,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            schema: PROFILE_SCHEMA_VERSION,
            apps: Vec::new(),
            policy: crate::policy::Policy::default(),
            network: crate::network::NetworkConfig::default(),
            timeouts: crate::timeouts::TimeoutConfig::default(),
        }
    }
}

mod discovery;
mod profile;
mod rule;

pub use discovery::{
    DROPIN_DIR_NAME, IgnoredEntry, MergeConflict, ProfileDiagnostics, ProfileOrigin,
    ResolvedProfile, dropin_dir, inspect_profile, resolve_profile, resolve_profile_with,
    resolve_xdg_profile, resolve_xdg_profile_with,
};
pub use rule::{AppRule, ExecutionContext, platform_arch, platform_key, platform_os};

/// Error while loading a profile.
#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    /// The file could not be read.
    #[error("cannot read profile {path}: {source}")]
    Io {
        /// Path that failed.
        path: String,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// The file is not valid TOML or does not match the schema.
    #[error("cannot parse profile: {0}")]
    Parse(#[from] toml::de::Error),
    /// The profile could not be serialized or written.
    #[error("cannot write profile {path}: {source}")]
    Save {
        /// Path that failed.
        path: String,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// The profile could not be serialized.
    #[error("cannot serialize profile: {0}")]
    Serialize(#[from] toml::ser::Error),
    /// A profile file could not be expanded or parsed.
    #[error("cannot load profile {path}: {message}")]
    File {
        /// Path of the failing file.
        path: String,
        /// Underlying error description.
        message: String,
    },
    /// A `${NAME}` reference uses a variable that is not set.
    #[error("undefined environment variable {variable} in {context}")]
    UndefinedEnv {
        /// Missing variable name.
        variable: String,
        /// Profile field containing the reference.
        context: String,
    },
    /// A `${NAME}` reference is malformed.
    #[error("invalid environment expansion in {context}: {message}")]
    EnvSyntax {
        /// Profile field containing the reference.
        context: String,
        /// What is wrong with the reference.
        message: String,
    },
    /// The `[network]` endpoint overrides are invalid.
    #[error("{0}")]
    Network(#[from] crate::network::NetworkError),
    /// The profile declares a newer schema than this build supports.
    #[error("profile schema version {found} is newer than supported version {supported}")]
    UnsupportedSchema {
        /// Schema version found in the profile.
        found: u32,
        /// Highest schema version understood by this build.
        supported: u32,
    },
    /// A profile field failed validation after parsing.
    #[error("invalid profile field {field}: {message}")]
    InvalidField {
        /// Dotted field path or description.
        field: String,
        /// Why the value is invalid.
        message: String,
    },
}

#[cfg(test)]
mod tests;
