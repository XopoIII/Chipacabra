//! Per-path maintenance cleanup modal matching GUI expandable path cleanup.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use crate::tui::format;
use crate::tui::model::{
    CleanupSubTab, ConfirmState, MaintenancePathsModal, ModalButtonId, PendingAction, Section,
};

impl App {
    /// Opens the interactive Maintenance Paths modal for a path-based maintenance action,
    /// falling back to the read-only detail overlay for command-only actions.
    pub(super) fn open_maintenance_paths_or_details(&mut self) {
        if self.section != Section::Cleanup || self.cleanup_sub_tab != CleanupSubTab::Maintenance {
            return;
        }
        let Some(action) = self.actions_visible().get(self.cursor()).copied().cloned() else {
            return;
        };
        if action.command.is_none() && (!action.path_details.is_empty() || !action.paths.is_empty())
        {
            self.close_transient_modals();
            self.maintenance_paths_modal = Some(MaintenancePathsModal { action, cursor: 0 });
        } else {
            self.open_action_details();
        }
    }

    /// Number of path rows in `modal`.
    pub(in crate::tui) fn maintenance_modal_path_count(modal: &MaintenancePathsModal) -> usize {
        if modal.action.path_details.is_empty() {
            modal.action.paths.len()
        } else {
            modal.action.path_details.len()
        }
    }

    /// Returns `(path, size_bytes)` for `index` inside `modal`.
    pub(in crate::tui) fn maintenance_modal_path_at(
        modal: &MaintenancePathsModal,
        index: usize,
    ) -> Option<(&str, Option<u64>)> {
        if modal.action.path_details.is_empty() {
            modal.action.paths.get(index).map(|p| (p.as_str(), None))
        } else {
            modal
                .action
                .path_details
                .get(index)
                .map(|d| (d.path.as_str(), Some(d.size_bytes)))
        }
    }

    /// Handles keyboard input inside the Maintenance Paths modal.
    pub(super) fn on_maintenance_paths_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.maintenance_paths_modal.take() else {
            return;
        };
        let len = Self::maintenance_modal_path_count(&modal);
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return,
            KeyCode::Up | KeyCode::Char('k') => {
                modal.cursor = modal.cursor.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if len > 0 {
                    modal.cursor = (modal.cursor + 1).min(len - 1);
                }
            }
            KeyCode::PageUp => modal.cursor = modal.cursor.saturating_sub(8),
            KeyCode::PageDown if len > 0 => modal.cursor = (modal.cursor + 8).min(len - 1),
            KeyCode::Home => modal.cursor = 0,
            KeyCode::End | KeyCode::Char('G') if len > 0 => modal.cursor = len - 1,
            KeyCode::Char('e') => {
                if let Some((path, _)) = Self::maintenance_modal_path_at(&modal, modal.cursor) {
                    match format::reveal_path(path) {
                        Ok(()) => self.set_status(format!("revealed {path}")),
                        Err(error) => self.set_status(format!("cannot reveal path: {error}")),
                    }
                }
            }
            KeyCode::Enter | KeyCode::Char('u') => {
                if let Some((path, size)) = Self::maintenance_modal_path_at(&modal, modal.cursor) {
                    let path_owned = path.to_owned();
                    let size_note = size
                        .filter(|bytes| *bytes > 0)
                        .map_or_else(String::new, |bytes| {
                            format!(" ({})", chipacabra_core::storage::human_bytes(bytes))
                        });
                    self.confirm = Some(ConfirmState {
                        prompt: format!("Clean {path_owned}{size_note}?"),
                        action: PendingAction::MaintenancePath {
                            provider: modal.action.provider.clone(),
                            action_id: modal.action.id.clone(),
                            path: path_owned,
                        },
                    });
                }
            }
            KeyCode::Char('a') => {
                let provider = modal.action.provider.clone();
                let id = modal.action.id.clone();
                self.confirm = Some(ConfirmState {
                    prompt: format!("Run full maintenance action {id}?"),
                    action: PendingAction::Maintenance {
                        actions: vec![(provider, id)],
                    },
                });
            }
            _ => {}
        }
        self.maintenance_paths_modal = Some(modal);
    }

    /// Handles mouse row click inside the Maintenance Paths modal.
    pub(super) fn on_maintenance_paths_click_row(&mut self, index: usize) {
        if let Some(modal) = self.maintenance_paths_modal.as_mut() {
            let len = Self::maintenance_modal_path_count(modal);
            if index < len {
                modal.cursor = index;
            }
        }
    }

    /// Handles footer button clicks inside the Maintenance Paths modal.
    pub(super) fn on_maintenance_paths_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Confirm => self.on_maintenance_paths_key(KeyEvent::new(
                KeyCode::Enter,
                ratatui::crossterm::event::KeyModifiers::NONE,
            )),
            ModalButtonId::Secondary => self.on_maintenance_paths_key(KeyEvent::new(
                KeyCode::Char('a'),
                ratatui::crossterm::event::KeyModifiers::NONE,
            )),
            ModalButtonId::Extra => self.on_maintenance_paths_key(KeyEvent::new(
                KeyCode::Char('e'),
                ratatui::crossterm::event::KeyModifiers::NONE,
            )),
            ModalButtonId::Cancel => self.maintenance_paths_modal = None,
            ModalButtonId::Tertiary => {}
        }
    }
}
