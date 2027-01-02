//! Unit tests for GUI-parity TUI features, modals, concurrency and edge-case fixes.

use chipacabra_core::maintenance::{MaintenanceAction, MaintenancePath};
use chipacabra_core::model::{
    AppMeta, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, UninstallInfo,
};
use chipacabra_core::sync::{ConflictSide, RuleKey, SyncConflict};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::{key, ready_app, update};
use crate::tui::app::keys::edit_text_input;
use crate::tui::app::settings::SettingsSubMode;
use crate::tui::model::{
    CleanupSubTab, ModalButtonId, Phase, Section, StartupDeleteModal, WorkerEvent,
};

#[test]
fn pending_reboot_system_update_blocks_selection_and_install() {
    let mut app = ready_app();
    let mut staged = update("macOS 27.3.1", "macOS 27.3.1-26C91");
    staged.provider = "macos-update".to_owned();
    staged.source = Some(chipacabra_core::model::SOURCE_REBOOT_PENDING.to_owned());
    let mut available = update("macOS Tahoe 26.7.5", "macOS Tahoe 26.7.5-25G450");
    available.provider = "macos-update".to_owned();
    available.source = Some(chipacabra_core::model::SOURCE_REBOOT_REQUIRED.to_owned());
    app.results.updates = vec![staged, available];

    app.on_key(key(KeyCode::Char('2')));
    assert_eq!(app.section(), Section::System);
    app.on_key(key(KeyCode::Char(' ')));
    assert_eq!(app.selected_count(), 0);
    app.on_key(key(KeyCode::Char('u')));
    assert_eq!(app.phase(), Phase::Ready);
    assert!(app.status().contains("restart"));

    app.on_key(key(KeyCode::Char('a')));
    assert_eq!(app.selected_count(), 1);
    assert_eq!(
        app.selected_updates()[0].package,
        "macOS Tahoe 26.7.5-25G450"
    );
}

#[test]
fn timed_skip_modal_opens_navigates_and_saves_skip_until() {
    let path = super::learn::temp_profile("timed_skip");
    let mut app = ready_app();
    app.profile_path = path.clone();

    app.on_key(key(KeyCode::Char('i')));
    assert!(app.skip_modal().is_some());
    assert!(app.has_modal_open());

    app.on_key(key(KeyCode::Char('1')));
    assert!(app.skip_modal().is_none());
    assert_eq!(app.results().skipped.len(), 1);
    assert_eq!(app.results().updates.len(), 2);
    let _ = std::fs::remove_file(path);
}

#[test]
fn provider_filter_modal_supports_multi_select_and_persists_across_sections() {
    let mut app = ready_app();
    let mut brew = update("Ripgrep", "ripgrep");
    brew.provider = "brew".to_owned();
    let mut npm = update("Prettier", "prettier");
    npm.provider = "npm".to_owned();
    app.results.updates.push(brew);
    app.results.updates.push(npm);

    app.on_key(key(KeyCode::Char('p')));
    assert!(app.provider_filter_modal().is_some());
    assert!(app.has_modal_open());

    app.on_key(key(KeyCode::Down));
    app.on_key(key(KeyCode::Char(' ')));
    assert!(!app.provider_filters().is_empty());
    let selected_count = app.provider_filters().len();

    app.on_key(key(KeyCode::Esc));
    assert!(app.provider_filter_modal().is_none());
    app.on_key(key(KeyCode::Char('3')));
    assert_eq!(app.section(), Section::Apps);
    assert_eq!(app.provider_filters().len(), selected_count);
    app.on_key(key(KeyCode::Char('1')));
    assert_eq!(app.provider_filters().len(), selected_count);

    app.on_key(key(KeyCode::Char('p')));
    app.on_key(key(KeyCode::Char('c')));
    assert!(app.provider_filters().is_empty());
}

#[test]
fn non_blocking_section_switching_works_during_install_and_check() {
    let mut app = ready_app();
    app.on_key(key(KeyCode::Char(' ')));
    app.on_key(key(KeyCode::Char('u')));
    assert_eq!(app.phase(), Phase::Installing);

    app.on_key(key(KeyCode::Char('3')));
    assert_eq!(app.section(), Section::Apps);
    app.on_key(key(KeyCode::Char('6')));
    assert_eq!(app.section(), Section::Activity);

    app.on_key(key(KeyCode::Esc));
    app.apply_event(WorkerEvent::Finished(
        crate::tui::model::OperationResult::Install(chipacabra_app::InstallSummary {
            succeeded: 0,
            failed: 0,
            log_path: None,
            cancelled: true,
        }),
    ));
    assert_eq!(app.phase(), Phase::Ready);

    app.on_key(key(KeyCode::Char('1')));
    app.on_key(key(KeyCode::Char('r')));
    assert_eq!(app.phase(), Phase::Checking);
    app.on_key(key(KeyCode::Char('3')));
    assert_eq!(app.section(), Section::Apps);
    app.on_key(key(KeyCode::Esc));
    assert_eq!(app.phase(), Phase::Ready);
}

#[test]
fn stale_check_generation_events_are_ignored() {
    let mut app = ready_app();
    app.start_check();
    let stale_gen = app.check_generation.wrapping_sub(1);
    app.apply_event(WorkerEvent::HostProgress {
        generation: stale_gen,
        label: "stale".to_owned(),
        percent: 99,
    });
    assert_eq!(app.check_percent(), 0);
}

#[test]
fn maintenance_paths_modal_opens_and_confirms_single_path() {
    let mut app = ready_app();
    app.on_key(key(KeyCode::Char('5')));
    app.on_key(key(KeyCode::Right));
    assert_eq!(app.cleanup_sub_tab(), CleanupSubTab::Maintenance);
    app.maintenance_actions = vec![MaintenanceAction {
        id: "npm.cache".to_owned(),
        provider: "npm".to_owned(),
        target: None,
        kind: "cache".to_owned(),
        title_key: "maintenance.logs.title".to_owned(),
        description_key: "maintenance.logs.description".to_owned(),
        command: None,
        paths: vec!["/tmp/npm-cache".to_owned()],
        path_details: vec![MaintenancePath {
            path: "/tmp/npm-cache".to_owned(),
            size_bytes: 2048,
        }],
        size_bytes: Some(2048),
        requires_admin: false,
    }];
    app.on_key(key(KeyCode::Enter));
    assert!(app.maintenance_paths_modal().is_some());
    assert!(app.has_modal_open());

    app.on_key(key(KeyCode::Char('u')));
    assert!(app.confirm_state().is_some());
    app.on_key(key(KeyCode::Char('n')));
    assert!(app.confirm_state().is_none());
    app.on_key(key(KeyCode::Esc));
    assert!(app.maintenance_paths_modal().is_none());
}

#[test]
fn sync_conflicts_and_schedule_time_submodes_work() {
    let mut app = ready_app();
    app.on_key(key(KeyCode::Char('s')));
    let conflict = SyncConflict {
        key: RuleKey {
            name: "Krita".to_owned(),
            provider: "github".to_owned(),
            distro: None,
        },
        detail: "different asset filter".to_owned(),
    };
    if let Some(modal) = app.settings_modal.as_mut() {
        modal.mode = SettingsSubMode::SyncConflicts {
            conflicts: vec![conflict],
            choices: vec![ConflictSide::Local],
            cursor: 0,
        };
    }
    app.on_key(key(KeyCode::Char('r')));
    if let Some(modal) = app.settings_modal()
        && let SettingsSubMode::SyncConflicts { choices, .. } = &modal.mode
    {
        assert_eq!(choices[0], ConflictSide::Remote);
    } else {
        panic!("expected SyncConflicts mode");
    }
    app.on_key(key(KeyCode::Char('L')));
    if let Some(modal) = app.settings_modal()
        && let SettingsSubMode::SyncConflicts { choices, .. } = &modal.mode
    {
        assert_eq!(choices[0], ConflictSide::Local);
    }

    if let Some(modal) = app.settings_modal.as_mut() {
        modal.mode = SettingsSubMode::ScheduleTime {
            mode: chipacabra_core::automation::ScheduleMode::Notify,
            input: "99:99".to_owned(),
            error: None,
        };
    }
    app.on_key(key(KeyCode::Enter));
    if let Some(modal) = app.settings_modal()
        && let SettingsSubMode::ScheduleTime { error, .. } = &modal.mode
    {
        assert!(error.is_some(), "invalid HH:MM should set an inline error");
    } else {
        panic!("expected ScheduleTime mode to stay open on invalid time");
    }
}

#[test]
fn startup_delete_modal_guards_unlinked_uninstall_and_tracks_has_modal_open() {
    let mut app = ready_app();
    app.startup_delete_modal = Some(StartupDeleteModal {
        entry_id: "svc:test".to_owned(),
        name: "MyService".to_owned(),
        clean_related: false,
        linked_name: None,
        linked_key: None,
        uninstall_app: false,
        service_warning: true,
    });
    assert!(app.has_modal_open());

    app.on_startup_delete_button(ModalButtonId::Tertiary);
    assert!(app.startup_delete_modal().is_some());
    assert!(app.uninstall_modal().is_none());

    app.on_key(key(KeyCode::Esc));
    assert!(app.startup_delete_modal().is_none());
}

#[test]
fn unmanaged_app_with_uninstall_cmd_is_uninstallable() {
    let mut app = ready_app();
    app.results.unmanaged.push(InstalledApp {
        entry_id: EntryId::new("u:foo"),
        name: "FooApp".to_owned(),
        publisher: None,
        version: None,
        reported_versions: ReportedVersions::default(),
        source: InstallSource::WindowsRegistry,
        install: InstallInfo::default(),
        uninstall: Some(UninstallInfo {
            key: "HKCU\\Uninstall\\FooApp".to_owned(),
            command: "msiexec /x {1234}".to_owned(),
            quiet_command: None,
            product_code: None,
        }),
        meta: AppMeta::default(),
    });
    app.on_key(key(KeyCode::Char('3')));
    let rows = app.apps_visible();
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].managed());
    assert!(rows[0].uninstallable());
    let key_str = rows[0].key.as_deref().expect("unmanaged uninstall key");
    assert!(
        app.results().find_target(key_str).is_some(),
        "CheckResults::find_target must resolve unmanaged keys"
    );
}

#[test]
fn edit_text_input_supports_ctrl_u_ctrl_w_and_ignores_other_ctrl_shortcuts() {
    let mut text = "hello world".to_owned();
    assert!(edit_text_input(
        &mut text,
        KeyEvent::new_with_kind(
            KeyCode::Char('w'),
            KeyModifiers::CONTROL,
            KeyEventKind::Press
        ),
    ));
    assert_eq!(text, "hello ");

    assert!(!edit_text_input(
        &mut text,
        KeyEvent::new_with_kind(
            KeyCode::Char('a'),
            KeyModifiers::CONTROL,
            KeyEventKind::Press
        ),
    ));
    assert_eq!(text, "hello ");

    assert!(edit_text_input(
        &mut text,
        KeyEvent::new_with_kind(
            KeyCode::Char('u'),
            KeyModifiers::CONTROL,
            KeyEventKind::Press
        ),
    ));
    assert_eq!(text, "");
}
