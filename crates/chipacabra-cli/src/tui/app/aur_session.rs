//! Interactive AUR session flow for the TUI.
//!
//! Selection is split into regular updates (run first in a background worker)
//! and one batched AUR helper session (run in the real terminal after the TUI
//! gracefully suspends itself).

use chipacabra_app::aur as aur_app;
use chipacabra_app::aur::AurSessionSummary;
use chipacabra_core::aur::{AurHelper, AurOutcomeKind, AurSession};
use chipacabra_core::model::AppUpdate;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::App;
use crate::tui::model::{
    AurHandoff, AurHelperPicker, ConfirmState, ModalButtonId, PendingAction, Phase,
};
use crate::tui::worker;

impl App {
    /// Whether any offered update comes from the AUR.
    pub(in crate::tui) fn has_aur_updates(&self) -> bool {
        self.results
            .updates
            .iter()
            .any(|update| update.provider == chipacabra_core::aur::PROVIDER_ID)
    }

    /// Helper chooser state, when several helpers are installed.
    pub(in crate::tui) fn aur_picker(&self) -> Option<&AurHelperPicker> {
        self.aur.picker.as_ref()
    }

    /// Takes the pending terminal hand-off, if any.
    pub(in crate::tui) fn take_aur_handoff(&mut self) -> Option<AurHandoff> {
        self.aur.handoff.take()
    }

    /// Starts an install flow for the given updates, routing AUR rows through
    /// the helper confirmation and regular rows through the background worker.
    pub(super) fn dispatch_install(&mut self, updates: Vec<AppUpdate>) {
        let (aur, regular) = aur_app::split_updates(&updates);
        if aur.is_empty() {
            self.run_install_batch(regular);
            return;
        }
        self.prepare_aur_action(aur, regular, false, None);
    }

    /// Starts the explicit "update all AUR" action for the System section.
    pub(super) fn start_aur_all(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let updates: Vec<AppUpdate> = self
            .results
            .updates
            .iter()
            .filter(|update| update.provider == chipacabra_core::aur::PROVIDER_ID)
            .filter(|update| !update.is_pending_reboot())
            .cloned()
            .collect();
        if updates.is_empty() {
            self.set_status("no outdated AUR packages found");
            return;
        }
        self.prepare_aur_action(updates, Vec::new(), true, None);
    }

    /// Resolves the helper for an AUR action and opens the warning confirmation
    /// (or the helper chooser when several helpers are installed).
    fn prepare_aur_action(
        &mut self,
        updates: Vec<AppUpdate>,
        regular: Vec<AppUpdate>,
        all: bool,
        explicit: Option<AurHelper>,
    ) {
        let installed = aur_app::installed_helpers();
        if installed.is_empty() {
            self.set_status("no AUR helper is installed (supported: paru, yay, pikaur)");
            return;
        }
        match aur_app::select_helper(explicit.map(AurHelper::id)) {
            Ok(selection) => {
                let helper = selection.helper;
                let count = updates.len();
                let prompt = if all {
                    format!(
                        "Update all {count} outdated AUR package(s) via {}? AUR PKGBUILD code is unverified and runs as your user; review it in the helper.",
                        helper.id()
                    )
                } else {
                    format!(
                        "Update {count} AUR package(s) via {}? AUR PKGBUILD code is unverified and runs as your user; review it in the helper.",
                        helper.id()
                    )
                };
                self.confirm = Some(ConfirmState {
                    prompt,
                    action: PendingAction::Aur {
                        updates,
                        regular,
                        all,
                        helper,
                    },
                });
            }
            Err(error) => {
                if explicit.is_none() && installed.len() > 1 {
                    self.aur.picker = Some(AurHelperPicker {
                        helpers: installed,
                        cursor: 0,
                        updates,
                        regular,
                        all,
                    });
                } else {
                    self.set_status(error.to_string());
                }
            }
        }
    }

    /// Handles keys while the AUR helper chooser is open.
    pub(super) fn on_aur_picker_key(&mut self, key: KeyEvent) {
        let Some(mut picker) = self.aur.picker.take() else {
            return;
        };
        let len = picker.helpers.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.set_status("cancelled");
            }
            KeyCode::Up | KeyCode::Char('k') => {
                picker.cursor = picker.cursor.saturating_sub(1);
                self.aur.picker = Some(picker);
            }
            KeyCode::Down | KeyCode::Char('j') if len > 0 => {
                picker.cursor = (picker.cursor + 1).min(len - 1);
                self.aur.picker = Some(picker);
            }
            KeyCode::Home => {
                picker.cursor = 0;
                self.aur.picker = Some(picker);
            }
            KeyCode::End | KeyCode::Char('G') if len > 0 => {
                picker.cursor = len - 1;
                self.aur.picker = Some(picker);
            }
            KeyCode::Enter | KeyCode::Char('y') => {
                let Some(helper) = picker.helpers.get(picker.cursor).copied() else {
                    self.set_status("no AUR helper selected");
                    return;
                };
                let _ = aur_app::save_helper_preference(helper);
                self.prepare_aur_action(picker.updates, picker.regular, picker.all, Some(helper));
            }
            _ => self.aur.picker = Some(picker),
        }
    }

    /// Handles mouse row click inside the AUR helper chooser.
    pub(super) fn on_aur_picker_click_row(&mut self, index: usize) {
        if let Some(picker) = self.aur.picker.as_mut()
            && index < picker.helpers.len()
        {
            picker.cursor = index;
            self.on_aur_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        }
    }

    /// Handles footer button clicks inside the AUR helper chooser.
    pub(super) fn on_aur_picker_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Confirm => {
                self.on_aur_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            }
            ModalButtonId::Cancel => {
                self.on_aur_picker_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            }
            _ => {}
        }
    }

    /// Executes a confirmed AUR action: repository updates first, then one
    /// interactive helper session.
    pub(super) fn execute_aur_confirmed(
        &mut self,
        updates: Vec<AppUpdate>,
        regular: Vec<AppUpdate>,
        all: bool,
        helper: AurHelper,
    ) {
        let session = if all {
            Ok(AurSession::all(helper))
        } else {
            let names: Vec<String> = updates
                .iter()
                .map(|update| update.package.clone())
                .collect();
            AurSession::selected(helper, &names)
        };
        let session = match session {
            Ok(session) => session,
            Err(error) => {
                self.set_status(error.to_string());
                return;
            }
        };
        if regular.is_empty() {
            self.queue_aur_handoff(session, updates);
        } else {
            self.aur.pending = Some((session, updates));
            self.run_install_batch(regular);
        }
    }

    /// Continues a queued AUR session after repository updates finished.
    pub(super) fn resume_pending_aur(&mut self, failed: usize, cancelled: bool) {
        if self.aur.pending.is_none() {
            return;
        }
        if failed == 0 && !cancelled {
            if let Some((session, requested)) = self.aur.pending.take() {
                self.push_log(format!(
                    "repository updates done; starting {}",
                    session.display
                ));
                self.queue_aur_handoff(session, requested);
            }
        } else {
            self.aur.pending = None;
            self.push_log(
                "skipped AUR updates because repository updates did not complete successfully"
                    .to_owned(),
            );
        }
    }

    /// Queues the helper session; the event loop suspends the TUI and runs it.
    fn queue_aur_handoff(&mut self, session: AurSession, requested: Vec<AppUpdate>) {
        self.phase = Phase::Installing;
        self.operation_context = None;
        self.progress = None;
        self.install_stage = None;
        self.stage_started = None;
        self.blockers.clear();
        self.preflight_blocker_map.clear();
        self.confirm = None;
        self.status = format!("opening terminal for AUR helper: {}", session.display);
        self.aur.handoff = Some(AurHandoff { session, requested });
    }

    /// Applies a completed AUR session to the cached check results.
    pub(in crate::tui) fn finish_aur_summary(&mut self, summary: AurSessionSummary) {
        self.phase = Phase::Ready;
        self.operation_context = None;
        self.progress = None;
        self.install_stage = None;
        self.stage_started = None;
        if let Some(path) = &summary.log_path {
            self.log_path = Some(std::path::PathBuf::from(path));
        }
        for outcome in &summary.outcomes {
            match outcome.kind {
                AurOutcomeKind::Updated => {
                    self.results.updates.retain(|update| {
                        !(update.provider == chipacabra_core::aur::PROVIDER_ID
                            && update.package == outcome.package)
                    });
                    self.update_selected
                        .remove(&format!("aur:{}", outcome.package));
                    let from = outcome.from.as_deref().unwrap_or("unknown");
                    self.push_log(format!(
                        "updated: {} ({from} -> {}) via {}",
                        outcome.package, outcome.to, summary.helper
                    ));
                }
                AurOutcomeKind::Pending => {
                    self.push_log(format!(
                        "still pending: {} (not updated by the helper)",
                        outcome.package
                    ));
                }
                AurOutcomeKind::Failed => {
                    let message = "AUR helper session did not update the package".to_owned();
                    self.failed_updates.push((
                        format!("aur:{}", outcome.package),
                        format!("{}: {message}", outcome.name),
                    ));
                    self.push_log(format!("failed: {}: {message}", outcome.name));
                }
                AurOutcomeKind::Cancelled => {
                    self.push_log(format!("cancelled: {}", outcome.package));
                }
            }
        }
        self.set_status(format!(
            "AUR session finished: {} updated, {} pending, {} failed",
            summary.updated(),
            summary.pending(),
            summary.failed()
        ));
        self.persist_check_cache();
        self.reload_history();
        self.clamp_cursor();
    }

    /// Applies a failure to start or run the AUR helper session.
    pub(in crate::tui) fn finish_aur_error(&mut self, error: &str) {
        self.phase = Phase::Ready;
        self.operation_context = None;
        self.progress = None;
        self.install_stage = None;
        self.stage_started = None;
        self.push_log(format!("AUR session failed: {error}"));
        self.errors.push(error.to_owned());
        self.set_status(format!("AUR session failed: {error}"));
    }

    /// Spawns the background batch for regular (non-AUR) updates.
    pub(super) fn run_install_batch(&mut self, updates: Vec<AppUpdate>) {
        if self.report_preflight_blockers(&updates) {
            return;
        }
        if let Err(error) = crate::tui::authorize_updates(&updates, self.prefs.mouse_enabled) {
            self.set_status(&error);
            return;
        }
        self.mark_terminal_clear();
        let total = updates.len();
        let context = chipacabra_app::OperationContext::new();
        self.failed_updates.clear();
        self.begin_operation(
            context.clone(),
            Phase::Installing,
            format!("installing {total} update(s)..."),
        );
        self.progress = Some((0, total, "preparing...".to_owned()));
        self.stage_started = Some(std::time::Instant::now());
        if self.workers_enabled() {
            worker::spawn_install(self.profile.clone(), updates, context, self.tx.clone());
        }
    }
}
