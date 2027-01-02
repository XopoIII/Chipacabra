//! Rendering of the Startup (autostart inventory) section.

use std::fmt::Write as _;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Table, TableState,
};

use super::SPINNER;
use super::icons::SELECTED_SYMBOL;
use super::popup_rect;
use super::sections::{draw_empty, register_table_hits};
use crate::tui::app::App;
use crate::tui::i18n::t;
use crate::tui::model::{HitMap, HitTarget, StartupDeleteModal, StartupSubTab};

/// Draws the autostart table plus its action bar.
#[expect(
    clippy::too_many_lines,
    reason = "renders the startup table, empty states and action bar in one layout"
)]
pub(super) fn draw_startup(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let [tabs_area, table_area, bar_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(area);
    draw_sub_tabs(frame, tabs_area, app, hits);
    let theme = app.theme();
    let locale = app.locale();
    if app.startup_loading() && app.startup_report().is_none() {
        draw_empty(
            frame,
            table_area,
            app,
            &format!(" {} ", t(locale, "nav.startup")),
            t(locale, "startup.scanning"),
        );
    } else {
        let visible = app.startup_entries_visible();
        if visible.is_empty() {
            draw_empty(
                frame,
                table_area,
                app,
                &format!(" {} ", t(locale, "nav.startup")),
                if app.startup_report().is_some() {
                    t(locale, "startup.empty")
                } else {
                    t(locale, "startup.scanning")
                },
            );
        } else {
            let header = Row::new(vec![
                Cell::from(t(locale, "startup.colName")),
                Cell::from(t(locale, "startup.colSource")),
                Cell::from(t(locale, "startup.colState")),
                Cell::from(t(locale, "startup.colTrigger")),
                Cell::from(t(locale, "startup.colScope")),
                Cell::from(t(locale, "startup.colProgram")),
            ])
            .style(theme.muted().add_modifier(Modifier::BOLD));
            let rows: Vec<Row> = visible
                .iter()
                .map(|entry| {
                    let mut name = entry.name.clone();
                    if entry.hidden {
                        name.push_str(" · hidden");
                    }
                    if entry.orphaned {
                        name.push_str(" · missing");
                    }
                    let state_style = match entry.state {
                        chipacabra_core::autostart::StartupState::Enabled => {
                            Style::new().fg(theme.fresh)
                        }
                        chipacabra_core::autostart::StartupState::Disabled
                        | chipacabra_core::autostart::StartupState::Unknown => theme.muted(),
                    };
                    let live = match entry.running {
                        Some(true) => " · running",
                        Some(false) => " · stopped",
                        None => "",
                    };
                    let program = entry
                        .program
                        .clone()
                        .filter(|program| !program.is_empty())
                        .unwrap_or_else(|| entry.command.clone());
                    let name_style = if entry.orphaned {
                        Style::new().fg(theme.danger)
                    } else if entry.system {
                        theme.muted()
                    } else {
                        Style::new().fg(theme.text_strong)
                    };
                    Row::new(vec![
                        Cell::from(format!("{name}{live}")).style(name_style),
                        Cell::from(entry.source.key()).style(Style::new().fg(theme.accent)),
                        Cell::from(entry.state.key()).style(state_style),
                        Cell::from(entry.trigger.key()).style(theme.muted()),
                        Cell::from(match entry.scope {
                            chipacabra_core::autostart::StartupScope::User => "user",
                            chipacabra_core::autostart::StartupScope::Machine => "machine",
                        })
                        .style(theme.muted()),
                        Cell::from(program).style(theme.muted()),
                    ])
                })
                .collect();
            let widths = [
                Constraint::Min(18),
                Constraint::Length(14),
                Constraint::Length(8),
                Constraint::Length(10),
                Constraint::Length(7),
                Constraint::Min(18),
            ];
            let title = format!(" {} ({}) ", t(locale, "nav.startup"), visible.len());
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
                        .title(title),
                );
            frame.render_stateful_widget(table, table_area, table_state);
            register_table_hits(table_area, table_state.offset(), visible.len(), false, hits);
        }
    }

    draw_action_bar(frame, bar_area, app, hits);
}

/// Draws the segmented entity sub-tab strip for Startup.
fn draw_sub_tabs(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let counts = app.startup_tab_counts();
    let active = app.startup_sub_tab();
    let mut spans = Vec::new();
    let mut x = area.x;
    for tab in app.startup_available_tabs() {
        let count = match tab {
            StartupSubTab::All => counts[0],
            StartupSubTab::Apps => counts[1],
            StartupSubTab::Tasks => counts[2],
            StartupSubTab::Services => counts[3],
            StartupSubTab::Extensions => counts[4],
        };
        let label = format!(" {} ({count}) ", t(locale, tab.label_key()));
        let width = crate::tui::format::display_width(&label);
        hits.push(
            Rect::new(x, area.y, width, 1),
            HitTarget::StartupSubTab(tab),
        );
        x = x.saturating_add(width + 1);
        spans.push(Span::styled(
            label,
            if tab == active {
                theme.pill_active()
            } else {
                theme.pill_muted()
            },
        ));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}

/// Draws autostart action buttons and the status hint.
fn draw_action_bar(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let mut spans = Vec::new();
    let mut x = area.x;
    if app.startup_loading() {
        let spinner = SPINNER[app.ticks() % SPINNER.len()];
        spans.push(Span::styled(
            format!(" {spinner} "),
            Style::new().fg(theme.accent),
        ));
        spans.push(Span::styled(
            format!("{} ", t(locale, "startup.scanning")),
            theme.muted(),
        ));
    } else if let Some(entry) = app.startup_selected_entry() {
        let busy = app.startup_action_busy();
        let mut push_button = |spans: &mut Vec<Span<'static>>,
                               x: &mut u16,
                               label: String,
                               target: HitTarget,
                               enabled: bool| {
            let width = crate::tui::format::display_width(&label);
            hits.push(Rect::new(*x, area.y, width, 1), target);
            *x = x.saturating_add(width + 1);
            spans.push(Span::styled(
                label,
                if enabled {
                    theme.pill_muted()
                } else {
                    theme.muted()
                },
            ));
            spans.push(Span::raw(" "));
        };
        let running = entry.running == Some(true);
        let stop_label = if running {
            format!(" t {} ", t(locale, "startup.actionStop"))
        } else {
            format!(" t {} ", t(locale, "startup.actionStart"))
        };
        push_button(
            &mut spans,
            &mut x,
            stop_label,
            HitTarget::PrimaryAction,
            !busy
                && (if running {
                    entry.can_stop
                } else {
                    entry.can_start
                }),
        );
        let toggle_label = if entry.state == chipacabra_core::autostart::StartupState::Disabled {
            format!(" e {} ", t(locale, "startup.actionEnable"))
        } else {
            format!(" e {} ", t(locale, "startup.actionDisable"))
        };
        push_button(
            &mut spans,
            &mut x,
            toggle_label,
            HitTarget::SecondaryAction,
            !busy && entry.can_toggle,
        );
        if app.startup_linked_app(entry).is_some() {
            push_button(
                &mut spans,
                &mut x,
                format!(" o {} ", t(locale, "startup.actionApp")),
                HitTarget::TertiaryAction,
                !busy,
            );
        }
        push_button(
            &mut spans,
            &mut x,
            format!(" x {} ", t(locale, "startup.actionDelete")),
            HitTarget::StartupDelete,
            !busy && entry.can_delete,
        );
    }
    let mut hint = t(locale, "startup.hint").to_owned();
    if app.startup_warning_count() > 0 {
        let _ = write!(hint, " · {} warning(s)", app.startup_warning_count());
    }
    spans.push(Span::styled(hint, theme.muted()));
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}

/// Draws the delete confirmation modal with checkboxes.
pub(super) fn draw_startup_delete_modal(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &StartupDeleteModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 88, 16);
    hits.modal_area = popup;
    let check = |enabled: bool| if enabled { "[x]" } else { "[ ]" };
    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!(" {}", t(locale, "startup.deleteTitle")),
            theme.strong(),
        )),
        Line::from(Span::styled(
            format!(" {}", modal.name),
            Style::new().fg(theme.accent),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!(" {} {}", check(true), t(locale, "startup.delete.entry")),
            Style::new().fg(theme.text),
        )),
        Line::from(Span::styled(
            format!(
                " {} {}  [c]",
                check(modal.clean_related),
                t(locale, "startup.delete.leftovers")
            ),
            Style::new().fg(theme.text),
        )),
    ];
    if let Some(name) = modal.linked_name.as_deref() {
        lines.push(Line::from(Span::styled(
            format!(
                " {} {} {name}  [u]",
                check(modal.uninstall_app),
                t(locale, "startup.delete.uninstallApp")
            ),
            Style::new().fg(theme.text),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            format!(" {}", t(locale, "startup.delete.noApp")),
            theme.muted(),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(" {}", t(locale, "startup.delete.hint")),
        Style::new().fg(theme.warn),
    )));
    let paragraph = Paragraph::new(lines)
        .wrap(ratatui::widgets::Wrap { trim: false })
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(theme.warn))
                .style(theme.surface_style())
                .title(Span::styled(
                    format!(" {} ", t(locale, "startup.actionDelete")),
                    Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
                )),
        );
    frame.render_widget(Clear, popup);
    frame.render_widget(paragraph, popup);
}
