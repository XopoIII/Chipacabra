use super::{
    CrateInstall, check_installs_with, install_args, parse_crates_metadata, parse_install_key,
    parse_latest_version,
};

#[test]
fn parses_json_and_toml_metadata() {
    let json = r#"{"installs":{
            "ripgrep 14.1.1 (registry+https://github.com/rust-lang/crates.io-index)":{"bins":["rg"]},
            "cargo-about 0.9.2 (registry+https://github.com/rust-lang/crates.io-index)":{"bins":["cargo-about"],"features":["cli"],"all_features":false,"no_default_features":false},
            "cargo-edit 0.12.0 (git+https://github.com/killercup/cargo-edit#abc)":{"bins":["cargo-add"]}
        }}"#;
    let installs = parse_crates_metadata(json);
    assert_eq!(installs.len(), 3);
    let about = installs
        .iter()
        .find(|install| install.name == "cargo-about")
        .expect("cargo-about parsed");
    assert_eq!(about.features, vec!["cli".to_owned()]);
    assert_eq!(about.bins, vec!["cargo-about".to_owned()]);
    assert!(!about.all_features);
    let edit = installs
        .iter()
        .find(|install| install.name == "cargo-edit")
        .expect("cargo-edit parsed");
    assert!(
        edit.source
            .as_deref()
            .is_some_and(|s| s.starts_with("git+"))
    );
    assert_eq!(
        installs
            .iter()
            .find(|install| install.name == "ripgrep")
            .expect("ripgrep parsed")
            .bins,
        vec!["rg".to_owned()]
    );
    let ripgrep = installs
        .iter()
        .find(|install| install.name == "ripgrep")
        .expect("ripgrep parsed");
    assert_eq!(ripgrep.version, "14.1.1");
    let toml =
        "[v1]\n\"fd 10.2.0 (registry+https://github.com/rust-lang/crates.io-index)\" = [\"fd\"]\n";
    let installs = parse_crates_metadata(toml);
    assert_eq!(installs.len(), 1);
    assert_eq!(installs[0].name, "fd");
    assert_eq!(installs[0].version, "10.2.0");
}

#[test]
fn preserves_install_features_when_updating() {
    let install = CrateInstall {
        name: "cargo-about".to_owned(),
        version: "0.9.2".to_owned(),
        source: None,
        features: vec!["cli".to_owned()],
        bins: vec!["cargo-about.exe".to_owned()],
        all_features: false,
        no_default_features: false,
    };
    assert_eq!(
        install_args("cargo-about", None, Some(&install)).expect("args"),
        vec!["install", "--force", "--features", "cli", "cargo-about"]
    );
    assert_eq!(
        install_args("ripgrep", None, None).expect("args"),
        vec!["install", "--force", "ripgrep"]
    );
}

#[test]
fn flags_custom_and_git_cargo_sources_as_unsupported() {
    let installs = vec![
        CrateInstall {
            name: "git-tool".to_owned(),
            version: "1.0.0".to_owned(),
            source: Some("git+https://example.invalid/repo.git#abc".to_owned()),
            features: Vec::new(),
            bins: Vec::new(),
            all_features: false,
            no_default_features: false,
        },
        CrateInstall {
            name: "corp-tool".to_owned(),
            version: "2.0.0".to_owned(),
            source: Some("registry+https://cargo.corp.example/index".to_owned()),
            features: Vec::new(),
            bins: Vec::new(),
            all_features: false,
            no_default_features: false,
        },
    ];
    let found = check_installs_with(installs, &crate::network::Network::default());
    assert_eq!(found.updates.len(), 0);
    assert_eq!(found.errors.len(), 1);
    let detail = found.errors[0].to_string();
    assert!(detail.contains("corp-tool (registry+https://cargo.corp.example/index)"));
    assert!(detail.contains("git-tool (git+https://example.invalid/repo.git#abc)"));
}

#[test]
fn parses_install_keys_and_latest_version() {
    let item = parse_install_key("foo 1.2.3").expect("bare key");
    assert_eq!(item.source, None);
    assert!(parse_install_key("-bad 1.0").is_none());
    let body = r#"{"crate":{"max_stable_version":"2.0.0","max_version":"2.1.0-rc.1"}}"#;
    assert_eq!(
        parse_latest_version(body).expect("json").as_deref(),
        Some("2.0.0")
    );
    let prerelease = r#"{"crate":{"max_stable_version":null,"max_version":"0.1.0-alpha"}}"#;
    assert_eq!(
        parse_latest_version(prerelease).expect("json").as_deref(),
        Some("0.1.0-alpha")
    );
}
