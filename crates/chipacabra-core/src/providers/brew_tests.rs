use super::{
    Kind, OutdatedItem, build_updates, compact, custom_taps_from, failure_detail, is_official_tap,
    parse_outdated, parse_taps, synthesized, upgrade_args,
};
use crate::model::{EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions};

const SAMPLE: &str = r#"{
    "formulae": [
        {
            "name": "git",
            "installed_versions": ["2.44.0"],
            "current_version": "2.45.0",
            "pinned": false,
            "pinned_version": null
        },
        {
            "name": "pinned-tool",
            "installed_versions": ["1.0"],
            "current_version": "1.1",
            "pinned": true,
            "pinned_version": "1.0"
        }
    ],
    "casks": [
        {
            "name": "google-chrome",
            "installed_versions": ["124.0.6367.60"],
            "current_version": "125.0.6422.60",
            "pinned": false,
            "pinned_version": null
        },
        {
            "name": "firefox",
            "installed_versions": ["126.0"],
            "current_version": "127.0",
            "pinned": true,
            "pinned_version": "126.0"
        }
    ]
}"#;

fn app(name: &str, version: &str) -> InstalledApp {
    InstalledApp {
        entry_id: EntryId::new(format!("macos-app:/applications/{name}.app")),
        name: name.to_owned(),
        publisher: None,
        version: Some(crate::version::AppVersion::parse(version)),
        reported_versions: ReportedVersions::default(),
        source: InstallSource::MacApplication,
        install: InstallInfo::default(),
        uninstall: None,

        meta: crate::model::AppMeta::default(),
    }
}

#[test]
fn parses_outdated_document() {
    let outdated = parse_outdated(SAMPLE).expect("sample parses");
    assert_eq!(outdated.formulae.len(), 2);
    assert_eq!(outdated.casks.len(), 2);
    assert_eq!(outdated.casks[0].current_version, "125.0.6422.60");
    assert!(outdated.formulae[1].pinned);
    assert!(parse_outdated("not json").is_err());
}

#[test]
fn matches_casks_to_scanned_apps_and_skips_pinned() {
    let apps = [app("Google Chrome", "124.0.6367.60")];
    let updates = build_updates(parse_outdated(SAMPLE).expect("sample parses"), &apps);
    assert_eq!(
        updates
            .iter()
            .map(|update| (update.package.as_str(), update.source.as_deref()))
            .collect::<Vec<_>>(),
        [("google-chrome", Some("cask")), ("git", Some("formula")),]
    );
    let chrome = &updates[0];
    assert_eq!(chrome.app.entry_id.as_str(), apps[0].entry_id.as_str());
    assert_eq!(chrome.app.name, "Google Chrome");
    assert_eq!(chrome.available, "125.0.6422.60");
    let git = &updates[1];
    assert_eq!(git.app.entry_id.as_str(), "brew:formula:git");
    assert_eq!(
        git.app.version.as_ref().map(ToString::to_string),
        Some("2.44.0".to_owned())
    );
}

#[test]
fn compact_matching_ignores_case_and_spacing() {
    assert_eq!(compact("Google Chrome"), compact("google-chrome"));
    assert_eq!(compact("Visual Studio Code"), compact("visual-studio-code"));
    assert_ne!(compact("Firefox"), compact("Firefox Developer Edition"));
}

#[test]
fn keeps_stdout_conflict_details_when_stderr_has_the_error() {
    let detail = failure_detail(
        b"Possible conflicting files are:\n/opt/homebrew/lib/ruby/gems/4.0.0/plugins/rdoc_plugin.rb\n",
        b"Warning: tap is not trusted\nError: Homebrew could not link ruby into /opt/homebrew.\n",
    );
    assert!(detail.contains("Error: Homebrew could not link ruby"));
    assert!(detail.contains("Possible conflicting files are:"));
    assert!(detail.contains("plugins/rdoc_plugin.rb"));
    assert_eq!(failure_detail(b"only stdout", b""), "only stdout");
    assert_eq!(failure_detail(b"", b"only stderr"), "only stderr");
}

#[test]
fn builds_cask_and_formula_upgrade_arguments() {
    assert_eq!(
        upgrade_args("google-chrome", Some("cask")).expect("cask args"),
        ["upgrade", "--cask", "google-chrome"]
    );
    assert_eq!(
        upgrade_args("git", Some("formula")).expect("formula args"),
        ["upgrade", "git"]
    );
    assert_eq!(
        upgrade_args("git", None).expect("default args"),
        ["upgrade", "git"]
    );
    assert!(upgrade_args("x", Some("unknown")).is_err());
}

#[test]
fn detects_custom_taps_from_brew_tap_fixture() {
    let taps = parse_taps(
        "\
homebrew/core
homebrew/cask
owner/tools
owner/tools
second/tap
",
    );
    assert_eq!(
        taps,
        [
            "homebrew/cask",
            "homebrew/core",
            "owner/tools",
            "second/tap"
        ]
    );
    assert!(is_official_tap("homebrew/core"));
    assert!(!is_official_tap("owner/tools"));
    assert_eq!(
        custom_taps_from(&taps),
        ["owner/tools".to_owned(), "second/tap".to_owned()]
    );
    assert_eq!(parse_taps("  \n").len(), 0);
}

#[test]
fn synthesizes_missing_formula_entries() {
    let item = OutdatedItem {
        name: "vale".to_owned(),
        installed_versions: vec!["3.32.0".to_owned(), "3.33.1".to_owned()],
        current_version: "3.33.2".to_owned(),
        pinned: false,
    };
    let entry = synthesized(Kind::Formula, &item);
    assert_eq!(entry.name, "vale");
    assert_eq!(entry.entry_id.as_str(), "brew:formula:vale");
    assert_eq!(entry.source, InstallSource::PackageManager);
    assert_eq!(
        entry.version.as_ref().map(ToString::to_string),
        Some("3.33.1".to_owned())
    );
    assert_eq!(entry.reported_versions.installer.as_deref(), Some("3.33.1"));
}

#[test]
fn matches_formula_and_custom_tap_entries_preserving_provenance() {
    let mut formula_app = app("supabase", "2.0.0");
    formula_app.entry_id = EntryId::new("brew:formula:supabase");
    formula_app.source = InstallSource::PackageManager;
    formula_app.meta.formula = Some("supabase".to_owned());
    formula_app.meta.brew_tap = Some("supabase/tap".to_owned());
    formula_app.meta.install_date = Some("2026-06-15".to_owned());

    let mut cask_app = app("DockTerm", "1.0.0");
    cask_app.source = InstallSource::HomebrewCask;
    cask_app.meta.cask_token = Some("dockterm".to_owned());
    cask_app.meta.brew_tap = Some("munvard/dockterm".to_owned());

    let json = r#"{
        "formulae": [
            {
                "name": "supabase/tap/supabase",
                "installed_versions": ["2.0.0"],
                "current_version": "2.1.0",
                "pinned": false
            }
        ],
        "casks": [
            {
                "name": "munvard/dockterm/dockterm",
                "installed_versions": ["1.0.0"],
                "current_version": "1.1.0",
                "pinned": false
            }
        ]
    }"#;
    let updates = build_updates(
        parse_outdated(json).expect("json parses"),
        &[formula_app, cask_app],
    );
    assert_eq!(updates.len(), 2);
    assert_eq!(updates[0].app.name, "DockTerm");
    assert_eq!(
        updates[0].app.meta.brew_tap.as_deref(),
        Some("munvard/dockterm")
    );
    assert_eq!(updates[1].app.name, "supabase");
    assert_eq!(
        updates[1].app.meta.brew_tap.as_deref(),
        Some("supabase/tap")
    );
    assert_eq!(
        updates[1].app.meta.install_date.as_deref(),
        Some("2026-06-15")
    );
}
