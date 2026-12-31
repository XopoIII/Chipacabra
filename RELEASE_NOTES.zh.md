# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.30.1

修复应用内更新 Linux `AppImage` 后首次启动时的宿主命令错误。

### 修复

- **干净的 `AppImage` 重启：**自更新重启现在会在启动新的 `AppImage` 前清除从旧挂载继承的 `APPDIR`、`APPIMAGE`、`LD_LIBRARY_PATH`、`PATH`、`PYTHONPATH`、`XDG_DATA_DIRS` 及其他 `AppImage` 变量。
- **旧挂载清理：**宿主命令（`pacman`、`paru`、`flatpak`、`fwupdmgr`、`pip`、`pipx` 等）现在会移除任何 `.mount_*` 或 `appimage_extracted_*` 目录中的路径，而不仅仅是当前的 `$APPDIR`，避免旧内置库导致 `symbol lookup error` 失败（#12）。
