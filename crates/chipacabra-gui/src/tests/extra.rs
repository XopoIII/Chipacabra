use super::*;

#[test]
fn resolves_and_removes_unmanaged_uninstall_targets() {
    let state = AppState::default();
    let check_id = state.next_check_id().expect("check id");
    let mut app = update("Loose", "loose", Some("1.0"), "1.0").app;
    app.uninstall = Some(chipacabra_core::model::UninstallInfo {
        key: r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Loose".to_owned(),
        product_code: None,
        command: r#""C:\Program Files\Loose\unins000.exe""#.to_owned(),
        quiet_command: None,
    });
    let key = chipacabra_app::keys::unmanaged_key(app.entry_id.as_str());
    state
        .replace_results(check_id, Vec::new(), Vec::new(), Vec::new(), vec![app])
        .expect("replace");
    let found = state
        .find_uninstall_target(&key)
        .expect("finds unmanaged target");
    assert_eq!(found.app.name, "Loose");
    assert_eq!(found.provider, "unmanaged");
    state
        .remove_uninstalled(&key)
        .expect("removes unmanaged target");
    assert!(state.find_uninstall_target(&key).is_err());
}

#[test]
fn ignores_local_profile_beside_the_gui_executable() {
    let root = std::env::temp_dir().join(format!("chipacabra-gui-profile-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let install = root.join("install");
    let project = root.join("project");
    std::fs::create_dir_all(&install).expect("install dir");
    std::fs::create_dir_all(&project).expect("project dir");
    let exe = install.join("chipacabra-gui.exe");
    assert!(crate::local_profile_is_beside_executable(
        &install.join("apps.toml"),
        Some(&exe)
    ));
    assert!(!crate::local_profile_is_beside_executable(
        &project.join("apps.toml"),
        Some(&exe)
    ));
    assert!(!crate::local_profile_is_beside_executable(
        &install.join("apps.toml"),
        None
    ));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn restart_command_relaunches_appimage_without_the_first_argument() {
    let command = crate::self_update_restart::restart_command(
        std::path::Path::new("/opt/chipacabra/Chipacabra-x86_64.AppImage"),
        &[
            std::ffi::OsString::from("chipacabra"),
            std::ffi::OsString::from("--background"),
        ],
    );
    assert_eq!(
        command.get_program(),
        "/opt/chipacabra/Chipacabra-x86_64.AppImage"
    );
    let args: Vec<_> = command.get_args().collect();
    assert_eq!(args, [std::ffi::OsStr::new("--background")]);
}

#[test]
fn validates_external_urls_strictly() {
    assert_eq!(
        crate::shell::validate_external_url("https://github.com/zed-industries/zed/releases"),
        Ok("https://github.com/zed-industries/zed/releases")
    );
    assert!(crate::shell::validate_external_url("file:///etc/passwd").is_err());
    assert!(crate::shell::validate_external_url("https://example.com/a b").is_err());
    assert!(crate::shell::validate_external_url("javascript:alert(1)").is_err());
}

#[test]
fn migrates_legacy_gui_profile_without_overwriting_existing_xdg() {
    let root = std::env::temp_dir().join(format!("chipacabra-gui-migrate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let legacy = root.join("legacy").join("apps.toml");
    let target = root.join("xdg").join("chipacabra").join("apps.toml");
    std::fs::create_dir_all(legacy.parent().expect("legacy parent")).expect("legacy dir");
    std::fs::write(
        &legacy,
        "[[apps]]\nname = \"Legacy\"\nprovider = \"github\"\nid = \"a/b\"\n",
    )
    .expect("legacy writes");

    crate::migrate_legacy_profile(&legacy, &target);
    assert!(legacy.is_file(), "legacy copy stays intact for rollback");
    assert_eq!(
        std::fs::read_to_string(&target).expect("target copied"),
        std::fs::read_to_string(&legacy).expect("legacy reads")
    );

    std::fs::write(&target, "apps = []\n").expect("target overwritten");
    crate::migrate_legacy_profile(&legacy, &target);
    assert_eq!(
        std::fs::read_to_string(&target).expect("target preserved"),
        "apps = []\n"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn app_state_tracks_system_results_with_independent_generation() {
    let state = AppState::default();
    let app_check = state.next_check_id().expect("app check id");
    let system_check = state.next_system_check_id().expect("system check id");
    state
        .replace_results(
            app_check,
            vec![update("7-Zip", "7zip.7zip", Some("1"), "2")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("app results replace");
    let mut system = update("Security Update", "KB1", Some("1"), "2");
    system.provider = "windows-update".to_owned();
    assert_eq!(
        state
            .replace_system_results(system_check, vec![system.clone()], Vec::new())
            .expect("system results replace"),
        Some(1)
    );
    assert_eq!(state.total_update_count(), 2);
    let stale_system = state.next_system_check_id().expect("new system check id");
    assert_ne!(system_check, stale_system);
    assert_eq!(
        state
            .replace_system_results(system_check, Vec::new(), Vec::new())
            .expect("stale system results ignored"),
        None
    );
    assert_eq!(
        state
            .replace_system_results(stale_system, Vec::new(), Vec::new())
            .expect("current system results clear"),
        Some(0)
    );
    assert_eq!(state.total_update_count(), 1);
    assert_eq!(
        state
            .remove_uninstalled("windows-update:KB1")
            .expect("remove counts remaining"),
        1
    );
}
