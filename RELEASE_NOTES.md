# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.28.0

Cuts desktop GUI memory usage on Windows and other platforms by exiting cleanly by default, destroying the WebView2 window instead of hiding it when tray mode is enabled, running background self-update checks without a webview, paging long application lists, and adding optional CLI-only installation to the install scripts.

### Highlights

- **Clean close & zero-WebView tray mode:** Adds **Close to tray** and **Minimize to tray** settings (both off by default so closing the window exits completely). When enabled, closing or minimizing destroys the WebView2 window and releases its processes/memory while the lightweight Rust tray process stays alive and hydrates cached results when reopened.
- **Headless tray self-update checks:** Daily Chipacabra desktop and `cpc` CLI update checks run directly in Rust while in the tray and send localized native notifications without spawning a webview.
- **Paged long application lists:** **Up to date** and **WSL2** lists in Apps render 80 rows per page (with **Show more** and scroll-to-bottom auto-loading for WSL2) to keep DOM and WebView renderer memory low even with thousands of packages.
- **Tray lifecycle & cache fixes:** Queues tray **Check for updates** across window recreation, reattaches to live in-process install progress with cached views hydrated behind it, invalidates cached views after quarantine undo and source-rule removal, and preserves the active light/dark window icon theme.
- **Optional CLI-only install mode:** `install.ps1` and `install.sh` now support `CHIPACABRA_CLI_ONLY=1` for installing only `cpc` (CLI and TUI) without the desktop app.
