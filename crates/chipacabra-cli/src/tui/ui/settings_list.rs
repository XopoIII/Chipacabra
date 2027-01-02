//! Main list sections for the Settings modal (Appearance, GitHub, Gist Sync, Scheduler).

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::super::icons::SELECTED_SYMBOL;
use crate::tui::app::App;
use crate::tui::app::settings::{SettingsItem, SettingsModal};
use crate::tui::i18n::{self, Locale, t};
use crate::tui::theme::Theme;

pub(super) fn build_settings_list(
    app: &App,
    modal: &SettingsModal,
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let items = modal.items();
    push_appearance_section(app, modal, &items, lines, hit_rows);
    push_github_section(app, modal, &items, lines, hit_rows);
    push_sync_section(app, modal, &items, lines, hit_rows);
    push_schedule_section(app, modal, &items, lines, hit_rows);
}

#[expect(
    clippy::too_many_arguments,
    reason = "renders one Settings key/value row and registers its click target"
)]
fn push_settings_row(
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
    idx: usize,
    theme: Theme,
    active: bool,
    label: &str,
    value: String,
    danger: bool,
) {
    let marker = if active { SELECTED_SYMBOL } else { "  " };
    let style = if active {
        theme.row_highlight()
    } else if danger {
        Style::new().fg(theme.danger)
    } else {
        Style::new().fg(theme.text)
    };
    let val_style = if active {
        style
    } else {
        Style::new().fg(theme.accent)
    };
    hit_rows.push((lines.len(), idx));
    lines.push(Line::from(vec![
        Span::styled(format!("{marker}{label:<34} "), style),
        Span::styled(value, val_style),
    ]));
}

fn push_section_header(
    lines: &mut Vec<Line<'static>>,
    theme: Theme,
    locale: Locale,
    title_key: &str,
    summary: &str,
    ok: bool,
) {
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled(t(locale, title_key), theme.strong()),
        Span::styled(
            format!("  ({summary})"),
            if ok {
                Style::new().fg(theme.fresh)
            } else {
                theme.muted()
            },
        ),
    ]));
}

#[expect(
    clippy::too_many_lines,
    reason = "renders all appearance and local preference rows in Settings"
)]
fn push_appearance_section(
    app: &App,
    modal: &SettingsModal,
    items: &[SettingsItem],
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    lines.push(Line::from(Span::styled(
        t(locale, "settings.sectionAppearance"),
        theme.strong(),
    )));
    for (idx, item) in items.iter().enumerate() {
        let active = idx == modal.cursor;
        match item {
            SettingsItem::SelfUpdate => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.selfUpdate"),
                format!("v{}", env!("CARGO_PKG_VERSION")),
                false,
            ),
            SettingsItem::Theme => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.theme"),
                i18n::theme_label(locale, app.theme_mode()).to_owned(),
                false,
            ),
            SettingsItem::IconColor => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.iconColor"),
                i18n::icon_color_label(locale, app.icon_color()).to_owned(),
                false,
            ),
            SettingsItem::Language => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.language"),
                i18n::language_label(locale, app.language()).to_owned(),
                false,
            ),
            SettingsItem::Mouse => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.mouse"),
                t(
                    locale,
                    if app.mouse_enabled() {
                        "settings.on"
                    } else {
                        "settings.off"
                    },
                )
                .to_owned(),
                false,
            ),
            SettingsItem::IgnoredSources => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.ignoredSources"),
                if app.ignored_providers().is_empty() {
                    t(locale, "settings.ignoredNone").to_owned()
                } else {
                    app.ignored_providers()
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                },
                false,
            ),
            SettingsItem::TouchId => push_settings_row(
                lines,
                hit_rows,
                idx,
                theme,
                active,
                t(locale, "settings.touchId"),
                t(
                    locale,
                    if modal.touch_id.enabled {
                        "settings.on"
                    } else {
                        "settings.off"
                    },
                )
                .to_owned(),
                false,
            ),
            _ => {}
        }
    }
}

fn push_github_section(
    app: &App,
    modal: &SettingsModal,
    items: &[SettingsItem],
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let summary = modal.github.as_ref().map_or_else(
        || t(locale, "settings.loading").to_owned(),
        |gh| {
            if gh.authenticated {
                let login = gh
                    .login
                    .as_deref()
                    .unwrap_or_else(|| t(locale, "settings.signedIn"));
                let quota = gh
                    .remaining
                    .zip(gh.rate_limit)
                    .map_or_else(String::new, |(rem, lim)| format!(" · {rem}/{lim} API"));
                format!("@{login}{quota}")
            } else {
                t(locale, "settings.githubNotSignedIn").to_owned()
            }
        },
    );
    let ok = modal.github.as_ref().is_some_and(|gh| gh.authenticated);
    let mut header_pushed = false;
    for (idx, item) in items.iter().enumerate() {
        let active = idx == modal.cursor;
        let (label_key, danger) = match item {
            SettingsItem::GithubDeviceLogin => ("settings.githubDeviceLogin", false),
            SettingsItem::GithubPatLogin => ("settings.githubPatLogin", false),
            SettingsItem::GithubLogout => ("settings.githubLogout", true),
            _ => continue,
        };
        if !header_pushed {
            push_section_header(lines, theme, locale, "settings.sectionGithub", &summary, ok);
            header_pushed = true;
        }
        push_settings_row(
            lines,
            hit_rows,
            idx,
            theme,
            active,
            t(locale, label_key),
            String::new(),
            danger,
        );
    }
}

fn push_sync_section(
    app: &App,
    modal: &SettingsModal,
    items: &[SettingsItem],
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let summary = modal.sync.as_ref().map_or_else(
        || t(locale, "settings.loading").to_owned(),
        |info| {
            info.gist_id.as_deref().map_or_else(
                || t(locale, "settings.syncDisabled").to_owned(),
                |id| {
                    let short = id.get(..8).unwrap_or(id);
                    format!("Gist {short}…")
                },
            )
        },
    );
    let ok = modal
        .sync
        .as_ref()
        .is_some_and(|info| info.gist_id.is_some());
    let mut header_pushed = false;
    for (idx, item) in items.iter().enumerate() {
        let active = idx == modal.cursor;
        let (label_key, danger) = match item {
            SettingsItem::SyncEnable => ("settings.syncEnable", false),
            SettingsItem::SyncLink => ("settings.syncLink", false),
            SettingsItem::SyncNow => ("settings.syncNow", false),
            SettingsItem::SyncDisconnect => ("settings.syncDisconnect", false),
            SettingsItem::SyncDelete => ("settings.syncDelete", true),
            _ => continue,
        };
        if !header_pushed {
            push_section_header(lines, theme, locale, "settings.sectionSync", &summary, ok);
            header_pushed = true;
        }
        push_settings_row(
            lines,
            hit_rows,
            idx,
            theme,
            active,
            t(locale, label_key),
            String::new(),
            danger,
        );
    }
}

fn push_schedule_section(
    app: &App,
    modal: &SettingsModal,
    items: &[SettingsItem],
    lines: &mut Vec<Line<'static>>,
    hit_rows: &mut Vec<(usize, usize)>,
) {
    let theme = app.theme();
    let locale = app.locale();
    let summary = modal.schedule.as_ref().map_or_else(
        || t(locale, "settings.loading").to_owned(),
        |st| {
            if st.enabled {
                st.detail.clone()
            } else {
                t(locale, "settings.off").to_owned()
            }
        },
    );
    let ok = modal.schedule.as_ref().is_some_and(|st| st.enabled);
    let mut header_pushed = false;
    for (idx, item) in items.iter().enumerate() {
        let active = idx == modal.cursor;
        let (label_key, danger) = match item {
            SettingsItem::ScheduleNotify => ("settings.scheduleEnableNotify", false),
            SettingsItem::ScheduleAuto => ("settings.scheduleEnableAuto", false),
            SettingsItem::ScheduleDisable => ("settings.scheduleDisable", true),
            _ => continue,
        };
        if !header_pushed {
            push_section_header(
                lines,
                theme,
                locale,
                "settings.sectionSchedule",
                &summary,
                ok,
            );
            header_pushed = true;
        }
        push_settings_row(
            lines,
            hit_rows,
            idx,
            theme,
            active,
            t(locale, label_key),
            String::new(),
            danger,
        );
    }
}
