//! Key handling for Settings sub-modes (PAT, Device Flow, Gist Link, Conflicts, Ignored, Schedule).

use chipacabra_core::automation::ScheduleMode;
use chipacabra_core::gist_sync::GistSummary;
use chipacabra_core::github_device::DeviceLogin;
use chipacabra_core::sync::{ConflictResolution, ConflictSide, SyncConflict};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use super::keys::edit_text_input;
use super::settings::{SettingsModal, SettingsSubMode};
use crate::tui::worker;

impl App {
    pub(super) fn on_pat_input_key(
        &self,
        key: KeyEvent,
        mut input: String,
        modal: &mut SettingsModal,
    ) {
        match key.code {
            KeyCode::Esc => modal.mode = SettingsSubMode::List,
            KeyCode::Enter => {
                let token = input.trim().to_owned();
                modal.mode = SettingsSubMode::List;
                if !token.is_empty() {
                    modal.busy = true;
                    modal.message = Some("validating GitHub token...".to_owned());
                    if self.workers_enabled() {
                        worker::spawn_github_token(token, self.tx.clone());
                    }
                }
            }
            _ => {
                if edit_text_input(&mut input, key) {
                    modal.mode = SettingsSubMode::PatInput { input };
                }
            }
        }
    }

    pub(super) fn on_gist_link_key(
        &self,
        key: KeyEvent,
        mut input: String,
        gists: Vec<GistSummary>,
        mut cursor: usize,
        modal: &mut SettingsModal,
    ) {
        match key.code {
            KeyCode::Esc => {
                modal.mode = SettingsSubMode::List;
                return;
            }
            KeyCode::Up => cursor = cursor.saturating_sub(1),
            KeyCode::Down if !gists.is_empty() => cursor = (cursor + 1).min(gists.len() - 1),
            KeyCode::F(5) => {
                if self.workers_enabled() {
                    modal.message = Some("refreshing private Gists...".to_owned());
                    worker::spawn_list_gists(self.profile_path.clone(), self.tx.clone());
                }
            }
            KeyCode::Enter => {
                let target = if input.trim().is_empty() {
                    gists.get(cursor).map(|g| g.id.clone())
                } else {
                    Some(input.trim().to_owned())
                };
                modal.mode = SettingsSubMode::List;
                if let Some(gist_id) = target {
                    modal.busy = true;
                    modal.message = Some("linking Gist and syncing...".to_owned());
                    if self.workers_enabled() {
                        worker::spawn_sync_link(
                            self.profile_path.clone(),
                            gist_id,
                            self.tx.clone(),
                        );
                    }
                }
                return;
            }
            _ => {
                edit_text_input(&mut input, key);
            }
        }
        modal.mode = SettingsSubMode::GistLink {
            input,
            gists,
            cursor,
        };
    }

    pub(super) fn on_sync_conflicts_key(
        &self,
        key: KeyEvent,
        conflicts: Vec<SyncConflict>,
        mut choices: Vec<ConflictSide>,
        mut cursor: usize,
        modal: &mut SettingsModal,
    ) {
        let len = conflicts.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                modal.mode = SettingsSubMode::List;
                return;
            }
            KeyCode::Up | KeyCode::Char('k') => cursor = cursor.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') if len > 0 => cursor = (cursor + 1).min(len - 1),
            KeyCode::Char('l') => {
                if let Some(choice) = choices.get_mut(cursor) {
                    *choice = ConflictSide::Local;
                }
            }
            KeyCode::Char('r') => {
                if let Some(choice) = choices.get_mut(cursor) {
                    *choice = ConflictSide::Remote;
                }
            }
            KeyCode::Char(' ') => {
                if let Some(choice) = choices.get_mut(cursor) {
                    *choice = match *choice {
                        ConflictSide::Local => ConflictSide::Remote,
                        ConflictSide::Remote => ConflictSide::Local,
                    };
                }
            }
            KeyCode::Char('L') => choices.fill(ConflictSide::Local),
            KeyCode::Char('R') => choices.fill(ConflictSide::Remote),
            KeyCode::Enter => {
                let resolutions: Vec<ConflictResolution> = conflicts
                    .iter()
                    .zip(&choices)
                    .map(|(conflict, side)| ConflictResolution {
                        name: conflict.key.name.clone(),
                        provider: conflict.key.provider.clone(),
                        distro: conflict.key.distro.clone(),
                        side: *side,
                    })
                    .collect();
                modal.mode = SettingsSubMode::List;
                modal.busy = true;
                modal.message = Some("applying conflict resolutions...".to_owned());
                if self.workers_enabled() {
                    worker::spawn_sync_resolve(
                        self.profile_path.clone(),
                        resolutions,
                        self.tx.clone(),
                    );
                }
                return;
            }
            _ => {}
        }
        modal.mode = SettingsSubMode::SyncConflicts {
            conflicts,
            choices,
            cursor,
        };
    }

    pub(super) fn on_schedule_time_key(
        &self,
        key: KeyEvent,
        mode: ScheduleMode,
        mut input: String,
        mut error: Option<String>,
        modal: &mut SettingsModal,
    ) {
        match key.code {
            KeyCode::Esc => {
                modal.mode = SettingsSubMode::List;
                return;
            }
            KeyCode::Enter => {
                let time = input.trim().to_owned();
                if let Err(err) = chipacabra_core::automation::validate_time(&time) {
                    error = Some(err);
                } else {
                    modal.mode = SettingsSubMode::List;
                    modal.busy = true;
                    modal.message = Some(format!("enabling daily scheduler at {time}..."));
                    if self.workers_enabled() {
                        worker::spawn_schedule_update(
                            self.profile_path.clone(),
                            Some(mode),
                            time,
                            self.tx.clone(),
                        );
                    }
                    return;
                }
            }
            _ => {
                if edit_text_input(&mut input, key) {
                    error = None;
                }
            }
        }
        modal.mode = SettingsSubMode::ScheduleTime { mode, input, error };
    }

    /// Handles keys in the ignored-sources picker.
    pub(super) fn on_ignored_sources_key(
        &mut self,
        key: KeyEvent,
        mut cursor: usize,
        providers: Vec<String>,
        modal: &mut SettingsModal,
    ) {
        let len = providers.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                modal.mode = SettingsSubMode::List;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                cursor = cursor.saturating_sub(1);
                modal.mode = SettingsSubMode::IgnoredSources { cursor, providers };
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if len > 0 {
                    cursor = (cursor + 1).min(len - 1);
                }
                modal.mode = SettingsSubMode::IgnoredSources { cursor, providers };
            }
            KeyCode::Home => {
                modal.mode = SettingsSubMode::IgnoredSources {
                    cursor: 0,
                    providers,
                };
            }
            KeyCode::End | KeyCode::Char('G') if len > 0 => {
                modal.mode = SettingsSubMode::IgnoredSources {
                    cursor: len - 1,
                    providers,
                };
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(provider) = providers.get(cursor) {
                    self.toggle_ignored_provider(provider);
                    modal.message = Some(format!(
                        "ignored sources: {}",
                        if self.ignored_providers().is_empty() {
                            "none".to_owned()
                        } else {
                            self.ignored_providers()
                                .iter()
                                .cloned()
                                .collect::<Vec<_>>()
                                .join(", ")
                        }
                    ));
                }
                modal.mode = SettingsSubMode::IgnoredSources { cursor, providers };
            }
            _ => {}
        }
    }
}

pub(super) fn on_device_flow_key(key: KeyEvent, login: &DeviceLogin, modal: &mut SettingsModal) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            if let Some(ctx) = modal.device_context.take() {
                ctx.cancel();
            }
            modal.busy = false;
            modal.mode = SettingsSubMode::List;
            modal.message = Some("GitHub login cancelled".to_owned());
        }
        KeyCode::Char('o') | KeyCode::Enter => {
            let _ = chipacabra_app::settings::open_browser(&login.verification_uri);
            modal.message = Some("opened GitHub verification page".to_owned());
        }
        KeyCode::Char('y') => {
            crate::tui::format::copy_osc52(&login.user_code);
            modal.message = Some(format!("copied code {}", login.user_code));
        }
        _ => {}
    }
}
