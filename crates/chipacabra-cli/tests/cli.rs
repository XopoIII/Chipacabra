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
    assert!(version.status.success());
    let text = String::from_utf8_lossy(&version.stdout);
    assert!(text.contains("cpc"));

    let help = cpc(&["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for command in ["clean", "maintenance", "uninstall", "quarantine", "tui"] {
        assert!(text.contains(command), "help mentions {command}");
    }
}

#[test]
fn help_describes_new_cleanup_commands() {
    for command in ["clean", "maintenance", "uninstall"] {
        let help = cpc(&[command, "--help"]);
        assert!(help.status.success(), "{command} --help succeeds");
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
        assert!(help.status.success(), "{command} --help succeeds");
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
        assert!(output.status.success(), "completions {shell} succeeds");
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
fn json_commands_use_versioned_envelope() {
    for command in ["history", "quarantine"] {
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
