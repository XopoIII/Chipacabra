//! Draining and applying background worker events in the TUI.

use super::App;
use super::uninstall::UninstallModal;
use crate::tui::model::{Phase, WorkerEvent};

impl App {
    /// Applies all worker events that are already queued on the shared channel.
    pub(in crate::tui) fn drain_events(&mut self) {
        let mut events = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            events.push(event);
        }
        for event in events {
            self.apply_event(event);
        }
    }

    /// Applies one worker event.
    #[expect(
        clippy::too_many_lines,
        reason = "single flat dispatcher over all background worker events"
    )]
    pub(in crate::tui) fn apply_event(&mut self, event: WorkerEvent) {
        match event {
            WorkerEvent::HostProgress {
                generation,
                label,
                percent,
            } => {
                if generation != self.check_generation {
                    return;
                }
                self.check_percent = percent;
                self.check_stages.push((percent, label.clone()));
                if self.check_stages.len() > 8 {
                    self.check_stages.remove(0);
                }
                self.set_status(format!("{label} ({percent}%)"));
            }
            WorkerEvent::Checked { generation, result } => {
                if generation != self.check_generation {
                    return;
                }
                match result {
                    Ok(results) => self.on_host_checked(results),
                    Err(message) => {
                        self.host_checking = false;
                        self.finish_check_phase_if_idle();
                        self.errors.push(message.clone());
                        self.set_status(message);
                        self.ensure_startup_auto_scan();
                    }
                }
            }
            WorkerEvent::SystemProgress {
                generation,
                label,
                percent,
            } => {
                if generation != self.check_generation {
                    return;
                }
                self.system_progress = Some((percent, label));
            }
            WorkerEvent::SystemChecked { generation, result } => {
                if generation != self.check_generation {
                    return;
                }
                self.system_checking = false;
                self.system_progress = None;
                match result {
                    Ok(sys_results) => self.on_system_checked(sys_results),
                    Err(error) => {
                        self.errors.push(error.clone());
                        self.push_log(format!("system check failed: {error}"));
                    }
                }
                self.finish_check_phase_if_idle();
            }
            WorkerEvent::WslProgress {
                generation,
                label,
                percent,
            } => {
                if generation != self.check_generation {
                    return;
                }
                self.wsl_progress = Some((percent, label.clone()));
                self.wsl_stages.push((percent, label));
                if self.wsl_stages.len() > 24 {
                    self.wsl_stages.remove(0);
                }
            }
            WorkerEvent::WslChecked { generation, result } => {
                if generation != self.check_generation {
                    return;
                }
                self.wsl_progress = None;
                match result {
                    Ok(wsl_results) => {
                        self.replace_wsl_results(wsl_results);
                        self.persist_check_cache();
                        self.clamp_cursor();
                    }
                    Err(error) => {
                        self.push_log(format!("WSL2 check failed: {error}"));
                    }
                }
            }
            WorkerEvent::StartupLoaded(result) => self.apply_startup_report(result),
            WorkerEvent::StartupActionDone { action, result } => {
                self.apply_startup_action_result(action, result);
            }
            WorkerEvent::DoctorLoaded(checks) => {
                self.doctor_checks = checks;
            }
            WorkerEvent::MaintenanceLoaded(actions) => {
                self.maintenance_actions = actions;
                self.maintenance_loading = false;
                self.clamp_cursor();
            }
            WorkerEvent::UninstallPlanned(result) => {
                if self.phase == Phase::Planning {
                    self.phase = Phase::Ready;
                }
                match result {
                    Ok(plans) => {
                        self.uninstall_modal = Some(UninstallModal::from_plans(plans));
                        self.set_status("review uninstall plan and press Enter to confirm");
                    }
                    Err(error) => {
                        self.set_status(format!("cannot plan uninstall: {error}"));
                    }
                }
            }
            WorkerEvent::LearnSearched {
                app_name,
                matches,
                packages,
            } => self.on_learn_searched(app_name, matches, packages),
            WorkerEvent::LearnPreviewed {
                app_name,
                repo,
                preview,
            } => self.on_learn_previewed(app_name, repo, preview),
            WorkerEvent::LearnSaved {
                app_name,
                source,
                result,
            } => self.on_learn_saved(app_name, source, result),
            WorkerEvent::SourceRuleRemoved {
                name,
                provider,
                result,
            } => self.apply_source_rule_removed(name, provider, result),
            WorkerEvent::SkipDone {
                update,
                skipped,
                until,
                result,
            } => self.apply_skip_done(*update, skipped, until, result),
            WorkerEvent::PreflightBlockers { key, blockers } => {
                self.apply_preflight_blockers(key, blockers);
            }
            WorkerEvent::LeftoversRefreshed(leftovers) => {
                self.results.leftovers = leftovers;
                self.leftover_selected.clear();
                self.persist_check_cache();
                self.clamp_cursor();
            }
            WorkerEvent::SettingsLoaded {
                github,
                sync,
                schedule,
                touch_id,
            } => {
                if let Some(modal) = self.settings_modal.as_mut() {
                    modal.github = Some(github);
                    modal.sync = Some(sync);
                    modal.schedule = Some(schedule);
                    modal.touch_id = touch_id;
                    modal.busy = false;
                }
            }
            WorkerEvent::TouchIdUpdated(result) => self.on_touch_id_updated(result),
            WorkerEvent::GithubDeviceStarted(result) => self.on_github_device_started(result),
            WorkerEvent::GithubUpdated(result) => self.on_github_updated(result),
            WorkerEvent::GistsLoaded(result) => self.on_gists_loaded(result),
            WorkerEvent::SyncCompleted(result) => self.on_sync_completed(result),
            WorkerEvent::SyncInfoUpdated(result) => self.on_sync_info_updated(result),
            WorkerEvent::ScheduleUpdated(result) => self.on_schedule_updated(result),
            WorkerEvent::SelfUpdateChecked(result) => self.on_self_update_checked(result),
            WorkerEvent::SelfUpdateProgress(event) => self.on_self_update_progress(event),
            WorkerEvent::SelfUpdateInstalled(result) => self.on_self_update_installed(result),
            WorkerEvent::Event(event) => self.apply_app_event(event),
            WorkerEvent::Finished(result) => self.apply_finished(result),
            WorkerEvent::Failed(message) => {
                self.phase = Phase::Ready;
                self.operation_context = None;
                self.progress = None;
                self.install_stage = None;
                self.resume_pending_aur(1, false);
                self.push_log(format!("failed: {message}"));
                self.errors.push(message.clone());
                self.set_status(message);
            }
        }
    }

    /// Transitions `Phase::Checking` back to `Phase::Ready` once host apps check completes.
    fn finish_check_phase_if_idle(&mut self) {
        if !self.host_checking && self.phase == Phase::Checking {
            self.phase = Phase::Ready;
            if !self.system_checking {
                self.check_context = None;
            }
        }
    }

    /// Starts the background autostart scan once if not already loaded or running.
    fn ensure_startup_auto_scan(&mut self) {
        if self.startup_report.is_none() && !self.startup_loading {
            self.start_autostart_scan(false);
        }
    }

    /// Replaces host-application portion of `self.results`, preserving any already-landed
    /// system updates and WSL results from the same check generation.
    fn on_host_checked(&mut self, mut host: chipacabra_app::CheckResults) {
        self.host_checking = false;
        self.has_cached_results = true;

        let prev_system_updates: Vec<_> = self
            .results
            .updates
            .iter()
            .filter(|u| u.is_system())
            .cloned()
            .collect();
        let prev_system_packages = self.results.system_packages.clone();
        let prev_wsl_updates: Vec<_> = self
            .results
            .updates
            .iter()
            .filter(|u| u.scope.wsl_distro().is_some())
            .cloned()
            .collect();
        let prev_wsl_packages = self.results.wsl_packages.clone();

        if !self.system_checking {
            for update in prev_system_updates {
                let key = chipacabra_app::update_key(&update);
                if !host
                    .updates
                    .iter()
                    .any(|u| chipacabra_app::update_key(u) == key)
                {
                    host.updates.push(update);
                }
            }
            if host.system_packages.is_empty() {
                host.system_packages = prev_system_packages;
            }
        }
        if self.wsl_progress.is_none() {
            for update in prev_wsl_updates {
                let key = chipacabra_app::update_key(&update);
                if !host
                    .updates
                    .iter()
                    .any(|u| chipacabra_app::update_key(u) == key)
                {
                    host.updates.push(update);
                }
            }
            if host.wsl_packages.is_empty() {
                host.wsl_packages = prev_wsl_packages;
            }
        }

        self.errors.extend(host.errors.clone());
        self.errors.sort();
        self.errors.dedup();
        self.failed_operations.clear();
        self.results = host;
        self.update_selected.clear();
        self.selected_apps.clear();
        self.leftover_selected.clear();
        self.action_selected.clear();
        self.blockers.clear();
        self.preflight_blocker_map.clear();
        self.preflight_checked_keys.clear();
        self.check_percent = 100;
        self.quarantine = chipacabra_app::cleanup::quarantine_list();
        self.finish_check_phase_if_idle();
        self.persist_check_cache();
        self.clamp_cursor();
        self.ensure_startup_auto_scan();
        self.request_preflight_for_current();

        let count = self.results.updates.len();
        let skipped = self.results.skipped.len();
        let unmanaged = self.results.unmanaged.len();
        let notes = [
            (skipped > 0).then(|| format!("; {skipped} skipped")),
            (unmanaged > 0).then(|| format!("; {unmanaged} without an update source")),
        ]
        .into_iter()
        .flatten()
        .collect::<String>();
        self.status = if !self.errors.is_empty() {
            format!(
                "{count} update(s) available; {} provider error(s) were recorded{notes}",
                self.errors.len()
            )
        } else if count == 0 {
            format!("everything is up to date{notes}")
        } else {
            format!("{count} update(s) available{notes}")
        };
    }

    /// Merges independent system-update check results cleanly without duplicating old entries.
    fn on_system_checked(&mut self, system: chipacabra_app::CheckResults) {
        self.has_cached_results = true;
        self.results.updates.retain(|update| !update.is_system());
        self.results.updates.extend(system.updates);
        self.results.system_packages = system.system_packages;
        self.results.hints.extend(system.hints);
        self.results.security.extend(system.security);
        self.results.warnings.extend(system.warnings);
        for err in system.errors {
            if !self.errors.contains(&err) {
                self.errors.push(err);
            }
        }
        self.persist_check_cache();
        self.clamp_cursor();
        self.request_preflight_for_current();
    }

    /// Replaces WSL entries cleanly when background WSL2 check completes.
    fn replace_wsl_results(&mut self, wsl: chipacabra_app::CheckResults) {
        self.results
            .updates
            .retain(|u| u.scope.wsl_distro().is_none());
        self.results
            .skipped
            .retain(|u| u.scope.wsl_distro().is_none());
        self.results.wsl_packages.clear();
        self.results.leftovers.retain(|item| {
            !matches!(
                item.kind,
                chipacabra_core::leftovers::LeftoverKind::WslResidualConfig
                    | chipacabra_core::leftovers::LeftoverKind::WslOrphanedPackage
            )
        });
        self.results.extend(wsl);
    }
}
