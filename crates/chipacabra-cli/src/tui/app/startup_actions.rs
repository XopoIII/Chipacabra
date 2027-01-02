//! Autostart (Startup) section actions, delete modal and linked-app navigation.

use chipacabra_app::keys::unmanaged_key;
use chipacabra_core::autostart::{StartupAction, StartupActionResult, StartupEntry, StartupSource};
use chipacabra_core::model::{AppUpdate, InstalledApp};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::super::App;
use crate::tui::model::{ModalButtonId, Section, StartupDeleteModal};
use crate::tui::worker;

impl App {
    /// Currently highlighted autostart entry.
    pub(in crate::tui) fn startup_selected_entry(&self) -> Option<&StartupEntry> {
        let visible = self.startup_entries_visible();
        visible.get(self.cursor()).copied()
    }

    /// Delete modal state, when open.
    pub(in crate::tui) fn startup_delete_modal(&self) -> Option<&StartupDeleteModal> {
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

    /// Linked application display name and uninstallable target key, when known.
    pub(in crate::tui) fn startup_linked_app(
        &self,
        entry: &StartupEntry,
    ) -> Option<(String, Option<String>)> {
        let apps = self.startup_installed_apps();
        let linked = entry.linked_app(&apps)?;
        let uninstall_key = self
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
            })
            .or_else(|| {
                self.results
                    .updates
                    .iter()
                    .find(|u| !u.is_system() && u.app.entry_id == linked.entry_id)
                    .map(chipacabra_app::update_key)
            })
            .or_else(|| {
                self.results
                    .unmanaged
                    .iter()
                    .find(|app| {
                        app.entry_id == linked.entry_id
                            && chipacabra_core::uninstall::plan::can_uninstall(app)
                    })
                    .map(|app| unmanaged_key(app.entry_id.as_str()))
            });
        Some((linked.name.clone(), uninstall_key))
    }

    /// Toggles the live stop/start action for the highlighted entry.
    pub(in crate::tui) fn startup_primary_action(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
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
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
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
        self.provider_filters.clear();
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
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let Some(entry) = self.startup_selected_entry().cloned() else {
            return;
        };
        if !entry.can_delete {
            self.set_status("safe deletion is not supported for this entry");
            return;
        }
        let linked = self.startup_linked_app(&entry);
        let service_warning =
            matches!(entry.source, StartupSource::Service | StartupSource::Driver);
        self.startup_delete_modal = Some(StartupDeleteModal {
            entry_id: entry.id,
            name: entry.name,
            clean_related: true,
            linked_key: linked.as_ref().and_then(|(_, key)| key.clone()),
            linked_name: linked.map(|(name, _)| name),
            uninstall_app: false,
            service_warning,
        });
    }

    /// Handles keys while the autostart delete modal is open.
    pub(in crate::tui::app) fn on_startup_delete_modal_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.startup_delete_modal.take() else {
            return;
        };
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'n' | 'N') => return,
            KeyCode::Char('c') => modal.clean_related = !modal.clean_related,
            KeyCode::Char('u') if modal.linked_key.is_some() => {
                modal.uninstall_app = !modal.uninstall_app;
            }
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                self.execute_startup_delete(modal);
                return;
            }
            _ => {}
        }
        self.startup_delete_modal = Some(modal);
    }

    /// Handles checkbox clicks inside the Startup Delete modal.
    pub(in crate::tui::app) fn on_startup_delete_check(&mut self, index: usize) {
        let Some(modal) = self.startup_delete_modal.as_mut() else {
            return;
        };
        match index {
            0 => modal.clean_related = !modal.clean_related,
            1 if modal.linked_key.is_some() => modal.uninstall_app = !modal.uninstall_app,
            _ => {}
        }
    }

    /// Handles footer button clicks inside the Startup Delete modal.
    pub(in crate::tui::app) fn on_startup_delete_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Confirm => {
                if let Some(modal) = self.startup_delete_modal.take() {
                    self.execute_startup_delete(modal);
                }
            }
            ModalButtonId::Cancel => self.startup_delete_modal = None,
            _ => {}
        }
    }

    fn execute_startup_delete(&mut self, modal: StartupDeleteModal) {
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
    pub(in crate::tui::app) fn apply_startup_action_result(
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
                let detailed = self
                    .startup_report
                    .as_ref()
                    .is_some_and(|report| report.detailed);
                self.start_autostart_scan(detailed);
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
