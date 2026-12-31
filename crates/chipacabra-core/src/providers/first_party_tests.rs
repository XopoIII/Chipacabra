use super::{
    FirstParty, architecture_rank, best_candidate, parse_blender_directories,
    parse_blender_directory, parse_sha256, parse_vlc_index, safe_filename, stable_version,
    verify_sha256,
};
use crate::providers::{Provider, ProviderError};
use sha2::Digest as _;

const VLC_INDEX: &str = r#"<html><body>
<a href="../">../</a>
<a href="vlc-3.0.24-arm64.dmg">vlc-3.0.24-arm64.dmg</a>
<a href="vlc-3.0.24-intel64.dmg">vlc-3.0.24-intel64.dmg</a>
<a href="vlc-3.0.24-universal.dmg">vlc-3.0.24-universal.dmg</a>
<a href="vlc-3.0.21-arm64.dmg">old</a>
<a href="vlc-4.0.0-beta1-arm64.dmg">beta</a>
</body></html>"#;

const BLENDER_ROOT: &str = r#"<html><body>
<a href="Blender5.3/">Blender5.3/</a>
<a href="Blender5.4/">Blender5.4/</a>
<a href="Blender5.4-alpha/">alpha</a>
<a href="../">../</a>
</body></html>"#;

const BLENDER_DIR: &str = r#"<html><body>
<a href="blender-5.3.1-macos-arm64.dmg">blender-5.3.1-macos-arm64.dmg</a>
<a href="blender-5.3.1-macos-x64.dmg">blender-5.3.1-macos-x64.dmg</a>
<a href="blender-5.3.0-macos-arm64.dmg">old</a>
<a href="blender-5.3.2-beta-macos-arm64.dmg">beta</a>
<a href="blender-5.3.1.sha256">hash</a>
</body></html>"#;

#[test]
fn selects_newest_vlc_release_for_each_architecture() {
    assert_eq!(
        parse_vlc_index(VLC_INDEX, "aarch64"),
        Some(("3.0.24".to_owned(), "vlc-3.0.24-arm64.dmg".to_owned()))
    );
    assert_eq!(
        parse_vlc_index(VLC_INDEX, "x86_64"),
        Some(("3.0.24".to_owned(), "vlc-3.0.24-intel64.dmg".to_owned()))
    );
    let universal_only = r#"<a href="vlc-3.0.24-universal.dmg">all</a>"#;
    assert_eq!(
        parse_vlc_index(universal_only, "x86_64"),
        Some(("3.0.24".to_owned(), "vlc-3.0.24-universal.dmg".to_owned()))
    );
    assert!(parse_vlc_index("<html></html>", "aarch64").is_none());
}

#[test]
fn parses_blender_release_tree_and_assets() {
    assert_eq!(
        parse_blender_directories(BLENDER_ROOT),
        ["Blender5.4", "Blender5.3"]
    );
    assert_eq!(
        parse_blender_directory(BLENDER_DIR, "aarch64"),
        Some((
            "5.3.1".to_owned(),
            "blender-5.3.1-macos-arm64.dmg".to_owned()
        ))
    );
    assert_eq!(
        parse_blender_directory(BLENDER_DIR, "x86_64"),
        Some(("5.3.1".to_owned(), "blender-5.3.1-macos-x64.dmg".to_owned()))
    );
    assert!(parse_blender_directory(BLENDER_DIR, "riscv64").is_none());
}

#[test]
fn validates_filenames_versions_architectures_and_ranking() {
    assert!(safe_filename("vlc-3.0.24-arm64.dmg"));
    assert!(!safe_filename("../evil.dmg"));
    assert!(!safe_filename("nested/file.dmg"));
    assert!(stable_version("5.3.1"));
    assert!(!stable_version("5.3.1-beta"));
    assert_eq!(architecture_rank("arm64", "aarch64"), Some(0));
    assert_eq!(architecture_rank("universal", "aarch64"), Some(1));
    assert_eq!(architecture_rank("intel", "aarch64"), None);
    assert_eq!(architecture_rank("x64", "x86_64"), Some(0));
    assert_eq!(
        best_candidate(vec![
            ("2.0".to_owned(), 0, "b".to_owned()),
            ("1.0".to_owned(), 0, "a".to_owned()),
        ]),
        Some(("2.0".to_owned(), "b".to_owned()))
    );
}

#[test]
fn extracts_and_verifies_sha256_checksums() {
    let digest = "06033f8b57a87dc29cd93ad0046cb9b8aabfdcc7f03414bf31d652670da7288f";
    let text = format!("{digest}  blender-5.3.1-macos-arm64.dmg\n");
    assert_eq!(
        parse_sha256(&text, Some("blender-5.3.1-macos-arm64.dmg")).as_deref(),
        Some(digest)
    );
    assert!(parse_sha256(&text, Some("other.dmg")).is_none());
    assert!(parse_sha256("not a checksum", None).is_none());
    let bytes = b"payload";
    let actual = sha2::Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut out, byte| {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
            out
        });
    assert!(verify_sha256(bytes, &actual).is_ok());
    assert!(matches!(
        verify_sha256(bytes, digest),
        Err(ProviderError::ChecksumMismatch { .. })
    ));
}

#[test]
fn provider_identity_and_unsupported_package() {
    let provider = FirstParty::new();
    assert_eq!(provider.id(), "firstparty");
    let update = crate::model::AppUpdate {
        app: crate::model::InstalledApp {
            entry_id: crate::model::EntryId::new("test"),
            name: "Unknown".to_owned(),
            publisher: None,
            version: None,
            reported_versions: crate::model::ReportedVersions::default(),
            source: crate::model::InstallSource::MacApplication,
            install: crate::model::InstallInfo::default(),
            uninstall: None,
            meta: crate::model::AppMeta::default(),
        },
        package: "unknown".to_owned(),
        available: "2.0".to_owned(),
        provider: "firstparty".to_owned(),
        source: None,
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: crate::model::Scope::Host,
        devel: false,
    };
    let error = provider.update(&update).expect_err("unsupported package");
    assert!(error.to_string().contains("unsupported package"));
}

#[test]
fn empty_inventory_returns_no_updates_without_network() {
    let found = FirstParty::new().check(&[]);
    assert!(found.updates.is_empty());
    assert!(found.errors.is_empty());
}
