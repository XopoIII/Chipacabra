//! Adaptive 3-zone rendering of the terminal UI (Rail + Workspace + Inspector).

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, TableState};

use super::app::App;
use super::i18n::t;
use super::model::{HitMap, Phase, Section};

mod activity;
mod apps;
mod aur_picker;
mod brand_ui;
mod cleanup;
mod icons;
mod inspector;
mod maintenance_paths;
mod modal_frame;
mod modals;
mod overlays;
mod provider_filter;
mod rail;
#[cfg(test)]
mod screenshot_export;
mod sections;
mod self_update;
mod settings;
mod skip;
mod startup;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_parity;
mod toolbar;
mod updates;

pub(super) const SPINNER: [&str; 8] = icons::SPINNER;

/// Minimum terminal width for the left Navigation Rail.
const WIDE_RAIL_WIDTH: u16 = 96;
/// Minimum terminal width for the right live Inspector split-pane.
const WIDE_INSPECTOR_WIDTH: u16 = 122;

/// Scroll bounds collected during frame rendering so scroll offsets never overshoot EOF.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::tui) struct DrawBounds {
    /// Maximum vertical scroll offset for the right Inspector pane.
    pub inspector: u16,
    /// Maximum vertical scroll offset for the active Detail overlay.
    pub detail: u16,
    /// Maximum vertical scroll offset for the active Doctor modal.
    pub doctor: u16,
}

/// Renders one frame of the terminal UI, populates `hits` and returns scroll bounds.
pub(super) fn draw(
    frame: &mut Frame,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) -> DrawBounds {
    hits.clear();
    let mut bounds = DrawBounds::default();
    let area = frame.area();
    let theme = app.theme();

    // Paint base canvas background (no-op in Terminal ANSI mode since bg_base == Reset).
    frame.render_widget(Block::default().style(theme.base_style()), area);

    let [main_area, footer_area] =
        Layout::vertical([Constraint::Min(8), Constraint::Length(2)]).areas(area);

    let use_rail = area.width >= WIDE_RAIL_WIDTH;
    let use_inspector = app.show_inspector() && area.width >= WIDE_INSPECTOR_WIDTH;

    if use_rail && use_inspector {
        let [rail_area, work_area, insp_area] = Layout::horizontal([
            Constraint::Length(24),
            Constraint::Min(48),
            Constraint::Length(38),
        ])
        .areas(main_area);
        rail::draw_rail(frame, rail_area, app, hits);
        draw_workspace(frame, work_area, app, table_state, hits);
        bounds.inspector = inspector::draw_inspector(frame, insp_area, app, hits);
    } else if use_rail {
        let [rail_area, work_area] =
            Layout::horizontal([Constraint::Length(24), Constraint::Min(40)]).areas(main_area);
        rail::draw_rail(frame, rail_area, app, hits);
        draw_workspace(frame, work_area, app, table_state, hits);
    } else {
        let [tabs_area, work_area] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(6)]).areas(main_area);
        rail::draw_top_tabs(frame, tabs_area, app, hits);
        draw_workspace(frame, work_area, app, table_state, hits);
    }

    draw_footer(frame, footer_area, app);

    draw_modals(frame, area, app, hits, &mut bounds);

    bounds
}

/// Renders active overlays and modals in exact Z-order (lowest first, highest on top).
fn draw_modals(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    hits: &mut HitMap,
    bounds: &mut DrawBounds,
) {
    if let Some(detail) = app.detail() {
        bounds.detail = overlays::draw_detail(frame, area, app, detail, hits);
    }
    if let Some(modal) = app.quarantine_modal() {
        overlays::draw_quarantine(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.doctor_modal() {
        bounds.doctor = overlays::draw_doctor(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.maintenance_paths_modal() {
        maintenance_paths::draw_maintenance_paths_modal(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.provider_filter_modal() {
        provider_filter::draw_provider_filter_modal(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.skip_modal() {
        skip::draw_skip_modal(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.startup_delete_modal() {
        startup::draw_startup_delete_modal(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.settings_modal() {
        settings::draw_settings(frame, area, app, modal, hits);
    }
    if let Some(modal) = app.self_update_modal() {
        self_update::draw_self_update(frame, area, app, modal, hits);
    }
    if let Some(state) = app.learn_state() {
        modals::draw_learn(frame, area, app, state, hits);
    }
    if let Some(modal) = app.uninstall_modal() {
        modals::draw_uninstall(frame, area, app, modal, hits);
    }
    if let Some(picker) = app.aur_picker() {
        aur_picker::draw_aur_picker(frame, area, app, picker, hits);
    }
    if let Some(confirm) = app.confirm_state() {
        overlays::draw_confirm(frame, area, app, confirm, hits);
    }
}

/// Draws the central workspace: toolbar + optional alert banner + optional non-blocking
/// progress strip + active section body (users can browse all sections freely while busy).
fn draw_workspace(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    table_state: &mut TableState,
    hits: &mut HitMap,
) {
    let banner = toolbar::active_banner(app);
    let body_area = if let Some((text, is_error)) = banner {
        let [tool_area, banner_area, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(4),
        ])
        .areas(area);
        toolbar::draw_toolbar(frame, tool_area, app, hits);
        toolbar::draw_banner(frame, banner_area, app, &text, is_error, hits);
        body
    } else {
        let [tool_area, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(4)]).areas(area);
        toolbar::draw_toolbar(frame, tool_area, app, hits);
        body
    };

    // Cold-start first check with no cached data shows the full check card on Updates/Apps/Cleanup.
    if app.phase() == Phase::Checking
        && !app.has_cached_results()
        && matches!(
            app.section(),
            Section::Updates | Section::Apps | Section::Cleanup
        )
    {
        updates::draw_checking(frame, body_area, app);
        return;
    }

    // Independent System scan on cold start with no cached system updates shows system progress.
    let show_op_strip = should_show_operation_strip(app);
    let section_area = if show_op_strip && body_area.height >= 6 {
        let [strip_area, rest] =
            Layout::vertical([Constraint::Length(2), Constraint::Min(4)]).areas(body_area);
        updates::draw_operation_strip(frame, strip_area, app);
        rest
    } else {
        body_area
    };

    match app.section() {
        Section::Updates | Section::System => {
            updates::draw_body(frame, section_area, app, table_state, hits);
        }
        section => sections::draw_body(frame, section_area, app, table_state, section, hits),
    }
}

/// Whether a compact non-blocking progress strip should appear above the active section table.
fn should_show_operation_strip(app: &App) -> bool {
    match app.phase() {
        Phase::Installing
        | Phase::Uninstalling
        | Phase::Cleaning
        | Phase::Maintaining
        | Phase::Fixing
        | Phase::Planning => true,
        Phase::Checking => app.has_cached_results() || app.section() == Section::System,
        Phase::Ready => app.section() == Section::System && app.system_checking(),
    }
}

/// Human-readable localized phase label.
fn phase_label(app: &App) -> &'static str {
    let locale = app.locale();
    match app.phase() {
        Phase::Checking => t(locale, "phase.checking"),
        Phase::Ready => t(locale, "phase.ready"),
        Phase::Installing => t(locale, "phase.installing"),
        Phase::Uninstalling => t(locale, "phase.uninstalling"),
        Phase::Cleaning => t(locale, "phase.cleaning"),
        Phase::Maintaining => t(locale, "phase.maintaining"),
        Phase::Fixing => t(locale, "phase.fixing"),
        Phase::Planning => t(locale, "phase.planning"),
    }
}

/// Bottom 2-line status bar + keyboard shortcuts hint.
fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let locale = app.locale();
    let [status_area, help_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

    let (dot, dot_color) = if app.busy() || app.system_checking() {
        (SPINNER[app.ticks() % SPINNER.len()], theme.accent)
    } else if !app.errors().is_empty() || !app.failed_updates().is_empty() {
        (icons::ERROR, theme.danger)
    } else {
        (icons::OK, theme.fresh)
    };

    let status_line = Line::from(vec![
        Span::styled(format!(" {dot} "), Style::new().fg(dot_color)),
        Span::styled(phase_label(app), Style::new().fg(dot_color)),
        Span::styled(" · ", theme.muted()),
        Span::styled(app.status().to_owned(), Style::new().fg(theme.text)),
    ]);
    frame.render_widget(
        Paragraph::new(status_line).style(theme.surface_style()),
        status_area,
    );

    let mut help = t(locale, "bar.helpHint").to_owned();
    if !app.mouse_enabled() {
        help.push_str(" · ");
        help.push_str(t(locale, "bar.mouseOff"));
    }
    let help_line = Line::from(Span::styled(format!(" {help}"), theme.muted()));
    frame.render_widget(
        Paragraph::new(help_line).style(theme.surface_style()),
        help_area,
    );
}

/// Centered popup rectangle with a margin.
pub(super) fn popup_rect(area: Rect, max_width: u16, max_height: u16) -> Rect {
    let width = area.width.saturating_sub(4).min(max_width);
    let height = area.height.saturating_sub(4).min(max_height);
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}
