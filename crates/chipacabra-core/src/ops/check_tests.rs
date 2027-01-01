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
fn demotes_downgrade_offers_and_keeps_real_updates() {
    let app = app(
        "macos-app:/applications/stremio.app",
        "Stremio",
        "5.1.33",
        VersionSource::Bundle,
    );
    let mut report = CheckReport {
        updates: vec![
            update(&app, "brew", "5.1.26"),
            update(&app, "github", "5.2.0"),
        ],
        ..CheckReport::default()
    };
    let newer = combine_report(&Profile::default(), &BTreeSet::new(), &mut report);
    assert_eq!(newer.len(), 1);
    assert_eq!(newer[0].available, "5.1.26");
    assert_eq!(report.updates.len(), 1);
    assert_eq!(report.updates[0].provider, "github");

    // Devel offers and system updates may legitimately carry lower versions.
    let mut devel = update(&app, "aur", "5.1.26");
    devel.devel = true;
    let mut system_app = app.clone();
    system_app.entry_id = EntryId::new("system:update");
    let system = update(&system_app, "windows-update", "5.1.26");
    let mut report = CheckReport {
        updates: vec![devel, system],
        ..CheckReport::default()
    };
    let newer = combine_report(&Profile::default(), &BTreeSet::new(), &mut report);
    assert!(newer.is_empty());
    assert_eq!(report.updates.len(), 2);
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
fn version_edge_fixtures_cover_prefix_vendor_and_build_dates() {
    assert!(AppVersion::parse("1.9") < AppVersion::parse("v2.0"));
    assert_eq!(AppVersion::parse("v2.0"), AppVersion::parse("2.0"));
    // A vendor-suffixed installed version sorts before the bare offered
    // version, which is why winget rule checks prefer `winget list` evidence.
    assert!(AppVersion::parse("9.1-full_build") < AppVersion::parse("9.1"));
    assert_eq!(AppVersion::parse("9.1"), AppVersion::parse("9.1.0"));
    // Debian-style vendor revisions and distro build metadata.
    assert!(AppVersion::parse("1.2.3-1ubuntu1") < AppVersion::parse("1.2.3-2"));
    assert_eq!(
        AppVersion::parse("1.2.3+deb12u1"),
        AppVersion::parse("1.2.3")
    );
    assert!(AppVersion::parse("2024.05.12") < AppVersion::parse("2024.05.13"));
}

#[test]
fn major_only_filter_withholds_non_major_and_keeps_major_updates() {
    let minor = app(
        "macos-app:/applications/minor.app",
        "Minor",
        "1.9",
        VersionSource::Bundle,
    );
    let major = app(
        "macos-app:/applications/major.app",
        "Major",
        "1.0",
        VersionSource::Bundle,
    );
    let mut profile = Profile::default();
    profile.policy.major_only = Some(true);
    let mut report = CheckReport {
        updates: vec![
            update(&minor, "sparkle", "1.9.5"),
            update(&major, "sparkle", "2.0"),
        ],
        ..CheckReport::default()
    };
    combine_report(&profile, &BTreeSet::new(), &mut report);
    assert_eq!(report.updates.len(), 1);
    assert_eq!(report.updates[0].app.name, "Major");
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].app.name, "Minor");
}

#[test]
fn multiple_installed_versions_pick_the_newest_offer_deterministically() {
    let app = app(
        "macos-app:/applications/example.app",
        "Example",
        "1.0",
        VersionSource::Bundle,
    );
    let mut first = update(&app, "sparkle", "1.5");
    let mut second = update(&app, "sparkle", "2.0");
    first.package = "example.package".to_owned();
    second.package = "example.package".to_owned();
    let forward = normalized(vec![first.clone(), second.clone()]);
    let reverse = normalized(vec![second, first]);
    assert_eq!(forward, reverse);
    assert_eq!(forward.len(), 1);
    // Both inputs retain the higher offered version.
    let mut report = CheckReport {
        updates: vec![
            update(&app, "sparkle", "1.5"),
            update(&app, "sparkle", "2.0"),
        ],
        ..CheckReport::default()
    };
    combine_report(&Profile::default(), &BTreeSet::new(), &mut report);
    assert_eq!(report.updates[0].available, "2.0");
}

struct SlowProvider {
    manager: &'static str,
    tag: &'static str,
    delay_ms: u64,
    state: std::sync::Arc<ProviderConcurrency>,
}

#[derive(Default)]
struct ProviderConcurrency {
    active: std::sync::atomic::AtomicUsize,
    peak: std::sync::atomic::AtomicUsize,
}

impl crate::providers::Provider for SlowProvider {
    fn id(&self) -> &'static str {
        self.manager
    }

    fn check(&self, _apps: &[InstalledApp]) -> crate::providers::ProviderCheck {
        use std::sync::atomic::Ordering;
        let current = self.state.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.state.peak.fetch_max(current, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
        self.state.active.fetch_sub(1, Ordering::SeqCst);
        let app = app(self.tag, self.tag, "1.0", VersionSource::Bundle);
        let mut item = update(&app, self.manager, "2.0");
        item.package = self.tag.to_owned();
        crate::providers::ProviderCheck {
            updates: vec![item],
            ..crate::providers::ProviderCheck::default()
        }
    }
}

#[test]
fn parallel_check_stage_runner_preserves_order_and_bounds_parallelism() {
    let state = std::sync::Arc::new(ProviderConcurrency::default());
    let first = SlowProvider {
        manager: "order-a",
        tag: "first",
        delay_ms: 90,
        state: std::sync::Arc::clone(&state),
    };
    let second = SlowProvider {
        manager: "order-b",
        tag: "second",
        delay_ms: 10,
        state: std::sync::Arc::clone(&state),
    };
    let third = SlowProvider {
        manager: "order-c",
        tag: "third",
        delay_ms: 50,
        state: std::sync::Arc::clone(&state),
    };
    let tasks = [
        crate::ops::StageTask {
            label: "first stage",
            provider: &first,
        },
        crate::ops::StageTask {
            label: "second stage",
            provider: &second,
        },
        crate::ops::StageTask {
            label: "third stage",
            provider: &third,
        },
    ];
    let mut labels = Vec::new();
    let mut progress = |label: &str, percent: u8| labels.push((label.to_owned(), percent));
    let mut runner = crate::ops::StageRunner {
        progress: &mut progress,
        step: 0,
        provider_count: 3,
    };
    let mut report = CheckReport::default();
    runner.check_parallel(&tasks, &[], &mut report);
    assert_eq!(
        report
            .updates
            .iter()
            .map(|item| item.package.as_str())
            .collect::<Vec<_>>(),
        vec!["first", "second", "third"]
    );
    assert_eq!(
        labels
            .iter()
            .map(|(label, _)| label.as_str())
            .collect::<Vec<_>>(),
        vec!["first stage", "second stage", "third stage"]
    );
    assert!(state.peak.load(std::sync::atomic::Ordering::SeqCst) >= 2);
    assert!(
        state.peak.load(std::sync::atomic::Ordering::SeqCst)
            <= crate::providers::parallel::MAX_WORKERS
    );
}

#[test]
fn parallel_check_stage_runner_serializes_shared_managers() {
    let state = std::sync::Arc::new(ProviderConcurrency::default());
    let first = SlowProvider {
        manager: "winget",
        tag: "one",
        delay_ms: 80,
        state: std::sync::Arc::clone(&state),
    };
    let second = SlowProvider {
        manager: "msstore",
        tag: "two",
        delay_ms: 80,
        state: std::sync::Arc::clone(&state),
    };
    let tasks = [
        crate::ops::StageTask {
            label: "one",
            provider: &first,
        },
        crate::ops::StageTask {
            label: "two",
            provider: &second,
        },
    ];
    let mut progress = |_: &str, _: u8| {};
    let mut runner = crate::ops::StageRunner {
        progress: &mut progress,
        step: 0,
        provider_count: 2,
    };
    let started = std::time::Instant::now();
    let mut report = CheckReport::default();
    runner.check_parallel(&tasks, &[], &mut report);
    assert_eq!(report.updates.len(), 2);
    assert_eq!(state.peak.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(started.elapsed() >= std::time::Duration::from_millis(140));
}
