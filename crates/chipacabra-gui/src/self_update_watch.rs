//! Daily background check for Chipacabra desktop and `cpc` CLI updates.
//!
//! The GUI stays alive in the tray, so a background thread wakes once an hour
//! and checks whether 24 hours have passed since the last successful
//! self-update check. When the main window is open it emits [`CHECK_DUE_EVENT`]
//! so the webview refreshes the sidebar indicator and notifies once per newly
//! discovered version. When the window was destroyed to stay in the tray, the
//! same check runs in Rust, marks the check time and sends the native
//! notification without needing a live webview.

use std::sync::Mutex;
use std::time::Duration;

use chipacabra_core::gui_settings::{self, GuiSettings};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager as _};

/// Event telling the webview that a periodic self-update check is due.
pub(crate) const CHECK_DUE_EVENT: &str = "self-update-check-due";

/// Minimum time between successful self-update checks, in seconds (24 hours).
pub(crate) const CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;

/// How often the background thread wakes to see whether a check is due, in
/// seconds (one hour).
pub(crate) const WAKE_INTERVAL_SECS: u64 = 60 * 60;

/// Serializes notification bookkeeping so concurrent desktop and CLI checks do
/// not overwrite each other's stored notified versions.
static NOTIFY_LOCK: Mutex<()> = Mutex::new(());

/// Which updatable Chipacabra component a notification belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum UpdateComponent {
    /// The desktop GUI application.
    App,
    /// The installed `cpc` CLI executable.
    Cli,
}

/// Returns whether a check is due at `now` (Unix seconds).
///
/// A zero timestamp means no check has completed yet. A clock rollback
/// (`now < last_checked_at`) is treated as due once so the timestamp resets to
/// the current clock instead of suppressing checks until the old time catches
/// up.
pub(crate) fn check_due(last_checked_at: u64, now: u64) -> bool {
    last_checked_at == 0
        || now < last_checked_at
        || now.saturating_sub(last_checked_at) >= CHECK_INTERVAL_SECS
}

/// Returns whether `version` was already notified for `component`.
fn already_notified(settings: &GuiSettings, component: UpdateComponent, version: &str) -> bool {
    let stored = match component {
        UpdateComponent::App => settings.notified_gui_update_version.as_deref(),
        UpdateComponent::Cli => settings.notified_cli_update_version.as_deref(),
    };
    stored == Some(version)
}

/// Records `version` as notified for `component`.
fn mark_notified(settings: &mut GuiSettings, component: UpdateComponent, version: &str) {
    let slot = match component {
        UpdateComponent::App => &mut settings.notified_gui_update_version,
        UpdateComponent::Cli => &mut settings.notified_cli_update_version,
    };
    *slot = Some(version.to_owned());
}

/// Shows a native notification once per component version.
fn notify_once(
    component: UpdateComponent,
    version: &str,
    title: &str,
    body: &str,
) -> Result<bool, String> {
    if version.trim().is_empty() {
        return Ok(false);
    }
    let _guard = NOTIFY_LOCK
        .lock()
        .map_err(|_| "notification lock is poisoned".to_owned())?;
    let mut settings = gui_settings::load();
    if already_notified(&settings, component, version) {
        return Ok(false);
    }
    mark_notified(&mut settings, component, version);
    gui_settings::save(&settings)?;
    let _ = crate::notify::send(title, body);
    Ok(true)
}

/// Notifies about a newly discovered Chipacabra component update, at most once
/// per version.
#[tauri::command]
pub(crate) async fn notify_self_update(
    component: UpdateComponent,
    version: String,
    title: String,
    body: String,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || notify_once(component, &version, &title, &body))
        .await
        .map_err(|error| format!("notification task failed: {error}"))?
}

/// Emits [`CHECK_DUE_EVENT`] when the 24-hour interval has elapsed.
pub(crate) fn emit_if_due(app: &AppHandle) {
    if is_due(app) {
        let _ = app.emit(CHECK_DUE_EVENT, ());
    }
}

/// Returns whether the daily self-update check is due.
fn is_due(app: &AppHandle) -> bool {
    app.try_state::<crate::AppState>()
        .is_some_and(|state| state.self_update_due(chipacabra_core::state::now_unix()))
}

/// Wakes the watcher: emits to a live webview or checks in Rust while in the tray.
pub(crate) fn wake(app: &AppHandle) {
    if !is_due(app) {
        return;
    }
    if app
        .get_webview_window(crate::window::MAIN_WINDOW_LABEL)
        .is_some()
    {
        let _ = app.emit(CHECK_DUE_EVENT, ());
    } else {
        run_background_check(app);
    }
}

/// Runs the desktop and CLI self-update checks without a webview.
fn run_background_check(app: &AppHandle) {
    let desktop = tauri::async_runtime::block_on(crate::self_update_cmd::check_desktop_update(app));
    match desktop {
        Ok(update) => {
            if let Some(state) = app.try_state::<crate::AppState>() {
                state.mark_self_update_checked(chipacabra_core::state::now_unix());
            }
            if let Some(update) = update {
                let version = update.version();
                let body = notification_body(
                    UpdateComponent::App,
                    version,
                    sys_locale::get_locale().as_deref(),
                );
                let _ = notify_once(UpdateComponent::App, version, "Chipacabra", &body);
            }
        }
        Err(error) => {
            eprintln!("chipacabra-gui: background self-update check failed: {error}");
        }
    }
    match crate::self_update_cmd::check_cli_update() {
        Ok(Some(update)) => {
            let version = update.version();
            let body = notification_body(
                UpdateComponent::Cli,
                version,
                sys_locale::get_locale().as_deref(),
            );
            let _ = notify_once(UpdateComponent::Cli, version, "Chipacabra", &body);
        }
        Ok(None) => {}
        Err(error) => {
            eprintln!("chipacabra-gui: background CLI update check failed: {error}");
        }
    }
}

/// GUI notification catalogs embedded so tray checks follow the same copy.
const GUI_CATALOGS: [(&str, &str); 4] = [
    ("en", include_str!("../../../locales/gui/en.json")),
    ("ru", include_str!("../../../locales/gui/ru.json")),
    ("zh", include_str!("../../../locales/gui/zh.json")),
    ("es", include_str!("../../../locales/gui/es.json")),
];

/// Builds the background notification body in the system locale.
fn notification_body(component: UpdateComponent, version: &str, locale: Option<&str>) -> String {
    let tag = locale.unwrap_or_default().to_ascii_lowercase();
    let language = ["ru", "zh", "es"]
        .into_iter()
        .find(|prefix| tag.starts_with(prefix))
        .unwrap_or("en");
    let key = match component {
        UpdateComponent::App => "notify.selfUpdateBody",
        UpdateComponent::Cli => "notify.cliUpdateBody",
    };
    let template = GUI_CATALOGS
        .iter()
        .find(|(code, _)| *code == language)
        .and_then(|(_, source)| serde_json::from_str::<serde_json::Value>(source).ok())
        .and_then(|catalog| {
            catalog
                .get(key)
                .and_then(|value| value.as_str())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    template.replace("{version}", version)
}

/// Starts the background thread that wakes hourly to trigger due checks.
pub(crate) fn spawn(app: AppHandle) {
    let _ = std::thread::Builder::new()
        .name("chipacabra-self-update".to_owned())
        .spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(WAKE_INTERVAL_SECS));
                wake(&app);
            }
        });
}

impl crate::AppState {
    /// Records the Unix time of a successful self-update check.
    pub(crate) fn mark_self_update_checked(&self, now: u64) {
        self.self_update_checked_at
            .store(now, std::sync::atomic::Ordering::Relaxed);
    }

    /// Returns whether the daily self-update check is due.
    pub(crate) fn self_update_due(&self, now: u64) -> bool {
        check_due(
            self.self_update_checked_at
                .load(std::sync::atomic::Ordering::Relaxed),
            now,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{UpdateComponent, already_notified, check_due, mark_notified, notification_body};
    use chipacabra_core::gui_settings::GuiSettings;

    #[test]
    fn localizes_background_self_update_notifications_from_gui_catalogs() {
        let catalogs = [
            ("en-US", include_str!("../../../locales/gui/en.json")),
            ("ru-RU", include_str!("../../../locales/gui/ru.json")),
            ("zh-CN", include_str!("../../../locales/gui/zh.json")),
            ("es-ES", include_str!("../../../locales/gui/es.json")),
        ];
        for (locale, source) in catalogs {
            let catalog: serde_json::Value =
                serde_json::from_str(source).expect("GUI catalog parses");
            for (component, key) in [
                (UpdateComponent::App, "notify.selfUpdateBody"),
                (UpdateComponent::Cli, "notify.cliUpdateBody"),
            ] {
                let template = catalog[key].as_str().expect("notification template exists");
                let expected = template.replace("{version}", "0.28.0");
                assert_eq!(
                    notification_body(component, "0.28.0", Some(locale)),
                    expected,
                    "{locale} {key}"
                );
            }
        }
        let english = "cpc CLI update available: v0.28.0.";
        assert_eq!(
            notification_body(UpdateComponent::Cli, "0.28.0", None),
            english
        );
        assert_eq!(
            notification_body(UpdateComponent::App, "0.28.0", Some("de-DE")),
            "Update available: v0.28.0. Open Chipacabra to install it."
        );
    }

    #[test]
    fn checks_once_a_day_and_recovers_from_clock_rollbacks() {
        assert!(check_due(0, 1_000));
        assert!(!check_due(1_000, 1_000));
        assert!(!check_due(1_000, 1_000 + super::CHECK_INTERVAL_SECS - 1));
        assert!(check_due(1_000, 1_000 + super::CHECK_INTERVAL_SECS));
        assert!(check_due(1_000, 500));
    }

    #[test]
    fn tracks_notified_versions_separately_for_app_and_cli() {
        let mut settings = GuiSettings::default();
        assert!(!already_notified(&settings, UpdateComponent::App, "0.25.0"));

        mark_notified(&mut settings, UpdateComponent::App, "0.25.0");
        assert!(already_notified(&settings, UpdateComponent::App, "0.25.0"));
        assert!(!already_notified(&settings, UpdateComponent::App, "0.26.0"));
        assert!(!already_notified(&settings, UpdateComponent::Cli, "0.25.0"));

        mark_notified(&mut settings, UpdateComponent::Cli, "0.25.0");
        mark_notified(&mut settings, UpdateComponent::App, "0.26.0");
        assert!(already_notified(&settings, UpdateComponent::App, "0.26.0"));
        assert!(already_notified(&settings, UpdateComponent::Cli, "0.25.0"));
    }
}
