//! Profile discovery, `apps.d` drop-ins and environment expansion.
//!
//! The default profile is resolved in this order:
//! 1. an explicit `--profile` path;
//! 2. an existing `./apps.toml` in the current directory (backward compatible);
//! 3. `$XDG_CONFIG_HOME/chipacabra/apps.toml`, or `~/.config/chipacabra/apps.toml`.
//!
//! Drop-in files live in `apps.d/*.toml` next to the profile file. They are read
//! in deterministic filename order and merged into the base profile. A rule or
//! policy field defined more than once keeps the first definition (main file
//! first, then drop-ins in ascending filename order) and records a conflict.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{AppRule, Profile, ProfileError};

/// Name of the drop-in directory next to the profile file.
pub const DROPIN_DIR_NAME: &str = "apps.d";

/// Which rule selected the active profile path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProfileOrigin {
    /// Explicit `--profile` path.
    Explicit,
    /// Existing `./apps.toml` in the current directory.
    Local,
    /// Default XDG config location.
    Xdg,
}

/// Resolved active profile path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedProfile {
    /// Profile file path.
    pub path: PathBuf,
    /// Why this path was chosen.
    pub origin: ProfileOrigin,
}

impl ResolvedProfile {
    /// Drop-in directory next to this profile file.
    #[must_use]
    pub fn dropin_dir(&self) -> PathBuf {
        dropin_dir(&self.path)
    }
}

/// Drop-in directory next to `profile_path`.
#[must_use]
pub fn dropin_dir(profile_path: &Path) -> PathBuf {
    profile_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .join(DROPIN_DIR_NAME)
}

/// Resolves the active profile path from the process environment.
#[must_use]
pub fn resolve_profile(requested: Option<&Path>) -> ResolvedProfile {
    let cwd = std::env::current_dir().unwrap_or_default();
    resolve_profile_with(requested, &cwd, &|name| std::env::var_os(name))
}

/// Pure profile resolution used by tests.
#[must_use]
pub fn resolve_profile_with<E: Fn(&str) -> Option<OsString> + ?Sized>(
    requested: Option<&Path>,
    cwd: &Path,
    env: &E,
) -> ResolvedProfile {
    if let Some(path) = requested.filter(|path| !path.as_os_str().is_empty()) {
        return ResolvedProfile {
            path: path.to_path_buf(),
            origin: ProfileOrigin::Explicit,
        };
    }
    let local = cwd.join("apps.toml");
    if local.is_file() {
        return ResolvedProfile {
            path: local,
            origin: ProfileOrigin::Local,
        };
    }
    let config_home = env("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home_dir(env).map(|home| home.join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    ResolvedProfile {
        path: config_home.join("chipacabra").join("apps.toml"),
        origin: ProfileOrigin::Xdg,
    }
}

/// Home directory from `HOME`, falling back to `USERPROFILE` on Windows.
fn home_dir<E: Fn(&str) -> Option<OsString> + ?Sized>(env: &E) -> Option<PathBuf> {
    env("HOME")
        .filter(|value| !value.is_empty())
        .or_else(|| env("USERPROFILE").filter(|value| !value.is_empty()))
        .map(PathBuf::from)
}

/// A drop-in entry that was skipped while loading a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredEntry {
    /// Ignored path.
    pub path: PathBuf,
    /// Why it was ignored.
    pub reason: String,
}

/// A rule or policy field defined in more than one profile file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeConflict {
    /// Rule or field identifier.
    pub target: String,
    /// File whose definition was kept.
    pub kept: PathBuf,
    /// File whose conflicting definition was ignored.
    pub ignored: PathBuf,
}

/// Diagnostics describing which profile files were loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDiagnostics {
    /// Main profile file path.
    pub main: PathBuf,
    /// Whether the main profile file exists.
    pub main_exists: bool,
    /// Drop-in directory inspected next to the main file.
    pub dropin_dir: PathBuf,
    /// Files that contributed rules, in merge order.
    pub loaded_files: Vec<PathBuf>,
    /// Drop-in entries that were skipped.
    pub ignored: Vec<IgnoredEntry>,
    /// Rules or policy fields defined in more than one file.
    pub conflicts: Vec<MergeConflict>,
}

/// Loads a profile with drop-ins, returning diagnostics.
pub fn inspect_profile(path: &Path) -> Result<ProfileDiagnostics, ProfileError> {
    Profile::load_with_diagnostics(path).map(|(_, diagnostics)| diagnostics)
}

impl Profile {
    /// Loads a profile file with environment expansion, treating a missing file
    /// as an empty profile, and merges `apps.d/*.toml` drop-ins.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when a file cannot be read, parsed or expanded.
    pub fn load_merged(path: &Path) -> Result<Self, ProfileError> {
        Self::load_with_diagnostics(path).map(|(profile, _)| profile)
    }

    /// Loads a profile with drop-ins, treating a missing main file as empty.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when a file cannot be read, parsed or expanded.
    pub fn load_or_default_merged(path: &Path) -> Result<Self, ProfileError> {
        Self::load_with_diagnostics(path).map(|(profile, _)| profile)
    }

    /// Loads the main profile and drop-ins plus merge diagnostics.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when a file cannot be read, parsed or expanded.
    pub fn load_with_diagnostics(path: &Path) -> Result<(Self, ProfileDiagnostics), ProfileError> {
        let mut diagnostics = ProfileDiagnostics {
            main: path.to_path_buf(),
            main_exists: false,
            dropin_dir: dropin_dir(path),
            loaded_files: Vec::new(),
            ignored: Vec::new(),
            conflicts: Vec::new(),
        };
        let mut merged = Self::default();
        let mut rule_sources = BTreeMap::new();
        let mut policy_sources = BTreeMap::new();
        if path.exists() {
            let main = Self::load(path)?;
            diagnostics.main_exists = true;
            diagnostics.loaded_files.push(path.to_path_buf());
            merge_profile(
                &mut merged,
                main,
                path,
                &mut rule_sources,
                &mut policy_sources,
                &mut diagnostics.conflicts,
            );
        }
        for dropin in dropin_files(&diagnostics.dropin_dir, &mut diagnostics.ignored)? {
            let profile = Self::load_dropin(&dropin)?;
            diagnostics.loaded_files.push(dropin.clone());
            merge_profile(
                &mut merged,
                profile,
                &dropin,
                &mut rule_sources,
                &mut policy_sources,
                &mut diagnostics.conflicts,
            );
        }
        Ok((merged, diagnostics))
    }

    /// Reads and parses a drop-in file, adding the path to parse errors.
    fn load_dropin(path: &Path) -> Result<Self, ProfileError> {
        Self::load(path).map_err(|error| match error {
            ProfileError::File { .. } => error,
            other => ProfileError::File {
                path: path.display().to_string(),
                message: other.to_string(),
            },
        })
    }
}

/// Collects sorted, valid drop-in files and records skipped entries.
fn dropin_files(dir: &Path, ignored: &mut Vec<IgnoredEntry>) -> Result<Vec<PathBuf>, ProfileError> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(ProfileError::Io {
                path: dir.display().to_string(),
                source,
            });
        }
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| ProfileError::Io {
            path: dir.display().to_string(),
            source,
        })?;
        names.push(entry.file_name());
    }
    names.sort();
    let mut files = Vec::new();
    for name in names {
        let path = dir.join(&name);
        let label = name.to_string_lossy();
        if label.starts_with('.') {
            ignored.push(IgnoredEntry {
                path,
                reason: "hidden file".to_owned(),
            });
            continue;
        }
        let is_file = std::fs::metadata(&path).is_ok_and(|metadata| metadata.is_file());
        if !is_file {
            ignored.push(IgnoredEntry {
                path,
                reason: "not a regular file".to_owned(),
            });
            continue;
        }
        let is_toml = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("toml"));
        if !is_toml {
            ignored.push(IgnoredEntry {
                path,
                reason: "not a .toml file".to_owned(),
            });
            continue;
        }
        files.push(path);
    }
    Ok(files)
}

#[cfg(test)]
pub(super) fn parse_profile_text_for_tests<E: Fn(&str) -> Option<String> + ?Sized>(
    text: &str,
    env: &E,
) -> Result<Profile, ProfileError> {
    parse_profile_text(text, env)
}

/// Parses profile TOML after expanding `${NAME}` environment variables.
pub(super) fn parse_profile_text<E: Fn(&str) -> Option<String> + ?Sized>(
    text: &str,
    env: &E,
) -> Result<Profile, ProfileError> {
    let mut value: toml::Value = toml::from_str(text)?;
    expand_value(&mut value, "", env)?;
    let profile: Profile = value.try_into()?;
    crate::network::Network::resolve(&profile.network)?;
    Ok(profile)
}

/// Expands environment variables in every string value of a TOML tree.
fn expand_value<E: Fn(&str) -> Option<String> + ?Sized>(
    value: &mut toml::Value,
    context: &str,
    env: &E,
) -> Result<(), ProfileError> {
    match value {
        toml::Value::String(text) => {
            *text = expand_string(text, context, env)?;
        }
        toml::Value::Array(items) => {
            for (index, item) in items.iter_mut().enumerate() {
                expand_value(item, &format!("{context}[{index}]"), env)?;
            }
        }
        toml::Value::Table(table) => {
            let mut keys: Vec<String> = table.keys().cloned().collect();
            keys.sort();
            for key in keys {
                let child = if context.is_empty() {
                    key.clone()
                } else {
                    format!("{context}.{key}")
                };
                if let Some(item) = table.get_mut(&key) {
                    expand_value(item, &child, env)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Expands `${NAME}` references in one string value.
fn expand_string<E: Fn(&str) -> Option<String> + ?Sized>(
    input: &str,
    context: &str,
    env: &E,
) -> Result<String, ProfileError> {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("${") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(ProfileError::EnvSyntax {
                context: context.to_owned(),
                message: "unclosed `${`".to_owned(),
            });
        };
        let name = &after[..end];
        let valid = !name.is_empty()
            && !name.as_bytes()[0].is_ascii_digit()
            && name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_');
        if !valid {
            return Err(ProfileError::EnvSyntax {
                context: context.to_owned(),
                message: format!("invalid variable name `{name}`"),
            });
        }
        let Some(value) = env(name) else {
            return Err(ProfileError::UndefinedEnv {
                variable: name.to_owned(),
                context: context.to_owned(),
            });
        };
        output.push_str(&value);
        rest = &after[end + 1..];
    }
    output.push_str(rest);
    Ok(output)
}

/// Merges one profile file into the accumulated profile, recording conflicts.
fn merge_profile(
    target: &mut Profile,
    incoming: Profile,
    source: &Path,
    rule_sources: &mut BTreeMap<String, PathBuf>,
    policy_sources: &mut BTreeMap<String, PathBuf>,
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
    merge_policy_field(
        "policy.auto_cooldown_days",
        &mut target.policy.auto_cooldown_days,
        policy.auto_cooldown_days,
        source,
        policy_sources,
        conflicts,
    );
    merge_policy_field(
        "policy.auto_major_upgrades",
        &mut target.policy.auto_major_upgrades,
        policy.auto_major_upgrades,
        source,
        policy_sources,
        conflicts,
    );
    merge_policy_field(
        "policy.security_advisories",
        &mut target.policy.security_advisories,
        policy.security_advisories,
        source,
        policy_sources,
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

/// Merges one optional policy field, keeping the first definition on conflict.
fn merge_policy_field<T: Copy + PartialEq>(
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
    if let Some(existing) = *slot {
        if existing != value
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

#[cfg(test)]
mod tests;
