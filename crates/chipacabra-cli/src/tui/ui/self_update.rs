//! Self-update modal rendering with full-update components and mouse buttons.

use chipacabra_app::self_update::{FullUpdatePlan, UpdateComponent, UpdateStage, UpdateStepEvent};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

use super::icons;
use super::{SPINNER, popup_rect};
use crate::tui::app::App;
use crate::tui::app::self_update::SelfUpdateModal;
use crate::tui::format;
use crate::tui::i18n::{t, t_fmt};
use crate::tui::model::{HitMap, HitTarget};
use crate::tui::theme::Theme;

/// Renders the self-update modal for the active [`SelfUpdateModal`] state.
pub(super) fn draw_self_update(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    modal: &SelfUpdateModal,
    hits: &mut HitMap,
) {
    let theme = app.theme();
    let locale = app.locale();
    let popup = popup_rect(area, 82, 17);
    hits.modal_area = popup;
    let spinner = SPINNER[app.ticks() % SPINNER.len()];
    let current = format!("v{}", env!("CARGO_PKG_VERSION"));

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            t_fmt(
                locale,
                "selfUpdate.currentVersion",
                &[("version", &current)],
            ),
            Style::new().fg(theme.text),
        )),
    ];
    lines.extend(state_lines(app, modal, spinner));
    lines.push(Line::from(""));

    let button_row_y = popup.y.saturating_add(1).saturating_add(lines.len() as u16);
    if let Some(buttons) = action_buttons_line(app, modal, popup, button_row_y, hits) {
        lines.push(buttons);
        lines.push(Line::from(""));
    }
    lines.push(hint_line(app, modal));

    let paragraph = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(theme.border_focus))
                .style(theme.surface_style())
                .title(Span::styled(
                    format!(" {} ", t(locale, "selfUpdate.title")),
                    theme.strong(),
                )),
        );
    frame.render_widget(Clear, popup);
    frame.render_widget(paragraph, popup);
}

/// Renders clickable action pills and records their hit rects inside `popup`.
fn action_buttons_line(
    app: &App,
    modal: &SelfUpdateModal,
    popup: Rect,
    row_y: u16,
    hits: &mut HitMap,
) -> Option<Line<'static>> {
    if modal.is_busy() || row_y >= popup.y.saturating_add(popup.height.saturating_sub(1)) {
        return None;
    }
    let theme = app.theme();
    let locale = app.locale();
    let mut x = popup.x.saturating_add(2);
    let mut spans = vec![Span::raw(" ")];

    let primary_label = match modal {
        SelfUpdateModal::Available { .. } => Some(format!(
            " {} {} ",
            icons::UPDATE,
            t(locale, "selfUpdate.installBtn")
        )),
        SelfUpdateModal::Error(_) => Some(format!(" {} ", t(locale, "selfUpdate.retryBtn"))),
        SelfUpdateModal::UpToDate => Some(format!(" {} ", t(locale, "selfUpdate.recheckBtn"))),
        SelfUpdateModal::Checking
        | SelfUpdateModal::Updating(_)
        | SelfUpdateModal::Installed { .. } => None,
    };

    if let Some(label) = primary_label {
        let width = format::display_width(&label);
        hits.push(Rect::new(x, row_y, width, 1), HitTarget::SelfUpdateInstall);
        x = x.saturating_add(width + 2);
        spans.push(Span::styled(
            label,
            Style::new()
                .fg(theme.on_accent)
                .bg(theme.fresh)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw("  "));
    }

    let close_label = format!(" {} ", t(locale, "selfUpdate.closeBtn"));
    let close_w = format::display_width(&close_label);
    hits.push(Rect::new(x, row_y, close_w, 1), HitTarget::SelfUpdateClose);
    spans.push(Span::styled(close_label, theme.pill_muted()));

    Some(Line::from(spans))
}

/// Builds the modal body lines for the current state.
fn state_lines(app: &App, modal: &SelfUpdateModal, spinner: &str) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    match modal {
        SelfUpdateModal::Checking => vec![busy_line(
            theme,
            spinner,
            t(locale, "selfUpdate.checking").to_owned(),
        )],
        SelfUpdateModal::Available { plan } => available_lines(app, plan),
        SelfUpdateModal::UpToDate => vec![Line::from(Span::styled(
            t(locale, "selfUpdate.upToDate"),
            Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
        ))],
        SelfUpdateModal::Updating(event) => updating_lines(app, event, spinner),
        SelfUpdateModal::Installed { outcome } => {
            let version = format!("v{}", outcome.version);
            vec![Line::from(Span::styled(
                t_fmt(locale, "selfUpdate.installed", &[("version", &version)]),
                Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
            ))]
        }
        SelfUpdateModal::Error(error) => vec![Line::from(Span::styled(
            t_fmt(locale, "selfUpdate.error", &[("error", error)]),
            Style::new().fg(theme.danger),
        ))],
    }
}

/// Body lines for an available full update (version, components, size, date).
fn available_lines(app: &App, plan: &FullUpdatePlan) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let version = format!("v{}", plan.version());
    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            t(locale, "selfUpdate.available"),
            Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            t_fmt(locale, "selfUpdate.targetVersion", &[("version", &version)]),
            Style::new().fg(theme.accent),
        )),
    ];
    if let Some(gui) = &plan.gui {
        let from = gui
            .installed
            .version
            .as_deref()
            .map_or_else(|| "installed".to_owned(), |v| format!("v{v}"));
        let path = gui.installed.path.display().to_string();
        lines.push(Line::from(Span::styled(
            t_fmt(
                locale,
                "selfUpdate.componentGui",
                &[("from", &from), ("to", &version), ("path", &path)],
            ),
            Style::new().fg(theme.text),
        )));
    }
    if let Some(cli) = &plan.cli {
        let from = format!("v{}", env!("CARGO_PKG_VERSION"));
        lines.push(Line::from(Span::styled(
            t_fmt(
                locale,
                "selfUpdate.componentCli",
                &[("from", &from), ("to", &version), ("name", &cli.asset.name)],
            ),
            Style::new().fg(theme.text),
        )));
    }
    if let Some(size) = plan.total_size() {
        let size = chipacabra_core::storage::human_bytes(size);
        lines.push(Line::from(Span::styled(
            t_fmt(locale, "selfUpdate.assetSize", &[("size", &size)]),
            Style::new().fg(theme.text),
        )));
    }
    if let Some(published) = &plan.published_at {
        lines.push(Line::from(Span::styled(
            t_fmt(locale, "selfUpdate.published", &[("date", published)]),
            theme.muted(),
        )));
    }
    lines
}

/// Body lines for an active step (download progress or installation phase).
fn updating_lines(app: &App, event: &UpdateStepEvent, spinner: &str) -> Vec<Line<'static>> {
    let theme = app.theme();
    let locale = app.locale();
    let component = match event.component {
        UpdateComponent::Gui => t(locale, "selfUpdate.componentGuiShort"),
        UpdateComponent::Cli => t(locale, "selfUpdate.componentCliShort"),
    };
    let step = event.step.to_string();
    let total_steps = event.total_steps.to_string();
    let header = t_fmt(
        locale,
        "selfUpdate.stepHeader",
        &[
            ("step", &step),
            ("total", &total_steps),
            ("component", component),
        ],
    );
    let version = format!("v{}", event.version);

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(header, Style::new().fg(theme.text))),
    ];
    match event.stage {
        UpdateStage::Downloading { downloaded, total } => {
            let downloaded_text = chipacabra_core::storage::human_bytes(downloaded);
            let line = match total {
                Some(total) => {
                    let total_text = chipacabra_core::storage::human_bytes(total);
                    t_fmt(
                        locale,
                        "selfUpdate.downloading",
                        &[
                            ("version", &version),
                            ("downloaded", &downloaded_text),
                            ("total", &total_text),
                        ],
                    )
                }
                None => t_fmt(
                    locale,
                    "selfUpdate.downloadingUnknown",
                    &[("version", &version), ("downloaded", &downloaded_text)],
                ),
            };
            lines.push(busy_line(theme, spinner, line));
            let bar = format::progress_bar(downloaded, total);
            if !bar.is_empty() {
                lines.push(Line::from(Span::styled(bar, Style::new().fg(theme.fresh))));
            }
        }
        UpdateStage::Installing => {
            lines.push(busy_line(
                theme,
                spinner,
                t_fmt(
                    locale,
                    "selfUpdate.installingComponent",
                    &[("component", component), ("version", &version)],
                ),
            ));
        }
    }
    lines
}

/// Accent-colored spinner line used by checking/installing/downloading states.
fn busy_line(theme: Theme, spinner: &str, message: String) -> Line<'static> {
    Line::from(Span::styled(
        format!("{spinner} {message}"),
        Style::new().fg(theme.accent).add_modifier(Modifier::BOLD),
    ))
}

/// Key hint line matching the active modal state.
fn hint_line(app: &App, modal: &SelfUpdateModal) -> Line<'static> {
    let theme = app.theme();
    let locale = app.locale();
    if modal.is_busy() {
        return Line::from(Span::styled(
            t(locale, "selfUpdate.hintBusy"),
            Style::new().fg(theme.warn),
        ));
    }
    let key = if matches!(modal, SelfUpdateModal::Available { .. }) {
        "selfUpdate.hintAvailable"
    } else {
        "selfUpdate.hintChecking"
    };
    Line::from(Span::styled(t(locale, key), theme.muted()))
}
