//! Canonical single-cell ASCII icons for the terminal UI.
//!
//! Every icon is plain ASCII so it stays monochrome and exactly one column
//! wide in every terminal and font. Emoji-capable glyphs such as `⚙`, `●` or
//! `↑` are ambiguous-width and render as two columns in some terminals, which
//! breaks spacing. UI code must use these constants instead of raw symbols.

/// Spinner frames while a background operation runs.
pub(super) const SPINNER: [&str; 8] = ["|", "/", "-", "\\", "|", "/", "-", "\\"];
/// Active list/row marker.
pub(super) const SELECTED: &str = ">";
/// Active table row highlight symbol.
pub(super) const SELECTED_SYMBOL: &str = "> ";
/// Collapsed group marker.
pub(super) const COLLAPSED: &str = "+";
/// Expanded group marker.
pub(super) const EXPANDED: &str = "-";
/// Self-update / update action icon.
pub(super) const UPDATE: &str = "^";
/// Undo / rollback action icon.
pub(super) const UNDO: &str = "<";
/// Diagnostics status icon.
pub(super) const DOCTOR: &str = "o";
/// Settings action icon.
pub(super) const SETTINGS: &str = "*";
/// Refresh action icon.
pub(super) const REFRESH: &str = "~";
/// Error / failure icon.
pub(super) const ERROR: &str = "x";
/// Warning icon.
pub(super) const WARN: &str = "!";
/// Success icon.
pub(super) const OK: &str = "+";
/// Generic status dot.
pub(super) const DOT: &str = "o";
/// Star used for repository scores.
pub(super) const STAR: &str = "*";
/// Masked secret input character.
pub(super) const MASK: &str = "*";

/// Every distinct single-cell icon used by the TUI, for validation tests.
#[cfg(test)]
pub(super) const ALL: [&str; 13] = [
    "|", "/", "-", "\\", ">", "+", "^", "<", "o", "*", "~", "x", "!",
];

#[cfg(test)]
mod tests {
    use super::{ALL, SPINNER, WARN};
    use crate::tui::format::display_width;

    #[test]
    fn every_icon_is_single_cell_ascii() {
        for icon in ALL.into_iter().chain(SPINNER) {
            assert!(icon.is_ascii(), "non-ASCII icon: {icon:?}");
            assert_eq!(display_width(icon), 1, "icon width for {icon:?}");
        }
    }

    #[test]
    fn warning_icon_stays_plain_ascii() {
        assert_eq!(WARN, "!");
    }

    #[test]
    fn ui_sources_do_not_embed_raw_pictographs() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tui/ui");
        let forbidden = ['⚙', '●', '↑', '↓', '↺', '▸', '▾', '↻', '★', '✓', '✗', '▲'];
        for entry in std::fs::read_dir(&dir).expect("ui directory").flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("rs")
                || path.file_name().and_then(|name| name.to_str()) == Some("icons.rs")
            {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("read ui source");
            for glyph in forbidden {
                assert!(
                    !text.contains(glyph),
                    "raw glyph {glyph:?} in {}",
                    path.display()
                );
            }
        }
        let maintenance = dir.join("inspector/maintenance.rs");
        let text = std::fs::read_to_string(maintenance).expect("read maintenance source");
        for glyph in forbidden {
            assert!(
                !text.contains(glyph),
                "raw glyph {glyph:?} in maintenance.rs"
            );
        }
    }
}
