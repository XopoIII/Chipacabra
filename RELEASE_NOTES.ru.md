# Примечания к релизу

[English](RELEASE_NOTES.md) · Русский · [简体中文](RELEASE_NOTES.zh.md)

## Chipacabra v0.26.1

Исправляет упаковку `chipacabra-cli` для `crates.io`, чтобы `cargo install chipacabra-cli` чисто собирался со всеми встроенными каталогами локализации TUI (`en`, `ru`, `zh`, `es`), публикуя весь набор возможностей v0.26 одновременно в GitHub Releases и на crates.io.

### Главное

- **Корректная публикация на `crates.io` (`chipacabra-cli`):** каталоги локализации TUI и `manifest.json` зеркалируются внутрь `crates/chipacabra-cli/locales/` (с побайтовой проверкой в `scripts/check-locales.mjs`), поэтому `cargo package` / `cargo publish` и `cargo install chipacabra-cli` работают на всех платформах.
