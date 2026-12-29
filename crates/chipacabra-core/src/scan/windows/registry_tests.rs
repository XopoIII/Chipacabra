use std::path::PathBuf;

use super::{
    executable_from_icon, is_orphaned, normalize_meta_versions, product_code, product_executable,
    resolve_helper_executable, selected_version,
};
use crate::model::{ExeMeta, UninstallInfo};
use std::path::Path;

#[test]
fn recognizes_msi_product_codes() {
    assert_eq!(
        product_code("{23170F69-40C1-2702-2401-000001000000}").as_deref(),
        Some("{23170F69-40C1-2702-2401-000001000000}")
    );
    assert_eq!(product_code("7-Zip"), None);
    assert_eq!(product_code("{not-a-guid}"), None);
}

#[test]
fn extracts_executables_from_display_icons() {
    assert_eq!(
        executable_from_icon(r#""C:\App\app.exe",0"#),
        Some(PathBuf::from(r"C:\App\app.exe"))
    );
    assert_eq!(
        executable_from_icon(r"C:\App\app.exe"),
        Some(PathBuf::from(r"C:\App\app.exe"))
    );
    assert_eq!(executable_from_icon(r"C:\App\icon.ico"), None);
}

#[test]
fn prefers_the_roblox_product_binary_over_the_bootstrapper() {
    let root = std::env::temp_dir().join(format!("chipacabra-roblox-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("temp dir");
    let installer = root.join("RobloxStudioInstaller.exe");
    let product = root.join("RobloxStudioBeta.exe");
    std::fs::write(&installer, b"").expect("installer file");
    let (chosen, replaced) = product_executable(installer.clone());
    assert_eq!(chosen, installer);
    assert!(!replaced);
    std::fs::write(&product, b"").expect("product file");
    let (chosen, replaced) = product_executable(installer);
    assert_eq!(chosen, product);
    assert!(replaced);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn resolves_qt_maintenance_tool_to_product_executable() {
    let root = std::env::temp_dir().join(format!("chipacabra-qt-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("temp dir");
    let helper = root.join("maintenancetool.exe");
    let product = root.join("AmneziaVPN.exe");
    std::fs::write(&helper, b"").expect("helper file");
    let (unchanged, replaced) =
        resolve_helper_executable(helper.clone(), "AmneziaVPN", Some(&root));
    assert_eq!(unchanged, helper);
    assert!(!replaced);
    std::fs::write(&product, b"").expect("product file");
    let (resolved, replaced) = resolve_helper_executable(helper, "AmneziaVPN", Some(&root));
    assert_eq!(resolved, product);
    assert!(replaced);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn selects_the_newer_reported_version() {
    let version = selected_version(Some("5.1.1.10"), Some("4.8.1.0"))
        .0
        .expect("version");
    assert_eq!(version.as_str(), "5.1.1.10");
    let version = selected_version(Some("1.0"), Some("2.0"))
        .0
        .expect("version");
    assert_eq!(version.as_str(), "2.0");
    // Equal semantic spellings keep the registry version deterministically.
    let version = selected_version(Some("1.0"), Some("v1.0.0"))
        .0
        .expect("version");
    assert_eq!(version.as_str(), "1.0");
    assert_eq!(selected_version(None, None).0, None);
}

#[test]
fn normalizes_comma_separated_versions() {
    let mut meta = ExeMeta {
        product_name: None,
        company_name: None,
        file_description: None,
        file_version: Some("1.2.3".to_owned()),
        product_version: Some("0, 740, 19, 7400003".to_owned()),
    };
    normalize_meta_versions(&mut meta);
    assert_eq!(meta.product_version.as_deref(), Some("0.740.19.7400003"));
    assert_eq!(meta.file_version.as_deref(), Some("1.2.3"));
}

#[test]
fn detects_orphaned_entries_when_all_recorded_files_are_missing() {
    let temp = std::env::temp_dir().join(format!("chipacabra-orphan-test-{}", std::process::id()));
    let missing = temp.join("missing.exe");
    let info = |command: &str| UninstallInfo {
        key: "HKLM\\Uninstall\\test".to_owned(),
        product_code: None,
        command: command.to_owned(),
        quiet_command: None,
    };
    assert!(is_orphaned(Some(&missing), None, None));
    assert!(!is_orphaned(None, None, None));
    assert!(!is_orphaned(None, None, Some(&info("MsiExec.exe /X{ABC}"))));
    assert!(is_orphaned(
        Some(&missing),
        Some(&missing),
        Some(&info(r#""C:\Gone\unins000.exe" /SILENT"#))
    ));
    assert!(!is_orphaned(
        Some(Path::new(env!("CARGO_MANIFEST_DIR"))),
        Some(&missing),
        None
    ));
    let _ = temp;
}
