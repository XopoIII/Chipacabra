//! Navigation, selection, provider filtering, grouping and search helpers.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::keys::edit_text_input;
use super::rows::UpdateRow;
use super::{App, action_key};
use crate::tui::model::{AppsSubTab, CleanupSubTab, Section};

impl App {
    /// Number of visible rows in the current section.
    pub(super) fn visible_len(&self) -> usize {
        self.visible_len_state()
    }

    /// Implementation of [`App::visible_len`] used by child modules.
    pub(super) fn visible_len_state(&self) -> usize {
        match self.section {
            Section::Updates | Section::System => self.updates_visible().len(),
            Section::Apps => self.apps_visible().len(),
            Section::Startup => self.startup_visible_count(),
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.leftovers_visible().len(),
                CleanupSubTab::Maintenance => self.actions_visible().len(),
            },
            Section::Activity => self.history_visible().len(),
        }
    }

    /// Number of selected rows in the current section.
    pub(in crate::tui) fn selected_count(&self) -> usize {
        match self.section {
            Section::Updates | Section::System => self.active_selected_keys().len(),
            Section::Apps => self.selected_apps.len(),
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.leftover_selected.len(),
                CleanupSubTab::Maintenance => self.action_selected.len(),
            },
            Section::Startup | Section::Activity => 0,
        }
    }

    /// Selected active update keys.
    pub(super) fn active_selected_keys(&self) -> Vec<String> {
        self.update_selected
            .iter()
            .filter(|key| {
                self.results.updates.iter().any(|update| {
                    chipacabra_app::update_key(update) == **key
                        && super::update_in_section(update, self.section)
                })
            })
            .cloned()
            .collect()
    }

    /// Whether a key is selected in the given section.
    pub(in crate::tui) fn is_selected(&self, section: Section, key: &str) -> bool {
        match section {
            Section::Updates | Section::System => self.update_selected.contains(key),
            Section::Apps => self.selected_apps.contains(key),
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.leftover_selected.contains(key),
                CleanupSubTab::Maintenance => self.action_selected.contains(key),
            },
            Section::Startup | Section::Activity => false,
        }
    }

    /// Moves the current section cursor.
    pub(super) fn move_cursor(&mut self, delta: isize) {
        let len = self.visible_len();
        let Some(last) = len.checked_sub(1) else {
            self.cursors[self.section_index()] = 0;
            return;
        };
        let cursor = self.cursors[self.section_index()];
        let next = cursor.saturating_add_signed(delta).min(last);
        if next != cursor {
            self.cursors[self.section_index()] = next;
            self.inspector.scroll = 0;
            self.request_preflight_for_current();
        }
    }

    /// Sets the current section cursor directly (used by Home/End and mouse clicks).
    pub(super) fn set_cursor(&mut self, index: usize) {
        let len = self.visible_len();
        let next = if len == 0 { 0 } else { index.min(len - 1) };
        if self.cursors[self.section_index()] != next {
            self.cursors[self.section_index()] = next;
            self.inspector.scroll = 0;
            self.request_preflight_for_current();
        }
    }

    /// Clamps the current cursor after rows change and drops hidden selections.
    pub(super) fn clamp_cursor(&mut self) {
        self.prune_selections();
        let len = self.visible_len();
        let index = self.section_index();
        if len == 0 {
            self.cursors[index] = 0;
        } else {
            self.cursors[index] = self.cursors[index].min(len - 1);
        }
    }

    /// Drops selections that no longer correspond to visible selectable rows.
    fn prune_selections(&mut self) {
        match self.section {
            Section::Updates | Section::System => {
                let visible: Vec<String> = self
                    .updates_visible()
                    .into_iter()
                    .filter_map(|row| match row {
                        UpdateRow::Active(index) | UpdateRow::WslUpdate(index) => self
                            .results
                            .updates
                            .get(index)
                            .map(chipacabra_app::update_key),
                        _ => None,
                    })
                    .collect();
                self.update_selected.retain(|key| visible.contains(key));
            }
            Section::Apps => {
                let visible: Vec<String> = self
                    .apps_visible()
                    .into_iter()
                    .filter_map(|row| row.key)
                    .collect();
                self.selected_apps.retain(|key| visible.contains(key));
            }
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => {
                    let visible: Vec<String> = self
                        .leftovers_visible()
                        .into_iter()
                        .map(|item| item.id.clone())
                        .collect();
                    self.leftover_selected.retain(|key| visible.contains(key));
                }
                CleanupSubTab::Maintenance => {
                    let visible: Vec<String> =
                        self.actions_visible().into_iter().map(action_key).collect();
                    self.action_selected.retain(|key| visible.contains(key));
                }
            },
            Section::Startup | Section::Activity => {}
        }
    }

    /// Switches the Apps sub-tab, resets inspector scroll and clears incompatible single filters.
    pub(super) fn set_apps_sub_tab(&mut self, tab: AppsSubTab) {
        self.apps_sub_tab = tab;
        self.inspector.scroll = 0;
        self.reconcile_apps_provider_filter();
        self.clamp_cursor();
    }

    /// Selects an Apps sub-tab compatible with the active provider filter set.
    pub(super) fn reconcile_apps_subtab_with_filter(&mut self) {
        if self.provider_filters.is_empty() {
            return;
        }
        let only_wsl_or_sys = self
            .provider_filters
            .iter()
            .all(|p| p == "wsl" || p == "linux");
        let only_unmanaged = self
            .provider_filters
            .iter()
            .all(|p| p == super::rows::NO_SOURCE_PROVIDER);
        let only_host = self
            .provider_filters
            .iter()
            .all(|p| p != "wsl" && p != "linux" && p != super::rows::NO_SOURCE_PROVIDER);

        if only_wsl_or_sys && !matches!(self.apps_sub_tab, AppsSubTab::All | AppsSubTab::Wsl) {
            self.apps_sub_tab = AppsSubTab::Wsl;
        } else if only_unmanaged
            && !matches!(self.apps_sub_tab, AppsSubTab::All | AppsSubTab::Unmanaged)
        {
            self.apps_sub_tab = AppsSubTab::Unmanaged;
        } else if only_host && matches!(self.apps_sub_tab, AppsSubTab::Wsl | AppsSubTab::Unmanaged)
        {
            self.apps_sub_tab = AppsSubTab::All;
        }
    }

    /// Clears provider filters that cannot match the selected Apps sub-tab.
    fn reconcile_apps_provider_filter(&mut self) {
        if self.provider_filters.is_empty() {
            return;
        }
        let any_matches = match self.apps_sub_tab {
            AppsSubTab::All => true,
            AppsSubTab::UpToDate => self
                .provider_filters
                .iter()
                .any(|p| p != "wsl" && p != super::rows::NO_SOURCE_PROVIDER),
            AppsSubTab::Wsl => self
                .provider_filters
                .iter()
                .any(|p| p == "wsl" || p == "linux"),
            AppsSubTab::Unmanaged => self
                .provider_filters
                .contains(super::rows::NO_SOURCE_PROVIDER),
        };
        if !any_matches {
            self.provider_filters.clear();
            self.save_view_preferences();
        }
    }

    /// Toggles Flat vs By-provider grouping in Updates and System.
    pub(super) fn toggle_group_mode(&mut self) {
        if matches!(self.section, Section::Updates | Section::System) {
            self.group_mode = self.group_mode.toggle();
            self.save_view_preferences();
            self.clamp_cursor();
        }
    }

    /// Toggles collapse state if the current update row is a group header.
    pub(super) fn toggle_current_group(&mut self) -> bool {
        if !matches!(self.section, Section::Updates | Section::System) {
            return false;
        }
        let visible = self.updates_visible();
        let Some(row) = visible.get(self.cursor()) else {
            return false;
        };
        let Some(key) = row.group_key() else {
            return false;
        };
        if !self.collapsed_groups.remove(&key) {
            self.collapsed_groups.insert(key);
        }
        self.save_view_preferences();
        self.clamp_cursor();
        true
    }

    /// Whether a WSL update uses `pacman` (which updates per-distro, not per-package).
    pub(in crate::tui) fn is_wsl_pacman(update: &chipacabra_core::model::AppUpdate) -> bool {
        update.scope.wsl_distro().is_some()
            && (update.provider == "pacman" || update.source.as_deref() == Some("pacman"))
    }

    /// Toggles the row under the cursor.
    pub(super) fn toggle_current(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let cursor = self.cursor();
        match self.section {
            Section::Updates | Section::System => {
                if self.toggle_current_group() {
                    return;
                }
                let visible = self.updates_visible();
                let index = match visible.get(cursor) {
                    Some(UpdateRow::Active(index) | UpdateRow::WslUpdate(index)) => Some(*index),
                    _ => None,
                };
                if let Some(index) = index
                    && let Some(update) = self.results.updates.get(index)
                {
                    if update.is_pending_reboot() {
                        self.set_status("already installed — restart your computer to finish");
                        return;
                    }
                    if Self::is_wsl_pacman(update) {
                        self.set_status("WSL pacman updates run together per distribution — select the distro header and press u");
                        return;
                    }
                    let key = chipacabra_app::update_key(update);
                    if !self.update_selected.remove(&key) {
                        self.update_selected.insert(key);
                    }
                }
            }
            Section::Apps => {
                if let Some(row) = self.apps_visible().get(cursor)
                    && let Some(key) = &row.key
                    && !self.selected_apps.remove(key)
                {
                    self.selected_apps.insert(key.clone());
                }
            }
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => {
                    let id = self
                        .leftovers_visible()
                        .get(cursor)
                        .map(|item| item.id.clone());
                    if let Some(id) = id
                        && !self.leftover_selected.remove(&id)
                    {
                        self.leftover_selected.insert(id);
                    }
                }
                CleanupSubTab::Maintenance => {
                    if let Some(action) = self.actions_visible().get(cursor).copied() {
                        let key = action_key(action);
                        if !self.action_selected.remove(&key) {
                            self.action_selected.insert(key);
                        }
                    }
                }
            },
            Section::Startup | Section::Activity => {}
        }
    }

    /// Toggles all visible selectable rows.
    pub(super) fn toggle_all_visible(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        match self.section {
            Section::Updates | Section::System => {
                let keys: Vec<String> = self
                    .updates_visible()
                    .into_iter()
                    .filter_map(|row| match row {
                        UpdateRow::Active(index) | UpdateRow::WslUpdate(index) => self
                            .results
                            .updates
                            .get(index)
                            .filter(|update| {
                                !update.is_pending_reboot()
                                    && !update.is_dependency_only()
                                    && !Self::is_wsl_pacman(update)
                                    && !self.is_provider_ignored(&update.provider)
                            })
                            .map(chipacabra_app::update_key),
                        _ => None,
                    })
                    .collect();
                let all =
                    !keys.is_empty() && keys.iter().all(|key| self.update_selected.contains(key));
                if all {
                    for key in keys {
                        self.update_selected.remove(&key);
                    }
                } else {
                    self.update_selected.extend(keys);
                }
            }
            Section::Apps => {
                let keys: Vec<String> = self
                    .apps_visible()
                    .into_iter()
                    .filter_map(|row| row.key)
                    .collect();
                let all =
                    !keys.is_empty() && keys.iter().all(|key| self.selected_apps.contains(key));
                if all {
                    for key in keys {
                        self.selected_apps.remove(&key);
                    }
                } else {
                    self.selected_apps.extend(keys);
                }
            }
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => {
                    let items = self.leftovers_visible();
                    let keys: Vec<String> = items
                        .iter()
                        .filter(|item| item.risk != chipacabra_core::leftovers::LeftoverRisk::Risky)
                        .map(|item| item.id.clone())
                        .collect();
                    let all = !keys.is_empty()
                        && keys.iter().all(|key| self.leftover_selected.contains(key));
                    if all {
                        for key in keys {
                            self.leftover_selected.remove(&key);
                        }
                    } else {
                        self.leftover_selected.extend(keys);
                    }
                }
                CleanupSubTab::Maintenance => {
                    let keys: Vec<String> = self
                        .actions_visible()
                        .iter()
                        .map(|action| action_key(action))
                        .collect();
                    let all = !keys.is_empty()
                        && keys.iter().all(|key| self.action_selected.contains(key));
                    if all {
                        for key in keys {
                            self.action_selected.remove(&key);
                        }
                    } else {
                        self.action_selected.extend(keys);
                    }
                }
            },
            Section::Startup | Section::Activity => {}
        }
    }

    /// Enters filter editing mode.
    pub(super) fn start_filter(&mut self) {
        self.filter.editing = true;
    }

    /// Handles keys while the filter is being edited.
    pub(super) fn on_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => self.filter.editing = false,
            KeyCode::Esc => {
                self.filter.text.clear();
                self.filter.editing = false;
                self.clamp_cursor();
            }
            _ => {
                if edit_text_input(&mut self.filter.text, key) {
                    self.clamp_cursor();
                }
            }
        }
    }
}
