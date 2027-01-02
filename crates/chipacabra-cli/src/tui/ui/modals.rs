//! Interactive modals: Uninstall Preview and Find Source (re-exported).

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons::{self, SELECTED_SYMBOL};
use super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::popup_rect;
use crate::tui::app::App;
use crate::tui::app::uninstall::{UninstallModal, UninstallModalRow};
use crate::tui::format;
use crate::tui::i18n::{t, t_fmt};
use crate::tui::model::{HitMap, ModalButtonId};

#[path = "modals_learn.rs"]
mod learn;
pub(super) use learn::draw_learn;

/// Renders the interactive Uninstall Preview modal (single or batch).
pub(super) fn draw_uninstall(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &UninstallModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 102, 28);
    let rows = modal.rows();
    let has_items = rows
        .iter()
        .any(|row| matches!(row, UninstallModalRow::Item { .. }));
    let mut buttons = vec![ModalButton::danger(
        format!("[Enter] {}", t(locale, "apps.uninstall")),
        ModalButtonId::Confirm,
        theme,
    )];
    if has_items {
        buttons.push(ModalButton::muted(
            format!("[a] {}", t(locale, "modal.toggleAllBtn")),
            ModalButtonId::Secondary,
            theme,
        ));
    }
    buttons.push(ModalButton::muted(
        format!("[Esc] {}", t(locale, "modal.cancelBtn")),
        ModalButtonId::Cancel,
        theme,
    ));

    let body = draw_modal_shell(
        frame,
        popup,
        format!(
            " {} ({}) ",
            t(locale, "modal.uninstallTitle"),
            modal.plans.len()
        ),
        theme.danger,
        Style::new().fg(theme.danger).add_modifier(Modifier::BOLD),
        theme,
        &buttons,
        hits,
    );

    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();
    let mut cursor_line = 0usize;

    for (idx, row) in rows.iter().enumerate() {
        if idx == modal.cursor {
            cursor_line = lines.len();
        }
        hit_rows.push((lines.len(), idx));
        push_uninstall_row(app, modal, idx, row, &mut lines);
    }

    let bytes = modal.selected_bytes();
    if bytes > 0 {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t_fmt(
                locale,
                "modal.uninstallSelected",
                &[("size", &chipacabra_core::storage::human_bytes(bytes))],
            ),
            Style::new().fg(theme.warn),
        )));
    }

    let visible = usize::from(body.height);
    let scroll = cursor_line.saturating_sub(visible.saturating_sub(1));
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
            .style(theme.surface_style()),
        body,
    );
    register_modal_list_hits(body, scroll, &hit_rows, true, hits);
}

/// Appends the display lines for one row of the uninstall preview modal.
fn push_uninstall_row(
    app: &App,
    modal: &UninstallModal,
    idx: usize,
    row: &UninstallModalRow,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let active = idx == modal.cursor;
    let marker = if active { SELECTED_SYMBOL } else { "  " };
    let admin_tag = format!(" [{}]", t(locale, "cleanup.admin"));
    let risky_tag = format!(" [{}]", t(locale, "cleanup.risk.risky").to_uppercase());
    match row {
        UninstallModalRow::AppHeader {
            name,
            method,
            requires_admin,
            command,
            warning,
        } => {
            let admin = if *requires_admin {
                admin_tag.as_str()
            } else {
                ""
            };
            let style = if active {
                theme.row_highlight()
            } else {
                theme.strong()
            };
            lines.push(Line::from(Span::styled(
                format!("{marker}{name}  ({method}){admin}"),
                style,
            )));
            if let Some(cmd) = command {
                lines.push(Line::from(Span::styled(
                    format!("    $ {cmd}"),
                    Style::new().fg(theme.accent),
                )));
            }
            if let Some(note) = warning {
                lines.push(Line::from(Span::styled(
                    format!("    {} {note}", icons::WARN),
                    Style::new().fg(theme.warn),
                )));
            }
        }
        UninstallModalRow::Item {
            app_index,
            id,
            label,
            path,
            size,
            risky,
            requires_admin,
        } => {
            let checked = modal.is_item_selected(*app_index, id);
            let box_str = if checked { "[x]" } else { "[ ]" };
            let size_str = chipacabra_core::storage::human_bytes(*size);
            let mut tags = String::new();
            if *risky {
                tags.push_str(&risky_tag);
            }
            if *requires_admin {
                tags.push_str(&admin_tag);
            }
            let path_part = path
                .as_deref()
                .map_or_else(String::new, |p| format!("  {}", format::truncate(p, 44)));
            let style = if active {
                theme.row_highlight()
            } else if *risky {
                Style::new().fg(theme.danger)
            } else {
                Style::new().fg(theme.text)
            };
            lines.push(Line::from(Span::styled(
                format!("{marker}  {box_str} {label}  ({size_str}){tags}{path_part}"),
                style,
            )));
        }
    }
}
