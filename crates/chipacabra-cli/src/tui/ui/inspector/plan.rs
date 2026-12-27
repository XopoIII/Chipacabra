//! Execution and verification plan lines for the TUI Inspector.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::super::icons;
use super::kv_line;
use crate::tui::app::App;
use crate::tui::i18n::{t, t_message};

/// Appends the exact underlying command (or direct mechanism) and verification
/// chain for `update` to the Inspector lines.
pub(super) fn push_execution_plan(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let plan = chipacabra_core::ops::upgrade_plan(app.profile(), update);

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "inspector.execution"),
        theme.strong(),
    )));
    if let Some(command) = plan.command {
        lines.push(kv_line(
            t(locale, "inspector.underlying"),
            command,
            Style::new().fg(theme.accent),
            theme.muted(),
        ));
    } else {
        lines.push(kv_line(
            t(locale, "inspector.underlying"),
            t_message(locale, &plan.mechanism),
            Style::new().fg(theme.text),
            theme.muted(),
        ));
    }
    if plan.requires_admin {
        lines.push(Line::from(Span::styled(
            format!("{} {}", icons::WARN, t(locale, "inspector.adminRequired")),
            Style::new().fg(theme.warn),
        )));
    }
    for (index, check) in plan.verification.iter().enumerate() {
        let label = if index == 0 {
            t(locale, "inspector.verification")
        } else {
            ""
        };
        lines.push(kv_line(
            label,
            format!("• {}", t_message(locale, check)),
            Style::new().fg(theme.fresh),
            theme.muted(),
        ));
    }
}
