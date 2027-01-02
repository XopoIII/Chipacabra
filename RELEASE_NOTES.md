# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.34.0

Brings `cpc tui` to full functional parity with the desktop GUI and polishes keyboard, mouse, modal and narrow-terminal UX across all six sections.

### Features

- **Instant cache hydration & non-blocking concurrency:** `cpc tui` renders immediately from `<cache>/tui-cache.json` (with `last-check.json` fallback) while host apps, OS system updates, WSL2 and Startup scan independently in the background. You can switch sections and inspect items freely during checks or installs via a compact 2-line progress strip (`Esc` cancels).
- **GUI-parity modals & controls:** Timed Skip modal (`i`: 7d / 30d / Permanent) + `X` remove profile rule; multi-select categorized Provider Filter modal (`p`) persisted across tabs and restarts; per-path Maintenance inspection & cleanup (`Enter`/`p`); rule-by-rule Gist Sync Conflict resolver (`l`/`r`/`L`/`R`/`Enter`), customizable scheduler time (`HH:MM`) and macOS Touch ID toggle in Settings; enhanced Find Source preview (version diff, downgrade warning, confidence score, rule removal); and per-distro WSL2 update/uninstall.
- **Unified mouse/keyboard UX & responsive layout:** every modal uses a shared shell with fixed clickable bottom action buttons, clickable rows/checkboxes/headers/banners/sort/filter/WSL-progress pills, clipped hitboxes, bounded scrolling, held-key repeat (`KeyEventKind::Repeat`), `Ctrl+U`/`Ctrl+W` input editing, and clean adaptive `80x24` compact tabs, toolbar and table columns.
- **Richer Inspector & localization:** automatic preflight blocker checks on focus, OSV security advisories, policy hints, `newer_than_source` warnings, version/profile-rule provenance, Activity bottom action bar, and complete localized labels for Startup, Maintenance and categories across `en`, `ru`, `zh` and `es`.

### Bug fixes

- **Modal input & terminal hygiene:** fixed `has_modal_open()` coverage and Z-order parity across render/keyboard/mouse dispatch, discarded stale Find Source worker responses after modal close, and safely paused/restored mouse capture with full redraw around Linux `sudo` and interactive AUR sessions.
- **Startup & unmanaged uninstalls:** fixed linked-app resolution across all app lists, guarded `[u]` when unlinked, added service/driver deletion warnings, enabled uninstalling unmanaged apps that expose an uninstall command, and refreshed Startup after uninstalls and Quarantine Undo.
