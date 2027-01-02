//! Worker event handlers for GitHub Auth, Gist Sync, Touch ID and Scheduler inside Settings.

use chipacabra_app::OperationContext;
use chipacabra_app::settings::SyncOutcome;
use chipacabra_core::sync::ConflictSide;

use super::App;
use super::settings::SettingsSubMode;
use crate::tui::model::TouchIdInfo;
use crate::tui::worker;

impl App {
    pub(super) fn on_touch_id_updated(&mut self, result: Result<TouchIdInfo, String>) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        modal.busy = false;
        match result {
            Ok(info) => {
                modal.touch_id = info;
                modal.message = Some(if info.enabled {
                    "Touch ID enabled for sudo".to_owned()
                } else {
                    "Touch ID status unchanged".to_owned()
                });
            }
            Err(error) => {
                modal.message = Some(format!("Touch ID error: {error}"));
            }
        }
    }

    pub(super) fn on_github_device_started(
        &mut self,
        result: Result<chipacabra_core::github_device::DeviceLogin, String>,
    ) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        match result {
            Ok(login) => {
                let context = OperationContext::new();
                modal.device_context = Some(context.clone());
                modal.mode = SettingsSubMode::DeviceFlow {
                    login: login.clone(),
                };
                modal.message = Some("enter code in browser; waiting for approval...".to_owned());
                if self.workers_enabled() {
                    worker::spawn_github_device_poll(
                        login.device_code,
                        login.interval,
                        login.expires_in,
                        context,
                        self.tx.clone(),
                    );
                }
            }
            Err(error) => {
                modal.busy = false;
                modal.message = Some(format!("GitHub login error: {error}"));
            }
        }
    }

    pub(super) fn on_github_updated(
        &mut self,
        result: Result<chipacabra_core::github_device::GithubStatus, String>,
    ) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        modal.busy = false;
        modal.device_context = None;
        modal.mode = SettingsSubMode::List;
        match result {
            Ok(status) => {
                let msg = if status.authenticated {
                    format!(
                        "signed in as @{}",
                        status.login.as_deref().unwrap_or("github")
                    )
                } else {
                    "signed out of GitHub".to_owned()
                };
                modal.github = Some(status);
                modal.message = Some(msg);
            }
            Err(error) => {
                modal.message = Some(format!("GitHub error: {error}"));
            }
        }
    }

    pub(super) fn on_gists_loaded(
        &mut self,
        result: Result<Vec<chipacabra_core::gist_sync::GistSummary>, String>,
    ) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        if let SettingsSubMode::GistLink { input, .. } = &modal.mode {
            let input = input.clone();
            match result {
                Ok(gists) => {
                    modal.mode = SettingsSubMode::GistLink {
                        input,
                        gists,
                        cursor: 0,
                    };
                }
                Err(error) => {
                    modal.message = Some(format!("cannot list Gists: {error}"));
                }
            }
        }
    }

    pub(super) fn on_sync_completed(&mut self, result: Result<SyncOutcome, String>) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        modal.busy = false;
        match result {
            Ok(outcome) => {
                modal.sync = Some(chipacabra_app::settings::sync_info());
                if !outcome.conflicts.is_empty() {
                    let count = outcome.conflicts.len();
                    let choices = vec![ConflictSide::Local; count];
                    modal.mode = SettingsSubMode::SyncConflicts {
                        conflicts: outcome.conflicts,
                        choices,
                        cursor: 0,
                    };
                    modal.message = Some(format!(
                        "{count} rule conflict(s): choose local or remote per rule"
                    ));
                } else if let Some(report) = outcome.report {
                    modal.message = Some(format!(
                        "synced Gist {} (+{} ~{} -{}, {} rules)",
                        report.gist_id, report.added, report.updated, report.removed, report.rules
                    ));
                    self.results.sync_error = None;
                    if let Ok(profile) = chipacabra_app::profile::load(&self.profile_path) {
                        self.profile = profile;
                    }
                }
            }
            Err(error) => {
                modal.message = Some(format!("sync error: {error}"));
            }
        }
    }

    pub(super) fn on_sync_info_updated(
        &mut self,
        result: Result<chipacabra_app::settings::SyncInfo, String>,
    ) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        modal.busy = false;
        match result {
            Ok(info) => {
                modal.sync = Some(info);
                modal.message = Some("Gist sync updated".to_owned());
            }
            Err(error) => {
                modal.message = Some(format!("sync error: {error}"));
            }
        }
    }

    pub(super) fn on_schedule_updated(
        &mut self,
        result: Result<(String, chipacabra_core::automation::ScheduleStatus), String>,
    ) {
        let Some(modal) = self.settings_modal.as_mut() else {
            return;
        };
        modal.busy = false;
        match result {
            Ok((message, status)) => {
                modal.schedule = Some(status);
                modal.message = Some(message);
            }
            Err(error) => {
                modal.message = Some(format!("scheduler error: {error}"));
            }
        }
    }
}
