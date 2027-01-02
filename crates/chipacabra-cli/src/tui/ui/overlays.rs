//! Detail, confirmation, quarantine undo and Doctor diagnostics overlays.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::icons::{self, SELECTED_SYMBOL};
use super::modal_frame::{
    ModalButton, draw_modal_shell, draw_scrollable_body, register_modal_list_hits,
};
use super::popup_rect;
use crate::tui::app::App;
use crate::tui::format;
use crate::tui::i18n::{t, t_fmt};
use crate::tui::model::{
    ConfirmState, DetailOverlay, DoctorModal, HitMap, ModalButtonId, QuarantineModal,
};

/// Renders the scrollable detail, log or help overlay and returns its `max_scroll`.
pub(super) fn draw_detail(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    detail: &DetailOverlay,
    hits: &mut HitMap,
) -> u16 {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 100, 32);
    let buttons = vec![ModalButton::muted(
        format!("[Esc] {}", t(locale, "selfUpdate.closeBtn")),
        ModalButtonId::Cancel,
        theme,
    )];
    let body = draw_modal_shell(
        frame,
        popup,
        detail.title.clone(),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );
    let lines: Vec<Line> = detail
        .lines
        .iter()
        .map(|line| Line::from(Span::styled(line.clone(), Style::new().fg(theme.text))))
        .collect();
    draw_scrollable_body(frame, body, lines, detail.scroll, theme)
}

/// Renders the destructive-action confirmation modal with clickable Confirm / Cancel buttons.
pub(super) fn draw_confirm(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    confirm: &ConfirmState,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 82, 10);
    let buttons = vec![
        ModalButton::danger(
            format!("[Enter/y] {}", t(locale, "modal.confirmBtn")),
            ModalButtonId::Confirm,
            theme,
        ),
        ModalButton::muted(
            format!("[Esc/n] {}", t(locale, "modal.cancelBtn")),
            ModalButtonId::Cancel,
            theme,
        ),
    ];
    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "modal.confirm")),
        theme.warn,
        Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
        theme,
        &buttons,
        hits,
    );
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(confirm.prompt.clone(), theme.strong())),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .alignment(Alignment::Center)
            .style(theme.surface_style()),
        body,
    );
}

/// Renders the Quarantine / Undo Cleanup picker modal with clickable rows & buttons.
pub(super) fn draw_quarantine(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &QuarantineModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 92, 22);
    let mut buttons = Vec::new();
    if !modal.entries.is_empty() {
        buttons.push(ModalButton::primary(
            format!("[Enter] {}", t(locale, "modal.restoreBtn")),
            ModalButtonId::Confirm,
            theme,
        ));
    }
    buttons.push(ModalButton::muted(
        format!("[Esc] {}", t(locale, "selfUpdate.closeBtn")),
        ModalButtonId::Cancel,
        theme,
    ));

    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "modal.quarantineTitle")),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();
    if modal.entries.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!(" {}", t(locale, "modal.quarantineEmpty")),
            theme.muted(),
        )));
    } else {
        for (idx, entry) in modal.entries.iter().enumerate() {
            let active = idx == modal.cursor;
            let marker = if active { SELECTED_SYMBOL } else { "  " };
            let when = format::format_timestamp(entry.created_at);
            let style = if active {
                theme.row_highlight()
            } else {
                Style::new().fg(theme.text)
            };
            let items = t_fmt(
                locale,
                "modal.quarantineItems",
                &[("n", &entry.items.len().to_string())],
            );
            hit_rows.push((lines.len(), idx));
            lines.push(Line::from(Span::styled(
                format!(
                    "{marker}{when}  {:<36}  {items}",
                    format::truncate(&entry.label, 36),
                ),
                style,
            )));
        }
    }

    let visible = usize::from(body.height);
    let scroll = modal.cursor.saturating_sub(visible.saturating_sub(1));
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
            .style(theme.surface_style()),
        body,
    );
    register_modal_list_hits(body, scroll, &hit_rows, false, hits);
}

/// Renders the Environment Diagnostics (Doctor) modal and returns its `max_scroll`.
#[expect(
    clippy::too_many_lines,
    reason = "renders scrollable doctor checks, fix report and clickable footer"
)]
pub(super) fn draw_doctor(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &DoctorModal,
    hits: &mut HitMap,
) -> u16 {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 104, 28);
    let buttons = vec![
        ModalButton::primary(
            format!("[f] {}", t(locale, "doctor.fixBtn")),
            ModalButtonId::Confirm,
            theme,
        ),
        ModalButton::muted(
            format!("[r] {}", t(locale, "doctor.recheckBtn")),
            ModalButtonId::Secondary,
            theme,
        ),
        ModalButton::muted(
            format!("[Esc] {}", t(locale, "selfUpdate.closeBtn")),
            ModalButtonId::Cancel,
            theme,
        ),
    ];
    let body = draw_modal_shell(
        frame,
        popup,
        format!(" {} ", t(locale, "doctor.title")),
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();

    if app.doctor_checks().is_empty() {
        lines.push(Line::from(Span::styled(
            format!(" {}", t(locale, "doctor.running")),
            theme.muted(),
        )));
    } else {
        for (idx, check) in app.doctor_checks().iter().enumerate() {
            let active = idx == modal.cursor;
            let (badge, color) = match check.status.as_str() {
                "ok" => (format!("[{}]", t(locale, "doctor.statusOk")), theme.fresh),
                "warn" => (format!("[{}]", t(locale, "doctor.statusWarn")), theme.warn),
                _ => (
                    format!("[{}]", t(locale, "doctor.statusFail")),
                    theme.danger,
                ),
            };
            let marker = if active { SELECTED_SYMBOL } else { "  " };
            let text_style = if active {
                theme.row_highlight()
            } else {
                Style::new().fg(theme.text)
            };
            hit_rows.push((lines.len(), idx));
            lines.push(Line::from(vec![
                Span::styled(marker, text_style),
                Span::styled(
                    format!("{badge:<6}"),
                    Style::new().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(format!("{:<24} ", check.label), text_style),
                Span::styled(check.detail.clone(), theme.muted()),
            ]));
        }
    }

    if !app.errors().is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(locale, "doctor.errorsHeading"),
            Style::new().fg(theme.danger).add_modifier(Modifier::BOLD),
        )));
        for error in app.errors() {
            lines.push(Line::from(Span::styled(
                format!("  {} {error}", icons::ERROR),
                Style::new().fg(theme.danger),
            )));
        }
    }

    if let Some(report) = &modal.last_report {
        lines.push(Line::from(""));
        let summary = t_fmt(
            locale,
            "doctor.fixReport",
            &[
                ("fixed", &report.fixed.len().to_string()),
                ("manual", &report.manual.len().to_string()),
                ("failed", &report.failed.len().to_string()),
            ],
        );
        lines.push(Line::from(Span::styled(
            summary,
            Style::new().fg(theme.accent).add_modifier(Modifier::BOLD),
        )));
        for item in &report.fixed {
            lines.push(Line::from(Span::styled(
                format!("  {} {item}", icons::OK),
                Style::new().fg(theme.fresh),
            )));
        }
        for item in &report.manual {
            lines.push(Line::from(Span::styled(
                format!("  {} {item}", icons::WARN),
                Style::new().fg(theme.warn),
            )));
        }
        for item in &report.failed {
            lines.push(Line::from(Span::styled(
                format!("  {} {item}", icons::ERROR),
                Style::new().fg(theme.danger),
            )));
        }
    }

    let cursor_scroll = modal
        .cursor
        .saturating_sub(usize::from(body.height.saturating_sub(1)));
    let effective_scroll = modal
        .scroll
        .max(u16::try_from(cursor_scroll).unwrap_or(u16::MAX));
    let max_scroll = draw_scrollable_body(frame, body, lines, effective_scroll, theme);
    register_modal_list_hits(
        body,
        usize::from(effective_scroll.min(max_scroll)),
        &hit_rows,
        false,
        hits,
    );
    max_scroll
}
