//! Headless keyframe exporter for demo videos of the interactive TUI.
//!
//! Drives the real `App` state machine with scripted key presses and worker
//! events on top of the deterministic screenshot fixtures, and writes every
//! rendered `ratatui` frame with its timestamp when run via:
//! `TUI_VIDEO_OUT=/path/to/keyframes.json cargo test -p chipacabra-cli export_tui_video_frames -- --ignored --nocapture`

use std::path::PathBuf;

use chipacabra_app::AppEvent;
use chipacabra_app::settings::SyncInfo;
use chipacabra_core::automation::ScheduleStatus;
use chipacabra_core::config::Profile;
use chipacabra_core::github_device::GithubStatus;
use chipacabra_core::gui_settings::LastSync;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

use super::fixtures;
use super::render_frame_json;
use crate::tui::app::App;
use crate::tui::i18n::Locale;
use crate::tui::model::{AppsSubTab, CleanupSubTab, GroupMode, Section, WorkerEvent};
use crate::tui::theme::ThemeMode;

/// Scripted recorder: timestamps each rendered frame and tracks the active theme.
struct Recorder {
    app: App,
    theme: ThemeMode,
    frames: Vec<Value>,
}

impl Recorder {
    /// Renders the current UI state and stores it at timestamp `at` (milliseconds).
    fn emit(&mut self, at: u64) {
        let mut frame = render_frame_json(&self.app, self.theme);
        let Some(object) = frame.as_object_mut() else {
            return;
        };
        let theme = if self.theme == ThemeMode::OneLight {
            "light"
        } else {
            "dark"
        };
        object.insert("at".to_owned(), json!(at));
        object.insert("theme".to_owned(), json!(theme));
        self.frames.push(frame);
    }

    /// Advances the spinner tick and records a frame.
    fn tick(&mut self, at: u64) {
        self.app.tick();
        self.emit(at);
    }

    /// Applies one key press and records the resulting frame.
    fn press(&mut self, at: u64, code: KeyCode) {
        self.app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
        self.emit(at);
    }

    /// Applies one key press that changes the theme before the frame is rendered.
    fn press_theme(&mut self, at: u64, code: KeyCode, theme: ThemeMode) {
        self.app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
        self.theme = theme;
        self.emit(at);
    }

    /// Types plain characters one by one, spacing frames by `step` milliseconds.
    fn type_text(&mut self, at: u64, step: u64, text: &str) {
        for (index, ch) in text.chars().enumerate() {
            let moment = at + step * index as u64;
            self.app
                .on_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
            self.emit(moment);
        }
    }

    /// Applies one worker event and records the resulting frame.
    fn event(&mut self, at: u64, event: WorkerEvent) {
        self.app.apply_event(event);
        self.emit(at);
    }
}

/// Deterministic demo statuses for the Settings modal.
fn demo_settings() -> WorkerEvent {
    WorkerEvent::SettingsLoaded {
        github: GithubStatus {
            authenticated: true,
            login: Some("xopoiii".to_owned()),
            source: Some("Keychain".to_owned()),
            rate_limit: Some(5000),
            remaining: Some(4972),
            reset_at: Some(1_766_483_600),
            error: None,
        },
        sync: SyncInfo {
            gist_id: Some("a8c4e91f2b0d73c1e5".to_owned()),
            last_sync: Some(LastSync {
                at: 1_766_479_200,
                added: 2,
                updated: 1,
                removed: 0,
                rules: 14,
            }),
        },
        schedule: ScheduleStatus {
            enabled: true,
            detail: "daily at 09:00 (notify)".to_owned(),
        },
        touch_id: crate::tui::model::TouchIdInfo::default(),
    }
}

#[test]
#[ignore = "run explicitly to export TUI video keyframes for the demo video"]
#[expect(
    clippy::too_many_lines,
    reason = "scripted demo timeline reads best as one chronological sequence"
)]
fn export_tui_video_frames() {
    let out_path =
        std::env::var("TUI_VIDEO_OUT").expect("set TUI_VIDEO_OUT to destination JSON path");

    let mut app = App::new(Profile::default(), PathBuf::from("apps.toml"));
    app.seed_screenshot_state(
        fixtures::demo_results(),
        fixtures::demo_maintenance(),
        fixtures::demo_doctor(),
        fixtures::demo_quarantine(),
        fixtures::demo_history(),
    );
    app.set_screenshot_theme_locale(ThemeMode::OneDark, Locale::EN);
    app.set_screenshot_view(
        Section::Updates,
        AppsSubTab::All,
        CleanupSubTab::Leftovers,
        GroupMode::Flat,
        0,
    );
    app.start_check();

    let mut rec = Recorder {
        app,
        theme: ThemeMode::OneDark,
        frames: Vec::new(),
    };

    // Startup provider check: gauge, stage log and animated spinner.
    rec.tick(0);
    let stages: [(u8, &str); 14] = [
        (9, "Looking for leftover files"),
        (16, "Checking winget packages"),
        (22, "Checking Scoop packages"),
        (28, "Checking Chocolatey packages"),
        (34, "Checking Microsoft Store packages"),
        (41, "Checking WSL2: Ubuntu packages"),
        (47, "Checking WSL2: Arch packages"),
        (54, "Checking Windows Update drivers"),
        (60, "Checking Windows Update"),
        (67, "Checking npm packages"),
        (73, "Checking Cargo packages"),
        (80, "Checking standalone CLI tools"),
        (86, "Checking GitHub CLI releases"),
        (93, "Checking Python packages"),
    ];
    let mut at = 180_u64;
    for (percent, label) in stages {
        rec.event(
            at,
            WorkerEvent::Event(AppEvent::CheckProgress {
                label: label.to_owned(),
                percent,
            }),
        );
        at += 95;
        rec.tick(at);
        at += 95;
    }
    rec.tick(at + 120);
    rec.tick(at + 240);

    // Results arrive and the overview renders.
    let t = at + 420;
    rec.event(
        t,
        WorkerEvent::Checked {
            generation: 1,
            result: Ok(fixtures::demo_results()),
        },
    );

    // Walk down the update list: each row updates the live Inspector.
    for (offset, key) in [
        (1500, KeyCode::Down),
        (2350, KeyCode::Down),
        (3150, KeyCode::Down),
        (3800, KeyCode::Down),
        (4450, KeyCode::Down),
        (5100, KeyCode::Down),
        (5500, KeyCode::Down),
        (6200, KeyCode::Down),
        (6600, KeyCode::Down),
    ] {
        rec.press(t + offset, key);
    }

    // Live search: type a query, apply it, clear it.
    rec.press(t + 7700, KeyCode::Char('/'));
    rec.type_text(t + 8100, 320, "curl");
    rec.press(t + 9600, KeyCode::Enter);
    rec.press(t + 10500, KeyCode::Esc);

    // Select three updates and show the grouped-by-provider view.
    rec.press(t + 10900, KeyCode::Home);
    rec.press(t + 11300, KeyCode::Char(' '));
    rec.press(t + 11750, KeyCode::Down);
    rec.press(t + 12100, KeyCode::Char(' '));
    rec.press(t + 12550, KeyCode::Down);
    rec.press(t + 12900, KeyCode::Char(' '));
    rec.press(t + 13800, KeyCode::Char('g'));
    rec.press(t + 15200, KeyCode::Char('g'));

    // Applications section.
    rec.press(t + 15700, KeyCode::Char('3'));
    rec.press(t + 17300, KeyCode::Down);
    rec.press(t + 17750, KeyCode::Down);

    // Cleanup: select safe leftovers, then peek at Quarantine / Undo.
    rec.press(t + 18300, KeyCode::Char('4'));
    rec.press(t + 19650, KeyCode::Char(' '));
    rec.press(t + 20100, KeyCode::Down);
    rec.press(t + 20500, KeyCode::Char(' '));
    rec.press(t + 20950, KeyCode::Down);
    rec.press(t + 21350, KeyCode::Char(' '));
    rec.press(t + 22300, KeyCode::Char('z'));
    rec.press(t + 24200, KeyCode::Esc);

    // Settings: flip the theme from One Dark to One Light, close, return to Updates.
    rec.press(t + 24650, KeyCode::Char('s'));
    rec.event(t + 24900, demo_settings());
    rec.press(t + 25650, KeyCode::Down);
    rec.press_theme(t + 26050, KeyCode::Enter, ThemeMode::OneLight);
    rec.press(t + 27650, KeyCode::Esc);
    rec.press(t + 28350, KeyCode::Char('1'));

    // Doctor diagnostics in the light theme.
    rec.press(t + 29550, KeyCode::Char('d'));
    rec.press(t + 31450, KeyCode::Esc);
    rec.press(t + 32000, KeyCode::Home);

    let duration_ms = rec.frames.last().map_or(0, |frame| {
        frame.get("at").and_then(Value::as_u64).unwrap_or(0) + 1400
    });
    let payload = json!({
        "fps": 30,
        "durationMs": duration_ms,
        "cols": super::COLS,
        "rows": super::ROWS,
        "frames": rec.frames,
    });
    let text = serde_json::to_string(&payload).expect("serialize video keyframes");
    std::fs::write(&out_path, text).expect("write video keyframes");
}
