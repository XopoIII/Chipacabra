//! Sub-mode line builders for Settings (PAT, Device Flow, Gist Link, Sync Conflicts, Schedule Time).

use chipacabra_core::automation::ScheduleMode;
use chipacabra_core::sync::{ConflictSide, SyncConflict};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::super::SPINNER;
use super::super::icons::{self, SELECTED_SYMBOL};
use crate::tui::app::App;
use crate::tui::i18n::{t, t_fmt};

pub(super) fn push_pat_input_lines(app: &App, input: &str, lines: &mut Vec<Line<'static>>) {
    let theme = app.theme();
    let locale = app.locale();
    lines.push(Line::from(Span::styled(
        t(locale, "settings.patPrompt"),
        theme.strong(),
    )));
    lines.push(Line::from(""));
    let masked = icons::MASK.repeat(input.chars().count());
    lines.push(Line::from(Span::styled(
        format!("> {masked}_"),
        Style::new().fg(theme.accent),
    )));
}

pub(super) fn push_device_flow_lines(
    app: &App,
    login: &chipacabra_core::github_device::DeviceLogin,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let spinner = SPINNER[app.ticks() % SPINNER.len()];
    lines.push(Line::from(Span::styled(
        format!("{spinner} {}", t(locale, "settings.deviceTitle")),
        Style::new().fg(theme.accent).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled(
            format!("1. {}: ", t(locale, "settings.deviceOpen")),
            theme.muted(),
        ),
        Span::styled(
            login.verification_uri.clone(),
            Style::new().fg(theme.accent),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            format!("2. {}: ", t(locale, "settings.deviceCode")),
            theme.muted(),
        ),
        Span::styled(login.user_code.clone(), theme.pill_active()),
    ]));
}

pub(super) fn push_gist_link_lines(
    app: &App,
    input: &str,
    gists: &[chipacabra_core::gist_sync::GistSummary],
    cursor: usize,
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    lines.push(Line::from(Span::styled(
        t(locale, "settings.gistLinkPrompt"),
        theme.strong(),
    )));
    lines.push(Line::from(Span::styled(
        format!("> {input}_"),
        Style::new().fg(theme.accent),
    )));
    lines.push(Line::from(""));
    for (idx, gist) in gists.iter().enumerate() {
        let active = idx == cursor;
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        hit_rows.push((lines.len(), idx));
        lines.push(Line::from(Span::styled(
            format!(
                "{}{}  {}",
                if active { SELECTED_SYMBOL } else { "  " },
                gist.id,
                gist.description.as_deref().unwrap_or("")
            ),
            style,
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "settings.gistLinkHint"),
        theme.muted(),
    )));
}

pub(super) fn push_sync_conflicts_lines(
    app: &App,
    conflicts: &[SyncConflict],
    choices: &[ConflictSide],
    cursor: usize,
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    lines.push(Line::from(Span::styled(
        t_fmt(
            locale,
            "settings.syncConflictsTitle",
            &[("n", &conflicts.len().to_string())],
        ),
        Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    for (idx, conflict) in conflicts.iter().enumerate() {
        let active = idx == cursor;
        let choice = choices.get(idx).copied().unwrap_or(ConflictSide::Local);
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        let choice_label = match choice {
            ConflictSide::Local => t(locale, "settings.conflictLocal"),
            ConflictSide::Remote => t(locale, "settings.conflictRemote"),
        };
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        let key_display = match &conflict.key.distro {
            Some(distro) => format!("{} ({}:{distro})", conflict.key.name, conflict.key.provider),
            None => format!("{} ({})", conflict.key.name, conflict.key.provider),
        };
        hit_rows.push((lines.len(), idx));
        lines.push(Line::from(vec![
            Span::styled(format!("{marker}{key_display}  "), style),
            Span::styled(
                format!("[{choice_label}]"),
                if active {
                    style
                } else if choice == ConflictSide::Local {
                    Style::new().fg(theme.accent)
                } else {
                    Style::new().fg(theme.fresh)
                },
            ),
        ]));
        if !conflict.detail.is_empty() {
            lines.push(Line::from(Span::styled(
                format!("     {}", conflict.detail),
                theme.muted(),
            )));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "settings.syncConflictsHint"),
        theme.muted(),
    )));
}

pub(super) fn push_schedule_time_lines(
    app: &App,
    mode: ScheduleMode,
    input: &str,
    error: Option<&str>,
    lines: &mut Vec<Line<'static>>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let mode_label = match mode {
        ScheduleMode::Notify => t(locale, "settings.scheduleModeNotify"),
        ScheduleMode::Auto => t(locale, "settings.scheduleModeAuto"),
    };
    lines.push(Line::from(Span::styled(
        t_fmt(
            locale,
            "settings.scheduleTimePrompt",
            &[("mode", mode_label)],
        ),
        theme.strong(),
    )));
    lines.push(Line::from(Span::styled(
        t(locale, "settings.scheduleTimeHint"),
        theme.muted(),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!("> {input}_"),
        Style::new().fg(theme.accent),
    )));
    if let Some(err) = error {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            err.to_owned(),
            Style::new().fg(theme.danger),
        )));
    }
}
