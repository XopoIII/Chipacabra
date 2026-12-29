//! AUR helper terminal hand-off and chooser types for the TUI.

/// A terminal hand-off request to run an AUR helper scoped to one session.
#[derive(Debug)]
pub(crate) struct AurHandoff {
    /// Validated helper session to execute in the real terminal.
    pub session: chipacabra_core::aur::AurSession,
    /// Updates requested by the session for post-session verification.
    pub requested: Vec<chipacabra_core::model::AppUpdate>,
}

/// Mutable AUR flow state held by the TUI app.
#[derive(Debug, Default)]
pub(crate) struct AurUiState {
    /// Helper chooser state, when several helpers are installed.
    pub picker: Option<AurHelperPicker>,
    /// Pending terminal hand-off request.
    pub handoff: Option<AurHandoff>,
    /// AUR helper session waiting for repository updates to finish.
    pub pending: Option<(
        chipacabra_core::aur::AurSession,
        Vec<chipacabra_core::model::AppUpdate>,
    )>,
}

/// Helper chooser shown when several AUR helpers are installed.
#[derive(Debug)]
pub(crate) struct AurHelperPicker {
    /// Installed helpers in deterministic order.
    pub helpers: Vec<chipacabra_core::aur::AurHelper>,
    /// Highlighted helper index.
    pub cursor: usize,
    /// AUR updates to apply after choosing.
    pub updates: Vec<chipacabra_core::model::AppUpdate>,
    /// Regular updates selected together with the AUR updates.
    pub regular: Vec<chipacabra_core::model::AppUpdate>,
    /// Whether this is the explicit "update all AUR" action.
    pub all: bool,
}
