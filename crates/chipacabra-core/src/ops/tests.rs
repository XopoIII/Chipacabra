use super::CheckReport;
use super::collect;
use super::learn_github;
use super::split_inventory;
use super::split_skipped;
use super::unmanaged_apps;
use super::unmanaged_apps_with_updates;
use super::up_to_date_apps;
use crate::config::{AppRule, Profile};
use crate::model::{
    AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
};
use crate::providers::{Provider, ProviderCheck, ProviderError};

struct Partial;

impl Provider for Partial {
    fn id(&self) -> &'static str {
        "partial"
    }

    fn check(&self, _apps: &[InstalledApp]) -> ProviderCheck {
        ProviderCheck {
            updates: vec![AppUpdate {
                app: InstalledApp {
                    entry_id: EntryId::new("test"),
                    name: "Test".to_owned(),
                    publisher: None,
                    version: None,
                    reported_versions: ReportedVersions::default(),
                    source: InstallSource::PackageManager,
                    install: InstallInfo::default(),
                    uninstall: None,

                    meta: crate::model::AppMeta::default(),
                },
                package: "test".to_owned(),
                available: "2.0".to_owned(),
                provider: "partial".to_owned(),
                source: None,
                current_released: None,
                available_released: None,
                release_notes: None,
                release_url: None,
                scope: crate::model::Scope::Host,
                devel: false,
            }],
            errors: vec![ProviderError::Unavailable("one rule failed".to_owned())],
            leftovers: Vec::new(),
            hints: std::collections::BTreeMap::new(),
        }
    }
}

#[test]
fn keeps_updates_when_a_provider_reports_partial_errors() {
    let mut report = CheckReport::default();
    collect(&Partial, &[], &mut report);
    assert_eq!(report.updates.len(), 1);
    assert_eq!(report.errors.len(), 1);
}

#[test]
fn separates_skipped_updates_from_active_ones() {
    let skipped_update = Partial.check(&[]).updates.remove(0);
    let active_update = AppUpdate {
        available: "3.0".to_owned(),
        ..skipped_update.clone()
    };
    let mut profile = Profile::default();
    profile.skip_update(&skipped_update);
    let (skipped, active) = split_skipped(&profile, vec![skipped_update, active_update]);
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].available, "2.0");
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].available, "3.0");
}

#[test]
fn separates_orphans_from_live_inventory() {
    let live = InstalledApp {
        entry_id: EntryId::new("live"),
        name: "Krita".to_owned(),
        publisher: None,
        version: None,
        reported_versions: ReportedVersions::default(),
        source: InstallSource::WindowsRegistry,
        install: InstallInfo::default(),
        uninstall: None,
        meta: crate::model::AppMeta::default(),
    };
    let mut orphan = live.clone();
    orphan.entry_id = EntryId::new("orphan");
    orphan.name = "Gone App".to_owned();
    orphan.meta.orphaned = true;
    let mut stale_duplicate = orphan.clone();
    stale_duplicate.entry_id = EntryId::new("stale");
    stale_duplicate.name = "Krita".to_owned();
    let (apps, blocked) = split_inventory(vec![live, orphan, stale_duplicate]);
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].entry_id, EntryId::new("live"));
    assert!(blocked.contains("gone app"));
    assert!(!blocked.contains("krita"));
}

fn scanned(source: InstallSource, name: &str) -> InstalledApp {
    InstalledApp {
        entry_id: EntryId::new(format!("id:{name}")),
        name: name.to_owned(),
        publisher: None,
        version: Some(crate::version::AppVersion::parse("1.0")),
        reported_versions: ReportedVersions::default(),
        source,
        install: InstallInfo::default(),
        uninstall: None,
        meta: crate::model::AppMeta::default(),
    }
}

#[test]
fn up_to_date_records_offered_version_when_installed_is_newer() {
    let mut app = scanned(InstallSource::PackageManager, "Stremio");
    app.version = Some(crate::version::AppVersion::parse("5.1.33"));
    let downgrade = AppUpdate {
        app: app.clone(),
        package: "stremio".to_owned(),
        available: "5.1.26".to_owned(),
        provider: "brew".to_owned(),
        source: Some("cask".to_owned()),
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: crate::model::Scope::Host,
        devel: false,
    };
    let up_to_date = up_to_date_apps(
        &Profile::default(),
        std::slice::from_ref(&app),
        &[],
        &[],
        std::slice::from_ref(&downgrade),
        &[],
    );
    assert_eq!(up_to_date.len(), 1);
    assert_eq!(up_to_date[0].newer_than_source.as_deref(), Some("5.1.26"));
}

#[test]
fn rejects_installing_an_offer_that_downgrades_the_installed_version() {
    let mut app = scanned(InstallSource::PackageManager, "Stremio");
    app.version = Some(crate::version::AppVersion::parse("5.1.33"));
    let downgrade = AppUpdate {
        app,
        package: "stremio".to_owned(),
        available: "5.1.26".to_owned(),
        provider: "brew".to_owned(),
        source: Some("cask".to_owned()),
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: crate::model::Scope::Host,
        devel: false,
    };
    let error = super::install(&Profile::default(), &downgrade)
        .expect_err("downgrade must be refused before invoking a provider");
    assert!(matches!(
        error,
        ProviderError::Downgrade {
            installed,
            offered
        } if installed == "5.1.33" && offered == "5.1.26"
    ));
}

#[test]
fn lists_managed_apps_without_updates_as_up_to_date() {
    let profile = Profile {
        schema: crate::config::PROFILE_SCHEMA_VERSION,
        apps: vec![AppRule {
            name: "Tracked".to_owned(),
            provider: "github".to_owned(),
            id: "owner/repo".to_owned(),
            source: None,
            context: None,
            tag_prefix: None,
            pin: None,
            asset: None,
            silent_args: None,
            sha256: None,
            skip: Vec::new(),
            skip_until: std::collections::BTreeMap::new(),
            major_only: None,
            auto: false,
            assets: std::collections::BTreeMap::new(),
            distro: None,
        }],
        policy: crate::policy::Policy::default(),
        network: crate::network::NetworkConfig::default(),
        timeouts: crate::timeouts::TimeoutConfig::default(),
    };
    let tracked = scanned(InstallSource::WindowsRegistry, "Tracked");
    let loose = scanned(InstallSource::WindowsRegistry, "Loose");
    let up_to_date = up_to_date_apps(
        &profile,
        &[loose.clone(), tracked],
        &[],
        &[],
        &[],
        std::slice::from_ref(&loose),
    );
    assert_eq!(up_to_date.len(), 1);
    assert_eq!(up_to_date[0].app.name, "Tracked");
    assert_eq!(up_to_date[0].provider, "github");
    assert_eq!(up_to_date[0].source.as_deref(), Some("owner/repo"));
}

#[test]
fn reports_only_apps_no_provider_or_rule_covers() {
    let profile = Profile {
        schema: crate::config::PROFILE_SCHEMA_VERSION,
        apps: vec![AppRule {
            name: "Tracked".to_owned(),
            provider: "github".to_owned(),
            id: "owner/repo".to_owned(),
            source: None,
            context: None,
            tag_prefix: None,
            pin: None,
            asset: None,
            silent_args: None,
            sha256: None,
            skip: Vec::new(),
            skip_until: std::collections::BTreeMap::new(),
            major_only: None,
            auto: false,
            assets: std::collections::BTreeMap::new(),
            distro: None,
        }],
        policy: crate::policy::Policy::default(),
        network: crate::network::NetworkConfig::default(),
        timeouts: crate::timeouts::TimeoutConfig::default(),
    };
    let apps = vec![
        scanned(InstallSource::WindowsRegistry, "Tracked"),
        scanned(InstallSource::WindowsRegistry, "Loose App"),
    ];
    let unmanaged = unmanaged_apps(&profile, &apps);
    assert_eq!(unmanaged.len(), 1);
    assert_eq!(unmanaged[0].name, "Loose App");
}

#[cfg(windows)]
#[test]
fn treats_self_managed_windows_components_as_covered() {
    let mut office = scanned(InstallSource::WindowsRegistry, "Microsoft Office");
    office.publisher = Some("Microsoft Corporation".to_owned());
    let loose = scanned(InstallSource::WindowsRegistry, "Loose App");
    let profile = Profile::default();
    let unmanaged = unmanaged_apps(&profile, &[office.clone(), loose.clone()]);
    assert_eq!(unmanaged.len(), 1);
    assert_eq!(unmanaged[0].name, "Loose App");
    let up_to_date = up_to_date_apps(
        &profile,
        &[office, loose.clone()],
        &[],
        &[],
        &[],
        std::slice::from_ref(&loose),
    );
    assert_eq!(up_to_date.len(), 1);
    assert_eq!(up_to_date[0].app.name, "Microsoft Office");
    assert_eq!(up_to_date[0].provider, "office");
}

#[test]
fn excludes_apps_already_offered_or_skipped_from_unmanaged() {
    let profile = Profile::default();
    let update = Partial.check(&[]).updates.remove(0);
    let apps = vec![update.app.clone()];
    assert!(unmanaged_apps_with_updates(&profile, &apps, &[update], &[]).is_empty());

    let skipped = Partial.check(&[]).updates.remove(0);
    assert!(unmanaged_apps_with_updates(&profile, &apps, &[], &[skipped]).is_empty());
}

#[test]
fn learn_with_explicit_repo_preserves_other_fields() {
    let mut profile = Profile {
        schema: crate::config::PROFILE_SCHEMA_VERSION,
        apps: vec![AppRule {
            name: "Krita".to_owned(),
            provider: "github".to_owned(),
            id: "old/repo".to_owned(),
            source: None,
            context: None,
            tag_prefix: None,
            pin: Some("1.0".to_owned()),
            asset: Some("-setup.exe".to_owned()),
            silent_args: Some("/S".to_owned()),
            sha256: Some("abc".to_owned()),
            skip: vec!["2.0".to_owned()],
            skip_until: std::collections::BTreeMap::new(),
            major_only: None,
            auto: false,
            assets: std::collections::BTreeMap::new(),
            distro: None,
        }],
        policy: crate::policy::Policy::default(),
        network: crate::network::NetworkConfig::default(),
        timeouts: crate::timeouts::TimeoutConfig::default(),
    };
    let result = learn_github(&mut profile, &[], "Krita", Some("KDE/krita"), None, None)
        .expect("explicit repo never searches");
    assert_eq!(result.repo, "KDE/krita");
    assert!(!result.matched);
    assert_eq!(profile.apps.len(), 1);
    assert_eq!(profile.apps[0].id, "KDE/krita");
    assert_eq!(profile.apps[0].pin.as_deref(), Some("1.0"));
    assert_eq!(profile.apps[0].skip, vec!["2.0".to_owned()]);
}

#[test]
fn known_cli_tools_are_managed_and_appear_up_to_date_with_empty_profile() {
    let cli_app = |name: &str, executable: &str| {
        let mut app = scanned(InstallSource::CliTool, name);
        app.meta.cli = true;
        app.install.executable = Some(std::path::PathBuf::from(executable));
        app
    };
    let codex = cli_app("Codex CLI", "codex");
    let claude = cli_app("Claude Code", "claude");
    let agy = cli_app("Antigravity CLI", "agy");
    let custom = cli_app("my-custom-cli", "my-custom-cli");
    let apps = vec![codex, claude, agy, custom.clone()];
    let profile = Profile::default();

    let unmanaged = unmanaged_apps(&profile, &apps);
    assert_eq!(unmanaged.len(), 1);
    assert_eq!(unmanaged[0].name, "my-custom-cli");
    assert_eq!(
        super::unmanaged_reason_message(&unmanaged[0]).key,
        "reason.cliDefault"
    );

    let up_to_date = up_to_date_apps(&profile, &apps, &[], &[], &[], &unmanaged);
    let pairs: Vec<_> = up_to_date
        .iter()
        .map(|item| {
            (
                item.app.name.as_str(),
                item.provider.as_str(),
                item.source.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("Antigravity CLI", "cli", Some("agy")),
            ("Claude Code", "github", Some("anthropics/claude-code")),
            ("Codex CLI", "github", Some("openai/codex")),
        ]
    );
}

#[cfg(target_os = "macos")]
#[test]
fn macos_builtin_sources_cover_known_apps_and_generic_google_updaters() {
    let app = |name: &str, bundle_id: Option<&str>| {
        let mut app = scanned(InstallSource::MacApplication, name);
        app.meta.bundle_id = bundle_id.map(str::to_owned);
        app
    };
    let mut apps = vec![
        app("Zed", Some("dev.zed.Zed")),
        app("Happ", Some("com.happ.www")),
        app("VLC", Some("org.videolan.vlc")),
        app("Blender", Some("org.blenderfoundation.blender")),
        app("Google Chrome", Some("com.google.Chrome")),
        app("Roblox", Some("com.roblox.RobloxPlayer")),
        app("Roblox Studio", Some("com.Roblox.RobloxStudio")),
        app("Chipacabra", Some("dev.chipacabra.gui")),
    ];
    let mut chrome_beta = app("Google Chrome Beta", Some("com.google.Chrome.beta"));
    chrome_beta.meta.ks_update_url = Some("https://tools.google.com/service/update2".to_owned());
    apps.push(chrome_beta);
    let loose = app("Loose App", Some("dev.example.loose"));
    apps.push(loose.clone());

    let profile = Profile::default();
    let unmanaged = unmanaged_apps(&profile, &apps);
    assert_eq!(
        unmanaged
            .iter()
            .map(|app| app.name.as_str())
            .collect::<Vec<_>>(),
        ["Loose App"]
    );
    let up_to_date = up_to_date_apps(&profile, &apps, &[], &[], &[], &unmanaged);
    let source_for = |name: &str| {
        up_to_date
            .iter()
            .find(|entry| entry.app.name == name)
            .map(|entry| (entry.provider.clone(), entry.source.clone()))
            .expect("managed app listed")
    };
    assert_eq!(
        source_for("Zed"),
        ("github".to_owned(), Some("zed-industries/zed".to_owned()))
    );
    assert_eq!(
        source_for("Happ"),
        (
            "github".to_owned(),
            Some("Happ-proxy/happ-desktop".to_owned())
        )
    );
    assert_eq!(
        source_for("VLC"),
        ("firstparty".to_owned(), Some("vlc".to_owned()))
    );
    assert_eq!(
        source_for("Blender"),
        ("firstparty".to_owned(), Some("blender".to_owned()))
    );
    assert_eq!(
        source_for("Google Chrome"),
        ("google-update".to_owned(), None)
    );
    assert_eq!(
        source_for("Google Chrome Beta"),
        ("google-update".to_owned(), None)
    );
    assert_eq!(
        source_for("Roblox"),
        ("roblox".to_owned(), Some("roblox-player".to_owned()))
    );
    assert_eq!(
        source_for("Roblox Studio"),
        ("roblox".to_owned(), Some("roblox-studio".to_owned()))
    );
    assert_eq!(source_for("Chipacabra"), ("self-update".to_owned(), None));
}
