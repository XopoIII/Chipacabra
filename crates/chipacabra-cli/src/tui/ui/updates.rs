//! Rendering of the Updates / System table and contextual action bar.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table, TableState};

use super::icons::{COLLAPSED, EXPANDED, SELECTED_SYMBOL};
use crate::tui::app::{App, UpdateRow, row_update};
use crate::tui::format;
use crate::tui::i18n::{Locale, t, t_fmt};
use crate::tui::model::{HitMap, HitTarget, Section};

#[path = "updates_progress.rs"]
mod progress;
#[path = "updates_row.rs"]
mod row;

pub(super) use progress::{draw_checking, draw_operation_strip};

/// Minimum workspace width to include the secondary `Installed / Updated` date column.
const DATES_COL_MIN_WIDTH: u16 = 88;

/// Draws the Updates / System table plus contextual bottom action bar.
pub(super) fn draw_body(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let [table_area, bar_area] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(area);
    hits.list_area = table_area;
    draw_table(frame, table_area, app, table_state, hits);
    draw_action_bar(frame, bar_area, app, hits);
}

/// Table of updates with adaptive columns, collapsible headers, provider chips and version bumps.
fn draw_table(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let visible = app.updates_visible();
    let section = app.section();
    let system = section == Section::System;
    let meta = update_meta(app, locale, &visible, system);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.border_focus))
        .style(theme.surface_style())
        .title(format!(" {} ({meta}) ", t(locale, section.title_key())));

    if visible.is_empty() {
        let message = empty_update_message(app, locale, system);
        let color = if app.errors().is_empty() {
            theme.fresh
        } else {
            theme.warn
        };
        let paragraph = Paragraph::new(Line::from(Span::styled(message, Style::new().fg(color))))
            .alignment(Alignment::Center)
            .block(block);
        frame.render_widget(paragraph, area);
        return;
    }

    let show_dates = area.width >= DATES_COL_MIN_WIDTH;
    let header_cells = if show_dates {
        vec![
            Cell::from(""),
            Cell::from(t(locale, "updates.colApp")),
            Cell::from(t(locale, "updates.colInstalled")),
            Cell::from(t(locale, "updates.colAvailable")),
            Cell::from(t(locale, "updates.colDates")),
            Cell::from(t(locale, "updates.colProvider")),
        ]
    } else {
        vec![
            Cell::from(""),
            Cell::from(t(locale, "updates.colApp")),
            Cell::from(t(locale, "updates.colInstalled")),
            Cell::from(t(locale, "updates.colAvailable")),
            Cell::from(t(locale, "updates.colProvider")),
        ]
    };
    let header = Row::new(header_cells).style(theme.muted().add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = visible
        .iter()
        .filter_map(|row| build_update_row(app, row, show_dates))
        .collect();

    let widths: Vec<Constraint> = if show_dates {
        vec![
            Constraint::Length(4),
            Constraint::Min(16),
            Constraint::Length(12),
            Constraint::Length(14),
            Constraint::Length(24),
            Constraint::Length(16),
        ]
    } else {
        vec![
            Constraint::Length(4),
            Constraint::Min(14),
            Constraint::Length(11),
            Constraint::Length(13),
            Constraint::Length(14),
        ]
    };
    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(theme.row_highlight())
        .highlight_symbol(SELECTED_SYMBOL)
        .block(block);
    frame.render_stateful_widget(table, area, table_state);

    register_update_hits(area, table_state.offset(), visible.len(), hits);
}

/// Builds the table title totals for the current Updates/System origin.
fn update_meta(app: &App, locale: Locale, visible: &[UpdateRow], system: bool) -> String {
    let active_total = app
        .results()
        .updates
        .iter()
        .filter(|update| update.is_system() == system)
        .count()
        .to_string();
    let skipped_total = app
        .results()
        .skipped
        .iter()
        .filter(|update| update.is_system() == system)
        .count()
        .to_string();
    let filtered = !app.filter().is_empty()
        || !app.provider_filters().is_empty()
        || app.ignored_update_count() > 0;
    if !filtered {
        return t_fmt(
            locale,
            "updates.meta",
            &[("active", &active_total), ("skipped", &skipped_total)],
        );
    }
    let shown = visible
        .iter()
        .filter(|row| {
            matches!(
                row,
                UpdateRow::Active(_) | UpdateRow::WslUpdate(_) | UpdateRow::Skipped(_)
            )
        })
        .count()
        .to_string();
    t_fmt(
        locale,
        "updates.metaFiltered",
        &[
            ("visible", &shown),
            ("active", &active_total),
            ("skipped", &skipped_total),
        ],
    )
}

/// Picks the localized empty-table message for the active origin.
fn empty_update_message(app: &App, locale: Locale, system: bool) -> String {
    let has_any = app
        .results()
        .updates
        .iter()
        .chain(&app.results().skipped)
        .any(|update| update.is_system() == system);
    if has_any {
        return t(locale, "updates.emptyFilter").to_owned();
    }
    if !app.errors().is_empty() {
        let n = app.errors().len().to_string();
        let key = if system {
            "system.emptyIncomplete"
        } else {
            "updates.emptyIncomplete"
        };
        return t_fmt(locale, key, &[("n", &n)]);
    }
    if system {
        t(locale, "system.emptyAll").to_owned()
    } else {
        t(locale, "updates.emptyAll").to_owned()
    }
}

/// Builds one display row for the Updates table.
fn build_update_row(app: &App, row: &UpdateRow, show_dates: bool) -> Option<Row<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let header_row =
        |arrow: &'static str, arrow_style: Style, label: String, label_style: Style| {
            let mut cells = vec![
                Cell::from(arrow).style(arrow_style),
                Cell::from(label).style(label_style),
                Cell::from(""),
                Cell::from(""),
                Cell::from(""),
            ];
            if show_dates {
                cells.push(Cell::from(""));
            }
            Row::new(cells).style(Style::new().bg(theme.bg_elevated))
        };
    match row {
        UpdateRow::ProviderHeader {
            provider,
            count,
            collapsed,
        } => {
            let arrow = if *collapsed { COLLAPSED } else { EXPANDED };
            Some(header_row(
                arrow,
                Style::new().fg(theme.accent),
                format!("{provider} ({count})"),
                theme.provider_style(provider).add_modifier(Modifier::BOLD),
            ))
        }
        UpdateRow::WslDistroHeader {
            distro,
            count,
            collapsed,
        } => {
            let arrow = if *collapsed { COLLAPSED } else { EXPANDED };
            Some(header_row(
                arrow,
                Style::new().fg(theme.fam_wsl),
                format!("{} · {distro} ({count})", t(locale, "updates.wslGroup")),
                Style::new().fg(theme.fam_wsl).add_modifier(Modifier::BOLD),
            ))
        }
        UpdateRow::SkippedHeader { count, collapsed } => {
            let arrow = if *collapsed { COLLAPSED } else { EXPANDED };
            Some(header_row(
                arrow,
                theme.muted(),
                format!("{} ({count})", t(locale, "updates.skippedGroup")),
                theme.muted().add_modifier(Modifier::BOLD),
            ))
        }
        UpdateRow::IgnoredHeader { count, collapsed } => {
            let arrow = if *collapsed { COLLAPSED } else { EXPANDED };
            Some(header_row(
                arrow,
                theme.muted(),
                format!("{} ({count})", t(locale, "updates.ignoredGroup")),
                theme.muted().add_modifier(Modifier::BOLD),
            ))
        }
        UpdateRow::Active(_) | UpdateRow::WslUpdate(_) | UpdateRow::Skipped(_) => {
            let update = row_update(app.results(), row)?;
            Some(row::build_update_item_row(
                app,
                update,
                matches!(row, UpdateRow::Skipped(_)),
                show_dates,
            ))
        }
    }
}

/// Registers mouse hit regions for visible rows of the Updates table.
fn register_update_hits(area: Rect, offset: usize, total: usize, hits: &mut HitMap) {
    let inner = Rect::new(
        area.x.saturating_add(1),
        area.y.saturating_add(2),
        area.width.saturating_sub(2),
        area.height.saturating_sub(3),
    );
    for vis_row in 0..usize::from(inner.height) {
        let idx = offset + vis_row;
        if idx >= total {
            break;
        }
        let y = inner.y.saturating_add(vis_row as u16);
        hits.push_clipped(
            Rect::new(inner.x, y, inner.width, 1),
            inner,
            HitTarget::Row(idx),
        );
        hits.push_clipped(
            Rect::new(inner.x, y, 6.min(inner.width), 1),
            inner,
            HitTarget::RowCheck(idx),
        );
    }
}

/// Contextual bottom action bar for Updates and System with clipped hitboxes.
fn draw_action_bar(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let sel = app.selected_count();
    let visible = app.updates_visible();
    let current_row = visible.get(app.cursor());
    let sel_text = format!(
        " {} ",
        t_fmt(locale, "bar.selected", &[("n", &sel.to_string())])
    );

    let primary_label = if sel > 0 {
        format!(" [u] {} ({sel}) ", t(locale, "updates.updateNow"))
    } else if let Some(UpdateRow::WslDistroHeader { distro, .. }) = current_row {
        format!(" [u] {} ({distro}) ", t(locale, "updates.updateNow"))
    } else {
        format!(" [u] {} ", t(locale, "updates.updateNow"))
    };

    let mut x = area.x.saturating_add(format::display_width(&sel_text) + 1);
    let p_w = format::display_width(&primary_label);
    hits.push_clipped(Rect::new(x, area.y, p_w, 1), area, HitTarget::PrimaryAction);
    let mut spans = vec![
        Span::styled(sel_text, theme.muted()),
        Span::raw(" "),
        Span::styled(primary_label, theme.pill_active()),
    ];
    if app.section() != Section::System {
        let is_skipped = matches!(current_row, Some(UpdateRow::Skipped(_)));
        let skip_word = if is_skipped {
            t(locale, "updates.restore")
        } else {
            t(locale, "updates.skip")
        };
        let secondary_label = format!(" [i] {skip_word} ");
        let tertiary_label = format!(" [x] {} ", t(locale, "apps.uninstall"));
        x = x.saturating_add(p_w + 1);
        let s_w = format::display_width(&secondary_label);
        hits.push_clipped(
            Rect::new(x, area.y, s_w, 1),
            area,
            HitTarget::SecondaryAction,
        );
        x = x.saturating_add(s_w + 1);
        let t_w = format::display_width(&tertiary_label);
        hits.push_clipped(
            Rect::new(x, area.y, t_w, 1),
            area,
            HitTarget::TertiaryAction,
        );
        spans.push(Span::raw(" "));
        spans.push(Span::styled(secondary_label, theme.pill_muted()));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(tertiary_label, theme.pill_danger()));
    } else if app.has_aur_updates() {
        let secondary_label = format!(" [A] {} ", t(locale, "updates.updateAllAur"));
        x = x.saturating_add(p_w + 1);
        let s_w = format::display_width(&secondary_label);
        hits.push_clipped(
            Rect::new(x, area.y, s_w, 1),
            area,
            HitTarget::SecondaryAction,
        );
        spans.push(Span::raw(" "));
        spans.push(Span::styled(secondary_label, theme.pill_muted()));
    }
    let line = Line::from(spans);
    frame.render_widget(Paragraph::new(line).style(theme.surface_style()), area);
}
