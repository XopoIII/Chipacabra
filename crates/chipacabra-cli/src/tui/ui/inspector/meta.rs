//! Visibility metadata rows (install date, last update, source, version evidence).

use ratatui::style::Style;
use ratatui::text::Line;

use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::t;

use super::kv_line;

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
    let evidence = update.version_evidence();
    let installed_source = evidence
        .installed_source
        .map_or_else(|| "unknown".to_owned(), |source| source.to_string());
    lines.push(kv_line(
        t(locale, "inspector.versionEvidence"),
        format!("{installed_source} -> {}", evidence.offered_source),
        theme.muted(),
        theme.muted(),
    ));
}
