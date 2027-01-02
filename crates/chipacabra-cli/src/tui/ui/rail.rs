//! Left Navigation Rail (wide terminals) and adaptive compact top bar (narrow terminals).

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

use super::icons::{self, SELECTED};
use super::{SPINNER, brand_ui};
use crate::tui::app::App;
use crate::tui::app::doctor::DoctorHealth;
use crate::tui::format;
use crate::tui::i18n::t;
use crate::tui::model::{HitMap, HitTarget, Section};

/// Returns the self-update plan for the brand header only when the running
/// `cpc` binary itself has a strictly newer release available.
fn header_self_update(app: &App) -> Option<(&chipacabra_app::self_update::FullUpdatePlan, bool)> {
    let plan = app.available_self_update()?;
    plan.cli.as_ref()?;
    let current = chipacabra_core::version::AppVersion::parse(env!("CARGO_PKG_VERSION"));
    let target = chipacabra_core::version::AppVersion::parse(plan.version());
    (target > current).then_some((plan, false))
}

/// Draws the left Navigation Rail on wide terminals (`>= 96` cols).
pub(super) fn draw_rail(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.border))
        .style(theme.surface_style());
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 6 || inner.width < 10 {
        return;
    }

    let footer_height: u16 = if app.wsl_checking() { 5 } else { 4 };
    let has_update = header_self_update(app).is_some();
    let show_mascot = inner.height >= footer_height + 15 && inner.width >= 13;
    let brand_height: u16 = if show_mascot {
        if has_update { 9 } else { 8 }
    } else if inner.height >= footer_height + 9 {
        3
    } else {
        u16::from(inner.height >= footer_height + 7)
    };
    let nav_height = 6u16.min(inner.height.saturating_sub(brand_height));
    let actual_footer = footer_height.min(inner.height.saturating_sub(brand_height + nav_height));

    let [brand_area, nav_area, _, footer_area] = Layout::vertical([
        Constraint::Length(brand_height),
        Constraint::Length(nav_height),
        Constraint::Min(0),
        Constraint::Length(actual_footer),
    ])
    .areas(inner);

    if brand_height > 0 {
        draw_brand(frame, brand_area, app, show_mascot, hits);
    }
    draw_nav_items(frame, nav_area, app, hits);
    if actual_footer > 0 {
        draw_rail_footer(frame, footer_area, app, hits);
    }
}

/// Draws the pixel-art Chupacabra brand block at the top of the Rail,
/// including the clickable update badge when a newer release is available.
fn draw_brand(frame: &mut Frame, area: Rect, app: &App, show_mascot: bool, hits: &mut HitMap) {
    let theme = app.theme();
    let update = header_self_update(app);
    let badge_text = |plan: &chipacabra_app::self_update::FullUpdatePlan, gui_only: bool| {
        if gui_only {
            format!(" {} GUI v{} ", icons::UPDATE, plan.version())
        } else {
            format!(" {} v{} ", icons::UPDATE, plan.version())
        }
    };
    let lines = if show_mascot {
        let mut out = brand_ui::mascot_lines(area.width, app.theme_mode(), app.icon_color(), theme);
        let title = "Chipacabra";
        let ver = format!(" v{}", env!("CARGO_PKG_VERSION"));
        let label_len = title.len() + ver.len();
        let pad = usize::from(area.width).saturating_sub(label_len) / 2;
        out.push(Line::from(vec![
            Span::raw(" ".repeat(pad)),
            Span::styled(title, theme.strong()),
            Span::styled(ver, theme.muted()),
        ]));
        if let Some((plan, gui_only)) = update {
            let badge = badge_text(plan, gui_only);
            let badge_w = format::display_width(&badge);
            let badge_pad = usize::from(area.width).saturating_sub(usize::from(badge_w)) / 2;
            let badge_y = area.y.saturating_add(out.len() as u16);
            hits.push_clipped(
                Rect::new(area.x.saturating_add(badge_pad as u16), badge_y, badge_w, 1),
                area,
                HitTarget::SelfUpdate,
            );
            out.push(Line::from(vec![
                Span::raw(" ".repeat(badge_pad)),
                Span::styled(
                    badge,
                    Style::new()
                        .fg(theme.on_accent)
                        .bg(theme.fresh)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        }
        out
    } else if area.height == 1 {
        vec![Line::from(vec![
            Span::styled(" cp ", theme.pill_active()),
            Span::raw(" "),
            Span::styled("Chipacabra", theme.strong()),
        ])]
    } else {
        let mut ver_spans = vec![Span::styled(
            format!("    v{}", env!("CARGO_PKG_VERSION")),
            theme.muted(),
        )];
        if let Some((plan, gui_only)) = update {
            let badge = badge_text(plan, gui_only);
            let ver_w = format::display_width(&format!("    v{} ", env!("CARGO_PKG_VERSION")));
            let badge_w = format::display_width(&badge);
            hits.push_clipped(
                Rect::new(
                    area.x.saturating_add(ver_w),
                    area.y.saturating_add(1),
                    badge_w,
                    1,
                ),
                area,
                HitTarget::SelfUpdate,
            );
            ver_spans.push(Span::raw(" "));
            ver_spans.push(Span::styled(
                badge,
                Style::new()
                    .fg(theme.on_accent)
                    .bg(theme.fresh)
                    .add_modifier(Modifier::BOLD),
            ));
        }
        vec![
            Line::from(vec![
                Span::styled(" cp ", theme.pill_active()),
                Span::raw(" "),
                Span::styled("Chipacabra", theme.strong()),
            ]),
            Line::from(ver_spans),
        ]
    };
    frame.render_widget(Paragraph::new(lines), area);
}

/// Draws the primary navigation items with live count badges.
#[expect(
    clippy::too_many_lines,
    reason = "renders primary navigation rail items, live counts and click hitboxes"
)]
fn draw_nav_items(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let updates_count = app
        .results()
        .updates
        .iter()
        .filter(|update| !update.is_system())
        .count();
    let system_count = app
        .results()
        .updates
        .iter()
        .filter(|update| update.is_system())
        .count();
    let apps_count = app.results().up_to_date.len()
        + app.results().wsl_packages.len()
        + app.results().system_packages.len()
        + app.results().unmanaged.len();
    let leftover_bytes = app.leftover_total_bytes();
    let cleanup_badge = if leftover_bytes > 0 {
        chipacabra_core::storage::human_bytes(leftover_bytes)
    } else {
        app.results().leftovers.len().to_string()
    };
    let activity_count = app.history_len();

    let nav_specs = [
        (
            Section::Updates,
            updates_count.to_string(),
            updates_count > 0,
            false,
        ),
        (
            Section::System,
            if app.system_checking() && system_count == 0 {
                "…".to_owned()
            } else {
                system_count.to_string()
            },
            system_count > 0,
            false,
        ),
        (Section::Apps, apps_count.to_string(), false, false),
        (
            Section::Startup,
            if app.startup_report().is_some() {
                app.startup_total_count().to_string()
            } else {
                "…".to_owned()
            },
            false,
            false,
        ),
        (
            Section::Cleanup,
            cleanup_badge,
            false,
            !app.results().leftovers.is_empty(),
        ),
        (Section::Activity, activity_count.to_string(), false, false),
    ];

    for (idx, (section, badge, is_accent, is_warn)) in nav_specs.into_iter().enumerate() {
        let y = area.y.saturating_add(idx as u16);
        if y >= area.y.saturating_add(area.height) {
            break;
        }
        let row_rect = Rect::new(area.x, y, area.width, 1);
        hits.push_clipped(row_rect, area, HitTarget::Nav(section));

        let active = app.section() == section;
        let marker = if active { SELECTED } else { " " };
        let badge_text = format!(" {badge} ");
        let badge_w = usize::from(format::display_width(&badge_text));
        let max_label_w = usize::from(row_rect.width).saturating_sub(badge_w);
        let raw_label = format!(
            "{marker} {} {}",
            section.number(),
            t(locale, section.title_key())
        );
        let label = if usize::from(format::display_width(&raw_label)) > max_label_w {
            format::truncate(&raw_label, max_label_w)
        } else {
            raw_label
        };
        let pad = usize::from(row_rect.width)
            .saturating_sub(usize::from(format::display_width(&label)) + badge_w);

        let row_style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        let badge_style = if active {
            theme.pill_active()
        } else if is_accent {
            Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)
        } else if is_warn {
            Style::new().fg(theme.warn)
        } else {
            theme.muted()
        };

        let line = Line::from(vec![
            Span::styled(label, row_style),
            Span::styled(" ".repeat(pad), row_style),
            Span::styled(badge_text, badge_style),
        ]);
        frame.render_widget(Paragraph::new(line), row_rect);
    }
}

/// Draws the Rail footer utilities: clickable WSL scan indicator, Undo, Doctor and Settings.
fn draw_rail_footer(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let sep_rect = Rect::new(area.x, area.y, area.width, 1);
    frame.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(usize::from(area.width)),
            Style::new().fg(theme.border),
        )),
        sep_rect,
    );

    let mut y = area.y.saturating_add(1);
    let max_y = area.y.saturating_add(area.height);

    if app.wsl_checking() && y < max_y {
        let spinner = SPINNER[app.ticks() % SPINNER.len()];
        let pct = app.wsl_progress().map_or(0, |(p, _)| p);
        let rect = Rect::new(area.x, y, area.width, 1);
        hits.push_clipped(rect, area, HitTarget::WslProgress);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!(" {spinner} "), Style::new().fg(theme.fam_wsl)),
                Span::styled(t(locale, "nav.wslScan"), theme.muted()),
                Span::styled(format!(" {pct}%"), Style::new().fg(theme.fam_wsl)),
            ])),
            rect,
        );
        y = y.saturating_add(1);
    }

    if y < max_y {
        let rect = Rect::new(area.x, y, area.width, 1);
        hits.push_clipped(rect, area, HitTarget::Undo);
        let q_count = app.quarantine().len();
        let style = if q_count > 0 {
            Style::new().fg(theme.text)
        } else {
            theme.muted()
        };
        let badge = if q_count > 0 {
            format!(" [{q_count}]")
        } else {
            String::new()
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                footer_icon(icons::UNDO, theme.accent),
                Span::styled(t(locale, "nav.undo"), style),
                Span::styled(badge, theme.muted()),
            ])),
            rect,
        );
        y = y.saturating_add(1);
    }

    if y < max_y {
        let rect = Rect::new(area.x, y, area.width, 1);
        hits.push_clipped(rect, area, HitTarget::Doctor);
        let (dot_color, status_text) = match app.doctor_health() {
            DoctorHealth::Ok => (theme.fresh, t(locale, "doctor.statusOk")),
            DoctorHealth::Warn => (theme.warn, t(locale, "doctor.statusWarn")),
            DoctorHealth::Fail => (theme.danger, t(locale, "doctor.statusFail")),
            DoctorHealth::Unknown => (theme.text_muted, "…"),
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                footer_icon(icons::DOCTOR, dot_color),
                Span::styled(t(locale, "nav.doctor"), Style::new().fg(theme.text)),
                Span::styled(format!(" {status_text}"), Style::new().fg(dot_color)),
            ])),
            rect,
        );
        y = y.saturating_add(1);
    }

    if y < max_y {
        let rect = Rect::new(area.x, y, area.width, 1);
        hits.push_clipped(rect, area, HitTarget::Settings);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                footer_icon(icons::SETTINGS, theme.text_muted),
                Span::styled(t(locale, "nav.settings"), Style::new().fg(theme.text)),
            ])),
            rect,
        );
    }
}

/// Builds one fixed-width rail footer icon cell so every action aligns.
fn footer_icon(glyph: &'static str, color: ratatui::style::Color) -> Span<'static> {
    Span::styled(format!(" {glyph} "), Style::new().fg(color))
}

/// Draws an adaptive 1-line top tab bar for narrow terminals (`< 96` cols),
/// compressing labels gracefully so all 6 sections + `[z]` `[d]` `[s]` fit inside 80 cols.
pub(super) fn draw_top_tabs(frame: &mut Frame, area: Rect, app: &App, hits: &mut HitMap) {
    let theme = app.theme();
    let locale = app.locale();
    let compact = area.width < 92;

    let mut x = area.x;
    let mut spans = Vec::new();
    for section in Section::ALL {
        let active = app.section() == section;
        let title = t(locale, section.title_key());
        let label = if compact {
            let short = if active {
                format::truncate(title, 8)
            } else {
                format::truncate(title, 5)
            };
            format!(" {}{} ", section.number(), short)
        } else {
            format!(" {} {title} ", section.number())
        };
        let width = format::display_width(&label);
        hits.push_clipped(
            Rect::new(x, area.y, width, 1),
            area,
            HitTarget::Nav(section),
        );
        x = x.saturating_add(width);
        let style = if active {
            theme.pill_active()
        } else {
            theme.muted()
        };
        spans.push(Span::styled(label, style));
    }

    if let Some((update, _)) = header_self_update(app) {
        let update_label = if compact {
            format!(" {} ", icons::UPDATE)
        } else {
            format!(" {} v{} ", icons::UPDATE, update.version())
        };
        let update_w = format::display_width(&update_label);
        hits.push_clipped(
            Rect::new(x, area.y, update_w, 1),
            area,
            HitTarget::SelfUpdate,
        );
        x = x.saturating_add(update_w);
        spans.push(Span::styled(
            update_label,
            Style::new()
                .fg(theme.on_accent)
                .bg(theme.fresh)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let util_specs: [(&str, HitTarget); 3] = [
        (if compact { " [z]" } else { " [z] " }, HitTarget::Undo),
        (if compact { " [d]" } else { " [d] " }, HitTarget::Doctor),
        (if compact { " [s]" } else { " [s] " }, HitTarget::Settings),
    ];
    for (label, target) in util_specs {
        let w = format::display_width(label);
        hits.push_clipped(Rect::new(x, area.y, w, 1), area, target);
        x = x.saturating_add(w);
        spans.push(Span::styled(label, theme.muted()));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.surface_style()),
        area,
    );
}
