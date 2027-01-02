//! Worker event, pending confirmation and operation result types for the TUI.

use chipacabra_app::cleanup::LeftoverChoice;
use chipacabra_app::self_update::{FullInstallOutcome, FullUpdatePlan, UpdateStepEvent};
use chipacabra_app::settings::{SyncInfo, SyncOutcome};
use chipacabra_app::{
    AppEvent, BatchUninstallPlan, CheckResults, DoctorFixReport, InstallSummary,
    LeftoverBatchSummary, MaintenanceSummary, UninstallBatchSummary,
};
use chipacabra_core::automation::ScheduleStatus;
use chipacabra_core::doctor::Check;
use chipacabra_core::gist_sync::GistSummary;
use chipacabra_core::github_device::{DeviceLogin, GithubStatus};
use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::matching::RepoMatch;
use chipacabra_core::model::AppUpdate;
use chipacabra_core::ops::PackageCandidate;
use chipacabra_core::providers::github::RepoPreview;

/// macOS Touch ID availability and sudo status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TouchIdInfo {
    /// Whether this Mac has Touch ID hardware.
    pub available: bool,
    /// Whether `pam_tid.so` is enabled in `/etc/pam.d/sudo_local`.
    pub enabled: bool,
}

/// One destructive action waiting for confirmation.
#[derive(Debug)]
pub(crate) enum PendingAction {
    /// Clean selected leftovers.
    Clean { items: Vec<LeftoverChoice> },
    /// Run selected maintenance actions.
    Maintenance { actions: Vec<(String, String)> },
    /// Clean one specific path belonging to a maintenance action.
    MaintenancePath {
        provider: String,
        action_id: String,
        path: String,
    },
    /// Run an interactive AUR helper session after optional repository updates.
    Aur {
        updates: Vec<AppUpdate>,
        regular: Vec<AppUpdate>,
        all: bool,
        helper: chipacabra_core::aur::AurHelper,
    },
    /// Run safe doctor fixes.
    DoctorFix,
    /// Delete the linked GitHub Gist remotely and locally.
    DeleteGist,
    /// Remove a learned source rule from the profile.
    RemoveSource { name: String, provider: String },
}

/// Confirmation modal state.
#[derive(Debug)]
pub(crate) struct ConfirmState {
    /// Question shown to the user.
    pub prompt: String,
    /// Action executed on confirmation.
    pub action: PendingAction,
}

/// Result of one background mutating operation.
#[derive(Debug)]
pub(crate) enum OperationResult {
    /// Install batch summary.
    Install(InstallSummary),
    /// Uninstall batch summary.
    Uninstall(UninstallBatchSummary),
    /// Leftover cleanup summary.
    Cleanup(LeftoverBatchSummary),
    /// Maintenance summaries and failures.
    Maintenance {
        summaries: Vec<MaintenanceSummary>,
        errors: Vec<String>,
    },
    /// Doctor fix report.
    Doctor(DoctorFixReport),
    /// Undo report.
    Undo(chipacabra_core::quarantine::UndoReport),
}

/// Events sent by background worker threads.
#[derive(Debug)]
pub(crate) enum WorkerEvent {
    /// Host application provider check progress.
    HostProgress {
        generation: u64,
        label: String,
        percent: u8,
    },
    /// Host provider check finished.
    Checked {
        generation: u64,
        result: Result<CheckResults, String>,
    },
    /// System provider check progress.
    SystemProgress {
        generation: u64,
        label: String,
        percent: u8,
    },
    /// System provider check finished.
    SystemChecked {
        generation: u64,
        result: Result<CheckResults, String>,
    },
    /// Background WSL2 check progress.
    WslProgress {
        generation: u64,
        label: String,
        percent: u8,
    },
    /// Background WSL2 check finished.
    WslChecked {
        generation: u64,
        result: Result<CheckResults, String>,
    },
    /// Background autostart scan finished.
    StartupLoaded(Result<chipacabra_core::autostart::StartupReport, String>),
    /// Background autostart action finished.
    StartupActionDone {
        action: chipacabra_core::autostart::StartupAction,
        result: Result<chipacabra_core::autostart::StartupActionResult, String>,
    },
    /// Background doctor checks finished.
    DoctorLoaded(Vec<Check>),
    /// Background maintenance plan finished.
    MaintenanceLoaded(Vec<MaintenanceAction>),
    /// Background uninstall preview plan finished.
    UninstallPlanned(Result<Vec<BatchUninstallPlan>, String>),
    /// Background Find Source search finished.
    LearnSearched {
        app_name: String,
        matches: Result<Vec<RepoMatch>, String>,
        packages: Vec<PackageCandidate>,
    },
    /// Background repository release preview finished.
    LearnPreviewed {
        app_name: String,
        repo: String,
        preview: Result<RepoPreview, String>,
    },
    /// Background rule write from Find Source finished.
    LearnSaved {
        app_name: String,
        source: String,
        result: Result<(), String>,
    },
    /// Background source rule removal finished.
    SourceRuleRemoved {
        name: String,
        provider: String,
        result: Result<bool, String>,
    },
    /// Background skip/unskip mutation finished.
    SkipDone {
        update: Box<AppUpdate>,
        skipped: bool,
        until: Option<String>,
        result: Result<bool, String>,
    },
    /// Background preflight blocker check for one focused update finished.
    PreflightBlockers {
        key: String,
        blockers: Vec<chipacabra_core::blockers::Blocker>,
    },
    /// Background leftover refresh (after undo) finished.
    LeftoversRefreshed(Vec<chipacabra_core::leftovers::Leftover>),
    /// Settings status loaded (GitHub + Sync + Scheduler + Touch ID).
    SettingsLoaded {
        github: GithubStatus,
        sync: SyncInfo,
        schedule: ScheduleStatus,
        touch_id: TouchIdInfo,
    },
    /// macOS Touch ID enable finished.
    TouchIdUpdated(Result<TouchIdInfo, String>),
    /// GitHub Device Flow code received.
    GithubDeviceStarted(Result<DeviceLogin, String>),
    /// GitHub auth updated (Device Flow / PAT / logout).
    GithubUpdated(Result<GithubStatus, String>),
    /// Private Gist list loaded.
    GistsLoaded(Result<Vec<GistSummary>, String>),
    /// Gist sync action completed (report or rule conflicts).
    SyncCompleted(Result<SyncOutcome, String>),
    /// Gist disconnect or delete completed.
    SyncInfoUpdated(Result<SyncInfo, String>),
    /// Scheduler action completed.
    ScheduleUpdated(Result<(String, ScheduleStatus), String>),
    /// Background self-update check finished.
    SelfUpdateChecked(Result<Option<Box<FullUpdatePlan>>, String>),
    /// Background self-update step progress.
    SelfUpdateProgress(UpdateStepEvent),
    /// Background self-update install finished.
    SelfUpdateInstalled(Result<FullInstallOutcome, String>),
    /// Mid-operation progress or item result.
    Event(AppEvent),
    /// A mutating operation finished.
    Finished(OperationResult),
    /// A background operation failed before finishing.
    Failed(String),
}
