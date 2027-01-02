//! Top workspace toolbar (title, search, provider filter, group, sort) and clickable banners.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::icons;
use crate::tui::app::{App, NO_SOURCE_PROVIDER};
use crate::tui::format;
use crate::tui::i18n::{t, t_fmt};
use crate::tui::model::{GroupMode, HitMap, HitTarget, Section};
use crate::tui::sort::UpdateSortMode;

/// Draws the 1-line workspace toolbar with clipped hitboxes for every interactive pill.
#[expect(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "draws every contextual toolbar pill in one horizontal pass"
)]
pub(super) fn draw_toolbar(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let compact = area.width < 96;
    let title = t(locale, app.section().title_key());

    let mut spans = vec![Span::styled(format!(" {title} "), theme.strong())];
    let mut x = area
        .x
        .saturating_add(format::display_width(&format!(" {title} ")));

    // Search pill
    let search_text = if app.filter_editing() {
        format!(" / {}_ ", app.filter())
    } else if !app.filter().is_empty() {
        format!(" / {} [Esc] ", app.filter())
    } else if compact {
        " / ".to_owned()
    } else {
        format!(" {} ", t(locale, "toolbar.searchHint"))
    };
    let search_w = format::display_width(&search_text);
    hits.push_clipped(Rect::new(x, area.y, search_w, 1), area, HitTarget::Search);
    x = x.saturating_add(search_w + 1);
    let search_style = if app.filter_editing() {
        Style::new()
            .fg(theme.on_accent)
            .bg(theme.warn)
            .add_modifier(Modifier::BOLD)
    } else if !app.filter().is_empty() {
        theme.pill_active()
    } else {
        theme.pill_muted()
    };
    spans.push(Span::styled(search_text, search_style));
    spans.push(Span::raw(" "));

    // Multi-select provider filter pill (Updates, System & Apps)
    if matches!(
        app.section(),
        Section::Updates | Section::System | Section::Apps
    ) && (app.available_providers().len() > 1 || !app.provider_filters().is_empty())
    {
        let filters = app.provider_filters();
        let label = match filters.len() {
            0 if compact => format!(" [p] {} ", t(locale, "apps.subAll")),
            0 => format!(" [p] {} ", t(locale, "toolbar.providerAll")),
            1 => {
                let first = filters.iter().next().map_or("", String::as_str);
                let display = match first {
                    NO_SOURCE_PROVIDER => t(locale, "apps.subUnmanaged"),
                    "wsl" => "WSL2",
                    other => other,
                };
                if compact {
                    format!(" [p] {display} ")
                } else {
                    format!(" [p] {}: {display} ", t(locale, "toolbar.providerPrefix"))
                }
            }
            n if compact => format!(" [p] {n} "),
            n => format!(" [p] {}: {n} ", t(locale, "toolbar.providerPrefix")),
        };
        let width = format::display_width(&label);
        hits.push_clipped(
            Rect::new(x, area.y, width, 1),
            area,
            HitTarget::ProviderFilter,
        );
        x = x.saturating_add(width + 1);
        let style = if filters.is_empty() {
            theme.pill_muted()
        } else {
            theme.pill_active()
        };
        spans.push(Span::styled(label, style));
        spans.push(Span::raw(" "));
    }

    // Group mode toggle (Updates & System)
    if matches!(app.section(), Section::Updates | Section::System) {
        let label = match app.group_mode() {
            GroupMode::Flat => format!(" [g] {} ", t(locale, "toolbar.groupFlat")),
            GroupMode::ByProvider => format!(" [g] {} ", t(locale, "toolbar.groupProvider")),
        };
        let width = format::display_width(&label);
        hits.push_clipped(Rect::new(x, area.y, width, 1), area, HitTarget::GroupToggle);
        x = x.saturating_add(width + 1);
        let style = if app.group_mode() == GroupMode::ByProvider {
            theme.pill_active()
        } else {
            theme.pill_muted()
        };
        spans.push(Span::styled(label, style));
        spans.push(Span::raw(" "));

        // Sort pill (Updates & System)
        let sort_mode = app.sort_mode();
        let sort_label = if compact && sort_mode == UpdateSortMode::Default {
            format!(" [S] {} ", t(locale, "toolbar.sortPrefix"))
        } else if compact {
            format!(" [S] {} ", t(locale, sort_mode.label_key()))
        } else {
            format!(
                " [S] {}: {} ",
                t(locale, "toolbar.sortPrefix"),
                t(locale, sort_mode.label_key())
            )
        };
        let sort_w = format::display_width(&sort_label);
        hits.push_clipped(Rect::new(x, area.y, sort_w, 1), area, HitTarget::SortCycle);
        x = x.saturating_add(sort_w + 1);
        let sort_style = if sort_mode == UpdateSortMode::Default {
            theme.pill_muted()
        } else {
            theme.pill_active()
        };
        spans.push(Span::styled(sort_label, sort_style));
        spans.push(Span::raw(" "));
    }

    // Clickable ignored sources indicator (Updates & System)
    if matches!(app.section(), Section::Updates | Section::System) && app.ignored_update_count() > 0
    {
        let label = format!(
            " {}: {} ",
            t(locale, "toolbar.ignoredPrefix"),
            app.ignored_update_count()
        );
        let width = format::display_width(&label);
        hits.push_clipped(
            Rect::new(x, area.y, width, 1),
            area,
            HitTarget::IgnoredIndicator,
        );
        x = x.saturating_add(width + 1);
        spans.push(Span::styled(label, theme.pill_muted()));
        spans.push(Span::raw(" "));
    }

    // Startup section toggles: advanced list and detailed scan.
    if app.section() == Section::Startup {
        let on_off = t(
            locale,
            if app.startup_advanced() {
                "settings.on"
            } else {
                "settings.off"
            },
        );
        let advanced_label = format!(" [v] {}: {on_off} ", t(locale, "startup.advanced"));
        let width = format::display_width(&advanced_label);
        hits.push_clipped(
            Rect::new(x, area.y, width, 1),
            area,
            HitTarget::StartupAdvanced,
        );
        x = x.saturating_add(width + 1);
        spans.push(Span::styled(
            advanced_label,
            if app.startup_advanced() {
                theme.pill_active()
            } else {
                theme.pill_muted()
            },
        ));
        spans.push(Span::raw(" "));

        let detailed_label = format!(" [D] {} ", t(locale, "startup.detailed"));
        let width = format::display_width(&detailed_label);
        hits.push_clipped(
            Rect::new(x, area.y, width, 1),
            area,
            HitTarget::StartupDetailed,
        );
        x = x.saturating_add(width + 1);
        spans.push(Span::styled(detailed_label, theme.pill_muted()));
        spans.push(Span::raw(" "));
    }

    // Refresh pill
    let refresh_label = format!(" {} r ", icons::REFRESH);
    let refresh_w = format::display_width(&refresh_label);
    hits.push_clipped(Rect::new(x, area.y, refresh_w, 1), area, HitTarget::Refresh);
    spans.push(Span::styled(refresh_label, theme.pill_muted()));

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}

/// Returns the highest-priority contextual alert banner, if any.
pub(super) fn active_banner(app: &App) -> Option<(String, bool)> {
    let locale = app.locale();
    if !app.blockers().is_empty() {
        let list = chipacabra_core::blockers::describe(app.blockers());
        return Some((t_fmt(locale, "banner.blockers", &[("list", &list)]), false));
    }
    if !app.failed_updates().is_empty() {
        let n = app.failed_updates().len().to_string();
        return Some((t_fmt(locale, "banner.failedUpdates", &[("n", &n)]), true));
    }
    if !app.failed_operations().is_empty() {
        let n = app.failed_operations().len().to_string();
        return Some((t_fmt(locale, "banner.failedOperations", &[("n", &n)]), true));
    }
    if !app.errors().is_empty() {
        let n = app.errors().len().to_string();
        return Some((t_fmt(locale, "banner.providerErrors", &[("n", &n)]), true));
    }
    if let Some(error) = app.results().sync_error.as_deref() {
        let short = error.replace('\n', "; ");
        return Some((
            t_fmt(locale, "banner.syncError", &[("error", &short)]),
            false,
        ));
    }
    if let Some(batch) = app.interrupted() {
        let done = batch.completed.to_string();
        let total = batch.total.to_string();
        return Some((
            t_fmt(
                locale,
                "banner.interrupted",
                &[("kind", &batch.kind), ("done", &done), ("total", &total)],
            ),
            false,
        ));
    }
    if let Some(error) = app.mouse_error() {
        let short = error.replace('\n', "; ");
        return Some((
            t_fmt(locale, "banner.mouseUnavailable", &[("error", &short)]),
            true,
        ));
    }
    None
}

/// Renders one clickable contextual alert banner line.
pub(super) fn draw_banner(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    text: &str,
    is_error: bool,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let color = if is_error { theme.danger } else { theme.warn };
    let icon = if is_error {
        format!(" {} ", icons::ERROR)
    } else {
        format!(" {} ", icons::WARN)
    };
    hits.push_clipped(area, area, HitTarget::BannerAction);
    let line = Line::from(vec![
        Span::styled(icon, Style::new().fg(color).add_modifier(Modifier::BOLD)),
        Span::styled(text.to_owned(), Style::new().fg(color)),
    ]);
    frame.render_widget(Paragraph::new(line).style(theme.surface_style()), area);
}
