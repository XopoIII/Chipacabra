//! Clean relaunch of the desktop app after a self-update.
//!
//! Tauri's built-in restart spawns `$APPIMAGE` with the environment inherited
//! from the running process. After an in-app update that environment still
//! references the previous `AppImage` mount, and the new `AppRun` appends those
//! stale `LD_LIBRARY_PATH`/`PATH`/`PYTHONPATH`/`XDG_DATA_DIRS` entries after
//! its own, so host commands would load the old bundled libraries. Sanitizing
//! the relaunch command removes the stale mount entries and `AppImage` runtime
//! variables before the new `AppImage` starts.

use tauri::AppHandle;
#[cfg(target_os = "linux")]
use tauri::Manager as _;

/// Restarts the desktop app with an `AppImage`-safe environment.
pub(crate) fn restart_desktop_app(app: &AppHandle) -> ! {
    #[cfg(target_os = "linux")]
    if let Ok(path) = tauri::process::current_binary(&app.env()) {
        let mut command = restart_command(&path, &app.env().args_os);
        if command.spawn().is_ok() {
            std::process::exit(0);
        }
    }
    app.restart()
}

/// Builds the sanitized relaunch command for one executable path.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn restart_command(
    path: &std::path::Path,
    args: &[std::ffi::OsString],
) -> std::process::Command {
    let mut command = std::process::Command::new(path);
    command.args(args.iter().skip(1));
    chipacabra_core::process_env::apply_host_env(&mut command);
    command
}
