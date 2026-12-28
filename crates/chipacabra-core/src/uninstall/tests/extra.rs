use super::*;

#[test]
fn refuses_to_uninstall_running_installation() {
    let root = temp_root("self");
    let env = env_for(&root);
    let current = std::env::current_exe().expect("current exe");
    let parent = current.parent().expect("parent");
    let entry = app("Chipacabra", Some(parent), None);
    let error = uninstall_in(&entry, &env, &mut FakeSystem::default())
        .expect_err("self-uninstall must be refused");
    assert!(matches!(error, UninstallError::SelfUninstall));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn registry_delete_failure_becomes_a_warning() {
    let root = temp_root("keyfail");
    let env = env_for(&root);
    let key = r"HKCU\Software\Vendor\App";
    let entry = app("App", None, Some(info(Some("remove.exe"), key)));
    let mut system = FakeSystem {
        key_exists: true,
        delete_ok: false,
        export_ok: true,
        ..FakeSystem::default()
    };
    let outcome = uninstall_in(&entry, &env, &mut system).expect("runs");
    assert_eq!(outcome.removed_registry_keys, Vec::<String>::new());
    assert_eq!(outcome.warnings.len(), 1);
    assert!(outcome.warnings[0].contains("denied"));
    std::fs::remove_dir_all(root).expect("temp cleans up");
}

#[test]
fn registry_export_failure_keeps_the_key() {
    let root = temp_root("keyexportfail");
    let env = env_for(&root);
    let key = r"HKCU\Software\Vendor\App";
    let entry = app("App", None, Some(info(Some("remove.exe"), key)));
    let mut system = FakeSystem {
        key_exists: true,
        delete_ok: true,
        export_ok: false,
        ..FakeSystem::default()
    };
    let outcome = uninstall_in(&entry, &env, &mut system).expect("runs");
    assert_eq!(outcome.removed_registry_keys, Vec::<String>::new());
    assert!(
        outcome
            .kept_paths
            .iter()
            .any(|path| path.to_string_lossy() == key),
        "key should be reported as kept"
    );
    assert!(
        outcome
            .warnings
            .iter()
            .any(|warning| warning.contains("cannot back up registry key"))
    );
    assert!(
        !system
            .calls
            .iter()
            .any(|call| call.1.first().map(String::as_str) == Some("delete")),
        "registry key must not be deleted without a backup"
    );
    std::fs::remove_dir_all(root).expect("temp cleans up");
}

#[test]
fn missing_quarantine_session_keeps_user_files() {
    let root = temp_root("nosession");
    let env = env_for(&root);
    let install_dir = root.join("LocalPrograms").join("Portable");
    write_file(&install_dir.join("portable.exe"), "exe");
    let entry = app("Portable", Some(&install_dir), None);
    let mut system = FakeSystem::default();
    let mut no_session = None;
    let outcome = super::super::uninstall_in_with(&entry, &env, &mut system, &mut no_session)
        .expect("uninstall runs without deleting");
    assert!(install_dir.exists(), "file must stay without quarantine");
    assert_eq!(outcome.removed_paths, Vec::<PathBuf>::new());
    assert!(outcome.kept_paths.contains(&install_dir));
    assert!(
        outcome
            .warnings
            .iter()
            .any(|warning| warning.contains("quarantine is unavailable"))
    );
    std::fs::remove_dir_all(root).expect("temp cleans up");
}

#[test]
fn missing_registry_key_is_not_deleted_again() {
    let root = temp_root("nokey");
    let env = env_for(&root);
    let key = r"HKCU\Software\Vendor\App";
    let entry = app("App", None, Some(info(Some("remove.exe"), key)));
    let mut system = FakeSystem {
        key_exists: false,
        ..FakeSystem::default()
    };
    let outcome = uninstall_in(&entry, &env, &mut system).expect("runs");
    assert_eq!(outcome.removed_registry_keys, Vec::<String>::new());
    assert_eq!(system.calls.len(), 2);
    assert_eq!(system.calls[1].1[0], "query");
    std::fs::remove_dir_all(root).expect("temp cleans up");
}

#[test]
fn removes_only_cli_executable_without_its_bin_directory() {
    let root = temp_root("cli");
    let env = env_for(&root);
    let bin = root.join(".local").join("bin");
    let executable = bin.join("claude.exe");
    write_file(&executable, "binary");
    let mut entry = app("Claude Code", Some(&bin), None);
    entry.source = InstallSource::CliTool;
    entry.install.executable = Some(executable.clone());
    entry.meta.cli = true;
    let mut system = FakeSystem::default();
    let outcome = uninstall_in(&entry, &env, &mut system).expect("cli uninstall");
    assert_eq!(
        outcome.removed_paths,
        std::slice::from_ref(&executable),
        "only the executable should be removed"
    );
    assert_eq!(outcome.kept_paths, Vec::<PathBuf>::new());
    assert_eq!(outcome.warnings, Vec::<String>::new());
    assert!(!executable.exists());
    assert!(bin.is_dir());
    assert_eq!(system.calls.len(), 0);
    std::fs::remove_dir_all(root).expect("temp cleans up");
}

#[test]
fn rejects_cli_without_installed_executable() {
    let root = temp_root("cli-missing");
    let env = env_for(&root);
    let mut entry = app("Claude Code", None, None);
    entry.source = InstallSource::CliTool;
    entry.meta.cli = true;
    let mut system = FakeSystem::default();
    let error = uninstall_in(&entry, &env, &mut system).expect_err("unsupported");
    assert!(matches!(
        error,
        UninstallError::Unsupported(ref name) if name == "Claude Code"
    ));
    std::fs::remove_dir_all(root).expect("temp cleans up");
}
