use std::collections::BTreeSet;

use super::combine_report;
use crate::config::Profile;
use crate::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
    VersionSource,
};
use crate::ops::CheckReport;
use crate::version::AppVersion;

fn app(entry_id: &str, name: &str, version: &str, source: VersionSource) -> InstalledApp {
    InstalledApp {
        entry_id: EntryId::new(entry_id),
        name: name.to_owned(),
        publisher: None,
        version: Some(AppVersion::parse(version)),
        reported_versions: ReportedVersions::default(),
        source: InstallSource::MacApplication,
        install: InstallInfo::default(),
        uninstall: None,
        meta: AppMeta {
            version_source: Some(source),
            ..AppMeta::default()
        },
    }
}

fn update(app: &InstalledApp, provider: &str, available: &str) -> AppUpdate {
    AppUpdate {
        app: app.clone(),
        package: "example.package".to_owned(),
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

fn normalized(updates: Vec<AppUpdate>) -> Vec<(String, String)> {
    let mut report = CheckReport {
        updates,
        ..CheckReport::default()
    };
    combine_report(&Profile::default(), &BTreeSet::new(), &mut report);
    report
        .updates
        .into_iter()
        .map(|update| (update.provider, update.app.entry_id.to_string()))
        .collect()
}

#[test]
fn dedupes_one_physical_app_by_deterministic_provider_priority() {
    let app = app(
        "macos-app:/applications/example.app",
        "Example",
        "1.9",
        VersionSource::Bundle,
    );
    let sparkle = update(&app, "sparkle", "2.0");
    let appstore = update(&app, "appstore", "2.0");
    let github = update(&app, "github", "2.0");

    let first = normalized(vec![github.clone(), sparkle.clone(), appstore.clone()]);
    let reversed = normalized(vec![appstore, sparkle, github]);

    assert_eq!(
        first,
        vec![("appstore".to_owned(), app.entry_id.to_string())]
    );
    assert_eq!(first, reversed);

    let brew = update(&app, "brew", "2.0");
    let appstore = update(&app, "appstore", "2.0");
    let with_brew = normalized(vec![appstore, brew]);
    assert_eq!(with_brew[0].0, "brew");
}

#[test]
fn dedupes_non_adjacent_duplicate_entries_across_multiple_apps() {
    let first = app(
        "macos-app:/applications/alpha.app",
        "Alpha",
        "1.0",
        VersionSource::Bundle,
    );
    let second = app(
        "macos-app:/applications/beta.app",
        "Beta",
        "1.0",
        VersionSource::Bundle,
    );
    // After sorting by provider priority, `brew` entries for Alpha and Beta sit
    // before `sparkle` for Alpha; non-adjacent duplicate Alpha must still dedupe.
    let result = normalized(vec![
        update(&first, "sparkle", "2.0"),
        update(&second, "brew", "2.0"),
        update(&first, "brew", "2.0"),
    ]);
    assert_eq!(
        result,
        vec![
            ("brew".to_owned(), first.entry_id.to_string()),
            ("brew".to_owned(), second.entry_id.to_string()),
        ]
    );
}

#[test]
fn keeps_separate_physical_installs_with_different_entry_ids() {
    let first = app(
        "macos-app:/applications/example.app",
        "Example",
        "1.9",
        VersionSource::Bundle,
    );
    let second = app(
        "macos-app:/applications/example-old.app",
        "Example",
        "1.5",
        VersionSource::Bundle,
    );
    let updates = vec![
        update(&first, "sparkle", "2.0"),
        update(&second, "sparkle", "2.0"),
    ];
    let result = normalized(updates);
    assert_eq!(result.len(), 2);
}

#[test]
fn records_installed_and_offered_version_sources() {
    let app = app(
        "macos-app:/applications/example.app",
        "Example",
        "2.4.1",
        VersionSource::Bundle,
    );
    let evidence = update(&app, "sparkle", "2.5.0").version_evidence();
    assert_eq!(evidence.installed_version.as_deref(), Some("2.4.1"));
    assert_eq!(evidence.installed_source, Some(VersionSource::Bundle));
    assert_eq!(evidence.offered_version, "2.5.0");
    assert_eq!(evidence.offered_source, "appcast");

    for (provider, source) in [
        ("appstore", "app-store-lookup"),
        ("brew", "manager-json"),
        ("winget", "winget-list"),
        ("github", "github-release"),
    ] {
        assert_eq!(
            update(&app, provider, "3.0")
                .version_evidence()
                .offered_source,
            source
        );
    }
}

#[test]
fn version_edge_fixtures_cover_prefix_and_vendor_suffixes() {
    assert!(AppVersion::parse("1.9") < AppVersion::parse("v2.0"));
    assert_eq!(AppVersion::parse("v2.0"), AppVersion::parse("2.0"));
    // A vendor-suffixed installed version sorts before the bare offered
    // version, which is why winget rule checks prefer `winget list` evidence.
    assert!(AppVersion::parse("9.1-full_build") < AppVersion::parse("9.1"));
    assert_eq!(AppVersion::parse("9.1"), AppVersion::parse("9.1.0"));
}
