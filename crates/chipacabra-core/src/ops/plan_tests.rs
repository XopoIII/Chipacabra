use super::upgrade_plan;
use crate::config::{AppRule, Profile};
use crate::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};
use crate::policy::Policy;

fn sample_update(provider: &str, package: &str, source: Option<&str>) -> AppUpdate {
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
        available: "2.0.0".to_owned(),
        provider: provider.to_owned(),
        source: source.map(str::to_owned),
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: Scope::Host,
        devel: false,
    }
}

#[test]
fn winget_plan_matches_exact_delegated_command() {
    let update = sample_update("winget", "7zip.7zip", Some("winget"));
    let plan = upgrade_plan(&Profile::default(), &update);
    assert_eq!(
        plan.command.as_deref(),
        Some(
            "winget upgrade --id 7zip.7zip --exact --source winget --silent --accept-package-agreements --accept-source-agreements --disable-interactivity"
        )
    );
    assert!(!plan.requires_admin);
    assert_eq!(plan.verification.len(), 1);
    assert_eq!(plan.verification[0].key, "plan.verify.managerTrust");
}

#[test]
fn brew_cask_and_formula_plans_reflect_source() {
    let cask = sample_update("brew", "firefox", Some("cask"));
    assert_eq!(
        upgrade_plan(&Profile::default(), &cask).command.as_deref(),
        Some("brew upgrade --cask firefox")
    );
    let formula = sample_update("brew", "ripgrep", Some("formula"));
    assert_eq!(
        upgrade_plan(&Profile::default(), &formula)
            .command
            .as_deref(),
        Some("brew upgrade ripgrep")
    );
}

#[test]
fn github_plan_lists_direct_download_and_verification_chain() {
    let update = sample_update("github", "BurntSushi/ripgrep", None);
    let profile = Profile {
        schema: crate::config::PROFILE_SCHEMA_VERSION,
        apps: vec![AppRule {
            name: "BurntSushi/ripgrep".to_owned(),
            provider: "github".to_owned(),
            id: "BurntSushi/ripgrep".to_owned(),
            source: None,
            context: None,
            tag_prefix: None,
            pin: None,
            asset: None,
            silent_args: None,
            sha256: Some("abc123".to_owned()),
            skip: Vec::new(),
            skip_until: std::collections::BTreeMap::new(),
            major_only: None,
            auto: false,
            assets: std::collections::BTreeMap::new(),
            distro: None,
        }],
        policy: Policy::default(),
        network: crate::network::NetworkConfig::default(),
        timeouts: crate::timeouts::TimeoutConfig::default(),
    };
    let plan = upgrade_plan(&profile, &update);
    assert!(plan.command.is_none());
    assert_eq!(plan.mechanism.key, "plan.mechanism.directDownload");
    assert!(
        plan.verification
            .iter()
            .any(|item| item.key.contains("sha256"))
    );
}

#[test]
fn wsl_plan_prefixes_wsl_and_marks_repo_signatures() {
    let mut update = sample_update("wsl", "curl", Some("apt"));
    update.scope = Scope::Wsl {
        distro: "Ubuntu".to_owned(),
    };
    let plan = upgrade_plan(&Profile::default(), &update);
    let command = plan.command.expect("wsl apt command");
    assert!(command.starts_with("wsl -d Ubuntu -u root -- apt-get "));
    assert!(command.contains("install --only-upgrade curl"));
    assert_eq!(plan.verification[0].key, "plan.verify.repoSignatures");
}

#[test]
fn apk_wsl_plan_uses_noninteractive_upgrade() {
    let mut update = sample_update("wsl", "busybox", Some("apk"));
    update.scope = Scope::Wsl {
        distro: "Alpine".to_owned(),
    };
    let plan = upgrade_plan(&Profile::default(), &update);
    assert_eq!(
        plan.command.as_deref(),
        Some("wsl -d Alpine -u root -- apk --no-interactive upgrade busybox")
    );
    assert_eq!(plan.verification[0].key, "plan.verify.repoSignatures");
}

#[test]
fn sparkle_and_windows_update_have_distinct_verification() {
    let sparkle = sample_update("sparkle", "Ghostty", None);
    let sparkle_plan = upgrade_plan(&Profile::default(), &sparkle);
    assert!(sparkle_plan.command.is_none());
    assert_eq!(sparkle_plan.verification.len(), 3);
    assert_eq!(sparkle_plan.verification[0].key, "plan.verify.sparkleEddsa");

    let wu = sample_update("windows-update", "KB5034441", None);
    let wu_plan = upgrade_plan(&Profile::default(), &wu);
    assert!(wu_plan.command.is_none());
    assert!(wu_plan.requires_admin);
    assert_eq!(wu_plan.mechanism.key, "plan.mechanism.windowsUpdate");
}

#[test]
fn cli_direct_and_ecosystems_produce_exact_plans() {
    let agy = sample_update("cli", "agy", None);
    let agy_plan = upgrade_plan(&Profile::default(), &agy);
    assert!(agy_plan.command.is_none());
    assert_eq!(agy_plan.verification[0].key, "plan.verify.sha512Origin");

    let npm = sample_update("npm", "typescript", None);
    assert_eq!(
        upgrade_plan(&Profile::default(), &npm).command.as_deref(),
        Some("npm install -g typescript@latest")
    );
}
