//! TUI self-update modal state, worker events and key handling.

use std::time::Instant;

use chipacabra_app::self_update::{
    FullInstallOutcome, FullUpdatePlan, UpdateComponent, UpdateStage, UpdateStepEvent,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use crate::tui::worker;

/// Persistent self-update state owned by [`App`].
#[derive(Debug, Default)]
pub(super) struct SelfUpdateState {
    /// Active self-update modal, when open.
    pub(super) modal: Option<SelfUpdateModal>,
    /// Cached full update plan found by the last successful check.
    pub(super) available: Option<FullUpdatePlan>,
    /// Timestamp of the once-per-session automatic startup check.
    pub(super) auto_checked_at: Option<Instant>,
    /// Whether the TUI should re-exec the new binary after exiting cleanly.
    pub(super) restart_after_quit: bool,
}

/// State of the modal that checks and installs full Chipacabra updates.
#[derive(Debug, Clone)]
pub(in crate::tui) enum SelfUpdateModal {
    /// A release manifest check is running.
    Checking,
    /// A newer release is available and ready to install.
    Available {
        /// Verified full update plan covering `cpc` and any installed GUI.
        plan: Box<FullUpdatePlan>,
    },
    /// The running version (and any installed GUI) is already current.
    UpToDate,
    /// One component step is downloading or installing.
    Updating(UpdateStepEvent),
    /// The update finished without needing a CLI restart (for example GUI-only).
    Installed {
        /// Completed update outcome.
        outcome: FullInstallOutcome,
    },
    /// Check or install failed with a user-facing message.
    Error(String),
}

impl SelfUpdateModal {
    /// Whether a download or installation is currently running.
    pub(in crate::tui) fn is_busy(&self) -> bool {
        matches!(self, Self::Updating(_))
    }
}

impl App {
    /// Current self-update modal state, when open.
    pub(in crate::tui) fn self_update_modal(&self) -> Option<&SelfUpdateModal> {
        self.self_update.modal.as_ref()
    }

    /// Cached self-update plan found by the last successful check.
    pub(in crate::tui) fn available_self_update(&self) -> Option<&FullUpdatePlan> {
        self.self_update.available.as_ref()
    }

    /// Whether the TUI should restart into the newly installed `cpc` binary.
    pub(in crate::tui) fn should_restart(&self) -> bool {
        self.self_update.restart_after_quit
    }

    /// Whether the self-update modal is downloading or installing.
    pub(in crate::tui) fn self_update_modal_is_busy(&self) -> bool {
        self.self_update
            .modal
            .as_ref()
            .is_some_and(SelfUpdateModal::is_busy)
    }

    /// Spawns the startup self-update check once, without blocking the UI.
    pub(in crate::tui) fn ensure_self_update_auto_check(&mut self) {
        if self.self_update.auto_checked_at.is_some() {
            return;
        }
        self.self_update.auto_checked_at = Some(Instant::now());
        if self.workers_enabled() {
            worker::spawn_self_update_check(self.tx.clone());
        }
    }

    /// Opens the self-update modal, reusing a cached plan or checking again.
    pub(in crate::tui) fn open_self_update_modal(&mut self) {
        self.settings_modal = None;
        self.doctor_modal = None;
        self.quarantine_modal = None;
        self.detail = None;
        if let Some(plan) = self.self_update.available.clone() {
            self.self_update.modal = Some(SelfUpdateModal::Available {
                plan: Box::new(plan),
            });
        } else {
            self.start_self_update_check();
        }
    }

    /// Closes the self-update modal when no installation is in progress.
    pub(super) fn close_self_update_modal(&mut self) {
        if !self.self_update_modal_is_busy() {
            self.self_update.modal = None;
        }
    }

    /// Triggers the primary modal button (install available update or retry).
    pub(super) fn trigger_self_update_primary(&mut self) {
        let Some(modal) = self.self_update.modal.clone() else {
            return;
        };
        match modal {
            SelfUpdateModal::Available { plan } => self.start_self_update_install(*plan),
            SelfUpdateModal::UpToDate | SelfUpdateModal::Error(_) => {
                if let Some(plan) = self.self_update.available.clone() {
                    self.start_self_update_install(plan);
                } else {
                    self.start_self_update_check();
                }
            }
            SelfUpdateModal::Checking
            | SelfUpdateModal::Updating(_)
            | SelfUpdateModal::Installed { .. } => {}
        }
    }

    /// Starts a background release manifest check for the self-update modal.
    fn start_self_update_check(&mut self) {
        self.self_update.modal = Some(SelfUpdateModal::Checking);
        if self.workers_enabled() {
            worker::spawn_self_update_check(self.tx.clone());
        }
    }

    /// Starts downloading and installing all components in `plan`.
    fn start_self_update_install(&mut self, plan: FullUpdatePlan) {
        if self.workers_enabled()
            && plan.needs_linux_sudo()
            && let Err(error) = crate::tui::authorize_privileged()
        {
            self.self_update.modal = Some(SelfUpdateModal::Error(error));
            return;
        }
        let first_component = if plan.gui.is_some() {
            UpdateComponent::Gui
        } else {
            UpdateComponent::Cli
        };
        let first_total = if let Some(gui) = &plan.gui {
            gui.update.asset.size
        } else {
            plan.cli.as_ref().and_then(|cli| cli.asset.size)
        };
        let initial = UpdateStepEvent {
            component: first_component,
            stage: UpdateStage::Downloading {
                downloaded: 0,
                total: first_total,
            },
            step: 1,
            total_steps: plan.total_steps().max(1),
            version: plan.version.clone(),
        };
        self.self_update.modal = Some(SelfUpdateModal::Updating(initial));
        if self.workers_enabled() {
            worker::spawn_self_update_install(plan, self.tx.clone());
        }
    }

    /// Key handling while the self-update modal is open.
    pub(super) fn on_self_update_key(&mut self, key: KeyEvent) {
        let Some(modal) = self.self_update.modal.clone() else {
            return;
        };
        if modal.is_busy() {
            return;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.self_update.modal = None,
            KeyCode::Char('r') => self.start_self_update_check(),
            KeyCode::Enter | KeyCode::Char('i') => self.trigger_self_update_primary(),
            _ => {}
        }
    }

    /// Applies a completed background self-update check.
    pub(super) fn on_self_update_checked(
        &mut self,
        result: Result<Option<FullUpdatePlan>, String>,
    ) {
        match result {
            Ok(Some(plan)) => {
                self.self_update.available = Some(plan.clone());
                if let Some(modal) = self.self_update.modal.as_mut()
                    && !modal.is_busy()
                {
                    *modal = SelfUpdateModal::Available {
                        plan: Box::new(plan),
                    };
                }
            }
            Ok(None) => {
                self.self_update.available = None;
                if let Some(modal) = self.self_update.modal.as_mut()
                    && !modal.is_busy()
                {
                    *modal = SelfUpdateModal::UpToDate;
                }
            }
            Err(error) => {
                if let Some(modal) = self.self_update.modal.as_mut()
                    && !modal.is_busy()
                {
                    *modal = SelfUpdateModal::Error(error);
                } else {
                    self.push_log(format!("self-update check failed: {error}"));
                }
            }
        }
    }

    /// Applies one self-update step progress event.
    pub(super) fn on_self_update_progress(&mut self, event: UpdateStepEvent) {
        if self.self_update.modal.is_some() {
            self.self_update.modal = Some(SelfUpdateModal::Updating(event));
        }
    }

    /// Applies the result of a background self-update installation.
    pub(super) fn on_self_update_installed(&mut self, result: Result<FullInstallOutcome, String>) {
        match result {
            Ok(outcome) => {
                self.self_update.available = None;
                let message = if outcome.cli_updated {
                    format!("installed Chipacabra v{}; restarting...", outcome.version)
                } else {
                    format!("installed Chipacabra GUI v{}", outcome.version)
                };
                self.push_log(message.clone());
                self.set_status(message);
                if outcome.cli_updated {
                    self.self_update.restart_after_quit = true;
                    self.quit = true;
                } else if self.self_update.modal.is_some() {
                    self.self_update.modal = Some(SelfUpdateModal::Installed { outcome });
                }
            }
            Err(error) => {
                if self.self_update.modal.is_some() {
                    self.self_update.modal = Some(SelfUpdateModal::Error(error));
                } else {
                    self.push_log(format!("self-update install failed: {error}"));
                }
            }
        }
    }
}
