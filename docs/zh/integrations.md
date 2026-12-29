# 集成与自动化

[English](../integrations.md) · [Русский](../ru/integrations.md) · 中文

Chipacabra 提供稳定的 CLI JSON 契约、`chipacabra://` deep link 以及小型辅助命令
`cpc open`，让 Raycast、Alfred、Shortcuts 或 Task Scheduler 等启动器无需解析界面文本即可
查询更新并在桌面应用中打开指定条目。

## 机器可读 JSON

每个带 `--json` 的命令都会向标准输出写入一个信封：

```json
{
  "schema": "chipacabra.cli.v1",
  "command": "check",
  "data": {}
}
```

- `schema` 是版本化契约（`chipacabra.cli.v1`）；新增字段保持版本，破坏性变更需要新版本。
- `command` 是子命令名（`scan`、`check`、`show`、`upgrade`、`open`、`self-update`、
  `doctor`、`leftovers`、`clean`、`maintenance`、`uninstall`、`orphans`、`quarantine`、
  `history`、`storage`、`import`）。
- `data` 是命令载荷，顺序确定。`check` 包含快照字段 `updates`、`skipped`、`leftovers`、
  `errors`、`unmanaged`、`security`、`warnings` 和 `checked_at`；每个更新包含 `provider`、
  `package`、`available`、`app.name`、`app.version`、`source` 和 `origin`。
- 错误输出到标准错误；退出码稳定：`0` 成功，`10` 有可用更新（`check`、
  `self-update --check`、`auto --mode notify`）或需要确认，`1` 提供方/操作失败。

示例：

```sh
cpc check --json | jq -r '.data.updates[] | [.app.name, .app.version // "?", .available, .provider, .package] | @tsv'
```

```powershell
$check = cpc check --json | ConvertFrom-Json
$check.data.updates | Select-Object @{n='Name';e={$_.app.name}}, provider, package, available
```

## Deep link

桌面应用注册 `chipacabra` URL 方案：

| URL | 动作 |
| --- | --- |
| `chipacabra://check` | 显示窗口，切换到 **Updates** 并运行一次新检查。 |
| `chipacabra://update/<provider>/<package>` | 显示窗口并聚焦匹配的更新（包括已跳过的更新）。若上次结果中还没有该更新，应用会先运行检查，出现后自动聚焦。 |

- `<provider>` 是 JSON 中的提供方 id（`winget`、`msstore`、`brew`、`github`、`npm`、
  `cargo`、`linux`、`flatpak`、`snap` 等），会规范化为小写。
- `<package>` 是 JSON 中的包 id 或仓库；保留斜杠（`github` 的 `owner/repo` 可直接使用），
  空格、`%`、`#`、`?` 等保留字符使用百分号编码（如 `crate+tool` 写作 `crate%2Btool`）。
- 未知方案/动作、无效提供方或空/纯空白包 id 会被忽略；畸形链接不会触发特权操作。
- 链接通过 Tauri deep-link 插件与 single-instance 插件传递：应用隐藏时打开链接会显示并聚焦
  已有窗口，而不是启动第二个实例。方案注册仅针对当前用户，不新增特权面：
  - **Windows**：NSIS 安装程序写入 `HKCU\Software\Classes\chipacabra`；运行时也会为解压/开发
    运行注册方案。
  - **macOS**：应用包为 `chipacabra` 声明 `CFBundleURLTypes`；Launch Services 将链接交给已安装
    的应用包。
  - **Linux**：`.deb`/`.rpm`/AppImage/桌面条目声明 `MimeType=x-scheme-handler/chipacabra;`；
    应用启动时注册每用户的 `*-handler.desktop` 和 `xdg-mime` 默认值（运行时路径需要
    `xdg-mime`）。

`cpc open` 为脚本构造并打开这些链接：

```sh
cpc open --check                       # chipacabra://check
cpc open --package Discord.Discord --provider winget
cpc open --package owner/repo --provider github --print   # 仅打印 URL
cpc open --check --json               # command=open 的 chipacabra.cli.v1 信封
```

`--print` 只打印规范 URL 而不启动 GUI；`--json` 打印版本化信封，包含 `url`、`action`，更新
链接还包含 `provider` 和 `package`。辅助命令通过平台 URL 打开器（`cmd /C start`、`open`、
`xdg-open`）启动，不进行 shell 插值。

手动检查：

- Windows：`Start-Process "chipacabra://check"` 或 `cpc open --check`。
- macOS：`open "chipacabra://check"` 或 `cpc open --check`。
- Linux：`xdg-open "chipacabra://check"` 或 `cpc open --check`。

## Raycast

保存为 Raycast Script Command（`chmod +x`）：

```bash
#!/bin/bash
# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Chipacabra Updates
# @raycast.mode fullOutput
# Optional parameters:
# @raycast.argument1 { "type": "text", "placeholder": "Filter (optional)" }
set -euo pipefail
filter="${1:-}"
cpc check --json | jq -r --arg q "$filter" '
  .data.updates[]
  | select(($q == "") or (.app.name | ascii_downcase | contains($q | ascii_downcase)))
  | "\(.app.name)\t\(.app.version // "?") -> \(.available)\t\(.provider)\t\(.package)"'
```

```bash
#!/bin/bash
# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Open Chipacabra Update
# @raycast.mode silent
# @raycast.argument1 { "type": "text", "placeholder": "provider" }
# @raycast.argument2 { "type": "text", "placeholder": "package" }
cpc open --package "$2" --provider "$1"
```

第三个脚本使用 `cpc open --check` 打开应用并运行检查。

## Alfred

Script Filter workflow 可从 `cpc check --json` 输出 Alfred JSON：

```bash
#!/bin/bash
query="{query}"
cpc check --json | jq --arg q "$query" '{
  items: [
    .data.updates[]
    | select(($q == "") or (.app.name | ascii_downcase | contains($q | ascii_downcase)))
    | {
        title: .app.name,
        subtitle: "\(.app.version // "?") -> \(.available) [\(.provider)]",
        arg: "\(.provider)\t\(.package)"
      }
  ]
}'
```

连接到 Run Script 动作：

```bash
#!/bin/bash
provider="${1%%$'\t'*}"
package="${1#*$'\t'}"
cpc open --package "$package" --provider "$provider"
```

两个配方需要 `jq`（Windows 上可改用 PowerShell `ConvertFrom-Json`），所有更新选择逻辑都留在
`cpc check --json` 中。

## 托盘与菜单栏一致性

桌面应用在 Windows、macOS 和 Linux 上保持相同的托盘/菜单栏行为：

- 左键单击托盘/菜单栏图标会显示、恢复并聚焦窗口。
- 所有平台的菜单都包含 **Open Chipacabra**、**Check for updates (N)** 和
  **Quit Chipacabra**；计数与待更新数量一致。
- 计数始终显示在菜单项文本中，macOS/Linux 面板显示为图标标题，Windows 显示为托盘工具提示；
  macOS 在需要时使用模板图像。
- 关闭窗口会隐藏到托盘/菜单栏；**Quit Chipacabra** 退出应用。
- Deep link 和托盘检查共享同一单实例与窗口聚焦路径，均不需要管理员权限。

## 配方与测试

JSON 信封、deep link 解析/格式化、`cpc open` 参数校验以及 GUI deep link 处理（检查、指定更新、
已跳过更新、延迟检查与畸形链接）均由 core 与 GUI 前端的自动测试覆盖。提供方执行仍委托给
`cpc`，因此配方在 Windows、macOS 与 Linux 上行为一致；唯一的系统差异是上面记录的 URL 打开方式
与方案注册。
