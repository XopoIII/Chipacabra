//! Autostart (Startup) section state, lazy loading and details.

use std::fmt::Write as _;

use chipacabra_core::autostart::{StartupEntry, StartupReport, StartupScope};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use crate::tui::model::{DetailOverlay, Section};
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

    /// Autostart entries matching the current advanced toggle and search filter.
    pub(in crate::tui) fn startup_entries_visible(&self) -> Vec<&StartupEntry> {
        let Some(report) = self.startup_report.as_ref() else {
            return Vec::new();
        };
        let needle = self.filter.text.to_lowercase();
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
                        entry.state.key(),
                        entry.trigger.key(),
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

    /// Opens details for the highlighted autostart entry.
    pub(in crate::tui) fn open_startup_details(&mut self) {
        let visible = self.startup_entries_visible();
        let Some(entry) = visible.get(self.cursor()).copied() else {
            return;
        };
        let mut lines = vec![
            format!("name:     {}", entry.name),
            format!("id:       {}", entry.id),
            format!("source:   {}", entry.source.key()),
            format!("state:    {}", entry.state.key()),
            format!("trigger:  {}", entry.trigger.key()),
            format!(
                "scope:    {}",
                match entry.scope {
                    StartupScope::User => "user",
                    StartupScope::Machine => "machine",
                }
            ),
            format!("location: {}", entry.location),
        ];
        if let Some(program) = entry.program.as_deref() {
            lines.push(format!("program:  {program}"));
        }
        if !entry.command.is_empty() {
            lines.push(format!("command:  {}", entry.command));
        }
        if let Some(publisher) = entry.publisher.as_deref() {
            lines.push(format!("publisher:{publisher}"));
        }
        if let Some(live) = entry.live.as_deref() {
            lines.push(format!("live:     {live}"));
        }
        if !entry.detail.is_empty() {
            lines.push(format!("detail:   {}", entry.detail));
        }
        let mut flags = Vec::new();
        if entry.advanced {
            flags.push("advanced");
        }
        if entry.system {
            flags.push("system");
        }
        if entry.hidden {
            flags.push("hidden");
        }
        if entry.orphaned {
            flags.push("orphaned");
        }
        if !flags.is_empty() {
            lines.push(format!("flags:    {}", flags.join(", ")));
        }
        if let Some(report) = self.startup_report.as_ref()
            && !report.warnings.is_empty()
        {
            lines.push(String::new());
            lines.push("Scan warnings:".to_owned());
            lines.extend(report.warnings.iter().map(|warning| format!("- {warning}")));
        }
        self.detail = Some(DetailOverlay {
            title: format!(" {} (j/k scroll, Esc close) ", entry.name),
            lines,
            scroll: 0,
        });
    }
}

use chipacabra_core::autostart::{StartupAction, StartupActionResult};
use chipacabra_core::model::{AppUpdate, InstalledApp};

impl App {
    /// Currently highlighted autostart entry.
    pub(in crate::tui) fn startup_selected_entry(&self) -> Option<&StartupEntry> {
        let visible = self.startup_entries_visible();
        visible.get(self.cursor()).copied()
    }

    /// Delete modal state, when open.
    pub(in crate::tui) fn startup_delete_modal(
        &self,
    ) -> Option<&crate::tui::model::StartupDeleteModal> {
        self.startup_delete_modal.as_ref()
    }

    /// Whether an autostart action is running.
    pub(in crate::tui) fn startup_action_busy(&self) -> bool {
        self.startup_action_busy
    }

    /// Collects installed apps from the current check results.
    fn startup_installed_apps(&self) -> Vec<InstalledApp> {
        self.results
            .up_to_date
            .iter()
            .map(|item| item.app.clone())
            .chain(self.results.unmanaged.iter().cloned())
            .chain(self.results.updates.iter().map(|update| update.app.clone()))
            .collect()
    }

    /// Linked application display name and managed uninstall key, when known.
    pub(in crate::tui) fn startup_linked_app(
        &self,
        entry: &StartupEntry,
    ) -> Option<(String, Option<String>)> {
        let apps = self.startup_installed_apps();
        let linked = entry.linked_app(&apps)?;
        let managed_key = self
            .results
            .up_to_date
            .iter()
            .find(|item| item.app.entry_id == linked.entry_id)
            .map(|item| {
                chipacabra_app::up_to_date_key(
                    &item.provider,
                    item.source.as_deref(),
                    item.app.entry_id.as_str(),
                )
            });
        Some((linked.name.clone(), managed_key))
    }

    /// Toggles the live stop/start action for the highlighted entry.
    pub(in crate::tui) fn startup_primary_action(&mut self) {
        let Some(entry) = self.startup_selected_entry().cloned() else {
            return;
        };
        if entry.running == Some(true) {
            if !entry.can_stop {
                self.set_status("this entry cannot be stopped");
                return;
            }
            self.run_startup_action(entry.id, StartupAction::Stop, false, None);
        } else {
            if !entry.can_start {
                self.set_status("this entry cannot be started");
                return;
            }
            self.run_startup_action(entry.id, StartupAction::Start, false, None);
        }
    }

    /// Toggles the native enable/disable switch for the highlighted entry.
    pub(in crate::tui) fn startup_secondary_action(&mut self) {
        let Some(entry) = self.startup_selected_entry().cloned() else {
            return;
        };
        if !entry.can_toggle {
            self.set_status("this entry has no native enable/disable switch");
            return;
        }
        let action = if entry.state == chipacabra_core::autostart::StartupState::Disabled {
            StartupAction::Enable
        } else {
            StartupAction::Disable
        };
        self.run_startup_action(entry.id, action, false, None);
    }

    /// Opens the linked application in the Apps section.
    pub(in crate::tui) fn startup_tertiary_action(&mut self) {
        let Some(entry) = self.startup_selected_entry().cloned() else {
            return;
        };
        let Some((name, _)) = self.startup_linked_app(&entry) else {
            self.set_status("no linked installed application found");
            return;
        };
        self.section = Section::Apps;
        self.apps_sub_tab = crate::tui::model::AppsSubTab::All;
        self.provider_filter = None;
        self.filter.text = name;
        self.filter.editing = false;
        self.inspector.scroll = 0;
        self.clamp_cursor();
        self.set_status(format!(
            "showing {} in Apps; press x to uninstall",
            self.filter.text
        ));
    }

    /// Opens the delete modal with checkboxes for the highlighted entry.
    pub(in crate::tui) fn open_startup_delete_modal(&mut self) {
        let Some(entry) = self.startup_selected_entry().cloned() else {
            return;
        };
        if !entry.can_delete {
            self.set_status("safe deletion is not supported for this entry");
            return;
        }
        let linked = self.startup_linked_app(&entry);
        self.startup_delete_modal = Some(crate::tui::model::StartupDeleteModal {
            entry_id: entry.id,
            name: entry.name,
            clean_related: true,
            linked_key: linked.as_ref().and_then(|(_, key)| key.clone()),
            linked_name: linked.map(|(name, _)| name),
            uninstall_app: false,
        });
    }

    /// Handles keys while the autostart delete modal is open.
    pub(super) fn on_startup_delete_modal_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.startup_delete_modal.take() else {
            return;
        };
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return,
            KeyCode::Char('c') => modal.clean_related = !modal.clean_related,
            KeyCode::Char('u') if modal.linked_name.is_some() => {
                modal.uninstall_app = !modal.uninstall_app;
            }
            KeyCode::Enter | KeyCode::Char('y') => {
                let pending = if modal.uninstall_app {
                    modal
                        .linked_key
                        .as_deref()
                        .and_then(|key| self.results.find_target(key))
                } else {
                    None
                };
                self.run_startup_action(
                    modal.entry_id,
                    StartupAction::Delete,
                    modal.clean_related,
                    pending,
                );
                return;
            }
            _ => {}
        }
        self.startup_delete_modal = Some(modal);
    }

    /// Starts one autostart action on a background thread.
    fn run_startup_action(
        &mut self,
        id: String,
        action: StartupAction,
        clean_related: bool,
        pending_uninstall: Option<AppUpdate>,
    ) {
        if self.startup_action_busy {
            self.set_status("wait for the current operation to finish");
            return;
        }
        self.startup_action_busy = true;
        self.pending_startup_uninstall = pending_uninstall;
        self.status = format!("running autostart action ({})...", action.key());
        if self.workers_enabled() {
            worker::spawn_startup_action(id, action, clean_related, self.tx.clone());
        } else {
            let result = chipacabra_core::autostart::perform_action(
                &id,
                action,
                &chipacabra_core::autostart::StartupDeleteOptions { clean_related },
            );
            self.apply_startup_action_result(action, result);
        }
    }

    /// Applies a finished autostart action result.
    pub(super) fn apply_startup_action_result(
        &mut self,
        action: StartupAction,
        result: Result<StartupActionResult, String>,
    ) {
        self.startup_action_busy = false;
        match result {
            Ok(outcome) => {
                self.push_log(format!("autostart {}: {}", outcome.action, outcome.name));
                for note in &outcome.notes {
                    self.push_log(format!("  {note}"));
                }
                for warning in &outcome.warnings {
                    self.push_log(format!("  warning: {warning}"));
                }
                self.quarantine = chipacabra_app::cleanup::quarantine_list();
                self.set_status(format!("{} {}", outcome.action, outcome.name));
                self.start_autostart_scan(false);
                if action == StartupAction::Delete
                    && let Some(update) = self.pending_startup_uninstall.take()
                {
                    self.section = Section::Apps;
                    self.apps_sub_tab = crate::tui::model::AppsSubTab::All;
                    self.phase = crate::tui::model::Phase::Planning;
                    self.set_status(format!(
                        "preparing uninstall preview for {}...",
                        update.app.name
                    ));
                    if self.workers_enabled() {
                        worker::spawn_plan_uninstall(vec![update], self.tx.clone());
                    }
                }
            }
            Err(error) => {
                self.pending_startup_uninstall = None;
                self.errors.push(error.clone());
                self.set_status(format!("autostart action failed: {error}"));
            }
        }
    }
}
