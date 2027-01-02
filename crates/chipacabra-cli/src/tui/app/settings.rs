//! Settings modal state and main list handling (Appearance, Touch ID, GitHub, Gist Sync, Scheduler).

use chipacabra_app::OperationContext;
use chipacabra_app::settings::SyncInfo;
use chipacabra_core::automation::{ScheduleMode, ScheduleStatus};
use chipacabra_core::gist_sync::GistSummary;
use chipacabra_core::github_device::{DeviceLogin, GithubStatus};
use chipacabra_core::sync::{ConflictSide, SyncConflict};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::App;
use super::settings_submodes::on_device_flow_key;
use crate::tui::model::{ConfirmState, ModalButtonId, PendingAction, TouchIdInfo};
use crate::tui::worker;

/// One interactive row in the Settings modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum SettingsItem {
    SelfUpdate,
    Theme,
    IconColor,
    Language,
    Mouse,
    IgnoredSources,
    TouchId,
    GithubDeviceLogin,
    GithubPatLogin,
    GithubLogout,
    SyncEnable,
    SyncLink,
    SyncNow,
    SyncDisconnect,
    SyncDelete,
    ScheduleNotify,
    ScheduleAuto,
    ScheduleDisable,
}

/// Sub-dialog inside Settings (PAT, Device Flow, Gist Link, Sync Conflicts, Ignored Sources, Scheduler Time).
#[derive(Debug, Clone)]
pub(in crate::tui) enum SettingsSubMode {
    /// Normal list navigation.
    List,
    /// Entering a GitHub personal access token (masked on screen).
    PatInput { input: String },
    /// Waiting for GitHub OAuth Device Flow approval in browser.
    DeviceFlow { login: DeviceLogin },
    /// Entering or picking a Gist id/URL to link.
    GistLink {
        input: String,
        gists: Vec<GistSummary>,
        cursor: usize,
    },
    /// Resolving rule-by-rule Gist sync conflicts.
    SyncConflicts {
        conflicts: Vec<SyncConflict>,
        choices: Vec<ConflictSide>,
        cursor: usize,
    },
    /// Selecting providers excluded from bulk updates.
    IgnoredSources {
        cursor: usize,
        providers: Vec<String>,
    },
    /// Choosing the daily scheduler time (`HH:MM`) for `mode`.
    ScheduleTime {
        mode: ScheduleMode,
        input: String,
        error: Option<String>,
    },
}

/// State of the Settings modal.
#[derive(Debug, Clone)]
pub(in crate::tui) struct SettingsModal {
    /// Highlighted row index.
    pub cursor: usize,
    /// Sub-mode (list or inline prompt).
    pub mode: SettingsSubMode,
    /// Current GitHub auth status, when loaded.
    pub github: Option<GithubStatus>,
    /// Current Gist sync info, when loaded.
    pub sync: Option<SyncInfo>,
    /// Current scheduler status, when loaded.
    pub schedule: Option<ScheduleStatus>,
    /// macOS Touch ID status.
    pub touch_id: TouchIdInfo,
    /// Whether a settings background action is running.
    pub busy: bool,
    /// Inline feedback or error message.
    pub message: Option<String>,
    /// Cancellation handle for active Device Flow polling.
    pub device_context: Option<OperationContext>,
}

impl SettingsModal {
    /// Creates a fresh Settings modal before background status finishes loading.
    pub(super) fn new() -> Self {
        Self {
            cursor: 0,
            mode: SettingsSubMode::List,
            github: None,
            sync: None,
            schedule: None,
            touch_id: TouchIdInfo::default(),
            busy: true,
            message: None,
            device_context: None,
        }
    }

    /// Visible interactive items in display order.
    pub(in crate::tui) fn items(&self) -> Vec<SettingsItem> {
        let signed_in = self
            .github
            .as_ref()
            .is_some_and(|status| status.authenticated);
        let has_gist = self
            .sync
            .as_ref()
            .and_then(|info| info.gist_id.as_ref())
            .is_some();
        let scheduled = self.schedule.as_ref().is_some_and(|status| status.enabled);

        let mut list = vec![
            SettingsItem::SelfUpdate,
            SettingsItem::Theme,
            SettingsItem::IconColor,
            SettingsItem::Language,
            SettingsItem::Mouse,
            SettingsItem::IgnoredSources,
        ];
        if self.touch_id.available {
            list.push(SettingsItem::TouchId);
        }
        if signed_in {
            list.push(SettingsItem::GithubLogout);
        } else {
            list.push(SettingsItem::GithubDeviceLogin);
            list.push(SettingsItem::GithubPatLogin);
        }
        if has_gist {
            list.push(SettingsItem::SyncNow);
            list.push(SettingsItem::SyncDisconnect);
            list.push(SettingsItem::SyncDelete);
        } else {
            list.push(SettingsItem::SyncEnable);
            list.push(SettingsItem::SyncLink);
        }
        if scheduled {
            list.push(SettingsItem::ScheduleDisable);
        } else {
            list.push(SettingsItem::ScheduleNotify);
            list.push(SettingsItem::ScheduleAuto);
        }
        list
    }
}

impl App {
    /// Opens the Settings modal and loads GitHub/Sync/Scheduler/Touch ID status in the background.
    pub(super) fn open_settings(&mut self) {
        self.close_transient_modals();
        let modal = SettingsModal::new();
        self.settings_modal = Some(modal);
        if self.workers_enabled() {
            worker::spawn_load_settings(self.profile_path.clone(), self.tx.clone());
        } else if let Some(modal) = self.settings_modal.as_mut() {
            modal.busy = false;
        }
    }

    /// Handles keys while the Settings modal is open.
    pub(super) fn on_settings_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.settings_modal.take() else {
            return;
        };
        let keep_open = match modal.mode.clone() {
            SettingsSubMode::List => self.on_settings_list_key(key, &mut modal),
            SettingsSubMode::PatInput { input } => {
                self.on_pat_input_key(key, input, &mut modal);
                true
            }
            SettingsSubMode::DeviceFlow { login } => {
                on_device_flow_key(key, &login, &mut modal);
                true
            }
            SettingsSubMode::GistLink {
                input,
                gists,
                cursor,
            } => {
                self.on_gist_link_key(key, input, gists, cursor, &mut modal);
                true
            }
            SettingsSubMode::SyncConflicts {
                conflicts,
                choices,
                cursor,
            } => {
                self.on_sync_conflicts_key(key, conflicts, choices, cursor, &mut modal);
                true
            }
            SettingsSubMode::IgnoredSources { cursor, providers } => {
                self.on_ignored_sources_key(key, cursor, providers, &mut modal);
                true
            }
            SettingsSubMode::ScheduleTime { mode, input, error } => {
                self.on_schedule_time_key(key, mode, input, error, &mut modal);
                true
            }
        };
        if keep_open {
            self.settings_modal = Some(modal);
        }
    }

    /// Handles mouse row click inside Settings (activates list items and toggles checkboxes).
    pub(super) fn on_settings_click_row(&mut self, index: usize) {
        let Some(mut modal) = self.settings_modal.take() else {
            return;
        };
        match modal.mode.clone() {
            SettingsSubMode::List => {
                let items = modal.items();
                if let Some(item) = items.get(index).copied() {
                    modal.cursor = index;
                    if item == SettingsItem::SelfUpdate {
                        self.open_self_update_modal();
                        return;
                    }
                    self.activate_settings_item(item, &mut modal);
                }
            }
            SettingsSubMode::IgnoredSources { providers, .. } => {
                if let Some(provider) = providers.get(index) {
                    self.toggle_ignored_provider(provider);
                    modal.mode = SettingsSubMode::IgnoredSources {
                        cursor: index,
                        providers,
                    };
                }
            }
            SettingsSubMode::GistLink { input, gists, .. } => {
                if index < gists.len() {
                    modal.mode = SettingsSubMode::GistLink {
                        input,
                        gists,
                        cursor: index,
                    };
                }
            }
            SettingsSubMode::SyncConflicts {
                conflicts,
                mut choices,
                ..
            } => {
                if let Some(choice) = choices.get_mut(index) {
                    *choice = match *choice {
                        ConflictSide::Local => ConflictSide::Remote,
                        ConflictSide::Remote => ConflictSide::Local,
                    };
                    modal.mode = SettingsSubMode::SyncConflicts {
                        conflicts,
                        choices,
                        cursor: index,
                    };
                }
            }
            _ => {}
        }
        self.settings_modal = Some(modal);
    }

    /// Handles footer button clicks inside Settings.
    pub(super) fn on_settings_button(&mut self, button: ModalButtonId) {
        let Some(mode) = self.settings_modal.as_ref().map(|m| m.mode.clone()) else {
            return;
        };
        let key = match (mode, button) {
            (_, ModalButtonId::Cancel) => KeyCode::Esc,
            (SettingsSubMode::DeviceFlow { .. }, ModalButtonId::Confirm) => KeyCode::Char('o'),
            (SettingsSubMode::DeviceFlow { .. }, ModalButtonId::Secondary) => KeyCode::Char('y'),
            (SettingsSubMode::SyncConflicts { .. }, ModalButtonId::Secondary) => KeyCode::Char('L'),
            (SettingsSubMode::SyncConflicts { .. }, ModalButtonId::Tertiary) => KeyCode::Char('R'),
            (SettingsSubMode::GistLink { .. }, ModalButtonId::Secondary) => KeyCode::F(5),
            (_, ModalButtonId::Confirm) => KeyCode::Enter,
            _ => return,
        };
        self.on_settings_key(KeyEvent::new(key, KeyModifiers::NONE));
    }

    /// Handles keys in the main Settings list. Returns `false` if the modal should close.
    fn on_settings_list_key(&mut self, key: KeyEvent, modal: &mut SettingsModal) -> bool {
        let items = modal.items();
        let len = items.len();
        if len > 0 && modal.cursor >= len {
            modal.cursor = len - 1;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 's') => {
                if let Some(ctx) = modal.device_context.take() {
                    ctx.cancel();
                }
                return false;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                modal.cursor = modal.cursor.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if len > 0 => {
                modal.cursor = (modal.cursor + 1).min(len - 1);
            }
            KeyCode::PageUp => modal.cursor = modal.cursor.saturating_sub(6),
            KeyCode::PageDown if len > 0 => modal.cursor = (modal.cursor + 6).min(len - 1),
            KeyCode::Home => modal.cursor = 0,
            KeyCode::End | KeyCode::Char('G') if len > 0 => modal.cursor = len - 1,
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(item) = items.get(modal.cursor).copied() {
                    if item == SettingsItem::SelfUpdate {
                        self.open_self_update_modal();
                        return false;
                    }
                    self.activate_settings_item(item, modal);
                }
            }
            _ => {}
        }
        true
    }

    /// Executes one selected Settings item.
    fn activate_settings_item(&mut self, item: SettingsItem, modal: &mut SettingsModal) {
        match item {
            SettingsItem::Theme => {
                self.prefs.theme_mode = self.prefs.theme_mode.next();
                self.save_tui_preferences();
            }
            SettingsItem::IconColor => {
                self.prefs.icon_color = self.prefs.icon_color.next();
                self.save_tui_preferences();
            }
            SettingsItem::Language => {
                self.prefs.language = self.prefs.language.next();
                self.prefs.locale = self.prefs.language.resolve();
                self.save_tui_preferences();
            }
            SettingsItem::Mouse => {
                self.prefs.mouse_enabled = !self.prefs.mouse_enabled;
                self.prefs.mouse_dirty = true;
                self.save_tui_preferences();
            }
            SettingsItem::IgnoredSources => {
                modal.mode = SettingsSubMode::IgnoredSources {
                    cursor: 0,
                    providers: self.all_provider_ids(),
                };
            }
            SettingsItem::TouchId => {
                if !modal.touch_id.enabled && !modal.busy {
                    modal.busy = true;
                    modal.message = Some("enabling Touch ID for sudo...".to_owned());
                    if self.workers_enabled() {
                        worker::spawn_enable_touch_id(self.tx.clone());
                    }
                }
            }
            SettingsItem::GithubPatLogin => {
                modal.mode = SettingsSubMode::PatInput {
                    input: String::new(),
                };
            }
            SettingsItem::SyncLink => {
                modal.mode = SettingsSubMode::GistLink {
                    input: String::new(),
                    gists: Vec::new(),
                    cursor: 0,
                };
                if self.workers_enabled() {
                    worker::spawn_list_gists(self.profile_path.clone(), self.tx.clone());
                }
            }
            SettingsItem::SyncDelete => {
                self.confirm = Some(ConfirmState {
                    prompt: "Delete the linked private Gist on GitHub permanently?".to_owned(),
                    action: PendingAction::DeleteGist,
                });
            }
            SettingsItem::ScheduleNotify => {
                modal.mode = SettingsSubMode::ScheduleTime {
                    mode: ScheduleMode::Notify,
                    input: "09:00".to_owned(),
                    error: None,
                };
            }
            SettingsItem::ScheduleAuto => {
                modal.mode = SettingsSubMode::ScheduleTime {
                    mode: ScheduleMode::Auto,
                    input: "09:00".to_owned(),
                    error: None,
                };
            }
            other => self.start_settings_worker(modal, other),
        }
    }

    /// Starts the background worker associated with a Settings action item.
    fn start_settings_worker(&mut self, modal: &mut SettingsModal, item: SettingsItem) {
        if modal.busy {
            return;
        }
        let (message, action) = match item {
            SettingsItem::GithubDeviceLogin => (
                "starting GitHub Device Flow...",
                SettingsWorker::GithubDeviceStart,
            ),
            SettingsItem::GithubLogout => {
                ("signing out of GitHub...", SettingsWorker::GithubLogout)
            }
            SettingsItem::SyncEnable => {
                ("enabling GitHub Gist sync...", SettingsWorker::SyncEnable)
            }
            SettingsItem::SyncNow => ("syncing profile with Gist...", SettingsWorker::SyncNow),
            SettingsItem::SyncDisconnect => {
                ("disconnecting Gist...", SettingsWorker::SyncDisconnect)
            }
            SettingsItem::ScheduleDisable => (
                "disabling daily scheduler...",
                SettingsWorker::ScheduleDisable,
            ),
            _ => return,
        };
        modal.busy = true;
        modal.message = Some(message.to_owned());
        if !self.workers_enabled() {
            return;
        }
        match action {
            SettingsWorker::GithubDeviceStart => {
                worker::spawn_github_device_start(self.tx.clone());
            }
            SettingsWorker::GithubLogout => worker::spawn_github_logout(self.tx.clone()),
            SettingsWorker::SyncEnable => {
                worker::spawn_sync_enable(self.profile_path.clone(), self.tx.clone());
            }
            SettingsWorker::SyncNow => {
                worker::spawn_sync_now(self.profile_path.clone(), self.tx.clone());
            }
            SettingsWorker::SyncDisconnect => {
                worker::spawn_sync_remove(self.profile_path.clone(), false, self.tx.clone());
            }
            SettingsWorker::ScheduleDisable => {
                worker::spawn_schedule_update(
                    self.profile_path.clone(),
                    None,
                    String::new(),
                    self.tx.clone(),
                );
            }
        }
    }

    /// Persists TUI theme, language and mouse settings into `gui-settings.json`.
    pub(super) fn save_tui_preferences(&self) {
        if self.workers_enabled() {
            self.prefs.save();
        }
    }
}

/// Background worker action triggered from the Settings list.
#[derive(Debug, Clone, Copy)]
enum SettingsWorker {
    GithubDeviceStart,
    GithubLogout,
    SyncEnable,
    SyncNow,
    SyncDisconnect,
    ScheduleDisable,
}
