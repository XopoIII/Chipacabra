# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.26.1

Fixes `crates.io` packaging for `chipacabra-cli` so `cargo install chipacabra-cli` builds cleanly with all bundled TUI locale catalogs (`en`, `ru`, `zh`, `es`), shipping the full v0.26 feature set across GitHub Releases and crates.io.

### Highlights

- **Working `crates.io` packaging (`chipacabra-cli`):** Mirrors the TUI JSON locale catalogs and manifest inside `crates/chipacabra-cli/locales/` (enforced byte-for-byte by `scripts/check-locales.mjs`) so `cargo package` / `cargo publish` and `cargo install chipacabra-cli` succeed on every platform.

## Chipacabra v0.26.0

Adds interactive Arch Linux AUR support (`paru`/`yay`/`pikaur`), deterministic export/import and unattended deployment workflows, `chipacabra://` deep links, custom package source discovery, timed skips and bounded parallel checks with timeouts, preflight blocker UX and Windows single-UAC upgrades, native macOS notifications, Spanish UI with a community localization pipeline, and package manager release manifests.

### Highlights

- **Interactive Arch Linux AUR support (#9):** Checks AUR updates via installed `paru`, `yay` or `pikaur` in the System section alongside `pacman` (showing source, versions, VCS `devel` markers, and AUR/local/foreign inventory classification via cached AUR RPC while honoring `IgnorePkg`/`IgnoreGroup`). Selected AUR packages run in one batched interactive invocation (`<helper> -S ...`) after repository updates, with an explicit **Update all AUR** action (`cpc upgrade --aur-all`), an embedded xterm.js PTY terminal in the desktop GUI (with Linux AppImage host-env isolation and buffered early output), and strict refusal of root or unattended runs.
- **Faster, safer checks & version policy:** Independent providers run through a bounded deterministic worker pool with per-manager locks and optional `[timeouts]` (`check_seconds`, `install_seconds`, `http_seconds`, `retries`). Added `skip_until` timed skips (`cpc skip --until 7d`, GUI 7/30-day/permanent options), global and per-rule `major_only` policy, sortable update lists, provenance/install dates in GUI & TUI Inspectors, and preflight blocking-process detection with close-and-retry plus single-UAC machine-wide `cpc upgrade` on Windows.
- **Custom sources, deep links & CLI ergonomics:** Detects Homebrew custom taps (`brew_tap`), Scoop buckets (`scoop_bucket`), and local npm/pip/Cargo registries in `cpc doctor`, upgrades `cpc learn` with GUI preview & undo (`cpc unlearn`), adds `chipacabra://check` / `chipacabra://update/<provider>/<package>` deep links and `cpc open`, adds `cpc export` / `cpc import`, `cpc completions` / `cpc man`, shared update filters, XDG `apps.toml` + `apps.d/` drop-ins, `[network]`/`[mirrors]` proxy support, and unattended allow/block lists with execution contexts.
- **Native macOS notifications, Spanish UI & packaging manifests:** Bundled `Chipacabra.app` delivers banners via `UNUserNotificationCenter` (plus `--notify` helper for CLI/scheduled runs) with the Chipacabra app icon instead of Script Editor; GUI/TUI catalogs moved to Weblate/Crowdin-compatible JSON under `locales/` with a new Spanish (`es`) UI and RTL-safe layout; releases attach deterministic WinGet, Homebrew, Scoop and AUR manifests (`chipacabra-packaging.tar.gz`) and `SIGNING.txt` status alongside conditional Authenticode/Developer ID signing hooks.

## Chipacabra v0.25.1

Prevents Chipacabra from running or uninstalling itself through PATH probing, separates Windows cache and state from the installation directory, and adds Alpine WSL `apk` support plus clearer unmanaged-app handling.

### Highlights

- **Safer PATH scanning and self-protection:** standalone CLI discovery no longer probes uninstallers, installers, updaters, crash helpers, or anything named after Chipacabra or inside its installation directory, and uninstalling the running Chipacabra from itself is refused. Windows self-update and the install script run the NSIS installer in `/UPDATE` mode, and legacy cleanup compares normalized paths before touching old directories.
- **Separate Windows cache directory with migration:** state, history, quarantine, logs and the default profile moved from `%LOCALAPPDATA%\chipacabra` (which collided with the `%LOCALAPPDATA%\Chipacabra` app installation directory) to `%LOCALAPPDATA%\chipacabra-cache`, migrating recognized existing entries on first start.
- **Alpine WSL `apk` support:** Alpine distributions are discovered and checked with `apk version -l '<'`, updated with `apk --no-interactive upgrade`, uninstalled with `apk --no-interactive del`, and get `apk cache clean` cleanup actions; host Alpine Linux is covered by the `linux` provider.
- **Better unmanaged-app resolution:** cargo-installed binaries map to cargo packages while WinGet/rustup duplicates are skipped; built-in GitHub sources cover Kimi Code, chai and fd (including tag-prefix releases); Chipacabra, Edge and AppX packages are recognized as self-managed; removable unmanaged apps have uninstall actions in the GUI; Windows Update shows version labels for recurring KB entries.

## Chipacabra v0.24.7

Checks for Chipacabra desktop and `cpc` CLI updates once a day while the app stays open, without rescanning installed applications.

### Highlights

- **Daily self-update check in the background:** While the desktop app stays open (including hidden in the tray), a background watcher wakes hourly and re-checks once every 24 hours for newer Chipacabra desktop and `cpc` CLI releases. The sidebar update button refreshes, and a native notification appears once for each newly discovered version.

## Chipacabra v0.24.6

Fixes false winget update offers when the app reports a vendor-suffixed version that winget considers equal.

### Highlights

- **No phantom FFmpeg / winget rule updates:** Explicit winget profile rules now read the installed version reported by `winget list --id <id> --exact` and prefer it over the app or CLI version. The Gyan FFmpeg build's `9.1-full_build-www.gyan.dev` is therefore recognized as the same `9.1` winget already reports instead of offering `9.1` again.

## Chipacabra v0.24.5

Fixes standalone CLI uninstall leaving binaries behind, and makes Windows shell shortcut icons refresh to the chosen mascot color instead of staying on a stale cached icon.

### Highlights

- **CLI tools really uninstall now:** Uninstalling a standalone CLI such as Claude Code removes only its executable (quarantined for undo) instead of reporting success with zero removed paths and leaving the app and its update row in place; macOS uninstall plans list the executable too.
- **Windows shortcut icons refresh:** Start Menu, Desktop, and pinned-taskbar shortcuts are rewritten to the generated color-matched ICO, the Uninstall `DisplayIcon` entry is updated, and Explorer icon-change notifications plus `ie4uinit -show` replace stale cached tile icons after updates and color/theme changes.
- **Linux launcher cache refresh:** User hicolor launcher PNGs are rewritten and the icon cache is refreshed when the mascot color changes.

## Chipacabra v0.24.4

Fixes the update dialog's double scrollbar, localizes release notes for the system language, and brings the Windows/Linux icon and mascot colors in line with native Windows 11 conventions.

### Highlights

- **Single scrollbar in the update dialog:** Release notes no longer have their own nested scroll area; the dialog scrolls as one pane.
- **System-language release notes:** Russian and Chinese systems read translated `notesRu` / `notesZh` release notes from `latest.json`, and other locales fall back to English.
- **Windows 11-style icon:** The standard Windows/Linux app icon now uses a transparent background with a larger mascot instead of a dark tile, and the bundled PNG/ICO assets were regenerated.
- **Icon color everywhere:** The mascot color and theme setting now also updates Windows Start Menu, Desktop, and pinned-taskbar shortcut icons (generated multi-size `.ico` files) and writable Linux user launcher icons, alongside the live tray, window, Dock, and sidebar icons.

## Chipacabra v0.24.3

Fixes built-in CLI detection that misidentified unrelated binaries as Antigravity CLI, and makes the Windows/Linux taskbar icon match native app icon sizes.

### Highlights

- **No more phantom Antigravity CLI update:** Built-in CLI sources now match executables by file stem (`agy`, `codex`, `claude`, `opencode`) rather than display name. A third-party `antigravity.exe` (Antigravity Client) is shown as a regular CLI instead of being offered an `agy` update that would overwrite it, and direct `agy` installs refuse to replace non-`agy` targets.
- **Capitalized Start Menu shortcuts after updates:** Windows Start Menu and Desktop shortcuts are recreated as `Chipacabra.lnk` on install and update, migrating older lowercase `chipacabra.lnk` shortcuts; `install.ps1` no longer deletes the refreshed shortcuts while cleaning up legacy names.
- **Larger taskbar/window mascot:** The mascot now fills the standard app icon tile on Windows and Linux, matching the visual scale of other open programs in the taskbar, with regenerated PNG/ICO assets.

## Chipacabra v0.24.2

Hides redundant self-update version badges in the TUI and GUI when the running app itself has no newer release available.

### Highlights

- **No duplicate version badge in TUI:** The brand header update badge now appears only when `cpc` itself has a strictly newer release available, avoiding showing two identical versions when only a separate desktop bundle lags.
- **Quieter GUI header indicator:** The sidebar update button no longer flashes a spinner during silent startup update checks and ignores entries whose target version matches the installed version.

## Chipacabra v0.24.1

Fixes Linux AppImage child-process environment isolation on Arch Linux and other newer distributions, a critical Unix timeout process-group kill bug on Ubuntu 22.04/Debian, `pipx` error reporting, and AppImageHub catalog compatibility.

### Highlights

- **Linux AppImage environment isolation (#7):** External commands spawned by the desktop `.AppImage` (`pacman`, `flatpak`, `fwupdmgr`, `pip`, `pipx`, `xdg-open`, etc.) now run with a clean host environment stripped of `$APPDIR`-scoped `LD_LIBRARY_PATH`, `PYTHONHOME`, `PYTHONPATH`, `PATH`, `XDG_DATA_DIRS`, and GTK/GIO paths, preventing `symbol lookup error` and Python stdlib crashes on distributions newer than Ubuntu 22.04.
- **Safe Unix timeout termination:** Fixed `kill -KILL -- -<pid>` (with `pid > 1` guard) so `procps-ng` on Ubuntu 22.04/Debian never misparses negative PGIDs as `kill(0)` or `kill(-1)` when a provider command times out.
- **Clearer `pipx` diagnostics & AppImageHub naming:** `pipx list` now checks command exit status before parsing JSON, and the published AppImage asset is renamed to `Chipacabra-x86_64.AppImage` (in-app updates from `v0.24.0` migrate seamlessly via `latest.json`).

## Chipacabra v0.24.0

Introduces a unified one-click full update button right next to the Chipacabra logo and version in both GUI and TUI, plus transparent execution and verification plans before every update.

### Highlights

- **Header update icon & one-click full self-update (GUI & TUI):** When a newer Chipacabra release is available, a clean update icon appears directly beside the logo, title and version in both the desktop GUI and the TUI. Clicking it opens a compact update dialog that updates **both** the desktop app and `cpc` CLI/TUI together across macOS, Windows, and Linux (standalone, `.deb`, and `.AppImage`), then automatically restarts into the new version.
- **Full `cpc self-update` support:** `cpc self-update` now also updates an installed desktop GUI alongside `cpc` by default (pass `--cli-only` to update only the CLI).
- **Execution & verification plans:** CLI (`cpc upgrade --dry-run`), TUI Inspector, and GUI Inspector now display the exact upgrade mechanism, command, elevation requirements, and cryptographic verification steps before running an update.

## Chipacabra v0.23.5

Adds official Linux x86_64 `.AppImage` releases with built-in and `zsync` auto-updates, and fixes in-app `.deb` self-updates on Linux.

### Highlights

- **Official Linux `.AppImage` with auto-updates (#3):** Each release now publishes `chipacabra-gui-x86_64-unknown-linux-gnu.AppImage` (built on `ubuntu-22.04` / glibc 2.35 for Ubuntu 22.04+, Debian 12+, Mint 21+, Fedora, Arch and other distros) together with `chipacabra-gui-x86_64-unknown-linux-gnu.AppImage.zsync`. In-app updates verify the Minisign signature through `tauri-plugin-updater` (`latest.json`), atomically replace the `.AppImage` and restart; external AppImage managers such as Gear Lever and AppImageUpdate can also delta-update via the embedded `gh-releases-zsync` metadata.
- **Working in-app `.deb` updates on Linux:** `.deb` installations now route through `tauri-plugin-updater` (`linux-x86_64-deb` in `latest.json` via `pkexec dpkg -i`) instead of attempting unprivileged binary replacement, while `install.sh` tarball installs continue updating through `chipacabra-release.json`.

## Chipacabra v0.23.4

Fixes macOS `.dmg` app updates failing on `Applications` symlinks, multi-keg Homebrew version reporting, and restart-after-install labels for OS updates.

### Highlights

- **macOS DMG symlink fix:** `.dmg` and `.zip` installers no longer follow symlinks such as `Applications -> /Applications` when locating the `.app` bundle to copy, preventing `ditto` failures during Sparkle/GitHub app updates.
- **Accurate Homebrew formula versions:** When multiple kegs remain in the Homebrew Cellar, Chipacabra now reports the active `linked_keg` (or newest keg) instead of the oldest leftover version.
- **Clearer restart badges:** Installable OS updates now display **Restart after install** with an Inspector note clarifying that Chipacabra never restarts automatically, distinguishing them from already-staged **Restart pending** updates.

## Chipacabra v0.23.3

Fixes a macOS/Linux subprocess timeout deadlock during CLI version probing and provider commands.

### Highlights

- **Process-group timeout cleanup on Unix:** Subprocesses now run in their own process group (`process_group(0)`) so timeouts terminate the full process tree (`kill -KILL -<pgid>`) instead of hanging on pipes held open by orphaned child processes.

## Chipacabra v0.23.2

Formatted HTML/Markdown release notes across GUI, TUI and CLI, plus multi-line badge/version wrapping in Updates.

### Highlights

- **Rich release notes:** Sparkle HTML feeds, escaped HTML entities, GitHub Markdown and plain text release notes now render cleanly in the GUI Inspector (with safe link handling and stripped `<script>`/`<style>`) and as readable plain text in TUI and `cpc show`.
- **Readable versions on dense rows:** Update rows with multiple badges (`macOS Update`, `major`, `Restart pending`) wrap the version pair cleanly instead of truncating it.
- **CI fix:** Fixed a Unix-only test import in `chipacabra-core` for Windows builds.

## Chipacabra v0.23.1

macOS CLI update fixes for Codex CLI (`codex`), Antigravity CLI (`agy`), Claude Code (`claude`) and OpenCode.

### Highlights

- **Built-in CLI updates out of the box:** `codex`, `agy` (Antigravity CLI via its official SHA-512 manifest), `claude` and `opencode` now appear automatically in **Updates** and **Up to date** without manual GitHub profile rules.
- **Safe cross-platform CLI installs:** GitHub CLI asset selection strictly matches OS, architecture, command name and supported archive formats; versioned Codex and Claude Code installations delegate to their native `update` command.
- **Cleaner, faster macOS CLI scan:** skips `.app` symlinks, `/Library/*`, Cryptex paths, Rokit shims, RubyGems binstubs and helper/backup binaries, deduplicates shadowed `PATH` entries, probes versions in parallel, and adds `~/.opencode/bin` and `~/.claude/{bin,local}` for Finder-launched GUI.
- **Installer & test fixes:** fixes `install.sh` `shellcheck` and trailing-slash `CHIPACABRA_APP_DIR` handling on APFS, adds `CLI Tool` labels across CLI/GUI, and fixes a macOS unit test affected by local Gist sync.

## Chipacabra v0.23.0

Chipacabra naming, standard installers/shortcuts, unified TUI icons and CLI/AI-harness updates.

### Highlights

- **Chipacabra everywhere:** product, app bundle, shortcuts, window, tray, TUI/CLI banners and documentation now use the **Chipacabra** name; repository URLs point to `Xopoiii/Chipacabra`.
- **Normal installation:** macOS publishes a DMG and installs `Chipacabra.app` into `/Applications` with an admin prompt, Launch Services registration and zsh `PATH` setup; Windows NSIS always creates desktop and Start menu shortcuts, sets icons/metadata, and `install.ps1` repairs shortcuts and migrates the old installation.
- **CLI tools and AI harnesses:** standalone executables on `PATH` and in user bin directories (Codex CLI, Claude Code, Gemini CLI, Antigravity CLI and any other CLI) are discovered and shown in Apps/Updates; standalone GitHub updates require SHA-256 and replace binaries atomically. Provider commands get an augmented `PATH` so Finder-launched GUI finds Homebrew/npm tools.
- **Unified TUI icons:** one ASCII single-cell icon set replaces mixed emoji-width glyphs; the settings icon aligns with its label.

## Chipacabra v0.22.0

New pixel-art Chupacabra mascot and selectable icon colors across GUI, TUI, tray and CLI.

### Highlights

- **Pixel-art Chupacabra mascot:** one canonical `13x12` pixel matrix drives crisp nearest-neighbor app icons (`.icns` with Apple `824/1024` squircle safe area, `.ico` and PNGs with `896/1024` Windows/Linux safe area), SVG brand marks, documentation site assets and Unicode half-block terminal art.
- **Selectable icon color everywhere:** pick `Auto` (theme-adaptive monochrome), `Mint`, `Coral` or `Blue` from GUI or TUI Settings to update the GUI sidebar, macOS Dock and menu bar, Windows/Linux tray and window icon, TUI rail and CLI banners live.
- **Terminal pixel art:** `cpc tui`, `cpc` and `cpc doctor` render the pixel Chupacabra directly in the terminal with truecolor, 16-color ANSI or monochrome half-blocks.
- **Pending-reboot system updates:** staged macOS updates, Windows updates with `RebootRequired`, and Linux `fwupd` firmware awaiting reboot are explicitly labeled **Restart pending** across GUI, TUI and CLI, excluded from selection, and protected against accidental re-installation.

## Chipacabra v0.21.0

Concurrent cleanup and uninstall without blocking unrelated updates.

### Highlights

- Read-only UI remains available during updates, uninstalls and cleanup: tabs, selection, filters and Inspector.
- Unrelated applications and leftovers can be removed while an update batch is running.
- Backend resource claims protect every queued update, overlapping paths, shared package managers and exclusive operations, with clear conflict errors.

### Important

- Operations touching the same application, the same filesystem path, the same package manager/cache or global system state still wait for the active operation to finish.
- Destructive actions are validated again by the backend, so stale UI state cannot bypass protection.

## Chipacabra v0.20.1

Patch release fixing update detection for macOS system updates, Ruby gems and Homebrew failures.

### Fixes

- macOS system updates now show the installed macOS or Safari version and accept `softwareupdate` labels with non-breaking spaces, so macOS updates can be installed from chipacabra.
- Ruby default gems are parsed correctly, so `bundler` is no longer reported as failed after already reaching the offered version.
- Failed Homebrew upgrades include stdout diagnostics, exposing conflicting files behind link errors.

## Chipacabra v0.20.0

System updates section, startup self-update and refreshed dependencies.

### Highlights

- **System section:** a separate top-level **System** tab in the TUI and desktop GUI lists operating-system updates: Windows Update (software updates and drivers), macOS `softwareupdate`, Linux distribution packages and firmware (`fwupd`), and Flatpak runtimes. System rows can be installed but cannot be skipped or uninstalled.
- **Self-update:** the TUI checks for `cpc` updates at startup and offers a self-update modal (`U` or Settings) with progress. The desktop app checks on start, shows an update banner with download progress, updates an installed `cpc` CLI from Settings, and supports self-update on Linux through the signed release manifest.
- **Linux self-update:** `cpc self-update` now supports Linux; the signed manifest includes Linux CLI and desktop assets.
- **Dependencies:** Rust dependencies in both workspaces and npm packages in the desktop GUI were updated to the latest versions.

### Important

- Some OS updates need a restart after installation; Chipacabra never restarts the machine automatically.
- Windows Update and `softwareupdate` installs can take several minutes without per-step progress.

## Chipacabra v0.19.1

Patch release with CI and test fixes; user-facing behavior is unchanged.

### Fixes

- Linux clippy and tests fixed in leftover code (`leftovers/assess.rs`, `leftovers/orphans.rs`).
- Windows self-update archive test now uses the expected binary name (`self_update/archive.rs`).
- macOS arm64 CI now runs on `macos-15`.
- Updated GUI development tooling to override the vulnerable `parse5` dependency.

### Important

- No user-facing behavior changed. This release is rebuilt from the green `main` after v0.19.0.

## Chipacabra v0.19.0

Signed self-update, publisher continuity, safer cleanup, update policy and advisory lookup.

### Highlights

- **Signed self-update:** `cpc self-update` checks a Minisign-signed release manifest, verifies the archive SHA-256 and `--version` smoke test, and replaces the CLI atomically. The desktop app can check and install updates through the signed Tauri updater endpoint in Settings.
- **Publisher continuity:** downloaded installers and bundles are checked against the publisher identity of the installed application and a local trust ledger (`trust.json`); a changed publisher or weaker cryptographic evidence is refused unless manually confirmed with `--allow-publisher-change` / `--allow-weaker-evidence`.
- **Safer cleanup:** failed quarantines and registry exports now keep the original item instead of deleting it; orphan folders with documents, databases or nested executables are marked `risky` and never bulk-selected; symlinks are ignored.
- **Update policy:** optional `[policy]` supports `auto_cooldown_days`, `auto_major_upgrades` and `security_advisories`; Sparkle appcast parsing handles critical updates, minimum auto-update versions, publication dates and phased rollouts.
- **OSV advisories:** when `security_advisories = true`, outdated ecosystem packages are compared on OSV.dev; `cpc show` reports fixes, remaining and newly introduced advisories, and automatic installs can bypass cooldown for a clean security fix.
- **Source learning:** `learn` reads `provider: github` hints from bundled `app-update.yml` metadata, validates the repository and requires a compatible release asset.
- **Faster checks:** independent GitHub rules and Sparkle feeds are fetched in parallel with deterministic result ordering.

### Important

- The desktop app remains ad-hoc signed on macOS and unsigned on Windows, so Gatekeeper and SmartScreen may still warn; update signatures are verified independently of OS code signing.
- OSV advisory lookup is opt-in and sends exact package names/versions to `osv.dev` when enabled.
- Existing profiles keep legacy behavior unless the new `[policy]` options are set.
- The CLI release manifest signing key is stored in GitHub Actions secrets; losing it prevents updating existing installations.


## Chipacabra v0.18.0

Linux support release.

### Highlights

- Linux host support: XDG desktop-entry scanner, Flatpak and Snap inventory, system
  packages from `apt`, `dnf`, `pacman` and `zypper` in a separate **System packages**
  category, language ecosystems and GitHub Releases with mandatory SHA-256 checksums.
- Linux providers install `.deb`/`.rpm` packages through the distribution manager and
  AppImages, archives, `.sh` installers and binaries into `~/.local`. Chipacabra never
  runs as root: privileged commands use `sudo` (after a terminal prompt) or `pkexec`.
- Linux leftovers, cache maintenance actions, `cpc doctor` checks, a systemd user timer
  for `cpc schedule`, the TUI **System** tab and the desktop GUI.
- GitHub Releases now publish Linux x64 CLI and GUI archives plus a `.deb`, and
  `scripts/install.sh` installs on Linux as well.

### Important

- Linux has no platform signature check for downloaded GitHub assets, so a matching
  SHA-256 is required; distribution packages rely on their repository signatures.
- The macOS app is ad-hoc signed only and the Windows installer is not code-signed or
  notarized, so Gatekeeper and SmartScreen may warn. Nothing is automatically updated by
  the installer.
