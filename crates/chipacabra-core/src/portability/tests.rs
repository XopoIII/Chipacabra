use std::path::PathBuf;

use super::{
    BrewfileEntry, EXPORT_SCHEMA, ExportDocument, ExportInput, ExportedProfile, Format,
    ImportContext, ImportPlan, PortableIdentifiers, WINGET_SCHEMA, WingetExportDocument,
    WingetPackage, WingetPackageRef, WingetSource, WingetSourceDetails, apply_import, empty_rule,
    export, format_brewfile, parse_brewfile, parse_export, parse_winget, plan_import,
    render_winget,
};
use crate::config::{AppRule, Profile};
use crate::model::{AppMeta, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions};
use crate::policy::Policy;
use crate::version::AppVersion;

fn app(name: &str, source: InstallSource, meta: AppMeta) -> InstalledApp {
    InstalledApp {
        entry_id: EntryId::new(format!("test:{name}")),
        name: name.to_owned(),
        publisher: Some("Example".to_owned()),
        version: Some(AppVersion::parse("1.2.3")),
        reported_versions: ReportedVersions::default(),
        source,
        install: InstallInfo {
            location: Some(PathBuf::from("/Users/secret/Applications")),
            ..InstallInfo::default()
        },
        uninstall: None,
        meta,
    }
}

fn sample_apps() -> Vec<InstalledApp> {
    vec![
        app(
            "Xcode",
            InstallSource::MacAppStore,
            AppMeta {
                adam_id: Some(497_799_835),
                ..AppMeta::default()
            },
        ),
        app(
            "Firefox",
            InstallSource::HomebrewCask,
            AppMeta {
                cask_token: Some("firefox".to_owned()),
                bundle_path: Some(PathBuf::from("/Applications/Firefox.app")),
                ..AppMeta::default()
            },
        ),
        app(
            "ripgrep",
            InstallSource::PackageManager,
            AppMeta {
                formula: Some("ripgrep".to_owned()),
                ..AppMeta::default()
            },
        ),
        app("7-Zip", InstallSource::WindowsRegistry, AppMeta::default()),
    ]
}

fn sample_profile() -> Profile {
    Profile {
        schema: crate::config::PROFILE_SCHEMA_VERSION,
        apps: vec![
            empty_rule("Zed", "github", "zed-industries/zed", None),
            empty_rule("7-Zip", "winget", "7zip.7zip", None),
        ],
        policy: Policy {
            auto_cooldown_days: Some(7),
            auto_major_upgrades: Some(false),
            major_only: None,
            security_advisories: None,
        },
        network: crate::network::NetworkConfig {
            github_api: Some("https://ghe.example/api/v3".to_owned()),
            ..crate::network::NetworkConfig::default()
        },
        timeouts: crate::timeouts::TimeoutConfig::default(),
    }
}

fn winget_packages() -> Vec<WingetPackage> {
    vec![WingetPackage {
        id: "7zip.7zip".to_owned(),
        name: "7-Zip".to_owned(),
        source: "winget".to_owned(),
    }]
}

fn rule(name: &str, provider: &str, id: &str) -> AppRule {
    empty_rule(name, provider, id, None)
}

fn plan_for(profile: &Profile, format: Format, text: &str) -> ImportPlan {
    let context = ImportContext {
        profile,
        apps: &[],
        winget_packages: &[],
    };
    plan_import(format, text, &context).expect("import plans")
}

#[test]
fn json_export_is_deterministic_sorted_and_omits_machine_local_data() {
    let profile = sample_profile();
    let apps = sample_apps();
    let winget = winget_packages();
    let taps = vec!["homebrew/core".to_owned()];
    let input = ExportInput {
        profile: &profile,
        apps: &apps,
        winget_packages: &winget,
        brew_taps: &taps,
    };
    let first = export(Format::Json, &input).expect("exports");
    let second = export(Format::Json, &input).expect("exports again");
    assert_eq!(first, second);
    assert!(!first.contains("ghe.example"));
    assert!(!first.contains("secret"));
    assert!(!first.contains("network"));

    let document: ExportDocument = serde_json::from_str(&first).expect("valid JSON");
    assert_eq!(document.schema, EXPORT_SCHEMA);
    let rule_names: Vec<&str> = document
        .profile
        .apps
        .iter()
        .map(|rule| rule.name.as_str())
        .collect();
    assert_eq!(rule_names, ["7-Zip", "Zed"]);
    let installed_names: Vec<&str> = document
        .installed
        .iter()
        .map(|app| app.name.as_str())
        .collect();
    assert_eq!(installed_names, ["7-Zip", "Firefox", "ripgrep", "Xcode"]);
    let seven_zip = document
        .installed
        .iter()
        .find(|app| app.name == "7-Zip")
        .expect("7-Zip exported");
    assert_eq!(seven_zip.identifiers.winget.as_deref(), Some("7zip.7zip"));
    let firefox = document
        .installed
        .iter()
        .find(|app| app.name == "Firefox")
        .expect("Firefox exported");
    assert_eq!(firefox.identifiers.cask.as_deref(), Some("firefox"));
    assert_eq!(firefox.source, "cask");
    assert_eq!(document.profile.policy.auto_cooldown_days, Some(7));
}

#[test]
fn json_round_trip_restores_rules_and_policy_without_overwriting_locals() {
    let exported = Profile {
        apps: vec![
            empty_rule("Alpha", "github", "org/alpha", None),
            empty_rule("Beta", "brew", "beta-cask", Some("cask")),
        ],
        policy: Policy {
            auto_cooldown_days: Some(7),
            auto_major_upgrades: Some(false),
            major_only: None,
            security_advisories: None,
        },
        ..Profile::default()
    };
    let apps = Vec::new();
    let winget = Vec::new();
    let text = export(
        Format::Json,
        &ExportInput {
            profile: &exported,
            apps: &apps,
            winget_packages: &winget,
            brew_taps: &[],
        },
    )
    .expect("exports");
    let document = parse_export(&text).expect("parses export");

    let empty = Profile::default();
    let context = ImportContext {
        profile: &empty,
        apps: &[],
        winget_packages: &[],
    };
    let plan = plan_import(Format::Json, &text, &context).expect("plans");
    assert!(plan.has_changes());
    assert_eq!(plan.additions.len(), 2);
    assert_eq!(plan.unchanged.len(), 0);
    assert_eq!(plan.conflicts.len(), 0);
    let mut imported = Profile::default();
    apply_import(&mut imported, &plan);
    let parsed: Profile =
        toml::from_str(&toml::to_string_pretty(&imported).expect("serializes imported profile"))
            .expect("re-parses");
    assert_eq!(parsed.apps, document.profile.apps);
    assert_eq!(parsed.policy, exported.policy);

    let second = plan_import(
        Format::Json,
        &text,
        &ImportContext {
            profile: &imported,
            apps: &[],
            winget_packages: &[],
        },
    )
    .expect("plans again");
    assert!(!second.has_changes());
    assert_eq!(second.unchanged.len(), 2);

    let mut local = Profile {
        apps: vec![rule("Alpha", "github", "local/alpha")],
        ..Profile::default()
    };
    local.policy.auto_cooldown_days = Some(3);
    let local_plan = plan_import(
        Format::Json,
        &text,
        &ImportContext {
            profile: &local,
            apps: &[],
            winget_packages: &[],
        },
    )
    .expect("plans conflicts");
    assert_eq!(local_plan.additions.len(), 1);
    assert_eq!(local_plan.conflicts.len(), 1);
    assert!(local_plan.skipped.iter().any(|skip| {
        skip.entry == "policy.auto_cooldown_days" && skip.reason.contains("profile already sets 3")
    }));
    apply_import(&mut local, &local_plan);
    assert_eq!(local.apps[0].id, "local/alpha");
    assert_eq!(local.policy.auto_cooldown_days, Some(3));
    assert_eq!(local.policy.auto_major_upgrades, Some(false));
}

#[test]
fn json_import_rejects_unknown_schema_and_validates_rules() {
    let error = parse_export(r#"{"schema":"other.v1","profile":{},"installed":[]}"#)
        .expect_err("unknown schema fails");
    assert!(error.to_string().contains("unsupported export schema"));

    let document = ExportDocument {
        schema: EXPORT_SCHEMA.to_owned(),
        profile: ExportedProfile {
            apps: vec![
                rule("Good", "winget", "Vendor.Good"),
                rule("Bad Provider", "bogus", "Vendor.Bad"),
                rule("Bad Id", "winget", "has space"),
                rule("Dup", "winget", "Vendor.One"),
                rule("Dup", "winget", "Vendor.Two"),
                rule("Dup", "winget", "Vendor.One"),
            ],
            policy: Policy::default(),
        },
        installed: Vec::new(),
    };
    let text = serde_json::to_string(&document).expect("serializes");
    let plan = plan_for(&Profile::default(), Format::Json, &text);
    assert_eq!(plan.additions.len(), 2);
    assert_eq!(plan.skipped.len(), 3);
    assert!(
        plan.skipped
            .iter()
            .any(|skip| skip.entry.contains("Bad Provider"))
    );
    assert!(
        plan.skipped
            .iter()
            .any(|skip| skip.entry.contains("Bad Id"))
    );
    assert!(
        plan.skipped
            .iter()
            .any(|skip| skip.reason.contains("duplicate"))
    );
}

#[test]
fn brewfile_round_trips_directives_comments_options_and_escapes() {
    let entries = vec![
        BrewfileEntry::Cask("firefox".to_owned()),
        BrewfileEntry::Tap("b/tap".to_owned()),
        BrewfileEntry::Brew("ripgrep".to_owned()),
        BrewfileEntry::Mas {
            name: "Xcode".to_owned(),
            id: 497_799_835,
        },
        BrewfileEntry::Tap("a/tap".to_owned()),
        BrewfileEntry::Cask("firefox".to_owned()),
    ];
    let rendered = format_brewfile(&entries);
    assert_eq!(
        rendered,
        "tap \"a/tap\"\ntap \"b/tap\"\nbrew \"ripgrep\"\ncask \"firefox\"\nmas \"Xcode\", id: 497799835"
    );
    let parsed = parse_brewfile(&rendered).expect("parses");
    let expected = vec![
        BrewfileEntry::Tap("a/tap".to_owned()),
        BrewfileEntry::Tap("b/tap".to_owned()),
        BrewfileEntry::Brew("ripgrep".to_owned()),
        BrewfileEntry::Cask("firefox".to_owned()),
        BrewfileEntry::Mas {
            name: "Xcode".to_owned(),
            id: 497_799_835,
        },
    ];
    assert_eq!(parsed, expected);

    let tricky = BrewfileEntry::Cask("weird \"name\" \\x".to_owned());
    let text = format_brewfile(std::slice::from_ref(&tricky));
    assert_eq!(parse_brewfile(&text).expect("parses escapes"), vec![tricky]);

    let text = "\n# comment\nbrew \"foo\", args: [\"x\"]\nmas \"App\", id: 42, force: true\n";
    assert_eq!(parse_brewfile(text).expect("parses options").len(), 2);

    let error = parse_brewfile("brew \"foo\"\nnot-a-directive \"x\"\n").expect_err("bad directive");
    assert!(error.to_string().contains("line 2"));
    let error = parse_brewfile("mas \"App\"\n").expect_err("missing id");
    assert!(error.to_string().contains("line 1"));
    let error = parse_brewfile("cask \"unterminated\n").expect_err("bad quotes");
    assert!(error.to_string().contains("line 1"));
}

#[test]
fn brewfile_export_uses_installed_metadata_and_profile_rules() {
    let profile = Profile {
        apps: vec![
            empty_rule("beta", "brew", "beta", Some("formula")),
            empty_rule("alpha", "brew", "alpha", Some("cask")),
            empty_rule("Old App", "appstore", "12345", None),
        ],
        ..Profile::default()
    };
    let apps = sample_apps();
    let taps = vec!["z/tap".to_owned(), "a/tap".to_owned(), "a/tap".to_owned()];
    let text = export(
        Format::Brewfile,
        &ExportInput {
            profile: &profile,
            apps: &apps,
            winget_packages: &[],
            brew_taps: &taps,
        },
    )
    .expect("exports");
    let entries = parse_brewfile(&text).expect("parses");
    assert_eq!(
        entries,
        vec![
            BrewfileEntry::Tap("a/tap".to_owned()),
            BrewfileEntry::Tap("z/tap".to_owned()),
            BrewfileEntry::Brew("beta".to_owned()),
            BrewfileEntry::Brew("ripgrep".to_owned()),
            BrewfileEntry::Cask("alpha".to_owned()),
            BrewfileEntry::Cask("firefox".to_owned()),
            BrewfileEntry::Mas {
                name: "Old App".to_owned(),
                id: 12_345,
            },
            BrewfileEntry::Mas {
                name: "Xcode".to_owned(),
                id: 497_799_835,
            },
        ]
    );
}

#[test]
fn brewfile_import_maps_rules_notes_taps_and_keeps_local_conflicts() {
    let text = "\
# exported installs
tap \"owner/repo\"
brew \"ripgrep\"
cask \"firefox\"
mas \"Xcode\", id: 497799835
";
    let empty = Profile::default();
    let plan = plan_for(&empty, Format::Brewfile, text);
    assert_eq!(plan.additions.len(), 3);
    assert_eq!(plan.notes.len(), 1);
    assert!(plan.notes[0].contains("tap owner/repo"));
    let cask = plan
        .additions
        .iter()
        .find(|rule| rule.id == "firefox")
        .expect("cask rule");
    assert_eq!(cask.provider, "brew");
    assert_eq!(cask.source.as_deref(), Some("cask"));
    let formula = plan
        .additions
        .iter()
        .find(|rule| rule.id == "ripgrep")
        .expect("formula rule");
    assert_eq!(formula.source.as_deref(), Some("formula"));
    let mas = plan
        .additions
        .iter()
        .find(|rule| rule.provider == "appstore")
        .expect("mas rule");
    assert_eq!(mas.id, "497799835");
    assert_eq!(mas.name, "Xcode");

    let mut profile = Profile::default();
    apply_import(&mut profile, &plan);
    let exported = export(
        Format::Brewfile,
        &ExportInput {
            profile: &profile,
            apps: &[],
            winget_packages: &[],
            brew_taps: &[],
        },
    )
    .expect("exports back");
    assert_eq!(
        exported,
        "brew \"ripgrep\"\ncask \"firefox\"\nmas \"Xcode\", id: 497799835"
    );

    let mut local = Profile::default();
    local.upsert(empty_rule("firefox", "brew", "firefox", Some("formula")));
    let plan = plan_for(&local, Format::Brewfile, text);
    assert_eq!(plan.additions.len(), 2);
    assert_eq!(plan.conflicts.len(), 1);
    assert!(plan.conflicts[0].reason.contains("kept local"));
}

mod extra;
