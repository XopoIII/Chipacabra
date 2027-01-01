//! Inspector rows for one autostart entry.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::tui::app::App;

use super::kv_line;

/// Inspector lines for an autostart entry.
pub(super) fn startup_lines(
    app: &App,
    entry: &chipacabra_core::autostart::StartupEntry,
) -> Vec<Line<'static>> {
    let theme = app.theme();
    let mut lines = vec![
        Line::from(Span::styled(entry.name.clone(), theme.strong())),
        Line::from(format!(
            "[{}] [{}] [{}]",
            entry.source.key(),
            entry.state.key(),
            entry.trigger.key()
        )),
        Line::from(""),
    ];
    if let Some(program) = entry.program.as_deref() {
        lines.push(kv_line(
            "Program",
            program.to_owned(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    if !entry.command.is_empty() && entry.program.as_deref() != Some(entry.command.as_str()) {
        lines.push(kv_line(
            "Command",
            entry.command.clone(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    lines.push(kv_line(
        "Location",
        entry.location.clone(),
        theme.muted(),
        theme.muted(),
    ));
    if let Some(publisher) = entry.publisher.as_deref() {
        lines.push(kv_line(
            "Publisher",
            publisher.to_owned(),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    if let Some(live) = entry.live.as_deref() {
        lines.push(kv_line(
            "Live",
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
            "Program is missing",
            Style::new().fg(theme.danger),
        )));
    }
    lines
}
