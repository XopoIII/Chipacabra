//! Inspector lines for Apps, Leftovers and Activity rows.

use chipacabra_app::keys::install_source_label;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::kv_line;
use crate::tui::app::{App, AppRow};
use crate::tui::format;
use crate::tui::i18n::{self, t, t_fmt, t_message};
use crate::tui::ui::icons;

/// Inspector lines for an application row in Apps.
#[expect(
    clippy::too_many_lines,
    reason = "renders every metadata row and hint for a focused application"
)]
pub(super) fn app_lines(app: &App, row: &AppRow) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let mut lines = vec![
        Line::from(Span::styled(row.app.name.clone(), theme.strong())),
        Line::from(Span::styled(
            format!("[{}]", row.source),
            theme.provider_style(&row.provider),
        )),
        Line::from(""),
    ];
    if let Some(offered) = &row.newer_than_source {
        lines.push(Line::from(Span::styled(
            format!(
                "{} {}",
                icons::WARN,
                t_fmt(
                    locale,
                    "inspector.newerThanSourceNote",
                    &[("offered", offered)],
                )
            ),
            Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
    }
    if let Some(version) = &row.app.version {
        lines.push(kv_line(
            t(locale, "apps.colVersion"),
            version.to_string(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    if let Some(offered) = &row.newer_than_source {
        lines.push(kv_line(
            t(locale, "inspector.sourceOffers"),
            offered.clone(),
            Style::new().fg(theme.warn),
            theme.muted(),
        ));
    }
    if let Some(vs) = row.app.meta.version_source {
        lines.push(kv_line(
            t(locale, "inspector.versionEvidence"),
            vs.to_string(),
            theme.muted(),
            theme.muted(),
        ));
    }
    if let Some(publisher) = &row.app.publisher {
        lines.push(kv_line(
            t(locale, "inspector.publisher"),
            publisher.clone(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    lines.push(kv_line(
        t(locale, "inspector.discovered"),
        install_source_label(row.app.source).to_owned(),
        theme.muted(),
        theme.muted(),
    ));
    if let Some(bundle) = &row.app.meta.bundle_id {
        lines.push(kv_line(
            t(locale, "inspector.bundleId"),
            bundle.clone(),
            theme.muted(),
            theme.muted(),
        ));
    }
    if let Some(path) = chipacabra_app::keys::install_path(&row.app) {
        lines.push(kv_line(
            t(locale, "inspector.path"),
            path,
            theme.muted(),
            theme.muted(),
        ));
    }
    if let Some(rule) = app.current_profile_rule() {
        lines.push(kv_line(
            t(locale, "inspector.profileRule"),
            format!("{} ({})", rule.id, rule.provider),
            Style::new().fg(theme.accent),
            theme.muted(),
        ));
    }
    if let Some(reason) = &row.reason {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(locale, "inspector.reason"),
            Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(Span::styled(
            reason.clone(),
            Style::new().fg(theme.text),
        )));
    }
    lines.push(Line::from(""));
    let mut hint = if row.managed() {
        t(locale, "inspector.hintsApp").to_owned()
    } else if row.uninstallable() {
        format!(
            "{}  [x] {}",
            t(locale, "inspector.hintsUnmanaged"),
            t(locale, "apps.uninstall")
        )
    } else {
        t(locale, "inspector.hintsUnmanaged").to_owned()
    };
    if app.current_profile_rule().is_some() {
        hint.push_str("  ");
        hint.push_str(t(locale, "inspector.hintRemoveRule"));
    }
    lines.push(Line::from(Span::styled(
        hint,
        Style::new().fg(theme.accent),
    )));
    lines
}

/// Inspector lines for a leftover item.
pub(super) fn leftover_lines(
    app: &App,
    item: &chipacabra_core::leftovers::Leftover,
) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let reason = item
        .reason_message
        .as_ref()
        .map_or_else(|| item.reason.clone(), |msg| t_message(locale, msg));
    let detail = item
        .detail_message
        .as_ref()
        .map_or_else(|| item.detail.clone(), |msg| t_message(locale, msg));
    let mut lines = vec![
        Line::from(Span::styled(item.name.clone(), theme.strong())),
        Line::from(vec![
            Span::styled(
                format!("[{}]", i18n::leftover_kind_label(locale, item.kind)),
                theme.muted(),
            ),
            Span::raw(" "),
            Span::styled(
                format!("[{}]", i18n::leftover_risk_label(locale, item.risk)),
                theme.risk_style(item.risk),
            ),
        ]),
        Line::from(""),
        kv_line(
            t(locale, "cleanup.colSize"),
            chipacabra_core::storage::human_bytes(item.size_bytes),
            Style::new().fg(theme.warn),
            theme.muted(),
        ),
        kv_line(
            t(locale, "inspector.reason"),
            reason,
            Style::new().fg(theme.text),
            theme.muted(),
        ),
        kv_line(
            t(locale, "inspector.detail"),
            detail,
            theme.muted(),
            theme.muted(),
        ),
    ];
    if let Some(path) = &item.path {
        lines.push(kv_line(
            t(locale, "inspector.path"),
            path.display().to_string(),
            theme.muted(),
            theme.muted(),
        ));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "inspector.hintsLeftover"),
        Style::new().fg(theme.accent),
    )));
    lines
}

/// Inspector lines for an activity history entry.
pub(super) fn activity_lines(
    app: &App,
    entry: &chipacabra_core::state::HistoryEntry,
) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let (badge, badge_style) = if entry.ok {
        (t(locale, "activity.ok"), Style::new().fg(theme.fresh))
    } else {
        (t(locale, "activity.failed"), Style::new().fg(theme.danger))
    };
    let detail = entry
        .detail_message
        .as_ref()
        .map_or_else(|| entry.detail.clone(), |msg| t_message(locale, msg));
    vec![
        Line::from(Span::styled(entry.name.clone(), theme.strong())),
        Line::from(Span::styled(format!("[{badge}]"), badge_style)),
        Line::from(""),
        kv_line(
            t(locale, "activity.colTime"),
            format::format_timestamp(entry.timestamp),
            theme.muted(),
            theme.muted(),
        ),
        kv_line(
            t(locale, "activity.colAction"),
            entry.action.clone(),
            Style::new().fg(theme.text),
            theme.muted(),
        ),
        kv_line(
            t(locale, "inspector.package"),
            entry.package.clone().unwrap_or_else(|| "—".to_owned()),
            theme.muted(),
            theme.muted(),
        ),
        Line::from(""),
        Line::from(Span::styled(detail, Style::new().fg(theme.text))),
        Line::from(""),
        Line::from(Span::styled(
            t(locale, "inspector.hintsActivity"),
            Style::new().fg(theme.accent),
        )),
    ]
}
