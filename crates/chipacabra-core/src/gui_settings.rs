//! Local GUI preferences that are not synchronized between machines.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Machine-local GUI and TUI preferences.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuiSettings {
    /// Private GitHub Gist used for profile sync, when enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gist_id: Option<String>,
    /// Summary of the last successful Gist synchronization.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sync: Option<LastSync>,
    /// Preferred TUI color theme (`terminal`, `one-dark`, `one-light`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tui_theme: Option<String>,
    /// Preferred TUI language (`system`, `en`, `ru`, `zh`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tui_language: Option<String>,
    /// Whether mouse capture is enabled in the TUI (defaults to `true`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tui_mouse: Option<bool>,
    /// Preferred mascot icon color preset (`auto`, `mint`, `coral`, `blue`, `mono`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<String>,
    /// Last recorded version of the installed desktop GUI, used by CLI/TUI
    /// full self-update checks when the platform has no bundle metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gui_version: Option<String>,
    /// Desktop app version the user has already been notified about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notified_gui_update_version: Option<String>,
    /// `cpc` CLI version the user has already been notified about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notified_cli_update_version: Option<String>,
    /// Preferred AUR helper (`paru`, `yay` or `pikaur`) on Arch Linux.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aur_helper: Option<String>,
    /// Bundled macOS GUI executable capable of `--notify <title> <body>` so CLI
    /// notifications carry the Chipacabra application icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macos_notify_helper: Option<String>,
    /// Persisted update list grouping mode (`flat` or `provider`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updates_group_mode: Option<String>,
    /// Selected provider ids for the update/application view filter; empty means all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_filter: Vec<String>,
    /// Provider groups collapsed in the update list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub collapsed_providers: Vec<String>,
    /// Local policy: providers whose pending updates are excluded from bulk updates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignored_providers: Vec<String>,
    /// Close the window into the system tray instead of exiting (default `false`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub close_to_tray: bool,
    /// Minimize the window into the system tray (default `false`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub minimize_to_tray: bool,
    /// Last active GUI section (`updates`, `system`, `apps`, `cleanup`, `activity`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_gui_tab: Option<String>,
}

/// Returns whether a boolean setting is at its default `false` value.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde skip_serializing_if requires a &bool predicate"
)]
fn is_false(value: &bool) -> bool {
    !*value
}

impl GuiSettings {
    /// Whether `provider` is ignored for bulk update selection.
    #[must_use]
    pub fn provider_ignored(&self, provider: &str) -> bool {
        let wanted = provider.trim();
        self.ignored_providers
            .iter()
            .any(|ignored| ignored.trim().eq_ignore_ascii_case(wanted))
    }

    /// Returns the ignored provider ids trimmed, lowercased, sorted and deduplicated.
    #[must_use]
    pub fn ignored_provider_list(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .ignored_providers
            .iter()
            .map(|provider| provider.trim().to_ascii_lowercase())
            .filter(|provider| !provider.is_empty())
            .collect();
        list.sort();
        list.dedup();
        list
    }
}

/// Summary of one completed Gist synchronization stored locally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastSync {
    /// Unix timestamp of the sync.
    pub at: u64,
    /// Rules added to the local profile.
    pub added: usize,
    /// Rules changed locally.
    pub updated: usize,
    /// Rules removed locally.
    pub removed: usize,
    /// Total rules after merging.
    pub rules: usize,
}

/// Path of the local GUI settings file.
pub fn path() -> PathBuf {
    if let Some(override_path) = std::env::var_os("CHIPACABRA_GUI_SETTINGS") {
        return PathBuf::from(override_path);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library/Application Support/dev.chipacabra.gui/gui-settings.json");
        }
    }
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata)
                .join("dev.chipacabra.gui")
                .join("gui-settings.json");
        }
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(config).join("chipacabra/gui-settings.json");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config/chipacabra/gui-settings.json");
        }
    }
    crate::cache::cache_dir().join("gui-settings.json")
}

/// Loads local settings, returning defaults when the file is absent or invalid.
pub fn load() -> GuiSettings {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Saves local settings atomically via a temporary file.
///
/// # Errors
/// Returns a message when the directory or file cannot be written.
pub fn save(settings: &GuiSettings) -> Result<(), String> {
    let path = path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("cannot serialize GUI settings: {error}"))?;
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&tmp, text)
        .map_err(|error| format!("cannot write {}: {error}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    if cfg!(windows) && path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    std::fs::rename(&tmp, &path)
        .map_err(|error| format!("cannot replace {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::GuiSettings;

    #[test]
    fn round_trips_gist_id_json() {
        let settings = GuiSettings {
            gist_id: Some("abc123".to_owned()),
            last_sync: Some(super::LastSync {
                at: 42,
                added: 1,
                updated: 2,
                removed: 3,
                rules: 4,
            }),
            ..GuiSettings::default()
        };
        let json = serde_json::to_string(&settings).expect("serializes");
        assert_eq!(
            json,
            r#"{"gistId":"abc123","lastSync":{"at":42,"added":1,"updated":2,"removed":3,"rules":4}}"#
        );
        assert_eq!(
            serde_json::from_str::<GuiSettings>(&json).expect("parses"),
            settings
        );
        let empty: GuiSettings = serde_json::from_str("{}").expect("empty parses");
        assert_eq!(empty.gist_id, None);
        assert_eq!(empty.icon_color, None);

        let with_icon = GuiSettings {
            icon_color: Some("coral".to_owned()),
            ..GuiSettings::default()
        };
        let icon_json = serde_json::to_string(&with_icon).expect("serializes icon color");
        assert_eq!(icon_json, r#"{"iconColor":"coral"}"#);
        assert_eq!(
            serde_json::from_str::<GuiSettings>(&icon_json).expect("parses icon color"),
            with_icon
        );

        let with_notifications = GuiSettings {
            notified_gui_update_version: Some("0.25.0".to_owned()),
            notified_cli_update_version: Some("0.24.6".to_owned()),
            ..GuiSettings::default()
        };
        let notified_json =
            serde_json::to_string(&with_notifications).expect("serializes notified versions");
        assert_eq!(
            notified_json,
            r#"{"notifiedGuiUpdateVersion":"0.25.0","notifiedCliUpdateVersion":"0.24.6"}"#
        );
        assert_eq!(
            serde_json::from_str::<GuiSettings>(&notified_json).expect("parses notified versions"),
            with_notifications
        );
    }

    #[test]
    fn defaults_to_closing_and_minimizing_normally_and_round_trips_tray_flags() {
        let empty: GuiSettings = serde_json::from_str("{}").expect("empty settings parse");
        assert!(!empty.close_to_tray);
        assert!(!empty.minimize_to_tray);

        let defaults = serde_json::to_string(&GuiSettings::default()).expect("defaults serialize");
        assert_eq!(defaults, "{}");

        let settings = GuiSettings {
            close_to_tray: true,
            minimize_to_tray: true,
            ..GuiSettings::default()
        };
        let json = serde_json::to_string(&settings).expect("tray flags serialize");
        assert_eq!(json, r#"{"closeToTray":true,"minimizeToTray":true}"#);
        assert_eq!(
            serde_json::from_str::<GuiSettings>(&json).expect("tray flags parse"),
            settings
        );

        let close_only = GuiSettings {
            close_to_tray: true,
            ..GuiSettings::default()
        };
        assert_eq!(
            serde_json::to_string(&close_only).expect("close flag serializes"),
            r#"{"closeToTray":true}"#
        );
    }

    #[test]
    fn round_trips_view_settings_and_matches_ignored_providers() {
        let settings = GuiSettings {
            updates_group_mode: Some("provider".to_owned()),
            provider_filter: vec!["brew".to_owned(), "gem".to_owned()],
            collapsed_providers: vec!["winget".to_owned()],
            ignored_providers: vec!["gem".to_owned(), " NPM ".to_owned(), "gem".to_owned()],
            ..GuiSettings::default()
        };
        let json = serde_json::to_string(&settings).expect("serializes view settings");
        assert_eq!(
            serde_json::from_str::<GuiSettings>(&json).expect("parses view settings"),
            settings
        );
        assert!(settings.provider_ignored("gem"));
        assert!(settings.provider_ignored("npm"));
        assert!(!settings.provider_ignored("brew"));
        assert_eq!(
            settings.ignored_provider_list(),
            vec!["gem".to_owned(), "npm".to_owned()]
        );
        let empty: GuiSettings = serde_json::from_str("{}").expect("empty settings parse");
        assert_eq!(empty.provider_filter, Vec::<String>::new());
        assert_eq!(empty.ignored_providers, Vec::<String>::new());
    }
}
