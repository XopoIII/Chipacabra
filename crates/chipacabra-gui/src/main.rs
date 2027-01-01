//! Tauri host for the chipacabra desktop GUI.
//!
//! The webview asks the backend to check for updates and to install the
//! selected ones. Installation reports per-item progress through app events,
//! mirroring the CLI and TUI operations from the shared core.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![expect(
    clippy::disallowed_types,
    reason = "Tauri's command and context macros expand to HashMap"
)]

mod aur_terminal;
mod aur_terminal_gate;
mod cancel_cmd;
mod check_cache;
mod checks;
mod commands;
mod deep_links;
mod dock_icon;
mod doctor_fix;
mod elevated_install;
mod elevated_resume;
mod github;
mod helper;
mod install;
mod maintenance_cmd;
mod notify;
mod operations;
mod removal;
mod self_update_cmd;
mod self_update_restart;
mod self_update_watch;
mod shell;
mod shortcut_icon;
mod sources_cmd;
mod sync_cmd;
mod touch_id;
mod tray;
mod view_settings;
mod window;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64};

use chipacabra_core::config::Profile;
use chipacabra_core::model::{AppUpdate, InstalledApp};
use chipacabra_core::ops;
use tauri::{AppHandle, Emitter, State};

pub(crate) use chipacabra_app::messages;
pub(crate) use chipacabra_app::views;
pub(crate) use views::{
    CheckProgress, CheckView, LeftoverListView, UnmanagedView, UpToDateView, UpdateView,
    WslAppView, up_to_date_as_update, up_to_date_key, update_key,
};

/// Cached results from the last check, used to resolve selected and up-to-date packages.
#[derive(Debug, Default)]
pub(crate) struct AppState {
    updates: Mutex<Vec<AppUpdate>>,
    skipped: Mutex<Vec<AppUpdate>>,
    system_updates: Mutex<Vec<AppUpdate>>,
    system_skipped: Mutex<Vec<AppUpdate>>,
    up_to_date: Mutex<Vec<ops::UpToDateApp>>,
    unmanaged: Mutex<Vec<InstalledApp>>,
    wsl_packages: Mutex<Vec<AppUpdate>>,
    check_generation: Mutex<u64>,
    system_generation: Mutex<u64>,
    self_update_checked_at: AtomicU64,
    operations: operations::OperationRegistry,
    deep_link: Mutex<Option<chipacabra_core::deep_link::DeepLink>>,
    /// Serialized check views from the current process, used to hydrate a
    /// recreated webview window without scanning providers again.
    cached_views: Mutex<Vec<String>>,
    /// Serialized system-update view from the current process.
    cached_system_view: Mutex<Option<String>>,
    /// True when the user clicked "Check for updates" in the tray while the
    /// main webview was destroyed, so the recreated webview runs a fresh check.
    pending_tray_check: AtomicBool,
    /// Snapshot of an in-process `install_updates` batch so a webview recreated
    /// after closing to the tray can reattach to live progress.
    active_install: Mutex<Option<elevated_resume::ActiveInstallSnapshot>>,
}

/// Resolves the profile path requested by the webview.
///
/// An explicit path always wins. Otherwise an existing `./apps.toml` in the
/// current directory is preferred, then the XDG default
/// `$XDG_CONFIG_HOME/chipacabra/apps.toml` or `~/.config/chipacabra/apps.toml`.
/// A local `./apps.toml` sitting next to the running executable is ignored:
/// installed Windows builds start with the installation directory as their
/// working directory, and a profile placed there is not the user's config.
/// When the XDG file does not exist yet, a legacy GUI profile from macOS
/// Application Support or Windows cache storage is copied over once.
pub(crate) fn resolve_profile(requested: Option<String>) -> PathBuf {
    let requested_path = requested.as_deref().map(Path::new);
    let mut resolved = chipacabra_core::config::resolve_profile(requested_path);
    if resolved.origin == chipacabra_core::config::ProfileOrigin::Local
        && local_profile_beside_executable(&resolved.path)
    {
        resolved = chipacabra_core::config::resolve_xdg_profile();
    }
    if resolved.origin == chipacabra_core::config::ProfileOrigin::Xdg {
        if let Some(parent) = resolved.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Some(legacy) = legacy_gui_profile_path() {
            migrate_legacy_profile(&legacy, &resolved.path);
        }
    }
    resolved.path
}

/// Whether the local profile sits in the same directory as this executable.
fn local_profile_beside_executable(profile: &Path) -> bool {
    let exe = std::env::current_exe().ok();
    local_profile_is_beside_executable(profile, exe.as_deref())
}

/// Pure check used by tests: compares the profile directory with the executable directory.
fn local_profile_is_beside_executable(profile: &Path, exe: Option<&Path>) -> bool {
    let Some(exe_dir) = exe.and_then(Path::parent) else {
        return false;
    };
    let Some(profile_dir) = profile.parent() else {
        return false;
    };
    if profile_dir == exe_dir {
        return true;
    }
    match (
        std::fs::canonicalize(profile_dir),
        std::fs::canonicalize(exe_dir),
    ) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

/// Copies a pre-XDG GUI `apps.toml` into `target` once without deleting the
/// legacy file, so downgrading remains safe.
pub(crate) fn migrate_legacy_profile(legacy: &Path, target: &Path) {
    if target.exists() || !legacy.is_file() || legacy == target {
        return;
    }
    if let Some(parent) = target.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return;
    }
    let _ = std::fs::copy(legacy, target);
}

/// Legacy default GUI profile path used prior to XDG discovery.
#[cfg(target_os = "macos")]
fn legacy_gui_profile_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home).join("Library/Application Support/dev.chipacabra.gui/apps.toml")
    })
}

/// Legacy default GUI profile path used prior to XDG discovery.
#[cfg(windows)]
fn legacy_gui_profile_path() -> Option<PathBuf> {
    Some(chipacabra_core::cache::cache_dir().join("apps.toml"))
}

/// Linux GUI previously resolved `./apps.toml`, which XDG discovery still prefers.
#[cfg(not(any(target_os = "macos", windows)))]
fn legacy_gui_profile_path() -> Option<PathBuf> {
    None
}

/// Loads a profile with its `apps.d` drop-ins.
fn load_profile(path: &Path) -> Result<Profile, String> {
    Profile::load_or_default_merged(path).map_err(|error| error.to_string())
}

/// Runs a check on a blocking thread and caches the resulting updates.
#[tauri::command]
async fn check_updates(
    profile_path: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CheckView, String> {
    let path = resolve_profile(profile_path);
    let check_id = state.next_check_id()?;
    let wsl_pending = cfg!(windows);
    let tray_app = app.clone();
    let (updates, skipped_updates, up_to_date_apps, unmanaged_apps, packages, view) =
        tauri::async_runtime::spawn_blocking(move || {
            let sync_error = match chipacabra_core::gist_sync::auto_sync(&path) {
                Ok(_) => None,
                Err(error) => Some(messages::gist_sync_error_message(&error)),
            };
            let profile = load_profile(&path)?;
            let report = ops::check_host_apps_with_progress(&profile, |label, percent| {
                let _ = app.emit(
                    "check-progress",
                    CheckProgress {
                        label: label.to_owned(),
                        percent,
                        message: messages::progress_message(label),
                    },
                );
            });
            let mut snapshot = chipacabra_core::state::CheckSnapshot::from_report(&report);
            if let Some(previous) = chipacabra_core::state::CheckSnapshot::load() {
                snapshot
                    .updates
                    .extend(previous.updates.into_iter().filter(|update| {
                        update.origin() == chipacabra_core::model::UpdateOrigin::System
                    }));
            }
            let _ = snapshot.save();
            let view = checks::check_view(&profile, &report, sync_error, check_id, wsl_pending);
            let packages = if cfg!(target_os = "linux") {
                report.system_packages.clone()
            } else {
                report.wsl_packages.clone()
            };
            Ok::<_, String>((
                report.updates,
                report.skipped,
                report.up_to_date,
                report.unmanaged,
                packages,
                view,
            ))
        })
        .await
        .map_err(|error| format!("check task failed: {error}"))??;
    if let Some(_count) = state.replace_results(
        check_id,
        updates,
        skipped_updates,
        up_to_date_apps,
        unmanaged_apps,
    )? {
        tray::set_count(&tray_app, state.total_update_count());
        check_cache::store_main_view(&state, &view)?;
    }
    state.cache_wsl_packages(check_id, &packages)?;
    Ok(view)
}

/// Checks operating-system updates independently from application scans.
#[tauri::command]
async fn check_system_updates(
    profile_path: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CheckView, String> {
    let path = resolve_profile(profile_path);
    let check_id = state.next_system_check_id()?;
    let tray_app = app.clone();
    let (updates, skipped, view) = tauri::async_runtime::spawn_blocking(move || {
        let profile = load_profile(&path)?;
        let report = ops::check_system_with_progress(&profile, |label, percent| {
            let _ = app.emit(
                "system-check-progress",
                CheckProgress {
                    label: label.to_owned(),
                    percent,
                    message: messages::progress_message(label),
                },
            );
        });
        if let Some(mut snapshot) = chipacabra_core::state::CheckSnapshot::load() {
            snapshot
                .updates
                .retain(|update| update.origin() != chipacabra_core::model::UpdateOrigin::System);
            snapshot.updates.extend(report.updates.iter().cloned());
            snapshot.checked_at = chipacabra_core::state::now_unix();
            let _ = snapshot.save();
        }
        let view = checks::check_view(&profile, &report, None, check_id, false);
        Ok::<_, String>((report.updates, report.skipped, view))
    })
    .await
    .map_err(|error| format!("system check task failed: {error}"))??;
    if state
        .replace_system_results(check_id, updates, skipped)?
        .is_some()
    {
        tray::set_count(&tray_app, state.total_update_count());
        check_cache::store_system_view(&state, &view)?;
    }
    Ok(view)
}

/// Entry point of the GUI binary.
fn main() {
    if let Some(code) = helper::maybe_run_helper() {
        std::process::exit(code);
    }
    chipacabra_core::cache::migrate_legacy_location();
    if let Err(error) = run() {
        eprintln!("chipacabra-gui: {error}");
        std::process::exit(1);
    }
}

/// Records the running GUI version and macOS notification helper path once at startup.
fn record_gui_startup() {
    let mut settings = chipacabra_core::gui_settings::load();
    let running = env!("CARGO_PKG_VERSION");
    let mut changed = false;
    if settings.gui_version.as_deref() != Some(running) {
        settings.gui_version = Some(running.to_owned());
        changed = true;
    }
    #[cfg(target_os = "macos")]
    if notify::is_bundled_app() {
        notify::install_delegate();
        if let Ok(exe) = std::env::current_exe() {
            let exe_text = exe.to_string_lossy().into_owned();
            if exe_text.contains(".app/Contents/MacOS/")
                && settings.macos_notify_helper.as_deref() != Some(exe_text.as_str())
            {
                settings.macos_notify_helper = Some(exe_text);
                changed = true;
            }
        }
    }
    if changed {
        let _ = chipacabra_core::gui_settings::save(&settings);
    }
}

/// Builds and runs the Tauri application.
#[expect(
    clippy::too_many_lines,
    reason = "one builder lists every plugin, managed state and Tauri command"
)]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            tray::show_main(app);
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::default())
        .manage(aur_terminal::AurTerminalState::default())
        .manage(github::GithubLoginState::default())
        .manage(window::WindowLifecycle::default())
        .setup(|app| {
            deep_links::setup(app);
            let _ = chipacabra_core::journal::recover_interrupted();
            chipacabra_core::quarantine::prune_defaults();
            record_gui_startup();
            tray::setup(app.handle())?;
            self_update_watch::spawn(app.handle().clone());
            window::setup(app.handle());
            Ok(())
        })
        .on_window_event(window::handle_window_event)
        .invoke_handler(tauri::generate_handler![
            check_updates,
            check_system_updates,
            checks::check_wsl_updates,
            commands::skip::skip_update,
            commands::skip::unskip_update,
            sources_cmd::search_sources,
            sources_cmd::search_package_sources,
            sources_cmd::preview_source,
            sources_cmd::remove_source_rule,
            commands::learn_app,
            commands::learn_package_app,
            commands::close_blockers,
            commands::detect_blockers,
            github::github_status,
            github::github_login_start,
            github::github_login_poll,
            github::github_login_cancel,
            github::github_login_token,
            github::github_logout,
            github::github_open_browser,
            shell::open_url,
            shell::reveal_path,
            sync_cmd::github_sync_info,
            sync_cmd::github_sync_list_gists,
            sync_cmd::github_sync_enable,
            sync_cmd::github_sync_link,
            sync_cmd::github_sync_now,
            sync_cmd::github_sync_resolve,
            sync_cmd::github_sync_disconnect,
            sync_cmd::github_sync_delete,
            commands::system_locale,
            deep_links::take_deep_link,
            tray::get_icon_color,
            tray::set_icon_color,
            touch_id::touch_id_status,
            touch_id::enable_touch_id,
            touch_id::open_full_disk_access_settings,
            commands::active_operations,
            commands::cancel_operation,
            commands::operation_history,
            commands::autostart_scan,
            commands::startup_action,
            commands::quarantine_list,
            commands::undo_quarantine,
            commands::doctor_checks,
            doctor_fix::doctor_fix,
            maintenance_cmd::maintenance_plan,
            maintenance_cmd::run_maintenance,
            maintenance_cmd::cancel_cleanup,
            install::install_updates,
            aur_terminal::aur_helpers,
            aur_terminal::aur_set_helper,
            aur_terminal::aur_session_start,
            aur_terminal::aur_terminal_write,
            aur_terminal::aur_terminal_resize,
            aur_terminal::aur_terminal_attach,
            aur_terminal::aur_terminal_close,
            cancel_cmd::cancel_install,
            elevated_resume::resume_active_install,
            removal::plan_uninstall,
            removal::batch::plan_uninstall_batch,
            removal::single::uninstall_app,
            removal::batch::uninstall_apps,
            removal::clean_leftover,
            removal::clean_leftovers,
            self_update_cmd::self_update_check,
            self_update_cmd::self_update_install,
            self_update_cmd::full_update_install,
            self_update_cmd::cli_update_check,
            self_update_cmd::cli_update_install,
            self_update_watch::notify_self_update,
            view_settings::load_view_settings,
            view_settings::save_view_settings,
            check_cache::cached_check_views,
            tray::take_pending_tray_check,
            window::get_window_settings,
            window::save_window_settings
        ])
        .build(tauri::generate_context!())?;
    app.run(window::handle_run_event);
    Ok(())
}

#[cfg(test)]
mod tests;
