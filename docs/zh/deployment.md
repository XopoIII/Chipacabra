# 部署与无人值守运行

[English](../deployment.md) · [Русский](../ru/deployment.md) · 简体中文

`cpc auto` 是 Task Scheduler、Intune、systemd 等工具的无人值守入口。`cpc sync`/Gist
仍是跨机器同步配置的方式；部署文件保存本机的允许/阻止列表和配置规则。

## 无人值守接口

```sh
cpc auto [--mode notify|auto] [--dry-run] [--silent] [--log <路径>] \
  [--include-list <路径>] [--exclude-list <路径>]
```

- `--mode notify`（默认）只检查并通知；`--mode auto` 安装符合条件的更新并通知结果。
- `--silent` 关闭系统通知和普通标准输出；错误仍输出到标准错误。在 Intune 或 Task
  Scheduler 中请与显式 `--log <路径>` 一起使用。
- `--log <路径>` 把无人值守审计日志追加到固定路径（会自动创建父目录）。未指定时
  在 `<cache>/chipacabra/logs/` 下创建日志，非静默模式下会打印路径。日志记录启动
  头、当前权限、列表路径、每个可用更新的决策与执行上下文、安装结果以及内部批量
  安装日志路径。
- `--dry-run` 运行检查并打印生效的列表文件/模式、`auto = true` 配置规则、当前权限
  以及每个更新的决策/上下文，不安装、不通知、不写快照也不写日志。除来源失败或
  配置无效外退出码为 `0`。
- 退出码：`0` —— 完成（没有更新或所有选中更新成功）；`10` —— `notify` 模式发现
  更新；`1` —— 配置/列表错误、来源失败或至少一个安装失败。Intune 脚本应把 `0` 和
  `10` 都视为成功。

`--dry-run` 输出示例：

```text
mode: auto
privilege: user
include-list: /etc/chipacabra/included_apps.txt (1 pattern(s))
  include: Mozilla*
exclude-list: /etc/chipacabra/excluded_apps.txt (1 pattern(s))
  exclude: Firefox
rules:
  auto 7-Zip (winget/7zip.7zip host) context=user
ALLOW	Mozilla Firefox	Mozilla.Firefox	[winget]	context=user	source=include-list	included by pattern "Mozilla*"
SKIP	7-Zip	7zip.7zip	[winget]	context=elevated	context-unavailable: execution context elevated requires administrator/elevated privileges; current privilege is user
summary: 1 eligible, 2 offered, 0 provider error(s)
```

## 允许与阻止列表

WAU 风格的纯文本列表位于当前配置文件旁边：`included_apps.txt` 和
`excluded_apps.txt`；`--include-list <路径>` 与 `--exclude-list <路径>` 可覆盖路径
（显式指定的文件必须存在）。默认文件不存在时视为空列表。

```text
# included_apps.txt
Mozilla*
7-Zip
*Edge?

# excluded_apps.txt
Mozilla Firefox
```

- 每行一个模式；去除首尾空白，忽略空行和以 `#` 开头的行。
- 匹配不区分大小写且覆盖整个值：`*` 匹配任意字符序列，`?` 匹配单个字符。模式会
  匹配应用显示名称、规范化名称和来源包 id。
- 优先级：(1) 阻止列表命中始终禁止安装，即使 TOML 规则设置了 `auto = true`；
  (2) 否则由匹配的 TOML `auto = true` 规则或允许列表命中放行；(3) 必须通过
  `[policy]` 的冷静期/主版本/安全限制；(4) 执行上下文必须被来源支持且当前进程满足
  要求。其余项目会被跳过并在预览和审计日志中报告。

这些列表适用于 `cpc auto --mode auto` 无人值守运行。`cpc upgrade --auto` 仍是手动的
TOML 驱动命令。

## 执行上下文

配置规则可以通过 `context` 请求执行上下文：

```toml
[[apps]]
name = "7-Zip"
provider = "winget"
id = "7zip.7zip"
auto = true
context = "system"
```

- `user`（省略时的默认值）：以当前用户安装，保持现有来源行为。
- `elevated`：来源必须以管理员/提升权限运行。Windows 需要已提升的进程（例如管理员
  终端或最高权限计划任务）；Linux/macOS 需要 root 或已缓存的 `sudo -n` 授权（交互式
  CLI 批处理可请求一次 `sudo -v`）。
- `system`：来源必须在系统级服务上下文中运行——Windows SYSTEM 或 Unix root。
  Intune 系统脚本和 SYSTEM 计划任务提供该上下文。

支持矩阵：

| 上下文 | 来源 |
| --- | --- |
| `user` | 所有来源 |
| `elevated` | `winget`、`msstore`、`chocolatey`、`macports`、`appstore`、`brew`、`windows-update`、`drivers`、`macos-update`、`linux`、`snap`、`firmware`、`flatpak-runtime` |
| `system` | `winget`、`msstore`、`chocolatey`、`windows-update`、`drivers`、`linux`、`snap`、`firmware`、`flatpak-runtime` |

查找规则上下文时，包 id 精确匹配优先于显示名称匹配。Chipacabra 绝不会静默提权：
`cpc auto` 会把不支持或不可用的上下文报告为带原因和审计日志行的跳过项；手动、TUI
和 GUI 安装会让该项目带明确错误失败。每个批量安装日志都会记录请求的上下文、来源
支持和当前权限。

## Windows 任务计划程序

可编辑模板位于 `configs/deployment/windows-task.xml`。它每天 03:30 以 `SYSTEM` 和
最高权限运行：

```text
cpc.exe --profile "C:\ProgramData\Chipacabra\apps.toml" auto --mode auto --silent --log "C:\ProgramData\Chipacabra\auto.log"
```

按实际路径修改 `Command`、`Arguments`、路径和触发器，然后从管理员提示符注册：

```powershell
schtasks /Create /TN "Chipacabra\AutoUpdate" /XML .\configs\deployment\windows-task.xml /F
```

如需当前用户任务，请修改 XML 中的 `UserId`/`LogonType`。`system` 上下文只能与
SYSTEM 主体一起使用；最高权限管理员任务满足 `elevated`。

## Intune

使用 `configs/deployment/` 中的配对平台脚本：

- `intune-detect.ps1` 在 `cpc.exe` 和审计日志存在时报告合规；请按策略调整路径或
  最后运行时间检查。
- `intune-remediate.ps1` 以 SYSTEM 运行 `cpc auto --mode auto --silent --log ...`，
  并把退出码 `0`/`10` 映射为成功。

将它们作为 Windows 修正脚本（或平台脚本）在 64 位 PowerShell 中部署，并把 **Run this
script using the logged-on credentials** 设为 **No** 以便以 SYSTEM 运行；把 `apps.toml`、
`included_apps.txt` / `excluded_apps.txt` 和 `cpc.exe` 放到配置的
`ProgramData`/`Program Files` 路径。本地验证模板：

```sh
python3 scripts/test_deployment_templates.py
```
