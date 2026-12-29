use super::evaluate_all;
use chipacabra_core::config::Profile;
use chipacabra_core::gui_settings::GuiSettings;
use chipacabra_core::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};
use chipacabra_core::unattended::{Privilege, UnattendedLists};

fn update(provider: &str, package: &str) -> AppUpdate {
    AppUpdate {
        app: InstalledApp {
            entry_id: EntryId::new(format!("{provider}:{package}")),
            name: package.to_owned(),
            publisher: None,
            version: None,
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

#[test]
fn ignored_provider_is_ineligible_in_auto_decisions() {
    let profile = Profile::default();
    let lists = UnattendedLists {
        include_path: std::path::PathBuf::from("included_apps.txt"),
        exclude_path: std::path::PathBuf::from("excluded_apps.txt"),
        included: vec!["*".to_owned()],
        excluded: Vec::new(),
    };
    let results = chipacabra_app::CheckResults {
        updates: vec![update("gem", "rake"), update("winget", "Git.Git")],
        ..chipacabra_app::CheckResults::default()
    };
    let settings = GuiSettings {
        ignored_providers: vec!["gem".to_owned()],
        ..GuiSettings::default()
    };
    let decisions = evaluate_all(&profile, &lists, &results, Privilege::User, &settings);
    assert_eq!(decisions[0].reason, "ignored-provider");
    assert!(!decisions[0].eligible);
    assert!(decisions[1].eligible);
}
