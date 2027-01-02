//! Confirmation flows, blocker retry and quarantine undo picker.

use chipacabra_app::OperationContext;
use chipacabra_app::cleanup::LeftoverChoice;
use chipacabra_core::leftovers::LeftoverRisk;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::rows::UpdateRow;
use super::{App, action_key, row_update};
use crate::tui::model::{
    ConfirmState, ModalButtonId, PendingAction, Phase, QuarantineModal, Section,
};
use crate::tui::worker;

impl App {
    /// Opens the uninstall preview modal for selected/current applications (or WSL distro).
    pub(super) fn start_uninstall_flow(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let keys = match self.section {
            Section::Updates => {
                let keys = self.updates_uninstall_keys();
                if keys.is_empty() {
                    return;
                }
                keys
            }
            Section::Apps => {
                let rows = self.apps_visible();
                let mut keys: Vec<String> = rows
                    .iter()
                    .filter_map(|row| row.key.as_deref())
                    .filter(|key| self.selected_apps.contains(*key))
                    .map(str::to_owned)
                    .collect();
                if keys.is_empty() {
                    let Some(row) = rows.get(self.cursor()) else {
                        return;
                    };
                    let Some(key) = &row.key else {
                        self.set_status(
                            "this application cannot be uninstalled here; press Enter to find a source",
                        );
                        return;
                    };
                    keys.push(key.clone());
                }
                keys
            }
            Section::System | Section::Startup | Section::Cleanup | Section::Activity => return,
        };
        self.request_uninstall_preview(keys);
    }

    /// Resolves uninstall target keys for the Updates section (checked rows, WSL distro, or focused row).
    fn updates_uninstall_keys(&mut self) -> Vec<String> {
        let selected = self.selected_updates();
        if !selected.is_empty() {
            return selected.iter().map(chipacabra_app::update_key).collect();
        }
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            return Vec::new();
        };
        if let UpdateRow::WslDistroHeader { distro, .. } = &row {
            return self
                .wsl_distro_updates(distro)
                .iter()
                .map(chipacabra_app::update_key)
                .collect();
        }
        let Some(update) = row_update(&self.results, &row) else {
            self.set_status("select an application row to uninstall");
            return Vec::new();
        };
        vec![chipacabra_app::update_key(update)]
    }

    /// Builds a leftover cleanup confirmation.
    pub(super) fn confirm_clean(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let mut ids: Vec<String> = self.leftover_selected.iter().cloned().collect();
        if ids.is_empty()
            && let Some(item) = self.leftovers_visible().get(self.cursor())
        {
            ids.push(item.id.clone());
        }
        let items: Vec<LeftoverChoice> = self
            .results
            .leftovers
            .iter()
            .filter(|item| ids.contains(&item.id))
            .map(|item| LeftoverChoice {
                id: item.id.clone(),
                name: item.name.clone(),
                allow_risky: item.risk == LeftoverRisk::Risky,
            })
            .collect();
        if items.is_empty() {
            self.set_status("nothing selected to clean");
            return;
        }
        let risky = self
            .results
            .leftovers
            .iter()
            .filter(|item| ids.contains(&item.id) && item.risk == LeftoverRisk::Risky)
            .count();
        let bytes: u64 = self
            .results
            .leftovers
            .iter()
            .filter(|item| ids.contains(&item.id))
            .map(|item| item.size_bytes)
            .sum();
        let size_note = if bytes > 0 {
            format!(" ({})", chipacabra_core::storage::human_bytes(bytes))
        } else {
            String::new()
        };
        let risky_note = if risky > 0 {
            format!(" · {risky} risky")
        } else {
            String::new()
        };
        self.confirm = Some(ConfirmState {
            prompt: format!("Clean {} leftover(s){size_note}{risky_note}?", items.len()),
            action: PendingAction::Clean { items },
        });
    }

    /// Builds a maintenance confirmation.
    pub(super) fn confirm_maintenance(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let visible = self.actions_visible();
        let mut keys: Vec<String> = self.action_selected.iter().cloned().collect();
        if keys.is_empty()
            && let Some(action) = visible.get(self.cursor())
        {
            keys.push(action_key(action));
        }
        let actions: Vec<(String, String)> = self
            .maintenance_actions
            .iter()
            .filter(|action| keys.contains(&action_key(action)))
            .map(|action| (action.provider.clone(), action.id.clone()))
            .collect();
        if actions.is_empty() {
            self.set_status("nothing selected to clean");
            return;
        }
        self.confirm = Some(ConfirmState {
            prompt: format!("Run {} maintenance action(s)?", actions.len()),
            action: PendingAction::Maintenance { actions },
        });
    }

    /// Opens the Quarantine / Undo picker modal.
    pub(super) fn open_quarantine_modal(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        self.close_transient_modals();
        self.quarantine = chipacabra_app::cleanup::quarantine_list();
        let mut entries = self.quarantine.clone();
        entries.reverse();
        self.quarantine_modal = Some(QuarantineModal { entries, cursor: 0 });
    }

    /// Handles keys while the Quarantine / Undo modal is open.
    pub(super) fn on_quarantine_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.quarantine_modal.take() else {
            return;
        };
        let len = modal.entries.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'z') => return,
            KeyCode::Up | KeyCode::Char('k') => {
                modal.cursor = modal.cursor.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if len > 0 => {
                modal.cursor = (modal.cursor + 1).min(len - 1);
            }
            KeyCode::PageUp => modal.cursor = modal.cursor.saturating_sub(8),
            KeyCode::PageDown if len > 0 => modal.cursor = (modal.cursor + 8).min(len - 1),
            KeyCode::Home => modal.cursor = 0,
            KeyCode::End | KeyCode::Char('G') if len > 0 => modal.cursor = len - 1,
            KeyCode::Enter => {
                if let Some(entry) = modal.entries.get(modal.cursor) {
                    self.start_quarantine_restore(entry.id.clone(), entry.label.clone());
                    return;
                }
            }
            _ => {}
        }
        self.quarantine_modal = Some(modal);
    }

    /// Handles clicking a row inside Quarantine modal.
    pub(super) fn on_quarantine_click_row(&mut self, index: usize) {
        if let Some(modal) = self.quarantine_modal.as_mut()
            && index < modal.entries.len()
        {
            modal.cursor = index;
        }
    }

    /// Handles clicking a footer button inside Quarantine modal.
    pub(super) fn on_quarantine_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Confirm => {
                if let Some(modal) = self.quarantine_modal.take()
                    && let Some(entry) = modal.entries.get(modal.cursor)
                {
                    self.start_quarantine_restore(entry.id.clone(), entry.label.clone());
                }
            }
            ModalButtonId::Cancel => self.quarantine_modal = None,
            _ => {}
        }
    }

    fn start_quarantine_restore(&mut self, id: String, label: String) {
        let context = OperationContext::new();
        self.begin_operation(
            context.clone(),
            Phase::Cleaning,
            format!("restoring {label}..."),
        );
        if self.workers_enabled() {
            worker::spawn_undo(Some(id), context, self.tx.clone());
        }
    }

    /// Closes blocking processes and retries selected updates.
    pub(super) fn close_blockers_and_retry(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let blockers = std::mem::take(&mut self.blockers);
        match chipacabra_app::updates::close_blockers(&blockers) {
            Ok(()) => self.start_install(),
            Err(error) => {
                self.blockers = blockers;
                self.set_status(format!("cannot close blockers: {error}"));
            }
        }
    }

    /// Confirmation-modal key bindings.
    pub(super) fn on_confirm_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => {
                if let Some(confirm) = self.confirm.take() {
                    self.execute_confirmed(confirm.action);
                }
            }
            KeyCode::Char('n' | 'N' | 'q') | KeyCode::Esc => {
                self.confirm = None;
                self.set_status("cancelled");
            }
            _ => {}
        }
    }

    /// Handles footer button clicks inside Confirm modal.
    pub(super) fn on_confirm_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Confirm => {
                if let Some(confirm) = self.confirm.take() {
                    self.execute_confirmed(confirm.action);
                }
            }
            ModalButtonId::Cancel => {
                self.confirm = None;
                self.set_status("cancelled");
            }
            _ => {}
        }
    }

    /// Executes a confirmed destructive action.
    #[expect(
        clippy::too_many_lines,
        reason = "flat dispatcher over all confirmed PendingAction variants"
    )]
    fn execute_confirmed(&mut self, action: PendingAction) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        match action {
            PendingAction::Aur {
                updates,
                regular,
                all,
                helper,
            } => {
                self.execute_aur_confirmed(updates, regular, all, helper);
            }
            PendingAction::Clean { items } => {
                if let Err(error) =
                    crate::tui::authorize_leftovers(&items, self.prefs.mouse_enabled)
                {
                    self.set_status(&error);
                    return;
                }
                self.mark_terminal_clear();
                let context = OperationContext::new();
                self.begin_operation(
                    context.clone(),
                    Phase::Cleaning,
                    "cleaning leftovers...".to_owned(),
                );
                if self.workers_enabled() {
                    worker::spawn_cleanup(items, context, self.tx.clone());
                }
            }
            PendingAction::Maintenance { actions } => {
                if let Err(error) =
                    crate::tui::authorize_maintenance(&actions, self.prefs.mouse_enabled)
                {
                    self.set_status(&error);
                    return;
                }
                self.mark_terminal_clear();
                self.maintenance_paths_modal = None;
                let count = actions.len();
                let context = OperationContext::new();
                self.begin_operation(
                    context.clone(),
                    Phase::Maintaining,
                    format!("running {count} maintenance action(s)..."),
                );
                if self.workers_enabled() {
                    worker::spawn_maintenance(actions, context, self.tx.clone());
                }
            }
            PendingAction::MaintenancePath {
                provider,
                action_id,
                path,
            } => {
                let actions = [(provider.clone(), action_id.clone())];
                if let Err(error) =
                    crate::tui::authorize_maintenance(&actions, self.prefs.mouse_enabled)
                {
                    self.set_status(&error);
                    return;
                }
                self.mark_terminal_clear();
                self.maintenance_paths_modal = None;
                let context = OperationContext::new();
                self.begin_operation(
                    context.clone(),
                    Phase::Maintaining,
                    format!("cleaning {path}..."),
                );
                if self.workers_enabled() {
                    worker::spawn_maintenance_path(
                        provider,
                        action_id,
                        path,
                        context,
                        self.tx.clone(),
                    );
                }
            }
            PendingAction::DoctorFix => {
                let context = OperationContext::new();
                self.begin_operation(
                    context.clone(),
                    Phase::Fixing,
                    "applying doctor fixes...".to_owned(),
                );
                if self.workers_enabled() {
                    worker::spawn_doctor_fix(self.profile_path.clone(), context, self.tx.clone());
                }
            }
            PendingAction::DeleteGist => {
                if let Some(modal) = self.settings_modal.as_mut() {
                    modal.busy = true;
                    modal.message = Some("deleting Gist on GitHub...".to_owned());
                }
                if self.workers_enabled() {
                    worker::spawn_sync_remove(self.profile_path.clone(), true, self.tx.clone());
                }
            }
            PendingAction::RemoveSource { name, provider } => {
                self.set_status(format!("removing {provider} source rule for {name}..."));
                let sync = self.gist_push == super::learn::GistPush::Enabled;
                if self.workers_enabled() {
                    worker::spawn_remove_source(
                        self.profile_path.clone(),
                        name,
                        provider,
                        sync,
                        self.tx.clone(),
                    );
                } else {
                    let result = chipacabra_app::updates::remove_source(
                        &self.profile_path,
                        &name,
                        &provider,
                        sync,
                    )
                    .map_err(|error| error.to_string());
                    self.apply_source_rule_removed(name, provider, result);
                }
            }
        }
    }
}
