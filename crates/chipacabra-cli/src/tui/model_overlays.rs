//! Overlay and confirmation modal state types for the TUI.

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
    /// Linked application uninstall key, when managed.
    pub linked_key: Option<String>,
    /// Also uninstall the linked application.
    pub uninstall_app: bool,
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
}

/// Quarantine / Undo picker modal state.
#[derive(Debug, Clone)]
pub(crate) struct QuarantineModal {
    /// Available quarantine entries, newest first.
    pub entries: Vec<chipacabra_core::quarantine::Manifest>,
    /// Highlighted row index.
    pub cursor: usize,
}
