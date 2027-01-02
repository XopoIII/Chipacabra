//! Detail, session-log and help overlays for the TUI.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{App, row_update};
use crate::tui::format;
use crate::tui::i18n::{self, t, t_message};
use crate::tui::model::{DetailOverlay, ModalButtonId};

impl App {
    /// Opens release notes / full details for the highlighted update.
    pub(super) fn open_update_details(&mut self) {
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            return;
        };
        let Some(update) = row_update(&self.results, &row) else {
            return;
        };
        let locale = self.locale();
        let installed = update.app.version.as_ref().map_or_else(
            || t(locale, "inspector.unknown").to_owned(),
            ToString::to_string,
        );
        let mut lines = vec![
            format!("{}: {installed} -> {}", update.app.name, update.available),
            format!(
                "{}: {}",
                t(locale, "inspector.provider"),
                format::provider_label_localized(locale, update)
            ),
            format!("{}: {}", t(locale, "inspector.package"), update.package),
            format!(
                "{}: {}",
                t(locale, "inspector.cli"),
                format::cli_command_for_update(update)
            ),
        ];
        if let Some(date) = &update.available_released {
            lines.push(format!("{}: {date}", t(locale, "inspector.released")));
        }
        if let Some(url) = &update.release_url {
            lines.push(format!("URL: {url}"));
        }
        lines.push(String::new());
        match &update.release_notes {
            Some(notes) => {
                let formatted = chipacabra_core::text::format_release_notes_plain(notes);
                lines.extend(formatted.lines().map(str::to_owned));
            }
            None => lines.push(t(locale, "inspector.noNotes").to_owned()),
        }
        self.detail = Some(DetailOverlay {
            title: format!(
                " {} ({}) ",
                t(locale, "inspector.releaseNotes"),
                t(locale, "modal.scrollCloseHint")
            ),
            lines,
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }

    /// Opens details for the highlighted application.
    pub(super) fn open_app_details(&mut self) {
        let rows = self.apps_visible();
        let Some(row) = rows.get(self.cursor()) else {
            return;
        };
        let locale = self.locale();
        let mut lines = vec![
            format!("{}: {}", t(locale, "updates.colApp"), row.app.name),
            format!("{}: {}", t(locale, "apps.colKind"), t(locale, row.kind)),
            format!("{}: {}", t(locale, "apps.colSource"), row.source),
        ];
        if let Some(version) = &row.app.version {
            lines.push(format!("{}: {version}", t(locale, "apps.colVersion")));
        }
        if let Some(offered) = &row.newer_than_source {
            lines.push(format!(
                "{}: {offered}",
                t(locale, "inspector.sourceOffers")
            ));
        }
        if let Some(publisher) = &row.app.publisher {
            lines.push(format!("{}: {publisher}", t(locale, "inspector.publisher")));
        }
        if let Some(path) = chipacabra_app::keys::install_path(&row.app) {
            lines.push(format!("{}: {path}", t(locale, "inspector.path")));
        }
        if let Some(bundle) = &row.app.meta.bundle_id {
            lines.push(format!("{}: {bundle}", t(locale, "inspector.bundleId")));
        }
        if let Some(update) = &row.update {
            lines.push(format!(
                "{}: {}",
                t(locale, "inspector.package"),
                update.package
            ));
            lines.push(format!(
                "{}: {}",
                t(locale, "inspector.provider"),
                update.provider
            ));
            if let Some(notes) = &update.release_notes {
                let formatted = chipacabra_core::text::format_release_notes_plain(notes);
                lines.push(String::new());
                lines.push(format!("{}:", t(locale, "inspector.releaseNotes")));
                lines.extend(formatted.lines().map(str::to_owned));
            }
        }
        if let Some(reason) = &row.reason {
            lines.push(format!("{}: {reason}", t(locale, "inspector.reason")));
        }
        self.detail = Some(DetailOverlay {
            title: format!(
                " {} ({}) ",
                row.app.name,
                t(locale, "modal.scrollCloseHint")
            ),
            lines,
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }

    /// Opens details for the highlighted leftover.
    pub(super) fn open_leftover_details(&mut self) {
        let rows = self.leftovers_visible();
        let Some(item) = rows.get(self.cursor()).copied() else {
            return;
        };
        let locale = self.locale();
        let reason = item
            .reason_message
            .as_ref()
            .map_or_else(|| item.reason.clone(), |msg| t_message(locale, msg));
        let detail = item
            .detail_message
            .as_ref()
            .map_or_else(|| item.detail.clone(), |msg| t_message(locale, msg));
        self.detail = Some(DetailOverlay {
            title: format!(" {} ({}) ", item.name, t(locale, "modal.scrollCloseHint")),
            lines: vec![
                format!("ID: {}", item.id),
                format!(
                    "{}: {}",
                    t(locale, "cleanup.colKind"),
                    i18n::leftover_kind_label(locale, item.kind)
                ),
                format!(
                    "{}: {}",
                    t(locale, "cleanup.colRisk"),
                    i18n::leftover_risk_label(locale, item.risk)
                ),
                format!(
                    "{}: {} ({} bytes)",
                    t(locale, "cleanup.colSize"),
                    chipacabra_core::storage::human_bytes(item.size_bytes),
                    item.size_bytes
                ),
                format!("{}: {reason}", t(locale, "inspector.reason")),
                format!("{}: {detail}", t(locale, "inspector.detail")),
                format!(
                    "{}: {}",
                    t(locale, "inspector.path"),
                    item.path
                        .as_ref()
                        .map_or_else(String::new, |path| path.display().to_string())
                ),
            ],
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }

    /// Opens details for the highlighted maintenance action.
    pub(super) fn open_action_details(&mut self) {
        let rows = self.actions_visible();
        let Some(action) = rows.get(self.cursor()).copied() else {
            return;
        };
        let locale = self.locale();
        let title = i18n::maintenance_title(locale, action);
        let desc = i18n::maintenance_description(locale, action);
        let mut lines = vec![
            format!("{}: {title}", t(locale, "cleanup.colAction")),
            format!("ID: {}", action.id),
            format!("{}: {}", t(locale, "inspector.provider"), action.provider),
            format!(
                "{}: {}",
                t(locale, "cleanup.colSize"),
                action.size_bytes.map_or_else(
                    || t(locale, "inspector.unknown").to_owned(),
                    chipacabra_core::storage::human_bytes
                )
            ),
        ];
        if !desc.is_empty() {
            lines.push(format!("{}: {desc}", t(locale, "inspector.detail")));
        }
        if action.requires_admin {
            lines.push(t(locale, "inspector.adminRequired").to_owned());
        }
        if let Some(command) = &action.command {
            lines.push(format!("{}: {command}", t(locale, "inspector.command")));
        }
        if action.path_details.is_empty() {
            for path in &action.paths {
                lines.push(format!("{}: {path}", t(locale, "inspector.path")));
            }
        } else {
            for detail in &action.path_details {
                let sz = if detail.size_bytes > 0 {
                    format!(
                        " ({})",
                        chipacabra_core::storage::human_bytes(detail.size_bytes)
                    )
                } else {
                    String::new()
                };
                lines.push(format!(
                    "{}: {}{sz}",
                    t(locale, "inspector.path"),
                    detail.path
                ));
            }
        }
        self.detail = Some(DetailOverlay {
            title: format!(" {title} ({}) ", t(locale, "modal.scrollCloseHint")),
            lines,
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }

    /// Opens details for the highlighted history entry.
    pub(super) fn open_history_details(&mut self) {
        let rows = self.history_visible();
        let Some(entry) = rows.get(self.cursor()).copied() else {
            return;
        };
        let locale = self.locale();
        let detail = entry
            .detail_message
            .as_ref()
            .map_or_else(|| entry.detail.clone(), |msg| t_message(locale, msg));
        self.detail = Some(DetailOverlay {
            title: format!(" {} ({}) ", entry.name, t(locale, "modal.scrollCloseHint")),
            lines: vec![
                format!(
                    "{}: {}",
                    t(locale, "activity.colTime"),
                    format::format_timestamp(entry.timestamp)
                ),
                format!("{}: {}", t(locale, "activity.colAction"), entry.action),
                format!("{}: {}", t(locale, "activity.colName"), entry.name),
                format!(
                    "{}: {}",
                    t(locale, "inspector.package"),
                    entry.package.as_deref().unwrap_or("-")
                ),
                format!(
                    "{}: {}",
                    t(locale, "activity.colResult"),
                    if entry.ok {
                        t(locale, "activity.ok")
                    } else {
                        t(locale, "activity.failed")
                    }
                ),
                format!("{}: {detail}", t(locale, "activity.colDetail")),
            ],
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }

    /// Opens the session operation log overlay (`L`).
    pub(super) fn open_log_overlay(&mut self) {
        let locale = self.locale();
        let mut lines = Vec::new();
        if let Some(path) = &self.log_path {
            lines.push(format!(
                "{}: {}",
                t(locale, "inspector.path"),
                path.display()
            ));
            lines.push(String::new());
        }
        if !self.errors.is_empty() {
            lines.push(format!("{}:", t(locale, "doctor.errorsHeading")));
            for err in &self.errors {
                lines.push(format!("  ! {err}"));
            }
            lines.push(String::new());
        }
        if self.log_lines.is_empty() {
            lines.push(t(locale, "modal.logEmpty").to_owned());
        } else {
            lines.extend(self.log_lines.iter().cloned());
        }
        self.detail = Some(DetailOverlay {
            title: format!(
                " {} ({}) ",
                t(locale, "modal.logTitle"),
                t(locale, "modal.scrollCloseHint")
            ),
            lines,
            scroll: 0,
            is_log: true,
            is_help: false,
        });
    }

    /// Opens the keyboard & mouse shortcuts help overlay (`?`).
    pub(super) fn open_help_overlay(&mut self) {
        let locale = self.locale();
        let lines: Vec<String> = t(locale, "help.body").lines().map(str::to_owned).collect();
        self.detail = Some(DetailOverlay {
            title: format!(
                " {} ({}) ",
                t(locale, "modal.helpTitle"),
                t(locale, "modal.scrollCloseHint")
            ),
            lines,
            scroll: 0,
            is_log: false,
            is_help: true,
        });
    }

    /// Scrolls or closes the active detail overlay.
    pub(super) fn on_detail_key(&mut self, key: KeyEvent) {
        let max_scroll = self.detail_max_scroll;
        let Some(detail) = self.detail.as_mut() else {
            return;
        };
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'n') => self.detail = None,
            KeyCode::Char('L') if detail.is_log => self.detail = None,
            KeyCode::Char('?') if detail.is_help => self.detail = None,
            KeyCode::Up | KeyCode::Char('k') => {
                detail.scroll = detail.scroll.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                detail.scroll = detail.scroll.saturating_add(1).min(max_scroll);
            }
            KeyCode::PageUp => {
                detail.scroll = detail.scroll.saturating_sub(10);
            }
            KeyCode::PageDown => {
                detail.scroll = detail.scroll.saturating_add(10).min(max_scroll);
            }
            KeyCode::Home => detail.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => detail.scroll = max_scroll,
            _ => {}
        }
    }

    /// Handles footer button clicks inside the Detail overlay.
    pub(super) fn on_detail_button(&mut self, button: ModalButtonId) {
        if matches!(button, ModalButtonId::Cancel | ModalButtonId::Confirm) {
            self.detail = None;
        }
    }
}
