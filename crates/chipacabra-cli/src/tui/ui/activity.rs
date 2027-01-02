//! Rendering of the Activity history section with bottom action bar.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table, TableState};

use super::icons::{self, SELECTED_SYMBOL};
use super::sections::{draw_empty, register_table_hits};
use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::{t, t_message};
use crate::tui::model::{HitMap, HitTarget};

/// Draws the Activity history table with human-readable timestamps and action bar.
pub(super) fn draw_activity(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let [table_area, bar_area] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(area);

    draw_activity_table(frame, table_area, app, table_state, hits);
    draw_activity_bar(frame, bar_area, app, hits);
}

fn draw_activity_table(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let visible = app.history_visible();
    if visible.is_empty() {
        draw_empty(
            frame,
            area,
            app,
            &format!(" {} ", t(locale, "nav.activity")),
            t(locale, "activity.empty"),
        );
        return;
    }
    let header = Row::new(vec![
        Cell::from(t(locale, "activity.colTime")),
        Cell::from(t(locale, "activity.colAction")),
        Cell::from(t(locale, "activity.colResult")),
        Cell::from(t(locale, "activity.colName")),
        Cell::from(t(locale, "activity.colDetail")),
    ])
    .style(theme.muted().add_modifier(Modifier::BOLD));
    let rows: Vec<Row> = visible
        .iter()
        .map(|entry| {
            let (result, style) = if entry.ok {
                (
                    format!("{} {}", icons::OK, t(locale, "activity.ok")),
                    Style::new().fg(theme.fresh),
                )
            } else {
                (
                    format!("{} {}", icons::ERROR, t(locale, "activity.failed")),
                    Style::new().fg(theme.danger),
                )
            };
            let detail = entry
                .detail_message
                .as_ref()
                .map_or_else(|| entry.detail.clone(), |msg| t_message(locale, msg));
            Row::new(vec![
                Cell::from(format::format_timestamp(entry.timestamp)).style(theme.muted()),
                Cell::from(entry.action.clone()).style(Style::new().fg(theme.accent)),
                Cell::from(result).style(style),
                Cell::from(entry.name.clone()).style(Style::new().fg(theme.text_strong)),
                Cell::from(detail).style(theme.muted()),
            ])
        })
        .collect();
    let widths = [
        Constraint::Length(17),
        Constraint::Length(10),
        Constraint::Length(9),
        Constraint::Min(16),
        Constraint::Min(18),
    ];
    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(theme.row_highlight())
        .highlight_symbol(SELECTED_SYMBOL)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(theme.border_focus))
                .style(theme.surface_style())
                .title(format!(
                    " {} ({}) ",
                    t(locale, "nav.activity"),
                    visible.len()
                )),
        );
    frame.render_stateful_widget(table, area, table_state);
    register_table_hits(area, table_state.offset(), visible.len(), false, hits);
}

fn draw_activity_bar(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let details_label = format!(" [Enter] {} ", t(locale, "apps.details"));
    let log_label = format!(" [L] {} ", t(locale, "activity.sessionLogBtn"));
    let mut x = area.x.saturating_add(1);
    let d_w = format::display_width(&details_label);
    hits.push_clipped(Rect::new(x, area.y, d_w, 1), area, HitTarget::PrimaryAction);
    x = x.saturating_add(d_w + 1);
    let l_w = format::display_width(&log_label);
    hits.push_clipped(
        Rect::new(x, area.y, l_w, 1),
        area,
        HitTarget::SecondaryAction,
    );
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(details_label, theme.pill_active()),
        Span::raw(" "),
        Span::styled(log_label, theme.pill_muted()),
    ];
    if app.log_path().is_some() {
        let reveal_label = format!(" [e] {} ", t(locale, "activity.revealLogBtn"));
        x = x.saturating_add(l_w + 1);
        let r_w = format::display_width(&reveal_label);
        hits.push_clipped(
            Rect::new(x, area.y, r_w, 1),
            area,
            HitTarget::TertiaryAction,
        );
        spans.push(Span::raw(" "));
        spans.push(Span::styled(reveal_label, theme.pill_muted()));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}
