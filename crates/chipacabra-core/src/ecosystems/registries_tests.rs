use super::{DiscoveredRegistry, discover_registries_in};

fn find<'a>(
    found: &'a [DiscoveredRegistry],
    ecosystem: &str,
    name: &str,
) -> &'a DiscoveredRegistry {
    found
        .iter()
        .find(|item| item.ecosystem == ecosystem && item.name == name)
        .unwrap_or_else(|| panic!("missing {ecosystem} {name}"))
}

#[test]
fn discovers_npm_pip_and_cargo_registries_from_fixtures() {
    let root = std::env::temp_dir().join(format!(
        "chipacabra-registries-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos())
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".config/pip")).expect("pip config dir");
    std::fs::create_dir_all(root.join(".cargo")).expect("cargo config dir");
    std::fs::write(
        root.join(".npmrc"),
        "# comment\nregistry=https://npm.corp.example/\n@corp:registry=\"https://npm.corp.example/scope\"\nignored\n",
    )
    .expect("npmrc");
    std::fs::write(
        root.join(".config/pip/pip.conf"),
        "[global]\nindex-url = https://pypi.corp.example/simple\nextra-index-url=https://extra.corp.example/simple\n",
    )
    .expect("pip.conf");
    std::fs::write(
        root.join(".cargo/config.toml"),
        r#"
[registries.corp]
index = "sparse+https://cargo.corp.example/index/"

[source.crates-io]
replace-with = "mirror"

[source.mirror]
registry = "sparse+https://mirror.corp.example/index/"
"#,
    )
    .expect("cargo config");

    let home = root.display().to_string();
    let env = |name: &str| match name {
        "HOME" => Some(home.clone()),
        "NPM_CONFIG_REGISTRY" => Some("https://env-npm.example/".to_owned()),
        "PIP_INDEX_URL" => Some("https://env-pip.example/simple".to_owned()),
        _ => None,
    };
    let found = discover_registries_in(&env);
    let npm = find(&found, "npm", "default");
    assert_eq!(npm.url.as_deref(), Some("https://npm.corp.example/"));
    assert!(npm.supported);
    let scope = find(&found, "npm", "@corp");
    assert_eq!(scope.url.as_deref(), Some("https://npm.corp.example/scope"));
    assert!(find(&found, "npm", "default").supported);
    assert!(
        found
            .iter()
            .any(|item| item.origin == "env:NPM_CONFIG_REGISTRY" && item.supported)
    );
    let index = find(&found, "pip", "index-url");
    assert_eq!(
        index.url.as_deref(),
        Some("https://pypi.corp.example/simple")
    );
    assert!(index.supported);
    let extra = find(&found, "pip", "extra-index-url");
    assert_eq!(
        extra.url.as_deref(),
        Some("https://extra.corp.example/simple")
    );
    assert!(find(&found, "pip", "index-url").supported);
    assert!(
        found
            .iter()
            .any(|item| item.origin == "env:PIP_INDEX_URL" && item.supported)
    );
    let registry = find(&found, "cargo", "registry:corp");
    assert_eq!(
        registry.url.as_deref(),
        Some("sparse+https://cargo.corp.example/index/")
    );
    assert!(!registry.supported);
    let replacement = find(&found, "cargo", "crates-io-replacement:mirror");
    assert_eq!(
        replacement.url.as_deref(),
        Some("sparse+https://mirror.corp.example/index/")
    );
    assert!(!replacement.supported);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn missing_and_invalid_config_files_are_ignored() {
    let root = std::env::temp_dir().join(format!(
        "chipacabra-registries-empty-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".cargo")).expect("cargo dir");
    std::fs::write(root.join(".cargo/config.toml"), "not = [valid").expect("broken config");
    let home = root.display().to_string();
    let found = discover_registries_in(&|name| (name == "HOME").then(|| home.clone()));
    assert_eq!(found.len(), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cargo_replacement_without_url_keeps_a_placeholder() {
    let root = std::env::temp_dir().join(format!(
        "chipacabra-registries-placeholder-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".cargo")).expect("cargo dir");
    std::fs::write(
        root.join(".cargo/config"),
        "[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"vendor\"\n",
    )
    .expect("cargo config");
    let home = root.display().to_string();
    let found = discover_registries_in(&|name| (name == "HOME").then(|| home.clone()));
    let replacement = find(&found, "cargo", "crates-io-replacement:vendored");
    assert_eq!(replacement.url.as_deref(), Some("vendor"));
    assert!(!replacement.supported);
    let _ = std::fs::remove_dir_all(root);
}
