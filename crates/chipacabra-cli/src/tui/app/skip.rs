//! Timed skip modal, background skip/unskip and profile source rule removal.

use chipacabra_app::views::{ProfileRuleView, rule_for_app, rule_for_update};
use chipacabra_core::model::AppUpdate;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::rows::UpdateRow;
use super::{App, row_update};
use crate::tui::model::{
    ConfirmState, ModalButtonId, PendingAction, Section, SkipDuration, SkipModal,
};
use crate::tui::worker;

impl App {
    /// Returns the learned host profile rule covering the currently highlighted item, if any.
    pub(in crate::tui) fn current_profile_rule(&self) -> Option<ProfileRuleView> {
        match self.section {
            Section::Updates | Section::System => {
                let row = self.updates_visible().get(self.cursor()).cloned()?;
                let update = row_update(&self.results, &row)?;
                rule_for_update(&self.profile, update)
            }
            Section::Apps => {
                let row = self.apps_visible().get(self.cursor()).cloned()?;
                if !row.managed() {
                    return None;
                }
                let item = self
                    .results
                    .up_to_date
                    .iter()
                    .find(|item| item.app.entry_id == row.app.entry_id)?;
                rule_for_app(
                    &self.profile,
                    &item.app,
                    &item.provider,
                    item.source.as_deref(),
                )
            }
            _ => None,
        }
    }

    /// Opens the timed Skip modal for an active update or immediately restores a skipped one.
    pub(super) fn toggle_skip_current(&mut self) {
        if self.section == Section::System {
            self.set_status("system updates cannot be skipped");
            return;
        }
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            return;
        };
        let Some(update) = row_update(&self.results, &row).cloned() else {
            return;
        };
        match row {
            UpdateRow::Active(_) | UpdateRow::WslUpdate(_) => {
                self.close_transient_modals();
                self.skip_modal = Some(SkipModal {
                    update: Box::new(update),
                    cursor: 0,
                });
            }
            UpdateRow::Skipped(_) => self.run_unskip(update),
            UpdateRow::ProviderHeader { .. }
            | UpdateRow::WslDistroHeader { .. }
            | UpdateRow::SkippedHeader { .. }
            | UpdateRow::IgnoredHeader { .. } => {}
        }
    }

    /// Handles keyboard input inside the timed Skip modal.
    pub(super) fn on_skip_modal_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.skip_modal.take() else {
            return;
        };
        let len = SkipDuration::ALL.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'i') => return,
            KeyCode::Up | KeyCode::Char('k') => {
                modal.cursor = modal.cursor.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                modal.cursor = (modal.cursor + 1).min(len - 1);
            }
            KeyCode::Home => modal.cursor = 0,
            KeyCode::End | KeyCode::Char('G') => modal.cursor = len - 1,
            KeyCode::Char('1') => {
                self.run_skip(*modal.update, SkipDuration::Days7.days());
                return;
            }
            KeyCode::Char('2') => {
                self.run_skip(*modal.update, SkipDuration::Days30.days());
                return;
            }
            KeyCode::Char('3') => {
                self.run_skip(*modal.update, SkipDuration::Permanent.days());
                return;
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let choice = SkipDuration::ALL[modal.cursor.min(len - 1)];
                self.run_skip(*modal.update, choice.days());
                return;
            }
            _ => {}
        }
        self.skip_modal = Some(modal);
    }

    /// Handles mouse clicks inside the timed Skip modal.
    pub(super) fn on_skip_modal_click_row(&mut self, index: usize) {
        let Some(modal) = self.skip_modal.take() else {
            return;
        };
        if let Some(choice) = SkipDuration::ALL.get(index).copied() {
            self.run_skip(*modal.update, choice.days());
        } else {
            self.skip_modal = Some(modal);
        }
    }

    /// Handles footer button clicks inside the timed Skip modal.
    pub(super) fn on_skip_modal_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Confirm => {
                if let Some(modal) = self.skip_modal.take() {
                    let choice = SkipDuration::ALL[modal.cursor.min(SkipDuration::ALL.len() - 1)];
                    self.run_skip(*modal.update, choice.days());
                }
            }
            ModalButtonId::Cancel => self.skip_modal = None,
            _ => {}
        }
    }

    /// Executes a permanent or timed skip asynchronously (or inline in tests).
    fn run_skip(&mut self, update: AppUpdate, days: Option<u32>) {
        if self.workers_enabled() {
            self.set_status(format!("skipping {}...", update.app.name));
            worker::spawn_skip_update(self.profile_path.clone(), update, days, self.tx.clone());
        } else {
            let (until, result) = match days {
                Some(days) => {
                    match chipacabra_app::updates::skip_update_days(
                        &self.profile_path,
                        &update,
                        days,
                    ) {
                        Ok(date) => (Some(date), Ok(true)),
                        Err(error) => (None, Err(error.to_string())),
                    }
                }
                None => match chipacabra_app::updates::skip_update(&self.profile_path, &update) {
                    Ok(()) => (None, Ok(true)),
                    Err(error) => (None, Err(error.to_string())),
                },
            };
            self.apply_skip_done(update, true, until, result);
        }
    }

    /// Restores a skipped update asynchronously (or inline in tests).
    fn run_unskip(&mut self, update: AppUpdate) {
        if self.workers_enabled() {
            self.set_status(format!("restoring {}...", update.app.name));
            worker::spawn_unskip_update(self.profile_path.clone(), update, self.tx.clone());
        } else {
            let result = chipacabra_app::updates::unskip_update(&self.profile_path, &update)
                .map_err(|error| error.to_string());
            self.apply_skip_done(update, false, None, result);
        }
    }

    /// Applies the completed background skip or restore result.
    pub(super) fn apply_skip_done(
        &mut self,
        update: AppUpdate,
        skipped: bool,
        until: Option<String>,
        result: Result<bool, String>,
    ) {
        match result {
            Ok(true) => {
                if let Ok(profile) = chipacabra_app::profile::load(&self.profile_path) {
                    self.profile = profile;
                }
                let key = chipacabra_app::update_key(&update);
                if skipped {
                    self.results
                        .updates
                        .retain(|candidate| chipacabra_app::update_key(candidate) != key);
                    self.results.skipped.push(update.clone());
                    self.update_selected.remove(&key);
                    let suffix = until.map_or_else(String::new, |date| format!(" (until {date})"));
                    self.set_status(format!(
                        "skipped {} {}{suffix}",
                        update.app.name, update.available
                    ));
                } else {
                    self.results
                        .skipped
                        .retain(|candidate| chipacabra_app::update_key(candidate) != key);
                    self.results.updates.push(update.clone());
                    self.results.updates.sort_by(|left, right| {
                        left.app
                            .name
                            .to_lowercase()
                            .cmp(&right.app.name.to_lowercase())
                            .then_with(|| left.package.cmp(&right.package))
                    });
                    self.set_status(format!(
                        "unskipped {} {}",
                        update.app.name, update.available
                    ));
                }
                self.persist_check_cache();
                self.clamp_cursor();
            }
            Ok(false) => {
                self.set_status("skipped version was not found in the profile");
            }
            Err(error) => {
                let verb = if skipped { "skip" } else { "unskip" };
                self.set_status(format!("cannot {verb} update: {error}"));
            }
        }
    }

    /// Prompts to remove the learned profile source rule for the highlighted app/update.
    pub(super) fn request_remove_current_source(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let Some(rule) = self.current_profile_rule() else {
            self.set_status("no user profile source rule is attached to this item");
            return;
        };
        self.confirm_remove_source(rule.name, rule.provider);
    }

    /// Opens the confirmation modal for removing a profile source rule.
    pub(super) fn confirm_remove_source(&mut self, name: String, provider: String) {
        self.confirm = Some(ConfirmState {
            prompt: format!("Remove learned {provider} source rule for {name}?"),
            action: PendingAction::RemoveSource { name, provider },
        });
    }

    /// Applies a finished source rule removal and triggers a background refresh.
    pub(super) fn apply_source_rule_removed(
        &mut self,
        name: String,
        provider: String,
        result: Result<bool, String>,
    ) {
        match result {
            Ok(true) => {
                if let Ok(profile) = chipacabra_app::profile::load(&self.profile_path) {
                    self.profile = profile;
                }
                self.learn = None;
                self.push_log(format!("removed source rule: {name} ({provider})"));
                self.set_status(format!(
                    "removed {provider} source rule for {name}; refreshing..."
                ));
                self.start_check();
            }
            Ok(false) => {
                self.set_status(format!("no {provider} rule found for {name}"));
            }
            Err(error) => {
                self.set_status(format!("cannot remove source rule: {error}"));
            }
        }
    }
}
