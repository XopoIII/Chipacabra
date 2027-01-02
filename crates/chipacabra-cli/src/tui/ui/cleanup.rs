//! Rendering of the unified Cleanup section (Leftovers + Source Maintenance).

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table, TableState};

use super::SPINNER;
use super::icons::SELECTED_SYMBOL;
use super::sections::{draw_empty, register_table_hits};
use crate::tui::app::{App, action_key};
use crate::tui::format;
use crate::tui::i18n::{self, maintenance_title, t, t_fmt, t_message};
use crate::tui::model::{CleanupSubTab, HitMap, HitTarget, Section};

/// Draws the unified Cleanup section (Leftovers + Source Maintenance sub-tabs).
pub(super) fn draw_cleanup(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let [sub_area, table_area, bar_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_sub_tabs(frame, sub_area, app, hits);
    match app.cleanup_sub_tab() {
        CleanupSubTab::Leftovers => draw_leftovers_table(frame, table_area, app, table_state, hits),
        CleanupSubTab::Maintenance => {
            draw_maintenance_table(frame, table_area, app, table_state, hits);
        }
    }
    draw_cleanup_bar(frame, bar_area, app, hits);
}

fn draw_sub_tabs(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let total_bytes = app.leftover_total_bytes();
    let leftovers_label = if total_bytes > 0 {
        format!(
            " {} ({} · {}) ",
            t(locale, "cleanup.subLeftovers"),
            app.results().leftovers.len(),
            chipacabra_core::storage::human_bytes(total_bytes)
        )
    } else {
        format!(
            " {} ({}) ",
            t(locale, "cleanup.subLeftovers"),
            app.results().leftovers.len()
        )
    };
    let maint_label = format!(
        " {} ({}) ",
        t(locale, "cleanup.subMaintenance"),
        app.maintenance_total()
    );

    let mut x = area.x.saturating_add(1);
    let l_w = format::display_width(&leftovers_label);
    hits.push_clipped(
        Rect::new(x, area.y, l_w, 1),
        area,
        HitTarget::CleanupSubTab(CleanupSubTab::Leftovers),
    );
    x = x.saturating_add(l_w + 1);
    let m_w = format::display_width(&maint_label);
    hits.push_clipped(
        Rect::new(x, area.y, m_w, 1),
        area,
        HitTarget::CleanupSubTab(CleanupSubTab::Maintenance),
    );

    let (l_style, m_style) = match app.cleanup_sub_tab() {
        CleanupSubTab::Leftovers => (theme.pill_active(), theme.pill_muted()),
        CleanupSubTab::Maintenance => (theme.pill_muted(), theme.pill_active()),
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled(leftovers_label, l_style),
            Span::raw(" "),
            Span::styled(maint_label, m_style),
            Span::styled(
                format!("  {}", t(locale, "bar.subTabSwitch")),
                theme.muted(),
            ),
        ]))
        .style(theme.surface_style()),
        area,
    );
}

fn draw_leftovers_table(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let visible = app.leftovers_visible();
    if visible.is_empty() {
        draw_empty(
            frame,
            area,
            app,
            &format!(" {} ", t(locale, "cleanup.subLeftovers")),
            t(locale, "cleanup.emptyLeftovers"),
        );
        return;
    }
    let header = Row::new(vec![
        Cell::from(""),
        Cell::from(t(locale, "cleanup.colName")),
        Cell::from(t(locale, "cleanup.colKind")),
        Cell::from(t(locale, "cleanup.colRisk")),
        Cell::from(t(locale, "cleanup.colSize")),
        Cell::from(t(locale, "cleanup.colReason")),
    ])
    .style(theme.muted().add_modifier(Modifier::BOLD));
    let rows: Vec<Row> = visible
        .iter()
        .map(|item| {
            let selected = app.is_selected(Section::Cleanup, &item.id);
            let (mark, mark_style) = if selected {
                (
                    "[x]",
                    Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
                )
            } else {
                ("[ ]", theme.muted())
            };
            let reason = item
                .reason_message
                .as_ref()
                .map_or_else(|| item.reason.clone(), |msg| t_message(locale, msg));
            Row::new(vec![
                Cell::from(mark).style(mark_style),
                Cell::from(item.name.clone()).style(Style::new().fg(theme.text_strong)),
                Cell::from(i18n::leftover_kind_label(locale, item.kind)).style(theme.muted()),
                Cell::from(i18n::leftover_risk_label(locale, item.risk))
                    .style(theme.risk_style(item.risk)),
                Cell::from(chipacabra_core::storage::human_bytes(item.size_bytes))
                    .style(Style::new().fg(theme.warn)),
                Cell::from(reason).style(theme.muted()),
            ])
        })
        .collect();
    let widths = [
        Constraint::Length(4),
        Constraint::Min(14),
        Constraint::Length(17),
        Constraint::Length(9),
        Constraint::Length(9),
        Constraint::Min(14),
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
                    t(locale, "cleanup.subLeftovers"),
                    visible.len()
                )),
        );
    frame.render_stateful_widget(table, area, table_state);
    register_table_hits(area, table_state.offset(), visible.len(), true, hits);
}

#[expect(
    clippy::too_many_lines,
    reason = "renders the maintenance table, localized rows, and clickable hitboxes"
)]
fn draw_maintenance_table(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    if app.maintenance_loading() {
        let spinner = SPINNER[app.ticks() % SPINNER.len()];
        draw_empty(
            frame,
            area,
            app,
            &format!(" {} ", t(locale, "cleanup.subMaintenance")),
            &format!("{spinner} {}", t(locale, "cleanup.loadingMaintenance")),
        );
        return;
    }
    let visible = app.actions_visible();
    if visible.is_empty() {
        draw_empty(
            frame,
            area,
            app,
            &format!(" {} ", t(locale, "cleanup.subMaintenance")),
            t(locale, "cleanup.emptyMaintenance"),
        );
        return;
    }
    let header = Row::new(vec![
        Cell::from(""),
        Cell::from(t(locale, "cleanup.colAction")),
        Cell::from(t(locale, "updates.colProvider")),
        Cell::from(t(locale, "cleanup.colSize")),
        Cell::from(t(locale, "cleanup.colDetail")),
    ])
    .style(theme.muted().add_modifier(Modifier::BOLD));
    let rows: Vec<Row> = visible
        .iter()
        .map(|action| {
            let key = action_key(action);
            let selected = app.is_selected(Section::Cleanup, &key);
            let (mark, style) = if selected {
                (
                    "[x]",
                    Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
                )
            } else {
                ("[ ]", theme.muted())
            };
            let size = action
                .size_bytes
                .map_or_else(|| "?".to_owned(), chipacabra_core::storage::human_bytes);
            let title = maintenance_title(locale, action);
            let name = if action.requires_admin {
                format!("{title} [{}]", t(locale, "cleanup.admin"))
            } else {
                title
            };
            let detail = action
                .command
                .clone()
                .or_else(|| {
                    let count = if action.path_details.is_empty() {
                        action.paths.len()
                    } else {
                        action.path_details.len()
                    };
                    (count > 0).then(|| {
                        let first = action
                            .path_details
                            .first()
                            .map(|d| d.path.as_str())
                            .or_else(|| action.paths.first().map(String::as_str))
                            .unwrap_or("");
                        if count > 1 {
                            format!("{first} (+{})", count - 1)
                        } else {
                            first.to_owned()
                        }
                    })
                })
                .unwrap_or_default();
            Row::new(vec![
                Cell::from(mark).style(style),
                Cell::from(name).style(Style::new().fg(theme.text_strong)),
                Cell::from(format!("[{}]", action.provider))
                    .style(theme.provider_style(&action.provider)),
                Cell::from(size).style(Style::new().fg(theme.warn)),
                Cell::from(detail).style(theme.muted()),
            ])
        })
        .collect();
    let widths = [
        Constraint::Length(4),
        Constraint::Min(20),
        Constraint::Length(12),
        Constraint::Length(9),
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
                    t(locale, "cleanup.subMaintenance"),
                    visible.len()
                )),
        );
    frame.render_stateful_widget(table, area, table_state);
    register_table_hits(area, table_state.offset(), visible.len(), true, hits);
}

fn draw_cleanup_bar(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let sel = app.selected_count();
    let sel_text = format!(
        " {} ",
        t_fmt(locale, "bar.selected", &[("n", &sel.to_string())])
    );
    let verb = match app.cleanup_sub_tab() {
        CleanupSubTab::Leftovers => t(locale, "cleanup.clean"),
        CleanupSubTab::Maintenance => t(locale, "cleanup.run"),
    };
    let primary_label = if sel > 0 {
        format!(" [u] {verb} ({sel}) ")
    } else {
        format!(" [u] {verb} ")
    };
    let secondary_label = format!(" [z] {} ", t(locale, "nav.undo"));
    let mut bx = area.x.saturating_add(format::display_width(&sel_text) + 1);
    let p_w = format::display_width(&primary_label);
    hits.push_clipped(
        Rect::new(bx, area.y, p_w, 1),
        area,
        HitTarget::PrimaryAction,
    );
    bx = bx.saturating_add(p_w + 1);
    let s_w = format::display_width(&secondary_label);
    hits.push_clipped(
        Rect::new(bx, area.y, s_w, 1),
        area,
        HitTarget::SecondaryAction,
    );
    let mut spans = vec![
        Span::styled(sel_text, theme.muted()),
        Span::raw(" "),
        Span::styled(primary_label, theme.pill_active()),
        Span::raw(" "),
        Span::styled(secondary_label, theme.pill_muted()),
    ];
    if app.cleanup_sub_tab() == CleanupSubTab::Maintenance
        && let Some(action) = app.actions_visible().get(app.cursor()).copied()
        && action.command.is_none()
        && (!action.path_details.is_empty() || !action.paths.is_empty())
    {
        let paths_label = format!(" [p] {} ", t(locale, "maintenance.pathsBtn"));
        bx = bx.saturating_add(s_w + 1);
        let t_w = format::display_width(&paths_label);
        hits.push_clipped(
            Rect::new(bx, area.y, t_w, 1),
            area,
            HitTarget::TertiaryAction,
        );
        spans.push(Span::raw(" "));
        spans.push(Span::styled(paths_label, theme.pill_muted()));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}
