# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.35.0

将桌面端设置重构为独立全屏标签页，消除删除 macOS 系统自启动服务时的两次密码提示，使触控 ID 覆盖所有 macOS 提权操作，并完成自启动警告的本地化。

### 新功能

- **独立全屏「设置」页与 macOS 触控 ID 置顶：** 设置不再以弹窗形式打开，而是作为完整侧边栏页面展示（`Cmd+,` / `Ctrl+,` / `7`），自动隐藏右侧检查器与多余搜索控件，按**全部**、**常规**、**账户与同步**和**更新与来源**清晰分组。macOS 下**触控 ID**置顶展示于「安全性」分区，带有状态徽章、完全磁盘访问权限入口、一键复制终端命令及状态刷新按钮。
- **macOS 全流程统一触控 ID：** 应用卸载清理、`softwareupdate`、`MacPorts` 与 `.pkg` 安装统一通过 `privilege::run_admin_command` 执行，启用 `/etc/pam.d/sudo_local` 中的 `pam_tid.so` 后全场景支持指纹授权。
- **自启动警告本地化与操作日志：** 自启动扫描警告（含 macOS BTM 详细扫描提示）已支持 `en`/`ru`/`es`/`zh` 本地化，GUI 自启动操作现在同步写入 `OperationLog` 与 `history.json`。

### 修复

- **删除 macOS 系统自启动服务只需一次授权：** 将 `launchctl bootout`、隔离区备份（`cp -p` + 用户 `chown`）与删除合并为单次提权命令，兼顾父目录权限检查并批量删除关联的 root 自启动残留。
- **干净的取消处理与隔离区清理：** 去除 `osascript` 原始错误包装与负数退出码（`-128`），将用户取消统一识别为 `elevation cancelled` 不再报错；`quarantine::Session` 在取消或失败退出时自动移除空隔离区目录。
