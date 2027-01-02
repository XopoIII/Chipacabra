//! Shared modal framing, fixed button footer and clickable row hit-test helpers.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

use crate::tui::format;
use crate::tui::model::{HitMap, HitTarget, ModalButtonId};
use crate::tui::theme::Theme;

/// One clickable button rendered in a modal's fixed bottom footer.
#[derive(Debug, Clone)]
pub(super) struct ModalButton {
    /// Display label including optional shortcut badge (e.g. `[Enter] Confirm`).
    pub label: String,
    /// Logical button identifier dispatched on click.
    pub id: ModalButtonId,
    /// Visual pill style.
    pub style: Style,
}

impl ModalButton {
    /// Primary accent button.
    pub(super) fn primary(label: impl Into<String>, id: ModalButtonId, theme: Theme) -> Self {
        Self {
            label: format!(" {} ", label.into()),
            id,
            style: theme.pill_active(),
        }
    }

    /// Positive green confirmation button.
    pub(super) fn positive(label: impl Into<String>, id: ModalButtonId, theme: Theme) -> Self {
        Self {
            label: format!(" {} ", label.into()),
            id,
            style: Style::new()
                .fg(theme.on_accent)
                .bg(theme.fresh)
                .add_modifier(Modifier::BOLD),
        }
    }

    /// Danger red confirmation button.
    pub(super) fn danger(label: impl Into<String>, id: ModalButtonId, theme: Theme) -> Self {
        Self {
            label: format!(" {} ", label.into()),
            id,
            style: theme.pill_danger(),
        }
    }

    /// Secondary muted button.
    pub(super) fn muted(label: impl Into<String>, id: ModalButtonId, theme: Theme) -> Self {
        Self {
            label: format!(" {} ", label.into()),
            id,
            style: theme.pill_muted(),
        }
    }
}

/// Renders a rounded modal popup with a fixed clickable button footer at the bottom,
/// returning the inner body rectangle so callers can render scrollable content without
/// ever shifting button hitboxes.
#[expect(
    clippy::too_many_arguments,
    reason = "renders unified modal border, title and fixed clickable footer bar"
)]
pub(super) fn draw_modal_shell(
    frame: &mut Frame,
    popup: Rect,
    title: String,
    border_color: Color,
    title_style: Style,
    theme: Theme,
    buttons: &[ModalButton],
    hits: &mut HitMap,
) -> Rect {
    hits.modal_area = popup;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border_color))
        .style(theme.surface_style())
        .title(Span::styled(title, title_style));
    let inner = block.inner(popup);
    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);

    if buttons.is_empty() || inner.height < 3 {
        return inner;
    }

    let [body_area, sep_area, footer_area] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);

    frame.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(usize::from(sep_area.width)),
            Style::new().fg(theme.border),
        )),
        sep_area,
    );

    let mut x = footer_area.x.saturating_add(1);
    let mut spans = vec![Span::raw(" ")];
    for button in buttons {
        let width = format::display_width(&button.label);
        hits.push_clipped(
            Rect::new(x, footer_area.y, width, 1),
            footer_area,
            HitTarget::ModalButton(button.id),
        );
        x = x.saturating_add(width + 1);
        spans.push(Span::styled(button.label.clone(), button.style));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        footer_area,
    );

    body_area
}

/// Estimates visual wrapped line count for `lines` inside `width` columns.
pub(super) fn wrapped_line_count(lines: &[Line<'_>], width: u16) -> usize {
    let w = usize::from(width).max(1);
    lines
        .iter()
        .map(|line| {
            let line_w: usize = line
                .spans
                .iter()
                .map(|span| usize::from(format::display_width(span.content.as_ref())))
                .sum();
            line_w.max(1).div_ceil(w)
        })
        .sum()
}

/// Renders scrollable wrapped lines inside `body_area` and returns `max_scroll`.
pub(super) fn draw_scrollable_body(
    frame: &mut Frame,
    body_area: Rect,
    lines: Vec<Line<'static>>,
    scroll: u16,
    theme: Theme,
) -> u16 {
    let total_lines = wrapped_line_count(&lines, body_area.width);
    let max_scroll = total_lines.saturating_sub(usize::from(body_area.height));
    let max_u16 = u16::try_from(max_scroll).unwrap_or(u16::MAX);
    let clamped = scroll.min(max_u16);
    let paragraph = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .style(theme.surface_style());
    frame.render_widget(paragraph.scroll((clamped, 0)), body_area);
    max_u16
}

/// Registers clickable `ModalRow` (and optional leading `ModalCheck`) hitboxes for
/// single-line list rows rendered starting at `scroll` inside `body_area`.
pub(super) fn register_modal_list_hits(
    body_area: Rect,
    scroll: usize,
    entries: &[(usize, usize)],
    has_check: bool,
    hits: &mut HitMap,
) {
    let height = usize::from(body_area.height);
    for &(line_idx, item_idx) in entries {
        if line_idx < scroll {
            continue;
        }
        let rel_y = line_idx - scroll;
        if rel_y >= height {
            break;
        }
        let y = body_area.y.saturating_add(rel_y as u16);
        hits.push_clipped(
            Rect::new(body_area.x, y, body_area.width, 1),
            body_area,
            HitTarget::ModalRow(item_idx),
        );
        if has_check {
            hits.push_clipped(
                Rect::new(body_area.x, y, 7.min(body_area.width), 1),
                body_area,
                HitTarget::ModalCheck(item_idx),
            );
        }
    }
}
