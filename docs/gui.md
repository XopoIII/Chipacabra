# Desktop GUI and uninstall

English · [Russian](ru/gui.md) · [Chinese](zh/gui.md)

The desktop window lives in `crates/chipacabra-gui`: a Tauri v2 host with a SolidJS 2
and Vite frontend in `ui/`. It is a separate workspace so the Tauri/WebView dependencies
do not enter the core crates.

## Installing

The Quick start command in the README installs the desktop app together with the `cpc`
CLI from GitHub Releases. On macOS, `Chipacabra.app` is copied to `/Applications`,
asking for administrator rights through the standard macOS dialog when the folder is not
writable; the installer then removes the quarantine flag, registers the bundle with
Launch Services and adds `~/.local/bin` to the zsh profile. A DMG with the usual
drag-to-Applications layout is also published for manual installation. On Windows, the
per-user NSIS installer creates both Start menu and desktop shortcuts, registers the app
in **Apps & features** and adds `cpc.exe` to the user `PATH`. On Linux, `install.sh`
installs `cpc` and `chipacabra-gui` into `~/.local/bin` and adds a desktop entry under
`~/.local/share/applications`; portable `.AppImage` (with embedded `gh-releases-zsync`
metadata and `.zsync` sidecar) and `.deb` packages are also published. After installing,
both scripts ask what to launch: the desktop app, `cpc tui`, or nothing; set
`CHIPACABRA_CLI_ONLY=1` to install only `cpc` without the desktop app, or
`CHIPACABRA_LAUNCH=gui|tui|none` to skip the prompt. The macOS app is ad-hoc signed and
the Windows installer and Linux archives are unsigned, so Gatekeeper and SmartScreen may
warn. Without an Apple Developer ID, the first launch of an app copied from a
browser-downloaded DMG needs **Open** from the context menu or **System Settings →
Privacy & Security → Open Anyway**.

## Building and running

Requirements: Rust toolchain, Node.js 22.12 or newer (CI uses Node 24) and the Tauri
platform prerequisites (WebView2 on Windows, Xcode command line tools on macOS, and
`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`,
`librsvg2-dev`, `patchelf`, `libxdo-dev` and `libssl-dev` on Linux).

```sh
cd crates/chipacabra-gui/ui
npm install
cd ..
./ui/node_modules/.bin/tauri dev        # development (macOS / Linux / Git Bash)
./ui/node_modules/.bin/tauri build      # bundle
```

On Windows cmd or PowerShell use `ui\node_modules\.bin\tauri.cmd dev`. The Tauri
configuration is `crates/chipacabra-gui/tauri.conf.json`; it runs `npm run dev` or
`npm run build` in `ui/` before starting. The bundle targets are `app` and `dmg`:
`tauri build --bundles app,dmg` produces `Chipacabra.app` in
`target/release/bundle/macos` and a DMG in `target/release/bundle/dmg`;
`tauri build --bundles nsis` on Windows produces the NSIS installer in
`target/release/bundle/nsis`; `tauri build --bundles deb,appimage` on Linux produces a
`.deb` in `target/release/bundle/deb` and an `.AppImage` in
`target/release/bundle/appimage`.

Frontend tests:

```sh
cd crates/chipacabra-gui/ui
npm test
npm run test:coverage
```

## The window

- One opaque desktop window (960×660 by default, minimum 600×520) with an Obsidian
  Minimal theme (`#0e0e13` dark / `#f4f4f8` light) and a System / Dark / Light selector
  in **Settings**. Transparency stays off on purpose so WebView2 keeps subpixel text
  antialiasing. On macOS the window uses a native overlay titlebar with a draggable
  strip.
- Three-pane layout: a left **Navigation rail** with live counters for **Updates**,
  **System**, **Apps**, **Startup**, **Cleanup** and **Activity** (plus WSL2 background scan status,
  **Undo cleanup**, **Doctor** and **Settings**), a central workspace with a unified
  toolbar (live filter, multi-select source filter grouped into Applications / Language
  ecosystems / System, flat/provider grouping and refresh) and bottom
  action bar, and a right **Inspector** panel that folds into a slide-over drawer below
  840 px. Grouping, collapsed groups and the source filter are remembered across restarts
  and shared between Updates, System and Apps; an active filter shows visible/total and
  ignored counts, an explicit empty state with **Clear filter**, and is never silently
  reset on refresh.
- **Startup** is a separate autostart inventory. The basic scan starts automatically
  after the main check finishes (the tab opens already populated; the counter shows a
  loading indicator until ready). Entity tabs (**All**, **Apps**, **Tasks & scripts**,
  **Services**, plus **Extensions** when present or **Advanced** is checked) split entries
  by kind with live counters, grouped sections on **All**, and localized color-coded source
  chips. The **Advanced** checkbox includes extension points and OS/vendor-managed entries,
  and the **Detailed scan** button re-runs the scan with administrator rights (for example
  macOS BTM login/background items). Selecting a row opens the Inspector with action
  buttons: **Stop/Start**, **Disable/Enable**, **Application** (jumps to the linked app in
  Apps) and **Delete**. Delete opens a modal with checkboxes: remove the entry, clean
  related leftovers (default on), and uninstall the linked application (default off).
  Service/driver deletion shows an extra warning; deleted items go to quarantine and can
  be undone. Disabled and stopped entries remain visible with their state.
- **System** is a separate top-level tab for operating-system updates: Windows Update
  and drivers, macOS `softwareupdate`, Linux distribution packages and firmware, and
  Flatpak runtimes. System rows can be installed from the tab (or in a batch) and
  inspected, but they cannot be skipped or uninstalled and ignore profile skip rules.
  Updates that are already installed/staged and only waiting for a system reboot are
  badged **Restart pending** with selection and re-install disabled.
- Keyboard shortcuts: `/` or `⌘K`/`Ctrl+K` focuses search, `1`–`6` switches sections
  (Updates, System, Apps, Startup, Cleanup, Activity), `⌘R`/`Ctrl+R` refreshes, and `Esc` closes
  open dialogs, popovers or the slide-over inspector.
- A self-update check runs automatically on start and again once every 24 hours while
  the app stays open (the background watcher wakes hourly and never scans installed
  applications). When a newer desktop release is available, the sidebar update button
  offers to download and install it with progress and restart the app; checks for an
  installed `cpc` CLI update run alongside it and are surfaced in Settings. Each newly
  discovered version shows a native notification once. When the window was closed to
  the tray, the watcher runs the same lightweight desktop and `cpc` check in Rust and
  sends the native notification without keeping a webview alive. Automatic check
  failures stay quiet; manual checks show errors.
- Clicking a row focuses it in the **Inspector** without toggling selection; checkboxes
  select host rows for batch installation, while each host row also exposes quick
  **Update** and **Skip** actions. Versions are rendered in monospace with tabular
  numbers, build metadata after `+` hidden in the row and shown in the Inspector, and
  major bumps highlighted. The **Skip** action opens a dialog offering a permanent skip or
  temporary skips for 7 or 30 days; temporary skips store a `skip_until` date and the
  version is offered again on that date. Restoring a skipped update clears its skip entry
  or overrides a major-only filter for that rule.
- The **Inspector** displays rich package details from `chipacabra-core`: publisher,
  provider and package ID (one-click copy), discovery source, bundle ID, install path
  with **Reveal in file manager**, raw versions when build metadata is present, an
  **Execution & verification** section showing the exact underlying delegated command
  (copyable, e.g. `winget upgrade --id ...` or `brew upgrade --cask ...`) or direct
  download mechanism plus the verification chain and elevation requirement, a copyable
  `cpc upgrade` CLI command, and inline release notes with **Open release page**.
  Both pending updates and **Up to date** apps can be uninstalled from the Inspector.
- **Apps** combines **Up to date**, **WSL2** and **No source** behind a segmented filter
  (`All` / `Up to date` / `WSL2` or **System** on Linux / `No source`); the toolbar provider
  filter also offers **WSL2** (or **System** on Linux) and **No source** alongside host
  providers. On Linux the **System** accordion lists distribution packages such as
  `linux · apt`. Host apps scroll in the main area
  while **WSL2** (with rows showing their distribution) and **No source** are collapsible
  accordions docked above the bottom action bar, so their headers stay visible and their
  rows match the width of host app rows. Unmanaged apps explain why no source covers them and offer
  **Find source**, opening a picker with package manager candidates, ranked GitHub
  repositories with heuristic match confidence, a manual URL/`owner/repo` preview with
  optional platform asset selection, and a preview of the installed/offered versions plus
  the execution and verification plan. **Add source** writes the rule via `learn` only
  after validation, without downloading or bundling an app catalog. When a rule already
  exists the dialog shows it with **Remove rule** to undo or replace the source; rule-backed
  update and **Up to date** Inspector entries also expose **Remove source rule**.
- **Cleanup** lists detected leftovers with detection reason, approximate size, risk
  tag and total cleanable space; on Windows this includes dead per-user file-association
  ProgIDs (exported to quarantine and restorable with undo); cleaning moves items to quarantine, and the quarantine
  is pruned automatically on start (7 days / 512 MB), with **Undo cleanup** in the
  navigation rail (`cpc undo`). Below the leftovers, **Source cleanup** clears provider
  caches, old package versions and logs, Cargo `target/` build directories, browser and
  editor caches, files older than 7 days in the user temporary directory and user logs;
  Windows adds browser profile caches, Zed/VS Code caches, crash dumps, the npm cache in
  `%LOCALAPPDATA%\npm-cache`, the GUI webview cache and system caches (Windows Update,
  Delivery Optimization and error reports with one administrator prompt); WSL2
  distributions offer APT/DNF/Pacman/Zypper caches and unused packages plus npm, nvm,
  pip, uv, pnpm, Cargo, gem, Go and goimports caches; on macOS simulator dyld caches and
  system diagnostic logs use one administrator prompt; on Linux APT/DNF/Pacman/Zypper
  caches and unused packages, unused Flatpak runtimes and the GUI cache under
  `~/.cache/chipacabra-gui` are offered.
- **Activity** is seeded on start from `history.json` (`cpc history`) and records
  installs, uninstalls, skipped versions and cleanups with selectable details and a
  **Reveal log** shortcut. Opening an offered update in the Inspector runs a preflight
  blocker check and shows blocking process names with **Close & retry**, which closes them
  and starts the update; when an install fails because a process is running, a banner
  names the blocker and offers the same action.
- Clicking **Doctor** in the rail opens **Environment diagnostics** with every
  `cpc doctor` check, status and **Check again**; provider check errors appear in an
  expandable warning banner.
- **Settings** groups **Appearance** (System / Dark / Light theme and pixel-art
  Chupacabra **Icon color**: Auto monochrome / Mint / Coral / Blue, updating the
  sidebar mark, macOS Dock and menu bar template, and Windows/Linux tray and window
  icon live, shared with the TUI and CLI), **Window and tray** (**Close to tray** and
  **Minimize to tray**, both off by default: closing the window exits the app and
  minimizing uses the taskbar; enabling either destroys the WebView2 window instead of
  keeping it hidden and releases its memory, recreating it with cached check results
  when restored), **Language** (System /
  English / Russian / Simplified Chinese / Spanish), **Ignored sources** (providers whose
  pending updates are excluded from **Select all** and bulk updates, shown under
  **Ignored sources** in Updates while staying visible in Apps), **GitHub** (OAuth Device Flow login,
  personal access token, signed-in login and API quota, sign out; tokens stay in the
  OS keychain), **Sync across machines** (enable or link a private GitHub Gist,
  **Sync now**, **Disconnect** and confirmed **Delete Gist**) and updates: the desktop
  app itself (signed Tauri updater on Windows, macOS and Linux `.AppImage`/`.deb`,
  signed release manifest for standalone Linux tarball installs)
  and an installed `cpc` CLI executable. Both show the current and available version,
  download progress and an install action. The interface follows
  the system locale by default, falls back to English for unsupported locales, and
  the override is stored locally; all GUI text and backend-authored messages update
  immediately. On Linux administrator prompts use `pkexec` (or `sudo` when launched from a
  terminal). On macOS a **Touch ID** card can enable `pam_tid.so` in
  `/etc/pam.d/sudo_local` so administrator prompts and App Store updates use the
  fingerprint instead of the password; without it the password prompt remains.
  Selected App Store updates share one administrator prompt, and failed updates stay in
  the list with a summary naming each error. When sync is enabled, the app
  pulls before checks and pushes after learned rules and skip changes; a failed pull
  shows a **Profile sync failed** notice without blocking updates.
- The app lives in the system tray / menu bar with a live update counter: the icon title
  shows the number on macOS/Linux panels, the tooltip on Windows, and the menu item reads
  **Check for updates (N)** everywhere. Left-clicking the icon opens and focuses the
  window; its menu has **Open Chipacabra**, **Check for updates** and **Quit Chipacabra**.
  With **Close to tray** disabled (the default), closing the window exits the app;
  with it enabled, closing or minimizing destroys the WebView2 window while the tray
  process stays alive (about 50 MB working set instead of several hundred MB with
  WebView2), and opening the window again recreates the webview and restores the cached
  update list. Use **Quit Chipacabra** in the tray menu to exit completely. The same menu
  items and counter behaviour are used on Windows, macOS and Linux.
- Long **Up to date** and **WSL2** application lists render in pages of 80 rows with
  **Show more** (the docked WSL2 list also loads the next page when scrolled to the
  bottom), so a distribution with thousands of packages does not keep the whole list in
  the DOM. On Windows, WebView2 uses hardware compositing by default; users who prefer
  lower commit memory over GPU acceleration can launch the app with
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-gpu` (software rendering uses more CPU
  when scrolling and is an unsupported WebView2 testing flag).
- Deep links: `chipacabra://check` opens **Updates** and runs a check; `chipacabra://update/<provider>/<package>` focuses a specific offered update (running a check first if it is not in the current results). Links open or focus the existing window through the single-instance plugin, are registered per user (Windows registry, macOS bundle URL types, Linux desktop handler; no administrator rights) and can be produced or opened from scripts with `cpc open`. See [Integrations and automation](integrations.md).
- The profile follows the same discovery order as the CLI: explicit path, an existing
  local `apps.toml`, then `$XDG_CONFIG_HOME/chipacabra/apps.toml` or
  `~/.config/chipacabra/apps.toml`; `apps.d/*.toml` drop-ins next to it are merged. A
  local `apps.toml` next to the running GUI executable (for example in the Windows
  installation directory) is ignored in favor of the XDG profile. On first run after
  upgrading on macOS or Windows, an existing legacy GUI `apps.toml` is copied into the
  XDG path automatically when no XDG profile exists yet.

## Update metadata and sorting

Update rows show provider and source detail, install date and last update date when
available; missing values are omitted from rows and shown as **Unknown** in the Inspector
instead of guessed. The section header **Sort** button cycles the deterministic order
through default, name, installed version, available version, provider, install date and
last updated; ties fall back to name, package and provider. The Inspector shows install
location, install date, last updated, provider/source and version evidence with copy
buttons, and release notes appear above the update action so changes can be reviewed
first.

## AUR updates (Arch Linux)

On Arch Linux the **System** section also lists outdated AUR packages next to repository
packages. Each row shows its source (`AUR · paru`, `AUR · yay` or `AUR · pikaur`) with
installed and available versions; VCS packages receive a **new commit** chip when the helper
reports a new revision even if the version string is unchanged. Local `makepkg` builds are
not listed as AUR rows; installed foreign packages are labelled AUR, local or unknown using
a cached AUR lookup.

Updating selected AUR packages opens a confirmation dialog that names the helper and warns
that AUR PKGBUILDs are unverified user build scripts. When several helpers are installed the
dialog lets you pick one for the whole operation and remembers the choice. Repository
updates selected together with AUR rows run first; if they fail, the AUR session is skipped.
The **Update all AUR** button in the System header is a separate explicit action that runs
the helper's all-AUR mode.

The update itself runs in an embedded terminal (PTY backed by `portable-pty` plus xterm.js)
as the regular user, so the helper's PKGBUILD review, `.install` script review, key import
and sudo prompts work normally. Chipacabra never disables review flags, never persists
terminal output, and only records the exit status and the post-session summary. The Cancel
button (or the normal Stop action) interrupts the helper and ends the session. AUR updates
are never eligible for unattended or scheduled runs.

## WSL section

WSL2 updates are not mixed into the host list. They appear below it as a separate,
collapsed-by-default section per distribution, with the manager name(s), a counter and
its own **Update N in <distro>** action. In **Apps**, installed WSL2 packages are
collapsed into a WSL2 accordion docked above the action bar and grouped by distribution;
rows show `WSL · <manager>` and the ecosystem variant target when present (for example
the nvm Node version). The main **Update** button and **Select all** only act on host
applications. WSL packages can be uninstalled from the expanded list through a preview
of the package-manager or ecosystem command; GitHub-installed WSL packages are managed
manually. See [WSL2 updates](wsl.md). WSL2 is Windows-only; on Linux the same accordion
is labeled **System** and lists distribution packages.

## Uninstall previews

Choosing uninstall opens a preview and an inline confirmation first. Inline
confirmations for leftovers and source cleanup show the cancel cross in a reserved slot
to the left of the confirm button, so the button keeps its position and size.

- **Windows** (`portable_plan`): shows the uninstaller command derived from
  `QuietUninstallString`, the MSI product code or the adapted `UninstallString`
  (`msiexec`, Inno Setup, NSIS, or an AppX command using `Get-AppxPackage ...
  Remove-AppxPackage`). Scoop (`scoop uninstall`), Chocolatey (`choco uninstall`,
  elevated) and MacPorts (`port uninstall`, administrator prompt) packages use their
  package manager directly. After the uninstaller succeeds, Chipacabra removes the original
  uninstall registry key if it remains, the install directory (only strictly inside
  Program Files / LocalAppData Programs or `/Applications` roots), matching top-level
  temp entries and matching `.lnk` shortcuts.
- **Windows drivers**: the preview shows `pnputil /delete-driver <oemNN.inf>
  /uninstall /force` when a third-party driver package is bound to the device. If the
  update is only an offer with no installed third-party package, the preview explains
  that confirming hides the offer in Windows Update. Both actions require one UAC
  prompt; removing a driver package can disable the device until Windows installs a
  driver again.
- **macOS**: previews discovered leftovers grouped by kind — caches, preferences,
  application support, containers, group containers, application scripts, saved state,
  HTTP storage, WebKit data, logs, launch agents/daemons, privileged helpers, temp
  files, installer receipts, privacy permissions and cask zap items. Risky shared items
  are unchecked by default and marked; items are removed selectively, with one
  administrator prompt when system folders are involved.
- **Linux**: the preview shows the owning distribution package (`dpkg-query -S`,
  `pacman -Qo` or `rpm -qf`) and removes it with the package manager, removes Flatpak
  applications with `flatpak uninstall` and Snap packages with `snap remove`, or
  quarantines user-local desktop entries and binaries under `~/.local`. Privileged
  commands use `sudo` or `pkexec`; Chipacabra never runs as root.
- **Windows elevation**: when an uninstall entry is machine-wide (HKLM), the uninstaller
  lives under `Program Files`, or the install directory does, Chipacabra runs the
  uninstaller and machine-wide cleanup through one elevated PowerShell helper and shows
  a single UAC prompt. An MSI product unknown to Windows Installer (`msiexec` exit code
  1605) falls back to removing the files and uninstall entry directly with a warning.
  When `InstallLocation` is missing, the install directory is derived from the
  uninstaller path.
- A failed uninstaller stops before cleanup. Its exit code and a short explanation are
  shown in the error. Paths outside safe install roots are reported in `kept_paths`,
  best-effort cleanup failures in `warnings`.
- Uninstall and leftover cleanup write an operation log; the footer tooltip shows its
  path.

## Leftovers section

Orphaned uninstall entries (whose recorded files are gone), broken `.lnk` shortcuts in
the Start menu and on the desktop, WSL residual config or orphaned packages, Linux residual config or orphaned packages
(`linux-config` / `linux-orphan`), orphaned
autostart entries (LaunchAgents/daemons, Windows Run values and scheduled tasks) and
review-only application data under `~/Library` or Windows `AppData` are listed in a
**Leftovers** section. Review-only data is also available separately as `cpc orphans`. They are excluded from the update list. Each row has a
trash action with inline confirmation; cleaning removes the stale registry key, leftover
directory inside a safe root, matching temp files and shortcuts, or purges/removes the
WSL package. A missing permission shows a warning and keeps the row so it can be retried.
Items marked `risky` (orphan folders containing user documents, databases, keys or
nested executables) are never selected in bulk and require explicit per-item
confirmation; if quarantine or registry export fails, the item stays in place and
a warning is shown instead of permanent deletion.
In the CLI the same items are printed by `cpc check` as `leftover` lines.
