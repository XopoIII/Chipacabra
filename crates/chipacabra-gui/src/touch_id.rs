//! macOS Touch ID configuration for administrator prompts.

use serde::Serialize;

/// Whether Touch ID is available and enabled for `sudo`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TouchIdStatusView {
    /// Whether this Mac has enrolled Touch ID hardware.
    pub(crate) available: bool,
    /// Whether `pam_tid.so` is enabled in `/etc/pam.d/sudo_local`.
    pub(crate) enabled: bool,
    /// Whether this process currently has macOS Full Disk Access.
    pub(crate) has_full_disk_access: bool,
    /// Safe one-line Terminal command that enables `pam_tid.so` in `sudo_local`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) terminal_command: Option<String>,
}

#[cfg(target_os = "macos")]
impl TouchIdStatusView {
    fn from_core(status: chipacabra_core::privilege::TouchIdStatus) -> Self {
        Self {
            available: status.available,
            enabled: status.enabled,
            has_full_disk_access: chipacabra_core::privilege::has_full_disk_access(),
            terminal_command: status
                .available
                .then(|| chipacabra_core::privilege::touch_id_terminal_command().to_owned()),
        }
    }
}

#[cfg(not(target_os = "macos"))]
impl TouchIdStatusView {
    fn unavailable() -> Self {
        Self {
            available: false,
            enabled: false,
            has_full_disk_access: false,
            terminal_command: None,
        }
    }
}

/// Reports Touch ID availability and sudo configuration.
#[tauri::command]
pub(crate) fn touch_id_status() -> TouchIdStatusView {
    #[cfg(target_os = "macos")]
    {
        TouchIdStatusView::from_core(chipacabra_core::privilege::touch_id_status())
    }
    #[cfg(not(target_os = "macos"))]
    {
        TouchIdStatusView::unavailable()
    }
}

/// Opens the macOS Full Disk Access privacy pane.
#[tauri::command]
pub(crate) fn open_full_disk_access_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("cannot open Full Disk Access settings: {error}"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("Full Disk Access settings are only available on macOS".to_owned())
    }
}

/// Enables Touch ID for `sudo` with one administrator prompt.
#[tauri::command]
pub(crate) async fn enable_touch_id() -> Result<TouchIdStatusView, String> {
    #[cfg(target_os = "macos")]
    {
        tauri::async_runtime::spawn_blocking(|| {
            chipacabra_core::privilege::enable_touch_id()
                .map(TouchIdStatusView::from_core)
                .map_err(|error| error.to_string())
        })
        .await
        .map_err(|error| format!("Touch ID task failed: {error}"))?
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("Touch ID is only available on macOS".to_owned())
    }
}
