//! Public autostart inventory types shared by every frontend.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Where an autostart entry is registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupSource {
    /// `Run` value in the registry.
    RegistryRun,
    /// `RunOnce` value in the registry.
    RegistryRunOnce,
    /// Shortcut or file in a Startup folder.
    StartupFolder,
    /// Windows scheduled task.
    ScheduledTask,
    /// Windows service.
    Service,
    /// Windows driver.
    Driver,
    /// Winlogon shell/userinit or legacy Windows load/run value.
    Winlogon,
    /// Active Setup `StubPath`.
    ActiveSetup,
    /// WMI permanent event subscription.
    WmiSubscription,
    /// Image File Execution Options debugger hijack.
    ImageHijack,
    /// `AppInit` DLL injection.
    AppInit,
    /// Explorer / shell extension entry point.
    ShellExtension,
    /// launchd user or global agent.
    LaunchAgent,
    /// launchd daemon.
    LaunchDaemon,
    /// Login item application (macOS).
    LoginItem,
    /// System extension or kernel extension (macOS).
    SystemExtension,
    /// systemd unit (system or user manager).
    SystemdUnit,
    /// XDG desktop autostart entry.
    XdgAutostart,
    /// Scheduled/cron job.
    Cron,
    /// Shell startup script (rc.local or similar).
    ShellProfile,
    /// Anything else.
    Other,
}

impl StartupSource {
    /// Short stable label used in text output and identifiers.
    pub fn key(self) -> &'static str {
        match self {
            Self::RegistryRun => "run",
            Self::RegistryRunOnce => "run-once",
            Self::StartupFolder => "startup-folder",
            Self::ScheduledTask => "task",
            Self::Service => "service",
            Self::Driver => "driver",
            Self::Winlogon => "winlogon",
            Self::ActiveSetup => "active-setup",
            Self::WmiSubscription => "wmi",
            Self::ImageHijack => "image-hijack",
            Self::AppInit => "appinit",
            Self::ShellExtension => "shell-extension",
            Self::LaunchAgent => "launch-agent",
            Self::LaunchDaemon => "launch-daemon",
            Self::LoginItem => "login-item",
            Self::SystemExtension => "system-extension",
            Self::SystemdUnit => "systemd",
            Self::XdgAutostart => "xdg-autostart",
            Self::Cron => "cron",
            Self::ShellProfile => "shell-profile",
            Self::Other => "other",
        }
    }
}

/// Whether the entry belongs to the current user or the whole machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupScope {
    /// Only the current user session.
    User,
    /// Every user / system boot.
    Machine,
}

/// What makes the entry start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupTrigger {
    /// Started during system boot (daemons, services, drivers).
    Boot,
    /// Started when the user logs in.
    Login,
    /// Loaded together with the desktop shell / Explorer.
    Shell,
    /// Runs on a timer or schedule.
    Periodic,
    /// Runs event-driven or on demand.
    OnDemand,
    /// Trigger could not be determined.
    Unknown,
}

impl StartupTrigger {
    /// Short stable label used in text output and identifiers.
    pub fn key(self) -> &'static str {
        match self {
            Self::Boot => "boot",
            Self::Login => "login",
            Self::Shell => "shell",
            Self::Periodic => "periodic",
            Self::OnDemand => "on-demand",
            Self::Unknown => "unknown",
        }
    }
}

/// Whether the entry is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupState {
    /// Enabled and eligible to start.
    Enabled,
    /// Disabled by a native OS toggle or override.
    Disabled,
    /// State not available.
    Unknown,
}

impl StartupState {
    /// Short stable label.
    pub fn key(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Unknown => "unknown",
        }
    }
}

/// One autostart entry.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent inventory flags rendered separately in the UI"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    /// Stable identifier for this entry.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Registration mechanism.
    pub source: StartupSource,
    /// User or machine scope.
    pub scope: StartupScope,
    /// What starts the entry.
    pub trigger: StartupTrigger,
    /// Current enabled/disabled state.
    pub state: StartupState,
    /// Whether the entry belongs to the advanced extension-point group.
    pub advanced: bool,
    /// Whether the entry belongs to the OS vendor or a distro package.
    pub system: bool,
    /// Whether the entry is hidden from the normal OS UI.
    pub hidden: bool,
    /// Whether the referenced executable is missing.
    pub orphaned: bool,
    /// Referenced executable, when known.
    pub program: Option<String>,
    /// Full command line.
    pub command: String,
    /// Trigger/description detail.
    pub detail: String,
    /// Configuration location (registry key, file path or command source).
    pub location: String,
    /// Developer or publisher, when known.
    pub publisher: Option<String>,
    /// Live state, when known (for example `running (PID 812)`).
    pub live: Option<String>,
    /// Whether the process/service is running now (`None` when unknown).
    #[serde(default)]
    pub running: Option<bool>,
    /// Whether the entry has a native enable/disable mechanism.
    #[serde(default)]
    pub can_toggle: bool,
    /// Whether the entry can be stopped now.
    #[serde(default)]
    pub can_stop: bool,
    /// Whether the entry can be started now.
    #[serde(default)]
    pub can_start: bool,
    /// Whether the entry can be deleted safely (with backup).
    #[serde(default)]
    pub can_delete: bool,
}

impl StartupEntry {
    /// Creates an entry with default flags.
    pub(crate) fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        source: StartupSource,
        scope: StartupScope,
        trigger: StartupTrigger,
        location: impl Into<String>,
        command: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            source,
            scope,
            trigger,
            state: StartupState::Enabled,
            advanced: false,
            system: false,
            hidden: false,
            orphaned: false,
            program: None,
            command: command.into(),
            detail: String::new(),
            location: location.into(),
            publisher: None,
            live: None,
            running: None,
            can_toggle: false,
            can_stop: false,
            can_start: false,
            can_delete: false,
        }
    }

    /// Marks the entry orphaned when its executable is an absolute path that no longer exists.
    pub(crate) fn detect_orphan(mut self) -> Self {
        if let Some(program) = self.program.as_deref()
            && Path::new(program).is_absolute()
            && !Path::new(program).exists()
        {
            self.orphaned = true;
        }
        self
    }

    /// Finds the installed application that owns this entry, when confident.
    pub fn linked_app<'a>(
        &self,
        apps: &'a [crate::model::InstalledApp],
    ) -> Option<&'a crate::model::InstalledApp> {
        let program = self
            .program
            .as_deref()
            .map(|program| program.replace('/', "\\").to_lowercase());
        let mut name_match: Option<&crate::model::InstalledApp> = None;
        for app in apps {
            let bundle = app
                .meta
                .bundle_path
                .as_ref()
                .or(app.install.location.as_ref())
                .map(|path| path.display().to_string().replace('/', "\\").to_lowercase());
            if let (Some(program), Some(base)) = (program.as_deref(), bundle.as_deref())
                && !base.is_empty()
                && (program == base
                    || program.starts_with(&format!("{base}\\"))
                    || program.starts_with(&format!("{base}/")))
            {
                return Some(app);
            }
            let exe = app
                .install
                .executable
                .as_ref()
                .map(|path| path.display().to_string().replace('/', "\\").to_lowercase());
            if let (Some(program), Some(exe)) = (program.as_deref(), exe.as_deref())
                && program == exe
            {
                return Some(app);
            }
            if let Some(bundle_id) = app.meta.bundle_id.as_deref() {
                let bundle_id = bundle_id.to_lowercase();
                let label = self.name.to_lowercase();
                if label == bundle_id
                    || label.starts_with(&format!("{bundle_id}."))
                    || label.starts_with(&format!("{bundle_id}-"))
                {
                    return Some(app);
                }
            }
            let normalized = crate::scan::normalize::name(&app.name);
            let entry_name = crate::scan::normalize::name(&self.name);
            if !normalized.is_empty()
                && (normalized == entry_name
                    || program.as_deref().is_some_and(|program| {
                        program
                            .rsplit(['\\', '/'])
                            .next()
                            .is_some_and(|file| file.contains(&normalized))
                    }))
            {
                name_match = Some(app);
            }
        }
        name_match
    }
}

/// Result of one autostart scan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupReport {
    /// Collected entries.
    pub entries: Vec<StartupEntry>,
    /// Sources that could not be read or need a detailed scan.
    pub warnings: Vec<String>,
    /// Localized counterparts aligned with [`Self::warnings`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warning_messages: Vec<crate::i18n::TextMessage>,
    /// Whether the detailed (administrator) scan was performed.
    pub detailed: bool,
}

impl StartupReport {
    /// Number of enabled entries in the report.
    pub fn enabled_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.state == StartupState::Enabled)
            .count()
    }

    /// Entries visible in the basic (non-advanced) view.
    pub fn basic_entries(&self) -> Vec<&StartupEntry> {
        self.entries
            .iter()
            .filter(|entry| !entry.advanced && !entry.system)
            .collect()
    }

    /// Entries visible when "advanced" is enabled.
    pub fn advanced_entries(&self) -> &[StartupEntry] {
        &self.entries
    }
}
