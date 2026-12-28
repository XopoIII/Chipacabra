use std::path::Path;

use super::{
    file_stem, is_ignored_name, is_managed_path, is_scan_dir, is_system_dir,
    is_versioned_self_managed, scan_dirs,
};

#[test]
fn scans_standalone_cli_and_probes_its_version() {
    let dir = std::env::temp_dir()
        .join(format!("chipacabra-cli-scan-{}", std::process::id()))
        .join("bin");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    #[cfg(windows)]
    let codex_path = dir.join("codex.cmd");
    #[cfg(windows)]
    std::fs::write(&codex_path, "@echo off\r\necho codex-cli 0.50.0\r\n").expect("write shim");
    #[cfg(windows)]
    let agy_path = dir.join("agy.cmd");
    #[cfg(windows)]
    std::fs::write(&agy_path, "@echo off\r\necho 1.6.4\r\n").expect("write agy shim");
    #[cfg(not(windows))]
    let codex_path = dir.join("codex");
    #[cfg(not(windows))]
    let agy_path = dir.join("agy");
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::write(&codex_path, "#!/bin/sh\necho codex-cli 0.50.0\n").expect("write script");
        std::fs::set_permissions(&codex_path, std::fs::Permissions::from_mode(0o755))
            .expect("chmod");
        std::fs::write(&agy_path, "#!/bin/sh\necho 1.6.4\n").expect("write agy");
        std::fs::set_permissions(&agy_path, std::fs::Permissions::from_mode(0o755))
            .expect("chmod agy");
    }
    let apps = scan_dirs(std::slice::from_ref(&dir));
    let _ = std::fs::remove_dir_all(&dir);
    let codex = apps
        .iter()
        .find(|app| app.name == "Codex CLI")
        .expect("codex app");
    assert!(codex.meta.cli);
    assert_eq!(
        codex.version.as_ref().map(ToString::to_string),
        Some("0.50.0".to_owned())
    );
    assert!(codex.install.executable.is_some());

    let agy = apps
        .iter()
        .find(|app| app.name == "Antigravity CLI")
        .expect("agy app");
    assert!(agy.meta.cli);
    assert_eq!(
        agy.version.as_ref().map(ToString::to_string),
        Some("1.6.4".to_owned())
    );
}

#[test]
fn keeps_third_party_antigravity_distinct_from_agy() {
    let dir = std::env::temp_dir()
        .join(format!("chipacabra-cli-antigravity-{}", std::process::id()))
        .join("bin");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    #[cfg(windows)]
    {
        std::fs::write(dir.join("agy.cmd"), "@echo off\r\necho 1.6.4\r\n").expect("write agy shim");
        std::fs::write(
            dir.join("antigravity.cmd"),
            "@echo off\r\necho antigravity 1.0.82\r\n",
        )
        .expect("write antigravity shim");
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let agy = dir.join("agy");
        std::fs::write(&agy, "#!/bin/sh\necho 1.6.4\n").expect("write agy");
        std::fs::set_permissions(&agy, std::fs::Permissions::from_mode(0o755)).expect("chmod agy");
        let antigravity = dir.join("antigravity");
        std::fs::write(&antigravity, "#!/bin/sh\necho antigravity 1.0.82\n")
            .expect("write antigravity");
        std::fs::set_permissions(&antigravity, std::fs::Permissions::from_mode(0o755))
            .expect("chmod antigravity");
    }
    let apps = scan_dirs(std::slice::from_ref(&dir));
    let _ = std::fs::remove_dir_all(&dir);

    let agy = apps
        .iter()
        .find(|app| app.name == "Antigravity CLI")
        .expect("agy app");
    assert_eq!(crate::cli::direct_cli_id_for_app(agy), Some("agy"));

    let foreign = apps
        .iter()
        .find(|app| app.name == "antigravity")
        .expect("antigravity app");
    assert_eq!(
        foreign.version.as_ref().map(ToString::to_string),
        Some("1.0.82".to_owned())
    );
    assert_eq!(crate::cli::direct_cli_id_for_app(foreign), None);
    assert_eq!(crate::cli::known_repo_for_app(foreign), None);
    assert!(!crate::cli::is_known_managed(foreign));
}

#[test]
fn strips_windows_executable_extensions() {
    if cfg!(windows) {
        assert_eq!(
            file_stem(Path::new(r"C:\bin\codex.cmd")).as_deref(),
            Some("codex")
        );
        assert_eq!(
            file_stem(Path::new(r"C:\bin\codex.exe")).as_deref(),
            Some("codex")
        );
    } else {
        assert_eq!(
            file_stem(Path::new("/usr/local/bin/codex")).as_deref(),
            Some("codex")
        );
    }
}

#[test]
fn skips_managed_and_system_locations() {
    assert!(is_managed_path(Path::new(
        "/opt/homebrew/Cellar/codex/0.1/bin/codex"
    )));
    assert!(is_managed_path(Path::new("/opt/homebrew/bin")));
    assert!(is_managed_path(Path::new(
        "/Applications/Zed.app/Contents/MacOS/cli"
    )));
    assert!(is_managed_path(Path::new(
        "/Library/OpenSC/bin/cardos-tool"
    )));
    assert!(is_managed_path(Path::new("/Users/me/.rokit/bin/rojo")));
    assert!(is_managed_path(Path::new(
        "/Users/me/.gemini/antigravity-cli/bin/agentapi"
    )));
    assert!(is_managed_path(Path::new(
        r"C:\Users\me\AppData\Local\Microsoft\WinGet\Packages\Gyan.FFmpeg_8wekyb3d8bbwe\ffmpeg-9.1\bin\ffmpeg.exe"
    )));
    assert!(is_managed_path(Path::new(
        r"C:\Users\me\AppData\Local\Microsoft\WinGet\Links\protoc.exe"
    )));
    assert!(is_managed_path(Path::new(
        "/usr/lib/node_modules/@openai/codex/bin/codex.js"
    )));
    assert!(!is_managed_path(Path::new("/home/user/.local/bin/codex")));
    assert!(is_versioned_self_managed(Path::new(
        "/Users/me/.codex/packages/standalone/releases/0.180.0/bin/codex"
    )));
    assert!(is_versioned_self_managed(Path::new(
        "/Users/me/.local/share/claude/versions/2.1.358"
    )));
    assert!(!is_versioned_self_managed(Path::new(
        "/Users/me/.local/bin/agy"
    )));
    assert!(is_ignored_name("codex-code-mode-host"));
    assert!(is_ignored_name("chai.previous"));
    assert!(is_ignored_name("opensc-uninstall"));
    assert!(is_ignored_name("cargo-clippy"));
    assert!(is_ignored_name("rustup"));
    assert!(is_ignored_name("unins000"));
    assert!(is_ignored_name("uninstaller"));
    assert!(is_ignored_name("setup-x64"));
    assert!(is_ignored_name("updater"));
    if cfg!(unix) {
        assert!(is_system_dir(Path::new("/usr/bin")));
        assert!(is_system_dir(Path::new("/Library/Apple/usr/bin")));
        assert!(is_system_dir(Path::new(
            "/var/run/com.apple.security.cryptexd/codex.system/bootstrap/usr/bin"
        )));
        assert!(!is_system_dir(Path::new("/usr/local/bin")));
        assert!(!is_scan_dir(Path::new("/opt/homebrew/bin")));
        assert!(!is_scan_dir(Path::new(
            "/Users/me/.gemini/antigravity-cli/bin"
        )));
        assert!(is_scan_dir(Path::new("/Users/me/.local/bin")));
    }
    if cfg!(windows) {
        assert!(!is_scan_dir(Path::new(
            r"C:\Program Files\Microsoft MPI\Bin"
        )));
        assert!(!is_scan_dir(Path::new(r"C:\Windows\system32")));
        assert!(!is_scan_dir(Path::new(
            r"C:\Users\me\AppData\Local\Microsoft\WindowsApps"
        )));
        assert!(!is_scan_dir(Path::new(
            r"C:\Users\me\AppData\Local\Programs\Zed\bin"
        )));
        assert!(!is_scan_dir(Path::new(
            r"C:\Users\me\AppData\Local\Chipacabra\bin"
        )));
        assert!(is_scan_dir(Path::new(r"C:\Users\me\.local\bin")));
        assert!(is_scan_dir(Path::new(r"C:\Users\me\.antigravity\bin")));
        assert!(is_scan_dir(Path::new(
            r"C:\Users\me\AppData\Local\Programs\Python\Python314\Scripts"
        )));
    }
}

#[cfg(unix)]
#[test]
fn detects_ruby_gem_binstubs() {
    use super::is_ruby_gem_binstub;
    let dir = std::env::temp_dir().join(format!("chipacabra-gem-stub-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let stub = dir.join("rake");
    std::fs::write(
        &stub,
        "#!/usr/bin/ruby\nload Gem.activate_bin_path('rake', 'rake', '>= 0')\n",
    )
    .expect("write stub");
    let normal = dir.join("tool");
    std::fs::write(&normal, "#!/bin/sh\necho 1.0.0\n").expect("write normal");
    assert!(is_ruby_gem_binstub(&stub));
    assert!(!is_ruby_gem_binstub(&normal));
    let _ = std::fs::remove_dir_all(&dir);
}
