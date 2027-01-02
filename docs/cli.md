# CLI and TUI

English · [Russian](ru/cli.md) · [Chinese](zh/cli.md)

The `cpc` binary comes from the `chipacabra-cli` crate. It is a thin frontend over
`chipacabra-app` (which builds on `chipacabra-core`): scanning, checking, installing,
cleanup, removal, diagnostics and settings work the same way in the CLI, TUI and GUI.

## Commands

```text
cpc [--profile <path>] <command>
```

`--profile` is global. Without it, an existing `apps.toml` in the current directory is
used (backward compatible); otherwise the default is
`$XDG_CONFIG_HOME/chipacabra/apps.toml` or `~/.config/chipacabra/apps.toml` on every
platform. A missing main file is treated as an empty profile, and `apps.d/*.toml`
drop-ins next to the profile are merged in deterministic order with conflict
diagnostics; see [Profile](profile.md#discovery-drop-ins-and-variables).

| Command | What it does |
| --- | --- |
| `cpc` | Prints help. |
| `cpc --version` | Prints the version. |
| `cpc scan [--json]` (alias `cpc apps`) | Lists installed applications. The table is tab-separated: name, version, source, detail. `--json` prints the full inventory JSON. `--unmanaged` keeps only apps no provider or profile rule can update. |
| `cpc check [--provider <p>]... [--only <id>]... [--exclude <id>]... [--json]` | Runs every configured provider and prints offered updates and cleanup leftovers. Filters narrow reported updates and the exit status; `--json` prints the filtered snapshot in the versioned envelope. Saves `last-check.json`. Exits 10 when matching updates are available, 1 when a provider failed, 0 otherwise. |
| `cpc show <package> [--json]` | Prints release details, execution/verification plan, preflight blocking processes, version evidence and notes for one offered update: versions, release date, link, underlying command or download mechanism, verification checks and notes. Text output also includes the provider source, install date and last update date (`unknown` when not recorded); `--json` prints the update with `plan`, `blockers`, `versionEvidence`, `source`, `installDate` and `lastUpdated` as JSON. |
| `cpc skip <package> [--until <YYYY-MM-DD or Nd or Nw>] [--days <n>]` | Adds the offered version to the rule's permanent `skip` list, or to `skip_until` until the given date/duration (the version is offered again on the end date); pushes the profile when Gist sync is enabled. `--until` accepts an absolute `YYYY-MM-DD` date or relative days/weeks (`7d`, `2w`); `--days N` is shorthand for `Nd`. |
| `cpc unskip <package>` | Clears skipped versions for rules whose `id` matches the package and pushes the profile when Gist sync is enabled. |
| `cpc upgrade --id <package> [filters] [--dry-run] [--json]` | Runs `check`, then installs the update whose package id matches (or prints its exact execution and verification plan with `--dry-run`). |
| `cpc upgrade --all [filters] [--yes] [--keep-going\|--stop-on-error] [--dry-run] [--json]` | Runs `check`, then installs every matching offered update one by one (or previews the plan with `--dry-run`). Prints a batch summary; providers ignored in local settings are excluded unless named explicitly with `--provider` or `--id`; see the options below. |
| `cpc upgrade --auto [filters] [--yes] [--keep-going\|--stop-on-error] [--dry-run] [--json]` | Installs only matching updates allowed by a rule with `auto = true` (or previews the plan with `--dry-run`). Updates from ignored providers are skipped. |
| `cpc upgrade --aur-all [--aur-helper <helper>] [--dry-run] [--json]` | Explicit Arch Linux AUR action: runs one interactive helper session (`helper -Sua`) for every outdated AUR package. Requires an interactive terminal; non-TTY runs refuse it with `interactive-required`. `--dry-run` previews the single batched helper command. |
| `cpc self-update [--check] [--yes] [--json]` | Checks the signed release manifest for a newer `cpc` (Windows, macOS and Linux), downloads the CLI archive, verifies its SHA-256 and Minisign signature and atomically replaces the running binary. `--check` only reports availability and exits 10 when an update exists; non-interactive installs require `--yes`; development builds are refused. |
| `cpc auto [--mode notify\|auto] [--dry-run] [--silent] [--log <path>] [--include-list <path>] [--exclude-list <path>]` | Unattended scheduled entry point: saves the snapshot, then notifies about available updates (`notify`, default) or installs allowlisted ones and notifies the result (`auto`). Supports plain-text wildcard allow/block lists next to the profile, per-rule execution contexts, `--dry-run` preview of effective rules and context, and silent deployment mode with a stable audit log path. Exits `10` in `notify` mode when updates exist and `1` on errors; see [Deployment and unattended runs](deployment.md). |
| `cpc auth login [--token-stdin]` / `status` / `logout` | Signs in with GitHub Device Flow or a personal access token from stdin, shows the account and API quota, or removes the stored token. |
| `cpc doctor [--fix] [--json]` | Checks the resolved profile path and loaded/ignored/conflicting profile files, effective network endpoints and proxy settings, provider tools, GitHub account, file associations (Windows), cache, last snapshot and scheduler. `--fix` applies safe automatic fixes (cache directory, default notification schedule, follow-up check, macOS `mas`). Exits 1 when a check fails. |
| `cpc startup [--advanced] [--detailed] [--json]` / `cpc startup stop\|start\|disable\|enable\|delete <id> [--clean-related] [--json]` | Autostart inventory and reversible actions: registry `Run`/`RunOnce`, Startup folders, scheduled tasks, services/drivers, Winlogon, Active Setup, AppInit, IFEO, WMI subscriptions and shell extensions on Windows; launchd agents/daemons, system extensions, cron and (with `--detailed`, which may ask for administrator rights) BTM login/background items on macOS; systemd units, XDG autostart and (with `--detailed`) cron/`rc.local` on Linux. `--advanced` includes advanced extension points and OS/vendor-managed entries; `--json` prints the versioned envelope. Subcommands stop/start the live entry, disable/enable it with the native OS switch, and delete it with a quarantine backup (`--clean-related` also quarantines related leftovers; service deletion carries a warning). |
| `cpc leftovers [--json]` | Scans and prints cleanup leftovers without provider checks: name, kind, risk, size, reason and id. `--json` prints the full JSON array. On Windows this includes dead per-user file-association ProgIDs whose executable is missing. |
| `cpc associations [--json]` | Read-only Windows report of per-user file associations and dead handler ProgIDs. Never changes default handlers or `UserChoice`; dead entries are cleaned only through `cpc clean` with quarantine and undo. `--json` prints the report. |
| `cpc clean [--id <id>]... [--all] [--include-review] [--dry-run] [--yes] [--json]` (alias `cleanup`) | Shows a leftover cleanup plan and moves selected items to quarantine after confirmation. Without a selection it prints the plan; `--all` selects safe items, `--include-review` adds review-risk items; explicit `--id` may select any item, including risky ones, after confirmation. Risky items (orphan folders containing documents, databases, keys or executables) are never selected by `--all`. A failed quarantine keeps the item in place. Non-interactive terminals require `--yes`. |
| `cpc maintenance [--provider <p>]... [--only <id>]... [--exclude <id>]... [--dry-run] [--yes] [--json]` | Previews and runs source cache cleanup actions (`brew.cleanup`, `npm.cache`, `storage.*`, `chipacabra.logs`, `linux.*`, `flatpak.unused`, WSL caches and others). `--id <id>` remains an alias for `--only`. Without `--provider` all known providers are previewed. |
| `cpc completions <bash\|zsh\|fish\|powershell>` | Prints the shell completion script to standard output (for example `cpc completions bash > ~/.local/share/bash-completion/completions/cpc`). |
| `cpc man` | Prints the roff manual page to standard output (for example `cpc man > cpc.1`). |
| `cpc uninstall <name\|package\|key> [--leftover <id>]... [--dry-run] [--yes] [--json]` | Checks installed software, resolves one application, shows the uninstall plan and removes it after confirmation. macOS leftovers can be selected with `--leftover`; by default the plan defaults are used. On Linux the owning distribution package, Flatpak or Snap removes the application, and user-local desktop entries under `~/.local` are quarantined. |
| `cpc quarantine [--json]` | Lists quarantined cleanup operations (id, creation time, label and item count). |
| `cpc orphans [--json]` | Lists only review-only orphaned application data under `~/Library` or Windows `AppData` with evidence and size; `--json` prints the JSON array. |
| `cpc storage [--path <dir>] [--limit N] [--files <MB>] [--json]` | Shows the largest directories under the chosen path (home by default) and, with `--files`, the largest files above the given size in MB; `--json` prints the same data as JSON. |
| `cpc export [--format json\|brewfile\|winget] [--output <path>]` | Exports installed software and profile rules deterministically for backup or migration. `json` writes the `chipacabra.export.v1` document (rules, policy and portable installed identifiers, excluding `[network]` and local paths); `brewfile` writes a `brew bundle` compatible Brewfile; `winget` writes a schema 2.0 package list from `winget list` and `winget` rules. Standard output unless `--output` is given. |
| `cpc import --format json\|brewfile\|winget <file\|-> [--dry-run] [--yes] [--json]` | Parses an export, previews additions, unchanged rules, conflicts (local definitions are kept) and skipped entries, then writes additions and missing policy fields to the main profile after confirmation (`--yes` in a non-interactive terminal). `--dry-run` only shows the preview; `--json` prints the versioned envelope with `applied` and `plan`. |
| `cpc undo [op-id]` | Restores the newest (or named) quarantined cleanup operation: puts files back and imports registry exports. |
| `cpc history [--json]` | Prints recorded install/uninstall/cleanup history (newest last). |
| `cpc schedule enable --at HH:MM [--mode notify\|auto]` | Installs a per-user daily scheduled run (macOS LaunchAgent, Windows Task Scheduler or Linux systemd user timer). |
| `cpc schedule disable` / `cpc schedule status` | Removes the schedule / shows whether it is installed. |
| `cpc tui` | Opens the interactive terminal UI with Updates, System, Apps, Cleanup, Maintenance, Activity and Doctor sections. |
| `cpc sync [--remote <path>] [--gist] [--id <gist-id-or-url>] | Three-way merges the local profile with a synced folder or a private GitHub Gist (configured in settings when no flag is given). |
| `cpc learn <name> [owner/repo]` | Adds or updates a GitHub rule in the profile. Without a repository, searches GitHub and picks a confident match. |
| `cpc unlearn <name> [--provider github\|winget\|msstore]` | Removes a learned host rule from the main profile (default provider `github`). |
| `cpc open --check \| --package <id> --provider <p> [--print] [--json]` | Opens a `chipacabra://` deep link in the desktop app: `--check` opens the updates view and runs a check, `--package` focuses one offered update. `--print` prints the canonical URL without launching the GUI; `--json` prints the versioned envelope with `url`, `action` and (for updates) `provider`/`package`. |

### Options

- `cpc learn` first checks the installed application's bundled `app-update.yml` when it
declares `provider: github` with `owner`/`repo`; the repository is still validated against
the GitHub API and must have a release asset for this platform before a rule is saved.
`cpc learn` also accepts `--asset <substring>` (asset name filter) and
  `--silent-args <args>` (arguments for a silent install). An explicit `--asset`
  is stored in `assets` under the current `os-arch` key, leaving other platforms
  untouched.
- `cpc check`, `cpc upgrade` and `cpc maintenance` accept repeatable `--provider <p>`,
  `--only <id>` and `--exclude <id>`. `--provider` restricts the source; for WSL updates
  use `wsl`, `wsl:<distro>` or `<provider>:<distro>`. `--only` keeps updates/actions
  whose package id, action id or provider id matches, `--exclude` removes matches.
  Include filters intersect and `--exclude` always wins. On `cpc check`, filters apply
  to reported updates and the exit status; provider errors are still reported.
- `cpc upgrade` requires one of `--id`, `--all`, `--auto` or `--aur-all`; flags can be
  combined and shared filters narrow the selection.
- AUR updates on Arch Linux are interactive-only. Selected AUR rows from `--all` or `--id`
  are batched into one helper invocation (`paru -S ...`, `yay -S ...` or `pikaur -S ...`)
  using one helper for the whole operation: `--aur-helper <helper>` overrides the saved
  preference, and several installed helpers without a choice produce a clear error.
  Repository updates selected together with AUR rows run first; if they fail, the AUR
  session is not started. Broad `--all`/`--auto` runs without a TTY (or with `--json`) skip
  AUR rows with a warning and, in JSON, a `results` entry with
  `reason: "interactive-required"`, while explicit AUR requests fail with
  `interactive-required`.
  AUR updates are never eligible for `cpc auto` or scheduled runs. `--dry-run` shows one
  grouped session command and states that PKGBUILD review happens inside the helper's
  interactive terminal and is not verified by Chipacabra.
  `--dry-run` prints the exact delegated command (or direct-download mechanism),
  elevation requirement and verification chain for every selected update without
  installing anything; add `--json` for machine-readable output.
  `--yes` (`-y`) answers confirmation prompts, including closing blocking processes.
  Upgrades keep going after a failed item by default (`--keep-going`); `--stop-on-error`
  ends the batch after the first failure. After a batch, `cpc upgrade` prints
  `summary: <n> succeeded, <n> failed, <n> skipped` and the operation log path.
  `--allow-publisher-change` and `--allow-weaker-evidence` confirm manual installs whose
  publisher identity or cryptographic evidence is weaker than the previous verified
  release; automatic runs never accept either change.
  `--close-blockers` closes processes belonging to the application when an install
  fails and retries once; on an interactive terminal it asks first. Before each item
  `cpc upgrade` also detects processes blocking its files and offers to close them once
  (the prompt is skipped when `--close-blockers` or `--yes` is set); declined blockers
  stay running and produce a recovery hint. Failed items in text and JSON output include
  the blocking process names and hint. Unattended `cpc auto` never closes blockers
  automatically. The GUI Inspector and TUI Inspector also run preflight blocker checks
  before installation, show blocking process names with a recovery hint and offer
  close-and-retry (the TUI uses `c` after a blocked attempt).
- Permission and elevation failures carry a platform recovery hint: on macOS grant App
  Management or Full Disk Access in System Settings; on Windows accept UAC or run from an
  elevated terminal; on Linux authorise with `sudo` in a terminal or install polkit.
  Privileged Linux CLI batches (`upgrade`, `maintenance`, `uninstall`) ask for `sudo -v`
  once before the first privileged step. Interactive `cpc upgrade` on Windows also routes
  machine-wide updates through one elevated helper process with a single UAC prompt,
  while user-scope updates stay direct; `cpc auto` and other commands still need an
  elevated terminal for machine-wide work or the desktop app.
- In the TUI Updates and System tables, `S` cycles the sort order through default, name,
  installed version, available version, provider, install date and last updated; date
  columns show `-` when unknown and the Inspector shows provenance rows below the
  versions.
- Every `--json` command prints one versioned envelope:
  `{"schema": "chipacabra.cli.v1", "command": "<command>", "data": ...}`. The `data`
  payload keeps the command-specific shape: for example the check snapshot, the dry-run
  plan array, `show` with `plan`, `blockers` and `versionEvidence`, or the upgrade batch
  summary with `selected`, `total`, `succeeded`, `failed`, `skipped`, `cancelled`,
  `logPath` and per-item `results` (including `blockers`).
- `cpc open` adds the `open` payload (`url`, `action`, and for updates `provider` and `package`). Deep-link formats, OS registration details and ready-to-use Raycast/Alfred/Shortcuts recipes are documented in [Integrations and automation](integrations.md).
- Version provenance is recorded in snapshots as `app.version_source` (`bundle`,
  `bundle-build`, `registry`, `executable-metadata`, `manager-json`, `winget-list`,
  `package-manifest`, `system-manager`), and `cpc show` reports installed and offered evidence separately
  (for example installed `bundle`, offered `appcast`). macOS App Store updates verify the
  installed bundle version after installation; installed versions are never taken from an
  installer. One physical application is deduplicated across providers by deterministic
  provider priority, documented in [Providers and verification](providers.md#merging-results).
- Exit codes: `cpc check` uses `0` (no matching updates), `10` (matching updates
  available) and `1` (at least one provider failed, details on standard error).
  `cpc self-update --check` exits `10` when an update exists. `cpc auto` exits `10` in
  `notify` mode when updates exist, `0` when all selected auto updates succeed, and `1`
  on configuration, provider or install failures. `cpc doctor` and mutating commands
  exit `1` when a check or operation fails.
- `cpc completions bash|zsh|fish|powershell` and `cpc man` write to standard output and
  treat a closed pipe as success.
- `cpc schedule enable` resolves the profile and executable to absolute paths and
  invokes `<cpc> --profile <path> auto --mode <mode>` daily at the given local time.
  The job runs as the current user; no administrator rights are needed. `cpc auto`
  uses the same `GITHUB_TOKEN`/`GH_TOKEN` environment as normal checks, so set the
  token in the environment the scheduler inherits (or omit it, which still works). On
  Linux the schedule is a systemd user timer (`chipacabra.timer`) and requires a working
  `systemctl --user` session.
- On Linux, privileged package-manager operations run through `sudo` (after one
  interactive `sudo -v` prompt in a terminal) or `pkexec`; Chipacabra itself never runs
  as root, and a non-interactive run needs cached sudo credentials or polkit.
- `cpc history` prints tab-separated lines: unix timestamp, action (`install`,
  `uninstall`, `cleanup`), `ok`/`failed`, name, detail. History is kept in
  `<cache>/chipacabra/history.json` (last 200 entries).
- `cpc clean`, `cpc maintenance` and `cpc uninstall` print data on standard output and
  progress/warnings on standard error. `--dry-run` prints the plan only; without a TTY
  they require `--yes` before making changes. All three support `--json`.

## Export and import

`cpc export` and `cpc import` are for migration and backup; `cpc sync` and Gist stay
the primary profile transport. Exports have deterministic ordering and contain no
timestamps.

```sh
cpc export --format json --output chipacabra-backup.json
cpc export --format brewfile > Brewfile
cpc export --format winget --output packages.json
cpc import --format json chipacabra-backup.json --dry-run
cpc import --format json chipacabra-backup.json --yes
cpc import --format winget packages.json --yes --json
```

- `json` (`chipacabra.export.v1`) contains profile rules and `[policy]`, plus a portable
  installed-software summary with display name, version, source and identifiers (cask,
  formula, bundle id, App Store id, winget id and similar). Machine-local `[network]`
  settings, install paths and other local paths are omitted. Import restores missing
  rules and unfilled policy fields; a differing local rule or policy value is kept and
  reported as a conflict.
- `brewfile` emits `tap`, `brew`, `cask` and `mas` lines from installed Homebrew/App Store
  metadata and rules with provider `brew` or `appstore`. Import maps `brew` and `cask`
  lines to `brew` rules with `source = "formula"` or `source = "cask"`, `mas` lines to
  `appstore` rules, and reports `tap` lines as notes because taps are managed by Homebrew
  itself.
- `winget` writes a `winget export`/`winget import` compatible schema 2.0 package list
  from `winget list` entries and `winget` profile rules. Import maps `winget` and
  `msstore` sources to rules, uses installed display names when they can be matched and
  falls back to the winget display name or package id; invalid ids and unknown sources
  are skipped and reported.
- Import validates every rule (non-empty name and id, known provider), deduplicates
  identical entries and never silently applies a rule: it shows a preview and requires
  confirmation (`--yes` in a non-interactive terminal). Only the main `apps.toml` is
  written; `apps.d/*.toml` drop-ins are not modified. Run `cpc sync` to publish the
  imported profile if sync is enabled.

## Output of `check`

One line per update, tab-separated:

```text
7-Zip	24.09 -> 26.02	7zip.7zip	[winget]
ripgrep	14.1.0 -> 14.1.1	BurntSushi/ripgrep	[github]
curl	8.5.0-1 -> 8.5.0-2	curl	[wsl:Ubuntu]
```

- The provider column is `[provider]`, or `[wsl:<distro>]` for packages inside a WSL2
  distribution. Host Linux packages use `[linux]`, `[flatpak]` or `[snap]`.
- Leftovers found during the same scan are printed as
  `leftover<TAB>name<TAB>kind<TAB>detail`, where `kind` is `app` (an orphaned uninstall
  entry), `shortcut` (a broken `.lnk`), `wsl-config` (apt residual configuration),
  `wsl-orphan` (an orphaned WSL dependency), `linux-config` (a removed Linux package with residual configuration), `linux-orphan` (an orphaned Linux dependency), `autostart` (LaunchAgent/daemon, Windows
  Run value or scheduled task pointing at a missing program) or `orphan-data`
  (review-only orphaned application data under `~/Library` or Windows `AppData`).
- Provider errors go to standard error as `error: ...`; a failed rule does not hide the
  updates other rules found. If any provider failed, `check` exits non-zero.
- When nothing is available, `check` prints `everything is up to date`.

`upgrade` prints `upgrading <name> (<package>)`, then `done: <package>` or
`failed: <name> (<package>): <error>` per item, followed by
`summary: <n> succeeded, <n> failed, <n> skipped` and `log: <path>` when a log file was
created. With `--json` it prints only the versioned batch summary envelope.

## TUI

`cpc tui` runs checks and mutating operations on worker threads through
`chipacabra-app` and reports progress over a shared channel. It hydrates immediately from
the local cache while host apps, OS system updates, WSL2 (Windows) and Startup scan
independently in the background. You can switch sections and inspect items freely during
background checks or installs (shown in a compact non-blocking progress strip). On wide
terminals it uses an adaptive 3-zone layout matching the desktop GUI: left Navigation Rail
with live counts, central Workspace with Toolbar and Action Bar, and a live right
Inspector panel (collapsible with `I`, with automatic preflight blocker detection, OSV
security advisories, profile rule indicators and execution plans). Narrow terminals
(`80x24`+) automatically switch to compact top tabs and hide secondary date/scope columns
so every control stays readable. Mouse clicks and scroll wheel are enabled by default and
can be toggled in Settings. Mouse clicks cover the rail, tabs, rows, checkboxes, sort/filter
badges, banners, and every modal row and footer button; the wheel scrolls lists, the
Inspector and open modals. Clicking outside a non-destructive modal closes it.

Primary sections: `Updates`, `System`, `Apps`, `Startup`, `Cleanup` (Leftovers + Source
cleanup), `Activity`. The `Startup` tab scans lazily when first opened; `v` toggles
advanced/system entries and `D` runs the detailed scan (may ask for administrator
rights). `System` lists operating-system updates (Windows Update and drivers, macOS
`softwareupdate`, Linux distribution packages and firmware, Flatpak runtimes); system
rows can be installed but never skipped or uninstalled, and updates already staged for
a reboot are marked `restart pending` and cannot be selected or re-installed. Switch
with `1`–`6` or `Tab` / `Shift+Tab`, and open `Doctor` (`d`), `Settings` (`s`),
`Quarantine / Undo` (`z`), `Session log` (`L`) or `Help` (`?`) from anywhere.

| Key | Action |
| --- | --- |
| `1`–`6`, `Tab`, `Shift+Tab` | Switch primary sections (available even while background checks/operations run). |
| `[`/`]` or `Left`/`Right` | Switch sub-tabs in Apps (`All`/`Up to date`/`WSL2` or `System` on Linux/`No source`), Startup (`All`/`Apps`/`Tasks & scripts`/`Services`/`Extensions`) and Cleanup (`Leftovers`/`Source cleanup`). |
| `Up`/`Down` or `k`/`j` | Move the cursor. |
| `J`/`K` | Scroll the right Inspector panel. |
| `PageUp`/`PageDown`, `Home`/`G` | Jump by 10 rows or to the first/last row (works in tables and modals). |
| `Space` / `a` | Toggle selection of the current row / all visible selectable rows (non-risky in Cleanup; ignored sources are excluded). |
| `/` or `Ctrl+K` | Start editing the live search filter (`Enter` applies, `Ctrl+U` clears, `Ctrl+W` deletes word, `Esc` clears). |
| `p` / `g` / `S` | Open multi-select categorized Provider Filter modal (`p`, shared across Updates/System/Apps) / toggle Flat vs By-provider grouping (`g`) / cycle sort order (`S`). |
| `u` | Updates / System: install selected (or highlighted update / WSL distro). Cleanup: clean leftovers / run maintenance. Never uninstalls. |
| `i` | Updates: open Timed Skip modal (7 days / 30 days / Permanent) or restore a skipped update (not available for System updates). |
| `x` / `X` | Uninstall selected or highlighted application(s) (including uninstallable unmanaged apps) via Uninstall Preview (`x`) / remove a learned profile source rule (`X`). |
| `n` / `Enter` | Details / release notes / toggle group header / Find Source for unmanaged apps / inspect individual maintenance cache paths in Source cleanup. |
| `o` / `e` / `y` | Open release URL in browser / reveal install or log path / copy CLI upgrade command (OSC 52). |
| `r` / `R` | Refresh current section / retry failed updates. |
| `d` / `s` / `z` | Open Doctor diagnostics (`f` fixes), Settings (Check for updates, Theme, Icon color, Language, Mouse, Ignored sources, Touch ID on macOS, GitHub, Gist Sync with rule-by-rule conflict resolution, Scheduler with custom `HH:MM` time), or Quarantine/Undo picker. |
| `U` | Open the cpc self-update modal (an automatic startup check shows a banner and a rail action when a newer release exists). |
| `I` / `L` / `?` | Toggle right Inspector / toggle session log / open shortcuts help. |
| `Esc` / `c` | Clear filters, close modal, cancel running check or operation, or close blocking processes and retry. |
| `q` / `Ctrl-C` | Quit; waits for a running mutating operation to finish. |

Settings (`s`) lets you switch between `Terminal (ANSI)` (default), `One Dark` and
`One Light` themes, pick the pixel-art Chupacabra **Icon color** (`Auto` adaptive
monochrome, `Mint`, `Coral`, `Blue` — rendered with Unicode half-blocks in the
Navigation Rail and in `cpc` / `cpc doctor` banners and shared with the desktop GUI),
pick the interface language (`System`, `English`, `Russian`, `Simplified Chinese`, `Spanish`),
toggle mouse support, choose **Ignored sources** (providers excluded from bulk updates),
sign in to GitHub (OAuth Device Flow or PAT), manage
GitHub Gist profile sync, enable or disable the daily scheduler, and check for `cpc`
updates. Grouping, provider filter, collapsed provider groups and ignored sources are
stored in local `gui-settings.json`. Updates from ignored providers stay in the
inventory and check results, appear under a collapsible **Ignored sources** group in
Updates/System, can still be updated explicitly, and are excluded from select-all,
`cpc upgrade --all` and `cpc auto`. The self-update modal (`U`, or **Check for updates** in Settings) verifies the
signed release manifest, downloads the archive with progress and installs the new `cpc`
binary; the new version is used after restarting `cpc`. The TUI also checks for updates
once at startup and shows a non-blocking banner when one is available.

Every mutating operation writes an operation log to
`<cache>/chipacabra/logs/operations-<timestamp>-<pid>.log` with elapsed-seconds
prefixes; the path is printed in the TUI on exit.

## Local state and background runs

- `<cache>/chipacabra/last-check.json` — the snapshot of the latest check (updates,
  leftovers, error strings, unmanaged apps). Written by `check`, `upgrade`, `auto`, the
  TUI and the GUI.
- `<cache>/chipacabra/trust.json` — bounded publisher/evidence baseline for
  direct-download updates (signer identity, evidence flags, verified version).
- `<cache>/chipacabra/history.json` — bounded operation history, read by `cpc history`
  and loaded into the GUI activity list on start.
- `<cache>/chipacabra/logs/` — per-run operation logs.
- `<cache>/chipacabra/quarantine/<op-id>/` — files removed by cleanups/uninstalls and
  `.reg` exports of deleted registry values, with `manifest.json`. Items older than 7
  days or beyond 512 MB are pruned automatically. `cpc undo` restores the latest
  operation (or one by id); `cpc leftovers` shows why each item was detected, its
  approximate size and risk (`safe`, `review`, `risky`).
- Scheduled runs: `cpc schedule enable --at 03:30 --mode notify` (default) only checks
  and sends a native notification when updates exist. `--mode auto` additionally
  installs updates allowed by a profile rule with `auto = true` or the
  `included_apps.txt` allow list (blocked by `excluded_apps.txt`), verifying
  signatures/SHA as usual; failed items are recorded in history and the log, and the
  rest continue. On Linux the job is a systemd user timer and notifications use
  `notify-send` when available.
- Unattended lists, per-rule `context = "user"|"elevated"|"system"`, silent exit codes,
  logs and Task Scheduler/Intune templates are documented in
  [Deployment and unattended runs](deployment.md).

## GitHub authentication

`cpc auth login` starts GitHub Device Flow with the built-in Chipacabra OAuth App
(`CHIPACABRA_GITHUB_CLIENT_ID` can override the public client id for development),
prints the one-time code, opens the browser and waits for approval. `printf %s "$TOKEN" | cpc auth login
--token-stdin` validates a classic or fine-grained personal access token instead.
Tokens are stored in the macOS Keychain or Windows Credential Manager; on other
systems, including Linux, they are written to `<cache>/chipacabra/github-token` with
mode `0600`. `GITHUB_TOKEN` and `GH_TOKEN` still
work as environment fallbacks. The token is used for search, releases and later
Gist sync, and is never written to `apps.toml`, logs or diagnostics.
`cpc auth status` shows the login, token source, remaining API quota and reset
time; `cpc auth logout` removes the stored token. See [development](development.md#github-oauth-app)
for registering an OAuth App for Device Flow.

## `learn`

`cpc learn "Krita"` searches GitHub (`in:name,description`, most stars first). For
CamelCase names such as `AmneziaVPN` it also tries split-word and name-only queries, and
scores candidates by normalized name, CamelCase tokens, repository owner against the
publisher, executable metadata and description. It picks an automatic match only when the
score is at least 55 and leads the runner-up by at least 20. Otherwise it prints up to
five candidates with stars, language, description and last push date, and asks for a
GitHub URL or `owner/repo`.

`cpc learn "Krita" KDE/krita --asset=-setup.exe` and
`cpc learn "AmneziaVPN" https://github.com/amnezia-vpn/amnezia-client/` write the rule.
`--asset` is saved per current platform in the `assets` map.
directly; trailing slashes, `.git`, release URLs and `github.com/...` links are accepted.
Learning an existing rule merges into it: an omitted `--asset` or `--silent-args` keeps
the old value, while `pin` and `sha256` are always preserved. The profile is saved to the
main profile path (explicit `--profile`, local `./apps.toml`, or the XDG default; drop-in
files are not rewritten).

`cpc unlearn "<name>"` removes the learned host rule (`--provider winget` or `msstore` for
package-manager rules). Unless another provider or rule still covers the application, the
next check lists it as **No source** again. The desktop GUI shows match confidence, a
repository/asset preview and the verification plan before **Add source**, and offers
**Remove rule** in the source dialog and Inspector to undo a learned source.

## Cache and logs

- Windows: `%LOCALAPPDATA%\chipacabra-cache\`
- macOS: `~/Library/Caches/chipacabra/`
- Linux: `$XDG_CACHE_HOME/chipacabra/` or `~/.cache/chipacabra/`

Inside it: `logs/` for operation logs, `github/` for ETag-cached GitHub API responses,
`appstore/` for iTunes lookup responses, `sparkle/` for cached appcasts and
`profile-sync/` for the last merged profile snapshots. A cache miss or a failed write
only costs a request.

## Examples

```sh
cpc scan --json | jq '.[] | select(.name | test("krita"; "i"))'
cpc check
cpc upgrade --id KDE/krita
cpc --profile ~/dotfiles/apps.toml tui
```
