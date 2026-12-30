//! System tray / menu bar icon with the live update counter and selectable
//! pixel-art mascot color.
//!
//! The tray icon keeps the app reachable while the window is hidden, shows
//! the number of offered updates in its title (macOS/Linux panels) and
//! tooltip (Windows), mirrors the counter in the menu label, and updates
//! the menu bar, Dock (macOS), and window/taskbar icon live whenever the
//! user changes the mascot color or light/dark theme.

use std::sync::atomic::{AtomicBool, Ordering};

use chipacabra_core::brand::{BadgeLayout, IconColor, render_badge_rgba, render_tray_rgba};
use chipacabra_core::gui_settings;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::AppState;

/// Id of the single tray icon.
const TRAY_ID: &str = "chipacabra";
/// Menu item that shows and focuses the main window.
const MENU_OPEN: &str = "tray-open";
/// Menu item that asks the webview to run a fresh check.
const MENU_CHECK: &str = "tray-check";
/// Menu item that exits the application.
const MENU_QUIT: &str = "tray-quit";
/// Pixel dimension used for the crisp nearest-neighbor window/taskbar icon.
const WINDOW_ICON_SIZE: u32 = 128;

/// Label of the tray menu item, including the offered update count.
fn check_label(count: usize) -> String {
    match count {
        0 => "Check for updates".to_owned(),
        1 => "Check for updates (1 update)".to_owned(),
        n => format!("Check for updates ({n} updates)"),
    }
}

/// Tooltip shown when hovering over the tray icon.
fn tooltip(count: usize) -> String {
    match count {
        0 => "Chipacabra — up to date".to_owned(),
        1 => "Chipacabra — 1 update available".to_owned(),
        n => format!("Chipacabra — {n} updates available"),
    }
}

/// Menu bar title next to the icon, absent when there is nothing to offer.
fn title(count: usize) -> Option<String> {
    (count > 0).then(|| count.to_string())
}

/// Builds the platform-aligned tray icon image and whether macOS treats it as a template.
fn build_tray_icon(color: IconColor, dark_surface: bool) -> (Image<'static>, bool) {
    let is_macos = cfg!(target_os = "macos");
    let (mode, template) = color.resolve_tray(is_macos, dark_surface);
    let (rgba, side) = render_tray_rgba(is_macos, mode);
    (Image::new_owned(rgba, side, side), template)
}

/// Builds the badged window/taskbar icon image (Windows / Linux).
fn build_window_icon(color: IconColor, dark_surface: bool) -> Image<'static> {
    let mode = color.resolve_badge(dark_surface);
    let rgba = render_badge_rgba(WINDOW_ICON_SIZE, BadgeLayout::Standard, mode);
    Image::new_owned(rgba, WINDOW_ICON_SIZE, WINDOW_ICON_SIZE)
}

/// Loads the persisted mascot icon color preference, defaulting to `Auto`.
pub(crate) fn saved_icon_color() -> IconColor {
    gui_settings::load()
        .icon_color
        .as_deref()
        .map_or(IconColor::Auto, IconColor::from_key)
}

/// State kept for updating the tray menu label and matching window icon theme.
struct TrayMenu {
    /// The "Check for updates (N)" menu item.
    check: MenuItem<tauri::Wry>,
    /// Last applied effective dark-surface flag so recreated windows get the
    /// matching badge variant immediately.
    dark_surface: AtomicBool,
}

/// Creates the tray icon, its menu and event handlers.
pub(crate) fn setup(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, MENU_OPEN, "Open Chipacabra", true, None::<&str>)?;
    let check = MenuItem::with_id(app, MENU_CHECK, check_label(0), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Quit Chipacabra", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &check, &quit])?;
    let color = saved_icon_color();
    let (tray_icon, as_template) = build_tray_icon(color, true);
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip(tooltip(0))
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            MENU_OPEN => show_main(app),
            MENU_CHECK => request_tray_check(app),
            MENU_QUIT => crate::window::quit_cleanly(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    builder = if as_template {
        builder.icon_templated(tray_icon)
    } else {
        builder.icon(tray_icon)
    };
    builder.build(app)?;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_icon(build_window_icon(color, true));
    }
    crate::dock_icon::apply(app, color, true);
    crate::shortcut_icon::apply(color, true);
    app.manage(TrayMenu {
        check,
        dark_surface: AtomicBool::new(true),
    });
    Ok(())
}

/// Triggers an update check from the tray menu, queuing it if the webview is
/// being recreated so the event is not lost before listeners attach.
fn request_tray_check(app: &AppHandle) {
    if app
        .get_webview_window(crate::window::MAIN_WINDOW_LABEL)
        .is_some()
    {
        show_main(app);
        let _ = app.emit("tray-check", ());
        return;
    }
    if let Some(state) = app.try_state::<AppState>() {
        queue_tray_check(&state);
    }
    show_main(app);
}

/// Marks a pending tray-initiated update check for the next webview mount.
fn queue_tray_check(state: &AppState) {
    state.pending_tray_check.store(true, Ordering::SeqCst);
}

/// Consumes and returns whether a tray-initiated update check is pending.
fn consume_tray_check(state: &AppState) -> bool {
    state.pending_tray_check.swap(false, Ordering::SeqCst)
}

/// Returns whether the recreated webview should immediately run a tray-requested
/// update check instead of hydrating cached results.
#[tauri::command]
pub(crate) fn take_pending_tray_check(state: State<'_, AppState>) -> bool {
    consume_tray_check(&state)
}

/// Applies a mascot icon color live to the system tray, Dock, and window icon.
pub(crate) fn apply_icon_color(app: &AppHandle, color: IconColor, dark_surface: bool) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        menu.dark_surface.store(dark_surface, Ordering::Relaxed);
    }
    let (tray_icon, as_template) = build_tray_icon(color, dark_surface);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if as_template {
            let _ = tray.set_icon_templated(Some(tray_icon));
        } else {
            let _ = tray.set_icon(Some(tray_icon));
        }
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_icon(build_window_icon(color, dark_surface));
    }
    crate::dock_icon::apply(app, color, dark_surface);
    crate::shortcut_icon::apply(color, dark_surface);
}

/// Returns the persisted mascot icon color key for the GUI frontend.
#[tauri::command]
pub(crate) fn get_icon_color() -> String {
    saved_icon_color().as_str().to_owned()
}

/// Persists a mascot icon color preference and updates the tray/Dock/window icons live.
#[tauri::command]
pub(crate) fn set_icon_color(
    color: String,
    dark_theme: bool,
    app: AppHandle,
) -> Result<String, String> {
    let parsed = IconColor::from_key(&color);
    let mut settings = gui_settings::load();
    settings.icon_color = Some(parsed.as_str().to_owned());
    gui_settings::save(&settings)?;
    apply_icon_color(&app, parsed, dark_theme);
    Ok(parsed.as_str().to_owned())
}

/// Shows, restores and focuses the main window, recreating it when needed.
pub(crate) fn show_main(app: &AppHandle) {
    crate::window::show_main(app);
}

/// Applies the saved window/taskbar icon to a recreated main window.
pub(crate) fn apply_window_icon(window: &tauri::WebviewWindow) {
    let dark_surface = window
        .app_handle()
        .try_state::<TrayMenu>()
        .is_none_or(|menu| menu.dark_surface.load(Ordering::Relaxed));
    let _ = window.set_icon(build_window_icon(saved_icon_color(), dark_surface));
}

/// Updates the title, tooltip and menu label with the offered update count.
pub(crate) fn set_count(app: &AppHandle, count: usize) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip(count)));
        let _ = tray.set_title(title(count).as_deref());
    }
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.check.set_text(check_label(count));
    }
}

#[cfg(test)]
mod tests {
    use chipacabra_core::brand::IconColor;

    use super::{
        build_tray_icon, build_window_icon, check_label, consume_tray_check, queue_tray_check,
        title, tooltip,
    };
    use crate::AppState;

    #[test]
    fn consumes_pending_tray_check_exactly_once() {
        let state = AppState::default();
        assert!(!consume_tray_check(&state));
        queue_tray_check(&state);
        assert!(consume_tray_check(&state));
        assert!(!consume_tray_check(&state));
    }

    #[test]
    fn formats_the_counter_in_menu_tooltip_and_title() {
        assert_eq!(check_label(0), "Check for updates");
        assert_eq!(check_label(1), "Check for updates (1 update)");
        assert_eq!(check_label(3), "Check for updates (3 updates)");
        assert_eq!(tooltip(0), "Chipacabra — up to date");
        assert_eq!(tooltip(1), "Chipacabra — 1 update available");
        assert_eq!(tooltip(2), "Chipacabra — 2 updates available");
        assert_eq!(title(0), None);
        assert_eq!(title(1).as_deref(), Some("1"));
        assert_eq!(title(12).as_deref(), Some("12"));
    }

    #[test]
    fn builds_crisp_tray_and_window_icons_for_every_preset() {
        let expected_tray_side = if cfg!(target_os = "macos") { 52 } else { 32 };
        for color in IconColor::ALL {
            let (tray, as_template) = build_tray_icon(color, true);
            assert_eq!(tray.width(), expected_tray_side);
            assert_eq!(tray.height(), expected_tray_side);
            let expected_template = cfg!(target_os = "macos") && color.is_monochrome();
            assert_eq!(as_template, expected_template);

            let win = build_window_icon(color, false);
            assert_eq!(win.width(), 128);
            assert_eq!(win.height(), 128);
        }
    }
}
