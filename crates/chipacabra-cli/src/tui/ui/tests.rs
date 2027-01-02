//! Render tests for wide 3-zone, narrow responsive, modals, themes and mouse hits.

use chipacabra_app::CheckResults;
use chipacabra_app::self_update::{FullUpdatePlan, GuiComponentUpdate};
use chipacabra_core::config::Profile;
use chipacabra_core::leftovers::{Leftover, LeftoverKind, LeftoverRisk};
use chipacabra_core::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};
use chipacabra_core::ops::UpToDateApp;
use chipacabra_core::self_update::{
    AvailableUpdate, GuiInstallKind, InstalledGui, ManifestAsset, ReleaseManifest,
};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;

use super::draw;
use crate::tui::app::App;
use crate::tui::model::{HitMap, HitTarget, ModalButtonId, Section, WorkerEvent};

fn update() -> AppUpdate {
    AppUpdate {
        app: InstalledApp {
            entry_id: EntryId::new("KDE.krita"),
            name: "Krita".to_owned(),
            publisher: Some("KDE".to_owned()),
            version: None,
            reported_versions: ReportedVersions::default(),
            source: InstallSource::WindowsRegistry,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta::default(),
        },
        package: "KDE.krita".to_owned(),
        available: "2.0".to_owned(),
        provider: "winget".to_owned(),
        source: None,
        current_released: None,
        available_released: None,
        release_notes: Some("New brushes".to_owned()),
        release_url: Some("https://example.org/krita".to_owned()),
        scope: Scope::Host,
        devel: false,
    }
}

fn ready_app() -> App {
    ready_app_with_updates(Vec::new())
}

fn ready_app_with_updates(extra_updates: Vec<AppUpdate>) -> App {
    let mut results = CheckResults::default();
    results.updates.push(update());
    results.updates.extend(extra_updates);
    results.leftovers.push(Leftover {
        id: "leftover:1".to_owned(),
        kind: LeftoverKind::OrphanedApp,
        name: "Orphan".to_owned(),
        detail: "files are gone".to_owned(),
        path: None,
        reason: "missing files".to_owned(),
        size_bytes: 1024,
        risk: LeftoverRisk::Safe,
        detail_message: None,
        reason_message: None,
    });
    results.up_to_date.push(UpToDateApp {
        app: InstalledApp {
            entry_id: EntryId::new("test:krita"),
            name: "Krita Stable".to_owned(),
            publisher: None,
            version: None,
            reported_versions: ReportedVersions::default(),
            source: InstallSource::MacApplication,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta::default(),
        },
        provider: "brew".to_owned(),
        source: Some("krita".to_owned()),
        newer_than_source: None,
    });
    let mut app = App::new(Profile::default(), std::path::PathBuf::from("apps.toml"));
    app.workers_enabled = false;
    app.set_test_locale_en();
    app.apply_event(WorkerEvent::Checked {
        generation: 0,
        result: Ok(results),
    });
    app
}

fn draw_text_sized(app: &App, width: u16, height: u16) -> (String, HitMap) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    let mut state = TableState::default();
    let mut hits = HitMap::default();
    terminal
        .draw(|frame| {
            let _ = draw(frame, app, &mut state, &mut hits);
        })
        .expect("frame draws");
    let text = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect();
    (text, hits)
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn inspector_shows_preflight_blockers_for_selected_update() {
    let mut app = ready_app();
    let update = app.results().updates[0].clone();
    app.set_preflight_blockers_for_test(
        &update,
        vec![chipacabra_core::blockers::Blocker {
            name: "krita.exe".to_owned(),
            pid: 4242,
        }],
    );
    let (text, _) = draw_text_sized(&app, 160, 48);
    assert!(text.contains("Blocking processes"));
    assert!(text.contains("krita.exe (pid 4242)"));
    assert!(text.contains("Close them and retry"));
}

#[test]
fn rail_footer_icons_use_the_canonical_ascii_style() {
    let app = ready_app();
    let (text, _) = draw_text_sized(&app, 140, 36);
    assert!(text.contains(" * Settings"));
    assert!(text.contains(" o Doctor"));
    assert!(text.contains(" < Undo"));
    assert!(!text.contains('\u{2699}'));
    assert!(!text.contains('\u{25cf}'));
}

#[test]
fn renders_wide_three_zone_layout_with_rail_and_inspector() {
    let app = ready_app();
    let (text, hits) = draw_text_sized(&app, 140, 36);
    assert!(text.contains("Chipacabra"));
    assert!(text.contains("Krita"));
    assert!(text.contains("2.0"));
    assert!(text.contains("winget"));
    assert!(text.contains("New brushes"));
    assert_ne!(hits.targets.len(), 0);
}

#[test]
fn empty_updates_with_provider_errors_do_not_claim_everything_is_current() {
    let mut results = CheckResults::default();
    results.errors.push("brew timed out".to_owned());
    let mut app = App::new(Profile::default(), std::path::PathBuf::from("apps.toml"));
    app.workers_enabled = false;
    app.set_test_locale_en();
    app.apply_event(WorkerEvent::Checked {
        generation: 0,
        result: Ok(results),
    });
    let (text, _) = draw_text_sized(&app, 140, 36);
    assert!(text.contains("No updates found"), "{text}");
    assert!(text.contains("1 provider(s) failed"), "{text}");
    assert!(!text.contains("Everything is up to date"), "{text}");
}

#[test]
fn wide_rail_fits_large_leftover_badge() {
    let mut results = CheckResults::default();
    results.leftovers.push(Leftover {
        id: "leftover:big".to_owned(),
        kind: LeftoverKind::OrphanedApp,
        name: "Big leftover".to_owned(),
        detail: "test leftover".to_owned(),
        path: None,
        reason: "test reason".to_owned(),
        size_bytes: 610 * 1024 * 1024,
        risk: LeftoverRisk::Safe,
        detail_message: None,
        reason_message: None,
    });
    let mut app = App::new(Profile::default(), std::path::PathBuf::from("apps.toml"));
    app.workers_enabled = false;
    app.set_test_locale_en();
    app.apply_event(WorkerEvent::Checked {
        generation: 0,
        result: Ok(results),
    });
    app.on_key(key(KeyCode::Char('4')));
    let (text, _) = draw_text_sized(&app, 140, 36);
    assert!(text.contains("610.0 MiB"));
}

#[test]
fn renders_narrow_80x24_layout_cleanly() {
    let mut app = ready_app();
    let (text, hits) = draw_text_sized(&app, 80, 24);
    assert!(text.contains("Krita"));
    assert!(
        hits.targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::Doctor))
    );
    assert!(
        hits.targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::Settings))
    );
    app.on_key(key(KeyCode::Char('n')));
    let (text, _) = draw_text_sized(&app, 80, 24);
    assert!(text.contains("Release notes"));
    assert!(text.contains("New brushes"));
}

#[test]
fn update_action_bar_exposes_uninstall_button() {
    let app = ready_app();
    let (_, hits) = draw_text_sized(&app, 140, 36);
    assert!(
        hits.targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::TertiaryAction))
    );
}

#[test]
fn renders_apps_cleanup_doctor_settings_and_help_modals() {
    let mut app = ready_app();
    app.on_key(key(KeyCode::Char('3')));
    let (text, _) = draw_text_sized(&app, 130, 32);
    assert!(text.contains("Krita Stable"));

    app.on_key(key(KeyCode::Char('5')));
    let (text, _) = draw_text_sized(&app, 130, 32);
    assert!(text.contains("Orphan"));

    app.on_key(key(KeyCode::Char(' ')));
    app.on_key(key(KeyCode::Char('u')));
    let (text, _) = draw_text_sized(&app, 130, 32);
    assert!(text.contains("Clean 1 leftover"));
    app.on_key(key(KeyCode::Esc));

    app.on_key(key(KeyCode::Char('d')));
    let (text, _) = draw_text_sized(&app, 130, 32);
    assert!(text.contains("Environment Diagnostics"));
    app.on_key(key(KeyCode::Esc));

    app.on_key(key(KeyCode::Char('s')));
    let (text, _) = draw_text_sized(&app, 130, 32);
    assert!(text.contains("Settings"));
    app.on_key(key(KeyCode::Esc));

    app.on_key(key(KeyCode::Char('?')));
    let (text, _) = draw_text_sized(&app, 130, 32);
    assert!(text.contains("Shortcuts"));
}

fn self_update() -> FullUpdatePlan {
    let manifest = ReleaseManifest {
        schema: 1,
        version: "9.9.0".to_owned(),
        published_at: Some("2026-12-27T00:00:00Z".to_owned()),
        assets: std::collections::BTreeMap::new(),
        gui_assets: std::collections::BTreeMap::new(),
    };
    FullUpdatePlan {
        version: "9.9.0".to_owned(),
        published_at: Some("2026-12-27T00:00:00Z".to_owned()),
        cli: Some(AvailableUpdate {
            manifest: manifest.clone(),
            asset: ManifestAsset {
                name: "cpc-9.9.0-x86_64.zip".to_owned(),
                url: "https://github.com/Xopoiii/Chipacabra/releases/download/v9.9.0/cpc.zip"
                    .to_owned(),
                sha256: "00".repeat(32),
                size: Some(2048),
            },
            target: "x86_64-pc-windows-msvc".to_owned(),
        }),
        gui: Some(GuiComponentUpdate {
            installed: InstalledGui {
                kind: GuiInstallKind::MacAppBundle,
                path: std::path::PathBuf::from("/Applications/Chipacabra.app"),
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
        }),
    }
}

#[test]
fn system_section_renders_only_system_updates_without_skip_or_uninstall() {
    let mut linux = update();
    linux.app.name = "Linux kernel".to_owned();
    linux.package = "linux".to_owned();
    linux.provider = "linux".to_owned();
    let mut app = ready_app_with_updates(vec![linux]);
    app.on_key(key(KeyCode::Char('2')));
    let (text, hits) = draw_text_sized(&app, 140, 36);
    assert!(text.contains("Linux kernel"));
    assert!(!text.contains("Krita"));
    assert!(text.contains("System"));
    assert!(
        hits.targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::PrimaryAction))
    );
    assert!(
        !hits
            .targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::SecondaryAction))
    );
    assert!(
        !hits
            .targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::TertiaryAction))
    );
    assert!(
        hits.targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::Nav(Section::System)))
    );
}

#[test]
fn available_self_update_shows_brand_badge_and_clickable_modal() {
    let mut app = ready_app();
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(
        self_update(),
    )))));
    let (text, hits) = draw_text_sized(&app, 140, 36);
    assert!(text.contains("v9.9.0"));
    assert!(
        !text.contains("press U"),
        "redundant workspace banner removed"
    );
    let badge_hit = hits
        .targets
        .iter()
        .find(|(_, target)| matches!(target, HitTarget::SelfUpdate))
        .expect("header update badge is clickable");
    assert!(
        badge_hit.0.y < 12,
        "update badge renders in top brand block, got y={}",
        badge_hit.0.y
    );

    app.on_key(key(KeyCode::Char('U')));
    let (text, modal_hits) = draw_text_sized(&app, 140, 36);
    assert!(text.contains("Chipacabra Update"));
    assert!(text.contains("9.9.0"));
    assert!(text.contains("Chipacabra GUI"));
    assert!(text.contains("cpc-9.9.0-x86_64.zip"));
    assert!(
        modal_hits
            .targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::ModalButton(ModalButtonId::Confirm)))
    );
    assert!(
        modal_hits
            .targets
            .iter()
            .any(|(_, target)| matches!(target, HitTarget::ModalButton(ModalButtonId::Cancel)))
    );
}

#[test]
fn hides_brand_badge_when_running_cli_has_no_update() {
    let mut app = ready_app();
    let mut gui_only = self_update();
    gui_only.version = env!("CARGO_PKG_VERSION").to_owned();
    gui_only.cli = None;
    app.apply_event(WorkerEvent::SelfUpdateChecked(Ok(Some(Box::new(gui_only)))));

    for (width, height) in [(140, 36), (140, 16), (80, 24)] {
        let (_, hits) = draw_text_sized(&app, width, height);
        assert!(
            !hits
                .targets
                .iter()
                .any(|(_, target)| matches!(target, HitTarget::SelfUpdate)),
            "header badge must stay hidden at {width}x{height} when cpc itself has no update"
        );
    }
}
