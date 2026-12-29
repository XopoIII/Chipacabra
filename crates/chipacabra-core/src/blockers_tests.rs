use std::path::PathBuf;

#[cfg(target_os = "macos")]
use super::parse_ps_output;
#[cfg(windows)]
use super::restart_manager_script;
use super::{BlockerTarget, blocker_target, is_shared_bin_dir, parse_ps_lines};
use crate::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};

#[cfg(target_os = "macos")]
#[test]
fn keeps_processes_inside_the_application_bundle() {
    let text = "\
  100 /Applications/Krita.app/Contents/MacOS/krita
  101 /Applications/Krita.app/Contents/Frameworks/helper
  102 /Applications/KritaOther.app/Contents/MacOS/krita
  103 /usr/bin/other
  104 /Applications/Krita.app
  105 /Applications/Krita.app/Contents/PlugIns/Finder.appex/Contents/MacOS/Finder
  106 /Applications/Krita.app/Contents/XPCServices/Helper.xpc/Contents/MacOS/Helper
";
    let target = BlockerTarget::Directory(PathBuf::from("/Applications/Krita.app"));
    let blockers = parse_ps_output(text, &target, 100);
    assert_eq!(
        blockers
            .iter()
            .map(|blocker| (blocker.pid, blocker.name.as_str()))
            .collect::<Vec<_>>(),
        vec![(101, "helper"), (104, "Krita.app")]
    );
}

#[cfg(target_os = "macos")]
#[test]
fn executable_target_never_matches_sibling_tools_in_shared_bin_dir() {
    let text = "\
  201 /Users/alice/.local/bin/claude
  202 /Users/alice/.local/bin/unrelated-daemon
  203 /opt/homebrew/bin/tmux
";
    let target = BlockerTarget::Executable(PathBuf::from("/Users/alice/.local/bin/claude"));
    let blockers = parse_ps_output(text, &target, 999);
    assert_eq!(
        blockers
            .iter()
            .map(|blocker| (blocker.pid, blocker.name.as_str()))
            .collect::<Vec<_>>(),
        vec![(201, "claude")]
    );
}

#[test]
fn scopes_cli_and_shared_bin_updates_to_single_executable() {
    assert!(is_shared_bin_dir(std::path::Path::new("/opt/homebrew/bin")));
    assert!(is_shared_bin_dir(std::path::Path::new(
        "/Users/alice/.local/bin"
    )));
    assert!(is_shared_bin_dir(std::path::Path::new(
        "/Users/alice/go/bin"
    )));
    assert!(!is_shared_bin_dir(std::path::Path::new(
        "/Applications/Krita.app"
    )));
    let update = AppUpdate {
        app: InstalledApp {
            entry_id: EntryId::new("cli:/users/alice/.local/bin/claude"),
            name: "claude".to_owned(),
            publisher: None,
            version: None,
            reported_versions: ReportedVersions::default(),
            source: InstallSource::CliTool,
            install: InstallInfo {
                location: Some(PathBuf::from("/Users/alice/.local/bin")),
                executable: Some(PathBuf::from("/Users/alice/.local/bin/claude")),
                exe: None,
            },
            uninstall: None,
            meta: AppMeta {
                cli: true,
                ..AppMeta::default()
            },
        },
        package: "claude".to_owned(),
        available: "2.0.0".to_owned(),
        provider: "cli".to_owned(),
        source: None,
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: Scope::Host,
        devel: false,
    };
    assert_eq!(
        blocker_target(&update),
        Some(BlockerTarget::Executable(PathBuf::from(
            "/Users/alice/.local/bin/claude"
        )))
    );
}

#[cfg(windows)]
#[test]
fn builds_a_restart_manager_script() {
    let dir_script = restart_manager_script(
        &BlockerTarget::Directory(PathBuf::from(r"C:\Program Files\Krita")),
        42,
    );
    assert!(dir_script.contains("RmStartSession"));
    assert!(dir_script.contains("RmRegisterResources"));
    assert!(dir_script.contains(r"C:\Program Files\Krita"));
    assert!(dir_script.contains("$selfPid = 42"));

    let exe_script = restart_manager_script(
        &BlockerTarget::Executable(PathBuf::from(r"C:\Users\alice\.cargo\bin\bat.exe")),
        42,
    );
    assert!(exe_script.contains(r"@('C:\Users\alice\.cargo\bin\bat.exe')"));
    assert!(!exe_script.contains("Get-ChildItem"));
}

#[test]
fn parses_windows_pid_name_lines() {
    let blockers = parse_ps_lines("123|krita\r\n456|explorer\r\n", 456);
    assert_eq!(blockers.len(), 1);
    assert_eq!(blockers[0].pid, 123);
    assert_eq!(blockers[0].name, "krita");
}
