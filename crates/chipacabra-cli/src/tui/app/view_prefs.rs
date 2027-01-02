//! Persistent view preferences and ignored-source helpers for the TUI.

use std::collections::BTreeSet;

use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::state::HistoryEntry;

use super::rows::{AppRow, UpdateRow};
use super::{App, rows};
use crate::tui::model::{GroupMode, Section};

impl App {
    pub(in crate::tui) fn updates_visible(&self) -> Vec<UpdateRow> {
        rows::update_rows(
            &self.results,
            &self.filter.text,
            &self.provider_filters,
            &self.ignored_providers,
            self.group_mode,
            &self.collapsed_groups,
            self.section,
            self.filter.sort,
        )
    }

    pub(in crate::tui) fn apps_visible(&self) -> Vec<AppRow> {
        rows::app_rows(
            &self.results,
            &self.filter.text,
            self.apps_sub_tab,
            &self.provider_filters,
            self.prefs.locale,
        )
    }

    pub(in crate::tui) fn leftovers_visible(&self) -> Vec<&chipacabra_core::leftovers::Leftover> {
        rows::leftover_rows(&self.results, &self.filter.text, self.prefs.locale)
    }

    pub(in crate::tui) fn actions_visible(&self) -> Vec<&MaintenanceAction> {
        rows::action_rows(
            &self.maintenance_actions,
            &self.filter.text,
            self.prefs.locale,
        )
    }

    pub(in crate::tui) fn history_visible(&self) -> Vec<&HistoryEntry> {
        rows::history_rows(&self.history, &self.filter.text, self.prefs.locale)
    }

    pub(in crate::tui) fn ignored_providers(&self) -> &BTreeSet<String> {
        &self.ignored_providers
    }

    pub(in crate::tui) fn is_provider_ignored(&self, provider: &str) -> bool {
        self.ignored_providers
            .contains(&provider.trim().to_ascii_lowercase())
    }

    /// All provider ids known from the latest check or saved view settings.
    pub(in crate::tui) fn all_provider_ids(&self) -> Vec<String> {
        let mut providers: BTreeSet<String> = self.ignored_providers.clone();
        for filter in &self.provider_filters {
            if filter != super::NO_SOURCE_PROVIDER {
                providers.insert(filter.trim().to_ascii_lowercase());
            }
        }
        for update in self.results.updates.iter().chain(&self.results.skipped) {
            providers.insert(update.provider.trim().to_ascii_lowercase());
        }
        for item in &self.results.up_to_date {
            providers.insert(item.provider.trim().to_ascii_lowercase());
        }
        providers.remove("");
        providers.into_iter().collect()
    }

    /// Toggles whether `provider` is excluded from bulk updates, persisting settings.
    pub(in crate::tui) fn toggle_ignored_provider(&mut self, provider: &str) {
        let key = provider.trim().to_ascii_lowercase();
        if key.is_empty() {
            return;
        }
        if !self.ignored_providers.remove(&key) {
            self.ignored_providers.insert(key.clone());
        }
        self.save_view_preferences();
        self.clamp_cursor();
    }

    /// Number of offered updates in the current section hidden under ignored sources.
    pub(in crate::tui) fn ignored_update_count(&self) -> usize {
        self.results
            .updates
            .iter()
            .filter(|update| {
                self.is_provider_ignored(&update.provider)
                    && match self.section {
                        Section::Updates => !update.is_system(),
                        Section::System => update.is_system(),
                        _ => false,
                    }
            })
            .count()
    }

    /// Persists grouping, multi-provider filter, ignored sources and collapsed provider groups.
    pub(in crate::tui) fn save_view_preferences(&self) {
        if !self.workers_enabled() {
            return;
        }
        let mut settings = chipacabra_core::gui_settings::load();
        settings.updates_group_mode = Some(
            match self.group_mode {
                GroupMode::Flat => "flat",
                GroupMode::ByProvider => "provider",
            }
            .to_owned(),
        );
        settings.provider_filter = self.provider_filters.iter().cloned().collect();
        settings.ignored_providers = self.ignored_providers.iter().cloned().collect();
        settings.collapsed_providers = self
            .collapsed_groups
            .iter()
            .filter_map(|key| key.strip_prefix("provider:").map(str::to_owned))
            .collect();
        let _ = chipacabra_core::gui_settings::save(&settings);
    }
}
