# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.33.0

新增跨平台自启动项清单与可逆管理（CLI、TUI 和桌面 GUI），支持按实体分类的标签页，并修复了 Windows 和 Linux 实机验证中发现的问题。

### 新功能

- **自启动项清单（`cpc startup`、TUI 和 GUI）：** 扫描 Windows 的 `Run`/`RunOnce`、启动文件夹、计划任务、服务、驱动、Winlogon、Active Setup、AppInit、IFEO、WMI 订阅和外壳扩展；macOS 的 `launchd` 代理/守护进程、系统扩展、cron 与 `--detailed` BTM 后台项；Linux 的 `systemd` 单元、XDG 自启动与 `--detailed` cron/`rc.local`。
- **可逆操作与隔离区撤销：** 支持停止/启动运行中的条目、通过系统原生开关启用/禁用、带隔离区备份删除（包含 Windows 计划任务 XML 导出及 `cpc undo` 恢复），以及可选清理相关残留和跳转/卸载关联应用。
- **实体分类标签页与本地化标签：** GUI 和 TUI 将启动项分为**全部**、**应用**、**任务与脚本**、**服务**和**扩展**，带实时计数、**全部**视图分组、脚本识别及 en/es/ru/zh 本地化标签。

### 修复

- **Windows 扫描与显示：** 通过 PowerShell `Get-ScheduledTask` 无管理员权限读取计划任务，修复含空格无引号路径误报 `orphaned`，修复按 CP1252 误解码的 UTF-8 服务名称，修复 WMI 绑定序列化、机器级 `StartupFolder` 开关以及 Windows 上 `cpc startup` 参数结构。
- **Linux XDG、cron 与 systemd：** 优先扫描 `~/.config/autostart` 使 `Hidden=true` 覆盖生效，正确解析系统 crontab 的用户列，支持对 `cron:`/`rc-local:` 执行操作，删除 `systemd` 单元时先停止并执行 `daemon-reload`。
