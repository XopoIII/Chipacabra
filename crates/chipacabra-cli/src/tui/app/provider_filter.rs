//! Categorized multi-select provider filter modal matching GUI Toolbar filter.

use std::collections::BTreeMap;

use chipacabra_core::model::{UpdateCategory, provider_category};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use super::rows::NO_SOURCE_PROVIDER;
use crate::tui::model::{ModalButtonId, ProviderFilterModal, ProviderFilterRow, Section};

impl App {
    /// Opens the categorized multi-select source filter modal (`p`).
    pub(super) fn open_provider_filter_modal(&mut self) {
        if !matches!(
            self.section,
            Section::Updates | Section::System | Section::Apps
        ) {
            return;
        }
        let providers = self.available_providers();
        if providers.len() <= 1 && self.provider_filters.is_empty() {
            return;
        }
        let rows = build_provider_filter_rows(&providers);
        self.close_transient_modals();
        self.provider_filter_modal = Some(ProviderFilterModal { rows, cursor: 0 });
    }

    /// Handles keyboard navigation and toggling inside the provider filter modal.
    pub(super) fn on_provider_filter_key(&mut self, key: KeyEvent) {
        let Some(mut modal) = self.provider_filter_modal.take() else {
            return;
        };
        let len = modal.rows.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'p') => return,
            KeyCode::Up | KeyCode::Char('k') => {
                modal.cursor = modal.cursor.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if len > 0 {
                    modal.cursor = (modal.cursor + 1).min(len - 1);
                }
            }
            KeyCode::PageUp => modal.cursor = modal.cursor.saturating_sub(8),
            KeyCode::PageDown if len > 0 => modal.cursor = (modal.cursor + 8).min(len - 1),
            KeyCode::Home => modal.cursor = 0,
            KeyCode::End | KeyCode::Char('G') if len > 0 => modal.cursor = len - 1,
            KeyCode::Char('a' | 'c') => {
                self.provider_filters.clear();
                self.after_provider_filter_changed();
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(row) = modal.rows.get(modal.cursor).cloned() {
                    self.toggle_provider_filter_row(&row);
                }
            }
            _ => {}
        }
        self.provider_filter_modal = Some(modal);
    }

    /// Handles clicking a row inside the provider filter modal.
    pub(super) fn on_provider_filter_click_row(&mut self, index: usize) {
        let Some(mut modal) = self.provider_filter_modal.take() else {
            return;
        };
        if let Some(row) = modal.rows.get(index).cloned() {
            modal.cursor = index;
            self.toggle_provider_filter_row(&row);
        }
        self.provider_filter_modal = Some(modal);
    }

    /// Handles footer button clicks inside the provider filter modal.
    pub(super) fn on_provider_filter_button(&mut self, button: ModalButtonId) {
        match button {
            ModalButtonId::Secondary => {
                self.provider_filters.clear();
                self.after_provider_filter_changed();
            }
            ModalButtonId::Confirm | ModalButtonId::Cancel => {
                self.provider_filter_modal = None;
            }
            _ => {}
        }
    }

    /// Toggles one row (`All`, a whole category or one provider) in `provider_filters`.
    fn toggle_provider_filter_row(&mut self, row: &ProviderFilterRow) {
        match row {
            ProviderFilterRow::All => self.provider_filters.clear(),
            ProviderFilterRow::Category { providers, .. } => {
                let all_selected = !providers.is_empty()
                    && providers
                        .iter()
                        .all(|id| self.provider_filters.contains(id));
                if all_selected {
                    for id in providers {
                        self.provider_filters.remove(id);
                    }
                } else {
                    self.provider_filters.extend(providers.iter().cloned());
                }
            }
            ProviderFilterRow::Provider { id, .. } => {
                if !self.provider_filters.remove(id) {
                    self.provider_filters.insert(id.clone());
                }
            }
        }
        self.after_provider_filter_changed();
    }

    /// Syncs Apps sub-tab, persists view settings and clamps cursor after a filter change.
    fn after_provider_filter_changed(&mut self) {
        if self.section == Section::Apps {
            self.reconcile_apps_subtab_with_filter();
        }
        self.save_view_preferences();
        self.inspector.scroll = 0;
        self.clamp_cursor();
    }
}

/// Groups `(provider_id, count)` pairs into `All` + category headers + provider rows.
fn build_provider_filter_rows(providers: &[(String, usize)]) -> Vec<ProviderFilterRow> {
    let mut grouped: BTreeMap<u8, Vec<_>> = BTreeMap::new();
    for (id, count) in providers {
        let rank = category_rank(provider_category_for_filter(id));
        grouped.entry(rank).or_default().push((id.clone(), *count));
    }

    let mut rows = vec![ProviderFilterRow::All];
    for (rank, items) in grouped {
        let category = category_from_rank(rank);
        let ids: Vec<String> = items.iter().map(|(id, _)| id.clone()).collect();
        rows.push(ProviderFilterRow::Category {
            category,
            providers: ids,
        });
        for (id, count) in items {
            rows.push(ProviderFilterRow::Provider { id, count });
        }
    }
    rows
}

fn provider_category_for_filter(id: &str) -> UpdateCategory {
    match id {
        NO_SOURCE_PROVIDER => UpdateCategory::Application,
        "wsl" => UpdateCategory::System,
        other => provider_category(other),
    }
}

fn category_rank(category: UpdateCategory) -> u8 {
    match category {
        UpdateCategory::Application => 0,
        UpdateCategory::Ecosystem => 1,
        UpdateCategory::System => 2,
    }
}

fn category_from_rank(rank: u8) -> UpdateCategory {
    match rank {
        1 => UpdateCategory::Ecosystem,
        2 => UpdateCategory::System,
        _ => UpdateCategory::Application,
    }
}
