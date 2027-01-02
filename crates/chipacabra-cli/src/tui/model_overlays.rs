//! Overlay and modal state types for the TUI.

use chipacabra_app::DoctorFixReport;
use chipacabra_core::autostart::{StartupEntry, StartupSource, StartupTrigger};
use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::model::{AppUpdate, UpdateCategory};

/// Segmented entity sub-tabs inside the Startup section.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum StartupSubTab {
    /// All visible autostart entries.
    #[default]
    All,
    /// Login applications and agents.
    Apps,
    /// Scheduled tasks, cron jobs, timers and startup scripts.
    Tasks,
    /// System services, drivers and daemons.
    Services,
    /// Advanced OS hooks and shell extensions.
    Extensions,
}

impl StartupSubTab {
    /// All sub-tabs in display order.
    pub(crate) const ALL: [Self; 5] = [
        Self::All,
        Self::Apps,
        Self::Tasks,
        Self::Services,
        Self::Extensions,
    ];

    /// Localization key for this sub-tab's label.
    pub(crate) fn label_key(self) -> &'static str {
        match self {
            Self::All => "startup.tabAll",
            Self::Apps => "startup.tabApps",
            Self::Tasks => "startup.tabTasks",
            Self::Services => "startup.tabServices",
            Self::Extensions => "startup.tabExtensions",
        }
    }

    /// Classifies one autostart entry into its entity sub-tab.
    pub(crate) fn category_of(entry: &StartupEntry) -> Self {
        match entry.source {
            StartupSource::Winlogon
            | StartupSource::ActiveSetup
            | StartupSource::WmiSubscription
            | StartupSource::ImageHijack
            | StartupSource::AppInit
            | StartupSource::ShellExtension
            | StartupSource::Other => Self::Extensions,
            StartupSource::Service
            | StartupSource::Driver
            | StartupSource::LaunchDaemon
            | StartupSource::SystemExtension => Self::Services,
            StartupSource::SystemdUnit => {
                if entry.trigger == StartupTrigger::Periodic {
                    Self::Tasks
                } else {
                    Self::Services
                }
            }
            StartupSource::ScheduledTask | StartupSource::Cron | StartupSource::ShellProfile => {
                Self::Tasks
            }
            StartupSource::RegistryRun
            | StartupSource::RegistryRunOnce
            | StartupSource::StartupFolder
            | StartupSource::LaunchAgent
            | StartupSource::LoginItem
            | StartupSource::XdgAutostart => {
                if is_script_entry(entry) {
                    Self::Tasks
                } else {
                    Self::Apps
                }
            }
        }
    }
}

/// Whether an entry launches a script file directly.
fn is_script_entry(entry: &StartupEntry) -> bool {
    const EXTENSIONS: &[&str] = &[
        ".bat", ".cmd", ".ps1", ".vbs", ".vbe", ".js", ".jse", ".wsf", ".sh", ".bash", ".zsh",
        ".py", ".pyw",
    ];
    let target = entry
        .program
        .as_deref()
        .filter(|program| !program.trim().is_empty())
        .unwrap_or(&entry.command)
        .trim()
        .to_ascii_lowercase();
    EXTENSIONS.iter().any(|ext| target.ends_with(ext))
}

/// Delete confirmation modal for one autostart entry.
#[derive(Debug, Clone)]
pub(crate) struct StartupDeleteModal {
    /// Entry id.
    pub entry_id: String,
    /// Entry display name.
    pub name: String,
    /// Also quarantine related leftovers.
    pub clean_related: bool,
    /// Linked application name, when found.
    pub linked_name: Option<String>,
    /// Linked application uninstall key, when uninstallable.
    pub linked_key: Option<String>,
    /// Also uninstall the linked application.
    pub uninstall_app: bool,
    /// Whether this entry is a service or driver requiring an extra warning.
    pub service_warning: bool,
}

/// Environment diagnostics (Doctor) modal state.
#[derive(Debug, Clone)]
pub(crate) struct DoctorModal {
    /// Highlighted check index.
    pub cursor: usize,
    /// Vertical scroll offset for viewing errors and fix reports below checks.
    pub scroll: u16,
    /// Last fix report, when `f` has been run.
    pub last_report: Option<DoctorFixReport>,
}

/// Scrollable text overlay for details, logs, release notes and help.
#[derive(Debug, Clone)]
pub(crate) struct DetailOverlay {
    /// Popup title including key hints.
    pub title: String,
    /// Lines of text.
    pub lines: Vec<String>,
    /// Current vertical scroll offset.
    pub scroll: u16,
    /// Whether this overlay is the Session Log (for `L` toggle-close).
    pub is_log: bool,
    /// Whether this overlay is Help (for `?` toggle-close).
    pub is_help: bool,
}

/// Quarantine / Undo picker modal state.
#[derive(Debug, Clone)]
pub(crate) struct QuarantineModal {
    /// Available quarantine entries, newest first.
    pub entries: Vec<chipacabra_core::quarantine::Manifest>,
    /// Highlighted row index.
    pub cursor: usize,
}

/// Skip duration option inside [`SkipModal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SkipDuration {
    /// Skip for 7 days.
    Days7,
    /// Skip for 30 days.
    Days30,
    /// Skip this version permanently.
    Permanent,
}

impl SkipDuration {
    /// Choices in display order.
    pub(crate) const ALL: [Self; 3] = [Self::Days7, Self::Days30, Self::Permanent];

    /// Optional duration in days (`None` = permanent).
    pub(crate) fn days(self) -> Option<u32> {
        match self {
            Self::Days7 => Some(7),
            Self::Days30 => Some(30),
            Self::Permanent => None,
        }
    }
}

/// Timed-skip confirmation modal matching GUI `SkipDialog`.
#[derive(Debug, Clone)]
pub(crate) struct SkipModal {
    /// Target update being skipped.
    pub update: Box<AppUpdate>,
    /// Selected option index (`0` = 7d, `1` = 30d, `2` = permanent).
    pub cursor: usize,
}

/// One row inside the multi-select categorized [`ProviderFilterModal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProviderFilterRow {
    /// "All sources" clear-filter item.
    All,
    /// Category header toggling all providers in that category.
    Category {
        category: UpdateCategory,
        providers: Vec<String>,
    },
    /// Individual provider toggle row.
    Provider { id: String, count: usize },
}

/// Multi-select source filter modal grouped by category.
#[derive(Debug, Clone)]
pub(crate) struct ProviderFilterModal {
    /// Display rows (All, categories and provider items).
    pub rows: Vec<ProviderFilterRow>,
    /// Highlighted row index.
    pub cursor: usize,
}

/// Per-path maintenance cleanup modal for path-based cache actions.
#[derive(Debug, Clone)]
pub(crate) struct MaintenancePathsModal {
    /// Target maintenance action.
    pub action: MaintenanceAction,
    /// Highlighted path index.
    pub cursor: usize,
}
