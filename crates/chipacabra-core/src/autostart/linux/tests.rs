//! Unit tests for Linux autostart scanning and XDG override precedence.

use super::{StartupScope, StartupState, scan_xdg_in};

#[test]
fn user_xdg_override_takes_precedence_over_system_entry() {
    let root =
        std::env::temp_dir().join(format!("chipacabra-xdg-precedence-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let user_dir = root.join("user-autostart");
    let sys_dir = root.join("sys-autostart");
    std::fs::create_dir_all(&user_dir).expect("create user dir");
    std::fs::create_dir_all(&sys_dir).expect("create system dir");

    std::fs::write(
        sys_dir.join("shared.desktop"),
        "[Desktop Entry]\nName=Shared\nExec=/bin/true\n",
    )
    .expect("write system desktop");
    std::fs::write(
        user_dir.join("shared.desktop"),
        "[Desktop Entry]\nName=Shared\nExec=/bin/true\nHidden=true\n",
    )
    .expect("write user override");
    std::fs::write(
        sys_dir.join("sys-only.desktop"),
        "[Desktop Entry]\nName=SysOnly\nExec=/bin/true\n",
    )
    .expect("write system-only desktop");

    let entries = scan_xdg_in(&[
        (user_dir.clone(), StartupScope::User, false),
        (sys_dir.clone(), StartupScope::Machine, true),
    ]);
    assert_eq!(entries.len(), 2);

    let shared = entries
        .iter()
        .find(|entry| entry.name == "Shared")
        .expect("shared entry");
    assert_eq!(shared.state, StartupState::Disabled);
    assert_eq!(shared.scope, StartupScope::User);
    assert!(shared.location.starts_with(&user_dir.display().to_string()));

    let sys_only = entries
        .iter()
        .find(|entry| entry.name == "SysOnly")
        .expect("sys-only entry");
    assert_eq!(sys_only.state, StartupState::Enabled);
    assert_eq!(sys_only.scope, StartupScope::Machine);
    assert!(sys_only.system);

    let _ = std::fs::remove_dir_all(&root);
}
