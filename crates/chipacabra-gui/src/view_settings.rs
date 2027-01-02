//! Persisted update-view preferences shared by the GUI and TUI.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Persisted grouping/filter/ignore preferences for update and application views.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ViewSettings {
    /// Update list grouping mode: `flat` or `provider`.
    #[serde(default)]
    pub(crate) group_mode: String,
    /// Selected provider ids for the source filter; empty means all providers.
    #[serde(default)]
    pub(crate) provider_filter: Vec<String>,
    /// Collapsed provider groups in the grouped update view.
    #[serde(default)]
    pub(crate) collapsed_providers: Vec<String>,
    /// Providers excluded from bulk update selection.
    #[serde(default)]
    pub(crate) ignored_providers: Vec<String>,
    /// Last active workspace section.
    #[serde(default)]
    pub(crate) active_tab: String,
}

impl ViewSettings {
    /// Normalizes provider lists and validates the grouping mode.
    pub(crate) fn normalized(mut self) -> Self {
        self.group_mode = if self.group_mode == "provider" {
            "provider".to_owned()
        } else {
            "flat".to_owned()
        };
        self.provider_filter = normalize_providers(self.provider_filter);
        self.collapsed_providers = normalize_providers(self.collapsed_providers);
        self.ignored_providers = normalize_providers(self.ignored_providers);
        self.active_tab = normalize_tab(&self.active_tab);
        self
    }
}

/// Returns a known workspace section or the default `updates`.
fn normalize_tab(value: &str) -> String {
    match value {
        "updates" | "system" | "apps" | "startup" | "cleanup" | "activity" => value.to_owned(),
        _ => "updates".to_owned(),
    }
}

/// Trims, lowercases, sorts and deduplicates provider ids.
fn normalize_providers(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Loads persisted view settings from local GUI settings.
#[tauri::command]
pub(crate) fn load_view_settings() -> ViewSettings {
    let settings = chipacabra_core::gui_settings::load();
    ViewSettings {
        group_mode: settings
            .updates_group_mode
            .unwrap_or_else(|| "flat".to_owned()),
        provider_filter: settings.provider_filter,
        collapsed_providers: settings.collapsed_providers,
        ignored_providers: settings.ignored_providers,
        active_tab: settings
            .last_gui_tab
            .unwrap_or_else(|| "updates".to_owned()),
    }
    .normalized()
}

/// Persists view settings while preserving all other local settings.
#[tauri::command]
pub(crate) fn save_view_settings(view: ViewSettings) -> Result<ViewSettings, String> {
    let keep_tab = view.active_tab == "settings";
    let view = view.normalized();
    let mut settings = chipacabra_core::gui_settings::load();
    settings.updates_group_mode = Some(view.group_mode.clone());
    settings.provider_filter.clone_from(&view.provider_filter);
    settings
        .collapsed_providers
        .clone_from(&view.collapsed_providers);
    settings
        .ignored_providers
        .clone_from(&view.ignored_providers);
    if !keep_tab {
        settings.last_gui_tab = Some(view.active_tab.clone());
    }
    chipacabra_core::gui_settings::save(&settings)?;
    Ok(view)
}

#[cfg(test)]
mod tests {
    use super::ViewSettings;

    #[test]
    fn normalizes_provider_lists_and_group_mode() {
        let view = ViewSettings {
            group_mode: "weird".to_owned(),
            provider_filter: vec![" Gem ".to_owned(), "brew".to_owned(), "gem".to_owned()],
            collapsed_providers: vec!["  ".to_owned(), "Winget".to_owned()],
            ignored_providers: vec!["NPM".to_owned(), "npm".to_owned()],
            active_tab: "bogus".to_owned(),
        }
        .normalized();
        assert_eq!(view.group_mode, "flat");
        assert_eq!(view.active_tab, "updates");
        assert_eq!(
            view.provider_filter,
            vec!["brew".to_owned(), "gem".to_owned()]
        );
        assert_eq!(view.collapsed_providers, vec!["winget".to_owned()]);
        assert_eq!(view.ignored_providers, vec!["npm".to_owned()]);
    }

    #[test]
    fn keeps_provider_group_mode() {
        let view = ViewSettings {
            group_mode: "provider".to_owned(),
            active_tab: "apps".to_owned(),
            ..ViewSettings::default()
        }
        .normalized();
        assert_eq!(view.group_mode, "provider");
        assert_eq!(view.active_tab, "apps");
    }
}
