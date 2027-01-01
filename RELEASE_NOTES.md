# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.31.0

Makes startup and scanning faster, adds independent section progress, and verifies Homebrew removals.

### Features

- **Independent application and system scans:** system updates now run in their own background pass with separate progress, cache, generation tracking and tray count, so the Updates and System tabs no longer wait for each other. Apps and Cleanup show their own scanning state while first results load.
- **Instant startup from cache:** the last app, system and WSL check views are persisted to disk and shown immediately on a cold start while fresh checks refresh in the background.
- **Faster parallel scans:** macOS inventory helpers (`system_profiler`, Spotlight, Homebrew, MacPorts), language ecosystems and standalone CLI probing run concurrently, `pkgutil` and `mdls` lookups are parallelized, and all provider checks share one bounded six-worker pool instead of sequential waves.
- **Independent progress UI:** the System tab displays its own live progress events and stages, while cached results remain visible during background refreshes.

### Bug fixes

- **Verified Homebrew uninstalls:** Chipacabra now records the exact Homebrew executable that owns each package, verifies that the keg is really removed, retries with `brew uninstall --force` when an unlinked keg remains, and reports an explicit error if the package still exists instead of silently succeeding and offering a ghost update on the next check.
- **Reliable Homebrew provenance:** formula and cask metadata, checks, upgrades, zap cleanup and maintenance commands use the same Homebrew prefix even when both Apple Silicon and legacy Intel installations are present.
