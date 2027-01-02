//! Localized Inspector rows for one autostart entry.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::kv_line;
use crate::tui::app::App;
use crate::tui::i18n::{
    startup_scope_label, startup_source_label, startup_state_label, startup_trigger_label, t,
};

/// Inspector lines for an autostart entry.
pub(super) fn startup_lines(
    app: &App,
    entry: &chipacabra_core::autostart::StartupEntry,
) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let mut lines = vec![
        Line::from(Span::styled(entry.name.clone(), theme.strong())),
        Line::from(vec![
            Span::styled(
                format!("[{}]", startup_source_label(locale, entry.source)),
                Style::new().fg(theme.accent),
            ),
            Span::raw(" "),
            Span::styled(
                format!("[{}]", startup_state_label(locale, entry.state)),
                match entry.state {
                    chipacabra_core::autostart::StartupState::Enabled => {
                        Style::new().fg(theme.fresh)
                    }
                    _ => theme.muted(),
                },
            ),
            Span::raw(" "),
            Span::styled(
                format!("[{}]", startup_trigger_label(locale, entry.trigger)),
                theme.muted(),
            ),
        ]),
        Line::from(""),
        kv_line(
            t(locale, "startup.colScope"),
            startup_scope_label(locale, entry.scope).to_owned(),
            theme.muted(),
            theme.muted(),
        ),
    ];
    if let Some(program) = entry.program.as_deref() {
        lines.push(kv_line(
            t(locale, "startup.colProgram"),
            program.to_owned(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    if !entry.command.is_empty() && entry.program.as_deref() != Some(entry.command.as_str()) {
        lines.push(kv_line(
            t(locale, "inspector.command"),
            entry.command.clone(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    lines.push(kv_line(
        t(locale, "startup.inspectorLocation"),
        entry.location.clone(),
        theme.muted(),
        theme.muted(),
    ));
    if let Some(publisher) = entry.publisher.as_deref() {
        lines.push(kv_line(
            t(locale, "inspector.publisher"),
            publisher.to_owned(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    if let Some(live) = entry.live.as_deref() {
        lines.push(kv_line(
            t(locale, "startup.inspectorLive"),
            live.to_owned(),
            Style::new().fg(theme.fresh),
            theme.muted(),
        ));
    }
    if !entry.detail.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            entry.detail.clone(),
            theme.muted(),
        )));
    }
    if entry.orphaned {
        lines.push(Line::from(Span::styled(
            t(locale, "startup.inspectorMissing"),
            Style::new().fg(theme.danger),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "inspector.hintsStartup"),
        Style::new().fg(theme.accent),
    )));
    lines
}
