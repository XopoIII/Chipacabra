//! Read-only accessors on the TUI `App` state.

use std::collections::BTreeSet;
use std::path::Path;

use chipacabra_app::CheckResults;
use chipacabra_core::config::Profile;
use chipacabra_core::doctor::Check;
use chipacabra_core::journal::InterruptedBatch;
use chipacabra_core::quarantine::Manifest;

use super::learn::LearnState;
use super::settings::SettingsModal;
use super::uninstall::UninstallModal;
use super::{App, provider_counts};
use crate::tui::i18n::{Language, Locale};
use crate::tui::model::{
    AppsSubTab, CleanupSubTab, ConfirmState, DetailOverlay, DoctorModal, GroupMode,
    MaintenancePathsModal, Phase, ProviderFilterModal, QuarantineModal, Section, SkipModal,
};
use crate::tui::theme::{Theme, ThemeMode};

impl App {
    /// Active machine profile used for rule and plan lookups.
    pub(in crate::tui) fn profile(&self) -> &Profile {
        &self.profile
    }

    pub(in crate::tui) fn theme(&self) -> Theme {
        Theme::for_mode(self.prefs.theme_mode)
    }

    pub(in crate::tui) fn theme_mode(&self) -> ThemeMode {
        self.prefs.theme_mode
    }

    pub(in crate::tui) fn icon_color(&self) -> chipacabra_core::brand::IconColor {
        self.prefs.icon_color
    }

    pub(in crate::tui) fn language(&self) -> Language {
        self.prefs.language
    }

    pub(in crate::tui) fn locale(&self) -> Locale {
        self.prefs.locale
    }

    pub(in crate::tui) fn mouse_enabled(&self) -> bool {
        self.prefs.mouse_enabled
    }

    /// Last terminal mouse-capture error, if any.
    pub(in crate::tui) fn mouse_error(&self) -> Option<&str> {
        self.mouse_error.as_deref()
    }

    pub(in crate::tui) fn show_inspector(&self) -> bool {
        self.inspector.visible
    }

    pub(in crate::tui) fn inspector_scroll(&self) -> u16 {
        self.inspector.scroll
    }

    pub(in crate::tui) fn results(&self) -> &CheckResults {
        &self.results
    }

    pub(in crate::tui) fn has_cached_results(&self) -> bool {
        self.has_cached_results
    }

    pub(in crate::tui) fn section(&self) -> Section {
        self.section
    }

    pub(in crate::tui) fn apps_sub_tab(&self) -> AppsSubTab {
        self.apps_sub_tab
    }

    pub(in crate::tui) fn cleanup_sub_tab(&self) -> CleanupSubTab {
        self.cleanup_sub_tab
    }

    pub(in crate::tui) fn group_mode(&self) -> GroupMode {
        self.group_mode
    }

    pub(in crate::tui) fn provider_filters(&self) -> &BTreeSet<String> {
        &self.provider_filters
    }

    pub(in crate::tui) fn available_providers(&self) -> Vec<(String, usize)> {
        provider_counts(&self.results, self.section)
    }

    pub(in crate::tui) fn phase(&self) -> Phase {
        self.phase
    }

    pub(in crate::tui) fn system_checking(&self) -> bool {
        self.system_checking
    }

    pub(in crate::tui) fn system_progress(&self) -> Option<(u8, &str)> {
        self.system_progress
            .as_ref()
            .map(|(p, label)| (*p, label.as_str()))
    }

    pub(in crate::tui) fn status(&self) -> &str {
        &self.status
    }

    pub(in crate::tui) fn errors(&self) -> &[String] {
        &self.errors
    }

    pub(in crate::tui) fn failed_updates(&self) -> &[(String, String)] {
        &self.failed_updates
    }

    pub(in crate::tui) fn failed_operations(&self) -> &[String] {
        &self.failed_operations
    }

    pub(in crate::tui) fn blockers(&self) -> &[chipacabra_core::blockers::Blocker] {
        &self.blockers
    }

    pub(in crate::tui) fn interrupted(&self) -> Option<&InterruptedBatch> {
        self.interrupted.as_ref()
    }

    pub(in crate::tui) fn log_path(&self) -> Option<&Path> {
        self.log_path.as_deref()
    }

    pub(in crate::tui) fn filter(&self) -> &str {
        &self.filter.text
    }

    pub(in crate::tui) fn filter_editing(&self) -> bool {
        self.filter.editing
    }

    pub(in crate::tui) fn sort_mode(&self) -> crate::tui::sort::UpdateSortMode {
        self.filter.sort
    }

    pub(in crate::tui) fn check_percent(&self) -> u8 {
        self.check_percent
    }

    pub(in crate::tui) fn check_stages(&self) -> &[(u8, String)] {
        &self.check_stages
    }

    pub(in crate::tui) fn wsl_checking(&self) -> bool {
        self.wsl_progress.is_some()
    }

    pub(in crate::tui) fn wsl_progress(&self) -> Option<(u8, &str)> {
        self.wsl_progress
            .as_ref()
            .map(|(p, label)| (*p, label.as_str()))
    }

    pub(in crate::tui) fn progress(&self) -> Option<&(usize, usize, String)> {
        self.progress.as_ref()
    }

    pub(in crate::tui) fn install_stage(&self) -> Option<&str> {
        self.install_stage.as_deref()
    }

    pub(in crate::tui) fn stage_elapsed_secs(&self) -> Option<u64> {
        self.stage_started.map(|t| t.elapsed().as_secs())
    }

    pub(in crate::tui) fn maintenance_loading(&self) -> bool {
        self.maintenance_loading
    }

    pub(in crate::tui) fn quarantine(&self) -> &[Manifest] {
        &self.quarantine
    }

    pub(in crate::tui) fn doctor_checks(&self) -> &[Check] {
        &self.doctor_checks
    }

    pub(in crate::tui) fn detail(&self) -> Option<&DetailOverlay> {
        self.detail.as_ref()
    }

    pub(in crate::tui) fn confirm_state(&self) -> Option<&ConfirmState> {
        self.confirm.as_ref()
    }

    pub(in crate::tui) fn skip_modal(&self) -> Option<&SkipModal> {
        self.skip_modal.as_ref()
    }

    pub(in crate::tui) fn provider_filter_modal(&self) -> Option<&ProviderFilterModal> {
        self.provider_filter_modal.as_ref()
    }

    pub(in crate::tui) fn maintenance_paths_modal(&self) -> Option<&MaintenancePathsModal> {
        self.maintenance_paths_modal.as_ref()
    }

    pub(in crate::tui) fn learn_state(&self) -> Option<&LearnState> {
        self.learn.as_ref()
    }

    pub(in crate::tui) fn uninstall_modal(&self) -> Option<&UninstallModal> {
        self.uninstall_modal.as_ref()
    }

    pub(in crate::tui) fn quarantine_modal(&self) -> Option<&QuarantineModal> {
        self.quarantine_modal.as_ref()
    }

    pub(in crate::tui) fn doctor_modal(&self) -> Option<&DoctorModal> {
        self.doctor_modal.as_ref()
    }

    pub(in crate::tui) fn settings_modal(&self) -> Option<&SettingsModal> {
        self.settings_modal.as_ref()
    }

    pub(in crate::tui) fn cursor(&self) -> usize {
        self.cursors[self.section_index()]
    }

    pub(super) fn section_index(&self) -> usize {
        self.section.number().saturating_sub(1)
    }

    pub(in crate::tui) fn history_len(&self) -> usize {
        self.history.len()
    }

    pub(in crate::tui) fn maintenance_total(&self) -> usize {
        self.maintenance_actions.len()
    }

    pub(in crate::tui) fn leftover_total_bytes(&self) -> u64 {
        self.results
            .leftovers
            .iter()
            .map(|item| item.size_bytes)
            .sum()
    }

    pub(in crate::tui) fn ticks(&self) -> usize {
        self.tick
    }

    pub(in crate::tui) fn should_quit(&self) -> bool {
        self.quit
    }
}
