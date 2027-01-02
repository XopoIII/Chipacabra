//! Environment diagnostics (Doctor) modal state and key/mouse handling.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::App;
use crate::tui::model::{ConfirmState, DoctorModal, ModalButtonId, PendingAction};
use crate::tui::worker;

/// Aggregate health of environment diagnostics for the Rail status dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum DoctorHealth {
    /// No checks loaded yet.
    Unknown,
    /// All checks passed.
    Ok,
    /// At least one warning, no failures.
    Warn,
    /// At least one failing check.
    Fail,
}

impl App {
    /// Aggregate health computed from loaded doctor checks.
    pub(in crate::tui) fn doctor_health(&self) -> DoctorHealth {
        if self.doctor_checks.is_empty() {
            return DoctorHealth::Unknown;
        }
        if self.doctor_checks.iter().any(|c| c.status == "fail") {
            DoctorHealth::Fail
        } else if self.doctor_checks.iter().any(|c| c.status == "warn") {
            DoctorHealth::Warn
        } else {
            DoctorHealth::Ok
        }
    }

    /// Opens the Doctor modal and refreshes checks if not loaded yet.
    pub(super) fn open_doctor(&mut self) {
        self.close_transient_modals();
        self.doctor_modal = Some(DoctorModal {
            cursor: 0,
            scroll: 0,
            last_report: None,
        });
        if self.doctor_checks.is_empty() && self.workers_enabled() {
            worker::spawn_doctor(self.profile_path.clone(), self.tx.clone());
        }
    }

    /// Handles keys while the Doctor modal is open.
    pub(super) fn on_doctor_modal_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.doctor_modal.take() else {
            return;
        };
        let len = self.doctor_checks.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'd') => {
                return;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if modal.scroll > 0 && modal.cursor + 1 >= len {
                    modal.scroll = modal.scroll.saturating_sub(1);
                } else {
                    modal.cursor = modal.cursor.saturating_sub(1);
                    modal.scroll = modal.scroll.min(modal.cursor as u16);
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if len > 0 && modal.cursor + 1 < len {
                    modal.cursor += 1;
                } else {
                    modal.scroll = modal.scroll.saturating_add(1).min(self.doctor_max_scroll);
                }
            }
            KeyCode::PageUp => {
                modal.cursor = modal.cursor.saturating_sub(8);
                modal.scroll = modal.scroll.saturating_sub(8);
            }
            KeyCode::PageDown => {
                if len > 0 && modal.cursor + 1 < len {
                    modal.cursor = (modal.cursor + 8).min(len - 1);
                } else {
                    modal.scroll = modal.scroll.saturating_add(8).min(self.doctor_max_scroll);
                }
            }
            KeyCode::Home => {
                modal.cursor = 0;
                modal.scroll = 0;
            }
            KeyCode::End | KeyCode::Char('G') => {
                if len > 0 {
                    modal.cursor = len - 1;
                }
                modal.scroll = self.doctor_max_scroll;
            }
            KeyCode::Char('r') => {
                if self.workers_enabled() {
                    worker::spawn_doctor(self.profile_path.clone(), self.tx.clone());
                    self.set_status("rechecking environment diagnostics...");
                }
            }
            KeyCode::Char('f') => {
                if self.mutating_busy() {
                    self.set_status("wait for the current operation to finish");
                } else {
                    self.confirm = Some(ConfirmState {
                        prompt: "Apply safe automatic fixes for failing checks?".to_owned(),
                        action: PendingAction::DoctorFix,
                    });
                }
            }
            _ => {}
        }
        self.doctor_modal = Some(modal);
    }

    /// Handles mouse row click inside the Doctor modal.
    pub(super) fn on_doctor_click_row(&mut self, index: usize) {
        if let Some(modal) = self.doctor_modal.as_mut()
            && index < self.doctor_checks.len()
        {
            modal.cursor = index;
        }
    }

    /// Handles footer button clicks inside the Doctor modal.
    pub(super) fn on_doctor_button(&mut self, button: ModalButtonId) {
        let key = match button {
            ModalButtonId::Confirm => KeyCode::Char('f'),
            ModalButtonId::Secondary => KeyCode::Char('r'),
            ModalButtonId::Cancel => KeyCode::Esc,
            _ => return,
        };
        self.on_doctor_modal_key(KeyEvent::new(key, KeyModifiers::NONE));
    }
}
