//! Ignored-sources picker lines for the TUI Settings modal.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::super::icons::SELECTED_SYMBOL;
use crate::tui::app::App;
use crate::tui::i18n::t;

pub(super) fn push_ignored_sources_lines(
    app: &App,
    providers: &[String],
    cursor: usize,
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    lines.push(Line::from(Span::styled(
        t(locale, "settings.ignoredSourcesHint"),
        theme.strong(),
    )));
    lines.push(Line::from(""));
    if providers.is_empty() {
        lines.push(Line::from(Span::styled(
            t(locale, "settings.ignoredNone"),
            theme.muted(),
        )));
    }
    for (idx, provider) in providers.iter().enumerate() {
        let active = idx == cursor;
        let checked = app.is_provider_ignored(provider);
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        let check = if checked { "[x]" } else { "[ ]" };
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        hit_rows.push((lines.len(), idx));
        lines.push(Line::from(Span::styled(
            format!("{marker} {check} {provider}"),
            style,
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "settings.ignoredSourcesKeys"),
        theme.muted(),
    )));
}
