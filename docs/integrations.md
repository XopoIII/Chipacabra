# Integrations and automation

English · [Russian](ru/integrations.md) · [Chinese](zh/integrations.md)

Chipacabra exposes a stable CLI JSON contract, `chipacabra://` deep links and a small
`cpc open` helper so launchers such as Raycast, Alfred, Shortcuts or Task Scheduler can
query updates and open a specific row in the desktop app without screen scraping.

## Machine-readable JSON

Every `--json` command writes one envelope to standard output:

```json
{
  "schema": "chipacabra.cli.v1",
  "command": "check",
  "data": {}
}
```

- `schema` is the versioned contract (`chipacabra.cli.v1`); additive fields keep this
  version, breaking changes require a new version.
- `command` is the subcommand name (`scan`, `check`, `show`, `upgrade`, `open`,
  `self-update`, `doctor`, `leftovers`, `clean`, `maintenance`, `uninstall`, `orphans`,
  `quarantine`, `history`, `storage`, `import`).
- `data` is the command payload with deterministic ordering. `check` includes the
  snapshot with `updates`, `skipped`, `leftovers`, `errors`, `unmanaged`, `security`,
  `warnings` and `checked_at`; each update has `provider`, `package`, `available`,
  `app.name`, `app.version`, `source` and `origin`.
- Errors go to standard error; exit codes stay stable: `0` success, `10` updates
  available (`check`, `self-update --check`, `auto --mode notify`) or confirmation needed,
  `1` provider/operation failure.

Examples:

```sh
# List offered updates as tab-separated rows.
cpc check --json | jq -r '.data.updates[] | [.app.name, .app.version // "?", .available, .provider, .package] | @tsv'
```

```powershell
# Same in PowerShell on Windows.
$check = cpc check --json | ConvertFrom-Json
$check.data.updates | Select-Object @{n='Name';e={$_.app.name}}, provider, package, available
```

## Deep links

The desktop app registers the `chipacabra` URL scheme:

| URL | Action |
| --- | --- |
| `chipacabra://check` | Show the window, switch to **Updates** and run a fresh check. |
| `chipacabra://update/<provider>/<package>` | Show the window and focus the matching update (including skipped ones). If the update is not in the last results yet, the app runs a check and focuses it when it appears. |

- `<provider>` is the provider id from JSON (`winget`, `msstore`, `brew`, `github`,
  `npm`, `cargo`, `linux`, `flatpak`, `snap`, ...); it is normalized to lower case.
- `<package>` is the package id or repository from JSON. Slashes are kept (`github`
  repositories such as `owner/repo` work directly); spaces, `%`, `#`, `?` and other
  reserved characters are percent-encoded (`crate%2Btool` for `crate+tool`).
- Unknown schemes, actions, invalid providers or empty/whitespace-only package ids are
  ignored; malformed links never trigger privileged operations and only cause a local
  check or window focus.
- Links are delivered through the Tauri deep-link plugin and a single-instance plugin:
  opening a link while Chipacabra is hidden shows/focuses the existing window instead of
  starting a second copy. Scheme registration is per-user only and adds no elevated
  surface:
  - **Windows**: the NSIS installer writes `HKCU\Software\Classes\chipacabra`; the
    runtime also registers the scheme for unpacked/development runs.
  - **macOS**: the app bundle declares `CFBundleURLTypes` for `chipacabra`; Launch
    Services routes links to the installed bundle.
  - **Linux**: `.deb`/`.rpm`/AppImage/desktop entries advertise
    `MimeType=x-scheme-handler/chipacabra;`; the app registers a per-user
    `*-handler.desktop` and `xdg-mime` default on startup (needs `xdg-mime` for the
    runtime path).

`cpc open` builds and opens these links for scripts:

```sh
cpc open --check                       # chipacabra://check
cpc open --package Discord.Discord --provider winget
cpc open --package owner/repo --provider github --print   # print URL only
cpc open --check --json               # {"schema":"chipacabra.cli.v1","command":"open","data":{"url":"...","action":"check"}}
```

`--print` prints the canonical URL without launching the GUI; `--json` prints the
versioned envelope with `url`, `action` and, for updates, `provider` and `package`.
The helper spawns the platform URL opener (`cmd /C start`, `open`, `xdg-open`) without
shell interpolation.

Manual checks:

- Windows: `Start-Process "chipacabra://check"` or `cpc open --check`.
- macOS: `open "chipacabra://check"` or `cpc open --check`.
- Linux: `xdg-open "chipacabra://check"` or `cpc open --check`.

## Raycast

Save as a Raycast script command (`chmod +x`). It lists matching updates and opens the
selected one in the GUI when run with an update source/package; use two commands or a
small wrapper for the action.

```bash
#!/bin/bash
# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Chipacabra Updates
# @raycast.mode fullOutput
# Optional parameters:
# @raycast.argument1 { "type": "text", "placeholder": "Filter (optional)" }
set -euo pipefail
filter="${1:-}"
cpc check --json | jq -r --arg q "$filter" '
  .data.updates[]
  | select(($q == "") or (.app.name | ascii_downcase | contains($q | ascii_downcase)))
  | "\(.app.name)\t\(.app.version // "?") -> \(.available)\t\(.provider)\t\(.package)"'
```

```bash
#!/bin/bash
# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Open Chipacabra Update
# @raycast.mode silent
# @raycast.argument1 { "type": "text", "placeholder": "provider" }
# @raycast.argument2 { "type": "text", "placeholder": "package" }
cpc open --package "$2" --provider "$1"
```

Use `cpc open --check` as a third script to open the app and run a fresh check.

## Alfred

A Script Filter workflow can emit Alfred JSON from `cpc check --json`:

```bash
#!/bin/bash
query="{query}"
cpc check --json | jq --arg q "$query" '{
  items: [
    .data.updates[]
    | select(($q == "") or (.app.name | ascii_downcase | contains($q | ascii_downcase)))
    | {
        title: .app.name,
        subtitle: "\(.app.version // "?") -> \(.available) [\(.provider)]",
        arg: "\(.provider)\t\(.package)"
      }
  ]
}'
```

Connect the result to a Run Script action:

```bash
#!/bin/bash
provider="${1%%$'\t'*}"
package="${1#*$'\t'}"
cpc open --package "$package" --provider "$provider"
```

Both recipes require `jq` (or replace it with PowerShell `ConvertFrom-Json` on Windows)
and keep all update selection logic in `cpc check --json`; no provider parser is
duplicated in the launcher.

## Tray and menu bar parity

The desktop app keeps the same tray/menu-bar behaviour on Windows, macOS and Linux:

- Left-clicking the tray/menu-bar icon shows, restores and focuses the window.
- The menu contains **Open Chipacabra**, **Check for updates (N)** and
  **Quit Chipacabra** on every platform; the counter matches the pending update count.
- The count is shown in the menu item text everywhere, as an icon title in macOS/Linux
  panels and as the tray tooltip on Windows; macOS uses a template image where required.
- Closing the window hides it to the tray/menu bar; **Quit Chipacabra** exits.
- Deep links and tray checks share the same single instance and window focus path, and
  neither requires administrator rights.

## Recipes and tests

The JSON envelope, deep-link parser/formatter, `cpc open` argument validation and GUI
deep-link handling (check, focused update, skipped update, pending check and malformed
link handling) are covered by automated tests on the core workspace and the GUI
frontend. Provider execution stays delegated to `cpc` so recipes work identically on
Windows, macOS and Linux; the only OS-specific difference is the documented URL opener
and scheme registration above.
