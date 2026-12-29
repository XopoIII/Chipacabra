//! AUR helper chooser modal shown when several helpers are installed.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};

use super::popup_rect;
use crate::tui::app::App;
use crate::tui::model::{AurHelperPicker, HitMap};

/// Renders the AUR helper chooser shown when several helpers are installed.
pub(super) fn draw_aur_picker(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    picker: &AurHelperPicker,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let popup = popup_rect(
        area,
        56,
        u16::try_from(picker.helpers.len() + 5).unwrap_or(10),
    );
    hits.modal_area = popup;
    let mut lines = vec![
        Line::from("Choose one AUR helper for this operation:"),
        Line::from(""),
    ];
    for (index, helper) in picker.helpers.iter().enumerate() {
        let active = index == picker.cursor;
        let marker = if active { ">" } else { " " };
        let style = if active {
            theme.row_highlight()
        } else {
            theme.strong()
        };
        lines.push(Line::from(Span::styled(
            format!("{marker} {}", helper.id()),
            style,
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Enter: use this helper · Esc: cancel",
        theme.muted(),
    )));
    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(theme.accent))
            .style(theme.surface_style())
            .title(Span::styled(" AUR helper ", theme.strong())),
    );
    frame.render_widget(Clear, popup);
    frame.render_widget(paragraph, popup);
}
