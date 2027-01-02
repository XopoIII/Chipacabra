//! Full-pane cold-start scan card and compact non-blocking operation progress strip.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Gauge, Paragraph};

use super::super::SPINNER;
use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::t;
use crate::tui::model::{Phase, Section};

/// Full-pane cold-start scan progress card when no cached results exist yet.
pub(in crate::tui::ui) fn draw_checking(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let locale = app.locale();
    let spinner = SPINNER[app.ticks() % SPINNER.len()];
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.border_focus))
        .style(theme.surface_style())
        .title(format!(" {spinner} {} ", t(locale, "updates.scanTitle")));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }
    let [gauge_area, _, log_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(inner);

    let pct = app.check_percent();
    let gauge = Gauge::default()
        .gauge_style(Style::new().fg(theme.accent).bg(theme.bg_elevated))
        .ratio(f64::from(pct) / 100.0)
        .label(format!("{pct}%  {}  [Esc]", app.status()));
    frame.render_widget(gauge, gauge_area);

    let stage_lines: Vec<Line> = app
        .check_stages()
        .iter()
        .rev()
        .take(usize::from(log_area.height))
        .map(|(p, label)| {
            Line::from(vec![
                Span::styled(format!("  {p:>3}%  "), Style::new().fg(theme.accent)),
                Span::styled(label.clone(), theme.muted()),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(stage_lines), log_area);
}

/// Compact 2-line non-blocking operation progress strip above the active section table
/// so the user can freely switch tabs and inspect items during background operations.
pub(in crate::tui::ui) fn draw_operation_strip(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let locale = app.locale();
    let spinner = SPINNER[app.ticks() % SPINNER.len()];
    let [gauge_area, hint_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

    let (ratio, color, label) = match app.phase() {
        Phase::Installing => {
            let (done, total, current) = app
                .progress()
                .cloned()
                .unwrap_or_else(|| (0, 1, t(locale, "updates.preparing").to_owned()));
            let ratio = if total == 0 {
                0.0
            } else {
                (done as f64 / total as f64).clamp(0.0, 1.0)
            };
            let shown = if total == 0 { 0 } else { (done + 1).min(total) };
            let elapsed = app
                .stage_elapsed_secs()
                .map_or_else(String::new, |s| format!(" ({})", format::format_elapsed(s)));
            let stage = app
                .install_stage()
                .map_or_else(String::new, |s| format!(" · {s}"));
            (
                ratio,
                theme.accent,
                format!(
                    "{spinner} {} {shown}/{total} {current}{stage}{elapsed}",
                    t(locale, "updates.installingTitle")
                ),
            )
        }
        Phase::Uninstalling => {
            let (done, total, current) = app
                .progress()
                .cloned()
                .unwrap_or_else(|| (0, 1, t(locale, "updates.preparing").to_owned()));
            let ratio = if total == 0 {
                0.0
            } else {
                (done as f64 / total as f64).clamp(0.0, 1.0)
            };
            let shown = if total == 0 { 0 } else { (done + 1).min(total) };
            let elapsed = app
                .stage_elapsed_secs()
                .map_or_else(String::new, |s| format!(" ({})", format::format_elapsed(s)));
            (
                ratio,
                theme.danger,
                format!(
                    "{spinner} {} {shown}/{total} {current}{elapsed}",
                    t(locale, "updates.uninstallingTitle")
                ),
            )
        }
        Phase::Checking => {
            let (pct, text) = if app.section() == Section::System
                && let Some((sp, sl)) = app.system_progress()
            {
                (sp, sl.to_owned())
            } else {
                (app.check_percent(), app.status().to_owned())
            };
            (
                f64::from(pct) / 100.0,
                theme.accent,
                format!("{spinner} {pct}%  {text}"),
            )
        }
        Phase::Ready if app.system_checking() => {
            let (pct, text) = app
                .system_progress()
                .map_or((0, t(locale, "updates.scanTitle")), |(p, l)| (p, l));
            (
                f64::from(pct) / 100.0,
                theme.accent,
                format!("{spinner} {pct}%  {text}"),
            )
        }
        _ => (0.5, theme.warn, format!("{spinner} {}", app.status())),
    };

    let gauge = Gauge::default()
        .gauge_style(Style::new().fg(color).bg(theme.bg_elevated))
        .ratio(ratio)
        .label(label);
    frame.render_widget(gauge, gauge_area);

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(" {}", t(locale, "bar.cancelHint")),
            theme.muted(),
        )))
        .style(theme.surface_style()),
        hint_area,
    );
}
