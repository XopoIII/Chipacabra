//! Multi-select categorized provider filter modal rendering.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons::SELECTED_SYMBOL;
use super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::popup_rect;
use crate::tui::app::{App, NO_SOURCE_PROVIDER};
use crate::tui::i18n::{category_label, t};
use crate::tui::model::{HitMap, ModalButtonId, ProviderFilterModal, ProviderFilterRow};

/// Renders the categorized multi-select source filter modal (`p`).
#[expect(
    clippy::too_many_lines,
    reason = "renders categorized multi-select provider filter list and hitboxes"
)]
pub(super) fn draw_provider_filter_modal(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &ProviderFilterModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let desired_h = u16::try_from(modal.rows.len().saturating_add(7)).unwrap_or(24);
    let popup = popup_rect(area, 64, desired_h.clamp(12, 26));

    let buttons = vec![
        ModalButton::primary(
            format!("[Esc] {}", t(locale, "modal.applyCloseBtn")),
            ModalButtonId::Confirm,
            theme,
        ),
        ModalButton::muted(
            format!("[a] {}", t(locale, "filter.clearAll")),
            ModalButtonId::Secondary,
            theme,
        ),
    ];

    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "filter.title")),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let filters = app.provider_filters();
    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();
    let mut cursor_line = 0usize;

    for (idx, row) in modal.rows.iter().enumerate() {
        let active = idx == modal.cursor;
        if active {
            cursor_line = lines.len();
        }
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        hit_rows.push((lines.len(), idx));
        match row {
            ProviderFilterRow::All => {
                let checked = if filters.is_empty() { "[x]" } else { "[ ]" };
                let style = if active {
                    theme.row_highlight()
                } else {
                    theme.strong()
                };
                lines.push(Line::from(Span::styled(
                    format!("{marker}{checked} {}", t(locale, "filter.allSources")),
                    style,
                )));
            }
            ProviderFilterRow::Category {
                category,
                providers,
            } => {
                let all_sel =
                    !providers.is_empty() && providers.iter().all(|id| filters.contains(id));
                let some_sel = providers.iter().any(|id| filters.contains(id));
                let check = if all_sel {
                    "[x]"
                } else if some_sel {
                    "[-]"
                } else {
                    "[ ]"
                };
                let style = if active {
                    theme.row_highlight()
                } else {
                    Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)
                };
                lines.push(Line::from(Span::styled(
                    format!("{marker}{check} {}", category_label(locale, *category)),
                    style,
                )));
            }
            ProviderFilterRow::Provider { id, count } => {
                let checked = if filters.contains(id) { "[x]" } else { "[ ]" };
                let display = match id.as_str() {
                    NO_SOURCE_PROVIDER => t(locale, "apps.subUnmanaged"),
                    "wsl" => "WSL2",
                    other => other,
                };
                let style = if active {
                    theme.row_highlight()
                } else {
                    Style::new().fg(theme.text)
                };
                lines.push(Line::from(vec![
                    Span::styled(format!("{marker}  {checked} "), style),
                    Span::styled(
                        display.to_owned(),
                        if active {
                            style
                        } else {
                            theme.provider_style(id)
                        },
                    ),
                    Span::styled(format!(" ({count})"), theme.muted()),
                ]));
            }
        }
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
