//! Background transitions, overlays, confirmations and section actions for the TUI.

use std::time::Instant;

use chipacabra_app::OperationContext;
use chipacabra_core::model::AppUpdate;

use super::rows::UpdateRow;
use super::{App, row_update};
use crate::tui::model::{CleanupSubTab, DetailOverlay, Phase, Section};
use crate::tui::worker;

mod preflight;
mod section_keys;

impl App {
    /// Remembers a failed startup profile sync for the banner.
    pub(in crate::tui) fn set_sync_error(&mut self, error: String) {
        self.results.sync_error = Some(error);
    }

    /// Exposes the number of visible rows in the active section.
    pub(in crate::tui) fn visible_count(&self) -> usize {
        self.visible_len_state()
    }

    /// Requests cancellation of the active operation or check.
    pub(super) fn cancel_current_operation(&mut self) -> bool {
        if self.phase == Phase::Checking {
            if let Some(context) = self.check_context.take() {
                context.cancel();
            }
            self.host_checking = false;
            self.system_checking = false;
            self.wsl_progress = None;
            self.system_progress = None;
            self.phase = Phase::Ready;
            self.set_status("check cancelled");
            return true;
        }
        if self.phase == Phase::Planning {
            self.phase = Phase::Ready;
            self.set_status("planning cancelled");
            return true;
        }
        if let Some(context) = &self.operation_context {
            context.cancel();
            self.set_status("cancelling current operation...");
            return true;
        }
        false
    }

    /// Starts independent host-app, system, WSL2 (Windows) and Doctor checks.
    pub(in crate::tui) fn start_check(&mut self) {
        if let Some(prev) = self.check_context.take() {
            prev.cancel();
        }
        self.check_generation = self.check_generation.wrapping_add(1);
        let generation = self.check_generation;
        let context = OperationContext::new();
        self.check_context = Some(context.clone());

        self.phase = Phase::Checking;
        self.host_checking = true;
        self.system_checking = true;
        self.operation_context = None;
        self.errors.clear();
        self.failed_updates.clear();
        self.failed_operations.clear();
        self.progress = None;
        self.check_percent = 0;
        self.check_stages.clear();
        self.system_progress = Some((0, "checking system updates...".to_owned()));
        self.wsl_stages.clear();
        self.install_stage = None;
        self.stage_started = None;
        self.blockers.clear();
        self.preflight_blocker_map.clear();
        self.preflight_checked_keys.clear();
        self.confirm = None;
        self.aur.picker = None;
        self.aur.handoff = None;
        self.aur.pending = None;
        self.filter.editing = false;
        "checking for updates...".clone_into(&mut self.status);
        self.ensure_self_update_auto_check();

        if self.workers_enabled() {
            worker::spawn_check_host(
                self.profile_path.clone(),
                generation,
                context.clone(),
                self.tx.clone(),
            );
            worker::spawn_check_system(
                self.profile_path.clone(),
                generation,
                context.clone(),
                self.tx.clone(),
            );
            if cfg!(windows) {
                self.wsl_progress = Some((0, "preparing WSL2 check...".to_owned()));
                worker::spawn_check_wsl(
                    self.profile_path.clone(),
                    generation,
                    context,
                    self.tx.clone(),
                );
            }
            if self.doctor_checks.is_empty() {
                worker::spawn_doctor(self.profile_path.clone(), self.tx.clone());
            }
        }
    }

    /// Updates belonging to a given WSL distribution.
    pub(super) fn wsl_distro_updates(&self, distro: &str) -> Vec<AppUpdate> {
        self.results
            .updates
            .iter()
            .filter(|update| {
                update.scope.wsl_distro() == Some(distro) && !update.is_pending_reboot()
            })
            .cloned()
            .collect()
    }

    /// Starts installing selected updates (or the highlighted update / WSL distro if none checked).
    pub(super) fn start_install(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let mut selected: Vec<_> = self
            .selected_updates()
            .into_iter()
            .filter(|update| !update.is_pending_reboot())
            .collect();
        if selected.is_empty() {
            selected = self.focused_install_targets();
            if selected.is_empty() {
                return;
            }
        }
        self.dispatch_install(selected);
    }

    /// Resolves install targets from the currently highlighted row when nothing is checked.
    fn focused_install_targets(&mut self) -> Vec<AppUpdate> {
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            self.set_status("nothing selected: press space to toggle an update");
            return Vec::new();
        };
        match &row {
            UpdateRow::WslDistroHeader { distro, .. } => {
                let updates = self.wsl_distro_updates(distro);
                if updates.is_empty() {
                    self.set_status("nothing selected: press space to toggle an update");
                }
                updates
            }
            UpdateRow::Active(_) | UpdateRow::WslUpdate(_) => {
                let Some(update) = row_update(&self.results, &row) else {
                    self.set_status("nothing selected: press space to toggle an update");
                    return Vec::new();
                };
                if update.is_pending_reboot() {
                    self.set_status("already installed — restart your computer to finish");
                    return Vec::new();
                }
                vec![update.clone()]
            }
            _ => {
                self.set_status("nothing selected: press space to toggle an update");
                Vec::new()
            }
        }
    }

    /// Retries updates that failed in the previous install batch.
    pub(super) fn retry_failed_updates(&mut self) {
        if self.mutating_busy() || self.failed_updates.is_empty() {
            return;
        }
        let keys: Vec<String> = self
            .failed_updates
            .iter()
            .map(|(key, _)| key.clone())
            .collect();
        let updates: Vec<_> = keys
            .iter()
            .filter_map(|key| self.results.find_target(key))
            .collect();
        if updates.is_empty() {
            self.failed_updates.clear();
            return;
        }
        self.failed_updates.clear();
        self.dispatch_install(updates);
    }

    /// Starts a mutating background operation with a common phase/status setup.
    pub(super) fn begin_operation(
        &mut self,
        context: OperationContext,
        phase: Phase,
        status: String,
    ) {
        self.operation_context = Some(context);
        self.phase = phase;
        self.errors.clear();
        self.failed_operations.clear();
        self.progress = None;
        self.install_stage = None;
        self.stage_started = Some(Instant::now());
        self.blockers.clear();
        self.preflight_blocker_map.clear();
        self.confirm = None;
        self.detail = None;
        self.log_lines.clear();
        self.status = status;
    }

    /// Cycles the update table sort mode and reports it in the status line.
    pub(super) fn cycle_update_sort(&mut self) {
        if !matches!(self.section, Section::Updates | Section::System) {
            return;
        }
        self.filter.sort = self.filter.sort.next();
        let label = crate::tui::i18n::t(self.locale(), self.filter.sort.label_key());
        self.set_status(format!("sorted by {label}"));
        self.clamp_cursor();
    }

    /// Selected updates in result order.
    pub(super) fn selected_updates(&self) -> Vec<AppUpdate> {
        self.results
            .updates
            .iter()
            .filter(|update| {
                self.update_selected
                    .contains(&chipacabra_app::update_key(update))
                    && super::update_in_section(update, self.section)
            })
            .cloned()
            .collect()
    }

    /// Loads maintenance plan asynchronously if not loaded yet.
    pub(super) fn ensure_maintenance_loaded(&mut self) {
        if self.cleanup_sub_tab == CleanupSubTab::Maintenance
            && self.maintenance_actions.is_empty()
            && !self.maintenance_loading
        {
            self.reload_maintenance();
        }
    }

    /// Reloads lazily loaded section data when first opened.
    pub(super) fn reload_section_if_needed(&mut self) {
        match self.section {
            Section::Startup if self.startup_report.is_none() && !self.startup_loading => {
                self.start_autostart_scan(false);
            }
            Section::Cleanup => self.ensure_maintenance_loaded(),
            Section::Activity if self.history.is_empty() => self.reload_history(),
            _ => {}
        }
    }

    /// Refreshes the current section on `r`.
    pub(super) fn refresh_current_section(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        match self.section {
            Section::Updates | Section::System | Section::Apps => self.start_check(),
            Section::Startup => self.start_autostart_scan(false),
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.start_check(),
                CleanupSubTab::Maintenance => self.reload_maintenance(),
            },
            Section::Activity => {
                self.reload_history();
                self.set_status(format!("loaded {} history entries", self.history.len()));
            }
        }
    }

    /// Loads maintenance actions asynchronously for all known providers.
    pub(super) fn reload_maintenance(&mut self) {
        self.action_selected.clear();
        if self.workers_enabled() {
            self.maintenance_loading = true;
            let providers = chipacabra_app::cleanup::default_maintenance_providers();
            worker::spawn_maintenance_plan(providers, self.tx.clone());
        } else {
            let providers = chipacabra_app::cleanup::default_maintenance_providers();
            self.maintenance_actions = chipacabra_app::cleanup::maintenance_plan(&providers);
            self.maintenance_loading = false;
            self.clamp_cursor();
        }
    }

    /// Loads history entries from disk.
    pub(super) fn reload_history(&mut self) {
        self.history = chipacabra_app::activity::history();
        self.clamp_cursor();
    }

    /// Triggers the primary action bar button for the active section.
    pub(super) fn trigger_primary_action(&mut self) {
        match self.section {
            Section::Updates | Section::System => self.start_install(),
            Section::Apps => self.start_uninstall_flow(),
            Section::Startup => self.startup_primary_action(),
            Section::Cleanup => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.confirm_clean(),
                CleanupSubTab::Maintenance => self.confirm_maintenance(),
            },
            Section::Activity => self.open_history_details(),
        }
    }

    /// Triggers the secondary action bar button for the active section.
    pub(super) fn trigger_secondary_action(&mut self) {
        match self.section {
            Section::Updates => self.toggle_skip_current(),
            Section::System => self.start_aur_all(),
            Section::Startup => self.startup_secondary_action(),
            Section::Apps => {
                let unmanaged = self
                    .apps_visible()
                    .get(self.cursor())
                    .is_some_and(|row| !row.managed());
                if unmanaged {
                    self.learn_current_unmanaged();
                } else {
                    self.open_app_details();
                }
            }
            Section::Cleanup => self.open_quarantine_modal(),
            Section::Activity => self.open_log_overlay(),
        }
    }

    /// Triggers the tertiary action bar button for the active section.
    pub(super) fn trigger_tertiary_action(&mut self) {
        match self.section {
            Section::Updates => self.start_uninstall_flow(),
            Section::Startup => self.startup_tertiary_action(),
            Section::Cleanup if self.cleanup_sub_tab == CleanupSubTab::Maintenance => {
                self.open_maintenance_paths_or_details();
            }
            Section::Activity => self.reveal_log_path(),
            _ => {}
        }
    }

    /// Triggers the highest-priority alert banner's primary action when clicked.
    pub(super) fn trigger_banner_action(&mut self) {
        if !self.blockers.is_empty() {
            self.close_blockers_and_retry();
        } else if !self.failed_updates.is_empty() {
            self.retry_failed_updates();
        } else if !self.failed_operations.is_empty() {
            self.open_log_overlay();
        } else if !self.errors.is_empty() {
            self.open_doctor();
        } else if self.results.sync_error.is_some() || self.mouse_error.is_some() {
            self.open_settings();
        }
    }

    /// Expands the ignored-sources group when clicked from the toolbar (or opens Settings).
    pub(super) fn on_ignored_indicator_click(&mut self) {
        if self.collapsed_groups.contains("ignored") {
            self.collapsed_groups.remove("ignored");
            self.clamp_cursor();
        } else {
            self.open_settings();
        }
    }

    /// Opens the WSL2 background scan stage log overlay (matching GUI `WslProgressDialog`).
    pub(super) fn open_wsl_progress_overlay(&mut self) {
        let mut lines = Vec::new();
        if let Some((pct, label)) = &self.wsl_progress {
            lines.push(format!("{pct}%  {label}"));
            lines.push(String::new());
        }
        if self.wsl_stages.is_empty() {
            lines.push("Scanning WSL2 distributions...".to_owned());
        } else {
            for (pct, label) in &self.wsl_stages {
                lines.push(format!("  {pct:>3}%  {label}"));
            }
        }
        self.detail = Some(DetailOverlay {
            title: " WSL2 Scan (j/k scroll, Esc close) ".to_owned(),
            lines,
            scroll: 0,
            is_log: false,
            is_help: false,
        });
    }
}
