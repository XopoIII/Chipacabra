# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.32.0

Adds configurable text size, downgrade protection, and honest partial-check reporting.

### Features

- **Text size presets:** Settings → Appearance now offers Standard, Large and Extra large sizes for the desktop window, scaling whole-pixel text tokens and sidebar/control dimensions while the terminal UI keeps using your terminal font.
- **Downgrade protection:** an offer older than the installed application is withheld and marked as newer than the source in Apps and the Inspector; Find source previews warn when the installed version is newer than the latest release, and the install layer refuses downgrades.
- **Honest check status:** when providers report errors, empty Updates and System views show an incomplete-check warning with the failure count and a retry button instead of claiming everything is up to date; provider error details are expanded by default and the status bar reports failed sources.

### Bug fixes

- **No false all-clear:** GUI and TUI no longer report everything as up to date after a provider failure; available updates stay visible and the check can be retried.
- **Stale cask protection:** an older cask version (for example from stale Homebrew metadata) is no longer offered over a newer installed application.
