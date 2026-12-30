//! Main window lifecycle: tray close/minimize settings, webview destruction and
//! on-demand recreation.
//!
//! A hidden webview keeps several `WebView2` processes alive, so closing or
//! minimizing to the tray destroys the window and releases the webview. The
//! Rust process, tray icon and background operations keep running; showing the
//! window again recreates the `main` webview from the Tauri configuration.

use std::sync::atomic::{AtomicBool, Ordering};

use chipacabra_core::gui_settings;
use serde::{Deserialize, Serialize};
use tauri::webview::WebviewWindowBuilder;
use tauri::{AppHandle, Manager as _, RunEvent, Window, WindowEvent};

/// Label of the single main window; capabilities are bound to this label.
pub(crate) const MAIN_WINDOW_LABEL: &str = "main";

/// Window behavior preferences edited in Settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct WindowSettings {
    /// Closing the window keeps the app running in the tray.
    pub(crate) close_to_tray: bool,
    /// Minimizing the window moves it to the tray instead of the taskbar.
    pub(crate) minimize_to_tray: bool,
}

/// Process-wide window lifecycle flags.
#[derive(Debug, Default)]
pub(crate) struct WindowLifecycle {
    /// True while a recreated window is being built off the event-loop thread.
    creating: AtomicBool,
    /// True after the window was destroyed to stay alive in the tray.
    tray_lifetime: AtomicBool,
    /// True once the user asked to quit the application.
    quitting: AtomicBool,
}

impl WindowLifecycle {
    fn is_creating(&self) -> bool {
        self.creating.load(Ordering::SeqCst)
    }

    fn set_creating(&self, value: bool) {
        self.creating.store(value, Ordering::SeqCst);
    }

    fn tray_lifetime(&self) -> bool {
        self.tray_lifetime.load(Ordering::SeqCst)
    }

    fn set_tray_lifetime(&self, value: bool) {
        self.tray_lifetime.store(value, Ordering::SeqCst);
    }

    fn is_quitting(&self) -> bool {
        self.quitting.load(Ordering::SeqCst)
    }

    fn set_quitting(&self) {
        self.quitting.store(true, Ordering::SeqCst);
    }
}

/// Returns the persisted window behavior preferences.
pub(crate) fn saved_settings() -> WindowSettings {
    let settings = gui_settings::load();
    WindowSettings {
        close_to_tray: settings.close_to_tray,
        minimize_to_tray: settings.minimize_to_tray,
    }
}

/// Returns the window behavior preferences for the Settings dialog.
#[tauri::command]
pub(crate) fn get_window_settings() -> WindowSettings {
    saved_settings()
}

/// Persists window behavior preferences while keeping every other local setting.
#[tauri::command]
pub(crate) fn save_window_settings(settings: WindowSettings) -> Result<WindowSettings, String> {
    let mut stored = gui_settings::load();
    stored.close_to_tray = settings.close_to_tray;
    stored.minimize_to_tray = settings.minimize_to_tray;
    gui_settings::save(&stored)?;
    Ok(settings)
}

/// Registers macOS minimize polling when the event loop does not report it.
pub(crate) fn setup(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        let handle = app.clone();
        let _ = std::thread::Builder::new()
            .name("chipacabra-minimize-watch".to_owned())
            .spawn(move || {
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    if saved_settings().minimize_to_tray {
                        destroy_minimized_window(&handle);
                    }
                }
            });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// Checks whether the main window was minimized and moves it to the tray.
#[cfg(target_os = "macos")]
fn destroy_minimized_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL)
        && matches!(window.is_minimized(), Ok(true))
    {
        keep_in_tray(app);
        let _ = window.destroy();
    }
}

/// Handles window events shared by the initial and recreated main windows.
pub(crate) fn handle_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != MAIN_WINDOW_LABEL {
        return;
    }
    let app = window.app_handle();
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            let settings = saved_settings();
            api.prevent_close();
            if settings.close_to_tray {
                keep_in_tray(app);
                let _ = window.destroy();
            } else {
                quit_cleanly(app);
            }
        }
        WindowEvent::Resized(_) if saved_settings().minimize_to_tray => {
            if matches!(window.is_minimized(), Ok(true)) {
                keep_in_tray(app);
                let _ = window.destroy();
            }
        }
        _ => {}
    }
}

/// Marks that the process must stay alive without a window because of the tray.
fn keep_in_tray(app: &AppHandle) {
    if let Some(lifecycle) = app.try_state::<WindowLifecycle>() {
        lifecycle.set_tray_lifetime(true);
    }
}

/// Requests a clean application exit after releasing owned helper processes.
pub(crate) fn quit_cleanly(app: &AppHandle) {
    if let Some(lifecycle) = app.try_state::<WindowLifecycle>() {
        lifecycle.set_quitting();
    }
    crate::aur_terminal::shutdown(app);
    app.exit(0);
}

/// Decides whether an exit request would leave the app in the tray by design.
pub(crate) fn handle_run_event(app: &AppHandle, event: RunEvent) {
    match event {
        RunEvent::ExitRequested { api, code, .. } => {
            let Some(lifecycle) = app.try_state::<WindowLifecycle>() else {
                crate::aur_terminal::shutdown(app);
                return;
            };
            if code.is_none() && lifecycle.tray_lifetime() && !lifecycle.is_quitting() {
                api.prevent_exit();
            } else {
                crate::aur_terminal::shutdown(app);
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show_main(app),
        _ => {}
    }
}

/// Shows, restores and focuses the main window, recreating it when destroyed.
pub(crate) fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if let Some(lifecycle) = app.try_state::<WindowLifecycle>() {
            lifecycle.set_tray_lifetime(false);
        }
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        crate::self_update_watch::emit_if_due(app);
        return;
    }
    let Some(lifecycle) = app.try_state::<WindowLifecycle>() else {
        return;
    };
    if lifecycle.is_creating() {
        return;
    }
    lifecycle.set_creating(true);
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("chipacabra-main-window".to_owned())
        .spawn(move || {
            let result = create_main_window(&handle);
            if let Some(lifecycle) = handle.try_state::<WindowLifecycle>() {
                lifecycle.set_creating(false);
                if result.is_ok() {
                    lifecycle.set_tray_lifetime(false);
                }
            }
            if let Err(error) = result {
                eprintln!("chipacabra-gui: failed to recreate main window: {error}");
            }
        });
    if spawned.is_err() {
        lifecycle.set_creating(false);
    }
}

/// Builds the main webview window from `tauri.conf.json`.
fn create_main_window(app: &AppHandle) -> Result<(), String> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_WINDOW_LABEL)
        .cloned()
        .ok_or_else(|| "main window is missing from tauri.conf.json".to_owned())?;
    let window = WebviewWindowBuilder::from_config(app, &config)
        .map_err(|error| error.to_string())?
        .build()
        .map_err(|error| error.to_string())?;
    crate::tray::apply_window_icon(&window);
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::WindowSettings;

    #[test]
    fn window_settings_use_camel_case_and_default_to_false() {
        let defaults = WindowSettings::default();
        assert!(!defaults.close_to_tray);
        assert!(!defaults.minimize_to_tray);
        let settings = WindowSettings {
            close_to_tray: true,
            minimize_to_tray: true,
        };
        let json = serde_json::to_string(&settings).expect("serializes window settings");
        assert_eq!(json, r#"{"closeToTray":true,"minimizeToTray":true}"#);
        assert_eq!(
            serde_json::from_str::<WindowSettings>(&json).expect("parses window settings"),
            settings
        );
        let partial: WindowSettings =
            serde_json::from_str(r#"{"minimizeToTray":true}"#).expect("partial settings parse");
        assert!(!partial.close_to_tray);
        assert!(partial.minimize_to_tray);
    }
}
