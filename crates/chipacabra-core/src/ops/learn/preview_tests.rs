use super::{build_github_preview, learn_preview};
use crate::config::Profile;
use crate::matching::confidence_level;
use crate::model::{EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions};
use crate::providers::github::RepoPreview;
use crate::version::AppVersion;

fn installed(name: &str, version: &str) -> InstalledApp {
    InstalledApp {
        entry_id: EntryId::new(format!("test:{}", name.to_lowercase())),
        name: name.to_owned(),
        publisher: None,
        version: Some(AppVersion::parse(version)),
        reported_versions: ReportedVersions::default(),
        source: InstallSource::PackageManager,
        install: InstallInfo::default(),
        uninstall: None,
        meta: crate::model::AppMeta::default(),
    }
}

fn repo_preview() -> RepoPreview {
    RepoPreview {
        full_name: "KDE/krita".to_owned(),
        description: Some("Digital painting application".to_owned()),
        stars: 1000,
        html_url: Some("https://github.com/KDE/krita".to_owned()),
        language: Some("C++".to_owned()),
        pushed_at: Some("2026-01-01T00:00:00Z".to_owned()),
        archived: false,
        fork: false,
        latest_tag: Some("v5.3.0".to_owned()),
        latest_released: Some("2026-01-02".to_owned()),
        compatible_assets: vec!["krita-setup.exe".to_owned()],
        selected_asset: Some("krita-setup.exe".to_owned()),
        warning: None,
    }
}

#[test]
fn github_preview_reports_confidence_existing_rule_and_verification_plan() {
    let mut profile = Profile::default();
    let apps = vec![installed("Krita", "5.2.0")];
    let first = build_github_preview(&profile, &apps, "Krita", repo_preview());
    assert_eq!(first.provider, "github");
    assert_eq!(first.id, "KDE/krita");
    assert!(!first.existing);
    assert_eq!(first.existing_rule_id, None);
    assert_eq!(first.confidence_source, "heuristic");
    assert!(first.confidence.is_some_and(|score| score >= 55));
    assert!(first.confidence_level.is_some());
    assert_eq!(first.installed_version.as_deref(), Some("5.2.0"));
    assert_eq!(first.offered_version.as_deref(), Some("v5.3.0"));
    assert!(!first.installed_newer_than_offered);
    assert_eq!(
        first.repo.as_ref().map(|repo| repo.full_name.as_str()),
        Some("KDE/krita")
    );
    assert_eq!(first.plan.mechanism.key, "plan.mechanism.directDownload");
    assert_ne!(first.plan.verification.len(), 0);
    assert!(first.plan.command.is_none());

    crate::ops::learn_github(&mut profile, &apps, "Krita", Some("KDE/krita"), None, None)
        .expect("learns explicit repo");
    let existing = build_github_preview(&profile, &apps, "Krita", repo_preview());
    assert!(existing.existing);
    assert_eq!(existing.existing_rule_id.as_deref(), Some("KDE/krita"));
    assert!(profile.remove_rule("Krita", "github"));
    assert!(!profile.remove_rule("Krita", "github"));
}

#[test]
fn github_preview_warns_when_installed_version_is_newer_than_latest_release() {
    let mut preview = repo_preview();
    preview.latest_tag = Some("v5.1.26".to_owned());
    let apps = vec![installed("Stremio", "5.1.33")];
    let built = build_github_preview(&Profile::default(), &apps, "Stremio", preview);
    assert_eq!(built.installed_version.as_deref(), Some("5.1.33"));
    assert_eq!(built.offered_version.as_deref(), Some("v5.1.26"));
    assert!(built.installed_newer_than_offered);

    let mut non_numeric = repo_preview();
    non_numeric.latest_tag = Some("nightly".to_owned());
    let built = build_github_preview(&Profile::default(), &apps, "Stremio", non_numeric);
    assert!(!built.installed_newer_than_offered);
}

#[test]
fn github_preview_without_installed_app_has_manual_confidence() {
    let preview = build_github_preview(&Profile::default(), &[], "Krita", repo_preview());
    assert_eq!(preview.confidence, None);
    assert_eq!(preview.confidence_level, None);
    assert_eq!(preview.confidence_source, "manual");
    assert_eq!(preview.installed_version, None);
    assert_eq!(confidence_level(85), "high");
    assert_eq!(confidence_level(60), "medium");
    assert_eq!(confidence_level(10), "low");
}

#[test]
fn package_preview_builds_rule_plan_and_validates_input() {
    let profile = Profile::default();
    let apps = vec![installed("Discord", "1.0.0")];
    let preview = learn_preview(&profile, &apps, "Discord", "winget", "Discord.Discord")
        .expect("package preview");
    assert_eq!(preview.provider, "winget");
    assert_eq!(preview.id, "Discord.Discord");
    assert!(!preview.existing);
    assert_eq!(preview.confidence, None);
    assert_eq!(preview.confidence_source, "package");
    assert_eq!(preview.installed_version.as_deref(), Some("1.0.0"));
    assert_eq!(preview.offered_version, None);
    assert!(preview.repo.is_none());
    assert!(
        preview
            .plan
            .command
            .as_deref()
            .is_some_and(|command| command.contains("winget upgrade --id Discord.Discord"))
    );
    assert!(learn_preview(&profile, &apps, "Discord", "unknown", "id").is_err());
    assert!(learn_preview(&profile, &apps, "Discord", "winget", "bad id").is_err());
    assert!(learn_preview(&profile, &apps, "Discord", "github", "not a repo").is_err());
}
