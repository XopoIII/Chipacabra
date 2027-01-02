# <img src="crates/chipacabra-gui/icons/icon.svg" width="40" height="40" alt="Chipacabra icon" align="absmiddle"> Chipacabra

English · [Russian](README.ru.md) · [Chinese](README.zh.md)

[![Release](https://img.shields.io/github/v/release/XopoIII/Chipacabra?style=flat-square&color=61afef)](https://github.com/XopoIII/Chipacabra/releases)
[![crates.io](https://img.shields.io/crates/v/chipacabra-cli?style=flat-square&color=fc8d62)](https://crates.io/crates/chipacabra-cli)
[![CI](https://img.shields.io/github/actions/workflow/status/XopoIII/Chipacabra/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/XopoIII/Chipacabra/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.101%2B-dea584?style=flat-square)](rust-toolchain.toml)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-50a14f?style=flat-square)](LICENSE-MIT)

**An inventory-first software updater for Windows, macOS and Linux.** Scans what is
actually installed on the machine (including apps and standalone AI CLIs outside package
managers), delegates cleanly to the managers you already use, verifies every direct
installer before running it, cleans up leftovers through a reversible quarantine, and
runs from CLI (`cpc`), interactive TUI, or desktop GUI — with zero telemetry.

> [!NOTE]
> Personal project by [@Xopoiii](https://github.com/Xopoiii), built for my own machines
> first. No support promise, no code-signing certificate yet — prebuilt archives carry
> `SHA256SUMS` and GitHub build provenance attestations (`gh attestation verify`), and
> the CLI builds straight from source (`cargo install chipacabra-cli`). Use with caution.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/en/gui-overview-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/en/gui-overview-light.png">
    <img src="docs/screenshots/en/gui-overview-dark.png" width="840" alt="Chipacabra desktop GUI — Updates and Inspector">
  </picture>
  <br>
  <sub>Desktop GUI (One Dark / One Light) — three-pane layout with native app icons, release notes, and package inspector</sub>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/en/tui-overview-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/en/tui-overview-light.png">
    <img src="docs/screenshots/en/tui-overview-dark.png" width="840" alt="Chipacabra interactive TUI — Updates and live Inspector">
  </picture>
  <br>
  <sub>Interactive TUI (<code>cpc tui</code>) — adaptive three-zone terminal layout with mouse &amp; keyboard support, live inspector, and Terminal / One Dark / One Light themes</sub>
</p>

<details>
<summary>More screenshots — Light theme, WSL2, Cleanup, Apps, and TUI views</summary>
<br>
<p align="center">
  <img src="docs/screenshots/en/gui-overview-light.png" width="48%" alt="Desktop GUI — One Light theme">
  <img src="docs/screenshots/en/gui-wsl2.png" width="48%" alt="Desktop GUI — WSL2 distribution updates">
  <br>
  <sub>GUI · One Light theme &nbsp;·&nbsp; GUI · WSL2 distributions (<code>apt</code>, <code>pacman</code>, global ecosystems)</sub>
</p>
<p align="center">
  <img src="docs/screenshots/en/gui-cleanup.png" width="48%" alt="Desktop GUI — Cleanup leftovers and source caches">
  <img src="docs/screenshots/en/gui-apps.png" width="48%" alt="Desktop GUI — Applications, WSL2 and Find source">
  <br>
  <sub>GUI · Leftovers, quarantine &amp; source caches &nbsp;·&nbsp; GUI · Up-to-date, WSL2 and unmanaged apps (<code>Find source</code>)</sub>
</p>
<p align="center">
  <img src="docs/screenshots/en/tui-cleanup.png" width="48%" alt="Interactive TUI — Cleanup and source maintenance">
  <img src="docs/screenshots/en/tui-apps.png" width="48%" alt="Interactive TUI — Applications and Inspector">
  <br>
  <sub>TUI · Leftovers &amp; source maintenance &nbsp;·&nbsp; TUI · Applications segmented view and Inspector</sub>
</p>
</details>

## Highlights

- **Real inventory & providers** — scans installed apps on Windows, macOS and Linux and
  checks `winget`, `roblox`, Scoop, Chocolatey, Microsoft Store, Windows Update drivers,
  Homebrew, MacPorts, Mac App Store, Sparkle, GitHub Releases, WSL2 distros, Linux
  distribution packages (`apt`, `dnf`, `pacman`, `zypper`, `apk`), Arch AUR updates via
  `paru`/`yay`/`pikaur` in an interactive terminal, Flatpak, Snap, and global
  language ecosystems (`npm`, `nvm`, `cargo`, `pip`, `pipx`, `gem`, `go`).
  See [Scanning, providers and verification](docs/providers.md) and [WSL2 updates](docs/wsl.md).
- **CLI tools and AI harnesses** — discovers standalone executables on `PATH` and in
  user bin directories (Codex CLI, Claude Code, Gemini CLI, Antigravity CLI and any
  other CLI tool) and updates them through their package manager or a verified GitHub
  Releases asset with mandatory SHA-256 and atomic binary replacement.
- **Verified installers & transparent execution** — for package managers (`winget`,
  `brew`, `apt`, etc.), Chipacabra invokes the native CLI directly and shows the exact
  command before running (`cpc upgrade --dry-run`, `cpc show`, and Inspector). For direct
  downloads (GitHub Releases, Sparkle, Roblox, standalone CLIs), it enforces SHA-256,
  Authenticode / codesign + Gatekeeper / Sparkle EdDSA, and **publisher continuity**
  (`trust.json`) with optional release cooldown (`auto_cooldown_days`). Unverifiable
  downloads are refused. See [Security and trust](docs/security.md).
- **Autostart inventory & control** — inspects Windows `Run`/`RunOnce`, Startup folders,
  scheduled tasks, services, drivers and extension points, macOS `launchd` and BTM items,
  and Linux `systemd`, XDG autostart and `cron`/`rc.local`, split into **Apps**,
  **Tasks & scripts**, **Services** and **Extensions** tabs with stop/start, native
  disable/enable and reversible quarantine delete (`cpc startup`).
- **Safe uninstall & cleanup** — previews leftovers before removal, moves cleaned items
  to quarantine (`cpc undo`), and detects orphaned entries, broken shortcuts, autostart
  junk and WSL leftovers (`cpc leftovers`).
- **System updates** — a separate **System** section in the TUI and desktop GUI for
  Windows Update, macOS `softwareupdate`, Linux distribution packages and firmware
  (`fwupd`), and Flatpak runtimes, alongside application updates.
- **Self-update** — automatic update check at startup and one-click download/install of
  a new `cpc` (CLI, TUI, Linux desktop) or desktop app release from the Minisign-signed
  manifest with SHA-256 verification and progress.
- **Automation & sync** — daily schedule (`cpc schedule`), diagnostics (`cpc doctor`),
  operation history (`cpc history`), and private `apps.toml` profile sync via path or
  private GitHub Gist (`cpc sync`).

## Why Chipacabra? (vs UniGetUI, Topgrade, or raw CLI)

Chipacabra is not a software store or an opaque wrapper around `winget`. If you want an
established, code-signed package-manager catalog to browse and install new packages,
[UniGetUI](https://github.com/marticliment/UniGetUI) is mature and a great fit.
Chipacabra starts from a different model:

- **Real system inventory first** — finds software installed manually outside `winget` or
  `brew`, plus standalone executables and AI CLIs on `PATH`, and lets you bind them to
  verified GitHub Releases (`cpc learn`).
- **Beyond package managers** — covers Sparkle appcasts, Mac App Store, Roblox, WSL2
  distros, OS updates, Windows drivers, and Linux firmware (`fwupd`) in one place.
- **Zero-black-box execution & direct-download verification** — inspect the exact
  delegated command and verification chain via `cpc upgrade --dry-run` or Inspector, with
  publisher continuity (`trust.json`) and zero telemetry.
- **Reversible cleanup** — detects orphaned registry entries, broken shortcuts, autostart
  junk and app data leftovers, moving cleaned items into a quarantine you can roll back
  with `cpc undo`.

See the full comparison in [FAQ](docs/faq.md#how-does-chipacabra-compare-to-unigetui-topgrade-or-using-wingetbrew-directly).

## Quick start

Install the latest Chipacabra desktop app and `cpc` CLI with one command.

macOS and Linux:

```sh
curl -fsSL https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.ps1 | iex
```

Homebrew (macOS desktop app & CLI, Linux CLI):

```sh
brew tap XopoIII/tap
brew install --cask chipacabra   # macOS desktop app
brew install cpc                 # CLI & interactive TUI
```

Scoop (Windows CLI):

```powershell
scoop bucket add xopoiii https://github.com/XopoIII/scoop-bucket
scoop install xopoiii/cpc
```

The install scripts verify both archives against `SHA256SUMS` before installing. On
macOS, `Chipacabra.app` is installed into `/Applications` (asking for administrator
rights when needed), registered with Launch Services, and `cpc` goes to `~/.local/bin`
with the directory added to your zsh profile when missing. On Linux, `cpc` and the
desktop GUI go to `~/.local/bin` and a desktop entry is added under
`~/.local/share/applications`. On Windows, the desktop app is installed per-user with
Start menu and desktop shortcuts, and `cpc.exe` goes to
`%LOCALAPPDATA%\Programs\chipacabra` (added to the user `PATH`). After installing, the
script asks what to launch: the desktop app, `cpc tui`, or nothing. To pin a release,
install only `cpc` without the desktop app, or change locations, set
`CHIPACABRA_VERSION=vX.Y.Z`, `CHIPACABRA_CLI_ONLY=1`, `CHIPACABRA_INSTALL_DIR`,
`CHIPACABRA_APP_DIR` (macOS) or `CHIPACABRA_LAUNCH=gui|tui|none`; set
`CHIPACABRA_NO_LAUNCH=1` to skip the prompt. To inspect a script first, download it to a
file and run it.

Prebuilt archives can also be downloaded manually from
[GitHub Releases](https://github.com/Xopoiii/Chipacabra/releases):

| Archive | Platform |
| --- | --- |
| `cpc-x86_64-pc-windows-msvc.zip` | Windows x64 CLI (`cpc.exe`) |
| `chipacabra-gui-x86_64-pc-windows-msvc-setup.exe` | Windows x64 desktop app |
| `cpc-aarch64-apple-darwin.tar.gz` | macOS Apple Silicon CLI (`cpc`) |
| `chipacabra-gui-aarch64-apple-darwin.dmg` | macOS Apple Silicon desktop app (DMG) |
| `chipacabra-gui-aarch64-apple-darwin.tar.gz` | macOS Apple Silicon desktop app (`Chipacabra.app`) |
| `cpc-x86_64-apple-darwin.tar.gz` | macOS Intel CLI (`cpc`) |
| `chipacabra-gui-x86_64-apple-darwin.dmg` | macOS Intel desktop app (DMG) |
| `chipacabra-gui-x86_64-apple-darwin.tar.gz` | macOS Intel desktop app (`Chipacabra.app`) |
| `cpc-x86_64-unknown-linux-gnu.tar.gz` | Linux x64 CLI (`cpc`) |
| `chipacabra-gui-x86_64-unknown-linux-gnu.tar.gz` | Linux x64 desktop app |
| `Chipacabra-x86_64.AppImage` | Linux x64 desktop app (`.AppImage`, with `.zsync` for AppImageUpdate / Gear Lever) |
| `chipacabra-gui-x86_64-unknown-linux-gnu.deb` | Linux x64 desktop app (`.deb`) |

Compare each archive hash with the matching line in `SHA256SUMS` before extracting. The
archives, installers, checksums and install scripts carry GitHub build provenance
attestations (`gh attestation verify <archive> --repo Xopoiii/Chipacabra`). Each release
also includes `SIGNING.txt`, which records whether the artifacts are code-signed or
unsigned. Releases are not code-signed or notarized until the repository signing secrets
are configured (see [Package manager manifests](docs/packaging.md#signing)), so
SmartScreen and Gatekeeper may warn; currently the macOS app is ad-hoc signed only, and
the Windows installer, Linux archives, `.AppImage` and `.deb` packages are unsigned.
Without an Apple Developer ID, an app copied from a browser-downloaded DMG needs one
manual confirmation on first launch (right-click **Open**, or **System Settings →
Privacy & Security → Open Anyway**); the install script removes the quarantine flag
after verifying the SHA-256 checksum itself.

Building from source requires **Rust 1.101+** (and **Node.js 22.12+** for the desktop GUI).

```sh
# Install CLI (`cpc`) from source
cargo install --path crates/chipacabra-cli

cpc scan                  # list installed apps
cpc check                 # check all providers
cpc tui                   # interactive updater
cpc upgrade --all         # install available updates
cpc learn "Krita"         # find and add a GitHub/package source
```

**Desktop GUI** (Tauri v2 + SolidJS 2):

```sh
cd crates/chipacabra-gui/ui && npm install && cd ..
./ui/node_modules/.bin/tauri dev     # Windows: ui\node_modules\.bin\tauri.cmd dev
```

Private machine rules live in a git-ignored `apps.toml` (see
[`configs/apps.example.toml`](configs/apps.example.toml)).

## Documentation

Full guides in English, Russian and Simplified Chinese are published at
**[xopoiii.github.io/Chipacabra](https://xopoiii.github.io/Chipacabra/)**:

| Guide | Covers |
| --- | --- |
| [CLI & TUI](docs/cli.md) | `cpc` commands, flags, TUI keymap, scheduler, logs |
| [Desktop GUI & uninstall](docs/gui.md) | Window tour, Inspector, Settings/Gist sync, uninstall previews, Leftovers |
| [Profile (`apps.toml`)](docs/profile.md) | Rule schema, pinning, asset selection, `learn` merging |
| [Providers & verification](docs/providers.md) | Scanners, supported providers, signature & SHA-256 checks |
| [WSL2 updates](docs/wsl.md) | Distro discovery, OS managers, WSL ecosystems, GitHub rules |
| [Security & trust](docs/security.md) | Verification policy, threat model, [`SECURITY.md`](SECURITY.md) |
| [Development](docs/development.md) | Workspace layout, building, tests, lint gates |
| [FAQ](docs/faq.md) | Platforms, releases, crates.io, common questions |

Also: [Documentation index](docs/README.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Release notes](RELEASE_NOTES.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
