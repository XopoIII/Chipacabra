//! Find Source (`learn`) modal rendering with clickable rows and footer buttons.

use std::fmt::Write as _;

use chipacabra_core::version::AppVersion;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::super::icons::{self, SELECTED_SYMBOL};
use super::super::modal_frame::{ModalButton, draw_modal_shell, register_modal_list_hits};
use super::super::{SPINNER, popup_rect};
use crate::tui::app::App;
use crate::tui::app::learn::LearnState;
use crate::tui::i18n::{t, t_fmt};
use crate::tui::model::{HitMap, ModalButtonId};

/// Renders the Find Source (`learn`) modal with clickable rows & footer buttons.
pub(in crate::tui::ui) fn draw_learn(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    state: &LearnState,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let popup = popup_rect(area, 102, 28);
    let spinner = SPINNER[app.ticks() % SPINNER.len()];
    let buttons = learn_buttons(app, state);
    let title = learn_title(app, state);
    let body = draw_modal_shell(
        frame,
        popup,
        title,
        theme.border_focus,
        theme.strong(),
        theme,
        &buttons,
        hits,
    );

    let (lines, scroll, hit_rows) = learn_body(app, state, spinner, body.height);
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
            .style(theme.surface_style()),
        body,
    );
    if !hit_rows.is_empty() {
        register_modal_list_hits(body, scroll, &hit_rows, false, hits);
    }
}

fn learn_buttons(app: &App, state: &LearnState) -> Vec<ModalButton> {
    let theme = app.theme();
    let locale = app.locale();
    match state {
        LearnState::Searching { .. } | LearnState::Previewing { .. } => vec![ModalButton::muted(
            format!("[Esc] {}", t(locale, "modal.cancelBtn")),
            ModalButtonId::Cancel,
            theme,
        )],
        LearnState::Saving { .. } => Vec::new(),
        LearnState::Candidates { .. } => vec![
            ModalButton::primary(
                format!("[Enter] {}", t(locale, "learn.previewAddBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[u] {}", t(locale, "learn.manualUrlBtn")),
                ModalButtonId::Secondary,
                theme,
            ),
            ModalButton::muted(
                format!("[a] {}", t(locale, "learn.assetBtn")),
                ModalButtonId::Tertiary,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.cancelBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
        LearnState::Preview { existing_rule, .. } => {
            let mut btns = vec![
                ModalButton::positive(
                    format!("[Enter] {}", t(locale, "learn.addSourceBtn")),
                    ModalButtonId::Confirm,
                    theme,
                ),
                ModalButton::muted(
                    format!("[a] {}", t(locale, "learn.assetBtn")),
                    ModalButtonId::Secondary,
                    theme,
                ),
                ModalButton::muted(
                    format!("[o] {}", t(locale, "learn.openRepoBtn")),
                    ModalButtonId::Tertiary,
                    theme,
                ),
            ];
            if existing_rule.is_some() {
                btns.push(ModalButton::danger(
                    format!("[d] {}", t(locale, "learn.removeRuleBtn")),
                    ModalButtonId::Extra,
                    theme,
                ));
            }
            btns.push(ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.backBtn")),
                ModalButtonId::Cancel,
                theme,
            ));
            btns
        }
        LearnState::Asset { .. } | LearnState::Manual { .. } => vec![
            ModalButton::primary(
                format!("[Enter] {}", t(locale, "modal.confirmBtn")),
                ModalButtonId::Confirm,
                theme,
            ),
            ModalButton::muted(
                format!("[Esc] {}", t(locale, "modal.backBtn")),
                ModalButtonId::Cancel,
                theme,
            ),
        ],
    }
}

fn learn_title(app: &App, state: &LearnState) -> String {
    let locale = app.locale();
    match state {
        LearnState::Searching { app_name } | LearnState::Candidates { app_name, .. } => {
            format!(" {}: {app_name} ", t(locale, "apps.findSource"))
        }
        LearnState::Previewing { app_name, repo } => format!(" {app_name} -> {repo} "),
        LearnState::Preview { app_name, .. } => {
            format!(" {}: {app_name} ", t(locale, "learn.previewTitle"))
        }
        LearnState::Saving { app_name, source } => format!(" {app_name} -> {source} "),
        LearnState::Asset { app_name, .. } => {
            format!(" {}: {app_name} ", t(locale, "learn.assetTitle"))
        }
        LearnState::Manual { app_name, .. } => {
            format!(" {}: {app_name} ", t(locale, "learn.manualTitle"))
        }
    }
}

type LearnBody = (Vec<Line<'static>>, usize, Vec<(usize, usize)>);

fn learn_body(app: &App, state: &LearnState, spinner: &str, height: u16) -> LearnBody {
    let theme = app.theme();
    let locale = app.locale();
    match state {
        LearnState::Searching { .. } => (
            vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {spinner} {}", t(locale, "modal.learnSearching")),
                    Style::new().fg(theme.accent),
                )),
            ],
            0,
            Vec::new(),
        ),
        LearnState::Previewing { .. } => (
            vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {spinner} {}", t(locale, "modal.learnPreviewing")),
                    Style::new().fg(theme.accent),
                )),
            ],
            0,
            Vec::new(),
        ),
        LearnState::Saving { source, .. } => (
            vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!(
                        "  {spinner} {}",
                        t_fmt(locale, "learn.saving", &[("source", source)])
                    ),
                    Style::new().fg(theme.accent),
                )),
            ],
            0,
            Vec::new(),
        ),
        LearnState::Candidates {
            matches,
            packages,
            cursor,
            ..
        } => candidates_view(app, matches, packages, *cursor, height),
        LearnState::Preview {
            preview,
            installed_version,
            existing_rule,
            match_score,
            asset_cursor,
            error,
            ..
        } => preview_view(
            app,
            preview,
            installed_version.as_deref(),
            existing_rule.as_ref(),
            *match_score,
            *asset_cursor,
            error.as_deref(),
            height,
        ),
        LearnState::Asset {
            app_name,
            repo,
            input,
            error,
        } => {
            let mut lines = vec![
                Line::from(t_fmt(
                    locale,
                    "learn.assetPrompt",
                    &[("app", app_name), ("repo", repo)],
                )),
                Line::from(Span::styled(
                    t(locale, "learn.assetEmptyHint"),
                    theme.muted(),
                )),
                Line::from(""),
                Line::from(Span::styled(format!("> {input}_"), theme.strong())),
            ];
            push_error_line(error.as_deref(), theme.danger, &mut lines);
            (lines, 0, Vec::new())
        }
        LearnState::Manual {
            app_name,
            input,
            error,
        } => {
            let mut lines = vec![
                Line::from(t_fmt(locale, "learn.manualPrompt", &[("app", app_name)])),
                Line::from(""),
                Line::from(Span::styled(format!("> {input}_"), theme.strong())),
            ];
            push_error_line(error.as_deref(), theme.danger, &mut lines);
            (lines, 0, Vec::new())
        }
    }
}

fn push_error_line(
    error: Option<&str>,
    color: ratatui::style::Color,
    lines: &mut Vec<Line<'static>>,
) {
    if let Some(err) = error {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            err.to_owned(),
            Style::new().fg(color),
        )));
    }
}

fn candidates_view(
    app: &App,
    matches: &[chipacabra_core::matching::RepoMatch],
    packages: &[chipacabra_core::ops::PackageCandidate],
    cursor: usize,
    height: u16,
) -> LearnBody {
    let theme = app.theme();
    let locale = app.locale();
    let unknown = t(locale, "inspector.unknown");
    let mut lines = Vec::new();
    let mut hit_rows = Vec::new();
    let mut cursor_line = 0usize;

    for (index, matched) in matches.iter().enumerate() {
        if index == cursor {
            cursor_line = lines.len();
        }
        let active = index == cursor;
        let marker = if active { SELECTED_SYMBOL } else { "  " };
        let c = &matched.candidate;
        let lang = c.language.as_deref().unwrap_or(unknown);
        let pushed = c
            .pushed_at
            .as_deref()
            .map_or(unknown, |date| date.get(..10).unwrap_or(date));
        let mut text = format!(
            "{marker}{}  {} {}  {} {}  {lang}  {pushed}",
            c.full_name,
            t(locale, "learn.score"),
            matched.score,
            icons::STAR,
            c.stars
        );
        if c.archived {
            text.push_str("  [archived]");
        }
        if c.fork {
            text.push_str("  [fork]");
        }
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        hit_rows.push((lines.len(), index));
        lines.push(Line::from(Span::styled(text, style)));
        if let Some(desc) = &c.description {
            lines.push(Line::from(Span::styled(
                format!("     {desc}"),
                theme.muted(),
            )));
        }
    }
    if !packages.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(locale, "learn.packageManagers"),
            theme.strong(),
        )));
        for (offset, pkg) in packages.iter().enumerate() {
            let index = matches.len() + offset;
            if index == cursor {
                cursor_line = lines.len();
            }
            let active = index == cursor;
            let marker = if active { SELECTED_SYMBOL } else { "  " };
            let ver = pkg.version.as_deref().unwrap_or(unknown);
            let style = if active {
                theme.row_highlight()
            } else {
                Style::new().fg(theme.text)
            };
            hit_rows.push((lines.len(), index));
            lines.push(Line::from(Span::styled(
                format!(
                    "{marker}{}  {}  {}  [{}]",
                    pkg.name, pkg.id, ver, pkg.source
                ),
                style,
            )));
        }
    }
    let visible = usize::from(height);
    let scroll = cursor_line.saturating_sub(visible.saturating_sub(1));
    (lines, scroll, hit_rows)
}

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "renders full GUI-parity source preview with version, rule and asset picker"
)]
fn preview_view(
    app: &App,
    preview: &chipacabra_core::providers::github::RepoPreview,
    installed_version: Option<&str>,
    existing_rule: Option<&chipacabra_app::views::ProfileRuleView>,
    match_score: Option<i32>,
    asset_cursor: usize,
    error: Option<&str>,
    height: u16,
) -> LearnBody {
    let theme = app.theme();
    let locale = app.locale();
    let tag = preview.latest_tag.as_deref().unwrap_or("none");
    let mut header = format!("{}  {} {}", preview.full_name, icons::STAR, preview.stars);
    if let Some(score) = match_score {
        let bucket = if score >= 75 {
            t(locale, "learn.confidenceHigh")
        } else if score >= 50 {
            t(locale, "learn.confidenceMedium")
        } else {
            t(locale, "learn.confidenceLow")
        };
        let _ = write!(header, "  [{bucket}: {score}]");
    }
    let mut lines = vec![
        Line::from(Span::styled(header, theme.strong())),
        Line::from(Span::styled(
            t_fmt(locale, "learn.latestRelease", &[("tag", tag)]),
            Style::new().fg(theme.accent),
        )),
    ];
    if let Some(installed) = installed_version {
        let offered = preview.latest_tag.as_deref().unwrap_or("—");
        lines.push(Line::from(Span::styled(
            format!("{}: {installed} -> {offered}", t(locale, "apps.colVersion")),
            Style::new().fg(theme.text),
        )));
        if let Some(offered_tag) = preview.latest_tag.as_deref()
            && AppVersion::parse(installed).numeric_cmp(&AppVersion::parse(offered_tag))
                == Some(std::cmp::Ordering::Greater)
        {
            lines.push(Line::from(Span::styled(
                format!("{} {}", icons::WARN, t(locale, "learn.downgradeWarning")),
                Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
            )));
        }
    }
    if let Some(rule) = existing_rule {
        lines.push(Line::from(Span::styled(
            t_fmt(
                locale,
                "learn.existingRule",
                &[("provider", &rule.provider), ("id", &rule.id)],
            ),
            Style::new().fg(theme.warn),
        )));
    }
    if let Some(desc) = &preview.description {
        lines.push(Line::from(Span::styled(desc.clone(), theme.muted())));
    }
    if let Some(warn) = &preview.warning {
        lines.push(Line::from(Span::styled(
            format!("{} {warn}", icons::WARN),
            Style::new().fg(theme.warn),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(locale, "learn.selectAsset"),
        theme.strong(),
    )));

    let auto_label = preview.selected_asset.as_deref().map_or_else(
        || t(locale, "learn.autoAsset").to_owned(),
        |name| format!("{} ({name})", t(locale, "learn.autoAssetShort")),
    );
    let mut hit_rows = Vec::new();
    let auto_line = lines.len();
    hit_rows.push((auto_line, 0));
    let auto_style = if asset_cursor == 0 {
        theme.row_highlight()
    } else {
        Style::new().fg(theme.text)
    };
    lines.push(Line::from(Span::styled(
        format!(
            "{}{auto_label}",
            if asset_cursor == 0 {
                SELECTED_SYMBOL
            } else {
                "  "
            }
        ),
        auto_style,
    )));
    let mut cursor_line = auto_line;
    for (idx, asset) in preview.compatible_assets.iter().enumerate() {
        let active = asset_cursor == idx + 1;
        if active {
            cursor_line = lines.len();
        }
        hit_rows.push((lines.len(), idx + 1));
        let style = if active {
            theme.row_highlight()
        } else {
            Style::new().fg(theme.text)
        };
        lines.push(Line::from(Span::styled(
            format!("{}{asset}", if active { SELECTED_SYMBOL } else { "  " }),
            style,
        )));
    }
    push_error_line(error, theme.danger, &mut lines);

    let visible = usize::from(height);
    let scroll = cursor_line.saturating_sub(visible.saturating_sub(1));
    (lines, scroll, hit_rows)
}
