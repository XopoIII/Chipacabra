//! Render and hitbox tests for responsive widths, new modals, and RU/EN localization.

use chipacabra_app::CheckResults;
use chipacabra_core::config::Profile;
use chipacabra_core::maintenance::{MaintenanceAction, MaintenancePath};
use chipacabra_core::model::{
    AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;

use super::draw;
use crate::tui::app::App;
use crate::tui::i18n::Locale;
use crate::tui::model::{HitMap, HitTarget, ModalButtonId, Section, WorkerEvent};
use crate::tui::theme::ThemeMode;

fn sample_update(name: &str, pkg: &str, provider: &str) -> AppUpdate {
    AppUpdate {
        app: InstalledApp {
            entry_id: EntryId::new(pkg),
            name: name.to_owned(),
            publisher: Some("Publisher".to_owned()),
            version: Some(chipacabra_core::version::AppVersion::parse("1.0.0")),
            reported_versions: ReportedVersions::default(),
            source: InstallSource::WindowsRegistry,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta::default(),
        },
        package: pkg.to_owned(),
        available: "2.0.0".to_owned(),
        provider: provider.to_owned(),
        source: None,
        current_released: None,
        available_released: None,
        release_notes: Some("Release highlights".to_owned()),
        release_url: Some("https://example.org".to_owned()),
        scope: Scope::Host,
        devel: false,
    }
}

fn demo_app(locale: Locale) -> App {
    let mut results = CheckResults::default();
    results
        .updates
        .push(sample_update("Krita", "KDE.krita", "winget"));
    results
        .updates
        .push(sample_update("Ripgrep", "BurntSushi/ripgrep", "github"));
    let mut app = App::new(Profile::default(), std::path::PathBuf::from("apps.toml"));
    app.workers_enabled = false;
    app.set_screenshot_theme_locale(ThemeMode::OneDark, locale);
    app.apply_event(WorkerEvent::Checked {
        generation: 0,
        result: Ok(results),
    });
    app
}

fn render(app: &App, width: u16, height: u16) -> (String, HitMap) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    let mut state = TableState::default();
    let mut hits = HitMap::default();
    terminal
        .draw(|frame| {
            let _ = draw(frame, app, &mut state, &mut hits);
        })
        .expect("draw succeeds");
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
fn responsive_80x24_fits_all_top_tabs_and_clips_hitboxes_inside_frame() {
    for locale in [Locale::EN, Locale::RU] {
        let app = demo_app(locale);
        let (_text, hits) = render(&app, 80, 24);
        for (rect, _) in &hits.targets {
            assert!(
                rect.x + rect.width <= 80 && rect.y + rect.height <= 24,
                "hitbox {rect:?} overflows 80x24 frame in {locale:?}"
            );
        }
        let tab_count = Section::ALL
            .iter()
            .filter(|sec| {
                hits.targets
                    .iter()
                    .any(|(_, target)| *target == HitTarget::Nav(**sec))
            })
            .count();
        assert_eq!(
            tab_count, 6,
            "all 6 tabs must be reachable at 80 cols in {locale:?}"
        );
    }
}

#[test]
fn skip_modal_and_provider_filter_modal_render_with_clickable_rows_and_buttons() {
    let mut app = demo_app(Locale::RU);
    app.on_key(key(KeyCode::Char('i')));
    let (text, hits) = render(&app, 100, 30);
    assert!(text.contains('7'));
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::ModalRow(0)))
    );
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::ModalButton(ModalButtonId::Confirm)))
    );
    app.on_key(key(KeyCode::Esc));

    app.on_key(key(KeyCode::Char('p')));
    let (_text, hits) = render(&app, 100, 30);
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::ModalRow(0)))
    );
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::ModalButton(ModalButtonId::Secondary)))
    );
}

#[test]
fn maintenance_paths_modal_renders_clickable_buttons_at_80x24() {
    let mut app = demo_app(Locale::EN);
    app.seed_screenshot_state(
        app.results().clone(),
        vec![MaintenanceAction {
            id: "npm.cache".to_owned(),
            provider: "npm".to_owned(),
            target: None,
            kind: "cache".to_owned(),
            title_key: "maintenance.logs.title".to_owned(),
            description_key: "maintenance.logs.description".to_owned(),
            command: None,
            paths: vec!["/tmp/npm".to_owned()],
            path_details: vec![MaintenancePath {
                path: "/tmp/npm".to_owned(),
                size_bytes: 4096,
            }],
            size_bytes: Some(4096),
            requires_admin: false,
        }],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    app.on_key(key(KeyCode::Char('5')));
    app.on_key(key(KeyCode::Right));
    app.on_key(key(KeyCode::Enter));
    let (text, hits) = render(&app, 80, 24);
    assert!(text.contains("/tmp/npm"));
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::ModalButton(ModalButtonId::Confirm)))
    );
}

#[test]
fn activity_section_renders_bottom_action_bar_buttons() {
    let mut app = demo_app(Locale::EN);
    app.on_key(key(KeyCode::Char('6')));
    let (_text, hits) = render(&app, 120, 30);
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::PrimaryAction))
    );
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::SecondaryAction))
    );
    // TertiaryAction ([e] Reveal log) appears once a session operation log exists
    app.apply_event(WorkerEvent::Finished(
        crate::tui::model::OperationResult::Install(chipacabra_app::InstallSummary {
            succeeded: 1,
            failed: 0,
            log_path: Some("/tmp/ops.log".to_owned()),
            cancelled: false,
        }),
    ));
    let (_text, hits) = render(&app, 120, 30);
    assert!(
        hits.targets
            .iter()
            .any(|(_, t)| matches!(t, HitTarget::TertiaryAction))
    );
}

#[test]
#[ignore = "run explicitly to export comprehensive TUI audit frames for visual verification"]
#[expect(
    clippy::too_many_lines,
    reason = "exports all sections, modals and responsive sizes for screenshot verification"
)]
fn export_tui_audit_frames() {
    use ratatui::style::{Color, Modifier};

    let out_path =
        std::env::var("TUI_AUDIT_OUT").expect("set TUI_AUDIT_OUT to destination JSON path");

    let color_hex = |color: Color, default_hex: &str| -> String {
        match color {
            Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
            Color::Reset => default_hex.to_owned(),
            Color::Black => "#181a1f".to_owned(),
            Color::Red | Color::LightRed => "#e06c75".to_owned(),
            Color::Green | Color::LightGreen => "#98c379".to_owned(),
            Color::Yellow | Color::LightYellow => "#e5c07b".to_owned(),
            Color::Blue | Color::LightBlue => "#61afef".to_owned(),
            Color::Magenta | Color::LightMagenta => "#c678dd".to_owned(),
            Color::Cyan | Color::LightCyan => "#56b6c2".to_owned(),
            Color::Gray => "#abb2bf".to_owned(),
            Color::DarkGray => "#5c6370".to_owned(),
            Color::White => "#d7dae0".to_owned(),
            Color::Indexed(idx) => format!("#{idx:02x}{idx:02x}{idx:02x}"),
        }
    };

    let snap = |app: &App, cols: u16, rows: u16| -> serde_json::Value {
        let mut terminal = Terminal::new(TestBackend::new(cols, rows)).expect("terminal");
        let mut state = TableState::default();
        let visible = app.visible_count();
        state.select((visible > 0).then_some(app.cursor().min(visible.saturating_sub(1))));
        let mut hits = HitMap::default();
        terminal
            .draw(|frame| {
                let _ = draw(frame, app, &mut state, &mut hits);
            })
            .expect("draw");
        let (default_fg, default_bg) = ("#abb2bf", "#21252b");
        let buf = terminal.backend().buffer();
        let mut lines = Vec::with_capacity(usize::from(rows));
        for y in 0..rows {
            let mut cells = Vec::new();
            let mut x = 0u16;
            while x < cols {
                let cell = &buf[(x, y)];
                let mut fg = color_hex(cell.fg, default_fg);
                let mut bg = color_hex(cell.bg, default_bg);
                if cell.modifier.contains(Modifier::REVERSED) {
                    std::mem::swap(&mut fg, &mut bg);
                }
                let sym = cell.symbol();
                let text = if sym.is_empty() { " " } else { sym };
                let width = crate::tui::format::display_width(text).max(1);
                cells.push(serde_json::json!({
                    "x": x, "w": width, "t": text, "fg": fg, "bg": bg,
                    "b": cell.modifier.contains(Modifier::BOLD),
                    "d": cell.modifier.contains(Modifier::DIM),
                }));
                x = x.saturating_add(width);
            }
            lines.push(cells);
        }
        serde_json::json!({
            "cols": cols, "rows": rows, "bg": default_bg, "fg": default_fg, "lines": lines,
        })
    };

    let mut out = serde_json::Map::new();
    for (lang, locale) in [("en", Locale::EN), ("ru", Locale::RU)] {
        let mut app = demo_app(locale);
        let mut sys = sample_update("Windows 11 Security Update", "KB5049622", "windows-update");
        sys.source = Some(chipacabra_core::model::SOURCE_REBOOT_REQUIRED.to_owned());
        let mut results = app.results().clone();
        results.updates.push(sys);
        results.unmanaged.push(InstalledApp {
            entry_id: EntryId::new("u:obs"),
            name: "OBS Studio".to_owned(),
            publisher: Some("OBS Project".to_owned()),
            version: Some(chipacabra_core::version::AppVersion::parse("30.2.3")),
            reported_versions: ReportedVersions::default(),
            source: InstallSource::WindowsRegistry,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta::default(),
        });
        app.seed_screenshot_state(
            results,
            vec![MaintenanceAction {
                id: "chipacabra.logs".to_owned(),
                provider: "chipacabra".to_owned(),
                target: None,
                kind: "logs".to_owned(),
                title_key: "maintenance.action.chipacabraLogs.title".to_owned(),
                description_key: "maintenance.action.chipacabraLogs.description".to_owned(),
                command: None,
                paths: vec![
                    "C:\\Users\\demo\\AppData\\Local\\chipacabra\\logs\\ops-1.log".to_owned(),
                    "C:\\Users\\demo\\AppData\\Local\\chipacabra\\logs\\ops-2.log".to_owned(),
                ],
                path_details: vec![
                    MaintenancePath {
                        path: "C:\\Users\\demo\\AppData\\Local\\chipacabra\\logs\\ops-1.log"
                            .to_owned(),
                        size_bytes: 1_540_000,
                    },
                    MaintenancePath {
                        path: "C:\\Users\\demo\\AppData\\Local\\chipacabra\\logs\\ops-2.log"
                            .to_owned(),
                        size_bytes: 820_000,
                    },
                ],
                size_bytes: Some(2_360_000),
                requires_admin: false,
            }],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        app.set_screenshot_theme_locale(ThemeMode::OneDark, locale);

        // 1. Wide 140x36 Updates & Narrow 80x24 Updates
        out.insert(format!("{lang}-updates-wide"), snap(&app, 140, 36));
        out.insert(format!("{lang}-updates-80x24"), snap(&app, 80, 24));

        // 2. Skip modal
        app.on_key(key(KeyCode::Char('i')));
        out.insert(format!("{lang}-modal-skip"), snap(&app, 120, 30));
        app.on_key(key(KeyCode::Esc));

        // 3. Provider filter modal
        app.on_key(key(KeyCode::Char('p')));
        out.insert(format!("{lang}-modal-provider-filter"), snap(&app, 120, 30));
        app.on_key(key(KeyCode::Esc));

        // 4. Maintenance paths modal
        app.on_key(key(KeyCode::Char('5')));
        app.on_key(key(KeyCode::Right));
        app.on_key(key(KeyCode::Enter));
        out.insert(format!("{lang}-modal-maint-paths"), snap(&app, 120, 30));
        app.on_key(key(KeyCode::Esc));

        // 5. Settings modal (main list) + Help overlay + Activity
        app.on_key(key(KeyCode::Char('s')));
        out.insert(format!("{lang}-modal-settings"), snap(&app, 120, 32));
        app.on_key(key(KeyCode::Esc));

        app.on_key(key(KeyCode::Char('6')));
        out.insert(format!("{lang}-activity-wide"), snap(&app, 140, 36));

        app.on_key(key(KeyCode::Char('?')));
        out.insert(format!("{lang}-modal-help"), snap(&app, 120, 32));
        app.on_key(key(KeyCode::Esc));
    }

    std::fs::write(&out_path, serde_json::to_string(&out).expect("json")).expect("write");
}
