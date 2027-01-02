//! Rendering of the Startup (autostart inventory) section and its Delete modal.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table, TableState};

use super::SPINNER;
use super::icons::{self, SELECTED_SYMBOL};
use super::modal_frame::{ModalButton, draw_modal_shell};
use super::popup_rect;
use super::sections::{draw_empty, register_table_hits};
use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::{
    startup_scope_label, startup_source_label, startup_state_label, startup_trigger_label, t, t_fmt,
};
use crate::tui::model::{HitMap, HitTarget, ModalButtonId, StartupDeleteModal, StartupSubTab};

/// Minimum width to include Trigger and Scope columns in the Startup table.
const FULL_COLS_MIN_WIDTH: u16 = 78;

/// Draws the autostart table plus its sub-tabs and action bar.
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
            let full_cols = table_area.width >= FULL_COLS_MIN_WIDTH;
            let header_cells = if full_cols {
                vec![
                    Cell::from(t(locale, "startup.colName")),
                    Cell::from(t(locale, "startup.colSource")),
                    Cell::from(t(locale, "startup.colState")),
                    Cell::from(t(locale, "startup.colTrigger")),
                    Cell::from(t(locale, "startup.colScope")),
                    Cell::from(t(locale, "startup.colProgram")),
                ]
            } else {
                vec![
                    Cell::from(t(locale, "startup.colName")),
                    Cell::from(t(locale, "startup.colSource")),
                    Cell::from(t(locale, "startup.colState")),
                    Cell::from(t(locale, "startup.colProgram")),
                ]
            };
            let header = Row::new(header_cells).style(theme.muted().add_modifier(Modifier::BOLD));

            let rows: Vec<Row> = visible
                .iter()
                .map(|entry| build_startup_row(app, entry, full_cols))
                .collect();

            let widths: Vec<Constraint> = if full_cols {
                vec![
                    Constraint::Min(18),
                    Constraint::Length(14),
                    Constraint::Length(10),
                    Constraint::Length(10),
                    Constraint::Length(9),
                    Constraint::Min(16),
                ]
            } else {
                vec![
                    Constraint::Min(16),
                    Constraint::Length(13),
                    Constraint::Length(10),
                    Constraint::Min(14),
                ]
            };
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

/// Draws the segmented entity sub-tab strip for Startup with clipped hitboxes.
fn draw_sub_tabs(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let counts = app.startup_tab_counts();
    let active = app.startup_sub_tab();
    let mut spans = vec![Span::raw(" ")];
    let mut x = area.x.saturating_add(1);
    for tab in app.startup_available_tabs() {
        let count = match tab {
            StartupSubTab::All => counts[0],
            StartupSubTab::Apps => counts[1],
            StartupSubTab::Tasks => counts[2],
            StartupSubTab::Services => counts[3],
            StartupSubTab::Extensions => counts[4],
        };
        let label = format!(" {} ({count}) ", t(locale, tab.label_key()));
        let width = format::display_width(&label);
        hits.push_clipped(
            Rect::new(x, area.y, width, 1),
            area,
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

/// Draws autostart action buttons (hitboxes only on enabled buttons) and warning count.
/// Builds one display row for the Startup table.
fn build_startup_row(
    app: &App,
    entry: &chipacabra_core::autostart::StartupEntry,
    full_cols: bool,
) -> Row<'static> {
    let theme = app.theme();
    let locale = app.locale();
    let mut name = entry.name.clone();
    if entry.hidden {
        name.push_str(" · ");
        name.push_str(t(locale, "startup.flagHidden"));
    }
    if entry.orphaned {
        name.push_str(" · ");
        name.push_str(t(locale, "startup.flagMissing"));
    }
    if let Some(running) = entry.running {
        let live_key = if running {
            "startup.liveRunning"
        } else {
            "startup.liveStopped"
        };
        name.push_str(" · ");
        name.push_str(t(locale, live_key));
    }
    let state_style = match entry.state {
        chipacabra_core::autostart::StartupState::Enabled => Style::new().fg(theme.fresh),
        chipacabra_core::autostart::StartupState::Disabled
        | chipacabra_core::autostart::StartupState::Unknown => theme.muted(),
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
    let mut cells = vec![
        Cell::from(name).style(name_style),
        Cell::from(startup_source_label(locale, entry.source)).style(Style::new().fg(theme.accent)),
        Cell::from(startup_state_label(locale, entry.state)).style(state_style),
    ];
    if full_cols {
        cells.push(Cell::from(startup_trigger_label(locale, entry.trigger)).style(theme.muted()));
        cells.push(Cell::from(startup_scope_label(locale, entry.scope)).style(theme.muted()));
    }
    cells.push(Cell::from(program).style(theme.muted()));
    Row::new(cells)
}

#[expect(
    clippy::too_many_lines,
    reason = "renders contextual startup action bar pills and click hitboxes"
)]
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
                               enabled: bool,
                               danger: bool| {
            let width = format::display_width(&label);
            if enabled {
                hits.push_clipped(Rect::new(*x, area.y, width, 1), area, target);
            }
            *x = x.saturating_add(width + 1);
            let style = if !enabled {
                theme.muted()
            } else if danger {
                theme.pill_danger()
            } else {
                theme.pill_muted()
            };
            spans.push(Span::styled(label, style));
            spans.push(Span::raw(" "));
        };
        let running = entry.running == Some(true);
        let stop_label = if running {
            format!(" [t] {} ", t(locale, "startup.actionStop"))
        } else {
            format!(" [t] {} ", t(locale, "startup.actionStart"))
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
            false,
        );
        let toggle_label = if entry.state == chipacabra_core::autostart::StartupState::Disabled {
            format!(" [e] {} ", t(locale, "startup.actionEnable"))
        } else {
            format!(" [e] {} ", t(locale, "startup.actionDisable"))
        };
        push_button(
            &mut spans,
            &mut x,
            toggle_label,
            HitTarget::SecondaryAction,
            !busy && entry.can_toggle,
            false,
        );
        if app.startup_linked_app(entry).is_some() {
            push_button(
                &mut spans,
                &mut x,
                format!(" [o] {} ", t(locale, "startup.actionApp")),
                HitTarget::TertiaryAction,
                !busy,
                false,
            );
        }
        push_button(
            &mut spans,
            &mut x,
            format!(" [x] {} ", t(locale, "startup.actionDelete")),
            HitTarget::StartupDelete,
            !busy && entry.can_delete,
            true,
        );
    }
    if app.startup_warning_count() > 0 {
        let warn = t_fmt(
            locale,
            "startup.warningsCount",
            &[("n", &app.startup_warning_count().to_string())],
        );
        spans.push(Span::styled(
            format!(" {warn}"),
            Style::new().fg(theme.warn),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}

/// Draws the delete confirmation modal with clickable checkboxes, buttons and service warning.
#[expect(
    clippy::too_many_lines,
    reason = "renders startup delete confirmation modal with checkboxes and service warning"
)]
pub(super) fn draw_startup_delete_modal(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &StartupDeleteModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let height = if modal.service_warning { 16 } else { 14 };
    let popup = popup_rect(area, 88, height);
    let buttons = vec![
        ModalButton::danger(
            format!("[Enter/y] {}", t(locale, "startup.actionDelete")),
            ModalButtonId::Confirm,
            theme,
        ),
        ModalButton::muted(
            format!("[Esc/n] {}", t(locale, "modal.cancelBtn")),
            ModalButtonId::Cancel,
            theme,
        ),
    ];
    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "startup.actionDelete")),
        theme.warn,
        Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
        theme,
        &buttons,
        hits,
    );

    let check = |enabled: bool| if enabled { "[x]" } else { "[ ]" };
    let mut lines = vec![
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
            theme.muted(),
        )),
    ];

    let leftovers_y = body.y.saturating_add(lines.len() as u16);
    hits.push_clipped(
        Rect::new(body.x, leftovers_y, body.width, 1),
        body,
        HitTarget::ModalCheck(0),
    );
    lines.push(Line::from(Span::styled(
        format!(
            " {} {}  [c]",
            check(modal.clean_related),
            t(locale, "startup.delete.leftovers")
        ),
        Style::new().fg(theme.text),
    )));

    if let Some(name) = modal.linked_name.as_deref() {
        let can_uninstall = modal.linked_key.is_some();
        if can_uninstall {
            let uninstall_y = body.y.saturating_add(lines.len() as u16);
            hits.push_clipped(
                Rect::new(body.x, uninstall_y, body.width, 1),
                body,
                HitTarget::ModalCheck(1),
            );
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
                format!(
                    " [ ] {} {name} ({})",
                    t(locale, "startup.delete.uninstallApp"),
                    t(locale, "startup.delete.cannotUninstall")
                ),
                theme.muted(),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            format!(" {}", t(locale, "startup.delete.noApp")),
            theme.muted(),
        )));
    }

    if modal.service_warning {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!(
                " {} {}",
                icons::WARN,
                t(locale, "startup.delete.serviceWarning")
            ),
            Style::new().fg(theme.danger).add_modifier(Modifier::BOLD),
        )));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(ratatui::widgets::Wrap { trim: false })
            .style(theme.surface_style()),
        body,
    );
}
