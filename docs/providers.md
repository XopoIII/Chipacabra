# Scanning, providers and verification

English · [Russian](ru/providers.md) · [Chinese](zh/providers.md)

Chipacabra splits the work in two: a scanner builds the inventory of installed
applications, then each provider checks that inventory for newer versions. Updates from
several providers are merged into one deterministic list.

## Windows inventory

- **Uninstall registry** under HKLM and HKCU, both the native and `WOW6432Node` views.
  Entries with `SystemComponent`, `ParentKeyName`, a patch `ReleaseType` or an empty name
  are skipped. The entry id is the normalized registry key path; MSI product codes are
  kept for uninstall and `learn`.
- **Install directories** (`Program Files`, `%LocalAppData%`) discover applications that
  have no uninstall entry.
- **AppX/MSIX packages** are read from the per-user AppModel repository and each
  package's `AppxManifest.xml`; framework and resource packages are skipped and
  unresolved `ms-resource:` names fall back to the package identity.
- Executable versions come from `pelite` first, with a `GetFileVersionInfo` fallback.
  String versions beat fixed versions because `VS_FIXEDFILEINFO` is often stale.
  Roblox entries whose `DisplayIcon` points at the bootstrapper use the sibling
  `Roblox*Beta.exe` product binary for executable metadata and version.
- Entries whose recorded install paths are all gone are marked orphaned and become
  cleanup leftovers rather than update candidates.

## macOS inventory

- `.app` bundles under `/Applications`, `~/Applications` and Setapp folders (up to three
  levels deep, hidden directories skipped), broadened by `system_profiler
  SPApplicationsDataType` and Spotlight (`mdfind`).
- Bundle metadata comes from `Info.plist` (XML or binary); helper bundles, updaters and
  components are filtered out, and system copies lose to user application copies.
- Homebrew casks and formulae, `pkgutil` installer receipts and App Store receipts enrich
  entries with provenance, cask tokens, App Store ids and bundle identifiers. The tap
  (`homebrew/core`, `homebrew/cask` or a custom `owner/repo` tap) is recorded as
  `brew_tap`; custom taps are included in `brew outdated` checks and `brew upgrade`
  updates.
- Apps that select their Sparkle feed in code instead of `SUFeedURL` are matched by bundle
  id when `SUPublicEDKey` is present; Ghostty (`com.mitchellh.ghostty`) uses its official
  stable appcast at `https://release.files.ghostty.org/appcast.xml`.
- `KSUpdateURL` is recorded from `Info.plist` so Chrome, Chrome Beta, Canary and other
  Google Keystone applications are recognized as self-updating without separate entries.
- Well-known bundles without in-bundle update metadata resolve through a bundle-id
  registry: Zed (`dev.zed.Zed`) and Happ (`com.happ.www`) use built-in GitHub Releases
  rules; VLC (`org.videolan.vlc`) and Blender (`org.blenderfoundation.blender`) use the
  `firstparty` official release index; Roblox Player/Studio and Chipacabra are
  classified as self-managed (`roblox`, `self-update`). Other Google updater apps match
  the generic `KSUpdateURL` rule.
- Entry identity is `macos-app:<lowercased bundle path>`.

## Linux inventory

- **XDG desktop entries** from `$XDG_DATA_HOME/applications` (default
  `~/.local/share/applications`), `$XDG_DATA_DIRS/applications` and the Flatpak and
  Snap export directories. Entries with the same id keep the first one in precedence
  order; `NoDisplay`, `Hidden`, non-application and stale entries are skipped.
- Flatpak applications are enriched from `flatpak list` and Snap packages from
  `snap list`; their entries use `flatpak:<id>` and `snap:<name>` identities.
- System packages (`apt`, `dnf`, `pacman`, `zypper`, `apk`) are listed separately in the
  **System packages** category with installed and upgradable versions. On Arch Linux,
  pacman rows also carry a package origin: distribution repository, AUR, local build or
  unknown foreign package. Foreign names are looked up in a cached, best-effort batched AUR
  RPC request; lookup failures leave rows as foreign rather than guessing AUR. A local build
  whose name happens to exist in the AUR is indistinguishable from an AUR install because
  pacman does not record the origin.
- Distribution packages are removed through the package manager that owns the desktop
  entry or executable. `cpc` never runs as root: privileged commands run one at a time
  with `sudo` (after a terminal `sudo -v` authorisation) or `pkexec`.

## Language ecosystems

On Windows, macOS and Linux the scanner also includes packages from language ecosystems; inside
WSL2 the same ecosystems are checked per distribution (see [WSL2 updates](wsl.md)).

- Global `npm` packages, including every nvm-managed Node version as a separate target.
- Node versions installed through `nvm` (Unix nvm and nvm-windows), compared with the
  newest LTS release.
- Crates installed with `cargo install`, discovered from `$CARGO_HOME/.crates2.json` or
  `.crates.toml`; crates.io installs are compared with crates.io, while crates from custom
  registries or git sources are listed as managed but reported by the `cargo` check as not
  checked automatically (unsupported).
- Python distributions from `pip` and isolated applications from `pipx` (compared with
  PyPI), plus Python packages inside WSL.
- Ruby gems from `gem` and Go tools installed with `go install` (compared with
  `proxy.golang.org`). Updates use `gem update --conservative --no-document <name>` so
  other gems and dependencies are not upgraded implicitly; default gems bundled with Ruby
  (`default:` in `gem list --local`) are not offered for update by default. Local
  `gem dependency --local` specs annotate gems required by other installed gems (shown
  as "Required by" in the Inspector); dependency-only gems are skipped by Select all and
  `cpc upgrade --all` unless explicitly selected with `--id`, `--only`, `--provider` or
  an auto rule.

Machine-local registry configuration is discovered without a network request: npm
`registry`/`@scope:registry` entries from `~/.npmrc` or `NPM_CONFIG_REGISTRY`, pip
`index-url`/`extra-index-url` from user `pip.conf`/`pip.ini` or `PIP_*` variables, and
Cargo `[registries]` and `[source.crates-io] replace-with` entries from
`$CARGO_HOME/config(.toml)`. npm and pip read those files themselves, so their packages
are checked and updated through the configured registry. Cargo checks only talk to the
crates.io-compatible endpoint in `[network] cargo_registry`; custom Cargo registries and
source replacements are flagged as unsupported in `cpc doctor` (**Package sources**) and
in `cargo` check errors for installed packages from those sources. Scoop buckets
(including custom buckets) are detected on disk from `<root>/buckets` and
`install.json`/bucket manifests, recorded as `scoop_bucket`, and checked/updated by
`scoop status` and `scoop update` like official buckets.

Inside WSL2 only global installations are checked: project checkouts, git repositories,
virtual environments and project-local `node_modules` are never inspected or updated.
Ecosystem packages are shown in **Up to date** when current and are never reported as
unmanaged; updates use the same skip/profile machinery as other providers.

## CLI tools and AI harnesses

The host CLI scanner complements GUI inventories and package-manager ecosystems. It walks
`PATH` plus standard user directories (`~/.local/bin`, `~/bin`, `~/.cargo/bin`,
`~/go/bin`, `~/.bun/bin`, `~/.volta/bin`, pnpm, npm global prefixes, and Homebrew or
Linuxbrew bin directories) and lists standalone executables — including Codex CLI,
Claude Code, Gemini CLI, Antigravity CLI and other AI harnesses. Entries owned by a
package manager (`node_modules`, Homebrew Cellar/Caskroom, pipx/uv environments, Cargo
and Go bin roots) stay with their manager to avoid duplicates.

Unknown binaries get a bounded `--version` probe with a short timeout. A few popular
standalone CLIs have built-in GitHub repositories (for example Codex CLI); other CLI
tools can be mapped with `cpc learn` or **Find source** in the GUI like any unmanaged
application. Standalone GitHub updates require a SHA-256 rule or GitHub asset digest,
verify it before installing and atomically replace the real executable, preserving
permissions. Commands launched by providers receive an augmented `PATH`, so Homebrew,
npm and user-local tools are also found when the desktop app starts from Finder.

## System updates

Operating-system updates are kept out of the application update list and shown in a
separate top-level **System** section in the TUI and desktop GUI. They cover Windows
Update (OS updates and drivers), macOS `softwareupdate`, Linux distribution packages,
firmware (`fwupd`) and Flatpak runtimes. System updates ignore profile skip rules,
cannot be uninstalled or skipped, and only require the normal confirmation before
installation. Installing them uses the platform's own verified mechanism (Windows
Update Agent, `softwareupdate`, distribution repositories); Chipacabra never runs as
root and asks for elevation through the existing UAC, `osascript`, `sudo` or `pkexec`
helpers. Some updates need a restart, which the user performs manually.

AUR packages follow the same System placement on Arch Linux but are interactive-only:
they are unverified user-submitted build scripts, so Chipacabra delegates one selected batch
or the explicit "Update all AUR" action to the chosen helper in a terminal, where the user
reviews PKGBUILD changes, imports keys and answers sudo prompts. They are never skipped by
profile rules (use pacman/helper ignore configuration) and never run unattended.

## Providers

| Provider | Platform | How it checks | How it updates |
| --- | --- | --- | --- |
| `winget` | Windows | `winget upgrade --include-unknown --disable-interactivity`, parsed into rows and matched to the inventory; pinned ids and Roblox packages (versioned by their bootstrapper) are hidden; release dates come from parallel `winget show` calls. | `winget upgrade --id <id> --exact [--source <source>] --silent` with agreement and no-interactivity flags. |
| `roblox` | Windows | Finds Roblox Player and Studio by their `Roblox\Versions\version-*` install folders and reads the installed version from `Roblox*Beta.exe`; asks `clientsettingscdn.roblox.com/v2/client-version/WindowsPlayer` or `WindowsStudio64` (`channel/LIVE`) for the current deployment and links the matching release notes page. | Downloads the versioned installer from `setup.rbxcdn.com`, verifies Authenticode and runs it with `version-<hash>`. |
| `scoop` | Windows | Discovers packages from `~/scoop/apps/*/current/manifest.json` and `$SCOOP_GLOBAL`, including the providing bucket (`scoop_bucket`) from `install.json` or bucket manifests; checks `scoop status` for outdated packages (official and custom buckets). Unavailable Scoop is treated as no packages. | `scoop update <name>` and `scoop uninstall <name>` through `cmd /C scoop`. |
| `chocolatey` | Windows | Discovers packages from the Chocolatey `lib` directory (`.nuspec`) and runs `choco outdated -r --no-progress`; pinned packages are skipped. | `choco upgrade`/`uninstall` run elevated through one UAC prompt. |
| `msstore` | Windows | `winget upgrade --source msstore --include-unknown --disable-interactivity`, keeping only `msstore` rows (no UI automation); explicit profile rules resolve the newest compatible package version from the public Microsoft Store display catalog, falling back to `winget show`. | `winget install --id <id> --exact --source msstore --silent ...` (Store updates an installed package in place). |
| `wsl` | Windows | Every WSL2 distribution: global OS packages (`apt`, `dnf`, `pacman`, `zypper`, `apk`) and global language ecosystems (`npm`, `nvm`, `cargo`, `pip`, `pipx`, `gem`, `go`); project-local packages are skipped. See [WSL2 updates](wsl.md). | Non-interactive upgrade inside the distribution: OS managers as root, ecosystems as the default user. |
| `npm` | All | `npm outdated -g --depth=0 --json` for the system npm and every nvm-managed Node version. | `npm install -g <package>@latest`; uninstalls with `npm uninstall -g`. |
| `nvm` | All | Compares installed nvm Node versions with the newest LTS from `nodejs.org/dist/index.json`. | `nvm install --reinstall-packages-from=<old> <new>` and updates the default alias when needed. |
| `cargo` | All | Reads Cargo metadata files and compares registry crates with crates.io. | `cargo install --force <crate>` (or `--git <url>`); uninstalls with `cargo uninstall`. |
| `pip` | All | `pip list --outdated --format=json` with interpreter fallbacks. | `pip install --upgrade <distribution>`; uninstalls with `pip uninstall -y`. |
| `pipx` | All | `pipx list --json` plus PyPI version lookups for each main package. | `pipx upgrade <environment>`; uninstalls with `pipx uninstall`. |
| `gem` | All | `gem outdated`; installed versions come from `gem list --local`; default-only gems are skipped and local dependency specs annotate gems required by other installed gems. | `gem update --conservative --no-document <gem>`; uninstalls with `gem uninstall -aIx`. |
| `go` | All | `go version -m` for binaries in `GOBIN`/`GOPATH/bin`; latest versions come from `proxy.golang.org`. | `go install <module>@latest`; uninstall removes the installed binary. |
| `drivers` | Windows | Windows Update Agent COM API (`Microsoft.Update.Session`) searches visible `Type='Driver'` updates served through Microsoft Update; installed versions come from `Win32_PnPSignedDriver` by device name, and updates not newer than the installed version are skipped. Driver titles are parsed for offered versions; when a title has no version, the row shows `latest` with the driver release date. | Downloads and installs the selected update through Windows Update Agent in one elevated PowerShell helper (UAC); Windows enforces driver signature verification at install time. Uninstalling a driver row removes a bound third-party `oemNN.inf` package with `pnputil /delete-driver ... /uninstall /force`, or hides the Windows Update offer when no installed package exists. |
| `windows-update` | Windows | Windows Update Agent COM API searches visible `Type='Software'` updates (security, critical, cumulative and feature updates); preview/browse-only rows are skipped and the KB number is shown as the available version. | Downloads and installs the selected update through Windows Update Agent in one elevated PowerShell helper (UAC), accepting the update EULA when required. A restart may be needed after installation. |
| `macos-update` | macOS | `/usr/sbin/softwareupdate --list` in the C locale; entries are parsed into title, version, recommended and restart flags. | `softwareupdate --install <label>` through one `osascript` administrator prompt. The Mac is never restarted automatically. |
| `firmware` | Linux | `fwupdmgr get-updates --json`; devices with an available firmware release are matched with their installed version. | Refreshes metadata and runs `fwupdmgr update -y --no-reboot-check <device>` as root through `sudo` or `pkexec`. |
| `flatpak-runtime` | Linux | `flatpak list --runtime` and `flatpak remote-ls --runtime --updates`; runtimes are matched by full reference and shown in the System section. | `flatpak update --noninteractive -y <ref>`. |
| `brew` | macOS | `brew outdated --json=v2 --greedy`; pinned packages are skipped; casks match `.app` bundles by compact name, unmatched casks/formulae become synthesized entries; provenance records the tap (`brew_tap`) and custom taps are checked like official ones. | `brew upgrade --cask <token>` or `brew upgrade <name>` with auto-update, hints and analytics disabled and `NONINTERACTIVE=1`. |
| `appstore` | macOS | Public iTunes Lookup API by bundle id, with ETag caching and the minimum macOS version respected. | `mas update <adam-id>` with an administrator prompt; when `mas` hangs after downloading, the downloaded package is kept, installed as root and the bundle version verified. |
| `macports` | macOS | Discovers installed ports with `port -q installed` and checks `port -q outdated` (`name installed < available`). Missing MacPorts yields no packages. | `port upgrade <name>` and `port uninstall <name>` as administrator through `osascript` (`with administrator privileges`), after validating the port name. |
| `sparkle` | macOS | Reads `SUFeedURL` and `SUPublicEDKey` from `Info.plist` (plus known delegate-supplied feeds such as Ghostty's), fetches the appcast (ETag cache, retries and stale-cache fallback) and picks the latest item compatible with this Mac's OS version, channel and hardware. | Downloads the enclosure, verifies its EdDSA signature and installs the archive. |
| `firstparty` | macOS | Reads the official release indexes for VLC (`get.videolan.org/vlc/last/macosx/`) and Blender (`download.blender.org/release/`), picks the newest stable macOS disk image for the current architecture and compares it with the installed bundle. | Downloads the `.dmg`, verifies the vendor-published SHA-256 checksum, then installs through macOS codesign/Gatekeeper verification and publisher continuity. |
| `linux` | Linux | Detects `apt`, `dnf`, `pacman`, `zypper` and `apk`; checks `apt-get --just-print upgrade`, `dnf check-update`, `pacman -Qu`, `zypper list-updates` or `apk version -l '<'`. Installed packages are listed in the **System packages** category and upgrades appear in the **System** section. On Arch, inventory rows carry their origin (repository, AUR, local or unknown foreign). | Non-interactive upgrade through the distribution manager, one privileged command at a time. |
| `aur` | Linux (Arch) | Detects installed `paru`, `yay` and `pikaur` helpers and queries outdated AUR packages through the selected helper (saved preference, or the only installed helper; a chooser appears when several are installed). Rows show source `AUR/<helper>`, installed and available versions; VCS packages (`*-git`, `*-svn`, `*-hg`, `*-bzr`, `*-cvs`) are marked as devel ("new commit") when reported, even if the version string is unchanged. Local builds are never listed because updates come only from helper output; pacman/helper ignore configuration is respected. | Never runs non-interactively: one interactive helper session updates all selected AUR packages in one invocation (`helper -S <names...>`), and the separate "Update all AUR" action runs `helper -Sua`. Builds run as the regular user, the helper keeps its own PKGBUILD review, key import and sudo prompts, and Chipacabra never passes review-skipping flags. After the session the helper is re-queried to report updated, still pending, failed or cancelled packages. AUR is never eligible for unattended or scheduled runs. |
| `flatpak` | Linux | `flatpak list --app` and `flatpak remote-ls --app --updates`. | `flatpak update --noninteractive -y <id>`; uninstalls with `flatpak uninstall`. |
| `snap` | Linux | `snap list` and `snap refresh --list`. | `snap refresh <name>` as root; uninstalls with `snap remove`. |
| `github` | All | Profile rules map apps to repositories; asks the GitHub API for the latest release and compares versions. Rules with `distro` target ecosystem packages inside that WSL distribution. | Downloads the chosen asset, checks SHA-256, verifies the installer and runs it silently. For WSL rules a Linux asset is installed inside the distribution after the required checksum check. On Linux hosts the checksum-gated Linux asset installer runs instead: packages through the distribution manager and other formats per-user under `~/.local`. |

### GitHub Releases details

- Repository metadata, releases and repository searches are cached under
  `<cache>/chipacabra/github` with `ETag` revalidation. Sign in with `cpc auth
  login` or set `GITHUB_TOKEN`/`GH_TOKEN` to raise the rate limit.
- Release dates: `available_released` comes from `published_at`; the installed release
  date is looked up best-effort by trying `v<version>` and `<version>` tags.
- Release notes (`release_notes`) come from the release `body`; `release_url` is the
  release's `html_url`. Sparkle fills them from the appcast item's `<description>` and
  `<link>` or `<sparkle:fullReleaseNotesLink>`, App Store from `releaseNotes` and
  `trackViewUrl`.
- Asset selection keeps only installers for the current platform: `.exe`/`.msi` on
  Windows (MSI preferred), `.dmg`/`.pkg`/`.zip` on macOS in that preference order, Linux
  packages and archives on Linux. A
  profile `assets` entry for the current `os-arch` or `os` wins, then legacy `asset`;
  `learn --asset` and the GUI asset picker save into `assets` for the current platform.
- `silent_args` are split with Windows quoting rules.
- Downloaded installers are written to a unique temporary directory that is removed when
  the install finishes or fails.
- Rules with `distro = "<distribution>"` target an installed ecosystem package inside that
  WSL distribution. Without an explicit `asset`/`assets` pattern, Linux assets are chosen
  in `.deb`, `.rpm`, `.tar.gz`/`.tgz`/`.tar.xz`, `.zip`, `.AppImage`, `.sh` order with
  CPU-architecture preference. WSL installs require a `sha256` rule or GitHub asset digest
  and install as root inside the distribution (`.deb` via `apt-get`/`dpkg`, `.rpm` via
  `dnf`/`rpm`, archives extracted into `silent_args` or `/usr/local`, `.sh` run with
  `silent_args`, other files installed into `/usr/local/bin`). GitHub-installed WSL
  packages are not removed automatically.
- Linux hosts use the same Linux asset selection and mandatory SHA-256 check for host
  rules. `.deb`/`.rpm` packages install through the distribution manager with
  administrator rights; AppImages and bare binaries go to `~/.local/bin`, archives to
  `~/.local/opt/<name>` (or `silent_args`), and `.sh` installers run as the user.
  Privileged commands use `sudo` (after a terminal prompt) or `pkexec`; in a desktop GUI
  without a terminal `pkexec` is used.

## Merging results

- Self-updating and OS/vendor-managed Windows components (Steam content, Office
  Click-to-Run, Visual Studio Installer/SDK components, Windows Update components,
  NVIDIA/Intel/Realtek drivers and HP printer software) are classified as managed
  (`steam`, `office`, `visual-studio`, `windows-update`, `nvidia`, `intel`,
  `realtek`, `hp`) and shown under **Up to date** instead of **No source**.
- Self-updating macOS applications (Google Chrome and other Keystone apps via
  `KSUpdateURL`, Roblox Player/Studio, Chipacabra via `self-update`) are shown under
  **Up to date** with their own updater label; built-in GitHub sources cover Zed and
  Happ, and the `firstparty` index covers VLC and Blender.
- Vendor-only applications without an automated source (CryptoPro, Rostelecom)
  remain in **No source** with a specific explanation.
- Update rows carry optional provenance where it is cheap to collect: Windows registry
  `InstallDate` normalized to `YYYY-MM-DD`, and the last successful Chipacabra update
  timestamp from `history.json`. Both are optional snapshot fields, older snapshots load
  with them unset, and missing dates are shown as unknown rather than guessed.
- Installed versions carry an evidence source (`version_source`: `bundle`,
  `bundle-build`, `registry`, `executable-metadata`, `manager-json`, `winget-list`,
  `package-manifest`, `system-manager`). `cpc show` and the desktop Inspector show the evidence for the
  installed and offered versions (for example installed `bundle`, offered `appcast`).
  Installed versions come from bundle metadata, manager JSON or registry records, never
  from an installer; macOS App Store updates verify the installed bundle version after
  installation and probe `mas version` before updating.
- Sorting is deterministic: provider priority (`roblox`/`brew`/`winget`, then
  `scoop`/`chocolatey`/`macports`/`msstore`/`appstore`/`linux`/`aur`/`flatpak`/`snap`, then
  `sparkle`, `github`/`cli`, `wsl`,
  `drivers`/`windows-update`/`macos-update`/`firmware`/`flatpak-runtime`, then the
  language ecosystems `npm`, `nvm`, `cargo`, `pip`, `pipx`, `gem` and `go`), then
  normalized app name, package id, provider and entry id.
- WSL checks and driver searches continue on partial errors; a failing leftover scan is
  reported like any other provider error while its updates are kept.
- One update is kept per installed application (`entry_id`); the higher-priority
  provider wins (`roblox`/`brew`/`winget`, then `scoop`/`chocolatey`/`macports`/`msstore`/
  `appstore`/`linux`/`flatpak`/`snap`, then `sparkle`/`firstparty`, `github`/`cli`, `wsl`,
  system providers and language ecosystems). Ties are resolved by normalized name, package
  id, provider and entry id; separate physical installs with different entry ids are never
  merged.
- A provider check returns both updates and partial errors. A failed GitHub rule or a
  failed WSL distribution is recorded while the rest of the check continues.
- Updates reported for orphaned inventory entries are dropped.

## Verification

Every downloaded installer is checked before execution; see
[Security and trust](security.md) for the policy.

- **SHA-256** — the rule's `sha256` or the asset digest published by GitHub; a `sha256:`
  prefix is accepted.
- **Windows** — Authenticode via `WinVerifyTrust` with cached trust state and no UI.
- **macOS `.pkg`** — `pkgutil --check-signature` and `spctl --assess --type install`.
- **macOS bundles and executables** — `codesign --verify --deep --strict` and
  `spctl --assess --type execute`; both are required because `codesign` alone accepts
  ad-hoc and self-signed signatures.
- **Sparkle** — the archive's EdDSA signature against the app's `SUPublicEDKey`.
- **Linux GitHub assets** — a matching SHA-256 from the rule or GitHub asset digest is
  mandatory on Linux hosts and inside WSL; generic Linux distributions have no platform
  signature check, so the checksum is the trust anchor. Distribution packages rely on
  repository signatures.
- **AUR packages** — not verified by Chipacabra. They are user-submitted PKGBUILD scripts
  built as the regular user by the chosen helper; the helper shows the review and asks for
  confirmation in an interactive terminal. No review-skipping flags are ever passed, the
  helper is never run as root, terminal output is not persisted by Chipacabra, and AUR
  updates are never started unattended or without a terminal.
- Direct installer execution is refused on platforms without signature verification.
