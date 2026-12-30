# Building and development

English · [Russian](ru/development.md) · [Chinese](zh/development.md)

## Requirements

- Rust 1.101 or newer (edition 2024). The GUI crate declares its own rust-version.
- Node.js 22.12 or newer for the GUI and the documentation site; CI uses Node 24 for the
  GUI and the current LTS for the site.
- Platform tools: WebView2 on Windows, Xcode command line tools on macOS, and
  `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`,
  `librsvg2-dev`, `patchelf` and `libxdo-dev` on Linux for the GUI.

## Pre-commit and release notes

Install the git hook once with `lefthook install`. The pre-commit hook runs the same
gates as CI: formatting (core and GUI), static checks, `taplo`, `actionlint`,
`shellcheck`, the install-script smoke test, the documentation site build, `cargo deny`
(core and GUI), `cargo machete`, the core build/clippy/nextest run, and the GUI
build/frontend lint/format/coverage/clippy/test/build. Required local tools: `lefthook`,
`taplo`, `actionlint`, `shellcheck`, `cargo-deny`, `cargo-machete`, `cargo-nextest`,
Node.js/npm and the platform Tauri prerequisites.

Release notes and the changelog are maintained in English, Russian and Chinese like the
README: `RELEASE_NOTES.md` / `RELEASE_NOTES.ru.md` / `RELEASE_NOTES.zh.md` and
`CHANGELOG.md` / `CHANGELOG.ru.md` / `CHANGELOG.zh.md`. Keep all three versions in sync
for every release.

## Releases

Releases are cut from `main`:

1. Bump the version in `Cargo.toml`, `crates/chipacabra-gui/Cargo.toml`,
   `crates/chipacabra-gui/tauri.conf.json`, `crates/chipacabra-gui/ui/package.json`,
   `crates/chipacabra-gui/ui/package-lock.json` and
   `crates/chipacabra-gui/ui/src/components/Sidebar.tsx`,
   then update `CHANGELOG*.md` and `RELEASE_NOTES*.md` in all three languages.
2. Commit the release changes, run `sh scripts/release-checklist.sh --dry-run` and fix
   any failure, then create an annotated `vX.Y.Z` tag on the release commit and push the
   tag. See [Release checklist](release-checklist.md).
3. `.github/workflows/release.yml` checks that the tag matches every project version,
   builds `cpc` for Windows x64, macOS arm64/x86_64 and Linux x64 plus the Tauri
   desktop app (`Chipacabra.app` tarballs and DMGs on macOS, a per-user NSIS
   installer on Windows, a tarball, `.deb` and `.AppImage` with `.zsync` on Linux), smoke-tests the
   binaries and bundle metadata, generates package manager manifests into
   `chipacabra-packaging.tar.gz` (see [Package manager manifests](packaging.md)), and
   publishes the archives, `SHA256SUMS`, `scripts/install.sh`, `scripts/install.ps1` and
   GitHub build provenance attestations to the GitHub Release, and publishes
   `chipacabra-core`, `chipacabra-app` and `chipacabra-cli` to crates.io via Trusted
   Publishing for stable tags. Tags with a pre-release suffix are published as prereleases.
   Rerunning the workflow re-uploads the assets over the existing release.

## Core workspace

```sh
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

CI runs `cargo build --locked`, `cargo clippy --all-targets --locked -- -D warnings` and
`cargo nextest run --locked` on Linux x86_64, macOS aarch64 and Windows x86_64.

Other checks from `.github/workflows/ci.yml`:

- `sh scripts/check-file-size.sh` — every tracked `.rs`, `.ts`, `.tsx` and `.css` source
  file must stay at or below 500 lines.
- `shellcheck scripts/*.sh` — shell script linting.
- `sh scripts/test-install-scripts.sh` — smoke-tests `scripts/install.sh` in
  `CHIPACABRA_CLI_ONLY=1` mode against a local fake release.
- PowerShell syntax parsing of `scripts/install.ps1` and the deployment templates.
- `taplo fmt --check` — TOML formatting.
- `actionlint` — workflow syntax.
- `sh scripts/check-actions.sh` — every workflow action is pinned to a full
  commit SHA and no workflow fetches scripts from a mutable branch.
- `cargo deny check` — dependency policy (core and GUI).
- `cargo machete` — unused dependencies.
- `python3 scripts/test_package_manifests.py` — generated package manager manifest tests.
- `python3 scripts/check-community.py` - issue templates, security pointer and contributing
  guide checks.
- `sh scripts/release-checklist.sh --dry-run` - version, packaging, community and static
  checks used before a release tag.
- `node scripts/check-locales.mjs` — GUI/TUI/site catalogs match the locale manifest with
  key, placeholder and non-empty-value parity.
- `node scripts/check-rtl.mjs` — GUI and site styles use logical properties and the GUI
  applies the manifest direction.

Documentation checks:

```sh
sh scripts/check-english.sh      # English only outside translated mirrors
sh scripts/check-docs.sh         # English pages have ru and zh mirrors
sh scripts/check-links.sh        # relative links point at existing files
```

## GUI

The GUI is its own workspace in `crates/chipacabra-gui` so Tauri/WebView dependencies
stay out of the core workspace.

```sh
npm ci --prefix crates/chipacabra-gui/ui
npm run check --prefix crates/chipacabra-gui/ui
npm run build --prefix crates/chipacabra-gui/ui
npm run test:coverage --prefix crates/chipacabra-gui/ui
cargo clippy --manifest-path crates/chipacabra-gui/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path crates/chipacabra-gui/Cargo.toml --locked
cargo build --manifest-path crates/chipacabra-gui/Cargo.toml --locked
```

Frontend linting and formatting use Oxc: `oxlint` with the strict configuration in
`ui/.oxlintrc.json` (all correctness, suspicious, pedantic and perf rules as errors,
`complexity` 15, `max-depth` 5, `max-params` 4, `max-lines` 500,
`max-lines-per-function` 120, no `any`, no non-null assertions) and `oxfmt` for
formatting (`npm run lint`, `npm run format`, `npm run check`).

Frontend tests use Vitest + jsdom. Coverage thresholds are 99% statements, 98%
branches/functions and 100% lines. `styles.test.ts` is the visual contract: system
light/dark tokens, opaque window without backdrop filters, whole-pixel readable font
sizes, every class rendered by `App.tsx` styled, every CSS variable defined. Rust GUI
tests live in `crates/chipacabra-gui/src/tests.rs`.

The GUI and TUI string catalogs live in `locales/`; see [Localization](localization.md).
See [Desktop GUI and uninstall](gui.md) for running the app and the UI contract.

## Documentation site

Source of truth is Markdown: `README*.md` and `docs/`. `site/` is an Astro Starlight
site in three locales (`en`, `ru`, `zh`). `scripts/build-docs-site.mjs` generates the
Starlight content tree and sidebar from the Markdown before every `dev`/`build` and
fails when an internal link cannot be mapped to a page or repository file.

```sh
cd site
npm ci
npm run build
```

The generated content tree (`site/src/content/docs`, `site/src/sidebar.generated.mjs`),
`node_modules`, `dist` and `.astro` are git-ignored. English pages are canonical;
translations live in `docs/ru/` and `docs/zh/` and should keep the same file names.
Pushes to `main` touching docs or site files build and deploy to GitHub Pages via
`.github/workflows/docs.yml`.

## GitHub OAuth App

Device Flow uses a public OAuth App client id, not a secret. The built-in id lives in
`crates/chipacabra-core/src/github_auth.rs` (`BUILTIN_CLIENT_ID`); set
`CHIPACABRA_GITHUB_CLIENT_ID` to override it for development or a fork. To register your
own app: GitHub Settings → Developer settings → OAuth Apps → **New OAuth App**, enable
**Device Flow**, and request the `gist read:user` scopes. The same token is used for
repository search, releases, account status and private Gist sync.

- Self-update signing uses the Tauri/Minisign key pair: `TAURI_SIGNING_PRIVATE_KEY` is a
  GitHub Actions secret (no password in this repository); the public key is embedded in
  `tauri.conf.json` and `crates/chipacabra-core/src/self_update/manifest.rs`. The CLI
  manifest is signed with `tauri signer sign --app-version`. Rotating the key requires
  shipping the new public key in a release and keeping the old key accepted for one
  transition; losing the private key prevents updates of existing installations.
- Release code signing is conditional on repository secrets: Windows Authenticode uses
  `WINDOWS_CERTIFICATE` and `WINDOWS_CERTIFICATE_PASSWORD`; macOS Developer ID signing and
  notarization use `MACOS_CERTIFICATE`, `MACOS_CERTIFICATE_PASSWORD`,
  `MACOS_SIGNING_IDENTITY` and `MACOS_NOTARY_*` (see
  [Package manager manifests](packaging.md#signing)). Missing secrets keep the unsigned
  build path and `SIGNING.txt` records the status.

## Layout

```
crates/chipacabra-core    # UI-agnostic, runtime-free: scan, model, matching,
                          # version normalization, providers, profile, uninstall, verify
crates/chipacabra-app     # shared use cases: check/install sessions, cleanup, removal,
                          # diagnostics, settings, events, cancellation and DTOs
crates/chipacabra-cli     # thin frontend over app: `cpc` CLI and ratatui TUI
crates/chipacabra-gui     # Tauri v2 host + SolidJS 2 frontend in `ui/`
configs/apps.example.toml # example profile; real apps.toml stays private
docs/                     # documentation in English, Russian and Chinese
locales/                  # flat GUI/TUI catalogs and shared locale manifest
site/                     # Astro Starlight documentation site
scripts/                  # repository checks and helpers
```

## Application layer

`chipacabra-app` owns orchestration for every frontend. It does not depend on clap,
ratatui or Tauri, never prints or prompts, and exposes two-phase flows for destructive
operations (`plan_*` then `execute_*`). Progress and per-item results travel through
`AppEvent` callbacks; cancellation uses `OperationContext` with a scoped `CancelToken`
(the legacy process-wide cancel flag remains supported as a fallback). CLI, TUI and GUI
only parse input, ask for confirmation, render events and map platform-specific host
capabilities such as tray icons, Touch ID or elevated helpers.

## Hard rules

- `unsafe_code` is denied workspace-wide. The only allowed places are
  `crates/chipacabra-core/src/scan/windows/version_winapi.rs` and
  `crates/chipacabra-core/src/verify/wintrust.rs`, each with an
  `#[expect(unsafe_code, reason = ...)]` and a `// SAFETY:` comment on every block.
- `unwrap`, `expect`, `panic`, `todo!` and `unimplemented!` are denied in production
  code; tests may use them.
- A `.rs` file above 500 lines must be split into modules.
- `HashMap` is disallowed: use `BTreeMap` (deterministic output) or an explicit hasher.
- Deterministic output matters: update lists must not depend on enumeration order.
- Profile files (`apps.toml`) and other machine-local state are never committed.
- Project artifacts are written in English; only translated mirrors
  (`README.<lang>.md`, `docs/<lang>/`, `site/i18n/<lang>.mjs`, `site/content/<lang>/`)
  and the GUI/TUI translation catalogs under `locales/<component>/<lang>.json` plus
  `locales/manifest.json` use other languages. See [Localization](localization.md).
- Do not commit `PLAN.md`, `AGENTS.md`, or other working notes.
