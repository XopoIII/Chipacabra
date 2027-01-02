//! Background workers for source learning, skip/unskip, Settings, self-update and Startup.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;

use chipacabra_app::OperationContext;
use chipacabra_app::self_update::FullUpdatePlan;
use chipacabra_core::automation::ScheduleMode;
use chipacabra_core::config::Profile;
use chipacabra_core::model::{AppUpdate, InstalledApp};
use chipacabra_core::sync::ConflictResolution;

use crate::tui::model::{TouchIdInfo, WorkerEvent};

/// Reads macOS Touch ID status (always unavailable on non-macOS).
fn current_touch_id_info() -> TouchIdInfo {
    #[cfg(target_os = "macos")]
    {
        let status = chipacabra_core::privilege::touch_id_status();
        TouchIdInfo {
            available: status.available,
            enabled: status.enabled,
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        TouchIdInfo::default()
    }
}

/// Searches GitHub and package managers for an unmanaged application.
pub(in crate::tui) fn spawn_learn_search(
    profile: Profile,
    unmanaged: Vec<InstalledApp>,
    app_name: String,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let matches = chipacabra_app::updates::search_github(&profile, &unmanaged, &app_name)
            .map_err(|error| error.to_string());
        let packages =
            chipacabra_app::updates::search_package_sources(&app_name).unwrap_or_default();
        let _ = tx.send(WorkerEvent::LearnSearched {
            app_name,
            matches,
            packages,
        });
    });
}

/// Previews the latest release and compatible assets for a GitHub repository.
pub(in crate::tui) fn spawn_learn_preview(
    profile: Profile,
    app_name: String,
    repo: String,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let preview = chipacabra_app::updates::preview_github_with_profile(&profile, &repo)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::LearnPreviewed {
            app_name,
            repo,
            preview,
        });
    });
}

/// Saves a GitHub rule on a background thread.
pub(in crate::tui) fn spawn_learn_github(
    profile_path: PathBuf,
    app_name: String,
    repo: String,
    asset: Option<String>,
    sync_gist: bool,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let source = format!("github {repo}");
        let result = chipacabra_app::updates::learn_github(
            &profile_path,
            &app_name,
            Some(&repo),
            asset.as_deref(),
            None,
            sync_gist,
        )
        .map(|_| ())
        .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::LearnSaved {
            app_name,
            source,
            result,
        });
    });
}

/// Saves a package-manager rule on a background thread.
pub(in crate::tui) fn spawn_learn_package(
    profile_path: PathBuf,
    app_name: String,
    provider: String,
    id: String,
    sync_gist: bool,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let source = format!("{provider} {id}");
        let result = chipacabra_app::updates::learn_package(
            &profile_path,
            &app_name,
            &provider,
            &id,
            sync_gist,
        )
        .map(|_| ())
        .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::LearnSaved {
            app_name,
            source,
            result,
        });
    });
}

/// Removes a learned host source rule on a background thread.
pub(in crate::tui) fn spawn_remove_source(
    profile_path: PathBuf,
    name: String,
    provider: String,
    sync_gist: bool,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result =
            chipacabra_app::updates::remove_source(&profile_path, &name, &provider, sync_gist)
                .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SourceRuleRemoved {
            name,
            provider,
            result,
        });
    });
}

/// Skips an offered update (permanently or for `days` days) on a background thread.
pub(in crate::tui) fn spawn_skip_update(
    profile_path: PathBuf,
    update: AppUpdate,
    days: Option<u32>,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let (until, result) = match days {
            Some(days) => {
                match chipacabra_app::updates::skip_update_days(&profile_path, &update, days) {
                    Ok(date) => (Some(date), Ok(true)),
                    Err(error) => (None, Err(error.to_string())),
                }
            }
            None => match chipacabra_app::updates::skip_update(&profile_path, &update) {
                Ok(()) => (None, Ok(true)),
                Err(error) => (None, Err(error.to_string())),
            },
        };
        let _ = tx.send(WorkerEvent::SkipDone {
            update: Box::new(update),
            skipped: true,
            until,
            result,
        });
    });
}

/// Restores a skipped update on a background thread.
pub(in crate::tui) fn spawn_unskip_update(
    profile_path: PathBuf,
    update: AppUpdate,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result = chipacabra_app::updates::unskip_update(&profile_path, &update)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SkipDone {
            update: Box::new(update),
            skipped: false,
            until: None,
            result,
        });
    });
}

/// Loads GitHub auth, Gist sync, scheduler and Touch ID status for Settings.
pub(in crate::tui) fn spawn_load_settings(profile_path: PathBuf, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let github = chipacabra_app::settings::auth_status_for(&profile_path);
        let sync = chipacabra_app::settings::sync_info();
        let schedule = chipacabra_app::settings::schedule_status();
        let touch_id = current_touch_id_info();
        let _ = tx.send(WorkerEvent::SettingsLoaded {
            github,
            sync,
            schedule,
            touch_id,
        });
    });
}

/// Enables macOS Touch ID for `sudo` on a background thread.
pub(in crate::tui) fn spawn_enable_touch_id(tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        #[cfg(target_os = "macos")]
        let result = chipacabra_core::privilege::enable_touch_id()
            .map(|status| TouchIdInfo {
                available: status.available,
                enabled: status.enabled,
            })
            .map_err(|error| error.to_string());
        #[cfg(not(target_os = "macos"))]
        let result = Err("Touch ID is only available on macOS".to_owned());
        let _ = tx.send(WorkerEvent::TouchIdUpdated(result));
    });
}

/// Starts GitHub OAuth Device Flow and spawns polling once the code is issued.
pub(in crate::tui) fn spawn_github_device_start(tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result =
            chipacabra_app::settings::auth_start_device().map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::GithubDeviceStarted(result));
    });
}

/// Polls GitHub Device Flow until login completes, expires or is cancelled.
pub(in crate::tui) fn spawn_github_device_poll(
    device_code: String,
    interval: u64,
    expires_in: u64,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let Some(client_id) = chipacabra_app::settings::github_client_id() else {
            let _ = tx.send(WorkerEvent::GithubUpdated(Err(
                "GitHub Device Flow client id is not configured".to_owned(),
            )));
            return;
        };
        let cancelled = || context.is_cancelled();
        let result = chipacabra_app::settings::auth_complete_device(
            &client_id,
            &device_code,
            interval,
            expires_in,
            &cancelled,
        )
        .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::GithubUpdated(result));
    });
}

/// Validates and stores a GitHub personal access token.
pub(in crate::tui) fn spawn_github_token(token: String, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result =
            chipacabra_app::settings::auth_store_token(&token).map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::GithubUpdated(result));
    });
}

/// Clears the stored GitHub token.
pub(in crate::tui) fn spawn_github_logout(tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::settings::auth_logout().map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::GithubUpdated(result));
    });
}

/// Lists private profile Gists for the signed-in GitHub user.
pub(in crate::tui) fn spawn_list_gists(profile_path: PathBuf, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::settings::sync_list_gists_for(&profile_path)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::GistsLoaded(result));
    });
}

/// Enables Gist sync and returns either a report or structured rule conflicts.
pub(in crate::tui) fn spawn_sync_enable(profile_path: PathBuf, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::settings::sync_enable_outcome(&profile_path)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SyncCompleted(result));
    });
}

/// Links an existing Gist id or URL and syncs immediately, preserving conflicts.
pub(in crate::tui) fn spawn_sync_link(
    profile_path: PathBuf,
    gist_id: String,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result = chipacabra_app::settings::sync_link_outcome(&profile_path, &gist_id)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SyncCompleted(result));
    });
}

/// Runs an immediate Gist sync, returning structured conflicts if any.
pub(in crate::tui) fn spawn_sync_now(profile_path: PathBuf, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::settings::sync_now_outcome(&profile_path)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SyncCompleted(result));
    });
}

/// Applies explicit rule-by-rule conflict resolutions while syncing with Gist.
pub(in crate::tui) fn spawn_sync_resolve(
    profile_path: PathBuf,
    resolutions: Vec<ConflictResolution>,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result = chipacabra_app::settings::sync_resolve(&profile_path, &resolutions)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SyncCompleted(result));
    });
}

/// Disconnects or deletes the linked Gist.
pub(in crate::tui) fn spawn_sync_remove(
    profile_path: PathBuf,
    delete_remote: bool,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result = if delete_remote {
            chipacabra_app::settings::sync_delete_for(&profile_path)
        } else {
            chipacabra_app::settings::sync_disconnect()
        }
        .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SyncInfoUpdated(result));
    });
}

/// Enables or disables the per-user daily scheduler at `at` (`HH:MM`).
pub(in crate::tui) fn spawn_schedule_update(
    profile_path: PathBuf,
    mode: Option<ScheduleMode>,
    at: String,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result = match mode {
            Some(mode) => std::env::current_exe()
                .map_err(|error| error.to_string())
                .and_then(|exe| {
                    chipacabra_app::settings::schedule_enable(&exe, &profile_path, &at, mode)
                        .map_err(|error| error.to_string())
                }),
            None => chipacabra_app::settings::schedule_disable()
                .map(|()| "scheduler disabled".to_owned())
                .map_err(|error| error.to_string()),
        };
        let status = chipacabra_app::settings::schedule_status();
        let _ = tx.send(WorkerEvent::ScheduleUpdated(
            result.map(|message| (message, status)),
        ));
    });
}

/// Checks whether a newer `cpc` or desktop GUI release is available in the background.
pub(in crate::tui) fn spawn_self_update_check(tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::self_update::check_full_from_cli(env!("CARGO_PKG_VERSION"))
            .map(|plan| plan.map(Box::new));
        let _ = tx.send(WorkerEvent::SelfUpdateChecked(result));
    });
}

/// Downloads, verifies and installs all components in `plan` in the background.
pub(in crate::tui) fn spawn_self_update_install(plan: FullUpdatePlan, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::self_update::install_full_from_cli(&plan, &mut |event| {
            let _ = tx.send(WorkerEvent::SelfUpdateProgress(event));
        });
        let _ = tx.send(WorkerEvent::SelfUpdateInstalled(result));
    });
}

/// Scans the autostart inventory on a background thread.
pub(in crate::tui) fn spawn_startup_scan(detailed: bool, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let report = chipacabra_core::autostart::scan_with(detailed);
        let _ = tx.send(WorkerEvent::StartupLoaded(Ok(report)));
    });
}

/// Runs one autostart action on a background thread.
pub(in crate::tui) fn spawn_startup_action(
    id: String,
    action: chipacabra_core::autostart::StartupAction,
    clean_related: bool,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let result = chipacabra_core::autostart::perform_action(
            &id,
            action,
            &chipacabra_core::autostart::StartupDeleteOptions { clean_related },
        );
        let _ = tx.send(WorkerEvent::StartupActionDone { action, result });
    });
}
