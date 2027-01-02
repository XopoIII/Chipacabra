//! AUR helper chooser modal shown when several helpers are installed.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons::SELECTED_SYMBOL;
use super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::popup_rect;
use crate::tui::app::App;
use crate::tui::i18n::t;
use crate::tui::model::{AurHelperPicker, HitMap, ModalButtonId};

/// Renders the localized AUR helper chooser with clickable rows and buttons.
pub(super) fn draw_aur_picker(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    picker: &AurHelperPicker,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(
        area,
        60,
        u16::try_from(picker.helpers.len().saturating_add(7)).unwrap_or(12),
    );
    let buttons = vec![
        ModalButton::primary(
            format!("[Enter] {}", t(locale, "aur.useHelperBtn")),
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
        format!(" {} ", t(locale, "aur.pickerTitle")),
        theme.accent,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let mut lines = vec![
        Line::from(Span::styled(
            format!(" {}", t(locale, "aur.pickerPrompt")),
            theme.strong(),
        )),
        Line::from(""),
    ];
    let mut hit_rows = Vec::new();
    for (index, helper) in picker.helpers.iter().enumerate() {
        let active = index == picker.cursor;
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        let style = if active {
            theme.row_highlight()
        } else {
            theme.strong()
        };
        hit_rows.push((lines.len(), index));
        lines.push(Line::from(Span::styled(
            format!("{marker}{}", helper.id()),
            style,
        )));
    }
    frame.render_widget(Paragraph::new(lines).style(theme.surface_style()), body);
    register_modal_list_hits(body, 0, &hit_rows, false, hits);
}
