use std::collections::BTreeMap;
use std::path::PathBuf;

use chipacabra_app::self_update::{
    FullInstallOutcome, FullUpdatePlan, GuiComponentUpdate, UpdateComponent, UpdateStage,
    UpdateStepEvent,
};
use chipacabra_core::self_update::{
    AvailableUpdate, GuiInstallKind, InstalledGui, ManifestAsset, ReleaseManifest,
};
use ratatui::crossterm::event::KeyCode;

use super::{key, ready_app};
use crate::tui::app::self_update::SelfUpdateModal;
use crate::tui::model::WorkerEvent;

use super::super::App;

fn assert_no_errors(app: &App) {
    let expected: &[String] = &[];
    assert_eq!(app.errors(), expected);
}

fn available_plan() -> FullUpdatePlan {
    let manifest = ReleaseManifest {
        schema: 1,
        version: "0.24.0".to_owned(),
        published_at: Some("2026-12-27T00:00:00Z".to_owned()),
        assets: BTreeMap::new(),
        gui_assets: BTreeMap::new(),
    };
    let cli = AvailableUpdate {
        manifest: manifest.clone(),
        asset: ManifestAsset {
            name: "cpc-0.24.0-x86_64.zip".to_owned(),
            url: "https://github.com/Xopoiii/Chipacabra/releases/download/v0.24.0/cpc.zip"
                .to_owned(),
            sha256: "00".repeat(32),
            size: Some(2048),
        },
        target: "x86_64-pc-windows-msvc".to_owned(),
    };
    let gui = GuiComponentUpdate {
        installed: InstalledGui {
            kind: GuiInstallKind::MacAppBundle,
            path: PathBuf::from("/Applications/Chipacabra.app"),
            version: Some("0.23.5".to_owned()),
        },
        update: AvailableUpdate {
            manifest,
            asset: ManifestAsset {
                name: "chipacabra-gui-aarch64-apple-darwin.app.tar.gz".to_owned(),
                url: "https://github.com/Xopoiii/Chipacabra/releases/download/v0.24.0/chipacabra-gui-aarch64-apple-darwin.app.tar.gz".to_owned(),
                sha256: "11".repeat(32),
                size: Some(4096),
            },
            target: "darwin-aarch64".to_owned(),
        },
    };
    FullUpdatePlan {
        version: "0.24.0".to_owned(),
        published_at: Some("2026-12-27T00:00:00Z".to_owned()),
        cli: Some(cli),
        gui: Some(gui),
    }
}

#[test]
fn automatic_check_error_is_only_logged() {
    let mut app = ready_app();
    app.apply_event(WorkerEvent::SelfUpdateChecked(Err("offline".to_owned())));
    assert_no_errors(&app);
    assert!(app.available_self_update().is_none());
    assert!(app.self_update_modal().is_none());
    assert!(
        app.log_lines
            .iter()
            .any(|line| line.contains("self-update check failed"))
    );
}

#[test]
fn available_update_is_cached_and_opens_from_settings() {
    let mut app = ready_app();
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(
        available_plan(),
    )))));
    assert_eq!(
        app.available_self_update().map(FullUpdatePlan::version),
        Some("0.24.0")
    );

    app.on_key(key(KeyCode::Char('s')));
    assert!(app.settings_modal().is_some());
    app.on_key(key(KeyCode::Enter));
    assert!(app.settings_modal().is_none(), "Settings closes");
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Available { plan }) if plan.version() == "0.24.0"
    ));
}

#[test]
fn manual_check_results_update_modal_state() {
    let mut app = ready_app();
    app.on_key(key(KeyCode::Char('U')));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Checking)
    ));
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(None)));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::UpToDate)
    ));
    app.apply_event(WorkerEvent::SelfUpdateChecked(Err(
        "bad signature".to_owned()
    )));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Error(message)) if message == "bad signature"
    ));
    app.on_key(key(KeyCode::Char('r')));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Checking)
    ));
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(
        available_plan(),
    )))));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Available { .. })
    ));
}

#[test]
fn install_transitions_through_steps_and_triggers_auto_restart() {
    let mut app = ready_app();
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(
        available_plan(),
    )))));
    app.on_key(key(KeyCode::Char('U')));
    app.on_key(key(KeyCode::Enter));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Updating(event))
            if event.component == UpdateComponent::Gui && event.step == 1 && event.total_steps == 2
    ));

    app.on_key(key(KeyCode::Esc));
    assert!(
        matches!(app.self_update_modal(), Some(SelfUpdateModal::Updating(_))),
        "busy modal ignores close"
    );

    app.apply_event(WorkerEvent::SelfUpdateProgress(UpdateStepEvent {
        component: UpdateComponent::Cli,
        stage: UpdateStage::Downloading {
            downloaded: 1024,
            total: Some(2048),
        },
        step: 2,
        total_steps: 2,
        version: "0.24.0".to_owned(),
    }));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Updating(event))
            if event.component == UpdateComponent::Cli && event.step == 2
    ));

    app.apply_event(WorkerEvent::SelfUpdateInstalled(Ok(FullInstallOutcome {
        version: "0.24.0".to_owned(),
        cli_updated: true,
        gui_updated: true,
    })));
    assert!(app.available_self_update().is_none());
    assert!(app.should_restart());
    assert!(app.should_quit());
}

#[test]
fn gui_only_update_stays_open_without_restarting_tui() {
    let mut app = ready_app();
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(
        available_plan(),
    )))));
    app.on_key(key(KeyCode::Char('U')));
    app.on_key(key(KeyCode::Enter));
    app.apply_event(WorkerEvent::SelfUpdateInstalled(Ok(FullInstallOutcome {
        version: "0.24.0".to_owned(),
        cli_updated: false,
        gui_updated: true,
    })));
    assert!(!app.should_restart());
    assert!(!app.should_quit());
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Installed { outcome }) if outcome.gui_updated
    ));
}

#[test]
fn install_error_is_shown_in_modal_and_close_works_afterwards() {
    let mut app = ready_app();
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(
        available_plan(),
    )))));
    app.on_key(key(KeyCode::Char('U')));
    app.on_key(key(KeyCode::Char('i')));
    app.apply_event(WorkerEvent::SelfUpdateInstalled(Err(
        "checksum mismatch".to_owned()
    )));
    assert!(matches!(
        app.self_update_modal(),
        Some(SelfUpdateModal::Error(message)) if message == "checksum mismatch"
    ));
    assert_no_errors(&app);
    app.on_key(key(KeyCode::Esc));
    assert!(app.self_update_modal().is_none());
}
