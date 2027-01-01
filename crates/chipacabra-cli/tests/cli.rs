//! Basic integration checks for the `cpc` binary.

use std::process::Command;

#[expect(clippy::expect_used, reason = "integration test helper")]
fn cpc(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cpc"))
        .args(args)
        .output()
        .expect("cpc runs")
}

#[test]
fn version_and_help_succeed() {
    let version = cpc(&["--version"]);
    assert!(
        version.status.success(),
        "version succeeds: {}",
        String::from_utf8_lossy(&version.stderr)
    );
    let text = String::from_utf8_lossy(&version.stdout);
    assert!(text.contains("cpc"));

    let help = cpc(&["--help"]);
    assert!(
        help.status.success(),
        "help succeeds: {}",
        String::from_utf8_lossy(&help.stderr)
    );
    let text = String::from_utf8_lossy(&help.stdout);
    for command in [
        "clean",
        "maintenance",
        "uninstall",
        "quarantine",
        "associations",
        "tui",
    ] {
        assert!(text.contains(command), "help mentions {command}");
    }
}

#[test]
fn help_describes_new_cleanup_commands() {
    for command in ["clean", "maintenance", "uninstall"] {
        let help = cpc(&[command, "--help"]);
        assert!(
            help.status.success(),
            "{command} --help succeeds: {}{}",
            String::from_utf8_lossy(&help.stdout),
            String::from_utf8_lossy(&help.stderr)
        );
        let text = String::from_utf8_lossy(&help.stdout);
        assert!(text.contains("--dry-run"), "{command} documents --dry-run");
        assert!(text.contains("--yes"), "{command} documents --yes");
        assert!(text.contains("--json"), "{command} documents --json");
    }
}

#[test]
fn help_documents_filters_batch_flags_and_output_commands() {
    for command in ["check", "upgrade", "maintenance"] {
        let help = cpc(&[command, "--help"]);
        assert!(
            help.status.success(),
            "{command} --help succeeds: {}{}",
            String::from_utf8_lossy(&help.stdout),
            String::from_utf8_lossy(&help.stderr)
        );
        let text = String::from_utf8_lossy(&help.stdout);
        for flag in ["--provider", "--only", "--exclude"] {
            assert!(text.contains(flag), "{command} documents {flag}");
        }
    }
    let help = cpc(&["upgrade", "--help"]);
    let text = String::from_utf8_lossy(&help.stdout);
    for flag in ["--yes", "--keep-going", "--stop-on-error"] {
        assert!(text.contains(flag), "upgrade documents {flag}");
    }
    let help = cpc(&["--help"]);
    let text = String::from_utf8_lossy(&help.stdout);
    for command in ["completions", "man"] {
        assert!(text.contains(command), "help mentions {command}");
    }
}

#[test]
fn completions_and_man_succeed() {
    for (shell, marker) in [
        ("bash", "_cpc"),
        ("zsh", "#compdef cpc"),
        ("fish", "complete -c cpc"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let output = cpc(&["completions", shell]);
        assert!(
            output.status.success(),
            "completions {shell} succeeds: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            text.contains(marker),
            "{shell} completion contains {marker}"
        );
    }
    let output = cpc(&["man"]);
    assert!(output.status.success(), "man succeeds");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains(".TH cpc 1"), "man has a cpc title");
    assert!(text.contains(".SH NAME"), "man has a NAME section");
}

#[test]
fn export_and_import_help_documents_formats_and_flags() {
    let export = cpc(&["export", "--help"]);
    assert!(
        export.status.success(),
        "export --help succeeds: {}{}",
        String::from_utf8_lossy(&export.stdout),
        String::from_utf8_lossy(&export.stderr)
    );
    let text = String::from_utf8_lossy(&export.stdout);
    for needle in ["--format", "json", "brewfile", "winget", "--output"] {
        assert!(text.contains(needle), "export help mentions {needle}");
    }
    let import = cpc(&["import", "--help"]);
    assert!(
        import.status.success(),
        "import --help succeeds: {}{}",
        String::from_utf8_lossy(&import.stdout),
        String::from_utf8_lossy(&import.stderr)
    );
    let text = String::from_utf8_lossy(&import.stdout);
    for needle in ["--format", "--dry-run", "--yes", "--json"] {
        assert!(text.contains(needle), "import help mentions {needle}");
    }
}

#[test]
fn import_preview_requires_yes_and_writes_main_profile() {
    let dir = std::env::temp_dir().join(format!("chipacabra-import-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let profile = dir.join("apps.toml");
    let fixture = dir.join("backup.json");
    std::fs::write(
        &fixture,
        r#"{
  "schema": "chipacabra.export.v1",
  "profile": {
    "apps": [
      {"name": "Krita", "provider": "github", "id": "KDE/krita"}
    ]
  },
  "installed": []
}"#,
    )
    .expect("fixture writes");
    let run = |extra: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cpc"));
        command.arg("--profile").arg(&profile);
        command.args(["import", "--format", "json"]).arg(&fixture);
        command.args(extra);
        command.output().expect("cpc runs")
    };

    let preview = run(&["--dry-run", "--json"]);
    assert!(preview.status.success(), "dry run succeeds");
    let value: serde_json::Value =
        serde_json::from_slice(&preview.stdout).expect("preview JSON parses");
    assert_eq!(value["schema"], "chipacabra.cli.v1");
    assert_eq!(value["command"], "import");
    assert_eq!(value["data"]["applied"], false);
    assert_eq!(value["data"]["plan"]["additions"][0]["id"], "KDE/krita");
    assert!(!profile.exists(), "dry run writes nothing");

    let refused = run(&[]);
    assert!(
        !refused.status.success(),
        "non-interactive import needs --yes"
    );
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(stderr.contains("--yes"), "error mentions --yes: {stderr}");
    assert!(!profile.exists(), "refused import writes nothing");

    let applied = run(&["--yes", "--json"]);
    assert!(applied.status.success(), "import applies");
    let value: serde_json::Value =
        serde_json::from_slice(&applied.stdout).expect("result JSON parses");
    assert_eq!(value["data"]["applied"], true);
    let saved = std::fs::read_to_string(&profile).expect("profile written");
    assert!(saved.contains("KDE/krita"), "profile has imported rule");
    assert!(saved.contains("Krita"), "profile has imported name");

    let repeated = run(&["--yes", "--json"]);
    assert!(repeated.status.success(), "repeat import succeeds");
    let value: serde_json::Value =
        serde_json::from_slice(&repeated.stdout).expect("repeat JSON parses");
    assert_eq!(value["data"]["applied"], false);
    assert_eq!(
        value["data"]["plan"]["unchanged"].as_array().map(Vec::len),
        Some(1)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn json_commands_use_versioned_envelope() {
    for command in ["history", "quarantine", "associations"] {
        let output = cpc(&[command, "--json"]);
        assert!(output.status.success(), "{command} --json succeeds");
        let value: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("JSON output parses");
        assert_eq!(value["schema"], "chipacabra.cli.v1");
        assert_eq!(value["command"], command);
        assert!(value.get("data").is_some(), "{command} has data");
    }
    let temp = std::env::temp_dir().join(format!("chipacabra-storage-json-{}", std::process::id()));
    std::fs::create_dir_all(&temp).expect("temp dir");
    let output = Command::new(env!("CARGO_BIN_EXE_cpc"))
        .args(["storage", "--json", "--limit", "1", "--path"])
        .arg(&temp)
        .output()
        .expect("cpc runs");
    let _ = std::fs::remove_dir_all(&temp);
    assert!(output.status.success(), "storage --json succeeds");
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("storage JSON parses");
    assert_eq!(value["schema"], "chipacabra.cli.v1");
    assert_eq!(value["command"], "storage");
    assert!(value["data"]["children"].is_array());
}
