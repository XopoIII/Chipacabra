//! TUI state and key handling, independent of the terminal backend.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use chipacabra_app::{CheckResults, OperationContext};
use chipacabra_core::config::Profile;
use chipacabra_core::doctor::Check;
use chipacabra_core::journal::InterruptedBatch;
use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::quarantine::Manifest;
use chipacabra_core::state::HistoryEntry;

use super::model::{
    AppsSubTab, AurUiState, CleanupSubTab, ConfirmState, DetailOverlay, DoctorModal, FilterState,
    GroupMode, HitMap, InspectorPane, MaintenancePathsModal, Phase, ProviderFilterModal,
    QuarantineModal, Section, SkipModal, StartupDeleteModal, StartupSubTab, UiPrefs, WorkerEvent,
};

mod accessors;
mod actions;
mod aur_session;
mod cache;
mod confirm;
mod details;
pub(super) mod doctor;
mod events;
mod events_ops;
mod keys;
pub(super) mod learn;
mod maintenance_paths;
mod mouse;
mod provider_filter;
mod rows;
#[cfg(test)]
mod screenshot_helpers;
mod select;
pub(super) mod self_update;
pub(super) mod settings;
mod settings_events;
mod settings_submodes;
mod skip;
mod startup;
#[cfg(test)]
mod tests;
pub(super) mod uninstall;
mod view_prefs;

use learn::LearnState;
pub(super) use rows::{
    AppRow, NO_SOURCE_PROVIDER, UpdateRow, action_key, provider_counts, row_update,
    update_in_section,
};
use self_update::SelfUpdateState;
use settings::SettingsModal;
use uninstall::UninstallModal;

type LearnCandidatesBackup = (
    String,
    Vec<chipacabra_core::matching::RepoMatch>,
    Vec<chipacabra_core::ops::PackageCandidate>,
);

/// All mutable TUI state.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent UI state flags are stored directly on the TUI model"
)]
pub(super) struct App {
    profile: Profile,
    profile_path: PathBuf,
    results: CheckResults,
    has_cached_results: bool,
    section: Section,
    apps_sub_tab: AppsSubTab,
    cleanup_sub_tab: CleanupSubTab,
    group_mode: GroupMode,
    provider_filters: BTreeSet<String>,
    ignored_providers: BTreeSet<String>,
    collapsed_groups: BTreeSet<String>,
    phase: Phase,
    check_generation: u64,
    host_checking: bool,
    system_checking: bool,
    check_context: Option<OperationContext>,
    status: String,
    errors: Vec<String>,
    failed_updates: Vec<(String, String)>,
    failed_operations: Vec<String>,
    interrupted: Option<InterruptedBatch>,
    log_lines: Vec<String>,
    log_path: Option<PathBuf>,
    tick: usize,
    quit: bool,
    needs_terminal_clear: bool,
    filter: FilterState,
    cursors: [usize; 6],
    inspector: InspectorPane,
    detail_max_scroll: u16,
    doctor_max_scroll: u16,
    update_selected: BTreeSet<String>,
    selected_apps: BTreeSet<String>,
    leftover_selected: BTreeSet<String>,
    action_selected: BTreeSet<String>,
    detail: Option<DetailOverlay>,
    confirm: Option<ConfirmState>,
    skip_modal: Option<SkipModal>,
    provider_filter_modal: Option<ProviderFilterModal>,
    maintenance_paths_modal: Option<MaintenancePathsModal>,
    aur: AurUiState,
    learn: Option<LearnState>,
    learn_candidates_backup: Option<LearnCandidatesBackup>,
    uninstall_modal: Option<UninstallModal>,
    quarantine_modal: Option<QuarantineModal>,
    doctor_modal: Option<DoctorModal>,
    settings_modal: Option<SettingsModal>,
    self_update: SelfUpdateState,
    blockers: Vec<chipacabra_core::blockers::Blocker>,
    preflight_blocker_map: BTreeMap<String, Vec<chipacabra_core::blockers::Blocker>>,
    preflight_checked_keys: BTreeSet<String>,
    maintenance_actions: Vec<MaintenanceAction>,
    maintenance_loading: bool,
    startup_report: Option<chipacabra_core::autostart::StartupReport>,
    startup_sub_tab: StartupSubTab,
    startup_loading: bool,
    startup_advanced: bool,
    startup_action_busy: bool,
    startup_delete_modal: Option<StartupDeleteModal>,
    pending_startup_uninstall: Option<chipacabra_core::model::AppUpdate>,
    history: Vec<HistoryEntry>,
    quarantine: Vec<Manifest>,
    doctor_checks: Vec<Check>,
    check_percent: u8,
    check_stages: Vec<(u8, String)>,
    system_progress: Option<(u8, String)>,
    wsl_progress: Option<(u8, String)>,
    wsl_stages: Vec<(u8, String)>,
    progress: Option<(usize, usize, String)>,
    install_stage: Option<String>,
    stage_started: Option<Instant>,
    operation_context: Option<OperationContext>,
    prefs: UiPrefs,
    mouse_error: Option<String>,
    pub(super) hit_map: HitMap,
    tx: Sender<WorkerEvent>,
    rx: Receiver<WorkerEvent>,
    gist_push: learn::GistPush,
    #[cfg(test)]
    pub(super) workers_enabled: bool,
}

impl App {
    /// Creates the initial state, loading persisted TUI preferences.
    #[expect(
        clippy::too_many_lines,
        reason = "initializes every field of the flat TUI App state struct"
    )]
    pub(super) fn new(profile: Profile, profile_path: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();
        let prefs = UiPrefs::load();
        let saved = chipacabra_core::gui_settings::load();
        let interrupted = chipacabra_app::activity::recover_interrupted();
        let history = chipacabra_app::activity::history();
        let quarantine = chipacabra_app::cleanup::quarantine_list();

        let group_mode = match saved.updates_group_mode.as_deref() {
            Some("provider") => GroupMode::ByProvider,
            _ => GroupMode::Flat,
        };
        let provider_filters: BTreeSet<String> = saved
            .provider_filter
            .iter()
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect();
        let ignored_providers: BTreeSet<String> =
            saved.ignored_provider_list().into_iter().collect();
        let mut collapsed_groups = BTreeSet::new();
        collapsed_groups.insert("skipped".to_owned());
        collapsed_groups.insert("ignored".to_owned());
        for provider in &saved.collapsed_providers {
            collapsed_groups.insert(format!("provider:{}", provider.trim().to_ascii_lowercase()));
        }

        Self {
            profile,
            profile_path,
            results: CheckResults::default(),
            has_cached_results: false,
            section: Section::Updates,
            apps_sub_tab: AppsSubTab::All,
            cleanup_sub_tab: CleanupSubTab::Leftovers,
            group_mode,
            provider_filters,
            ignored_providers,
            collapsed_groups,
            phase: Phase::Checking,
            check_generation: 0,
            host_checking: false,
            system_checking: false,
            check_context: None,
            status: "starting check...".to_owned(),
            errors: Vec::new(),
            failed_updates: Vec::new(),
            failed_operations: Vec::new(),
            interrupted,
            log_lines: Vec::new(),
            log_path: None,
            tick: 0,
            quit: false,
            needs_terminal_clear: false,
            filter: FilterState::default(),
            cursors: [0; 6],
            inspector: InspectorPane::default(),
            detail_max_scroll: 0,
            doctor_max_scroll: 0,
            update_selected: BTreeSet::new(),
            selected_apps: BTreeSet::new(),
            leftover_selected: BTreeSet::new(),
            action_selected: BTreeSet::new(),
            detail: None,
            confirm: None,
            skip_modal: None,
            provider_filter_modal: None,
            maintenance_paths_modal: None,
            aur: AurUiState::default(),
            learn: None,
            learn_candidates_backup: None,
            uninstall_modal: None,
            quarantine_modal: None,
            doctor_modal: None,
            settings_modal: None,
            self_update: SelfUpdateState::default(),
            blockers: Vec::new(),
            preflight_blocker_map: BTreeMap::new(),
            preflight_checked_keys: BTreeSet::new(),
            maintenance_actions: Vec::new(),
            maintenance_loading: false,
            startup_report: None,
            startup_sub_tab: StartupSubTab::All,
            startup_loading: false,
            startup_advanced: false,
            startup_action_busy: false,
            startup_delete_modal: None,
            pending_startup_uninstall: None,
            history,
            quarantine,
            doctor_checks: Vec::new(),
            check_percent: 0,
            check_stages: Vec::new(),
            system_progress: None,
            wsl_progress: None,
            wsl_stages: Vec::new(),
            progress: None,
            install_stage: None,
            stage_started: None,
            operation_context: None,
            prefs,
            mouse_error: None,
            hit_map: HitMap::default(),
            tx,
            rx,
            gist_push: learn::GistPush::Enabled,
            #[cfg(test)]
            workers_enabled: true,
        }
    }

    /// Hydrates cached results from disk so the UI renders immediately on launch.
    pub(in crate::tui) fn hydrate_from_cache(&mut self) {
        if let Some(cached) = cache::load_cached_results() {
            self.errors = cached.errors.clone();
            self.results = cached;
            self.has_cached_results = true;
            self.clamp_cursor();
        }
    }

    /// Persists the current results to the local TUI cache.
    pub(super) fn persist_check_cache(&self) {
        if self.workers_enabled() {
            cache::save_cached_results(&self.results);
        }
    }

    /// Whether background workers may be spawned (disabled in isolated tests).
    fn workers_enabled(&self) -> bool {
        #[cfg(test)]
        {
            self.workers_enabled
        }
        #[cfg(not(test))]
        {
            let _ = self;
            true
        }
    }

    #[cfg(test)]
    pub(super) fn set_test_locale_en(&mut self) {
        self.prefs.language = super::i18n::Language::EN;
        self.prefs.locale = super::i18n::Locale::EN;
    }

    /// Records or clears the last terminal mouse-capture error.
    pub(in crate::tui) fn set_mouse_error(&mut self, error: Option<String>) {
        self.mouse_error = error;
    }

    /// Returns `Some(enabled)` when the user toggled mouse support in Settings.
    pub(super) fn take_mouse_change(&mut self) -> Option<bool> {
        if self.prefs.mouse_dirty {
            self.prefs.mouse_dirty = false;
            Some(self.prefs.mouse_enabled)
        } else {
            None
        }
    }

    /// Marks that the terminal buffer should be cleared on the next frame.
    pub(super) fn mark_terminal_clear(&mut self) {
        self.needs_terminal_clear = true;
    }

    /// Consumes the pending terminal-clear flag.
    pub(in crate::tui) fn take_needs_terminal_clear(&mut self) -> bool {
        std::mem::take(&mut self.needs_terminal_clear)
    }

    /// Updates scroll limits computed during rendering so scroll never exceeds EOF.
    pub(in crate::tui) fn apply_draw_bounds(&mut self, bounds: crate::tui::ui::DrawBounds) {
        self.inspector.max_scroll = bounds.inspector;
        self.inspector.scroll = self.inspector.scroll.min(self.inspector.max_scroll);
        self.detail_max_scroll = bounds.detail;
        if let Some(detail) = self.detail.as_mut() {
            detail.scroll = detail.scroll.min(self.detail_max_scroll);
        }
        self.doctor_max_scroll = bounds.doctor;
        if let Some(modal) = self.doctor_modal.as_mut() {
            modal.scroll = modal.scroll.min(self.doctor_max_scroll);
        }
    }

    /// Closes non-destructive utility modals before opening a sibling modal.
    pub(super) fn close_transient_modals(&mut self) {
        self.settings_modal = None;
        self.doctor_modal = None;
        self.quarantine_modal = None;
        self.detail = None;
        self.skip_modal = None;
        self.provider_filter_modal = None;
        self.maintenance_paths_modal = None;
        if !self.self_update_modal_is_busy() {
            self.self_update.modal = None;
        }
    }

    /// Whether any modal or overlay currently captures input.
    pub(super) fn has_modal_open(&self) -> bool {
        self.confirm.is_some()
            || self.aur.picker.is_some()
            || self.uninstall_modal.is_some()
            || self.learn.is_some()
            || self.self_update.modal.is_some()
            || self.settings_modal.is_some()
            || self.startup_delete_modal.is_some()
            || self.skip_modal.is_some()
            || self.provider_filter_modal.is_some()
            || self.maintenance_paths_modal.is_some()
            || self.doctor_modal.is_some()
            || self.quarantine_modal.is_some()
            || self.detail.is_some()
    }

    pub(super) fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
    }

    /// Whether any mutating or planning operation is currently active.
    pub(super) fn mutating_busy(&self) -> bool {
        !matches!(self.phase, Phase::Ready | Phase::Checking) || self.startup_action_busy
    }

    /// Whether any background check or mutating operation is running.
    pub(super) fn busy(&self) -> bool {
        self.phase != Phase::Ready || self.startup_action_busy
    }

    pub(super) fn set_status(&mut self, message: impl Into<String>) {
        self.status = message.into();
    }

    /// Appends one operation line, keeping a bounded tail.
    pub(super) fn push_log(&mut self, line: String) {
        self.log_lines.push(line);
        if self.log_lines.len() > 200 {
            self.log_lines.remove(0);
        }
    }
}
