//! Background workers for checking, installing, uninstalling, cleanup and diagnostics.
//!
//! Every worker delegates to `chipacabra-app` and reports results through a
//! shared `mpsc::Sender<WorkerEvent>` so multiple non-mutating tasks (for
//! example host apps check, system check, WSL2 scan, doctor and maintenance
//! plan) can run concurrently without blocking the terminal event loop.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;

use chipacabra_app::removal::UninstallSelection;
use chipacabra_app::{AppEvent, CheckMode, CheckRequest, OperationContext};
use chipacabra_core::config::Profile;
use chipacabra_core::model::AppUpdate;

use super::model::{OperationResult, WorkerEvent};

#[path = "worker_account.rs"]
mod account;
pub(super) use account::*;

/// Spawns a host application provider check (with optional Gist auto-sync).
pub(super) fn spawn_check_host(
    profile_path: PathBuf,
    generation: u64,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let request = CheckRequest {
            profile_path,
            mode: CheckMode::HostApps,
            sync: true,
        };
        let mut sink = |event: AppEvent| {
            if let AppEvent::CheckProgress { label, percent } = event {
                let _ = tx.send(WorkerEvent::HostProgress {
                    generation,
                    label,
                    percent,
                });
            }
        };
        let result = chipacabra_app::updates::check(&request, &context, &mut sink)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::Checked { generation, result });
    });
}

/// Spawns an independent operating-system / driver / firmware / AUR check.
pub(super) fn spawn_check_system(
    profile_path: PathBuf,
    generation: u64,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let request = CheckRequest {
            profile_path,
            mode: CheckMode::System,
            sync: false,
        };
        let mut sink = |event: AppEvent| {
            if let AppEvent::CheckProgress { label, percent } = event {
                let _ = tx.send(WorkerEvent::SystemProgress {
                    generation,
                    label,
                    percent,
                });
            }
        };
        let result = chipacabra_app::updates::check(&request, &context, &mut sink)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::SystemChecked { generation, result });
    });
}

/// Spawns a background WSL2 check on Windows.
pub(super) fn spawn_check_wsl(
    profile_path: PathBuf,
    generation: u64,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let request = CheckRequest {
            profile_path,
            mode: CheckMode::Wsl,
            sync: false,
        };
        let mut sink = |event: AppEvent| {
            if let AppEvent::CheckProgress { label, percent } = event {
                let _ = tx.send(WorkerEvent::WslProgress {
                    generation,
                    label,
                    percent,
                });
            }
        };
        let result = chipacabra_app::updates::check(&request, &context, &mut sink)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::WslChecked { generation, result });
    });
}

/// Spawns background environment diagnostics (`cpc doctor`).
pub(super) fn spawn_doctor(profile_path: PathBuf, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let checks = chipacabra_app::diagnostics::doctor_checks(Some(&profile_path));
        let _ = tx.send(WorkerEvent::DoctorLoaded(checks));
    });
}

/// Spawns background source cache maintenance planning.
pub(super) fn spawn_maintenance_plan(providers: Vec<String>, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let actions = chipacabra_app::cleanup::maintenance_plan(&providers);
        let _ = tx.send(WorkerEvent::MaintenanceLoaded(actions));
    });
}

/// Spawns background uninstall preview planning for one or more applications.
pub(super) fn spawn_plan_uninstall(updates: Vec<AppUpdate>, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let result = chipacabra_app::removal::plan_uninstall_batch(&updates)
            .map_err(|error| error.to_string());
        let _ = tx.send(WorkerEvent::UninstallPlanned(result));
    });
}

/// Installs selected updates on a background thread.
pub(super) fn spawn_install(
    profile: Profile,
    updates: Vec<AppUpdate>,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let mut sink = |event: AppEvent| {
            let _ = tx.send(WorkerEvent::Event(event));
        };
        let summary =
            chipacabra_app::install::install_batch(&profile, &updates, &context, &mut sink);
        let _ = tx.send(WorkerEvent::Finished(OperationResult::Install(summary)));
    });
}

/// Uninstalls applications on a background thread.
pub(super) fn spawn_uninstall(
    updates: Vec<AppUpdate>,
    selections: Vec<UninstallSelection>,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let mut sink = |event: AppEvent| {
            let _ = tx.send(WorkerEvent::Event(event));
        };
        match chipacabra_app::removal::uninstall_batch(&updates, &selections, &context, &mut sink) {
            Ok(summary) => {
                let _ = tx.send(WorkerEvent::Finished(OperationResult::Uninstall(summary)));
            }
            Err(error) => {
                let _ = tx.send(WorkerEvent::Failed(error.to_string()));
            }
        }
    });
}

/// Cleans leftovers on a background thread.
pub(super) fn spawn_cleanup(
    items: Vec<chipacabra_app::cleanup::LeftoverChoice>,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let mut sink = |event: AppEvent| {
            let _ = tx.send(WorkerEvent::Event(event));
        };
        let summary = chipacabra_app::cleanup::clean_leftovers(&items, &context, &mut sink);
        let _ = tx.send(WorkerEvent::Finished(OperationResult::Cleanup(summary)));
    });
}

/// Runs selected maintenance actions sequentially on a background thread.
pub(super) fn spawn_maintenance(
    actions: Vec<(String, String)>,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let mut summaries = Vec::new();
        let mut errors = Vec::new();
        for (provider, action_id) in actions {
            let mut sink = |event: AppEvent| {
                let _ = tx.send(WorkerEvent::Event(event));
            };
            match chipacabra_app::cleanup::run_maintenance(
                &provider, &action_id, None, &context, &mut sink,
            ) {
                Ok(summary) => summaries.push(summary),
                Err(error) => errors.push(format!("{provider}/{action_id}: {error}")),
            }
        }
        let _ = tx.send(WorkerEvent::Finished(OperationResult::Maintenance {
            summaries,
            errors,
        }));
    });
}

/// Cleans one specific path belonging to a maintenance action on a background thread.
pub(super) fn spawn_maintenance_path(
    provider: String,
    action_id: String,
    path: String,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(move || {
        let mut sink = |event: AppEvent| {
            let _ = tx.send(WorkerEvent::Event(event));
        };
        let mut summaries = Vec::new();
        let mut errors = Vec::new();
        match chipacabra_app::cleanup::run_maintenance(
            &provider,
            &action_id,
            Some(&path),
            &context,
            &mut sink,
        ) {
            Ok(summary) => summaries.push(summary),
            Err(error) => errors.push(format!("{provider}/{action_id}: {error}")),
        }
        let _ = tx.send(WorkerEvent::Finished(OperationResult::Maintenance {
            summaries,
            errors,
        }));
    });
}

/// Undoes the newest (or named) quarantined cleanup.
pub(super) fn spawn_undo(id: Option<String>, context: OperationContext, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        match chipacabra_app::cleanup::undo_quarantine(id.as_deref(), &context) {
            Ok(report) => {
                let _ = tx.send(WorkerEvent::Finished(OperationResult::Undo(report)));
            }
            Err(error) => {
                let _ = tx.send(WorkerEvent::Failed(error.to_string()));
            }
        }
    });
}

/// Re-scans leftovers in the background (e.g. after Quarantine Undo).
pub(super) fn spawn_replan_leftovers(tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let leftovers = chipacabra_app::cleanup::plan_leftovers();
        let _ = tx.send(WorkerEvent::LeftoversRefreshed(leftovers));
    });
}

/// Detects blocking processes for one focused update without stalling the UI loop.
pub(super) fn spawn_preflight_blockers(update: AppUpdate, tx: Sender<WorkerEvent>) {
    thread::spawn(move || {
        let key = chipacabra_app::update_key(&update);
        let blockers = chipacabra_app::updates::detect_blockers(&update);
        let _ = tx.send(WorkerEvent::PreflightBlockers { key, blockers });
    });
}

/// Runs safe environment fixes on a background thread.
pub(super) fn spawn_doctor_fix(
    profile_path: PathBuf,
    context: OperationContext,
    tx: Sender<WorkerEvent>,
) {
    thread::spawn(
        move || match chipacabra_app::diagnostics::doctor_fix(&profile_path, &context) {
            Ok(report) => {
                let _ = tx.send(WorkerEvent::Finished(OperationResult::Doctor(report)));
            }
            Err(error) => {
                let _ = tx.send(WorkerEvent::Failed(error.to_string()));
            }
        },
    );
}
