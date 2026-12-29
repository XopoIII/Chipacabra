# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.27.0

Adds persistent update views, categorized multi-select source filters, ignored sources across GUI/TUI/CLI/auto, safer conservative Ruby gem updates with dependency awareness (including platform-suffixed macOS/Linux gems), and read-only Windows file-association diagnostics with quarantining cleanup.

### Highlights

- **Persistent update views & categorized source filter:** Grouping mode, collapsed provider groups, source filters and ignored sources are saved in local settings. The GUI source filter supports multi-select grouped into Applications, Language ecosystems and System across Updates, System and Apps without resetting on refresh or tab switch.
- **Ignored sources:** Providers marked in Settings → Ignored sources stay visible in inventory and a collapsible "Ignored sources" group, are excluded from Select all, `cpc upgrade --all` and `cpc auto` (`ignored-provider`), and remain updatable explicitly via `--provider` or `--id`.
- **Safer Ruby gem updates:** Uses `gem update --conservative --no-document <gem>` on host, WSL and elevated macOS paths, skips default-only Ruby gems, annotates gems required by other installed gems (`gem dependency --local`) in the Inspector while excluding dependency-only gems from bulk selection, and properly handles platform-suffixed gems such as `arm64-darwin`.
- **Windows file-association diagnostics:** Adds read-only `cpc associations [--json]` and a `cpc doctor` check, quarantines dead per-user ProgIDs as `orphanedAssociation` leftovers removable via `cpc clean` and restorable via `cpc undo` (never writing `UserChoice`), and stays warning-free on macOS and Linux.
- **Release & packaging polish:** Scopes GitHub Release notes and updater `latest.json` strictly to the current release version, syncs bundled TUI locale catalogs for `crates.io`, and documents the published Homebrew and Scoop channels.
