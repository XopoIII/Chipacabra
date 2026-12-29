use super::{
    Privilege, UnattendedLists, context_available, evaluate_update, parse_patterns,
    provider_supports_context, wildcard_match,
};
use crate::config::{AppRule, ExecutionContext, Profile};
use crate::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};

fn update(provider: &str, package: &str, name: &str) -> AppUpdate {
    AppUpdate {
        app: InstalledApp {
            entry_id: EntryId::new(format!("test:{package}")),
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
        available: "2.0".to_owned(),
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

fn rule(
    name: &str,
    provider: &str,
    id: &str,
    auto: bool,
    context: Option<ExecutionContext>,
) -> AppRule {
    AppRule {
        name: name.to_owned(),
        provider: provider.to_owned(),
        id: id.to_owned(),
        source: None,
        context,
        tag_prefix: None,
        pin: None,
        asset: None,
        silent_args: None,
        sha256: None,
        skip: Vec::new(),
        skip_until: std::collections::BTreeMap::new(),
        major_only: None,
        auto,
        assets: std::collections::BTreeMap::new(),
        distro: None,
    }
}

fn lists(include: &[&str], exclude: &[&str]) -> UnattendedLists {
    UnattendedLists {
        include_path: std::path::PathBuf::from("included_apps.txt"),
        exclude_path: std::path::PathBuf::from("excluded_apps.txt"),
        included: include.iter().map(|value| (*value).to_owned()).collect(),
        excluded: exclude.iter().map(|value| (*value).to_owned()).collect(),
    }
}

#[test]
fn parses_patterns_and_matches_wildcards_case_insensitively() {
    let patterns =
        parse_patterns("\n# comment\n  Mozilla*\n\n  7-Zip (x64)  \n# trailing\n*Edge?\n");
    assert_eq!(
        patterns,
        vec![
            "Mozilla*".to_owned(),
            "7-Zip (x64)".to_owned(),
            "*Edge?".to_owned()
        ]
    );
    assert!(wildcard_match("mozilla*", "Mozilla Firefox"));
    assert!(wildcard_match("Mozilla*", "mozilla firefox"));
    assert!(!wildcard_match("mozilla", "Mozilla Firefox"));
    assert!(wildcard_match("*Edge?", "Microsoft Edge4"));
    assert!(!wildcard_match("*Edge?", "Microsoft Edge"));
    assert!(wildcard_match("*", "anything"));
    assert!(wildcard_match("a*b*c", "aXXbYYc"));
    assert!(!wildcard_match("a*b*c", "aXXbYY"));
}

#[test]
fn loads_default_and_explicit_lists_with_clear_errors() {
    let dir = std::env::temp_dir().join(format!("chipacabra-lists-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let profile = dir.join("apps.toml");
    let loaded = UnattendedLists::load(&profile, None, None).expect("missing defaults are empty");
    assert_eq!(loaded.include_path, dir.join("included_apps.txt"));
    assert_eq!(loaded.exclude_path, dir.join("excluded_apps.txt"));
    assert_eq!(loaded.included.len(), 0);
    assert_eq!(loaded.excluded.len(), 0);

    std::fs::write(dir.join("included_apps.txt"), "Mozilla*\n# keep\n7-Zip\n")
        .expect("include writes");
    std::fs::write(dir.join("excluded_apps.txt"), "Mozilla Firefox\n").expect("exclude writes");
    let loaded = UnattendedLists::load(&profile, None, None).expect("defaults load");
    assert_eq!(
        loaded.included,
        vec!["Mozilla*".to_owned(), "7-Zip".to_owned()]
    );
    assert_eq!(loaded.excluded, vec!["Mozilla Firefox".to_owned()]);

    let explicit_include = dir.join("custom-include.txt");
    std::fs::write(&explicit_include, "Included\n").expect("override writes");
    let loaded = UnattendedLists::load(&profile, Some(&explicit_include), None)
        .expect("explicit override loads");
    assert_eq!(loaded.included, vec!["Included".to_owned()]);
    let missing = dir.join("missing.txt");
    let error = UnattendedLists::load(&profile, Some(&missing), None)
        .expect_err("missing explicit list fails");
    assert!(error.to_string().contains("missing.txt"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn excluded_list_wins_and_include_list_expands_auto_candidates() {
    let empty = Profile::default();
    let lists = lists(&["Mozilla*", "seven?"], &["mozilla firefox"]);
    let today = crate::policy::parse_date_days("2026-01-10").expect("date");

    let firefox = update("winget", "Mozilla.Firefox", "Mozilla Firefox");
    let decision = evaluate_update(&empty, &lists, &firefox, None, today, Privilege::User);
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "excluded");
    assert_eq!(decision.context, ExecutionContext::User);
    assert!(decision.detail.contains("mozilla firefox"));

    let edge = update("winget", "Mozilla.Edge", "Mozilla Edge");
    let decision = evaluate_update(&empty, &lists, &edge, None, today, Privilege::User);
    assert!(decision.eligible);
    assert_eq!(decision.source.as_deref(), Some("include-list"));
    assert_eq!(decision.reason, "allowed");

    let by_package = update("winget", "Vendor.Seven1", "Some App");
    let decision = evaluate_update(&empty, &lists, &by_package, None, today, Privilege::User);
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "not-allowlisted");

    // Exclude wins over TOML auto = true.
    let with_rule = Profile {
        apps: vec![rule(
            "Mozilla Firefox",
            "winget",
            "Mozilla.Firefox",
            true,
            None,
        )],
        ..Profile::default()
    };
    let decision = evaluate_update(&with_rule, &lists, &firefox, None, today, Privilege::User);
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "excluded");

    // TOML auto = true still allows apps outside the include list.
    let other = update("winget", "Vendor.Other", "Other App");
    let decision = evaluate_update(&with_rule, &lists, &other, None, today, Privilege::User);
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "not-allowlisted");
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one fixture covers policy and every execution-context outcome"
)]
fn policy_and_execution_context_filter_eligible_updates() {
    let today = crate::policy::parse_date_days("2026-01-10").expect("date");
    let included = update("winget", "Vendor.App", "Included App");
    let lists = lists(&["Included*"], &[]);

    let policy_profile = Profile {
        policy: crate::policy::Policy {
            auto_cooldown_days: Some(7),
            ..crate::policy::Policy::default()
        },
        ..Profile::default()
    };
    let mut fresh = included.clone();
    fresh.available_released = Some("2026-01-08".to_owned());
    let decision = evaluate_update(
        &policy_profile,
        &lists,
        &fresh,
        None,
        today,
        Privilege::User,
    );
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "policy");
    let mut old = included.clone();
    old.available_released = Some("2026-01-01".to_owned());
    let decision = evaluate_update(&policy_profile, &lists, &old, None, today, Privilege::User);
    assert!(decision.eligible);

    let unsupported = Profile {
        apps: vec![rule(
            "Included App",
            "github",
            "org/app",
            true,
            Some(ExecutionContext::Elevated),
        )],
        ..Profile::default()
    };
    let github = update("github", "org/app", "Included App");
    let decision = evaluate_update(&unsupported, &lists, &github, None, today, Privilege::User);
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "context-unsupported");
    assert!(!decision.context_supported);

    let elevated_profile = Profile {
        apps: vec![rule(
            "Included App",
            "winget",
            "Vendor.App",
            true,
            Some(ExecutionContext::Elevated),
        )],
        ..Profile::default()
    };
    let decision = evaluate_update(
        &elevated_profile,
        &lists,
        &included,
        None,
        today,
        Privilege::User,
    );
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "context-unavailable");
    assert_eq!(decision.context, ExecutionContext::Elevated);
    let decision = evaluate_update(
        &elevated_profile,
        &lists,
        &included,
        None,
        today,
        Privilege::Elevated,
    );
    assert!(decision.eligible);
    assert!(decision.context_available);

    let system_profile = Profile {
        apps: vec![rule(
            "Included App",
            "winget",
            "Vendor.App",
            true,
            Some(ExecutionContext::System),
        )],
        ..Profile::default()
    };
    let decision = evaluate_update(
        &system_profile,
        &lists,
        &included,
        None,
        today,
        Privilege::Elevated,
    );
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "context-unavailable");
    let decision = evaluate_update(
        &system_profile,
        &lists,
        &included,
        None,
        today,
        Privilege::System,
    );
    assert!(decision.eligible);
}

#[test]
fn rule_context_prefers_package_id_and_defaults_to_user() {
    let profile = Profile {
        apps: vec![
            rule(
                "App",
                "winget",
                "Vendor.Other",
                false,
                Some(ExecutionContext::System),
            ),
            rule(
                "Different",
                "winget",
                "Vendor.App",
                false,
                Some(ExecutionContext::Elevated),
            ),
        ],
        ..Profile::default()
    };
    let target = update("winget", "Vendor.App", "App");
    assert_eq!(
        profile.execution_context_for_update(&target),
        ExecutionContext::Elevated
    );
    let other = update("winget", "Vendor.Other", "App");
    assert_eq!(
        profile.execution_context_for_update(&other),
        ExecutionContext::System
    );
    let unmatched = update("winget", "Vendor.None", "None");
    assert_eq!(
        profile.execution_context_for_update(&unmatched),
        ExecutionContext::User
    );
    assert_eq!(
        ExecutionContext::parse("SYSTEM"),
        Some(ExecutionContext::System)
    );
    assert_eq!(ExecutionContext::parse("unknown"), None);
}

#[test]
fn ensure_execution_context_rejects_unsupported_provider_and_allows_user_default() {
    let github_update = update("github", "org/app", "App");
    assert_eq!(
        super::ensure_execution_context(&Profile::default(), &github_update)
            .expect("user default is always allowed"),
        ExecutionContext::User
    );
    let profile = Profile {
        apps: vec![rule(
            "App",
            "github",
            "org/app",
            true,
            Some(ExecutionContext::Elevated),
        )],
        ..Profile::default()
    };
    let error = super::ensure_execution_context(&profile, &github_update)
        .expect_err("github does not support elevated context");
    assert!(error.to_string().contains("not supported"));
}

#[test]
fn provider_support_and_windows_privilege_parsing_are_conservative() {
    assert!(provider_supports_context("github", ExecutionContext::User));
    assert!(!provider_supports_context(
        "github",
        ExecutionContext::Elevated
    ));
    assert!(provider_supports_context(
        "winget",
        ExecutionContext::Elevated
    ));
    assert!(provider_supports_context(
        "windows-update",
        ExecutionContext::System
    ));
    assert!(!provider_supports_context("brew", ExecutionContext::System));
    assert!(context_available(ExecutionContext::User, Privilege::User));
    assert!(!context_available(
        ExecutionContext::Elevated,
        Privilege::User
    ));
    assert!(context_available(
        ExecutionContext::Elevated,
        Privilege::System
    ));
    assert!(context_available(
        ExecutionContext::System,
        Privilege::System
    ));

    let medium = "Group Name  Type  SID  Attributes\n\
        BUILTIN\\Administrators  Alias  S-1-5-32-544  Group used for deny only\n\
        Mandatory Label\\Medium Mandatory Level  Label  S-1-16-8192";
    assert_eq!(
        super::parse_windows_privilege(medium, Some("user")),
        Privilege::User
    );
    let high = "Mandatory Label\\High Mandatory Level  Label  S-1-16-12288";
    assert_eq!(
        super::parse_windows_privilege(high, Some("user")),
        Privilege::Elevated
    );
    assert_eq!(
        super::parse_windows_privilege("", Some("SYSTEM")),
        Privilege::System
    );
    assert_eq!(
        super::parse_windows_privilege("Group  S-1-5-18", Some("Admin")),
        Privilege::System
    );
}

#[test]
fn aur_updates_are_never_eligible_unattended_even_when_allowlisted() {
    let profile = Profile {
        apps: vec![rule("yay", "aur", "yay", true, None)],
        ..Profile::default()
    };
    let lists = lists(&["*"], &[]);
    let aur = update("aur", "yay", "yay");
    let decision = evaluate_update(&profile, &lists, &aur, None, 0, Privilege::System);
    assert!(!decision.eligible);
    assert_eq!(decision.reason, "interactive-only");
    assert!(!decision.context_supported);
    assert!(!provider_supports_context("aur", ExecutionContext::User));
    assert!(!provider_supports_context(
        "aur",
        ExecutionContext::Elevated
    ));
    assert!(!provider_supports_context("aur", ExecutionContext::System));
}
