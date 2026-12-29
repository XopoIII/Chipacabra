# Contributing to Chipacabra

Chipacabra is a personal-first project built for its maintainer's own machines first.
Issues and pull requests are welcome on a best-effort basis; there is no support promise
or compatibility guarantee for unreleased APIs. Be kind and keep changes focused.

## Reporting issues

- Use the issue templates: **Bug report** or **Feature request**.
- **Never report a security vulnerability in a public issue.** Use the private GitHub
  Security Advisory link on the issue chooser or in [SECURITY.md](SECURITY.md).
- Include the Chipacabra version (`cpc --version` and the GUI version from Settings),
  operating system, component, reproduction steps and `cpc doctor --json` output.
  Remove tokens, credentials, private profile rules and machine-specific paths.

## Development and gates

Read [Building and development](docs/development.md) for requirements, workspace layout
and the full CI gate list. Before opening a pull request, run the same checks locally:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
npm run build --prefix crates/chipacabra-gui/ui
npm run test:coverage --prefix crates/chipacabra-gui/ui
sh scripts/check-english.sh
sh scripts/check-docs.sh
sh scripts/check-links.sh
sh scripts/check-file-size.sh
sh scripts/check-actions.sh
node scripts/check-locales.mjs
node scripts/check-rtl.mjs
```

- Keep project artifacts in English. Translated mirrors live under `README.<lang>.md`,
  `CHANGELOG.<lang>.md`, `docs/<lang>/`, `site/i18n/<lang>.mjs` and `locales/`.
- Update the Russian and Chinese documentation mirrors when an English `docs/*.md` page
  changes, and read [Localization](docs/localization.md) before adding or changing UI
  strings or a language catalog.
- Follow the hard rules in [docs/development.md](docs/development.md): no `unsafe` outside
  the documented modules, no `unwrap`/`expect`/`panic` in production code, `.rs` files at
  most 500 lines, no `HashMap`, deterministic output and never commit `apps.toml`,
  `PLAN.md`, `AGENTS.md` or other machine-local state.
- GUI changes also need `cargo clippy --manifest-path crates/chipacabra-gui/Cargo.toml --all-targets --locked -- -D warnings`,
  `cargo test --manifest-path crates/chipacabra-gui/Cargo.toml --locked` and frontend
  build/coverage checks from [docs/development.md](docs/development.md).

## Packaging, releases and localization pointers

- [Package manager manifests](docs/packaging.md): generated WinGet, Homebrew, Scoop and
  AUR manifests, local generation and validation, and external submission steps.
- [Release checklist](docs/release-checklist.md): version bump, changelog/release notes,
  local dry run, tagging, release verification and the gate for roadmap/comparison notes.
- Run `sh scripts/release-checklist.sh --dry-run` before a release; it validates project
  versions, runs the packaging manifest and deployment template tests, checks community
  files and static documentation/localization/RTL checks without creating a tag.
- [Localization](docs/localization.md): Weblate/Crowdin-compatible catalogs, adding a
  language, fallback and RTL rules.
- Distribution channel submission (WinGet, Homebrew, Scoop, AUR) requires a maintainer
  account and review; do not claim a channel is live in documentation until it is, and
  do not publish a comparison or roadmap note until the distribution channels and P0
  signing/support items are live. Never overstate unimplemented support.

## License

By contributing, you agree that your contributions are dual-licensed under
[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE), matching the rest of the project.
