//! Visibility metadata, security advisories, policy hints and blockers for the Inspector.

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::super::icons;
use super::kv_line;
use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::{t, t_fmt};

/// Appends restart-pending or restart-required notes to an update Inspector.
pub(super) fn push_update_restart_notes(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    if update.is_pending_reboot() {
        lines.push(Line::from(Span::styled(
            t(locale, "inspector.restartPendingNote"),
            Style::new().fg(theme.warn),
        )));
    } else if update.requires_restart() {
        lines.push(Line::from(Span::styled(
            t(locale, "inspector.restartRequiredNote"),
            theme.muted(),
        )));
    }
}

/// Appends preflight blocking processes and recovery hint to an update Inspector.
pub(super) fn push_update_blockers(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let blockers = app.blockers_for_update(update);
    if blockers.is_empty() {
        return;
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "inspector.blockers"),
        theme.strong(),
    )));
    lines.push(Line::from(Span::styled(
        chipacabra_core::blockers::describe(blockers),
        Style::new().fg(theme.warn),
    )));
    lines.push(Line::from(Span::styled(
        t(locale, "inspector.blockersHint"),
        theme.muted(),
    )));
}

/// Appends OSV security advisory summary and policy hints when present in `CheckResults`.
pub(super) fn push_update_security_and_hints(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let key = chipacabra_app::update_key(update);
    if let Some(sec) = app.results().security.get(&key)
        && (!sec.fixes.is_empty() || !sec.remaining.is_empty() || !sec.introduced.is_empty())
    {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(locale, "inspector.security"),
            theme.strong(),
        )));
        if !sec.fixes.is_empty() {
            lines.push(Line::from(Span::styled(
                t_fmt(
                    locale,
                    "inspector.securityFixes",
                    &[("n", &sec.fixes.len().to_string())],
                ),
                Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
            )));
        }
        if !sec.remaining.is_empty() {
            lines.push(Line::from(Span::styled(
                t_fmt(
                    locale,
                    "inspector.securityRemaining",
                    &[("n", &sec.remaining.len().to_string())],
                ),
                Style::new().fg(theme.warn),
            )));
        }
        if !sec.introduced.is_empty() {
            lines.push(Line::from(Span::styled(
                t_fmt(
                    locale,
                    "inspector.securityIntroduced",
                    &[("n", &sec.introduced.len().to_string())],
                ),
                Style::new().fg(theme.danger).add_modifier(Modifier::BOLD),
            )));
        }
    }
    if let Some(hints) = app.results().hints.get(&key) {
        if hints.critical {
            lines.push(Line::from(Span::styled(
                format!("{} {}", icons::WARN, t(locale, "inspector.hintCritical")),
                Style::new().fg(theme.danger).add_modifier(Modifier::BOLD),
            )));
        }
        if let Some(secs) = hints.phased_rollout_interval_secs {
            let hours = (secs / 3600).max(1);
            lines.push(Line::from(Span::styled(
                t_fmt(
                    locale,
                    "inspector.hintPhased",
                    &[("hours", &hours.to_string())],
                ),
                Style::new().fg(theme.warn),
            )));
        }
        if hints.security_fix {
            lines.push(Line::from(Span::styled(
                t(locale, "inspector.hintSecurityFix"),
                Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
            )));
        }
    }
}

/// Appends install provenance rows to an update Inspector.
pub(super) fn push_update_meta(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let unknown = || t(locale, "inspector.unknown").to_owned();
    let installed_date = update.app.meta.install_date.clone().unwrap_or_else(unknown);
    lines.push(kv_line(
        t(locale, "inspector.installDate"),
        installed_date,
        Style::new().fg(theme.text),
        theme.muted(),
    ));
    let last_updated = update
        .app
        .meta
        .last_updated
        .map_or_else(unknown, format::format_timestamp);
    lines.push(kv_line(
        t(locale, "inspector.lastUpdated"),
        last_updated,
        Style::new().fg(theme.text),
        theme.muted(),
    ));
    if let Some(source) = update.source.as_deref() {
        lines.push(kv_line(
            t(locale, "inspector.source"),
            source.to_owned(),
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
    if !update.app.meta.required_by.is_empty() {
        lines.push(kv_line(
            t(locale, "inspector.requiredBy"),
            update.app.meta.required_by.join(", "),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    let evidence = update.version_evidence();
    let installed_source = evidence
        .installed_source
        .map_or_else(unknown, |source| source.to_string());
    lines.push(kv_line(
        t(locale, "inspector.versionEvidence"),
        format!("{installed_source} -> {}", evidence.offered_source),
        theme.muted(),
        theme.muted(),
    ));
}
