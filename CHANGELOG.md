# Changelog

English · [Russian](CHANGELOG.ru.md) · [Chinese](CHANGELOG.zh.md)

All notable changes to chipacabra, from the first public release. Releases are tagged in
git; the latest published release notes are also in [English](RELEASE_NOTES.md),
[Russian](RELEASE_NOTES.ru.md) and [Chinese](RELEASE_NOTES.zh.md).

## v0.35.0 - 2027-01-02

### Features
- Full-page Settings workspace tab in the desktop GUI: replaces the modal dialog with a dedicated sidebar tab (`Cmd+,` / `Ctrl+,` / `7`), hides the right Inspector panel and search/filter controls on Settings, organizes options into **All**, **General**, **Account & Sync** and **Updates & Sources** sections with responsive 2-column grids, and elevates the macOS **Touch ID** security card to the top of Settings with status badge, Full Disk Access link, one-click Terminal command copy and live status refresh.
- Unified macOS Touch ID elevation across all privileged operations: routed macOS uninstall cleanup, `softwareupdate`, `MacPorts` and `.pkg` installer flows through `privilege::run_admin_command` so every administrator action uses `pam_tid.so` Touch ID when enabled.
- Localized autostart scan warnings (`StartupReport.warning_messages`) across `en`, `ru`, `es` and `zh` (including macOS BTM detailed-scan hints and errors) and operation/history logging (`OperationLog` + `history.json`) for GUI autostart actions.

### Bug fixes
- Fixed double macOS administrator password prompts when deleting system `LaunchDaemon` entries by combining `launchctl bootout`, quarantine copy (`cp -p` + user `chown`) and file removal into a single elevated command, checking parent directory ownership (`/Library/LaunchAgents`, `/Library/LaunchDaemons`), and batching root-owned related autostart leftovers.
- Fixed raw `osascript` error wrappers and negative exit codes (`0:270: execution error: ... (-128)`): normalized user-dismissed prompts to `elevation cancelled`, prevented red error banners and failed activity entries on cancel, and added `Drop` cleanup to `quarantine::Session` so cancelled deletions never leave empty quarantine folders.
- Fixed stale Touch ID error messages lingering after enabling Touch ID externally and sized Settings action button icons consistently.

## v0.34.0 - 2027-01-02

### Features
- Full TUI (`cpc tui`) parity with the desktop GUI: instant cache hydration on launch (`tui-cache.json` with `last-check.json` fallback), concurrent independent host-app, system-update, WSL2 and Startup background scans with generation guards, and non-blocking section switching and Inspector browsing during active checks or installs (with a compact 2-line progress strip and `Esc` cancellation).
- New interactive TUI modals and controls: Timed Skip modal (`i`: 7 days / 30 days / Permanent) with dynamic `Skip`/`Restore` bar and `X` to remove learned profile rules; multi-select categorized Provider Filter modal (`p`: Applications / Ecosystems / System) persisted across tabs and restarts; per-path Maintenance inspection and individual path cleanup (`Enter`/`p` in Source cleanup); rule-by-rule Gist Sync Conflict resolver (`l`/`r`/`L`/`R`/`Enter`), customizable daily scheduler time (`HH:MM`), and macOS Touch ID toggle in Settings; enhanced Find Source preview (installed vs offered comparison, downgrade warning, confidence score, existing rule removal) and per-distro WSL2 update/uninstall from distro group headers.
- Complete mouse and keyboard UX overhaul: unified modal shell (`draw_modal_shell`) with fixed clickable bottom button bars, clickable rows/checkboxes/headers/banners/sort/filter/WSL-progress pills, clipped horizontal hitboxes, bounded scrolling in Inspector/Detail/Doctor, `KeyEventKind::Repeat` held-key navigation, `Ctrl+U`/`Ctrl+W` text editing, and responsive layout polish (`80x24` compact tabs/toolbar/tables through wide 3-zone screens).
- Enriched TUI Inspector and full localization: automatic preflight blocker checks on cursor focus, OSV security advisories, policy hints, `newer_than_source` warning cards, version/install/profile-rule provenance, localized Startup/Maintenance/category labels across `en`/`ru`/`zh`/`es`, and Activity bottom action bar (`Details`, `Session log`, `Reveal log`).

### Bug fixes
- Fixed `has_modal_open()` missing `StartupDelete`, `AurPicker`, `Skip`, `ProviderFilter` and `MaintenancePaths` modals, aligned modal Z-order identically across rendering, keyboard and mouse dispatch, prevented stale Find Source worker responses from re-opening closed modals, and disabled/re-enabled mouse capture around Linux `sudo` authorization and AUR terminal handoffs with clean screen redraws.
- Fixed `StartupDeleteModal` linked-app lookup across up-to-date, pending updates and uninstallable unmanaged apps, guarded `[u]` when no linked app exists, added service/driver deletion warnings, supported uninstalling unmanaged apps that expose an uninstall command via `CheckResults::find_target`/`remove_target`, and refreshed Startup automatically after uninstalls and Quarantine Undo.

## v0.33.0 - 2027-01-02

### Features
- Cross-platform autostart inventory and reversible management (`cpc startup`, TUI **Startup** section and desktop GUI **Startup** tab): scans Windows `Run`/`RunOnce`, Startup folders, scheduled tasks (via PowerShell `Get-ScheduledTask`), services, drivers, Winlogon, Active Setup, AppInit, IFEO, WMI subscriptions and shell extensions; macOS `launchd` agents/daemons, system extensions, cron and `--detailed` BTM background items; Linux `systemd` units, XDG autostart and `--detailed` cron/`rc.local`.
- Reversible startup controls: stop/start live entries, enable/disable via native OS switches (`StartupApproved`, `schtasks`, service `Start`, `launchctl`, `systemctl`, XDG `Hidden=true` overrides) and delete with quarantine backup (including Windows Task Scheduler XML export/restore via `cpc undo`), optional related leftover cleanup and linked application jump/uninstall.
- Entity category tabs and readable badges in GUI and TUI (**All**, **Apps**, **Tasks & scripts**, **Services**, **Extensions**) with live counters, grouped **All** sections, script detection for login entries, color-coded localized source chips and localized state/trigger/scope labels in en/es/ru/zh.

### Bug fixes
- Fixed Windows unquoted command paths with spaces (such as `C:\Program Files\...`) being truncated and falsely flagged as orphaned, repaired CP1252-misdecoded UTF-8 service display names (such as Google Update), fixed PowerShell WMI subscription binding serialization and machine-scope `StartupFolder` approval hive selection.
- Fixed Linux XDG autostart directory precedence so user `~/.config/autostart` overrides take priority over `/etc/xdg/autostart`, parsed the user column in system crontabs (`/etc/crontab`, `/etc/cron.d/*`), enabled detailed-scan lookup for `cron:`/`rc-local:` actions, stopped and reloaded `systemd` units on delete, and preserved detailed scan mode across refreshes.
- Flattened `cpc startup` CLI arguments to avoid nested clap stack overflow on Windows, disabled the GUI Delete button when `canDelete` is false, refreshed Startup after Quarantine Undo, and synced TUI/GUI documentation across en/ru/zh.

## v0.32.0 - 2027-01-01

### Features
- Configurable desktop text size: Settings → Appearance adds Standard, Large and Extra large presets persisted in local storage; all GUI font sizes moved to `--fs-*` whole-pixel tokens with layout tokens for the sidebar, navigation, controls, chips, rows and segments, and the visual contract tests enforce the presets.
- Downgrade protection: `AppVersion::numeric_cmp` and `AppUpdate::would_downgrade` withhold offers older than the installed app before provider deduplication, annotate `UpToDateApp`/`UpToDateView` with `newer_than_source`, show a warning chip and Inspector card, add `ProviderError::Downgrade` install refusal and a Find source preview warning, and label such rows in the TUI.
- Honest partial-check status: GUI tracks application and system provider errors separately, replaces the all-clear empty state with an incomplete-check warning and retry button, expands provider errors by default, reports failed sources in the status bar, and the TUI empty Updates/System screens show the failure count; new locale strings in en/es/ru/zh.
- Updated the GUI `zbus` lockfile to 5.19.3 to address RUSTSEC-2026-0752.

### Bug fixes
- GUI and TUI no longer claim everything is up to date after a provider failure, and stale cask/source metadata can no longer offer a downgrade over a newer installed application.

## v0.31.0 - 2027-01-01

### Features
- Independent application and system scans: core `check_host_apps_with_progress` and `check_system_with_progress` split provider families, and the GUI runs `check_updates` and `check_system_updates` concurrently with separate progress events, generations, caches, skip/install handling and tray counts. The System tab no longer waits for app checks, and Apps/Cleanup show their own scanning card.
- Persisted GUI check cache (`gui-cache.json`): app, system and WSL views hydrate immediately on a cold start and trigger a background refresh instead of showing empty tabs. Cached rows stay visible while refreshing.
- Parallelized scanning: macOS inventory runs `system_profiler`, Spotlight, Homebrew, MacPorts and filesystem collection concurrently; `pkgutil --files` and `mdls` probes use the bounded worker pool; platform, ecosystem and CLI inventory stages run together; provider and ecosystem checks share one flattened pool of six I/O workers.
- New localized progress stage (`progress.stage.checkingSystemUpdates`) in all GUI catalogs.

### Bug fixes
- Verified Homebrew uninstalls: `AppMeta.brew_path` records the owning brew executable; scan, provider check, upgrade, uninstall, cask zap lookup and maintenance use it consistently (preferring the native prefix over PATH ambiguity). After `brew uninstall`, Chipacabra verifies that the `Cellar`/`Caskroom` keg and `opt` link are gone, retries with `brew uninstall --force`, and returns an explicit error if the package remains instead of silently reporting success.
- Homebrew inventory commands keep `HOMEBREW_NO_AUTO_UPDATE` and related quiet flags even when invoked by absolute executable path.

## v0.30.2 - 2027-01-01

### Bug fixes
- Fixed Linux `AppImage` self-update handing the old mount environment to the restarted app: the relaunch now strips `AppImage` runtime variables and stale mount paths before starting the new `AppImage`, and host-command sanitization removes paths from any `AppImage` mount or extraction directory (not only the active `$APPDIR`). This prevents `pacman`, `paru`, `flatpak` and `fwupdmgr` from loading old bundled libraries and failing with `symbol lookup error` on the first launch after an in-app update (#12).

## v0.30.0 - 2026-12-31

### Features
- Built-in macOS application source registry keyed by bundle identifier (with display-name fallback) and Google `KSUpdateURL` plist detection; `macos_apps` maps Zed and Happ to built-in GitHub Releases rules, VLC and Blender to the new `firstparty` official release index provider, and Chrome/Chrome Beta/Canary, Roblox Player/Studio and Chipacabra to self-managed coverage so they leave **No source**.
- First-party macOS release provider (`firstparty`): parses VLC (`get.videolan.org/vlc/last/macosx/`) and Blender (`download.blender.org/release/`) indexes, picks the newest stable asset for the CPU architecture, downloads the `.dmg`, verifies the vendor SHA-256 file and installs through codesign/Gatekeeper and publisher continuity.
- GitHub provider registers built-in macOS app rules (Zed, Happ), matches them by bundle id and enables the GitHub stage without profile rules; up-to-date entries show built-in source labels.
- Scanner records `KSUpdateURL`; docs (en/ru/zh) and tests cover the new registry, index parsers, checksum handling, asset selection and coverage.

## v0.29.0 - 2026-12-30

### Features
- Strict frontend quality gates: Oxlint and Oxfmt with all correctness, suspicious, pedantic and perf rules as errors, clippy-style limits (cognitive complexity 15, max-depth 5, max-params 4, max-lines 500, max-lines-per-function 120, no `any` or non-null assertions), `npm run check` wired into CI and lefthook, and the 500-line file cap extended to tracked `.ts`, `.tsx` and `.css` files.
- Modular GUI architecture: `App.tsx` split from ~3,800 lines into `src/app/` hooks, controllers and view components; Dialogs, Inspector, CleanupView, UpdatesView, Sidebar, Toolbar, AppsView, utils/types and releaseNotes split into focused modules with unchanged public exports; CSS split into `src/styles/*.css`; tests split into per-feature files with shared harness helpers.
- Accessibility: shared dialog focus trap (`trapDialogFocus` in `ModalBackdrop`) focusing the first control, cycling Tab/Shift+Tab and restoring previous focus; status bar converted to a live `<output>` region, error notices use `role="alert"`, and `:focus-visible` covers links, textareas and focusable elements.
- CI and build hardening: shellcheck, `scripts/test-install-scripts.sh` smoke test for `CHIPACABRA_CLI_ONLY=1` and PowerShell syntax parsing of install/deployment scripts in CI and pre-commit; Vitest coverage thresholds set to 99% statements, 98% functions, 90% branches and 99% lines; frontend build splits vendor, xterm and lucide chunks and builds without size warnings.
- Dependency refresh: Rust workspace and GUI lockfiles (ureq 3.6.1, thiserror 2.0.27, plist 1.11.1, flate2 1.2.0 and other compatible updates), frontend (`lucide-solid` 1.97.0) and docs site (Astro 7.5.5, Starlight 0.43.4, `@astrojs/sitemap` 3.7.8).

### Bug fixes
- Aligned the plain-HTTP proxy test with ureq 3.6.1 absolute-form forwarding through HTTP proxies and added Host header assertions.
- Removed Solid development reactivity warnings: inspector copy feedback now resets in a tracked effect, the active-sources list is keyed by provider name, and the apps dock filter effect reads its provider filter from the compute phase.
- Silenced jsdom canvas warnings in frontend tests with a shared `vitest.setup.ts`; docs and development guidance updated for the new quality gates and coverage thresholds.

## v0.28.0 - 2026-12-30

### Features
- Window and tray lifecycle settings: added **Close to tray** and **Minimize to tray** options in GUI Settings (both off by default so closing the window exits completely with zero background WebView2 processes). When either option is enabled, closing or minimizing destroys the WebView2 window instead of keeping it hidden, releasing its memory while the tray process stays alive and recreating the window from an in-process view cache on reopen.
- Headless tray self-update checks: when the main window is closed to the tray, the hourly background self-update watcher runs the desktop and `cpc` CLI checks directly in Rust and sends localized native notifications from the GUI locale catalogs without starting a webview.
- Paged long application lists: **Up to date** and **WSL2** lists in the GUI Apps tab render 80 rows per page with **Show more** (and scroll-to-bottom auto-loading for the docked WSL2 list) to cut WebView DOM and renderer memory on systems with thousands of packages.
- Optional CLI-only install mode: `scripts/install.ps1` and `scripts/install.sh` now support `CHIPACABRA_CLI_ONLY=1` to install only `cpc` (CLI and interactive TUI) without downloading or installing the desktop GUI.

### Bug fixes
- Fixed tray **Check for updates** losing its trigger when the main window was closed to the tray: the check is queued until the recreated webview attaches and immediately runs a fresh check instead of staying on cached results.
- Preserved live progress when reopening the window during an active in-process update batch, hydrated cached views behind the active install progress bar, invalidated the check cache after quarantine undo and source-rule removal, and matched the recreated window icon to the active light/dark theme.
- Extracted shared GUI view models into `chipacabra-app`, split `install/outcome.rs`, and expanded Rust and frontend hydration test coverage.

## v0.27.0 - 2026-12-29

### Features
- Persistent update views: grouping mode, collapsed provider groups, source filter and ignored sources are stored in local settings. GUI source filter is multi-select grouped into Applications / Language ecosystems / System and shared across Updates, System and Apps, with visible filtered/ignored counts, an explicit filter-empty state and no silent reset on refresh or tab switch.
- Ignored sources: providers marked in Settings -> Ignored sources keep their inventory and `cpc check` rows, appear under a collapsible "Ignored sources" group in GUI/TUI, are excluded from select-all, `cpc upgrade --all` and `cpc auto` (`ignored-provider` decision), and remain updatable explicitly via `--provider` or `--id`.
- Safer Ruby gem updates: updates use `gem update --conservative --no-document <gem>` on host, WSL and elevated macOS paths so unrelated dependencies are not upgraded implicitly; default-only Ruby gems are skipped by default; local `gem dependency --local` specs annotate gems required by other installed gems in the Inspector, and dependency-only gems are skipped by Select all / `cpc upgrade --all` unless explicitly selected; dependency conflict errors get an actionable message.
- Windows file associations diagnostics: new read-only `cpc associations [--json]` report and `cpc doctor` File associations check; dead per-user ProgIDs become `orphanedAssociation` leftovers that are exported to quarantine and removable with `cpc clean` / restorable with `cpc undo`. `UserChoice` is never written.
- Docs (en/ru/zh) and locale catalogs updated; new tests cover view settings, source category filters, ignored-source selection, VM/auto/CLI behavior, gem args/default filtering and association command parsing.

### Bug fixes
- Fixed non-Windows compilation of the association leftovers module and synchronized bundled TUI locale catalogs with root catalogs.
- Fixed parsing of platform-suffixed Ruby gems (such as `arm64-darwin` on Apple Silicon and `x86_64-linux-gnu`) in `gem list --local`, `gem outdated`, post-update verification, and `gem dependency --local` headers so platform gems report clean versions and keep their runtime dependency graph intact.
- Scoped `RELEASE_NOTES*.md`, GitHub Release bodies, and updater `latest.json` notes strictly to the current release version, and cleaned up Homebrew/Scoop install sections in the READMEs.

## v0.26.1 - 2026-12-29

### Bug fixes
- Packaged the TUI locale catalogs and manifest mirror inside `crates/chipacabra-cli/locales/` (verified byte-for-byte by `scripts/check-locales.mjs`) so `cargo publish` and `cargo install chipacabra-cli` build cleanly from crates.io without escaping the crate root.

## v0.26.0 - 2026-12-29

### Features
- Package manager release manifests: releases generate deterministic WinGet, Homebrew cask/formula, Scoop and AUR (`chipacabra-bin`) manifests attached inside `chipacabra-packaging.tar.gz`, with offline manifest validation tests and `depends_on :macos` for Homebrew style compliance.
- CLI ergonomics and versioned JSON: added shell completions (`cpc completions`), man pages (`cpc man`), shared update filters (`--provider`, `--exclude`, `--major`, `--minor`, `--patch`, `--security`, etc.), and a consistent `chipacabra.cli.v1` JSON envelope across all `--json` commands.
- Profiles, proxies and portability: added XDG profile discovery (`~/.config/chipacabra/apps.toml`) with `apps.d/*.toml` drop-in merging and legacy GUI migration, machine-local `[network]` / `[mirrors]` proxy and private endpoint configuration, deterministic `cpc export` / `cpc import` (`json`, `brewfile`, `winget`), and unattended `included_apps.txt` / `excluded_apps.txt` allow/block lists, `user`/`elevated`/`system` execution contexts, plus Windows Task Scheduler and Intune deployment templates.
- Conditional release code signing: the release workflow supports Windows Authenticode (`WINDOWS_CERTIFICATE` / `WINDOWS_CERTIFICATE_PASSWORD`, `signtool`, Tauri installer signing and `Get-AuthenticodeSignature` verification) and macOS Developer ID signing plus notarization/stapling (`MACOS_CERTIFICATE` / `MACOS_CERTIFICATE_PASSWORD` / `MACOS_SIGNING_IDENTITY`, `MACOS_NOTARY_KEY` or `MACOS_NOTARY_APPLE_ID` credentials, `codesign` hardened runtime, `notarytool`, `stapler`, `spctl` verification) when repository secrets are configured; the unsigned path still works, each release ships a `SIGNING.txt` status file and the packaging docs explain secrets, verification and SmartScreen/Gatekeeper behavior.
- Blocker and elevation UX: GUI Inspector and TUI Inspector now detect blocking processes before installation, show their names and recovery hints and offer close-and-retry; interactive `cpc upgrade` on Windows routes machine-wide updates through one elevated helper process (single UAC prompt) with streamed progress/results, blocker logging and recovery hints, while user-scope updates stay direct.
- Release responsiveness: added GitHub issue forms (bug report, feature request, private security advisory pointer and contributing/docs contact links), a concise CONTRIBUTING.md pointing to development/localization/packaging guides, an executable release checklist (`docs/release-checklist.md` en/ru/zh and `scripts/release-checklist.sh --dry-run`) that validates versions, packaging manifests, deployment templates, community files and static gates, CI dry-run/community checks, and a documented gate for comparison/roadmap notes until channels and P0 items are live.
- Localization pipeline: GUI and TUI strings live in flat Weblate/Crowdin-compatible JSON catalogs under `locales/` with a shared `manifest.json`, locale fallback and missing-key tests, an RTL-safe logical-property layout audit, a Spanish (`es`) UI catalog landed through the documented flow, a contribution guide in `docs/localization.md` (en/ru/zh), and CI key/placeholder parity checks via `scripts/check-locales.mjs`.
- Integrations and automation: added `chipacabra://check` and `chipacabra://update/<provider>/<package>` deep links handled by the desktop app (single instance, per-user registration on Windows/macOS/Linux, no new privileges), `cpc open` helper with `--print`/`--json` in the versioned `chipacabra.cli.v1` envelope, and documented Raycast/Alfred/PowerShell jq recipes plus tray/menu-bar parity in `docs/integrations.md` (en/ru/zh).
- Custom package sources and unmanaged adoption: Homebrew custom taps and Scoop buckets are detected and recorded as provenance (`brew_tap`, `scoop_bucket`) and checked/updated through their managers; machine-local npm/pip/Cargo registry configuration is discovered and shown by `cpc doctor` (**Package sources**), with custom/git Cargo sources flagged as unsupported in checks. `cpc learn` is a first-class GUI flow with heuristic match confidence, repository/asset preview, execution and verification plan, and undo/remove rule in the source dialog and Inspector (`cpc unlearn`, rule button); no app catalog is bundled.
- Concurrency and hang protection: independent provider checks run through a bounded deterministic worker pool with per-manager locks shared by related providers; worker threads inherit cancellation and timeout scopes. Added optional machine-local `[timeouts]` profile config (`check_seconds`, `install_seconds`, `http_seconds`, `retries`); timed-out commands are killed with their process tree and report the hung command, budget and attempt count, with bounded retries for read-only checks. No background polling loops were added.
- Update version semantics: optional `skip_until` timed skips (GUI dialog offers permanent/7/30 days; `cpc skip --until YYYY-MM-DD|Nd|Nw` and `--days N`; expired entries are offered again), global `[policy] major_only` and per-rule `major_only` filters with restore override; profile `schema = 2` migration preserves pins and skip lists; version parsing ignores `+` build metadata, adds deterministic tie-breaking for release/package selection and hardened fixtures for `v` prefixes, vendor suffixes, build dates and multiple installed versions. Package-manager pins remain authoritative.
- Update visibility: rows show provider/source detail, install date (Windows registry `InstallDate`, macOS Homebrew metadata and `.app` bundle timestamps) and last update date from history; missing values are marked Unknown. The GUI/TUI Inspectors show provenance, install location and version evidence with copy actions and place release notes above the update action; update lists are sortable (GUI sort selector, TUI `S`). Snapshot fields stay optional and backward compatible.
- Added Arch Linux AUR support through installed `paru`, `yay` or `pikaur` helpers: read-only checks in the System section with source, installed/available versions and a VCS "new commit" marker; source classification for pacman inventory (repository, AUR, local, unknown foreign) via a cached AUR RPC lookup.
- Selective AUR updates batch all chosen packages into one interactive helper invocation after repository updates; "Update all AUR" is a separate explicit action available in the CLI (`cpc upgrade --aur-all`), TUI and desktop GUI. A saved helper preference and per-operation picker resolve systems with several helpers.
- The desktop GUI runs AUR helpers in an embedded xterm.js terminal over a PTY (`portable-pty`), keeping the helper's PKGBUILD review, key import and sudo prompts; the TUI temporarily hands the real terminal to the helper.
- AUR updates are interactive-only and never eligible for unattended or scheduled runs; root execution is refused, review-skipping flags are never passed, and terminal output is not persisted.
- Native macOS notifications: bundled `Chipacabra.app` uses `UNUserNotificationCenter` (with a `--notify` helper used by `cpc` and scheduled runs) so macOS notification banners show the Chipacabra app icon instead of Script Editor.

### Bug fixes
- Fixed AUR helper query handling found on real Arch Linux: `yay` update-age suffixes (`[64d6h]`) are stripped from available versions, `[ignored]` rows from `paru`/`yay`/`pikaur` and `pacman -Qu` are skipped so pacman `IgnorePkg`/`IgnoreGroup` stays authoritative, `latest-commit` VCS updates are flagged as `devel`, and `pikaur` padded output is parsed cleanly. AUR checks now also refuse to run as root like update sessions, and non-interactive broad `cpc upgrade --all`/`--auto --json` runs include skipped AUR rows in `results` with `reason: "interactive-required"`.
- Hardened the GUI AUR PTY session: applied Linux AppImage host-environment isolation to `portable-pty` commands so `pikaur` (Python) and `pacman` load host libraries inside `.AppImage`, moved the root refusal check before PTY spawn, and buffered early PTY output/exit events until `<AurTerminal>` attaches its listeners (`aur_terminal_attach`).
- Hardened macOS providers and diagnostics: preserved timeout/cancellation scopes across App Store batches and Touch ID `sudo`, fixed the MacPorts elevated AppleScript `PATH` separator, matched outdated Homebrew formulae against scanned inventory to retain `brew_tap` provenance, discovered XDG and macOS Application Support `pip.conf` paths, allowed `aur` rules during JSON imports, resolved `cpc` from host `PATH` for scheduled runs, and fell back to standard `/Applications/Chipacabra.app` paths for macOS native notifications when GUI settings have not yet recorded a helper path.
- Fixed `pipefail` `grep -q` shellcheck (`SC2337`) hazards in `.github/workflows/release.yml` macOS signing verification.

## v0.25.1 - 2026-12-28

### Features
- Added `apk` support for Alpine WSL distributions and Alpine Linux hosts: discovery, `apk version -l '<'` update checks, `apk --no-interactive upgrade`/`del` updates and uninstalls, residual cleanup commands, and `apk cache clean` maintenance actions.
- Expanded unmanaged-application resolution: cargo-installed binaries map to cargo packages while WinGet/rustup duplicates are skipped, built-in GitHub sources cover Kimi Code, chai and fd (including tag-prefix releases), Chipacabra/Edge/AppX packages are recognized as self-managed, removable unmanaged apps gain GUI uninstall actions, and Windows Update rows include version labels for recurring KB entries.
- Added a scripted TUI demo-video keyframe exporter for the screenshot/video tooling.

### Bug fixes
- Hardened standalone CLI scanning so uninstallers, installers, updaters, crash helpers and Chipacabra's own files and installation directories are never probed or listed, preventing PATH discovery from launching an uninstaller such as Chipacabra's own.
- Refused to uninstall the running Chipacabra installation from itself.
- Moved Windows cache, history, quarantine, logs and the default profile out of the `%LOCALAPPDATA%\chipacabra` install directory into `%LOCALAPPDATA%\chipacabra-cache`, migrating recognized legacy files on first start.
- Made Windows self-update and `install.ps1` launch the NSIS installer with `/UPDATE`, normalized legacy-path comparison before cleanup, and fixed GUI clippy lints and unmanaged-action coverage.
- Kept Cargo inventory helpers warning-free on Unix targets and made own-installation path checks portable across platforms.

## v0.24.7 - 2026-12-28

### Features
- The desktop GUI now checks for Chipacabra desktop and `cpc` CLI updates once every 24 hours while the app stays open (including in the tray), without rescanning installed applications. The background watcher wakes hourly, updates the sidebar update button, and shows a native notification once for each newly discovered version.

## v0.24.6 - 2026-12-28

### Bug fixes
- Fixed false winget updates for explicit profile rules when the discovered app reports a vendor-suffixed version (for example FFmpeg `9.1-full_build-www.gyan.dev` vs winget `9.1`): rule checks now read the installed version from `winget list --id <id> --exact` and prefer it over the app/CLI-reported version, so equal versions are no longer offered as updates.

## v0.24.5 - 2026-12-28

### Bug fixes
- Fixed uninstalling standalone CLI tools (Claude Code, Codex and other single-binary tools): removing a `CliTool` now deletes only its executable file (quarantined for undo) instead of failing silently with "removed 0 path(s)" and leaving the app and its update offer in place; macOS plans now include the CLI executable item as well.
- Fixed Windows Start Menu, Desktop, and pinned-taskbar shortcut icons not refreshing after an update or icon color/theme change: the shell icon location is rewritten, the Uninstall `DisplayIcon` registry value is updated, and Explorer icon notifications plus `ie4uinit -show` are triggered so stale cached icons are replaced.
- Refreshed Linux hicolor launcher icons and triggered `gtk-update-icon-cache` when the mascot color changes.

## v0.24.4 - 2026-12-28

### Bug fixes
- Removed the nested release-notes scrollbar in the desktop update dialog so the whole dialog scrolls as a single pane.
- Localized self-update release notes from the system locale: Russian (`ru`) and Chinese (`zh`) systems read the translated `notesRu` / `notesZh` fields from `latest.json`, while other locales and missing translations fall back to English.
- Redesigned the standard Windows/Linux app icon with a transparent background and a larger mascot (`936/1024` wide, no bounding plate), following Windows 11 transparent-icon guidance, and regenerated the bundled PNG/ICO assets.
- Applied the selected mascot color and theme to Windows Start Menu, Desktop, and pinned taskbar shortcut icons via generated multi-size `.ico` files, and to writable Linux user launcher icons, in addition to the live tray, window, Dock, and sidebar icons.

## v0.24.3 - 2026-12-28

### Bug fixes
- Fixed standalone CLI matching to identify built-in tools by executable stem (`agy`, `codex`, `claude`, `opencode`) instead of display name. A third-party `antigravity.exe` binary is no longer mislabelled as Google Antigravity CLI, so it no longer receives a phantom `1.0.82 -> 1.6.4` update from the official `agy` manifest; direct CLI installs additionally refuse to overwrite any target not named `agy`.
- Recreated Windows Start Menu and Desktop shortcuts as `Chipacabra.lnk` on install and update, migrating existing lowercase `chipacabra.lnk` shortcuts left by older releases, and fixed `install.ps1` deleting the refreshed shortcuts during legacy cleanup.
- Enlarged the mascot inside the standard Windows/Linux app icon tile so the window and taskbar icon matches native icon sizes instead of looking smaller than other open programs, and regenerated the bundled PNG/ICO assets.

## v0.24.2 - 2026-12-28

### Bug fixes
- Hid the brand header self-update badge in the TUI (`rail.rs`) when the running `cpc` binary itself has no strictly newer release available, preventing duplicate version labels (e.g. `v0.24.1` alongside `^ v0.24.1`) when only a separate desktop GUI bundle lags behind.
- Prevented the desktop GUI sidebar update icon (`App.tsx`) from flashing a busy spinner during silent background update checks or showing an update indicator when `version === currentVersion`.

## v0.24.1 - 2026-12-28

### Bug fixes
- Isolated external host commands spawned from the Linux `.AppImage` (`process_env::apply_host_env`) by stripping `$APPDIR`-scoped `LD_LIBRARY_PATH`, `PATH`, `PYTHONHOME`, `PYTHONPATH`, `XDG_DATA_DIRS`, `GTK_*`, `GIO_MODULE_DIR`, and AppImage runtime variables from child commands while keeping the GUI process environment intact, fixing `symbol lookup error` (`pacman`, `flatpak`, `fwupdmgr`) and Python startup crashes (`pip`, `pipx`) on Arch Linux and other newer distributions (#7).
- Fixed Unix process-group termination (`providers::process::terminate`) to guard `pid > 1` and pass `--` before negative PGIDs (`kill -KILL -- -<pid>`), preventing a `procps-ng` `getopt` bug on Ubuntu 22.04/Debian where negative PIDs without `--` could send `SIGKILL` to `0` or `-1` on command timeout.
- Fixed `pipx list --json` to check the command exit status before parsing JSON so failed runs report the real stderr message instead of `invalid JSON: EOF` (#7).
- Renamed the published Linux AppImage artifact to `Chipacabra-x86_64.AppImage` (with matching `.sig`, `.zsync`, and embedded `gh-releases-zsync` metadata) and cleaned up the README heading for AppImageHub catalog compatibility.

## v0.24.0 - 2026-12-27

### Features
- Added a unified one-click update indicator directly in the brand header (next to the Chipacabra logo, name and version) across both desktop GUI and TUI, replacing separate banners and footer links.
- Added full cross-platform self-update orchestration (`chipacabra-core::self_update::locate`, `gui_install`, `chipacabra-app::self_update::full`): clicking Install in GUI, TUI, or running `cpc self-update` now updates every installed component (both desktop GUI and `cpc` CLI/TUI) across macOS, Windows, and Linux (standalone, `.deb`, and `.AppImage`), with step-by-step progress, clickable TUI modal buttons, and automatic restart in both GUI and TUI (`--cli-only` remains available in CLI).
- Added transparent execution and verification plans across CLI (`cpc upgrade --dry-run`), TUI Inspector, and desktop GUI Inspector showing the exact update mechanism, command, admin requirement, and cryptographic checks before installing any update.

## v0.23.5 - 2026-12-27

### Features
- Added official Linux x86_64 `.AppImage` desktop releases built on `ubuntu-22.04` (glibc 2.35) for broad distribution compatibility, with dual auto-update support: signed in-app updates via `tauri-plugin-updater` (`latest.json` + embedded Minisign key) and embedded `gh-releases-zsync` metadata with a `.AppImage.zsync` sidecar for Gear Lever / AppImageUpdate delta updates (#3).

### Bug fixes
- Fixed Linux `.deb` in-app self-updates by routing `BundleType::Deb` (alongside `AppImage`) to `tauri-plugin-updater` (`linux-x86_64-deb` in `latest.json`, installing via `pkexec dpkg -i`) while keeping standalone `install.sh` `.tar.gz` installs on the signed `chipacabra-release.json` manifest.

## v0.23.4 - 2026-12-27

### Bug fixes
- Fixed macOS `.dmg` and `.zip` app installation (`providers::mac_install`) following symlinks such as `Applications -> /Applications` inside mounted disk images, which caused `ditto` to fail with `Cannot get the real path for source` after moving the existing bundle aside. Bundle discovery now ignores symlinks via `DirEntry::file_type()` and prefers the shallowest matching `.app`.
- Fixed Homebrew formula version detection (`scan::macos` and `providers::brew`) picking the oldest leftover keg instead of `linked_keg` / the newest installed keg when multiple versions exist in the Cellar.
- Clarified system update badges and Inspector notes in the GUI and TUI (`Restart after install` instead of `Restart required`, plus a non-auto-restart note) to clearly distinguish installable updates from already-staged `Restart pending` updates.

## v0.23.3 - 2026-12-27

### Bug fixes
- Fixed Unix subprocess timeouts in `providers::process` deadlocking when a timed-out command (such as a CLI `--version` probe) spawned a descendant process that kept `stdout`/`stderr` pipes open: commands now run in their own process group (`process_group(0)`), timeouts terminate the entire process group (`kill -KILL -<pgid>`), and timeout/cancellation paths no longer block waiting on pipe reader threads.

## v0.23.2 - 2026-12-27

### Features
- Added safe rich rendering of release notes in the GUI Inspector for HTML (including Sparkle XML feeds and escaped HTML entities), GitHub-flavored Markdown (headings, lists, task items, bold/italic/strikethrough, inline & fenced code, blockquotes, dividers and clickable `http(s)` links) and plain text, plus HTML-to-text formatting for TUI and `cpc show`.

### Bug fixes
- Allowed the update row badge/version sub-line to wrap onto a second line when multiple chips (such as `macOS Update`, `major` and `Restart pending`) are present, so version numbers are no longer truncated to ellipses.
- Gated the Unix-only `is_ruby_gem_binstub` test import under `#[cfg(unix)]` to keep Windows clippy clean.

## v0.23.1 - 2026-12-27

### Features
- Added direct-manifest update checking and verified SHA-512 binary installation for **Antigravity CLI (`agy`)**, alongside built-in GitHub release tracking for **Codex CLI (`codex`)**, **Claude Code (`claude`)** and **OpenCode (`opencode`)** even when the user profile has no explicit GitHub rules.

### Bug fixes
- Fixed `ops::check` skipping built-in CLI GitHub checks when no manual `github` profile rule was configured, and fixed `unmanaged_apps_with_updates` so up-to-date built-in CLIs appear in **Up to date** instead of **No source**.
- Fixed standalone GitHub CLI asset selection to strictly match OS, architecture, command name and supported archive formats (preventing macOS arm64 from selecting `.zst`, Windows `.exe`, desktop installers or unrelated binaries from multi-binary releases), and delegated updates for versioned self-managed Codex and Claude Code installations to their built-in `update` command.
- Cleaned up macOS CLI discovery: skipped `.app` bundle symlinks, `/Library/*`, macOS Cryptex bootstrap paths, Rokit shims, RubyGems binstubs and internal helper/backup binaries, deduplicated shadowed `PATH` commands, added parallel `--version` probing, and added `~/.opencode/bin`, `~/.claude/{bin,local}`, `~/.codex/bin` and Windows `%LOCALAPPDATA%\agy\bin` to the augmented `PATH`.
- Added `CLI Tool` labels across CLI/GUI views, localized the standalone CLI check stage and unmanaged reason in English/Russian/Chinese, fixed `install.sh` shellcheck and trailing-slash `CHIPACABRA_APP_DIR` safety on case-insensitive APFS, and isolated the `chipacabra-app` missing-profile test from local Gist sync settings.

## v0.23.0 - 2026-12-27

### Features
- Renamed the product and repository display name to **Chipacabra**, including the macOS app bundle (`Chipacabra.app`), window title, tray menu, TUI/CLI banners, GUI strings and documentation. Technical identifiers, crate names, `cpc` and configuration paths stay lowercase.
- Added standalone CLI discovery: executables on `PATH` and in user bin directories (including Codex CLI, Claude Code, Gemini CLI, Antigravity CLI and other AI harnesses) appear in the inventory. Popular tools have built-in GitHub repositories; standalone GitHub updates verify SHA-256 and replace the binary atomically.
- Provider commands now receive an augmented `PATH` with Homebrew, npm, cargo, go, bun, pnpm and other user tool directories, so GUI launches from Finder find them too.
- macOS builds publish a DMG with drag-to-Applications layout; `install.sh` installs `Chipacabra.app` into `/Applications` with an administrator prompt when needed, removes quarantine after checksum verification, registers it with Launch Services and adds `~/.local/bin` to zsh profiles.
- Windows NSIS now always creates the desktop shortcut through an installer hook, uses the app icon for installer/uninstaller and sets publisher/description metadata; `install.ps1` verifies and repairs shortcuts and migrates the old lowercase installation.

### Bug fixes
- Unified all TUI icons to one single-cell ASCII set; the settings gear no longer renders as a wide emoji glued to its label and every icon aligns to the same column.

## v0.22.0 - 2026-12-26

### Features
- Replaced the generic cube app icon and `cp` badges with a new pixel-art Chupacabra mascot rendered from one canonical `13x12` grid (`chipacabra_core::brand`) using platform HIG proportions (Apple `824/1024` squircle & `~15pt` menu bar glyph on macOS, `896/1024` on Windows/Linux) across macOS, Windows, Linux, GUI, TUI, CLI and the documentation site.
- Added selectable **Icon color** (`Auto` adaptive monochrome, `Mint`, `Coral`, `Blue`) in both desktop GUI and TUI Settings, persisted in `gui-settings.json` and updating the GUI sidebar, macOS Dock and menu bar template, Windows/Linux tray and window icon, TUI Navigation Rail and CLI banners live.
- Added Unicode half-block pixel-art Chupacabra headers in `cpc tui`, `cpc` and `cpc doctor`, respecting the saved icon color, terminal theme and `NO_COLOR`.
- Detected already-installed/staged system updates waiting for a reboot across macOS (`SystemVersion.plist` on the staged Update volume), Windows (`IUpdate.RebootRequired`) and Linux firmware (`fwupd` `needs-reboot` / `needs-activation`): GUI, TUI and CLI now badge them as **Restart pending**, explain the status in the Inspector, and block accidental re-installation.

## v0.21.0 - 2026-12-26

### Features
- Unlocked read-only navigation, selection and Inspector while update, uninstall or cleanup operations run.
- Added backend operation claims for updates, uninstalls, leftover cleanup and maintenance: unrelated apps and leftovers can be removed while an update batch runs, while queued updates, overlapping paths and shared package managers stay protected.
- Added per-operation cancellation (`cancel_operation`), active operation snapshots (`active_operations`) and scoped journals/logs for concurrent operations.

## v0.20.1 - 2026-12-26

### Bug fixes
- Fixed macOS system update checks to show the installed macOS and Safari versions and accept `softwareupdate` labels containing non-breaking spaces.
- Fixed gem version verification misreading Ruby default gems such as `bundler (default: 4.1.4, 4.1.3)` as outdated.
- Included Homebrew `stdout` diagnostics in failed upgrade errors so link conflicts list the conflicting file.

## v0.20.0 - 2026-12-26

### Features
- Added a separate top-level **System** section in the TUI and desktop GUI for OS updates:
  `windows-update` (non-driver Windows Update software updates), `macos-update`
  (`softwareupdate`), Linux `firmware` (`fwupdmgr`), `flatpak-runtime` and the existing
  Linux system packages and Windows Update drivers. System updates cannot be skipped or
  uninstalled and ignore profile skip rules.
- Added automatic startup update checks and an interactive self-update flow: the TUI has a
  self-update modal (`U` or Settings), a progress bar and a startup banner/rail action; the
  desktop GUI shows an update banner with download progress, updates the installed `cpc` CLI
  from Settings, and supports self-update on Linux through the signed release manifest.
- Extended the signed CLI manifest with the Linux `cpc` asset and desktop `guiAssets`.
- Updated Rust dependencies in both workspaces and npm packages in the desktop GUI.

## v0.19.1 - 2026-12-24

### Bug fixes
- Fixed Linux clippy and tests in leftover code (`leftovers/assess.rs`, `leftovers/orphans.rs`).
- Updated the Windows self-update archive test to use the expected binary name (`self_update/archive.rs`).
- Switched the macOS arm64 CI runner to `macos-15`.
- Updated GUI development tooling to override the vulnerable `parse5` dependency.
- No user-facing behavior changed; the release was rebuilt from a green `main`.

## v0.19.0 - 2026-12-24

### Features
- Added `cpc self-update` with a Minisign-signed release manifest (`chipacabra-release.json`), SHA-256/size verification, archive extraction and an atomic binary replacement; development builds are refused.
- Added desktop self-update checks and installation through the signed Tauri updater endpoint in Settings.
- Added publisher identity pinning (macOS Team ID, Windows certificate subject) with a local trust ledger; changed publishers and weaker evidence require explicit manual flags.
- Added optional `[policy]` settings: release cooldown, manual major upgrades, OSV advisory lookup, plus Sparkle critical/phased/minimum-auto hints.
- Added `learn` hints from bundled `app-update.yml` (`provider: github`, validated owner/repo).
- Enriched ecosystem updates with OSV advisory comparisons when opted in; `cpc show` and JSON expose fixes/remaining/introduced advisories.
- Parallelized independent GitHub rule and Sparkle feed lookups with deterministic output order.

### Bug fixes and cleanup safety
- Failed quarantines and registry export failures keep leftovers in place instead of deleting them permanently.
- Orphan application-data folders with documents, databases or nested executables are marked `risky`, symlinks are ignored, and risk is reassessed at clean time.
- Pinned all GitHub Actions to commit SHAs, verified their checksums in a check script, and replaced the mutable actionlint download with pinned extraction.

## v0.18.0 - 2026-12-23

### Linux support

- Added a Linux host backend: XDG desktop-entry scanner, Flatpak and Snap inventory,
  and a `linux` provider for `apt`, `dnf`, `pacman` and `zypper` packages with a
  separate **System packages** category.
- Enabled language ecosystems and GitHub Releases on Linux hosts: Linux assets are
  selected automatically, a SHA-256 checksum is mandatory, `.deb`/`.rpm` packages
  install through the distribution manager, while AppImages, archives, `.sh`
  installers and binaries go to `~/.local`.
- Added Flatpak and Snap providers and Linux uninstall planning through the owning
  package manager, Flatpak/Snap commands, or user-local desktop-entry cleanup.
- Added Linux leftovers, maintenance cache actions, `cpc doctor` checks, and a
  systemd user timer for `cpc schedule`.
- Chipacabra never runs as root on Linux: privileged commands are elevated one at a
  time through `sudo` (after an interactive `sudo -v` prompt) or `pkexec`.
- Added the interactive TUI **System** tab and Linux desktop GUI support through
  `pkexec`; CI builds the GUI on Linux and releases publish Linux x64 CLI and GUI
  archives plus a `.deb`; `install.sh` now installs on Linux.

## v0.17.3 - 2026-12-23

- The GUI can now resolve profile sync conflicts rule by rule, and WSL update actions
  are right-aligned.
### Bug fixes and cleanup safety

- Application and update search now matches only the application name and package ID in
  both the desktop GUI and the TUI; provider, source, version, publisher and other
  metadata no longer match the text query. Provider filtering stays on the dedicated
  provider filter.
- Cleanup actions release their buttons immediately after the operation finishes; the
  plan refreshes in the background only for the affected provider, and post-action update
  checks no longer lock the interface.
- Maintenance actions can expand their full path details with an individual size for every
  path. Path-based actions offer a separate confirmed clean button per path, and the
  backend verifies that the selected path belongs to the action.
- macOS system diagnostic logs now use `/usr/bin/log erase --all` with administrator
  rights instead of `rm -rf`, the protected CoreSimulator dyld cache action was removed,
  and administrator command errors strip the `osascript` wrapper.

## v0.17.2 - 2026-12-23

### Documentation and TUI

- Replaced outdated screenshots with localized high-DPI captures for English,
  Russian and Simplified Chinese (`docs/screenshots/{en,ru,zh}/`) covering the desktop
  GUI (Updates in One Dark and One Light, WSL2, Cleanup, Apps) and the interactive
  `cpc tui` (Updates in One Dark and One Light, Cleanup, Apps).
- Added a reproducible screenshot pipeline (`scripts/gen-screenshots.mjs`) that renders
  the real SolidJS GUI and real `ratatui` frames with native `.app` icons.
- Rewrote the README screenshot showcase in all three languages with theme-aware GUI and
  TUI heroes plus a collapsible gallery.
- Widened the TUI Navigation Rail from 22 to 24 columns so cleanup size badges
  (`610.0 MiB`) are not truncated in wide layouts.

## v0.17.1 - 2026-12-23

### TUI

- Fixed the `u` / `x` split: `u` only updates, cleans or runs maintenance and never
  uninstalls; `x` uninstalls selected (or highlighted) applications in Updates and Apps
  and is now exposed in the Updates action bar. Uninstall progress has a dedicated
  progress card and failed removals are shown in the log and alert banner.
- Mouse input is more reliable: capture errors are surfaced, pending terminal events are
  drained each tick, Doctor/Settings are clickable in the narrow header, hitboxes respect
  wide Unicode characters, modal lists scroll with the wheel, and clicking outside a
  non-destructive modal closes it. Modal content scrolling was fixed for short terminals.
- `n` opens details in Apps, Cleanup and Activity; Apps action hints match the current
  row type. Help is localized in English, Russian and Chinese, and Windows system locale
  detection now uses the OS locale.
- Fixed filtering and selection: `a` selects WSL updates, hidden selections are dropped
  consistently, filters cover displayed fields (installed version, publisher, path,
  localized labels, leftover risk/size), app kind labels are localized, stale or
  incompatible provider filters are reset, and counts stay consistent.
- Updated CLI/TUI documentation in English, Russian and Chinese.

## v0.17.0 - 2026-12-23

### TUI

- Redesigned `cpc tui` with an adaptive 3-zone component layout matching the desktop
  GUI: left Navigation Rail with live counts and Doctor health, central Toolbar with
  search/provider/grouping controls, workspace lists with Action Bar, and a live right
  Inspector panel (toggle with `I`, scroll with `J`/`K` or mouse wheel). Layout adapts
  from wide terminals down to 80x24.
- Theme system: `Terminal (ANSI)` default plus `One Dark` and `One Light` truecolor
  themes; interface localization (`System`, `English`, `Russian`, `Simplified Chinese`);
  mouse click and wheel support enabled by default and toggleable in Settings. Theme,
  language and mouse preferences persist in `gui-settings.json`.
- Updates and Apps parity: provider filter (`p`), Flat / By-provider grouping (`g`) with
  collapsible groups, collapsible WSL2 and Skipped sections with background WSL2 scan on
  Windows, Apps segmented sub-tabs (`All`, `Up to date`, `WSL2`, `No source`).
- Interactive Uninstall Preview modal (single and batch, with selectable leftovers on
  macOS), non-blocking Find Source with GitHub release preview and asset picker,
  contextual alert banners for blockers, failed updates, provider errors, sync errors and
  interrupted batches.
- Unified Cleanup section (Leftovers sorted by kind and size with reclaimable total plus
  async Source cleanup), Quarantine / Undo picker (`z`), session log overlay (`L`),
  Doctor modal (`d`) with auto-fix report, OSC 52 CLI copy (`y`), release URL (`o`) and
  reveal path (`e`).
- Settings modal (`s`): theme, language, mouse, GitHub Device Flow / PAT auth and API
  quota, GitHub Gist profile sync (enable, link, sync now, disconnect, delete) and daily
  scheduler controls.
- Added tests for TUI state, i18n, formatting and wide/narrow render layouts; updated
  CLI/TUI documentation in English, Russian and Chinese.

## v0.16.2 - 2026-12-22

### Shared application layer

- Added `chipacabra-app`, a shared use-case layer for the CLI, TUI and GUI: checks,
  install batches, skip/learn, cleanup, maintenance, uninstall planning and execution,
  diagnostics, GitHub auth, Gist sync and scheduling. Progress and per-item results use
  typed `AppEvent`s; cancellation uses scoped `CancelToken`s while keeping the legacy
  process-wide flag as a fallback.
- GUI cleanup, maintenance, doctor fixes, GitHub auth, Gist sync, source search and
  single uninstall now delegate to shared services; platform helpers such as the tray,
  Touch ID, elevation and App Store batching stay in the GUI adapter.

### CLI

- New commands: `cpc clean` (alias `cleanup`), `cpc maintenance`, `cpc uninstall`,
  `cpc quarantine` and `cpc doctor --fix`; `cpc apps` is an alias for `cpc scan`.
  Destructive commands show a plan first, support `--dry-run`, `--yes` and `--json`,
  require `--yes` without a TTY, and write data to stdout and progress/errors to stderr.
- `cpc check`, `show`, `skip`, `unskip`, `upgrade`, `auto`, leftovers, undo, doctor,
  history, schedule, sync and auth run through the shared application services.

### TUI

- `cpc tui` now has six sections (Updates, Apps, Cleanup, Maintenance, Activity, Doctor)
  with number/Tab navigation, confirmation modals, cancellation of running operations,
  detail overlays and section-specific help.
- Updates show install stages, skipped rows and skip/unskip, blocker retry and provider
  errors. Apps show up-to-date, WSL and unmanaged applications with uninstall and a source
  picker (GitHub, package managers, optional asset). Cleanup cleans leftovers with
  risk/size/reason and undoes quarantine; Maintenance runs source cleanup; Activity and
  Doctor show history, checks and safe fixes.
- Added headless rendering, state, cancellation and source-picker tests.

### Tests and documentation

- Added `chipacabra-app` unit tests, CLI integration tests and TUI tests; updated CLI,
  TUI and development documentation in English, Russian and Chinese.

## v0.16.1 - 2026-12-22

### Releases and installation

- GitHub Releases now include the desktop GUI: `chipacabra.app` tarballs for macOS Apple
  Silicon and Intel (ad-hoc signed) and a per-user NSIS installer for Windows x64. The
  release workflow validates every project version against the tag, checks the macOS
  bundle metadata, ad-hoc signs the macOS app, and generates `SHA256SUMS` and provenance
  attestations for both CLI and GUI assets.
- `install.sh` and `install.ps1` now install the desktop app together with `cpc`, verify
  both archives against `SHA256SUMS` before changing the system, and ask what to launch
  afterwards: the desktop app, `cpc tui`, or nothing. `CHIPACABRA_LAUNCH=gui|tui|none` or
  `CHIPACABRA_NO_LAUNCH=1` controls the prompt, and `CHIPACABRA_APP_DIR` changes the
  macOS app destination.
- README, FAQ, GUI and development guides in English, Russian and Chinese describe the
  desktop downloads, installation locations and unsigned-binary warnings.

## v0.16.0 - 2026-12-22

### Releases and installation

- GitHub Releases now publish prebuilt `cpc` archives for Windows x64, macOS Apple Silicon
  and macOS Intel via `.github/workflows/release.yml`, with `SHA256SUMS` and GitHub build
  provenance attestations. The workflow validates the tag against the workspace version
  and smoke-tests the native binaries.
- One-command installers `install.sh` (macOS) and `install.ps1` (Windows) download the
  latest release, verify the archive against `SHA256SUMS`, install `cpc` into a per-user
  directory and print next steps. `CHIPACABRA_VERSION` pins a release and
  `CHIPACABRA_INSTALL_DIR` changes the destination.
- The README, FAQ and development guide document downloads, checksum and attestation
  verification, and the release process in English, Russian and Chinese.

## v0.15.0 - 2026-12-22

### Providers and Windows inventory

- Explicit `msstore` profile rules now resolve the newest compatible package version
  from the public Microsoft Store display catalog, with ETag caching and fallback to
  `winget show`. Updates are installed through `winget install --source msstore`
  because `winget upgrade` does not see Store catalog versions.
- Self-updating and OS/vendor-managed Windows components (Steam content, Office
  Click-to-Run, Visual Studio Installer/SDK components, Windows Update components,
  NVIDIA/Intel/Realtek drivers and HP printer software) are classified as managed
  (`steam`, `office`, `visual-studio`, `windows-update`, `nvidia`, `intel`, `realtek`,
  `hp`) and shown under **Up to date** instead of **No source**.
- Vendor-only applications without an automated source (CryptoPro, Rostelecom/Gosuslugi
  plugin) remain under **No source** with specific explanations.

## v0.14.0 - 2026-12-22

### Desktop GUI

- Cleanup now covers Windows storage: browser profile caches (Chrome, Edge, Brave,
  Chromium, Yandex and Firefox), Zed, VS Code and TabNine caches, crash dumps and VS Code
  logs, the Windows npm cache in `%LOCALAPPDATA%\npm-cache`, the GUI webview cache, and
  system Windows Update, Delivery Optimization and error-report caches with one
  administrator prompt.
- WSL2 cleanup adds nvm download cache, uv cache, pnpm store and goimports cache actions.
- The Apps tab now has a segmented **All / Up to date / WSL2 / No source** filter;
  **WSL2** and **No source** are collapsible accordions docked above the action bar with
  always-visible headers and full-width rows matching host applications. The toolbar
  provider filter also lists **WSL2** and **No source**.
- Inline cleanup confirmations place the cancel cross in a reserved slot to the left of
  the confirm button so the button keeps its position and size.

### Providers and reliability

- nvm updates (host and WSL2) now remove the superseded Node version after installing
  the new one and migrating global packages, fixing repeated Node.js update offers.
- WSL2 nvm uninstall now switches away from the currently-active Node version (or
  deactivates nvm when it is the only version) and updates the default alias before
  removing it.
- WSL2 pip updates retry with `--ignore-installed` when a Debian-managed dependency
  blocks the upgrade with `RECORD file not found`.
- Go tools (host and WSL2) install using the package path recorded by `go version -m`,
  fixing `go install` failures for nested commands such as `staticcheck`.
- WSL2 npm uninstall previews and logs name the nvm Node version they target.

## v0.13.0 - 2026-12-22

### Desktop GUI

- Added a **WSL2** section to the Apps tab with installed packages from APT, DNF,
  Pacman, Zypper and global npm, nvm, Cargo, pip, pipx, gem and Go environments grouped
  by distribution, showing manager, installed and offered versions, and supporting batch
  uninstall through the existing preview.
- WSL2 updates now stream download and installation stages to the footer with downloaded
  bytes, total size when reported and transfer speed sampled from distribution caches.
- Added WSL2 cleanup actions to the Cleanup tab: APT/DNF/Pacman/Zypper caches and
  autoremove, npm cache/npx/logs, pip cache, Cargo registry/git caches, gem cleanup/cache
  and Go caches.
- Batch uninstall lists no longer collapse into empty bars when many applications are
  selected; modal cards keep their height and scroll.
- WSL2 distribution headers and actions wrap cleanly instead of overflowing.
- User-scope and per-user tool updates now run outside the elevated Windows helper while
  machine-wide winget and GitHub installs keep using one UAC prompt.

### Providers and reliability

- WSL2 pip checks skip Debian/Ubuntu-managed distributions under `/usr/lib`, avoiding
  `RECORD file not found` failures; WSL2 npm updates install the offered compatible
  version instead of `@latest`, fixing `EBADENGINE` on older Node versions.
- Host npm updates also pin the offered version; pip checks prefer `python -m pip` and
  fall back to the next candidate when a launcher refuses to run.
- Console output decoding now recognizes UTF-16LE and UTF-16BE with or without a BOM,
  fixing garbled `wsl.exe --status` output in diagnostics.
- winget reports an explicit administrator-context error for user-scope packages,
  retries packages with no offered upgrade when multiple versions are installed, and
  removes all installed versions before installing fresh.
- Windows registry scanning resolves Qt maintenance-tool icon paths to the real product
  executable and chooses the newer version when the executable reports one.
- Roblox keeps the newest installed entry when stale duplicates exist.

## v0.12.0 - 2026-12-22

### Desktop GUI

- Source cleanup now covers storage outside package managers: Cargo `target/` build
  directories discovered through `CACHEDIR.TAG` under `~/Programming`, `~/Projects`,
  `~/Developer`, `~/src` and `~/code` (override with `CHIPACABRA_PROJECT_ROOTS`),
  Chrome/Brave/Edge caches and browser updater downloads, Zed and TabNine caches,
  temporary files and user logs older than 7 days, and the Chipacabra webview cache.
  macOS also offers the CoreSimulator dyld cache and system diagnostic logs with one
  administrator prompt.
- Cleanup previews for age-filtered actions count only files that will actually be
  removed. The Cleanup tab keeps source cleanup available without active update
  providers and labels leftover volume as cleanable instead of free.
- The Cargo registry cache action also clears the sparse registry index.
- Quarantine is pruned automatically at CLI and GUI startup (7 days / 512 MB), and
  leftover cleanup notes explain that files stay in quarantine until pruning or
  `cpc undo`.
- macOS orphan-data detection no longer treats helper or companion bundles of installed
  applications (Telegram, Bitwarden, Keka and similar) or Chipacabra's own data as
  leftovers.

### CLI

- Added `cpc storage [--path <dir>] [--limit N] [--files <MB>] [--json]` to show the
  largest directories and, optionally, files under a path.

### Documentation

- Documented storage cleanup, quarantine pruning and `cpc storage` in English, Russian
  and Chinese.

## v0.11.0 - 2026-12-22

### Desktop GUI

- Added source cleanup in the Cleanup tab for every active source: Homebrew old versions,
  unused dependencies and cache; npm cache, old npx packages and logs; pip cache; Cargo
  registry and git caches; gem cleanup, RubyGems cache and broken gem installs; App Store
  cache/downloads; GitHub release cache; and old Chipacabra operation logs. Actions show a
  preview, size, confirmation and result.
- Cleanup now reports live progress in the footer (current item or command line, counters
  and an indeterminate bar when the total is unknown) and can be stopped. Deleting all
  leftovers is a cancellable backend batch with progress and partial results.
- Long operation output is summarized from the tail; partial Homebrew cleanup warnings are
  shown concisely instead of dumping the whole `Removing:` log.
- Leftovers appear above source cleanup, with Delete all actions for the whole list and per
  group, plus loading placeholders while cleanup options load.
- The footer progress bar moves below the status text on narrow windows instead of
  overlapping download speed.
- Touch ID setup explains when macOS requires Full Disk Access and offers a button to open
  the privacy settings pane; wrapped `osascript` errors are cleaned up.
- App Store single updates and Homebrew upgrades now forward provider progress, including
  cache-sampled Homebrew download speed.

### Providers and reliability

- Version ordering handles mixed alphanumeric pre-releases (`10.1beta04` > `10.0.3`), so
  beta applications are no longer offered a downgrade to an older stable release.
- Sparkle selects appcast items by machine build version (`sparkle:version`) and checks the
  installed bundle build, fixing false updates from malformed `shortVersionString` values
  such as Ghostty's old commit-hash entry.
- Cargo updates preserve the features used for the original install (`--features cli`),
  wait up to 60 minutes for heavy builds and verify the installed version afterwards.
- `gem` prefers a Homebrew Ruby when available, falls back to `--user-install` for
  root-owned gem directories or an administrator prompt on macOS, detects `RubyGems` errors
  reported with exit status 0, verifies the installed version and strips broken-extension
  warnings.
- pip self-updates fall back to `--ignore-installed` for Homebrew-managed pip, remove stale
  distribution metadata and verify the resulting version.

## v0.10.0 - 2026-12-21

### Desktop GUI

- Added live install progress: downloads show transferred bytes, total size and speed,
  winget phases (preparing, downloading, verifying, installing), retry notices and an
  elapsed installation timer in the footer.
- Successful items leave the update list as soon as their result arrives; failures stay
  listed with a compact first-line error and full details in Activity and the log tooltip.
- Added a Stop button that appears when hovering the disabled Update button. It cancels
  the current process tree and stops the remaining items; completed updates stay applied.
- Added batch uninstall from the Updates tab, Apps tab and WSL2 distributions with one
  preview, progress, per-item results and isolated retry of failures. Host uninstalls share
  one UAC prompt.
- The elevated install helper now owns the operation log, history entries, active-operation
  journal and a heartbeat. Closing the GUI keeps the batch running, and restarting
  reattaches to live progress or records an interruption marker.
- Added a copy button for the GitHub device code and a list of profile Gists on GitHub so
  another machine's Gist can be selected and linked.
- Activity keeps up to 200 entries; history details include updated versions and durations.

### Providers and reliability

- Winget transient network failures retry up to three times with classified error
  messages. Different installer technologies (PowerShell MSI to MSIX) now uninstall the
  old package first, stale packages attempt a direct install, and running app blockers
  are closed before one retry.
- pip self-upgrades retry through `python -m pip` when pip refuses to modify itself; pip
  updates and uninstalls pass `--break-system-packages` with an old-pip fallback.
- Streaming downloads with progress reporting for GitHub Releases, Roblox, Sparkle, macOS
  installers and WSL. Windows console output decodes UTF-8 first and falls back to CP866.
- WSL npm previews no longer append Node version text into the shell command.

## v0.9.2 - 2026-12-21

### Desktop GUI

- Added English, Russian and Simplified Chinese localization for the GUI. The default
  follows the OS locale (English fallback), and Settings offers System / English / Russian
  / Simplified Chinese with immediate, persisted switching. Backend progress, diagnostics,
  history, cleanup and provider errors are keyed messages; raw tool/OS output stays
  verbatim.
- Added macOS Touch ID for administrator prompts. Settings can enable `pam_tid.so` in
  `/etc/pam.d/sudo_local`; privileged operations then authenticate via `sudo` with Touch ID
  and fall back to the password prompt.
- Selected Mac App Store updates now run as one privileged batch with a single
  password/Touch ID prompt while keeping per-app progress, results and history.
- Failed updates stay listed with a summary banner showing each error and actions to retry
  failed items or open Activity; provider error banners gained **Check again**.
- The Inspector starts on the overview and no longer auto-selects the first row when
  switching tabs.
- Orphaned root-owned launchd autostart entries request administrator rights during cleanup,
  and false blocker prompts for download failures or app extensions are suppressed.

### Providers and reliability

- Mac App Store package capture now links the newest `.pkg` as soon as the download starts,
  tracks its inode/size/mtime, validates the archive, polls briefly for the short-lived
  receipt and falls back to the installed MAS receipt if needed.
- Sparkle downloads are no longer limited to 10 MiB; archives up to 512 MiB are accepted
  using the appcast length, fixing Keka and similar large updates.
- Documented the localization, Touch ID and App Store behavior in `docs/gui.md` and
  `docs/development.md` (with Russian and Chinese mirrors).

## v0.9.1 - 2026-12-21

### Documentation and GUI polish

- Replaced outdated screenshots with high-DPI captures of the redesigned three-pane GUI
  (`overview-dark`, `overview-light`, `wsl2`, `cleanup`, `apps`).
- Compacted `README.md`, `README.ru.md` and `README.zh.md` with theme-aware hero preview,
  collapsible gallery and a concise documentation table pointing details to `docs/` and
  the Starlight site.
- Updated `scripts/build-docs-site.mjs` to rewrite HTML `<img src>` / `<source srcset>`
  and nested badge links cleanly during documentation site builds.
- Updated the sidebar version badge in the GUI to match the current release.

## v0.9.0 - 2026-12-21

### Desktop GUI redesign

- Rebuilt the desktop window around a three-pane layout: a navigation rail with live
  section counters, WSL2 status, Undo cleanup, Doctor and Settings; a central workspace
  with a unified toolbar (live search, provider filter, flat/provider grouping, refresh)
  and action bar; and a right Inspector that becomes a slide-over drawer below 840 px.
  The default window is 960×660 (minimum 600×520) with System / Dark / Light themes.
- Split the SolidJS frontend into modules (`Sidebar`, `Toolbar`, `UpdatesView`,
  `AppsView`, `CleanupView`, `ActivityView`, `Inspector`, `Dialogs`). The Inspector shows
  publisher, provider/package ID with copy, discovery source, bundle ID, install path
  with Reveal in file manager, raw versions, a copyable `cpc` command and release notes
  with an Open release page link.
- Combined **Up to date** and **No update source** into the **Apps** tab with segmented
  filters; uninstall previews now work for up-to-date and skipped applications as well
  as pending updates. Added Settings for Appearance/GitHub/Gist sync, Environment
  diagnostics with **Fix all**, keyboard shortcuts (`/`/`⌘K`, `1`–`4`, `⌘R`, `Esc`), and
  safer `open_url`/`reveal_path` commands.
- Grouped **Cleanup** leftovers with reclaimable size, risk labels and inline delete;
  fixed clipping so long leftover lists scroll instead of collapsing.
- Expanded WSL2 background result merging to skipped, up-to-date, leftover and unmanaged
  entries and surfaced progress failures in the detailed dialog.

### Providers and sources

- Added a **Roblox** provider for Windows Player and Studio: it reads the installed
  product version from `Roblox*Beta.exe`, queries the Roblox LIVE client-version API,
  offers the matching versioned installer from `setup.rbxcdn.com` and verifies
  Authenticode before running it. `winget` now skips Roblox bootstrapper packages, and
  registry scanning reads the real product binary metadata.
- Added automatic Sparkle detection for Ghostty on macOS: when
  `com.mitchellh.ghostty` has `SUPublicEDKey` but no `SUFeedURL`, the scanner uses the
  official stable appcast `https://release.files.ghostty.org/appcast.xml`. Appcast
  parsing now also understands `sparkle:fullReleaseNotesLink`.
- GitHub repository previews now treat a missing `/releases/latest` (HTTP 404) as a
  repository without published releases and show an actionable warning instead of a
  provider HTTP 404 error.

### Fixes and maintenance

- Fixed operations checks building on macOS and updated provider coverage and tests.
- Updated documentation, README files and `llms.txt` in English, Russian and Chinese.

## v0.8.1 - 2026-12-21

### WSL2 and GUI

- WSL2 checks now run in the background after the host list loads, so the window is
  immediately usable and does not wait for WSL2 packages. Stale background results are
  discarded when a refresh starts.
- The footer shows a rotating WSL2 progress loader (also when Windows animations are
  disabled) with the current stage and percentage; clicking it opens a detailed progress
  dialog with stage history and errors.
- Successfully updated host applications move directly into **Up to date** with their new
  version, display name and source instead of disappearing until the next refresh.

### Windows updates and uninstall

- Elevated Windows uninstalls no longer report failure when the uninstaller writes an
  error message but exits with code 0, and registry cleanup treats an already-removed key
  as success; path cleanup retries briefly for asynchronous NSIS uninstallers.
- Elevated PowerShell helpers launch hidden, so uninstall and package-manager updates no
  longer flash a console window.
- Chocolatey MSI updates (including `nodejs`/`nodejs.install`) pass Restart Manager
  properties so Windows Installer does not stall for up to a minute waiting to restart
  processes it cannot restart. The footer also shows an animated spinner while updates or
  uninstalls are running.

## v0.8.0 - 2026-12-21

### Language ecosystems

- Added host providers for `npm`, `nvm`, `cargo`, `pip`, `pipx`, `gem` and `go` on
  Windows and macOS; their packages join the scan inventory and **Up to date**, can be
  updated or uninstalled with command previews, and are never treated as unmanaged.
- Added the same ecosystems inside WSL2 distributions: global npm packages for the
  system npm and every nvm Node version, nvm Node versions, cargo installs, global pip
  distributions, pipx environments, gems and Go tools. Project checkouts, virtual
  environments and project `node_modules` are never inspected or updated.
- WSL ecosystem checks run from `$HOME`, ignore `/mnt` and project `node_modules`, clear
  project environment overrides, and use only a global base Python interpreter for pip.
- Update keys and GUI rows include the ecosystem target (for example the nvm Node
  version) so separate environments update independently; WSL rows show their manager and
  target.

### GitHub Releases and WSL rules

- GitHub profile rules can target a WSL distribution with `distro = "<name>"`. Without
  an explicit asset pattern Linux packages and archives are preferred, and installation
  requires a matching `sha256` rule or GitHub asset digest before installing as root
  inside the distribution.
- Rule sync and skip/upsert identity include `distro`, keeping host and WSL rules
  separate.

### Uninstall and GUI

- Fixed elevated Windows uninstalls reporting failure when the uninstaller wrote to
  stderr but exited with code 0; cleanup retries briefly so asynchronous NSIS uninstallers
  do not produce false "file in use" warnings.
- WSL ecosystem rows show manager and target labels, lock `pacman` per row and support
  uninstall previews for ecosystem packages.
- Updated English, Russian and Chinese documentation, README files, profile example and
  `llms.txt`.

## v0.7.0 - 2026-12-21

### Sources and unmanaged apps

- **No update source** is computed after every provider runs and excludes apps
  present in updates, skipped or up-to-date lists; it also matches normalized duplicate
  names such as `PowerShell` / `PowerShell 7.6.x`, ignores source-less ARP entries and
  filters inbox Microsoft AppX components.
- Fixed `winget` table parsing when wide columns collapse to single spaces (restoring
  rows such as Google Chrome) and fixed `winget list` parsing with an Available column.
- Explicit `winget` and `msstore` profile rules now check packages with `winget show`
  and manage apps that the winget upgrade table does not discover.
- **Find source** searches winget and Microsoft Store packages alongside GitHub, shows
  package candidates with source and version, saves the selected rule and checks the app
  immediately; package candidates stay visible when GitHub search fails.
- Unmanaged driver and OS-component rows explain how to update them through Windows
  Update, OEM/Intel/NVIDIA tools, Microsoft Store, Steam, Office Click-to-Run or the Edge
  updater.

### Desktop GUI and Windows runtime

- **No update source** is now a collapsible section matching WSL, Up to date, Skipped,
  Leftovers and Activity.
- Footer diagnostics, refresh and settings buttons share the same 32x32 size, icon
  size, hover style and 8px spacing; footer padding is symmetric.
- Fixed Windows build/dev issues: `providers::macports` is enabled on all platforms with
  macOS-only helpers gated, `lucide-solid` emits a Windows file URL for Vite/Solid, and
  leftover autostart scanning uses `map_or_else`.

## v0.6.0 - 2026-12-20

### Providers and scanning

- Scoop packages are discovered from `~/scoop` and global manifests, Chocolatey packages
  from `lib` `.nuspec` files, and MacPorts ports from `port installed`; they join the
  managed inventory and show their source in the GUI.
- Scoop, Chocolatey and MacPorts updates can be uninstalled through their package manager.
  Chocolatey upgrades and removals run elevated with one UAC prompt; MacPorts uses the
  administrator prompt.
- Orphaned-data review scan on Windows (`%APPDATA%`/`%LOCALAPPDATA%`) and scheduled-task
  checks for missing executables; new `cpc orphans [--json]` command.
- Windows blocker detection uses the Restart Manager API.

### GitHub sources, auth and sync

- `learn --asset` and a new GUI installer-asset dropdown store explicit choices in
  `assets` for the current `os-arch`; automatic selection stays unpinned.
- TUI adds a candidate picker and manual URL/`owner/repo` prompt when GitHub search is
  ambiguous or empty; matching tracks `updated_at` and adds description/platform bonuses;
  repository searches use the ETag cache.
- Gist sync retries concurrent remote changes, pushes after `skip`/`unskip` in CLI and
  TUI, shows the Gist link and last-sync summary, lists conflicts line by line, stores
  local settings with `0600` permissions, and adds a confirmed **Delete Gist** action.
- `doctor` checks the Windows Update drivers provider and shows the last provider error;
  token checks show the API reset time; Tauri login commands use the documented names.

### GUI, TUI and documentation

- The Leftovers header shows total space to free; Settings explains classic and
  fine-grained token scopes; the TUI footer reports profile sync errors.
- English, Russian and Chinese documentation updated, including contributor OAuth App
  registration.

## v0.5.1 - 2026-12-20

### Fixes

- Version checks handle macOS bundles that report a short version and numeric build
  separately (`5.1.1` + `10` matches release `5.1.1.10`) and no longer offer a false
  update for AmneziaVPN.
- Adding a GitHub source checks only the new rule instead of rescanning every provider
  and application; the result updates the list, unmanaged apps and tray count directly.
- Managed apps with no updates appear in **Up to date** with their source, so adding a
  source no longer makes the app disappear from the window.
- Skipped updates are listed in **Skipped** and can be restored individually;
  **Skip** and **Restore** show inline loaders and ignore repeated clicks.
- Cleaned leftovers are removed from the list immediately, review-only notes are
  informational instead of warnings, and already removed entries are pruned cleanly.

### Desktop GUI

- Action buttons now match the height of adjacent inputs.
- **Activity** starts collapsed and shares the same collapsible header style as WSL,
  **Up to date**, **Skipped** and **Leftovers**.
- Custom SVG and glyph icons were replaced with per-icon `lucide-solid` imports with
  tree-shaking; a small Solid 2 compatibility shim covers `splitProps`.

## v0.5.0 - 2026-12-19

### Diagnostics and source discovery

- The footer `doctor` badge is now a button: it opens a panel with every environment
  check, details and **Check again**; provider check errors are listed individually.
- **No update source** rows explain why an app has no known source and offer a `?` help
  button.
- Smarter GitHub lookup: CamelCase names are split into words, extra search queries are
  tried, repository owners are scored against publishers and `AmneziaVPN` finds
  `amnezia-vpn/amnezia-client`.
- **Find source** opens a repository picker with candidates (description, stars,
  language, last push, archived/fork badges), a manual GitHub URL or `owner/repo` field,
  and a preview of the latest release and compatible installer before saving.
- `cpc learn` accepts GitHub URLs and URLs with `.git`/release paths; ambiguous matches
  print richer candidates.

### GitHub authentication and API limits

- GitHub OAuth Device Flow with the built-in Chipacabra OAuth App, plus personal access
  token fallback; the browser opens automatically with the one-time code.
- Tokens are stored in macOS Keychain or Windows Credential Manager; `GITHUB_TOKEN` and
  `GH_TOKEN` remain environment fallbacks. Secrets never enter the profile, logs,
  diagnostics or sync files.
- New **Settings** dialog: GitHub sign-in, token entry, account login, API quota and sign
  out.
- Unified GitHub client reports authentication and rate-limit errors with reset times;
  `cpc auth login|status|logout` and `cpc doctor` use the same account.

### Profile sync and platform assets

- Private GitHub Gist sync: **Sync across machines** in Settings can enable, link,
  sync now and disconnect; automatic pull before checks and push after `learn`/skip work
  in the GUI, CLI and TUI. Conflicts are listed without overwriting either profile.
- `assets` map in profile rules stores per-platform/per-architecture asset patterns
  (`macos-aarch64`, `windows-x86_64`, ...); legacy `asset` remains compatible. GitHub
  releases prefer the current CPU architecture.
- `cpc sync` understands `--gist` and `--id <gist-id-or-url>` alongside `--remote`.
- Documentation and READMEs updated in English, Russian and Chinese.

## v0.4.0 - 2026-12-18

Large release: daily UX, background checks, safer cleanup with undo and new providers.

- **Release notes** from GitHub Releases, Sparkle and the Mac App Store (`cpc show`,
  TUI `n`, GUI **i**).
- **Version skipping** per rule (`cpc skip`/`unskip`, GUI **Skip**, TUI `i`).
- **Blocking processes** detected on failed installs; CLI `--close-blockers`, TUI `c`,
  GUI **Close & retry**.
- **Unmanaged apps** (`cpc scan --unmanaged`, **No update source** section with
  **Find source**).
- **Tray / menu bar counter**: icon title and tooltip show the update count, menu has
  **Open Chipacabra**, **Check for updates (N)** and **Quit Chipacabra**; closing the
  window hides it to the tray.
- **`cpc doctor [--json]`**, `cpc check --json` with exit codes 0/10/1, `last-check.json`,
  `history.json` and `cpc history`, daily scheduler (LaunchAgent / Task Scheduler),
  native notifications, `cpc auto --mode notify|auto`, `auto = true` allowlist and
  `cpc upgrade --auto`.
- **Quarantine and undo**: removed files and `.reg` exports go to
  `<cache>/chipacabra/quarantine/<op-id>/`; `cpc undo [op-id]` and GUI **Undo** restore
  the latest cleanup. Auto-prune after 7 days or 512 MB.
- **Leftover explanations**: reason, approximate size and risk (`safe`, `review`,
  `risky`); `cpc leftovers [--json]`; orphaned autostart entries and macOS Library data
  (review-only) are detected.
- **New providers**: Scoop, Chocolatey, Microsoft Store (`winget --source msstore`) and
  MacPorts; provider merge priorities updated.
- Windows and macOS uninstall/cleanup paths now use quarantine where possible; docs
  updated in three languages.

## v0.3.1 - 2026-12-18

- Driver and update rows without a Windows Update version show `latest` and the release
  date instead of overflowing titles.
- Driver uninstall is back: third-party driver packages use
  `pnputil /delete-driver <oemNN.inf> /uninstall /force` through one UAC prompt; offers
  without an installed package are hidden in Windows Update.
- Uninstall previews show only meaningful notes; hardened cleanup and docs in three
  languages.

## v0.3.0 - 2026-12-18

- **WSL2 uninstall and leftovers**: per-package uninstall previews and cleanup of
  residual config and orphaned packages.
- **Windows drivers provider** through Windows Update Agent with installed driver
  comparison and one UAC prompt.
- **Profile sync** (`cpc sync --remote <path>` / `CHIPACABRA_SYNC_PATH`) with three-way
  merge and conflict reporting.
- **Reliable Windows uninstall**: machine-wide apps run through one elevation helper;
  MSI error 1605 falls back to direct cleanup; install directory inferred from the
  uninstaller path; operation logs recorded.
- **GUI refresh**: full-width progress loader with real stages, flat monolith layout,
  search moved next to the provider filter, collapsed WSL/Leftovers sections and no
  duplicate custom close button.

## v0.2.0 - 2026-12-18

- **WSL2 package updates** through `apt`, `dnf`, `pacman` and `zypper`; one distro
  failing does not stop the others.
- **WSL GUI section** with counter, package manager and per-distro update button; main
  Update and Select all only touch host apps.
- **Leftovers cleanup** for orphaned uninstall entries and broken shortcuts, with trash
  action and confirmation; stale entries no longer appear as updates.
- **Windows uninstall preview and execution** in the GUI; CLI/TUI show `wsl:<distro>`
  updates and leftover lines.

## v0.1.1 - 2026-12-18

- **Mac App Store reliability**: when `mas` hangs after downloading a package, install
  the saved `.pkg` with `/usr/sbin/installer`, restore the receipt and verify the
  installed version; stop stale `mas` processes.
- Automatic **`mas` installation** via Homebrew when missing; fixed elevated `mas`
  environment.
- Failed updates stay retryable and successful rows disappear without a full rescan;
  Sparkle retries and cached fallback; GUI provider filter, full-width errors, long and
  comma-separated version handling and larger trash icon.

## v0.1.0 - 2026-12-17

- First public release: Windows scanner (registry, Program Files, AppX/MSIX), `winget`
  provider, GitHub Releases provider and `cpc learn` profile rules, installer
  verification, CLI and TUI; binary renamed to `cpc`.
- macOS support: `.app`/Spotlight/`system_profiler` inventory, Homebrew casks and
  formulae, Mac App Store, Sparkle appcasts, native application icons, macOS uninstall
  preview with selective leftovers and one administrator prompt.
- Desktop GUI (Tauri v2 + SolidJS) for Windows and macOS with opaque window and native
  macOS overlay title bar; `apps.toml` profile and sync-ready layout.
