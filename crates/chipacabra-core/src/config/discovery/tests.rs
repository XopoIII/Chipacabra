use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{ProfileOrigin, resolve_profile_with, resolve_xdg_profile_with};
use crate::config::{AppRule, Profile, ProfileError, inspect_profile};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("chipacabra-config-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir creates");
    dir
}

fn env_map(entries: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
    let entries: Vec<(String, OsString)> = entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), OsString::from(*value)))
        .collect();
    move |name| {
        entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent creates");
    }
    std::fs::write(path, text).expect("file writes");
}

fn rule(name: &str, provider: &str, id: &str) -> AppRule {
    AppRule {
        name: name.to_owned(),
        provider: provider.to_owned(),
        id: id.to_owned(),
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
    }
}

fn minimal_profile() -> Profile {
    Profile {
        apps: vec![rule("Krita", "winget", "KDE.Krita")],
        ..Profile::default()
    }
}

#[test]
fn explicit_profile_beats_local_and_xdg() {
    let root = temp_dir("resolve-explicit");
    let local = root.join("apps.toml");
    write(&local, "");
    let env = env_map(&[("XDG_CONFIG_HOME", "C:/xdg")]);
    let resolved = resolve_profile_with(Some(Path::new("custom.toml")), &root, &env);
    assert_eq!(resolved.path, PathBuf::from("custom.toml"));
    assert_eq!(resolved.origin, ProfileOrigin::Explicit);
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn existing_local_apps_toml_beats_xdg() {
    let root = temp_dir("resolve-local");
    let local = root.join("apps.toml");
    write(&local, "");
    let env = env_map(&[("XDG_CONFIG_HOME", "C:/xdg")]);
    let resolved = resolve_profile_with(None, &root, &env);
    assert_eq!(resolved.path, local);
    assert_eq!(resolved.origin, ProfileOrigin::Local);
    assert_eq!(resolved.dropin_dir(), root.join("apps.d"));
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn missing_local_uses_xdg_config_home() {
    let root = temp_dir("resolve-xdg");
    let xdg = root.join("xdg");
    let env = env_map(&[
        ("XDG_CONFIG_HOME", xdg.to_str().expect("utf8 path")),
        ("HOME", "/ignored/home"),
    ]);
    let resolved = resolve_profile_with(None, &root, &env);
    assert_eq!(resolved.path, xdg.join("chipacabra").join("apps.toml"));
    assert_eq!(resolved.origin, ProfileOrigin::Xdg);
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn relative_xdg_config_home_falls_back_to_home() {
    let root = temp_dir("resolve-home");
    let home = root.join("home");
    let env = env_map(&[
        ("XDG_CONFIG_HOME", "relative/config"),
        ("HOME", home.to_str().expect("utf8 path")),
    ]);
    let resolved = resolve_profile_with(None, &root, &env);
    assert_eq!(
        resolved.path,
        home.join(".config").join("chipacabra").join("apps.toml")
    );
    assert_eq!(resolved.origin, ProfileOrigin::Xdg);
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn userprofile_is_used_when_home_is_missing() {
    let root = temp_dir("resolve-userprofile");
    let profile = root.join("user");
    let env = env_map(&[("USERPROFILE", profile.to_str().expect("utf8 path"))]);
    let resolved = resolve_profile_with(None, &root, &env);
    assert_eq!(
        resolved.path,
        profile.join(".config").join("chipacabra").join("apps.toml")
    );
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn xdg_profile_resolution_ignores_local_apps_toml() {
    let root = temp_dir("resolve-xdg-only");
    let xdg = root.join("xdg");
    let env = env_map(&[("XDG_CONFIG_HOME", xdg.to_str().expect("utf8 path"))]);
    let resolved = resolve_xdg_profile_with(&env);
    assert_eq!(resolved.path, xdg.join("chipacabra").join("apps.toml"));
    assert_eq!(resolved.origin, ProfileOrigin::Xdg);
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn merges_dropins_in_sorted_order_and_keeps_main_on_conflict() {
    let root = temp_dir("merge");
    let main = root.join("apps.toml");
    write(
        &main,
        r#"
[[apps]]
name = "Krita"
provider = "winget"
id = "main.Krita"

[policy]
auto_cooldown_days = 7
"#,
    );
    let dropins = root.join("apps.d");
    write(
        &dropins.join("20-second.toml"),
        r#"
[[apps]]
name = "Krita"
provider = "winget"
id = "late.Krita"

[[apps]]
name = "Ripgrep"
provider = "github"
id = "late/ripgrep"
"#,
    );
    write(
        &dropins.join("10-first.toml"),
        r#"
[[apps]]
name = "Krita"
provider = "winget"
id = "first.Krita"

[[apps]]
name = "Ripgrep"
provider = "github"
id = "first/ripgrep"

[policy]
auto_major_upgrades = false
"#,
    );
    write(&dropins.join("notes.txt"), "ignored");
    write(&dropins.join(".hidden.toml"), "ignored");
    std::fs::create_dir_all(dropins.join("nested.toml")).expect("nested dir creates");

    let (profile, diagnostics) = Profile::load_with_diagnostics(&main).expect("profile loads");
    let ids: Vec<&str> = profile.apps.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, vec!["main.Krita", "first/ripgrep"]);
    assert_eq!(profile.policy.auto_cooldown_days, Some(7));
    assert_eq!(profile.policy.auto_major_upgrades, Some(false));
    assert!(diagnostics.main_exists);
    assert_eq!(
        diagnostics.loaded_files,
        vec![
            main.clone(),
            dropins.join("10-first.toml"),
            dropins.join("20-second.toml")
        ]
    );
    assert_eq!(diagnostics.conflicts.len(), 3);
    assert!(diagnostics.conflicts.iter().any(|conflict| {
        conflict.target.contains("Krita")
            && conflict.kept == main
            && conflict.ignored == dropins.join("10-first.toml")
    }));
    assert!(diagnostics.conflicts.iter().any(|conflict| {
        conflict.target == "app \"Ripgrep\" (github)"
            && conflict.kept == dropins.join("10-first.toml")
            && conflict.ignored == dropins.join("20-second.toml")
    }));
    assert!(diagnostics.conflicts.iter().any(|conflict| {
        conflict.target == "app \"Krita\" (winget)"
            && conflict.kept == main
            && conflict.ignored == dropins.join("20-second.toml")
    }));
    let ignored: Vec<&Path> = diagnostics
        .ignored
        .iter()
        .map(|entry| entry.path.as_path())
        .collect();
    assert!(ignored.contains(&dropins.join("notes.txt").as_path()));
    assert!(ignored.contains(&dropins.join(".hidden.toml").as_path()));
    assert!(ignored.contains(&dropins.join("nested.toml").as_path()));
    let inspected = inspect_profile(&main).expect("inspects");
    assert_eq!(inspected, diagnostics);
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn policy_conflicts_keep_the_first_definition() {
    let root = temp_dir("merge-policy");
    let main = root.join("apps.toml");
    write(
        &main,
        r"
[policy]
auto_cooldown_days = 7
",
    );
    write(
        &root.join("apps.d").join("policy.toml"),
        r"
[policy]
auto_cooldown_days = 14
security_advisories = true
",
    );
    let (profile, diagnostics) = Profile::load_with_diagnostics(&main).expect("profile loads");
    assert_eq!(profile.policy.auto_cooldown_days, Some(7));
    assert_eq!(profile.policy.security_advisories, Some(true));
    assert_eq!(diagnostics.conflicts.len(), 1);
    assert_eq!(diagnostics.conflicts[0].target, "policy.auto_cooldown_days");
    assert_eq!(diagnostics.conflicts[0].kept, main);
    assert_eq!(
        diagnostics.conflicts[0].ignored,
        root.join("apps.d").join("policy.toml")
    );
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn timeout_fields_merge_across_dropins() {
    let root = temp_dir("merge-timeouts");
    let main = root.join("apps.toml");
    write(&main, "[timeouts]\ncheck_seconds = 45\n");
    write(
        &root.join("apps.d").join("timeouts.toml"),
        "[timeouts]\ncheck_seconds = 10\nhttp_seconds = 20\n",
    );
    let (profile, diagnostics) = Profile::load_with_diagnostics(&main).expect("profile loads");
    assert_eq!(profile.timeouts.check_seconds, Some(45));
    assert_eq!(profile.timeouts.http_seconds, Some(20));
    assert_eq!(diagnostics.conflicts[0].target, "timeouts.check_seconds");
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn compatible_rules_in_different_scopes_do_not_conflict() {
    let root = temp_dir("merge-scope");
    let main = root.join("apps.toml");
    write(
        &main,
        r#"
[[apps]]
name = "Tool"
provider = "github"
id = "owner/host"
"#,
    );
    write(
        &root.join("apps.d").join("wsl.toml"),
        r#"
[[apps]]
name = "Tool"
provider = "github"
id = "owner/wsl"
distro = "Ubuntu"
"#,
    );
    let (profile, diagnostics) = Profile::load_with_diagnostics(&main).expect("profile loads");
    assert_eq!(profile.apps.len(), 2);
    assert_eq!(diagnostics.conflicts, Vec::new());
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn missing_files_load_as_empty_profile() {
    let root = temp_dir("missing");
    let path = root.join("config").join("apps.toml");
    let (profile, diagnostics) = Profile::load_with_diagnostics(&path).expect("profile loads");
    assert_eq!(profile.apps, Vec::new());
    assert!(!diagnostics.main_exists);
    assert_eq!(diagnostics.loaded_files, Vec::<PathBuf>::new());
    assert_eq!(
        diagnostics.ignored,
        Vec::<crate::config::IgnoredEntry>::new()
    );
    let merged = Profile::load_or_default_merged(&path).expect("merged loads");
    assert_eq!(merged, Profile::default());
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn expands_environment_variables_in_profile_strings() {
    let env = env_map(&[
        ("ASSET", "x86_64-setup.exe"),
        ("OTHER", "nested"),
        ("TEMPLATE", "${OTHER}"),
    ]);
    let env_strings = |name: &str| env(name).and_then(|value| value.into_string().ok());
    let text = r#"
[[apps]]
name = "Krita"
provider = "github"
id = "owner/repo"
asset = "${ASSET}"
silent_args = "/S $LITERAL"
assets = { "windows-x86_64" = "${ASSET}" }
tag_prefix = "${TEMPLATE}"
"#;
    let expanded = super::parse_profile_text_for_tests(text, &env_strings).expect("expands");
    assert_eq!(expanded.apps[0].asset.as_deref(), Some("x86_64-setup.exe"));
    assert_eq!(expanded.apps[0].silent_args.as_deref(), Some("/S $LITERAL"));
    assert_eq!(
        expanded.apps[0]
            .assets
            .get("windows-x86_64")
            .map(String::as_str),
        Some("x86_64-setup.exe")
    );
    assert_eq!(
        expanded.apps[0].tag_prefix.as_deref(),
        Some("${OTHER}"),
        "expansion is single-pass"
    );
}

#[test]
fn reports_undefined_and_malformed_environment_variables() {
    let env = env_map(&[("KNOWN", "value")]);
    let env_strings = |name: &str| env(name).and_then(|value| value.into_string().ok());
    let undefined = super::parse_profile_text_for_tests(
        r#"
[[apps]]
name = "Krita"
provider = "github"
id = "owner/${MISSING}"
"#,
        &env_strings,
    )
    .expect_err("missing variable fails");
    match undefined {
        ProfileError::UndefinedEnv { variable, context } => {
            assert_eq!(variable, "MISSING");
            assert_eq!(context, "apps[0].id");
        }
        other => panic!("unexpected error: {other}"),
    }

    let unclosed = super::parse_profile_text_for_tests(
        r#"
[[apps]]
name = "Krita"
provider = "github"
id = "owner/${KNOWN"
"#,
        &env_strings,
    )
    .expect_err("unclosed variable fails");
    assert!(unclosed.to_string().contains("unclosed"));

    let invalid = super::parse_profile_text_for_tests(
        r#"
[[apps]]
name = "Krita"
provider = "github"
id = "owner/${1BAD}"
"#,
        &env_strings,
    )
    .expect_err("invalid name fails");
    assert!(invalid.to_string().contains("invalid variable name"));

    let empty = super::parse_profile_text_for_tests(
        r#"
[[apps]]
name = "Krita"
provider = "github"
id = "owner/${}"
"#,
        &env_strings,
    )
    .expect_err("empty name fails");
    assert!(empty.to_string().contains("invalid variable name"));
}

#[test]
fn dropin_errors_include_the_file_path() {
    let root = temp_dir("dropin-error");
    let path = root.join("apps.toml");
    write(&path, "apps = []\n");
    write(
        &root.join("apps.d").join("bad.toml"),
        r#"
[[apps]]
name = "Krita"
provider = "github"
id = "owner/${CHIPACABRA_TEST_UNSET_VARIABLE_XYZ}"
"#,
    );
    let error = Profile::load_with_diagnostics(&path).expect_err("dropin fails");
    let message = error.to_string();
    assert!(message.contains("bad.toml"));
    assert!(message.contains("CHIPACABRA_TEST_UNSET_VARIABLE_XYZ"));
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn expanding_a_dropin_uses_the_process_environment() {
    let root = temp_dir("dropin-env");
    let path = root.join("apps.toml");
    write(&path, "apps = []\n");
    // PATH is always set for a running process; no process-wide mutation needed.
    let sample = std::env::var("PATH").expect("PATH is set");
    write(
        &root.join("apps.d").join("env.toml"),
        r#"
[[apps]]
name = "Path tool"
provider = "github"
id = "owner/repo"
asset = "${PATH}"
"#,
    );
    let (profile, _) = Profile::load_with_diagnostics(&path).expect("loads");
    assert_eq!(profile.apps[0].asset.as_deref(), Some(sample.as_str()));
    std::fs::remove_dir_all(root).expect("temp cleans");
}

#[test]
fn saves_create_missing_parent_directories() {
    let root = temp_dir("save-parent");
    let path = root.join("config").join("chipacabra").join("apps.toml");
    let profile = minimal_profile();
    profile.save(&path).expect("saves");
    assert_eq!(Profile::load(&path).expect("loads"), profile);
    std::fs::remove_dir_all(root).expect("temp cleans");
}
