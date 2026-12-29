# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.26.1

修复 `chipacabra-cli` 在 `crates.io` 上的打包问题，使 `cargo install chipacabra-cli` 能够连同全部内置 TUI 语言目录（`en`、`ru`、`zh`、`es`）正常构建，并在 GitHub Releases 与 crates.io 同步发布完整 v0.26 功能。

### 亮点

- **修复 `crates.io` 打包（`chipacabra-cli`）：** 将 TUI JSON 本地化目录与 `manifest.json` 镜像至 `crates/chipacabra-cli/locales/`（由 `scripts/check-locales.mjs` 逐字节校验），确保 `cargo package`、`cargo publish` 和 `cargo install chipacabra-cli` 在所有平台顺利完成。
