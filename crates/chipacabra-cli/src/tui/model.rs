//! Shared state, modal, worker-event and mouse hit-test types for the TUI.

use chipacabra_core::brand::IconColor;

#[path = "model_aur.rs"]
mod aur;
#[path = "model_events.rs"]
mod events;
#[path = "model_hits.rs"]
mod hits;
#[path = "model_overlays.rs"]
mod overlays;

pub(crate) use aur::{AurHandoff, AurHelperPicker, AurUiState};
pub(super) use events::{ConfirmState, OperationResult, PendingAction, TouchIdInfo, WorkerEvent};
pub(super) use hits::{HitMap, HitTarget, ModalButtonId, contains};
pub(super) use overlays::{
    DetailOverlay, DoctorModal, MaintenancePathsModal, ProviderFilterModal, ProviderFilterRow,
    QuarantineModal, SkipDuration, SkipModal, StartupDeleteModal, StartupSubTab,
};

use super::i18n::{Language, Locale};
use super::theme::ThemeMode;

/// User-adjustable TUI preferences persisted in `gui-settings.json`.
#[derive(Debug, Clone)]
pub(super) struct UiPrefs {
    /// Active color theme.
    pub theme_mode: ThemeMode,
    /// Preferred mascot icon color preset.
    pub icon_color: IconColor,
    /// Preferred interface language.
    pub language: Language,
    /// Resolved concrete locale for rendering.
    pub locale: Locale,
    /// Whether mouse capture is enabled.
    pub mouse_enabled: bool,
    /// Whether mouse capture toggled since the last terminal sync.
    pub mouse_dirty: bool,
}

impl UiPrefs {
    /// Loads preferences from local settings, defaulting to Terminal/System/mouse on.
    pub(super) fn load() -> Self {
        let saved = chipacabra_core::gui_settings::load();
        let theme_mode = saved
            .tui_theme
            .as_deref()
            .map_or(ThemeMode::Terminal, ThemeMode::from_str);
        let icon_color = saved
            .icon_color
            .as_deref()
            .map_or(IconColor::Auto, IconColor::from_key);
        let language = saved
            .tui_language
            .as_deref()
            .map_or(Language::System, Language::from_str);
        let locale = language.resolve();
        let mouse_enabled = saved.tui_mouse.unwrap_or(true);
        Self {
            theme_mode,
            icon_color,
            language,
            locale,
            mouse_enabled,
            mouse_dirty: false,
        }
    }

    /// Persists the current preferences into `gui-settings.json`.
    pub(super) fn save(&self) {
        let mut settings = chipacabra_core::gui_settings::load();
        settings.tui_theme = Some(self.theme_mode.as_str().to_owned());
        settings.icon_color = Some(self.icon_color.as_str().to_owned());
        settings.tui_language = Some(self.language.as_str().to_owned());
        settings.tui_mouse = Some(self.mouse_enabled);
        let _ = chipacabra_core::gui_settings::save(&settings);
    }
}

/// Right Inspector split-pane state.
#[derive(Debug, Clone, Copy)]
pub(super) struct InspectorPane {
    /// Whether the Inspector panel is visible (wide terminals).
    pub visible: bool,
    /// Current vertical scroll offset in lines.
    pub scroll: u16,
    /// Maximum scroll offset calculated during the last draw pass.
    pub max_scroll: u16,
}

impl Default for InspectorPane {
    fn default() -> Self {
        Self {
            visible: true,
            scroll: 0,
            max_scroll: 0,
        }
    }
}

/// Live search filter and table sort mode state.
#[derive(Debug, Clone, Default)]
pub(super) struct FilterState {
    /// Current filter text.
    pub text: String,
    /// Whether keystrokes are currently captured by the filter prompt.
    pub editing: bool,
    /// Current update table sort mode.
    pub sort: crate::tui::sort::UpdateSortMode,
}

/// Primary navigation sections shown in the Navigation Rail (matching the GUI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    /// Offered application updates, WSL2 distros and skipped items.
    Updates,
    /// Operating-system updates, drivers, firmware and Flatpak runtimes.
    System,
    /// Installed applications (up to date, WSL2, no update source).
    Apps,
    /// Autostart inventory (Run keys, tasks, services, launchd, systemd, ...).
    Startup,
    /// Leftovers and source cache maintenance.
    Cleanup,
    /// Recorded operation history.
    Activity,
}

impl Section {
    /// Primary sections in display order.
    pub(super) const ALL: [Self; 6] = [
        Self::Updates,
        Self::System,
        Self::Apps,
        Self::Startup,
        Self::Cleanup,
        Self::Activity,
    ];

    /// One-based index in the Navigation Rail.
    pub(super) fn number(self) -> usize {
        match self {
            Self::Updates => 1,
            Self::System => 2,
            Self::Apps => 3,
            Self::Startup => 4,
            Self::Cleanup => 5,
            Self::Activity => 6,
        }
    }

    /// Section for a one-based digit key (`1`..=`6`).
    pub(super) fn from_number(number: usize) -> Option<Self> {
        number
            .checked_sub(1)
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// Next section, wrapping around.
    pub(super) fn next(self) -> Self {
        Self::ALL[self.number() % Self::ALL.len()]
    }

    /// Previous section, wrapping around.
    pub(super) fn previous(self) -> Self {
        Self::ALL[(self.number() + Self::ALL.len() - 2) % Self::ALL.len()]
    }

    /// Localization key for the section title.
    pub(super) fn title_key(self) -> &'static str {
        match self {
            Self::Updates => "nav.updates",
            Self::System => "nav.system",
            Self::Apps => "nav.apps",
            Self::Startup => "nav.startup",
            Self::Cleanup => "nav.cleanup",
            Self::Activity => "nav.activity",
        }
    }
}

/// Segmented sub-tabs inside the Apps section.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum AppsSubTab {
    /// All application categories together.
    #[default]
    All,
    /// Managed host applications that are up to date.
    UpToDate,
    /// Installed WSL2 packages.
    Wsl,
    /// Applications without a known update source.
    Unmanaged,
}

impl AppsSubTab {
    /// All sub-tabs in display order.
    pub(super) const ALL: [Self; 4] = [Self::All, Self::UpToDate, Self::Wsl, Self::Unmanaged];

    /// Next sub-tab, wrapping around.
    pub(super) fn next(self) -> Self {
        let index = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    /// Previous sub-tab, wrapping around.
    pub(super) fn previous(self) -> Self {
        let index = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0);
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// Sub-tabs inside the unified Cleanup section.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum CleanupSubTab {
    /// Orphaned apps, shortcuts, autostart, data leftovers.
    #[default]
    Leftovers,
    /// Source caches, old packages, temp/log maintenance actions.
    Maintenance,
}

impl CleanupSubTab {
    /// Toggles between Leftovers and Maintenance.
    pub(super) fn toggle(self) -> Self {
        match self {
            Self::Leftovers => Self::Maintenance,
            Self::Maintenance => Self::Leftovers,
        }
    }
}

/// Grouping mode for the Updates list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum GroupMode {
    /// Single flat list of updates.
    #[default]
    Flat,
    /// Collapsible groups by provider.
    ByProvider,
}

impl GroupMode {
    /// Toggles between flat and provider-grouped modes.
    pub(super) fn toggle(self) -> Self {
        match self {
            Self::Flat => Self::ByProvider,
            Self::ByProvider => Self::Flat,
        }
    }
}

/// What the TUI is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    /// A provider check is running.
    Checking,
    /// Idle and ready for input.
    Ready,
    /// Updates are being installed.
    Installing,
    /// Applications are being uninstalled.
    Uninstalling,
    /// Leftovers or quarantine restore are running.
    Cleaning,
    /// Maintenance actions are running.
    Maintaining,
    /// Diagnostics fixes are running.
    Fixing,
    /// Preparing an uninstall preview plan in the background.
    Planning,
}
