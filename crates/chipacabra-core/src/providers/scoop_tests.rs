use super::{buckets_in, installed_apps_in, is_official_bucket, parse_status};
use std::path::PathBuf;

#[test]
fn discovers_packages_from_manifests() {
    let root = std::env::temp_dir().join(format!("chipacabra-scoop-{}", std::process::id()));
    let current = root.join("apps").join("ripgrep").join("current");
    std::fs::create_dir_all(&current).expect("scoop dir");
    std::fs::write(current.join("manifest.json"), r#"{"version":"14.1.1"}"#).expect("manifest");
    let apps = installed_apps_in(&[PathBuf::from(&root)]);
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].name, "ripgrep");
    assert_eq!(
        apps[0].version.as_ref().map(ToString::to_string).as_deref(),
        Some("14.1.1")
    );
    assert_eq!(apps[0].meta.scoop_package.as_deref(), Some("ripgrep"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn parses_scoop_status_table() {
    let text = "\
Name      Installed Version Latest Version Info
----      ----------------- -------------- ----
7zip      24.09             25.01
ripgrep   14.1.0            14.1.1
Everything is up to date.
";
    let items = parse_status(text);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "7zip");
    assert_eq!(items[0].installed, "24.09");
    assert_eq!(items[0].available, "25.01");
    assert_eq!(items[1].name, "ripgrep");
}

#[test]
fn detects_official_and_custom_buckets_from_fixtures() {
    let root =
        std::env::temp_dir().join(format!("chipacabra-scoop-buckets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for bucket in ["main", "corporate", ".git"] {
        std::fs::create_dir_all(root.join("buckets").join(bucket)).expect("bucket dir");
    }
    let corporate = root.join("buckets").join("corporate").join("bucket");
    std::fs::create_dir_all(&corporate).expect("bucket manifest dir");
    std::fs::write(corporate.join("fallback-tool.json"), "{}").expect("bucket manifest");

    let from_install = root.join("apps").join("corp-tool").join("current");
    std::fs::create_dir_all(&from_install).expect("app dir");
    std::fs::write(from_install.join("manifest.json"), r#"{"version":"2.0"}"#).expect("manifest");
    std::fs::write(
        from_install.join("install.json"),
        r#"{"bucket":"corporate"}"#,
    )
    .expect("install metadata");

    let fallback = root.join("apps").join("fallback-tool").join("current");
    std::fs::create_dir_all(&fallback).expect("app dir");
    std::fs::write(fallback.join("manifest.json"), r#"{"version":"1.0"}"#).expect("manifest");

    let apps = installed_apps_in(&[PathBuf::from(&root)]);
    let corp = apps
        .iter()
        .find(|app| app.name == "corp-tool")
        .expect("corp-tool discovered");
    assert_eq!(corp.meta.scoop_bucket.as_deref(), Some("corporate"));
    let fallback_app = apps
        .iter()
        .find(|app| app.name == "fallback-tool")
        .expect("fallback-tool discovered");
    assert_eq!(fallback_app.meta.scoop_bucket.as_deref(), Some("corporate"));

    let buckets = buckets_in(&[PathBuf::from(&root)]);
    assert_eq!(
        buckets
            .iter()
            .map(|bucket| (bucket.name.as_str(), bucket.custom))
            .collect::<Vec<_>>(),
        [("corporate", true), ("main", false)]
    );
    assert!(is_official_bucket("extras"));
    assert!(!is_official_bucket("corporate"));
    let _ = std::fs::remove_dir_all(root);
}
