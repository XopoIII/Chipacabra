//! Mouse hit-test targets and hit-map storage for the TUI.

use ratatui::layout::Rect;

use super::{AppsSubTab, CleanupSubTab, Section, StartupSubTab};

/// Standard clickable button identifiers inside modal footers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModalButtonId {
    /// Primary confirmation / activate action.
    Confirm,
    /// Cancel / close action.
    Cancel,
    /// Secondary modal action (e.g. Recheck, All/None, Manual URL, Local all).
    Secondary,
    /// Tertiary modal action (e.g. Open browser, Remote all, Custom asset).
    Tertiary,
    /// Extra modal action (e.g. Remove existing rule, Reveal path).
    Extra,
}

/// Interactive UI region recorded during frame rendering for mouse hit-testing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HitTarget {
    /// Primary Navigation Rail item.
    Nav(Section),
    /// Rail Undo button.
    Undo,
    /// Rail Doctor button.
    Doctor,
    /// Rail Settings button.
    Settings,
    /// Rail self-update action.
    SelfUpdate,
    /// Rail WSL2 scan progress pill.
    WslProgress,
    /// Toolbar search box.
    Search,
    /// Toolbar provider filter button.
    ProviderFilter,
    /// Toolbar group mode toggle button.
    GroupToggle,
    /// Toolbar sort mode cycle button.
    SortCycle,
    /// Toolbar ignored-sources indicator pill.
    IgnoredIndicator,
    /// Toolbar refresh button.
    Refresh,
    /// Contextual alert banner action.
    BannerAction,
    /// Apps segmented sub-tab.
    AppsSubTab(AppsSubTab),
    /// Cleanup sub-tab.
    CleanupSubTab(CleanupSubTab),
    /// Startup entity sub-tab.
    StartupSubTab(StartupSubTab),
    /// Toggle advanced/system autostart entries.
    StartupAdvanced,
    /// Run the detailed (administrator) autostart scan.
    StartupDetailed,
    /// Open the autostart delete dialog.
    StartupDelete,
    /// Visible list row at index.
    Row(usize),
    /// Checkbox on visible list row at index.
    RowCheck(usize),
    /// Primary action bar button (Update / Uninstall / Clean / Run / Details).
    PrimaryAction,
    /// Secondary action bar button (Skip / Find Source / Undo / Session Log).
    SecondaryAction,
    /// Tertiary action bar button (Uninstall in Updates / Paths / Reveal Log).
    TertiaryAction,
    /// Clickable list row inside an open modal.
    ModalRow(usize),
    /// Clickable checkbox inside an open modal.
    ModalCheck(usize),
    /// Clickable button inside an open modal footer.
    ModalButton(ModalButtonId),
}

/// Collection of clickable regions for the most recently drawn frame.
#[derive(Debug, Default, Clone)]
pub(crate) struct HitMap {
    /// Main list rectangle (for mouse wheel scrolling).
    pub list_area: Rect,
    /// Inspector rectangle (for mouse wheel scrolling).
    pub inspector_area: Rect,
    /// Topmost modal popup rectangle.
    pub modal_area: Rect,
    /// Ordered hit regions; last-registered wins on overlap.
    pub targets: Vec<(Rect, HitTarget)>,
}

impl HitMap {
    /// Clears all regions before drawing a new frame.
    pub(crate) fn clear(&mut self) {
        self.list_area = Rect::default();
        self.inspector_area = Rect::default();
        self.modal_area = Rect::default();
        self.targets.clear();
    }

    /// Registers one clickable region clipped to `bounds`.
    pub(crate) fn push_clipped(&mut self, rect: Rect, bounds: Rect, target: HitTarget) {
        let clipped = clip_rect(rect, bounds);
        if clipped.width > 0 && clipped.height > 0 {
            self.targets.push((clipped, target));
        }
    }

    /// Finds the topmost target at `(column, row)`.
    pub(crate) fn hit(&self, column: u16, row: u16) -> Option<&HitTarget> {
        self.targets
            .iter()
            .rev()
            .find(|(rect, _)| contains(*rect, column, row))
            .map(|(_, target)| target)
    }
}

/// Intersects `rect` with `bounds`, returning an empty rect when disjoint.
pub(crate) fn clip_rect(rect: Rect, bounds: Rect) -> Rect {
    let x1 = rect.x.max(bounds.x);
    let y1 = rect.y.max(bounds.y);
    let x2 = rect
        .x
        .saturating_add(rect.width)
        .min(bounds.x.saturating_add(bounds.width));
    let y2 = rect
        .y
        .saturating_add(rect.height)
        .min(bounds.y.saturating_add(bounds.height));
    Rect::new(x1, y1, x2.saturating_sub(x1), y2.saturating_sub(y1))
}

/// Whether `(column, row)` lies inside `rect`.
pub(crate) fn contains(rect: Rect, column: u16, row: u16) -> bool {
    column >= rect.x
        && column < rect.x.saturating_add(rect.width)
        && row >= rect.y
        && row < rect.y.saturating_add(rect.height)
}
