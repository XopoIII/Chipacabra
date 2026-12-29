use std::collections::BTreeMap;

use super::{AppRule, Profile};
use crate::model::AppUpdate;

fn rule(name: &str) -> AppRule {
    AppRule {
        name: name.to_owned(),
        provider: "github".to_owned(),
        id: "owner/repo".to_owned(),
        source: None,
        context: None,
        tag_prefix: None,
        pin: None,
        asset: Some("-setup.exe".to_owned()),
        silent_args: Some("/S".to_owned()),
        sha256: None,
        skip: Vec::new(),
        skip_until: BTreeMap::new(),
        major_only: None,
        auto: false,
        assets: BTreeMap::new(),
        distro: None,
    }
}

#[test]
fn parses_a_minimal_profile() {
    let profile: Profile = toml::from_str(
        r#"
        [[apps]]
        name = "7-Zip"
        provider = "winget"
        id = "7zip.7zip"
        "#,
    )
    .expect("profile should parse");

    assert_eq!(profile.apps.len(), 1);
    assert_eq!(profile.apps[0].provider, "winget");
    assert_eq!(profile.apps[0].pin, None);
    assert_eq!(profile.apps[0].asset, None);
}

#[test]
fn round_trips_through_a_file() {
    let dir = std::env::temp_dir().join(format!("chipacabra-profile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir creates");
    let path = dir.join("apps.toml");
    let mut profile = Profile::default();
    profile.upsert(rule("Krita"));

    profile.save(&path).expect("profile saves");
    let loaded = Profile::load(&path).expect("profile loads");

    assert_eq!(loaded.apps.len(), 1);
    assert_eq!(loaded.apps[0].asset.as_deref(), Some("-setup.exe"));
    std::fs::remove_dir_all(dir).expect("temp dir cleans up");
}

#[test]
fn finds_a_rule_by_name_and_provider() {
    let mut profile = Profile::default();
    profile.upsert(rule("Krita"));
    assert!(profile.find("Krita", "github").is_some());
    assert!(profile.find("Krita", "winget").is_none());
}

#[test]
fn upsert_replaces_the_same_name_and_provider() {
    let mut profile = Profile::default();
    profile.upsert(rule("Krita"));
    let mut replacement = rule("Krita");
    replacement.id = "other/repo".to_owned();
    profile.upsert(replacement);

    assert_eq!(profile.apps.len(), 1);
    assert_eq!(profile.apps[0].id, "other/repo");
}

fn update(name: &str, provider: &str, package: &str, available: &str) -> AppUpdate {
    use crate::model::{
        AppMeta, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
    };
    AppUpdate {
        app: InstalledApp {
            entry_id: EntryId::new(package),
            name: name.to_owned(),
            publisher: None,
            version: Some(crate::version::AppVersion::parse("1.0")),
            reported_versions: ReportedVersions::default(),
            source: InstallSource::PackageManager,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta::default(),
        },
        package: package.to_owned(),
        available: available.to_owned(),
        provider: provider.to_owned(),
        source: None,
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: Scope::Host,
        devel: false,
    }
}

#[test]
fn skipped_versions_are_withheld_until_another_version() {
    let mut profile = Profile::default();
    let first = update("Krita", "winget", "KDE.Krita", "6.0");
    profile.skip_update(&first);
    assert!(profile.skips_update(&first));
    assert!(!profile.skips_update(&update("Krita", "winget", "KDE.Krita", "6.1")));
    assert_eq!(profile.apps[0].skip, vec!["6.0".to_owned()]);

    assert_eq!(profile.unskip_package("kde.krita"), 1);
    assert!(!profile.skips_update(&first));
}

#[test]
fn unskip_update_removes_only_the_restored_version() {
    let mut profile = Profile::default();
    let first = update("Krita", "github", "owner/repo", "6.0");
    let second = update("Krita", "github", "owner/repo", "6.1");
    profile.skip_update(&first);
    profile.skip_update(&second);
    assert!(profile.unskip_update(&first));
    assert!(!profile.skips_update(&first));
    assert!(profile.skips_update(&second));
    assert_eq!(profile.apps[0].skip, vec!["6.1".to_owned()]);
    assert!(!profile.unskip_update(&first));
}

#[test]
fn auto_flag_allows_only_matching_rules_and_providers() {
    let krita = update("Krita", "winget", "KDE.Krita", "6.0");
    let mut profile = Profile::default();
    assert!(!profile.allows_auto(&krita));
    let mut rule = rule("Krita");
    rule.provider = "winget".to_owned();
    rule.id = "KDE.Krita".to_owned();
    rule.auto = true;
    profile.upsert(rule);
    assert!(profile.allows_auto(&krita));
    assert!(!profile.allows_auto(&update("Krita", "brew", "krita", "6.0")));
    assert!(!profile.allows_auto(&update("Other", "winget", "Other.App", "2.0")));
}

#[test]
fn skipping_preserves_existing_rule_fields() {
    let mut profile = Profile::default();
    profile.upsert(rule("Krita"));
    profile.skip_update(&update("Krita", "github", "owner/repo", "6.0"));
    assert_eq!(profile.apps.len(), 1);
    assert_eq!(profile.apps[0].id, "owner/repo");
    assert_eq!(profile.apps[0].asset.as_deref(), Some("-setup.exe"));
    assert_eq!(profile.apps[0].skip, vec!["6.0".to_owned()]);
}

#[test]
fn selects_assets_by_platform_and_round_trips_map() {
    use super::{platform_key, platform_os};
    let mut rule = rule("Krita");
    rule.asset = Some("legacy-asset".to_owned());
    assert_eq!(rule.asset_pattern(), Some("legacy-asset"));
    rule.assets
        .insert(platform_os().to_owned(), "os-asset".to_owned());
    assert_eq!(rule.asset_pattern(), Some("os-asset"));
    rule.assets
        .insert(platform_key(), "exact-arch-asset".to_owned());
    assert_eq!(rule.asset_pattern(), Some("exact-arch-asset"));

    let profile = Profile {
        apps: vec![rule],
        ..Profile::default()
    };
    let text = toml::to_string_pretty(&profile).expect("serializes");
    let parsed: Profile = toml::from_str(&text).expect("parses");
    assert_eq!(parsed.apps[0].asset_pattern(), Some("exact-arch-asset"));
}

#[test]
fn distro_rules_skip_and_replace_within_their_scope() {
    use crate::model::Scope;

    let mut profile = Profile::default();
    let mut update = update("Tool", "wsl", "tool", "2.0");
    update.scope = Scope::Wsl {
        distro: "Ubuntu".to_owned(),
    };
    profile.skip_update(&update);
    assert_eq!(profile.apps.len(), 1);
    assert_eq!(profile.apps[0].distro.as_deref(), Some("Ubuntu"));
    assert!(profile.skips_update(&update));

    let mut other_distro = update.clone();
    other_distro.scope = Scope::Wsl {
        distro: "Debian".to_owned(),
    };
    assert!(!profile.skips_update(&other_distro));
    let mut host = update.clone();
    host.scope = Scope::Host;
    assert!(!profile.skips_update(&host));

    let mut ubuntu = rule("Tool");
    ubuntu.provider = "github".to_owned();
    ubuntu.id = "owner/ubuntu".to_owned();
    ubuntu.distro = Some("Ubuntu".to_owned());
    let mut debian = ubuntu.clone();
    debian.id = "owner/debian".to_owned();
    debian.distro = Some("Debian".to_owned());
    profile.upsert(ubuntu);
    profile.upsert(debian);
    assert_eq!(profile.apps.len(), 3);
}

#[test]
fn profile_policy_round_trips_and_defaults_to_legacy_behaviour() {
    let default_profile: Profile = toml::from_str("apps = []\n").expect("legacy profile");
    assert!(default_profile.policy.is_default());
    let profile: Profile = toml::from_str(
        "apps = []\n[policy]\nauto_cooldown_days = 7\nauto_major_upgrades = false\nmajor_only = true\nsecurity_advisories = true\n",
    )
    .expect("policy profile");
    assert_eq!(profile.policy.auto_cooldown_days, Some(7));
    assert_eq!(profile.policy.auto_major_upgrades, Some(false));
    assert_eq!(profile.policy.major_only, Some(true));
    assert_eq!(profile.policy.security_advisories, Some(true));
    let text = toml::to_string_pretty(&profile).expect("serializes");
    assert!(text.contains("[policy]"));
    let parsed: Profile = toml::from_str(&text).expect("parses");
    assert_eq!(parsed.policy, profile.policy);
}

#[test]
fn migrates_legacy_profiles_preserving_pins_and_skip_lists() {
    use super::PROFILE_SCHEMA_VERSION;
    let text = r#"
[[apps]]
name = "Krita"
provider = "winget"
id = "KDE.Krita"
pin = "5.2.0"
skip = ["6.0.0"]
"#;
    let profile = Profile::from_toml_str(text).expect("legacy profile migrates");
    assert_eq!(profile.schema, PROFILE_SCHEMA_VERSION);
    assert_eq!(profile.apps[0].pin.as_deref(), Some("5.2.0"));
    assert_eq!(profile.apps[0].skip, vec!["6.0.0".to_owned()]);
    assert!(profile.apps[0].skip_until.is_empty());
    assert_eq!(profile.apps[0].major_only, None);
    let serialized = toml::to_string_pretty(&profile).expect("serializes");
    assert!(serialized.contains(&format!("schema = {PROFILE_SCHEMA_VERSION}")));
    assert!(serialized.contains("pin = \"5.2.0\""));
    assert!(serialized.contains("skip = [\"6.0.0\"]"));

    let future = Profile::from_toml_str("schema = 99\napps = []\n").expect_err("future schema");
    assert!(future.to_string().contains("newer than supported"));
    let zero = Profile::from_toml_str("schema = 0\napps = []\n").expect_err("zero schema");
    assert!(zero.to_string().contains("at least 1"));
    let bad_date = Profile::from_toml_str(
        "[[apps]]\nname = \"App\"\nprovider = \"github\"\nid = \"owner/repo\"\nskip_until = { \"1.0\" = \"tomorrow\" }\n",
    )
    .expect_err("invalid date");
    assert!(bad_date.to_string().contains("YYYY-MM-DD"));
}

#[test]
fn legacy_profile_file_is_migrated_and_saved_with_current_schema() {
    let dir = std::env::temp_dir().join(format!("chipacabra-schema-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir creates");
    let path = dir.join("apps.toml");
    std::fs::write(
        &path,
        "[[apps]]\nname = \"Krita\"\nprovider = \"winget\"\nid = \"KDE.Krita\"\npin = \"5.0\"\nskip = [\"6.0\"]\n",
    )
    .expect("legacy file writes");
    let loaded = Profile::load(&path).expect("legacy profile loads");
    assert_eq!(loaded.schema, super::PROFILE_SCHEMA_VERSION);
    assert_eq!(loaded.apps[0].pin.as_deref(), Some("5.0"));
    assert_eq!(loaded.apps[0].skip, vec!["6.0".to_owned()]);
    loaded.save(&path).expect("migrated profile saves");
    let saved = std::fs::read_to_string(&path).expect("saved profile reads");
    assert!(saved.contains(&format!("schema = {}", super::PROFILE_SCHEMA_VERSION)));
    let reloaded = Profile::load(&path).expect("migrated profile reloads");
    assert_eq!(reloaded.schema, super::PROFILE_SCHEMA_VERSION);
    assert_eq!(reloaded.apps[0].pin.as_deref(), Some("5.0"));
    std::fs::remove_dir_all(dir).expect("temp dir cleans up");
}

#[test]
fn parses_and_validates_timeout_configuration() {
    let profile = Profile::from_toml_str(
        "[timeouts]\ncheck_seconds = 30\ninstall_seconds = 600\nhttp_seconds = 15\nretries = 2\n",
    )
    .expect("timeouts parse");
    assert_eq!(profile.timeouts.check_seconds, Some(30));
    assert_eq!(profile.timeouts.install_seconds, Some(600));
    assert_eq!(profile.timeouts.http_seconds, Some(15));
    assert_eq!(profile.timeouts.retries, Some(2));
    let text = toml::to_string_pretty(&profile).expect("serializes");
    assert!(text.contains("[timeouts]"));
    let parsed = Profile::from_toml_str(&text).expect("round trips");
    assert_eq!(parsed.timeouts, profile.timeouts);

    let legacy = Profile::from_toml_str("apps = []\n").expect("legacy");
    assert!(legacy.timeouts.is_default());
    for invalid in [
        "[timeouts]\ncheck_seconds = 0\n",
        "[timeouts]\ninstall_seconds = 0\n",
        "[timeouts]\nhttp_seconds = 0\n",
        "[timeouts]\ncheck_seconds = 86401\n",
        "[timeouts]\nretries = 4\n",
    ] {
        let error = Profile::from_toml_str(invalid).expect_err("invalid timeouts");
        assert!(error.to_string().contains("timeouts"), "{error}");
    }
}

#[test]
fn temporary_skips_expire_on_their_end_date_and_keep_pins() {
    let mut profile = Profile::default();
    let mut rule = rule("Krita");
    rule.provider = "winget".to_owned();
    rule.id = "KDE.Krita".to_owned();
    rule.pin = Some("5.0".to_owned());
    profile.upsert(rule);
    let update = update("Krita", "winget", "KDE.Krita", "6.0");
    let today = crate::policy::parse_date_days("2026-01-10").expect("date");
    let until = profile
        .skip_update_days(&update, 7, today)
        .expect("timed skip");
    assert_eq!(until, "2026-01-17");
    assert_eq!(
        profile.apps[0].skip_until.get("6.0").map(String::as_str),
        Some("2026-01-17")
    );
    assert_eq!(profile.apps[0].pin.as_deref(), Some("5.0"));
    assert!(profile.skips_update_at(&update, today));
    assert!(profile.skips_update_at(&update, today + 6));
    assert!(!profile.skips_update_at(&update, today + 7));
    assert_eq!(
        profile.apps[0].skip_until_date("v6.0", today),
        Some("2026-01-17")
    );
    assert_eq!(profile.apps[0].skip_until_date("v6.0", today + 7), None);

    // Changing to a permanent skip removes the timed entry, and vice versa.
    profile.skip_update(&update);
    assert!(profile.apps[0].skip_until.is_empty());
    assert!(profile.apps[0].skips_at("6.0", today + 1000));
    profile
        .skip_update_until(&update, "2026-02-01")
        .expect("explicit date");
    assert_eq!(profile.apps[0].skip, Vec::<String>::new());
    assert_eq!(
        profile.apps[0].skip_until.get("6.0").map(String::as_str),
        Some("2026-02-01")
    );
    assert!(profile.skip_update_until(&update, "bad").is_err());
    assert!(profile.skip_update_days(&update, 0, today).is_err());
    assert_eq!(profile.prune_expired_skips(today + 30), 1);
    assert!(profile.apps[0].skip_until.is_empty());

    profile
        .skip_update_until(&update, "2026-02-01")
        .expect("explicit date");
    assert!(profile.unskip_update(&update));
    assert!(!profile.skips_update_at(&update, today));
    assert_eq!(profile.apps[0].pin.as_deref(), Some("5.0"));
    assert_eq!(profile.unskip_package("kde.krita"), 0);
}

#[test]
fn major_only_filter_is_global_with_rule_overrides_and_restore() {
    use crate::policy::Policy;
    let non_major = update("Krita", "winget", "KDE.Krita", "1.1");
    let major = update("Krita", "winget", "KDE.Krita", "2.0");
    let mut profile = Profile::default();
    assert!(!profile.filters_major_only(&non_major));
    profile.policy = Policy {
        major_only: Some(true),
        ..Policy::default()
    };
    assert!(profile.filters_major_only(&non_major));
    assert!(!profile.filters_major_only(&major));

    // Per-rule false override re-enables non-major updates for that app.
    let mut override_rule = rule("Krita");
    override_rule.provider = "winget".to_owned();
    override_rule.id = "KDE.Krita".to_owned();
    override_rule.major_only = Some(false);
    profile.upsert(override_rule.clone());
    assert!(!profile.major_only_applies(&non_major));
    assert!(!profile.filters_major_only(&non_major));

    // Per-rule true enables the filter even when the global policy is unset.
    let mut forced = Profile::default();
    override_rule.major_only = Some(true);
    forced.upsert(override_rule);
    assert!(forced.filters_major_only(&non_major));
    assert!(!forced.filters_major_only(&major));

    let mut unknown = non_major.clone();
    unknown.app.version = None;
    let unknown_major = Profile {
        policy: Policy {
            major_only: Some(true),
            ..Policy::default()
        },
        ..Profile::default()
    };
    assert!(unknown_major.filters_major_only(&unknown));

    // Restoring a filtered update creates/updates a per-rule false override.
    let mut restored = Profile {
        policy: Policy {
            major_only: Some(true),
            ..Policy::default()
        },
        ..Profile::default()
    };
    assert!(restored.filters_major_only(&non_major));
    assert!(restored.unskip_update(&non_major));
    assert_eq!(restored.apps[0].major_only, Some(false));
    assert!(!restored.filters_major_only(&non_major));

    // unskip_package clears rule-level major-only overrides as well.
    let mut pkg = Profile::default();
    let mut forced_rule = rule("Krita");
    forced_rule.provider = "winget".to_owned();
    forced_rule.id = "KDE.Krita".to_owned();
    forced_rule.major_only = Some(true);
    pkg.upsert(forced_rule);
    assert_eq!(pkg.unskip_package("kde.krita"), 1);
    assert_eq!(pkg.apps[0].major_only, Some(false));
}

#[test]
fn system_updates_ignore_skip_and_major_only_filters() {
    let mut profile = Profile {
        policy: crate::policy::Policy {
            major_only: Some(true),
            ..crate::policy::Policy::default()
        },
        ..Profile::default()
    };
    let system = update("System", "windows-update", "KB5034441", "1.1");
    let rule = AppRule {
        name: "System".to_owned(),
        provider: "windows-update".to_owned(),
        id: "KB5034441".to_owned(),
        source: None,
        context: None,
        tag_prefix: None,
        pin: None,
        asset: None,
        silent_args: None,
        sha256: None,
        skip: vec!["1.1".to_owned()],
        skip_until: BTreeMap::new(),
        major_only: Some(true),
        auto: false,
        assets: BTreeMap::new(),
        distro: None,
    };
    profile.upsert(rule);
    assert!(system.is_system());
    assert!(!profile.withholds_update_at(&system, 0));
}
