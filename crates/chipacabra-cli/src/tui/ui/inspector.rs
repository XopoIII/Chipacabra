//! Right split-pane Inspector panel showing live metadata, security, release notes and overview.

use chipacabra_app::keys::install_source_label;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};

use crate::tui::app::{App, UpdateRow, row_update};
use crate::tui::format;
use crate::tui::i18n::{self, t};
use crate::tui::model::{CleanupSubTab, HitMap, Section};

mod items;
mod maintenance;
mod meta;
mod plan;
mod startup;

/// Draws the right Inspector panel and returns its maximum vertical scroll offset.
pub(super) fn draw_inspector(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) -> u16 {
    hits.inspector_area = area;
    let theme = app.theme();
    let (title, lines) = build_inspector_content(app);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.border))
        .style(theme.surface_style())
        .title(Span::styled(
            format!(" {title} "),
            Style::new()
                .fg(theme.text_muted)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    let total_lines = super::modal_frame::wrapped_line_count(&lines, inner.width);
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let max_scroll =
        u16::try_from(total_lines.saturating_sub(usize::from(inner.height))).unwrap_or(u16::MAX);
    let scroll = app.inspector_scroll().min(max_scroll);
    frame.render_widget(paragraph.scroll((scroll, 0)).block(block), area);
    max_scroll
}

/// Builds `(title, lines)` for the currently focused item or fallback System Overview.
fn build_inspector_content(app: &App) -> (&'static str, Vec<Line<'static>>) {
    let locale = app.locale();
    match app.section() {
        Section::Updates | Section::System => {
            let visible = app.updates_visible();
            if let Some(row) = visible.get(app.cursor())
                && let Some(update) = row_update(app.results(), row)
            {
                let is_skipped = matches!(row, UpdateRow::Skipped(_));
                return (
                    t(locale, "inspector.title"),
                    update_lines(app, update, is_skipped),
                );
            }
        }
        Section::Apps => {
            let visible = app.apps_visible();
            if let Some(row) = visible.get(app.cursor()) {
                return (t(locale, "inspector.title"), items::app_lines(app, row));
            }
        }
        Section::Cleanup => match app.cleanup_sub_tab() {
            CleanupSubTab::Leftovers => {
                let visible = app.leftovers_visible();
                if let Some(item) = visible.get(app.cursor()).copied() {
                    return (
                        t(locale, "inspector.title"),
                        items::leftover_lines(app, item),
                    );
                }
            }
            CleanupSubTab::Maintenance => {
                let visible = app.actions_visible();
                if let Some(action) = visible.get(app.cursor()).copied() {
                    return (
                        t(locale, "inspector.title"),
                        maintenance::maintenance_lines(app, action),
                    );
                }
            }
        },
        Section::Startup => {
            let visible = app.startup_entries_visible();
            if let Some(entry) = visible.get(app.cursor()).copied() {
                return (
                    t(locale, "inspector.title"),
                    startup::startup_lines(app, entry),
                );
            }
        }
        Section::Activity => {
            let visible = app.history_visible();
            if let Some(entry) = visible.get(app.cursor()).copied() {
                return (
                    t(locale, "inspector.title"),
                    items::activity_lines(app, entry),
                );
            }
        }
    }
    (t(locale, "inspector.overview"), overview_lines(app))
}

/// System overview shown when no item is focused.
fn overview_lines(app: &App) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let r = app.results();
    let reclaimable = if app.leftover_total_bytes() > 0 {
        chipacabra_core::storage::human_bytes(app.leftover_total_bytes())
    } else {
        r.leftovers.len().to_string()
    };
    let mut lines = vec![
        kv_line(
            t(locale, "inspector.statPending"),
            r.updates.len().to_string(),
            if r.updates.is_empty() {
                Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)
            },
            theme.muted(),
        ),
        kv_line(
            t(locale, "inspector.statUpToDate"),
            r.up_to_date.len().to_string(),
            Style::new().fg(theme.fresh),
            theme.muted(),
        ),
        kv_line(
            t(locale, "inspector.statReclaimable"),
            reclaimable,
            Style::new().fg(theme.warn),
            theme.muted(),
        ),
        kv_line(
            t(locale, "inspector.statNoSource"),
            r.unmanaged.len().to_string(),
            Style::new().fg(theme.text),
            theme.muted(),
        ),
        Line::from(""),
        Line::from(Span::styled(
            t(locale, "inspector.providers"),
            theme.strong(),
        )),
    ];
    let providers = crate::tui::app::provider_counts(r, Section::Activity);
    if providers.is_empty() {
        lines.push(Line::from(Span::styled("—", theme.muted())));
    } else {
        for (provider, count) in providers {
            lines.push(Line::from(vec![
                Span::styled(format!(" [{provider}]"), theme.provider_style(&provider)),
                Span::styled(format!(" · {count}"), theme.muted()),
            ]));
        }
    }
    lines
}

/// Inspector lines for an active or skipped update.
#[expect(
    clippy::too_many_lines,
    reason = "renders every metadata row, badge, plan and release notes for an update"
)]
fn update_lines(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    is_skipped: bool,
) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let installed_raw = update.app.version.as_ref().map(ToString::to_string);
    let installed = format::display_version(installed_raw.as_deref());
    let available = format::display_version(Some(&update.available));
    let bump = format::version_bump(installed_raw.as_deref(), &update.available);
    let provider = format::provider_label_localized(locale, update);

    let mut chips = vec![Span::styled(
        format!("[{provider}]"),
        theme.provider_style(&update.provider),
    )];
    if let Some(kind) = bump {
        chips.push(Span::raw(" "));
        chips.push(Span::styled(
            format!("[{}]", i18n::bump_label(locale, kind)),
            theme.bump_style(Some(kind)),
        ));
    }
    if update.is_pending_reboot() {
        chips.push(Span::raw(" "));
        chips.push(Span::styled(
            format!("[{}]", t(locale, "update.restartPending")),
            Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
        ));
    } else if update.requires_restart() {
        chips.push(Span::raw(" "));
        chips.push(Span::styled(
            format!("[{}]", t(locale, "update.restartRequired")),
            theme.muted(),
        ));
    }

    let mut lines = vec![
        Line::from(Span::styled(update.app.name.clone(), theme.strong())),
        Line::from(chips),
    ];
    meta::push_update_restart_notes(app, update, &mut lines);
    lines.push(Line::from(""));
    lines.push(kv_line(
        t(locale, "inspector.installed"),
        installed.clone(),
        Style::new().fg(theme.text),
        theme.muted(),
    ));
    lines.push(kv_line(
        t(locale, "inspector.available"),
        available.clone(),
        theme.bump_style(bump),
        theme.muted(),
    ));
    if installed_raw.as_deref().is_some_and(|raw| raw != installed) || update.available != available
    {
        let raw_inst = installed_raw.as_deref().unwrap_or("—");
        lines.push(kv_line(
            t(locale, "inspector.rawVersions"),
            format!("{raw_inst} -> {}", update.available),
            theme.muted(),
            theme.muted(),
        ));
    }
    if let Some(date) = &update.available_released {
        lines.push(kv_line(
            t(locale, "inspector.released"),
            date.clone(),
            theme.muted(),
            theme.muted(),
        ));
    }
    lines.push(Line::from(""));
    lines.push(kv_line(
        t(locale, "inspector.package"),
        update.package.clone(),
        Style::new().fg(theme.text),
        theme.muted(),
    ));
    if let Some(pub_name) = &update.app.publisher {
        lines.push(kv_line(
            t(locale, "inspector.publisher"),
            pub_name.clone(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    lines.push(kv_line(
        t(locale, "inspector.discovered"),
        install_source_label(update.app.source).to_owned(),
        theme.muted(),
        theme.muted(),
    ));
    if let Some(path) = chipacabra_app::keys::install_path(&update.app) {
        lines.push(kv_line(
            t(locale, "inspector.path"),
            path,
            theme.muted(),
            theme.muted(),
        ));
    }
    meta::push_update_meta(app, update, &mut lines);
    meta::push_update_security_and_hints(app, update, &mut lines);
    meta::push_update_blockers(app, update, &mut lines);
    lines.push(kv_line(
        t(locale, "inspector.cli"),
        format::cli_command_for_update(update),
        Style::new().fg(theme.accent),
        theme.muted(),
    ));
    plan::push_execution_plan(app, update, &mut lines);
    push_update_footer(app, update, is_skipped, &mut lines);
    lines
}

/// Appends release notes and context-accurate action hints to an update's Inspector lines.
fn push_update_footer(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    is_skipped: bool,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "inspector.releaseNotes"),
        theme.strong(),
    )));
    match &update.release_notes {
        Some(notes) => {
            let formatted = chipacabra_core::text::format_release_notes_plain(notes);
            for line in formatted.lines().take(60) {
                lines.push(Line::from(Span::styled(
                    line.to_owned(),
                    Style::new().fg(theme.text),
                )));
            }
        }
        None => lines.push(Line::from(Span::styled(
            t(locale, "inspector.noNotes"),
            theme.muted(),
        ))),
    }
    lines.push(Line::from(""));
    let mut hint = if is_skipped {
        t(locale, "inspector.hintsSkipped").to_owned()
    } else if update.is_pending_reboot() {
        t(locale, "inspector.hintsPendingReboot").to_owned()
    } else if app.section() == Section::System || update.is_system() {
        t(locale, "inspector.hintsSystem").to_owned()
    } else {
        t(locale, "inspector.hintsUpdate").to_owned()
    };
    if app.current_profile_rule().is_some() {
        hint.push_str("  ");
        hint.push_str(t(locale, "inspector.hintRemoveRule"));
    }
    lines.push(Line::from(Span::styled(
        hint,
        Style::new().fg(theme.accent),
    )));
}

/// Formats a compact `Label  Value` line.
pub(super) fn kv_line(
    label: &str,
    value: String,
    value_style: Style,
    label_style: Style,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<11} "), label_style),
        Span::styled(value, value_style),
    ])
}
