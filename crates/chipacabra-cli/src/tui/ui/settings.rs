//! Settings modal shell and sub-mode dispatcher.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons::{self, SELECTED_SYMBOL};
use super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::popup_rect;
use crate::tui::app::App;
use crate::tui::app::settings::{SettingsModal, SettingsSubMode};
use crate::tui::i18n::t;
use crate::tui::model::{HitMap, ModalButtonId};

#[path = "settings_ignored.rs"]
mod ignored;
#[path = "settings_list.rs"]
mod list;
#[path = "settings_submodes.rs"]
mod submodes;

/// Renders the Settings modal with clickable items and fixed action buttons.
pub(super) fn draw_settings(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &SettingsModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 94, 28);
    let buttons = settings_buttons(app, &modal.mode);
    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "settings.title")),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();
    build_submode_lines(app, modal, &mut lines, &mut hit_rows);

    if let Some(msg) = &modal.message {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("{} {msg}", icons::DOT),
            Style::new().fg(theme.accent),
        )));
    }

    let active_line = lines
        .iter()
        .position(|line| {
            line.spans
                .first()
                .is_some_and(|span| span.content.starts_with(SELECTED_SYMBOL))
        })
        .unwrap_or(0);
    let visible = usize::from(body.height);
    let scroll = active_line.saturating_sub(visible.saturating_sub(1));

    frame.render_widget(
        Paragraph::new(lines)
            .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
            .style(theme.surface_style()),
        body,
    );
    let has_check = matches!(modal.mode, SettingsSubMode::IgnoredSources { .. });
    register_modal_list_hits(body, scroll, &hit_rows, has_check, hits);
}

fn settings_buttons(app: &App, mode: &SettingsSubMode) -> Vec<ModalButton> {
    let theme = app.theme();
    let locale = app.locale();
    match mode {
        SettingsSubMode::List => vec![
            ModalButton::primary(
                format!("[Enter] {}", t(locale, "settings.activateBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "selfUpdate.closeBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
        SettingsSubMode::PatInput { .. } | SettingsSubMode::ScheduleTime { .. } => vec![
            ModalButton::primary(
                format!("[Enter] {}", t(locale, "modal.saveBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.backBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
        SettingsSubMode::DeviceFlow { .. } => vec![
            ModalButton::primary(
                format!("[o] {}", t(locale, "settings.deviceOpenBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[y] {}", t(locale, "settings.deviceCopyBtn")),
                ModalButtonId::Secondary,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.cancelBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
        SettingsSubMode::GistLink { .. } => vec![
            ModalButton::primary(
                format!("[Enter] {}", t(locale, "settings.gistLinkBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[F5] {}", t(locale, "settings.gistRefreshBtn")),
                ModalButtonId::Secondary,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.backBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
        SettingsSubMode::SyncConflicts { .. } => vec![
            ModalButton::positive(
                format!("[Enter] {}", t(locale, "modal.applyBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[L] {}", t(locale, "settings.conflictAllLocal")),
                ModalButtonId::Secondary,
                theme,
            ),
            ModalButton::muted(
                format!("[R] {}", t(locale, "settings.conflictAllRemote")),
                ModalButtonId::Tertiary,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.backBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
        SettingsSubMode::IgnoredSources { .. } => vec![ModalButton::primary(
            format!("[Esc] {}", t(locale, "modal.backBtn")),
            ModalButtonId::Cancel,
            theme,
        )],
    }
}

fn build_submode_lines(
    app: &App,
    modal: &SettingsModal,
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    match &modal.mode {
        SettingsSubMode::PatInput { input } => submodes::push_pat_input_lines(app, input, lines),
        SettingsSubMode::DeviceFlow { login } => {
            submodes::push_device_flow_lines(app, login, lines);
        }
        SettingsSubMode::GistLink {
            input,
            gists,
            cursor,
        } => submodes::push_gist_link_lines(app, input, gists, *cursor, lines, hit_rows),
        SettingsSubMode::SyncConflicts {
            conflicts,
            choices,
            cursor,
        } => submodes::push_sync_conflicts_lines(app, conflicts, choices, *cursor, lines, hit_rows),
        SettingsSubMode::IgnoredSources { cursor, providers } => {
            ignored::push_ignored_sources_lines(app, providers, *cursor, lines, hit_rows);
        }
        SettingsSubMode::ScheduleTime { mode, input, error } => {
            submodes::push_schedule_time_lines(app, *mode, input, error.as_deref(), lines);
        }
        SettingsSubMode::List => list::build_settings_list(app, modal, lines, hit_rows),
    }
}
