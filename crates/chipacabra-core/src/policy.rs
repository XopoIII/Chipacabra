//! Update-age policy, automatic-install limits and calendar helpers.
//!
//! A profile may opt into a release cooldown and manual major upgrades. These
//! limits apply only to unattended (`auto = true`) installs; manual commands
//! always let the user choose.

use serde::{Deserialize, Serialize};

use crate::model::AppUpdate;

/// Automatic update policy from the `[policy]` profile table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Policy {
    /// Days a release must age before an automatic install offers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_cooldown_days: Option<u32>,
    /// Whether `auto = true` may install a new major version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_major_upgrades: Option<bool>,
    /// Whether only major-version updates are offered globally.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major_only: Option<bool>,
    /// Enables opt-in OSV advisory lookup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_advisories: Option<bool>,
}

impl Policy {
    /// Whether every policy option is unset (legacy behaviour).
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.auto_cooldown_days.is_none()
            && self.auto_major_upgrades.is_none()
            && self.major_only.is_none()
            && self.security_advisories.is_none()
    }
}

/// Extra per-update metadata from providers (Sparkle appcast and advisories).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateHints {
    /// Whether the vendor marks this update as critical.
    #[serde(default)]
    pub critical: bool,
    /// Optional Sparkle threshold: critical only below this installed version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub critical_below: Option<String>,
    /// Lowest installed version allowed to auto-upgrade (Sparkle field).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_auto_version: Option<String>,
    /// Sparkle phased rollout interval in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phased_rollout_interval_secs: Option<u64>,
    /// Installed release has an advisory fixed by the offered version.
    #[serde(default)]
    pub security_fix: bool,
    /// Offered version introduces a known advisory compared with installed.
    #[serde(default)]
    pub security_introduced: bool,
}

impl UpdateHints {
    /// Whether any hint is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.critical
            && self.critical_below.is_none()
            && self.minimum_auto_version.is_none()
            && self.phased_rollout_interval_secs.is_none()
            && !self.security_fix
            && !self.security_introduced
    }
}

/// Whether `policy` lets an automatic run install `update` with optional hints.
///
/// `today_days` is days since the Unix epoch (UTC).
#[must_use]
pub fn allows_auto(
    policy: &Policy,
    update: &AppUpdate,
    hints: Option<&UpdateHints>,
    today_days: i64,
) -> bool {
    let hints = hints.cloned().unwrap_or_default();
    let critical = is_critical(update, &hints);
    let security_override = hints.security_fix && !hints.security_introduced;
    if let Some(minimum) = hints.minimum_auto_version.as_deref()
        && let Some(installed) = update.app.version.as_ref()
        && installed < &crate::version::AppVersion::parse(minimum)
    {
        return false;
    }
    if !critical
        && !security_override
        && let Some(days) = policy.auto_cooldown_days
        && days > 0
        && let Some(released) = update
            .available_released
            .as_deref()
            .and_then(parse_date_days)
    {
        let age = today_days.saturating_sub(released);
        if age < i64::from(days) {
            return false;
        }
    }
    let installed_major = update
        .app
        .version
        .as_ref()
        .and_then(|version| leading_major(version.as_str()));
    let available_major = leading_major(&update.available);
    if !critical
        && policy.auto_major_upgrades == Some(false)
        && let (Some(installed), Some(available)) = (installed_major, available_major)
        && available > installed
    {
        return false;
    }
    if !critical && policy.major_only == Some(true) && !is_major_update(update) {
        return false;
    }
    if !critical
        && let Some(interval) = hints.phased_rollout_interval_secs
        && let Some(released) = update
            .available_released
            .as_deref()
            .and_then(parse_date_days)
    {
        let capped = interval.min(30 * 86_400);
        let delay_days = i64::try_from(capped.div_ceil(86_400).saturating_mul(6)).unwrap_or(30);
        if today_days < released.saturating_add(delay_days) {
            return false;
        }
    }
    true
}

/// Whether the vendor hint marks this update critical for the installed app.
fn is_critical(update: &AppUpdate, hints: &UpdateHints) -> bool {
    if !hints.critical {
        return false;
    }
    let Some(threshold) = hints.critical_below.as_deref() else {
        return true;
    };
    update
        .app
        .version
        .as_ref()
        .is_none_or(|installed| installed < &crate::version::AppVersion::parse(threshold))
}

/// Whether `update` bumps the leading numeric major version.
///
/// Unknown or non-numeric installed versions are never treated as a major
/// bump, so major-only filters stay conservative when evidence is missing.
#[must_use]
pub fn is_major_update(update: &AppUpdate) -> bool {
    let installed = update
        .app
        .version
        .as_ref()
        .and_then(crate::version::AppVersion::major);
    let available = leading_major(&update.available);
    matches!((installed, available), (Some(installed), Some(available)) if available > installed)
}

/// Extracts the leading numeric major component from a version string.
pub(crate) fn leading_major(version: &str) -> Option<u64> {
    crate::version::AppVersion::parse(version).major()
}

mod dates;

pub use dates::{format_date_days, parse_date_days, parse_rfc2822_date, today_days};

#[cfg(test)]
mod tests {
    use super::{
        Policy, UpdateHints, allows_auto, format_date_days, is_major_update, leading_major,
        parse_date_days, parse_rfc2822_date,
    };
    use crate::model::{
        AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
    };
    use crate::version::AppVersion;

    fn update(installed: &str, available: &str, released: Option<&str>) -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new("a"),
                name: "App".to_owned(),
                publisher: None,
                version: Some(AppVersion::parse(installed)),
                reported_versions: ReportedVersions::default(),
                source: InstallSource::PackageManager,
                install: InstallInfo::default(),
                uninstall: None,
                meta: crate::model::AppMeta::default(),
            },
            package: "owner/repo".to_owned(),
            available: available.to_owned(),
            provider: "github".to_owned(),
            source: None,
            current_released: None,
            available_released: released.map(str::to_owned),
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        }
    }

    #[test]
    fn dates_and_major_versions_parse_strictly() {
        assert_eq!(parse_date_days("1970-01-01"), Some(0));
        assert_eq!(parse_date_days("2024-02-29"), Some(19_782));
        assert_eq!(parse_date_days("2023-02-29"), None);
        assert_eq!(parse_date_days("2026-13-01"), None);
        assert_eq!(
            parse_rfc2822_date("Mon, 05 Oct 2015 19:20:11 +0000").as_deref(),
            Some("2015-10-05")
        );
        assert_eq!(
            parse_rfc2822_date("Mon, 05 Oct 2015 23:30:00 -0200").as_deref(),
            Some("2015-10-06")
        );
        assert_eq!(parse_rfc2822_date("bad"), None);
        assert_eq!(leading_major("v2.3.4"), Some(2));
        assert_eq!(leading_major("2026.1"), Some(2026));
        assert_eq!(leading_major("beta"), None);
        assert_eq!(format_date_days(0), "1970-01-01");
        assert_eq!(
            format_date_days(parse_date_days("2024-02-29").expect("date")),
            "2024-02-29"
        );
        assert!(is_major_update(&update("1.0", "2.0", None)));
        assert!(!is_major_update(&update("1.0", "1.9", None)));
        assert!(!is_major_update(&update("1.0+deb12u1", "1.0", None)));
    }

    #[test]
    fn major_only_policy_blocks_non_major_automatic_updates() {
        let policy = Policy {
            major_only: Some(true),
            ..Policy::default()
        };
        let today = parse_date_days("2026-06-10").expect("date");
        assert!(allows_auto(
            &policy,
            &update("1.0", "2.0", None),
            None,
            today
        ));
        assert!(!allows_auto(
            &policy,
            &update("1.0", "1.9", None),
            None,
            today
        ));
        let critical = UpdateHints {
            critical: true,
            ..UpdateHints::default()
        };
        assert!(allows_auto(
            &policy,
            &update("1.0", "1.9", None),
            Some(&critical),
            today
        ));
    }

    #[test]
    fn cooldown_policy_holds_fresh_but_not_old_or_security_or_critical() {
        let policy = Policy {
            auto_cooldown_days: Some(7),
            ..Policy::default()
        };
        let today = parse_date_days("2026-06-10").expect("date");
        let fresh = update("1.0", "1.1", Some("2026-06-08"));
        assert!(!allows_auto(&policy, &fresh, None, today));
        let old = update("1.0", "1.1", Some("2026-06-01"));
        assert!(allows_auto(&policy, &old, None, today));
        let unknown = update("1.0", "1.1", None);
        assert!(allows_auto(&policy, &unknown, None, today));
        let security = UpdateHints {
            security_fix: true,
            ..UpdateHints::default()
        };
        assert!(allows_auto(&policy, &fresh, Some(&security), today));
        let introduced = UpdateHints {
            security_fix: true,
            security_introduced: true,
            ..UpdateHints::default()
        };
        assert!(!allows_auto(&policy, &fresh, Some(&introduced), today));
        let critical = UpdateHints {
            critical: true,
            ..UpdateHints::default()
        };
        assert!(allows_auto(&policy, &fresh, Some(&critical), today));
    }

    #[test]
    fn major_policy_and_sparkle_hints_are_respected() {
        let policy = Policy {
            auto_major_upgrades: Some(false),
            ..Policy::default()
        };
        let today = parse_date_days("2026-06-10").expect("date");
        assert!(!allows_auto(
            &policy,
            &update("1.2", "2.0", None),
            None,
            today
        ));
        assert!(allows_auto(
            &policy,
            &update("1.2", "1.9", None),
            None,
            today
        ));
        let minimum = UpdateHints {
            minimum_auto_version: Some("1.0".to_owned()),
            ..UpdateHints::default()
        };
        assert!(!allows_auto(
            &Policy::default(),
            &update("0.9", "1.1", None),
            Some(&minimum),
            today
        ));
        let phased = UpdateHints {
            phased_rollout_interval_secs: Some(86_400),
            ..UpdateHints::default()
        };
        let release = update("1.0", "1.1", Some("2026-06-09"));
        assert!(!allows_auto(
            &Policy::default(),
            &release,
            Some(&phased),
            today
        ));
        let old_release = update("1.0", "1.1", Some("2026-06-01"));
        assert!(allows_auto(
            &Policy::default(),
            &old_release,
            Some(&phased),
            today
        ));
        let critical_below = UpdateHints {
            critical: true,
            critical_below: Some("2.0".to_owned()),
            ..UpdateHints::default()
        };
        let cooldown = Policy {
            auto_cooldown_days: Some(7),
            ..Policy::default()
        };
        let below = update("1.5", "2.1", Some("2026-06-09"));
        assert!(allows_auto(&cooldown, &below, Some(&critical_below), today));
        let above = update("2.5", "2.6", Some("2026-06-09"));
        assert!(!allows_auto(
            &cooldown,
            &above,
            Some(&critical_below),
            today
        ));
    }
}
