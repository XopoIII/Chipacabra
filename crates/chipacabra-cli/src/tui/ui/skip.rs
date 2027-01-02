//! Timed Skip modal rendering (7 days, 30 days, Permanent).

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons::SELECTED_SYMBOL;
use super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::popup_rect;
use crate::tui::app::App;
use crate::tui::i18n::{t, t_fmt};
use crate::tui::model::{HitMap, ModalButtonId, SkipDuration, SkipModal};

/// Renders the timed Skip modal matching GUI `SkipDialog`.
pub(super) fn draw_skip_modal(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &SkipModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 66, 13);

    let buttons = vec![
        ModalButton::primary(
            format!("[Enter] {}", t(locale, "updates.skip")),
            ModalButtonId::Confirm,
            theme,
        ),
        ModalButton::muted(
            format!("[Esc] {}", t(locale, "modal.cancelBtn")),
            ModalButtonId::Cancel,
            theme,
        ),
    ];

    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "skip.title")),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let subtitle = t_fmt(
        locale,
        "skip.subtitle",
        &[
            ("name", &modal.update.app.name),
            ("version", &modal.update.available),
        ],
    );
    let mut lines = vec![
        Line::from(Span::styled(format!(" {subtitle}"), theme.strong())),
        Line::from(""),
    ];
    let mut hit_rows = Vec::new();
    for (idx, choice) in SkipDuration::ALL.iter().enumerate() {
        let active = idx == modal.cursor;
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        let key = match choice {
            SkipDuration::Days7 => "skip.days7",
            SkipDuration::Days30 => "skip.days30",
            SkipDuration::Permanent => "skip.permanent",
        };
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        hit_rows.push((lines.len(), idx));
        lines.push(Line::from(Span::styled(
            format!("{marker}[{}] {}", idx + 1, t(locale, key)),
            style,
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(" {}", t(locale, "skip.hint")),
        theme.muted(),
    )));

    frame.render_widget(Paragraph::new(lines).style(theme.surface_style()), body);
    register_modal_list_hits(body, 0, &hit_rows, false, hits);
}
