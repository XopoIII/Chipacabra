//! Per-path maintenance cleanup modal rendering.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons::SELECTED_SYMBOL;
use super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::popup_rect;
use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::{maintenance_title, t};
use crate::tui::model::{HitMap, MaintenancePathsModal, ModalButtonId};

/// Renders the per-path maintenance cleanup modal.
pub(super) fn draw_maintenance_paths_modal(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &MaintenancePathsModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let count = App::maintenance_modal_path_count(modal);
    let desired_h = u16::try_from(count.saturating_add(8)).unwrap_or(24);
    let popup = popup_rect(area, 98, desired_h.clamp(12, 26));

    let buttons = vec![
        ModalButton::primary(
            format!("[Enter] {}", t(locale, "maintenance.cleanPathBtn")),
            ModalButtonId::Confirm,
            theme,
        ),
        ModalButton::muted(
            format!("[a] {}", t(locale, "maintenance.runFullBtn")),
            ModalButtonId::Secondary,
            theme,
        ),
        ModalButton::muted(
            format!("[e] {}", t(locale, "maintenance.revealBtn")),
            ModalButtonId::Extra,
            theme,
        ),
        ModalButton::muted(
            format!("[Esc] {}", t(locale, "selfUpdate.closeBtn")),
            ModalButtonId::Cancel,
            theme,
        ),
    ];

    let title = maintenance_title(locale, &modal.action);
    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {title} ({count}) "),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();
    let mut cursor_line = 0usize;
    let max_path_w = usize::from(body.width.saturating_sub(18)).max(20);

    for idx in 0..count {
        let Some((path, size)) = App::maintenance_modal_path_at(modal, idx) else {
            continue;
        };
        let active = idx == modal.cursor;
        if active {
            cursor_line = lines.len();
        }
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        let size_str = size.map_or_else(|| "?".to_owned(), chipacabra_core::storage::human_bytes);
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        hit_rows.push((lines.len(), idx));
        lines.push(Line::from(vec![
            Span::styled(
                format!(
                    "{marker}{:<width$} ",
                    format::truncate(path, max_path_w),
                    width = max_path_w
                ),
                style,
            ),
            Span::styled(
                format!("{size_str:>10}"),
                if active {
                    style
                } else {
                    Style::new().fg(theme.warn)
                },
            ),
        ]));
    }

    let visible = usize::from(body.height);
    let scroll = cursor_line.saturating_sub(visible.saturating_sub(1));
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
            .style(theme.surface_style()),
        body,
    );
    register_modal_list_hits(body, scroll, &hit_rows, false, hits);
}
