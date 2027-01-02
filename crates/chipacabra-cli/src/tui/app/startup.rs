//! Autostart (Startup) section state, lazy loading and details.

use std::fmt::Write as _;

use chipacabra_core::autostart::{StartupEntry, StartupReport};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use crate::tui::i18n::{
    startup_scope_label, startup_source_label, startup_state_label, startup_trigger_label, t,
};
use crate::tui::model::{DetailOverlay, Section, StartupSubTab};
use crate::tui::worker;

impl App {
    /// Report from the last autostart scan, if any.
    pub(in crate::tui) fn startup_report(&self) -> Option<&StartupReport> {
        self.startup_report.as_ref()
    }

    /// Whether an autostart scan is running.
    pub(in crate::tui) fn startup_loading(&self) -> bool {
        self.startup_loading
    }

    /// Whether advanced/system autostart entries are shown.
    pub(in crate::tui) fn startup_advanced(&self) -> bool {
        self.startup_advanced
    }

    /// Number of scan warnings.
    pub(in crate::tui) fn startup_warning_count(&self) -> usize {
        self.startup_report
            .as_ref()
            .map_or(0, |report| report.warnings.len())
    }

    /// Active entity sub-tab inside Startup.
    pub(in crate::tui) fn startup_sub_tab(&self) -> StartupSubTab {
        self.startup_sub_tab
    }

    /// Switches the active Startup entity sub-tab and clamps the cursor.
    pub(in crate::tui) fn set_startup_sub_tab(&mut self, tab: StartupSubTab) {
        self.startup_sub_tab = tab;
        self.inspector.scroll = 0;
        self.clamp_cursor();
    }

    /// Total autostart entries visible under the current advanced toggle (independent of search/sub-tab)
    /// for the Navigation Rail badge.
    pub(in crate::tui) fn startup_total_count(&self) -> usize {
        let Some(report) = self.startup_report.as_ref() else {
            return 0;
        };
        report
            .entries
            .iter()
            .filter(|entry| self.startup_advanced || (!entry.advanced && !entry.system))
            .count()
    }

    /// Autostart entries matching the current advanced toggle and search filter (before sub-tab).
    fn startup_entries_base(&self) -> Vec<&StartupEntry> {
        let Some(report) = self.startup_report.as_ref() else {
            return Vec::new();
        };
        let needle = self.filter.text.to_lowercase();
        let locale = self.locale();
        report
            .entries
            .iter()
            .filter(|entry| {
                if !self.startup_advanced && (entry.advanced || entry.system) {
                    return false;
                }
                needle.is_empty()
                    || [
                        entry.name.as_str(),
                        entry.source.key(),
                        startup_source_label(locale, entry.source),
                        entry.state.key(),
                        startup_state_label(locale, entry.state),
                        entry.trigger.key(),
                        startup_trigger_label(locale, entry.trigger),
                        entry.program.as_deref().unwrap_or_default(),
                        entry.command.as_str(),
                        entry.location.as_str(),
                        entry.publisher.as_deref().unwrap_or_default(),
                    ]
                    .iter()
                    .any(|field| field.to_lowercase().contains(&needle))
            })
            .collect()
    }

    /// Visible counts for each Startup entity sub-tab: `(all, apps, tasks, services, extensions)`.
    pub(in crate::tui) fn startup_tab_counts(&self) -> [usize; 5] {
        let base = self.startup_entries_base();
        let mut counts = [base.len(), 0, 0, 0, 0];
        for entry in base {
            match StartupSubTab::category_of(entry) {
                StartupSubTab::Apps => counts[1] += 1,
                StartupSubTab::Tasks => counts[2] += 1,
                StartupSubTab::Services => counts[3] += 1,
                StartupSubTab::Extensions => counts[4] += 1,
                StartupSubTab::All => {}
            }
        }
        counts
    }

    /// Available Startup sub-tabs (omits Extensions when advanced is off and empty).
    pub(in crate::tui) fn startup_available_tabs(&self) -> Vec<StartupSubTab> {
        let counts = self.startup_tab_counts();
        if self.startup_advanced || counts[4] > 0 {
            StartupSubTab::ALL.to_vec()
        } else {
            vec![
                StartupSubTab::All,
                StartupSubTab::Apps,
                StartupSubTab::Tasks,
                StartupSubTab::Services,
            ]
        }
    }

    /// Autostart entries matching the current advanced toggle, search filter and sub-tab.
    pub(in crate::tui) fn startup_entries_visible(&self) -> Vec<&StartupEntry> {
        let tab = self.startup_sub_tab;
        self.startup_entries_base()
            .into_iter()
            .filter(|entry| tab == StartupSubTab::All || StartupSubTab::category_of(entry) == tab)
            .collect()
    }

    /// Number of visible autostart rows.
    pub(in crate::tui) fn startup_visible_count(&self) -> usize {
        self.startup_entries_visible().len()
    }

    /// Starts a basic or detailed autostart scan on a background thread.
    pub(in crate::tui) fn start_autostart_scan(&mut self, detailed: bool) {
        if self.startup_loading {
            self.set_status("autostart scan is already running");
            return;
        }
        self.startup_loading = true;
        self.status = if detailed {
            "running detailed autostart scan...".to_owned()
        } else {
            "scanning autostart...".to_owned()
        };
        if self.workers_enabled() {
            worker::spawn_startup_scan(detailed, self.tx.clone());
        } else {
            let result = Ok(chipacabra_core::autostart::scan_with(detailed));
            self.apply_startup_report(result);
        }
    }

    /// Applies a finished autostart scan result.
    pub(in crate::tui) fn apply_startup_report(&mut self, result: Result<StartupReport, String>) {
        self.startup_loading = false;
        match result {
            Ok(report) => {
                let total = report.entries.len();
                let enabled = report.enabled_count();
                let warnings = report.warnings.len();
                let detailed = report.detailed;
                self.startup_report = Some(report);
                self.clamp_cursor();
                let mut status = format!("{total} autostart entries ({enabled} enabled");
                if detailed {
                    status.push_str(", detailed");
                }
                if warnings > 0 {
                    let _ = write!(status, ", {warnings} warning(s)");
                }
                status.push(')');
                self.set_status(status);
            }
            Err(error) => {
                self.errors.push(error.clone());
                self.set_status(format!("autostart scan failed: {error}"));
            }
        }
    }

    /// Toggles visibility of advanced/system autostart entries.
    pub(in crate::tui) fn toggle_startup_advanced(&mut self) {
        if self.section != Section::Startup {
            return;
        }
        self.startup_advanced = !self.startup_advanced;
        if self.startup_sub_tab == StartupSubTab::Extensions
            && !self
                .startup_available_tabs()
                .contains(&StartupSubTab::Extensions)
        {
            self.startup_sub_tab = StartupSubTab::All;
        }
        self.inspector.scroll = 0;
        self.clamp_cursor();
        self.set_status(if self.startup_advanced {
            "showing advanced and system autostart entries"
        } else {
            "showing user-facing autostart entries"
        });
    }

    /// Starts the detailed scan after an explicit user action.
    pub(in crate::tui) fn request_detailed_startup_scan(&mut self) {
        if self.section != Section::Startup {
            return;
        }
        if self.startup_loading {
            self.set_status("autostart scan is already running");
            return;
        }
        self.start_autostart_scan(true);
    }

    /// Startup-section key bindings.
    pub(in crate::tui) fn on_startup_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('[') | KeyCode::Left => self.step_startup_sub_tab(-1),
            KeyCode::Char(']') | KeyCode::Right => self.step_startup_sub_tab(1),
            KeyCode::Char('v') => self.toggle_startup_advanced(),
            KeyCode::Char('D') => self.request_detailed_startup_scan(),
            KeyCode::Char('t') => self.startup_primary_action(),
            KeyCode::Char('e') => self.startup_secondary_action(),
            KeyCode::Char('o') => self.startup_tertiary_action(),
            KeyCode::Char('x') => self.open_startup_delete_modal(),
            KeyCode::Enter | KeyCode::Char('n') => self.open_startup_details(),
            _ => {}
        }
    }

    /// Moves to the next or previous available Startup entity sub-tab.
    fn step_startup_sub_tab(&mut self, delta: isize) {
        let tabs = self.startup_available_tabs();
        let current = tabs
            .iter()
            .position(|tab| *tab == self.startup_sub_tab)
            .unwrap_or(0);
        let len = tabs.len();
        let next = if delta < 0 {
            (current + len - 1) % len
        } else {
            (current + 1) % len
        };
        self.set_startup_sub_tab(tabs[next]);
    }

    /// Opens localized details for the highlighted autostart entry.
    pub(in crate::tui) fn open_startup_details(&mut self) {
        let visible = self.startup_entries_visible();
        let Some(entry) = visible.get(self.cursor()).copied() else {
            return;
        };
        let locale = self.locale();
        let mut lines = vec![
            format!("{}: {}", t(locale, "startup.colName"), entry.name),
            format!("ID: {}", entry.id),
            format!(
                "{}: {}",
                t(locale, "startup.colSource"),
                startup_source_label(locale, entry.source)
            ),
            format!(
                "{}: {}",
                t(locale, "startup.colState"),
                startup_state_label(locale, entry.state)
            ),
            format!(
                "{}: {}",
                t(locale, "startup.colTrigger"),
                startup_trigger_label(locale, entry.trigger)
            ),
            format!(
                "{}: {}",
                t(locale, "startup.colScope"),
                startup_scope_label(locale, entry.scope)
            ),
            format!(
                "{}: {}",
                t(locale, "startup.inspectorLocation"),
                entry.location
            ),
        ];
        if let Some(program) = entry.program.as_deref() {
            lines.push(format!("{}: {program}", t(locale, "startup.colProgram")));
        }
        if !entry.command.is_empty() {
            lines.push(format!(
                "{}: {}",
                t(locale, "inspector.command"),
                entry.command
            ));
        }
        if let Some(publisher) = entry.publisher.as_deref() {
            lines.push(format!("{}: {publisher}", t(locale, "inspector.publisher")));
        }
        if let Some(live) = entry.live.as_deref() {
            lines.push(format!("{}: {live}", t(locale, "startup.inspectorLive")));
        }
        if !entry.detail.is_empty() {
            lines.push(format!(
                "{}: {}",
                t(locale, "inspector.detail"),
                entry.detail
            ));
        }
        if let Some(report) = self.startup_report.as_ref()
            && !report.warnings.is_empty()
        {
            lines.push(String::new());
            lines.push(t(locale, "startup.warningsHeading").to_owned());
            lines.extend(report.warnings.iter().map(|warning| format!("- {warning}")));
        }
        self.detail = Some(DetailOverlay {
            title: format!(" {} ({}) ", entry.name, t(locale, "modal.scrollCloseHint")),
            lines,
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }
}

#[path = "startup_actions.rs"]
mod startup_actions;
