//! Progress and completion handlers for mutating TUI operations.

use std::time::Instant;

use chipacabra_app::AppEvent;

use super::App;
use crate::tui::model::{OperationResult, Phase};
use crate::tui::worker;

impl App {
    /// Applies progress or per-item result events.
    pub(super) fn apply_app_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::CheckProgress { label, percent } => {
                self.check_percent = percent;
                self.check_stages.push((percent, label.clone()));
                if self.check_stages.len() > 8 {
                    self.check_stages.remove(0);
                }
                self.set_status(format!("{label} ({percent}%)"));
            }
            AppEvent::InstallProgress(progress) => {
                self.progress = Some((progress.done, progress.total, progress.name.clone()));
                self.install_stage = Some("preparing".to_owned());
                self.stage_started = Some(Instant::now());
                self.set_status(format!(
                    "installing {}/{}: {}",
                    (progress.done + 1).min(progress.total.max(1)),
                    progress.total,
                    progress.name
                ));
                self.push_log(format!("installing {}", progress.name));
            }
            AppEvent::InstallStage(stage) => {
                let detail = stage
                    .detail
                    .as_deref()
                    .map_or_else(String::new, |detail| format!(" — {detail}"));
                self.install_stage = Some(format!("{}{detail}", stage.stage));
                self.set_status(format!(
                    "installing {}/{}: {} — {}{detail}",
                    (stage.done + 1).min(stage.total.max(1)),
                    stage.total,
                    stage.name,
                    stage.stage
                ));
            }
            AppEvent::InstallResult(result) => {
                if result.ok {
                    self.results.remove_target(&result.key);
                    self.push_log(format!("done: {}", result.name));
                    self.update_selected.remove(&result.key);
                } else {
                    let error = result.error.as_deref().unwrap_or("update failed");
                    self.failed_updates
                        .push((result.key.clone(), format!("{}: {error}", result.name)));
                    self.push_log(format!("failed: {}: {error}", result.name));
                    if !result.blockers.is_empty() {
                        self.blockers = result.blockers;
                        let list = chipacabra_core::blockers::describe(&self.blockers);
                        self.set_status(format!(
                            "{} is blocked by {list} — press c to close and retry",
                            result.name
                        ));
                    }
                }
                self.clamp_cursor();
            }
            AppEvent::UninstallProgress(progress) => {
                self.progress = Some((progress.done, progress.total, progress.name.clone()));
                self.set_status(format!(
                    "uninstalling {}/{}: {}",
                    (progress.done + 1).min(progress.total.max(1)),
                    progress.total,
                    progress.name
                ));
                self.push_log(format!("uninstalling {}", progress.name));
            }
            AppEvent::UninstallResult(result) => {
                let warnings = result
                    .summary
                    .as_ref()
                    .map_or_default(|summary| summary.warnings.clone());
                if result.ok {
                    self.results.remove_target(&result.key);
                    self.push_log(format!("removed: {}", result.name));
                } else {
                    let error = result.error.as_deref().unwrap_or("uninstall failed");
                    let detail = format!("{}: {error}", result.name);
                    self.push_log(format!("failed: {detail}"));
                    self.failed_operations.push(detail);
                }
                for warning in warnings {
                    self.push_log(format!("warning: {warning}"));
                }
                self.clamp_cursor();
            }
            AppEvent::CleanupProgress(progress) => {
                let label = if progress.kind == "maintenance" {
                    progress.action_id.as_deref().unwrap_or(&progress.label)
                } else {
                    &progress.label
                };
                let current = progress
                    .current
                    .unwrap_or_else(|| format!("{} item(s)", progress.done));
                self.set_status(format!("cleaning {label}: {current}"));
            }
        }
    }

    /// Applies the terminal result of a mutating operation.
    pub(super) fn apply_finished(&mut self, result: OperationResult) {
        self.phase = Phase::Ready;
        self.operation_context = None;
        self.progress = None;
        self.install_stage = None;
        self.stage_started = None;
        self.blockers.clear();
        self.preflight_blocker_map.clear();
        match result {
            OperationResult::Install(summary) => self.finish_install(summary),
            OperationResult::Uninstall(summary) => self.finish_uninstall(summary),
            OperationResult::Cleanup(summary) => self.finish_cleanup(summary),
            OperationResult::Maintenance { summaries, errors } => {
                self.finish_maintenance(summaries, errors);
            }
            OperationResult::Doctor(report) => self.finish_doctor(report),
            OperationResult::Undo(report) => self.finish_undo(&report),
        }
        self.persist_check_cache();
        self.reload_history();
        self.quarantine = chipacabra_app::cleanup::quarantine_list();
    }

    fn finish_install(&mut self, summary: chipacabra_app::InstallSummary) {
        self.log_path = summary.log_path.clone().map(std::path::PathBuf::from);
        let verb = if summary.cancelled {
            "installation cancelled"
        } else {
            "installation finished"
        };
        self.set_status(format!(
            "{verb}: {} succeeded, {} failed",
            summary.succeeded, summary.failed
        ));
        self.push_log(format!(
            "finished: {} succeeded, {} failed",
            summary.succeeded, summary.failed
        ));
        self.clamp_cursor();
        self.resume_pending_aur(summary.failed, summary.cancelled);
    }

    fn finish_uninstall(&mut self, summary: chipacabra_app::UninstallBatchSummary) {
        if let Some(path) = &summary.log_path {
            self.log_path = Some(std::path::PathBuf::from(path));
        }
        self.selected_apps.clear();
        let verb = if summary.cancelled {
            "uninstall cancelled"
        } else {
            "uninstall finished"
        };
        self.set_status(format!(
            "{verb}: {} succeeded, {} failed",
            summary.succeeded, summary.failed
        ));
        self.push_log(format!(
            "{verb}: {} succeeded, {} failed",
            summary.succeeded, summary.failed
        ));
        if summary.succeeded > 0 && self.startup_report.is_some() {
            let detailed = self
                .startup_report
                .as_ref()
                .is_some_and(|report| report.detailed);
            self.start_autostart_scan(detailed);
        }
        self.clamp_cursor();
    }

    fn finish_cleanup(&mut self, summary: chipacabra_app::LeftoverBatchSummary) {
        let succeeded = summary.results.iter().filter(|result| result.ok).count();
        let failed = summary.results.len().saturating_sub(succeeded);
        for result in &summary.results {
            if result.ok {
                self.results.leftovers.retain(|item| item.id != result.id);
                self.push_log(format!("cleaned: {}", result.name));
            } else {
                self.push_log(format!(
                    "failed: {}: {}",
                    result.name,
                    result.error.as_deref().unwrap_or("cleanup failed")
                ));
            }
        }
        self.leftover_selected.clear();
        self.set_status(format!(
            "cleanup finished: {succeeded} cleaned, {failed} failed"
        ));
        self.clamp_cursor();
    }

    fn finish_maintenance(
        &mut self,
        summaries: Vec<chipacabra_app::MaintenanceSummary>,
        errors: Vec<String>,
    ) {
        let succeeded = summaries.len();
        for summary in &summaries {
            if let Some(path) = &summary.log_path {
                self.log_path = Some(std::path::PathBuf::from(path));
            }
            self.push_log(format!(
                "cleaned: {} ({} item(s))",
                summary.action_id, summary.removed_items
            ));
        }
        for error in &errors {
            self.push_log(format!("failed: {error}"));
        }
        self.errors.extend(errors.iter().cloned());
        self.action_selected.clear();
        self.set_status(format!(
            "maintenance finished: {succeeded} action(s) succeeded, {} failed",
            errors.len()
        ));
        if succeeded > 0 {
            self.reload_maintenance();
        }
    }

    fn finish_doctor(&mut self, report: chipacabra_app::DoctorFixReport) {
        if !report.checks.is_empty() {
            self.doctor_checks.clone_from(&report.checks);
        }
        for fixed in &report.fixed {
            self.push_log(format!("fixed: {fixed}"));
        }
        for manual in &report.manual {
            self.push_log(format!("manual: {manual}"));
        }
        for failed in &report.failed {
            self.push_log(format!("failed: {failed}"));
        }
        self.set_status(format!(
            "doctor fix finished: {} fixed, {} manual, {} failed",
            report.fixed.len(),
            report.manual.len(),
            report.failed.len()
        ));
        let recheck = report.should_recheck;
        if let Some(modal) = self.doctor_modal.as_mut() {
            modal.last_report = Some(report);
        }
        if recheck {
            self.start_check();
        }
    }

    fn finish_undo(&mut self, report: &chipacabra_core::quarantine::UndoReport) {
        self.set_status(format!(
            "restored operation {}: {} path(s), {} registry key(s)",
            report.id,
            report.restored_paths.len(),
            report.restored_registry_keys.len()
        ));
        self.push_log(format!("restored operation {}", report.id));
        self.leftover_selected.clear();
        if self.workers_enabled() {
            worker::spawn_replan_leftovers(self.tx.clone());
        } else {
            self.results.leftovers = chipacabra_app::cleanup::plan_leftovers();
            self.clamp_cursor();
        }
        if self.startup_report.is_some() {
            let detailed = self.startup_report.as_ref().is_some_and(|r| r.detailed);
            self.start_autostart_scan(detailed);
        }
    }
}
