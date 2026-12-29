//! Profile loading, schema migration, matching and skip helpers.

use std::collections::BTreeMap;
use std::path::Path;

use crate::model::AppUpdate;
use crate::policy::parse_date_days;
use crate::scan::normalize;
use crate::version::AppVersion;

use super::rule::scope_matches;
use super::{AppRule, ExecutionContext, PROFILE_SCHEMA_VERSION, Profile, ProfileError, discovery};

impl Profile {
    /// Loads a profile from a TOML file.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the file cannot be read or parsed.
    pub fn load(path: &Path) -> Result<Self, ProfileError> {
        let text = std::fs::read_to_string(path).map_err(|source| ProfileError::Io {
            path: path.display().to_string(),
            source,
        })?;
        discovery::parse_profile_text(&text, &|name| std::env::var(name).ok())
    }

    /// Loads a profile, treating a missing file as an empty one.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the file exists but cannot be read or parsed.
    pub fn load_or_default(path: &Path) -> Result<Self, ProfileError> {
        if path.exists() {
            Self::load(path)
        } else {
            Ok(Self::default())
        }
    }

    /// Writes the profile as TOML.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the profile cannot be serialized or written.
    pub fn save(&self, path: &Path) -> Result<(), ProfileError> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent).map_err(|source| ProfileError::Save {
                path: path.display().to_string(),
                source,
            })?;
        }
        let mut current = self.clone();
        if current.schema < PROFILE_SCHEMA_VERSION {
            current = current.migrate()?;
        }
        let text = toml::to_string_pretty(&current)?;
        std::fs::write(path, text).map_err(|source| ProfileError::Save {
            path: path.display().to_string(),
            source,
        })
    }

    /// Migrates a profile to the current schema and validates its fields.
    ///
    /// Version 1 profiles keep permanent `skip` lists and `pin` values; new
    /// fields (`skip_until`, `major_only`) default to empty/unset.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the schema is unsupported or a field is invalid.
    pub fn migrate(mut self) -> Result<Self, ProfileError> {
        if self.schema == 0 {
            return Err(ProfileError::InvalidField {
                field: "schema".to_owned(),
                message: "schema version must be at least 1".to_owned(),
            });
        }
        if self.schema > PROFILE_SCHEMA_VERSION {
            return Err(ProfileError::UnsupportedSchema {
                found: self.schema,
                supported: PROFILE_SCHEMA_VERSION,
            });
        }
        if self.schema < PROFILE_SCHEMA_VERSION {
            // v1 -> v2: legacy `skip` remains permanent and `pin` is kept;
            // new fields already have backward-compatible defaults.
            self.schema = PROFILE_SCHEMA_VERSION;
        }
        for (index, rule) in self.apps.iter().enumerate() {
            for (version, until) in &rule.skip_until {
                if version.trim().is_empty() {
                    return Err(ProfileError::InvalidField {
                        field: format!("apps[{index}].skip_until"),
                        message: "skipped version is empty".to_owned(),
                    });
                }
                if parse_date_days(until).is_none() {
                    return Err(ProfileError::InvalidField {
                        field: format!("apps[{index}].skip_until.{version}"),
                        message: format!("expected YYYY-MM-DD date, got {until:?}"),
                    });
                }
            }
        }
        self.timeouts
            .validate()
            .map_err(|message| ProfileError::InvalidField {
                field: "timeouts".to_owned(),
                message,
            })?;
        Ok(self)
    }

    /// Parses profile TOML directly (without environment expansion), applying
    /// schema migration and validation.
    ///
    /// # Errors
    /// Returns [`ProfileError`] when the text cannot be parsed or is invalid.
    pub fn from_toml_str(text: &str) -> Result<Self, ProfileError> {
        let profile: Self = toml::from_str(text)?;
        profile.migrate()
    }

    /// Finds a host rule by application name and provider.
    pub fn find(&self, name: &str, provider: &str) -> Option<&AppRule> {
        self.apps
            .iter()
            .find(|rule| rule.name == name && rule.provider == provider && rule.distro.is_none())
    }

    /// Whether `update`'s offered version is skipped by a profile rule today.
    ///
    /// A rule applies when the provider matches and either the application
    /// name or the package id matches the update.
    pub fn skips_update(&self, update: &AppUpdate) -> bool {
        self.skips_update_at(update, crate::policy::today_days())
    }

    /// Whether `update`'s offered version is skipped on `today_days`.
    pub fn skips_update_at(&self, update: &AppUpdate, today_days: i64) -> bool {
        self.apps.iter().any(|rule| {
            rule.provider == update.provider
                && scope_matches(rule.distro.as_deref(), &update.scope)
                && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                    || rule.id.eq_ignore_ascii_case(&update.package))
                && rule.skips_at(&update.available, today_days)
        })
    }

    /// Whether the global or matching per-rule major-only filter applies.
    ///
    /// A matching rule's explicit `major_only` setting overrides the global
    /// `[policy] major_only` value; an exact package-id match wins over a
    /// display-name match.
    pub fn major_only_applies(&self, update: &AppUpdate) -> bool {
        let mut by_name = None;
        for rule in &self.apps {
            if rule.provider != update.provider
                || !scope_matches(rule.distro.as_deref(), &update.scope)
            {
                continue;
            }
            let id_match = rule.id.eq_ignore_ascii_case(&update.package);
            let name_match = normalize::name(&rule.name) == normalize::name(&update.app.name);
            if !id_match && !name_match {
                continue;
            }
            let Some(value) = rule.major_only else {
                continue;
            };
            if id_match {
                return value;
            }
            by_name.get_or_insert(value);
        }
        by_name.unwrap_or_else(|| self.policy.major_only.unwrap_or(false))
    }

    /// Whether `update` is withheld by a major-only filter.
    ///
    /// System updates ignore profile filters; updates whose installed or
    /// offered major version cannot be determined are withheld when the
    /// filter is active.
    pub fn filters_major_only(&self, update: &AppUpdate) -> bool {
        !update.is_system()
            && self.major_only_applies(update)
            && !crate::policy::is_major_update(update)
    }

    /// Whether `update` is withheld by a skip or major-only filter on `today_days`.
    pub fn withholds_update_at(&self, update: &AppUpdate, today_days: i64) -> bool {
        !update.is_system()
            && (self.skips_update_at(update, today_days) || self.filters_major_only(update))
    }

    /// Removes expired timed skips from all rules; returns entries removed.
    pub fn prune_expired_skips(&mut self, today_days: i64) -> usize {
        let mut removed = 0;
        for rule in &mut self.apps {
            let before = rule.skip_until.len();
            rule.skip_until
                .retain(|_, until| parse_date_days(until).is_some_and(|day| today_days < day));
            removed += before - rule.skip_until.len();
        }
        removed
    }

    /// Whether `update` may be installed by an unattended `--auto` run.
    pub fn allows_auto(&self, update: &AppUpdate) -> bool {
        self.allows_auto_with(update, None, crate::policy::today_days())
    }

    /// Whether `update` may be installed automatically under policy hints.
    pub fn allows_auto_with(
        &self,
        update: &AppUpdate,
        hints: Option<&crate::policy::UpdateHints>,
        today_days: i64,
    ) -> bool {
        self.has_auto_rule(update)
            && !self.withholds_update_at(update, today_days)
            && crate::policy::allows_auto(&self.policy, update, hints, today_days)
    }

    /// Whether an `auto = true` profile rule matches `update`.
    pub fn has_auto_rule(&self, update: &AppUpdate) -> bool {
        self.apps.iter().any(|rule| {
            rule.auto
                && rule.provider == update.provider
                && scope_matches(rule.distro.as_deref(), &update.scope)
                && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                    || rule.id.eq_ignore_ascii_case(&update.package))
        })
    }

    /// Execution context of the rule matching `update`.
    ///
    /// An exact package-id match wins over a display-name match; when no
    /// matching rule sets a context the safe `user` default applies.
    pub fn execution_context_for_update(&self, update: &AppUpdate) -> ExecutionContext {
        let mut by_name = None;
        for rule in &self.apps {
            if rule.provider != update.provider
                || !scope_matches(rule.distro.as_deref(), &update.scope)
            {
                continue;
            }
            let id_match = rule.id.eq_ignore_ascii_case(&update.package);
            let name_match = normalize::name(&rule.name) == normalize::name(&update.app.name);
            if !id_match && !name_match {
                continue;
            }
            let Some(context) = rule.context else {
                continue;
            };
            if id_match {
                return context;
            }
            by_name.get_or_insert(context);
        }
        by_name.unwrap_or_default()
    }

    /// Builds a new profile rule for a provider-discovered update.
    fn new_rule_for_update(update: &AppUpdate) -> AppRule {
        let distro = update.scope.wsl_distro();
        AppRule {
            name: update.app.name.clone(),
            provider: update.provider.clone(),
            id: update.package.clone(),
            source: None,
            context: None,
            tag_prefix: None,
            pin: None,
            asset: None,
            silent_args: None,
            sha256: None,
            skip: Vec::new(),
            skip_until: BTreeMap::new(),
            major_only: None,
            auto: false,
            assets: BTreeMap::new(),
            distro: distro.map(str::to_owned),
        }
    }

    /// Remembers `update`'s offered version as permanently skipped.
    ///
    /// Existing rule fields (including `pin`) are preserved; a new rule is
    /// created for provider-discovered updates.
    pub fn skip_update(&mut self, update: &AppUpdate) {
        self.skip_update_with(update, None);
    }

    /// Remembers `update`'s offered version as skipped until a `YYYY-MM-DD` date.
    ///
    /// The version is offered again on the end date.
    ///
    /// # Errors
    /// Returns [`ProfileError::InvalidField`] when `until` is not a valid date.
    pub fn skip_update_until(
        &mut self,
        update: &AppUpdate,
        until: &str,
    ) -> Result<(), ProfileError> {
        if parse_date_days(until).is_none() {
            return Err(ProfileError::InvalidField {
                field: "skip_until".to_owned(),
                message: format!("expected YYYY-MM-DD date, got {until:?}"),
            });
        }
        self.skip_update_with(update, Some(until));
        Ok(())
    }

    /// Remembers `update`'s offered version as skipped for `days` days from
    /// `today_days` and returns the computed `YYYY-MM-DD` end date.
    ///
    /// # Errors
    /// Returns [`ProfileError::InvalidField`] when `days` is zero.
    pub fn skip_update_days(
        &mut self,
        update: &AppUpdate,
        days: u32,
        today_days: i64,
    ) -> Result<String, ProfileError> {
        if days == 0 {
            return Err(ProfileError::InvalidField {
                field: "days".to_owned(),
                message: "skip duration must be at least one day".to_owned(),
            });
        }
        let until = crate::policy::format_date_days(today_days.saturating_add(i64::from(days)));
        self.skip_update_until(update, &until)?;
        Ok(until)
    }

    /// Adds a permanent or timed skip entry, preserving other rule fields.
    fn skip_update_with(&mut self, update: &AppUpdate, until: Option<&str>) {
        let distro = update.scope.wsl_distro();
        let existing = self
            .apps
            .iter()
            .find(|rule| {
                rule.name == update.app.name
                    && rule.provider == update.provider
                    && rule.distro.as_deref() == distro
            })
            .cloned();
        let mut rule = existing.unwrap_or_else(|| Self::new_rule_for_update(update));
        if rule.id.is_empty() {
            rule.id.clone_from(&update.package);
        }
        let offered = AppVersion::parse(&update.available);
        if let Some(until) = until {
            rule.skip
                .retain(|skipped| AppVersion::parse(skipped) != offered);
            rule.skip_until
                .retain(|skipped, _| AppVersion::parse(skipped) != offered);
            rule.skip_until
                .insert(update.available.clone(), until.to_owned());
        } else {
            rule.skip_until
                .retain(|skipped, _| AppVersion::parse(skipped) != offered);
            if !rule
                .skip
                .iter()
                .any(|skipped| AppVersion::parse(skipped) == offered)
            {
                rule.skip.push(update.available.clone());
            }
        }
        self.upsert(rule);
    }

    /// Removes one offered version from the skip lists of matching rules.
    ///
    /// Also overrides a major-only filter that withheld the update by setting
    /// a matching rule's `major_only = false`. Returns whether anything changed.
    pub fn unskip_update(&mut self, update: &AppUpdate) -> bool {
        let offered = AppVersion::parse(&update.available);
        let filtered = self.filters_major_only(update);
        let mut changed = false;
        for rule in &mut self.apps {
            if rule.provider == update.provider
                && scope_matches(rule.distro.as_deref(), &update.scope)
                && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                    || rule.id.eq_ignore_ascii_case(&update.package))
            {
                let before = rule.skip.len() + rule.skip_until.len();
                rule.skip
                    .retain(|skipped| AppVersion::parse(skipped) != offered);
                rule.skip_until
                    .retain(|skipped, _| AppVersion::parse(skipped) != offered);
                changed |= rule.skip.len() + rule.skip_until.len() != before;
            }
        }
        if filtered {
            let mut matched = false;
            for rule in &mut self.apps {
                if rule.provider == update.provider
                    && scope_matches(rule.distro.as_deref(), &update.scope)
                    && (normalize::name(&rule.name) == normalize::name(&update.app.name)
                        || rule.id.eq_ignore_ascii_case(&update.package))
                {
                    rule.major_only = Some(false);
                    matched = true;
                }
            }
            if !matched {
                let mut rule = Self::new_rule_for_update(update);
                rule.major_only = Some(false);
                self.upsert(rule);
            }
            changed = true;
        }
        changed
    }

    /// Clears skip lists for rules matching `package` by id (case-insensitive).
    ///
    /// Returns the number of rules changed.
    pub fn unskip_package(&mut self, package: &str) -> usize {
        let mut changed = 0;
        for rule in &mut self.apps {
            if rule.id.eq_ignore_ascii_case(package) {
                let changed_rule = !rule.skip.is_empty()
                    || !rule.skip_until.is_empty()
                    || rule.major_only == Some(true);
                rule.skip.clear();
                rule.skip_until.clear();
                if rule.major_only == Some(true) {
                    rule.major_only = Some(false);
                }
                changed += usize::from(changed_rule);
            }
        }
        changed
    }

    /// Inserts a rule, replacing an existing rule with the same name, provider and scope.
    pub fn upsert(&mut self, rule: AppRule) {
        if let Some(existing) = self.apps.iter_mut().find(|existing| {
            existing.name == rule.name
                && existing.provider == rule.provider
                && existing.distro == rule.distro
        }) {
            *existing = rule;
        } else {
            self.apps.push(rule);
        }
    }

    /// Removes the host rule for `name` and `provider`, returning whether one was removed.
    pub fn remove_rule(&mut self, name: &str, provider: &str) -> bool {
        let before = self.apps.len();
        self.apps.retain(|rule| {
            !(rule.name == name && rule.provider == provider && rule.distro.is_none())
        });
        self.apps.len() != before
    }
}
