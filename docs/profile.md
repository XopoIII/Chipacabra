# Profile (`apps.toml`)

English · [Russian](ru/profile.md) · [Chinese](zh/profile.md)

The profile is machine-local state: it lists explicit rules for applications and is
never committed to the repository. The default profile is resolved in this order: the
path passed with `--profile`, an existing `apps.toml` in the current directory, then
`$XDG_CONFIG_HOME/chipacabra/apps.toml` or `~/.config/chipacabra/apps.toml` (plus a
relative `XDG_CONFIG_HOME` is ignored, as in the XDG base directory spec). This applies
on Windows, macOS and Linux; the GUI uses the same order. Drop-in files in
`apps.d/*.toml` next to the active profile are merged into it.

A profile pulled from someone else's repository is executable input: treat it like code.

## Schema

```toml
schema = 2

[[apps]]
name = "7-Zip"
provider = "winget"
id = "7zip.7zip"

[[apps]]
name = "ripgrep"
provider = "github"
id = "BurntSushi/ripgrep"
asset = "-x86_64-pc-windows-msvc.zip"
silent_args = "/S"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[[apps]]
name = "Some Tool"
provider = "github"
id = "owner/repo"
pin = "1.2.3"

[[apps]]
name = "Krita"
provider = "winget"
id = "KDE.Krita"
skip = ["6.0.0"]
skip_until = { "6.0.1" = "2026-01-15" }
auto = true

[[apps]]
name = "gopls"
provider = "github"
id = "golang/tools"
distro = "Ubuntu"
asset = "linux-amd64.tar.gz"
silent_args = "/usr/local"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
```

| Field | Required | Meaning |
| --- | --- | --- |
| `name` | yes | Display name of the installed application, as printed by `scan` (or the package name inside a WSL distribution). Matching is by normalized name. |
| `provider` | yes | Provider identifier: `winget`, `msstore` or `github`. Other providers (`wsl`, `linux`, `flatpak`, `snap`, `brew`, `appstore`, `sparkle`) and language ecosystems (`npm`, `nvm`, `cargo`, `pip`, `pipx`, `gem`, `go`) work without profile rules. |
| `id` | yes | Provider-specific identifier: the winget package id, Microsoft Store product id, or `owner/repo` for GitHub. |
| `source` | no | Optional provider subtype, for example `cask` or `formula` for Homebrew rules imported from a Brewfile. |
| `context` | no | Optional execution context for installs: `user` (default), `elevated` or `system`; unsupported or missing privileges fail instead of escalating silently. See [Deployment and unattended runs](deployment.md#execution-context). |
| `pin` | no | Pinned version. While set, updates for this rule are skipped. |
| `asset` | no | Substring of the GitHub release asset name to install, for example `-setup.exe`. |
| `assets` | no | Per-platform overrides, for example `assets = { "macos-aarch64" = "macos-arm64", "windows-x86_64" = "win-x64.exe" }`. The lookup tries `os-arch`, then `os`, then legacy `asset`. |
| `silent_args` | no | Arguments passed to the installer for a silent install; split with Windows quoting rules. For WSL archives this is the extraction directory (default `/usr/local`); on a Linux host archives extract into `silent_args` or `~/.local/opt/<name>`; for `.sh` assets these are the script arguments. |
| `sha256` | no | Expected SHA-256 of the downloaded asset, hex or prefixed with `sha256:`. Required for Linux host and WSL installs unless GitHub publishes an asset digest. |
| `skip` | no | Offered versions to skip permanently until a different version is released; compared as versions (`v1.0` equals `1.0`). |
| `skip_until` | no | Offered versions to skip until a `YYYY-MM-DD` date as an inline table, for example `{ "6.0.1" = "2026-01-15" }`; the version is offered again on that date. Expired entries are ignored. |
| `major_only` | no | Optional `true`/`false` override for the global `[policy] major_only` filter. When enabled only major-version updates are offered; withheld updates stay in the Skipped section and restoring one sets this rule to `false`. |
| `auto` | no | `true` lets unattended runs (`cpc upgrade --auto`, `cpc auto --mode auto`) install this rule's updates. Default `false`. |
| `distro` | no | WSL distribution the rule targets for GitHub Releases; absent means the host (Windows, macOS or Linux). |

A rule is identified by `name` + `provider` + `distro`; saving the same combination
replaces the rule. An example profile with comments is in
[`configs/apps.example.toml`](../configs/apps.example.toml).

Profiles are written with `schema = 2`. Legacy profiles without the field are treated as
schema 1 and migrated on load; existing `pin` values and permanent `skip` lists are
preserved. Unsupported newer schema versions and invalid `skip_until` dates are rejected
with an explicit error.

## Discovery, drop-ins and variables

- Drop-ins live in `apps.d/*.toml` next to the active profile (for example
  `~/.config/chipacabra/apps.d/` for the default profile, or `./apps.d/` for a local
  `apps.toml`). Files are read in ascending filename order after the main profile.
- When a rule with the same `name` + `provider` + `distro` appears in more than one
  file, the first definition wins (the main profile first, then the earliest drop-in
  filename) and the later definition is ignored. `[policy]` fields merge field by
  field; on conflicting values the first definition wins. Conflicts are never silent:
  `cpc doctor` lists the files and the ignored definition.
- Only regular `*.toml` files are loaded. Hidden files, subdirectories and other
  extensions in `apps.d` are ignored and reported by `cpc doctor`, together with the
  resolved profile path and the ordered list of loaded files.
- String values in the main profile and drop-ins may reference environment variables
  as `${NAME}` (for example `asset = "${CHIPACABRA_ASSET}"` or
  `silent_args = "/D=${INSTALL_DIR}"`). Expansion is single-pass; an unset variable or
  malformed `${...}` fails with the variable, field path (for example `apps[0].id`) and
  file path. Other `$` text is kept literally.
- Commands that modify rules (`cpc learn`, `skip`/`unskip` and GUI/TUI actions) save
  the main profile file; drop-in files are never rewritten. `cpc sync` synchronises the
  main profile only, so drop-ins stay machine-local.

## Network, proxies and mirrors

Optional top-level `[network]` configures mirrors and endpoints per ecosystem. Values are
validated when the profile loads; an invalid value fails with `network.<field>` instead
of silently falling back to the public endpoint. Endpoints must use `https://` (plain
`http://` is accepted only for loopback hosts), must not embed credentials, and must not
contain a query or fragment.

```toml
[network]
github_api = "https://github.example.com/api/v3"  # GitHub Enterprise / API mirror
npm_registry = "https://registry.example.com"     # passed to npm as npm_config_registry
pip_index = "https://pypi.example.com/simple"     # passed to pip/pipx as PIP_INDEX_URL
pypi_json = "https://pypi.example.com/pypi"       # direct pipx metadata lookups
cargo_registry = "https://crates.example.com/api/v1" # crates.io-compatible metadata API
go_proxy = "https://goproxy.example.com"          # passed to Go updates as GOPROXY
osv_api = "https://osv.example.com"               # OSV API base for advisory lookups
```

| Field | Default | Used by |
| --- | --- | --- |
| `github_api` | `https://api.github.com` | GitHub Releases/get, `learn` search, Gist sync, doctor auth check |
| `npm_registry` | unset (npm config) | `npm outdated`, `npm install -g` |
| `pip_index` | unset (pip config) | `pip list --outdated`, `pip install`, `pipx upgrade` |
| `pypi_json` | `https://pypi.org/pypi` | direct pipx version metadata lookups |
| `cargo_registry` | `https://crates.io/api/v1` | crates.io-compatible version checks |
| `go_proxy` | `https://proxy.golang.org` | `GOPROXY` for version checks and `go install` |
| `osv_api` | `https://api.osv.dev` | OSV advisory batch endpoint (`/v1/querybatch`) |

- HTTP clients honor `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`, `NO_PROXY` and their
  lower-case variants; on Windows the per-user system proxy is used when no proxy
  environment variable is set. Proxy credentials are never printed by `cpc doctor`.
- Unset npm/pip/Go mirror fields leave the manager's own configuration untouched, so
  private `.npmrc`, pip configuration, Cargo registry replacement and Git credentials
  continue to work. When `npm_registry`/`pip_index`/`go_proxy` are set, the configured
  value is passed explicitly to those commands.
- `cargo_registry` only changes the crates.io-compatible metadata endpoint used for
  update checks. Crate installs use Cargo's own registry configuration, and crates
  installed from private or git sources are not auto-updated by Chipacabra (they are
  reported as managed by their source, and the `cargo` check flags custom-source crates
  as not checked automatically).
- `cpc doctor` (**Package sources**) lists custom Homebrew taps, custom Scoop buckets and
  npm/pip/Cargo registries discovered from machine-local configuration. npm/pip entries
  are marked supported because those tools read their own configuration; Cargo custom
  registries and `crates-io` replacements are marked unsupported until a compatible
  endpoint is set with `[network] cargo_registry`.
- `[network]` is machine-local and is not synchronized through `cpc sync` or Gist sync.
  WSL2 ecosystem commands use their in-distribution configuration instead of the host
  `[network]` table.

## Timeouts and retries

Optional top-level `[timeouts]` overrides command/HTTP budgets and enables retries for
timed-out read-only check commands. Like `[network]`, it is machine-local and is not
synchronized.

```toml
[timeouts]
check_seconds = 120      # read-only provider check command (default per provider)
install_seconds = 900    # update/install command (default per provider)
http_seconds = 60        # one HTTP request (default per client)
retries = 1              # timed-out check retries, 0-3 (default 0)
```

- Values are seconds; `0` is rejected and values above 86400 are invalid.
- `check_seconds` replaces the per-provider default timeout for read-only checks;
  `install_seconds` replaces it for update/install commands; `http_seconds` applies to
  every HTTP client built through the shared network agent.
- `retries` applies only to read-only check timeouts, never to installs or other
  mutating commands; each attempt gets the same timeout budget. A hung command is killed
  together with its process tree and the error reports the command, budget and attempt
  count.
- Independent provider checks run through a bounded worker pool (at most four workers)
  with deterministic result order; shared package managers are serialized by per-manager
  locks. No background polling loops are started.

## Automatic update policy

Optional top-level `[policy]` controls unattended `auto = true` installs only; manual
`cpc upgrade --all`/`--id` and GUI choices are never restricted.

```toml
[policy]
auto_cooldown_days = 7         # omit or 0 to disable
auto_major_upgrades = false    # omit to keep legacy behaviour (major auto allowed)
major_only = true              # only offer major-version updates (optional)
security_advisories = true     # opt-in OSV advisory lookup
```

- `auto_cooldown_days`: releases younger than this many days are skipped by automatic
  runs when their release date is known (GitHub Releases, winget, Microsoft Store, Mac
  App Store, Windows drivers and Sparkle). A security fix that closes a known advisory
  without introducing another, or a Sparkle critical update, bypasses the cooldown.
- `auto_major_upgrades = false`: a newer major version is not installed automatically
  (manual installs still work). Unknown versions keep legacy behaviour.
- `major_only = true`: only major-version updates are offered globally. Withheld updates
  remain in the Skipped section and can be restored per rule with `major_only = false`;
  updates whose installed or offered major version is unknown are withheld while the filter
  is active. System updates ignore this filter.
- Sparkle appcasts also contribute `minimumAutoupdateVersion` and phased-rollout delays
  for automatic runs; critical updates bypass the cooldown/rollout only.
- Missing release dates are treated as legacy allowed, not as a guarantee.

## How rules are used

- **`winget`**: a rule with `pin` hides that package id from `check`; matching is
  case-insensitive. Discovered upgrades come from `winget upgrade`; explicit rules also
  map installed applications that winget does not list there by checking their package
  id with `winget show`.
- **`msstore`**: an explicit rule maps an installed application to a Microsoft Store
  product id; its latest compatible package version comes from the public Microsoft
  Store display catalog (falling back to `winget show --source msstore`) and the update
  is installed with `winget install --source msstore`.
- **`github`**: the provider only runs when at least one rule has `provider = "github"`.
  The rule's `name` must match an installed app; pinned rules are skipped. The release is
  compared with the installed version, and the newest release wins when the version is
  newer or the installed version is unknown. A rule without `distro` targets the host;
  a rule with `distro = "<name>"` targets an installed ecosystem package inside that WSL
  distribution.
- **`brew`**: pinned formulae and casks reported by `brew outdated --json=v2 --greedy`
  are skipped; casks are matched to scanned `.app` bundles by compact name.
- **Any provider**: `skip` withholds the listed offered versions permanently and
  `skip_until` withholds a version only until its `YYYY-MM-DD` end date (exclusive, so it
  is offered again on that date), matched by rule name or package id. `cpc skip <package>`
  (with `--until YYYY-MM-DD`, `--until 7d`/`2w` or `--days N` for temporary skips), the
  TUI skip action and the GUI skip dialog (permanent, 7 or 30 days) update these lists;
  `cpc unskip <package>` clears them. During sync skip lists are unioned and timed skips
  keep the later end date for the same version.
- **Major-only filter**: `[policy] major_only = true` or rule `major_only = true`
  withholds updates that do not bump the leading numeric major version; a rule value
  overrides the global policy. These updates stay in the Skipped section and restoring
  one sets `major_only = false` for that rule. `pin` rules and package-manager pins
  (`brew pin`, `choco pin`, winget rules with `pin`) remain authoritative and are never
  overridden by skip or filter actions.
- **Unattended runs**: `auto = true` marks a rule as safe to install without asking in
  `cpc upgrade --auto` and `cpc auto --mode auto`. Any provider works (for provider-
  discovered updates, add a rule with the matching `name` or `id`); rules without
  `auto` are never installed unattended. Everything still goes through the normal
  verification and skip rules.

## Asset choice and verification

For a GitHub release, the provider keeps only installer assets for the current platform
(`.exe`/`.msi` on Windows; `.dmg`/`.pkg`/`.zip` on macOS; Linux packages and archives on
Linux). If `assets` has an entry for the current `os-arch` or `os`, its substring selects
the asset; otherwise legacy `asset` applies. Without a pattern the provider prefers the
current CPU architecture (`arm64`/`aarch64` or `x64`/`x86_64`, with universal builds
accepted) and then the usual MSI, macOS archive or Linux package order. A synced rule can
therefore carry Windows, macOS and Linux assets without breaking any machine.
For a rule with `distro`, asset selection uses Linux packages and archives (`.deb`,
`.rpm`, `.tar.gz`/`.tgz`/`.tar.xz`, `.zip`, `.AppImage`, `.sh`) unless an explicit
`asset`/`assets` pattern matches another file. The SHA-256 is mandatory for Linux host and
WSL installs (rule `sha256` or GitHub asset digest). On a Linux host `.deb`/`.rpm`
packages install through the distribution manager with administrator rights, while
AppImages, archives, `.sh` installers and binaries install per-user under `~/.local`;
inside WSL the asset is installed as root as described in [WSL2 updates](wsl.md). Generic
Linux distributions have no platform signature check, so the checksum is the trust anchor.

The SHA-256 comes from `sha256` in the rule or the asset digest GitHub publishes; the
installer runs only when it matches. On Windows and macOS the file must then pass platform
signature verification before execution; on Linux the mandatory SHA-256 is the trust
anchor — see [Security and trust](security.md).

## Synchronising between machines

`cpc sync --remote <path>` merges the local profile with a shared copy stored in a folder
that already syncs between machines (iCloud Drive, OneDrive, Dropbox, Syncthing or a git
checkout). `CHIPACABRA_SYNC_PATH` can set the shared path instead of passing `--remote`.
`cpc sync --gist` (or `--id <gist-id-or-url>`) uses a private GitHub Gist instead; the
first run finds an existing private Gist with `chipacabra-apps.toml` and the
`chipacabra profile` description or creates one. The GUI Settings panel can enable,
link, sync now, or disconnect the same Gist, and the GUI/CLI/TUI pull before checks and
push after learned rules when sync is enabled. The Gist needs the `gist` token scope.

The merge is a three-way merge against the last merged snapshot remembered per machine
under `<cache>/chipacabra/profile-sync/`. Rules are identified by `name` + `provider` +
`distro`; additions on both machines are combined, fields changed on only one side are kept, and
deletions apply when the other side did not edit the rule. If both sides changed the
same field differently, sync stops with a conflict list and leaves both files untouched.
Skip lists from both sides are unioned, timed skips keep the later end date for the same
version, `major_only` follows the usual one-sided merge (a real conflict is reported), and
`auto` follows the usual one-sided merge.
If the shared file does not exist yet, it is created from the local profile.

## `learn` and merging

`cpc learn <name> [owner/repo]` writes a GitHub rule. When a rule with the same name and
provider already exists, `learn` merges into it: an omitted `--asset` or `--silent-args`
keeps the previous value, and `pin` and `sha256` are always preserved. An explicit
`--asset` (or the GUI asset picker) is stored in `assets` under the current `os-arch`
key without touching other platforms; automatic selection does not pin an asset. Without a
repository argument, `learn` searches GitHub and accepts only a confident, unambiguous
match; otherwise it lists candidates and asks for `owner/repo`. `cpc unlearn <name>
[--provider github|winget|msstore]` removes the learned host rule from the main profile;
the GUI source picker shows confidence, repository/asset preview and verification plan
before saving, and **Remove rule** / **Remove source rule** undo the rule from the
profile.
