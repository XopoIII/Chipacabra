# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.26.1

Fixes `crates.io` packaging for `chipacabra-cli` so `cargo install chipacabra-cli` builds cleanly with all bundled TUI locale catalogs (`en`, `ru`, `zh`, `es`), shipping the full v0.26 feature set across GitHub Releases and crates.io.

### Highlights

- **Working `crates.io` packaging (`chipacabra-cli`):** Mirrors the TUI JSON locale catalogs and manifest inside `crates/chipacabra-cli/locales/` (enforced byte-for-byte by `scripts/check-locales.mjs`) so `cargo package` / `cargo publish` and `cargo install chipacabra-cli` succeed on every platform.
