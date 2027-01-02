//! Single update table row builder for the TUI Updates/System tables.

use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Cell, Row};

use crate::tui::app::App;
use crate::tui::format::{self, VersionBump};
use crate::tui::i18n::t;
use crate::tui::ui::icons;

/// Builds a single update item row with selection/reboot state, versions and optional dates.
pub(super) fn build_update_item_row(
    app: &App,
    update: &chipacabra_core::model::AppUpdate,
    is_skipped: bool,
    show_dates: bool,
) -> Row<'static> {
    let theme = app.theme();
    let locale = app.locale();
    let key = chipacabra_app::update_key(update);
    let selected = app.is_selected(app.section(), &key);
    let is_pending_reboot = update.is_pending_reboot();
    let is_wsl_pacman = App::is_wsl_pacman(update);
    let (mark, mark_style): (&str, Style) = if is_skipped || is_wsl_pacman {
        (" - ", theme.muted())
    } else if is_pending_reboot {
        (
            " ~ ",
            Style::new().fg(theme.warn).add_modifier(Modifier::BOLD),
        )
    } else if selected {
        (
            "[x]",
            Style::new().fg(theme.fresh).add_modifier(Modifier::BOLD),
        )
    } else {
        ("[ ]", theme.muted())
    };
    let installed_raw = update.app.version.as_ref().map(ToString::to_string);
    let installed = format::display_version(installed_raw.as_deref());
    let available_base = format::display_version(Some(&update.available));
    let bump = format::version_bump(installed_raw.as_deref(), &update.available);
    let available = if update.devel {
        format!("{available_base} ({})", t(locale, "update.newCommit"))
    } else if bump == Some(VersionBump::Major) {
        format!("{available_base} !")
    } else {
        available_base
    };
    let provider = format::provider_label_localized(locale, update);
    let provider_cell = if is_pending_reboot {
        Cell::from(format!(
            "[{provider} · {}]",
            t(locale, "update.restartPending")
        ))
        .style(Style::new().fg(theme.warn))
    } else if update.requires_restart() {
        Cell::from(format!("[{provider} {}]", icons::REFRESH))
            .style(theme.provider_style(&update.provider))
    } else {
        Cell::from(format!("[{provider}]")).style(theme.provider_style(&update.provider))
    };
    let name_style = if is_skipped {
        theme.muted()
    } else {
        Style::new().fg(theme.text_strong)
    };

    let mut cells = vec![
        Cell::from(mark).style(mark_style),
        Cell::from(update.app.name.clone()).style(name_style),
        Cell::from(installed).style(theme.muted()),
        Cell::from(available).style(theme.bump_style(bump)),
    ];
    if show_dates {
        let installed_date = update
            .app
            .meta
            .install_date
            .clone()
            .unwrap_or_else(|| "-".to_owned());
        let updated_date = update
            .app
            .meta
            .last_updated
            .map(format::format_timestamp)
            .and_then(|timestamp| timestamp.split(' ').next().map(str::to_owned))
            .unwrap_or_else(|| "-".to_owned());
        cells.push(Cell::from(format!("{installed_date} / {updated_date}")).style(theme.muted()));
    }
    cells.push(provider_cell);
    Row::new(cells)
}
