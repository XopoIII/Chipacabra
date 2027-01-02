# CLI 和 TUI

[English](../cli.md) · [Русский](../ru/cli.md) · 简体中文

`cpc` 二进制来自 `chipacabra-cli` crate。它是 `chipacabra-app`（基于 `chipacabra-core`）之上的轻量前端：扫描、检查、安装、清理、卸载、诊断和设置的行为在 CLI、TUI 和 GUI 中完全一致。

## 命令

```text
cpc [--profile <路径>] <命令>
```

`--profile` 是全局参数。未指定时优先使用当前目录中已存在的 `apps.toml`（保持向后兼容）；否则在所有平台上默认使用 `$XDG_CONFIG_HOME/chipacabra/apps.toml` 或 `~/.config/chipacabra/apps.toml`。主配置文件不存在时视为空配置，配置文件旁边的 `apps.d/*.toml` 片段会按确定顺序合并并提供冲突诊断；参见[配置文件](profile.md#查找片段与变量)。

| 命令 | 作用 |
| --- | --- |
| `cpc` | 打印帮助。 |
| `cpc --version` | 打印版本。 |
| `cpc scan [--json]`（别名 `cpc apps`） | 列出已安装的应用。表格以制表符分隔：名称、版本、来源、详情。`--json` 输出完整清单 JSON。`--unmanaged` 只保留没有来源或配置规则可更新的应用。 |
| `cpc check [--provider <p>]... [--only <id>]... [--exclude <id>]... [--json]` | 运行所有已配置的来源，打印可用更新和待清理残留。过滤器缩小显示的更新和退出码范围；`--json` 以版本化信封输出过滤后的快照。写入 `last-check.json`。有匹配更新时退出码为 10，有来源失败时为 1，否则为 0。 |
| `cpc show <包> [--json]` | 打印某个可用更新的发布详情、执行与验证计划、预检到的阻塞进程、版本依据及更新说明：版本、发布日期、链接、底层命令或下载方式、验证链和说明。文本输出还会显示提供方来源、安装日期和最后更新日期（未记录时显示 `unknown`）；`--json` 输出含 `plan`、`blockers`、`versionEvidence`、`source`、`installDate` 和 `lastUpdated` 的 JSON。 |
| `cpc skip <包> [--until <YYYY-MM-DD or Nd or Nw>] [--days <n>]` | 将当前提供的版本加入规则永久的 `skip` 列表，或加入 `skip_until` 直到指定日期/时长（到结束日期后再次提供）；在启用 Gist 同步时推送配置。`--until` 接受绝对日期 `YYYY-MM-DD` 或相对天数/周数（`7d`、`2w`）；`--days N` 是 `Nd` 的简写。 |
| `cpc unskip <包>` | 清空 `id` 与该包匹配的规则的跳过列表。 |
| `cpc upgrade --id <包> [过滤器] [--dry-run] [--json]` | 先运行 `check`，然后安装包 id 匹配的那个更新（使用 `--dry-run` 时仅打印确切执行与验证计划而不安装）。 |
| `cpc upgrade --all [过滤器] [--yes] [--keep-going\|--stop-on-error] [--dry-run] [--json]` | 先运行 `check`，然后逐个安装所有匹配的可用更新（或使用 `--dry-run` 预览计划）。打印批处理摘要；详见下方选项。 |
| `cpc upgrade --auto [过滤器] [--yes] [--keep-going\|--stop-on-error] [--dry-run] [--json]` | 只安装匹配规则中 `auto = true` 且符合过滤器的更新（或使用 `--dry-run` 预览计划）。 |
| `cpc upgrade --aur-all [--aur-helper <工具>] [--dry-run] [--json]` | 显式的 Arch Linux AUR 操作：为所有过期的 AUR 包运行一次交互式辅助工具会话（`helper -Sua`）。需要交互式终端；非 TTY 运行会以 `interactive-required` 失败。`--dry-run` 预览单条批量辅助命令。 |
| `cpc self-update [--check] [--yes] [--json]` | 检查已签名发布清单中的新版 `cpc`（Windows、macOS 和 Linux），下载 CLI 归档，验证 SHA-256 和 Minisign 签名，并原子替换当前二进制文件。`--check` 只报告是否有更新并在有更新时以 10 退出；非交互安装需要 `--yes`；开发构建会被拒绝。 |
| `cpc auto [--mode notify\|auto] [--dry-run] [--silent] [--log <路径>] [--include-list <路径>] [--exclude-list <路径>]` | 定时运行入口：保存快照，然后通知可用更新（`notify`，默认），或安装允许的更新并通知结果（`auto`）。支持配置文件旁边的纯文本通配符允许/阻止列表、规则的执行上下文、用 `--dry-run` 预览生效规则和上下文，以及带固定审计日志路径的静默部署模式。`notify` 模式有更新时退出码为 `10`，出错时为 `1`；参见[部署与无人值守运行](deployment.md)。 |
| `cpc auth login [--token-stdin]` / `status` / `logout` | 使用 GitHub Device Flow 或从 stdin 读取个人令牌登录，查看账号和 API 配额，或删除已存储的令牌。 |
| `cpc doctor [--fix] [--json]` | 检查解析出的配置文件路径以及已加载、被忽略和冲突的配置文件、生效的网络端点和代理设置、来源工具、GitHub 账号、文件关联（Windows）、缓存、最近快照和定时任务。`--fix` 应用安全的自动修复（缓存目录、默认通知计划、后续检查、macOS 的 `mas`）。有失败项时退出码为 1。 |
| `cpc startup [--advanced] [--detailed] [--json]` / `cpc startup stop\|start\|disable\|enable\|delete <id> [--clean-related] [--json]` | 自启动项清单与可逆操作：Windows 上的注册表 `Run`/`RunOnce`、启动文件夹、计划任务、服务/驱动、Winlogon、Active Setup、AppInit、IFEO、WMI 订阅和外壳扩展；macOS 上的 launchd 代理/守护进程、系统扩展、cron 以及（使用 `--detailed` 时，可能需要管理员权限）BTM 登录/后台项；Linux 上的 systemd 单元、XDG 自启动以及（使用 `--detailed` 时）cron/`rc.local`。`--advanced` 包含高级扩展点与系统/厂商管理的条目；`--json` 输出版本化信封。子命令可停止/启动运行中的条目、使用原生系统开关禁用/启用，或在隔离区备份后删除（`--clean-related` 会一并隔离相关残留；删除服务时会附带警告）。 |
| `cpc leftovers [--json]` | 不运行来源检查，直接扫描并打印清理残留：名称、类型、风险、大小、原因和 id。`--json` 输出完整 JSON 数组。在 Windows 上还包括可执行文件缺失的用户级文件关联 ProgID。 |
| `cpc associations [--json]` | 只读的 Windows 用户级文件关联与失效处理程序 ProgID 报告。绝不修改默认处理程序或 `UserChoice`；失效项只能通过 `cpc clean` 在隔离区中清理并可撤销。`--json` 输出报告。 |
| `cpc clean [--id <id>]... [--all] [--include-review] [--dry-run] [--yes] [--json]`（别名 `cleanup`） | 显示残留清理计划并在确认后把所选项目移入隔离区。未选择时只打印计划；`--all` 选择安全项目，`--include-review` 加入 review 风险项目；显式 `--id` 可在确认后选择任意项目，包括 risky 项。`--all` 永远不会选择 risky 项目（包含文档、数据库、密钥或可执行文件的孤立文件夹）。隔离失败会保留项目。非交互终端需要 `--yes`。 |
| `cpc maintenance [--provider <p>]... [--only <id>]... [--exclude <id>]... [--dry-run] [--yes] [--json]` | 预览并运行来源缓存清理操作（`brew.cleanup`、`npm.cache`、`storage.*`、`chipacabra.logs`、`linux.*`、`flatpak.unused`、WSL 缓存等）。`--id <id>` 仍是 `--only` 的别名。未指定 `--provider` 时预览所有已知来源。 |
| `cpc completions <bash\|zsh\|fish\|powershell>` | 将 shell 补全脚本打印到标准输出（例如 `cpc completions bash > ~/.local/share/bash-completion/completions/cpc`）。 |
| `cpc man` | 将 roff 手册页打印到标准输出（例如 `cpc man > cpc.1`）。 |
| `cpc uninstall <名称\|包\|键> [--leftover <id>]... [--dry-run] [--yes] [--json]` | 检查已安装软件，解析一个应用，显示卸载计划并在确认后删除。macOS 残留可通过 `--leftover` 选择；默认使用计划默认值。在 Linux 上，应用由所属发行版软件包、Flatpak 或 Snap 卸载，`~/.local` 下的用户级桌面条目会移入隔离区。 |
| `cpc quarantine [--json]` | 列出隔离区中的清理操作（id、时间、标签、项目数）。 |
| `cpc orphans [--json]` | 仅列出 `~/Library` 或 Windows `AppData` 下仅供复核的孤立应用数据及证据和大小；`--json` 输出 JSON 数组。 |
| `cpc storage [--path <dir>] [--limit N] [--files <MB>] [--json]` | 显示指定路径（默认为主目录）下最大的目录；使用 `--files` 时还会列出大于指定 MB 的文件；`--json` 以 JSON 输出相同数据。 |
| `cpc export [--format json\|brewfile\|winget] [--output <path>]` | 以确定性方式导出已安装软件和配置规则，用于备份或迁移。`json` 写入 `chipacabra.export.v1` 文档（规则、策略和可移植的已安装标识，不包含 `[network]` 和本地路径）；`brewfile` 写入兼容 `brew bundle` 的 Brewfile；`winget` 从 `winget list` 和 `winget` 规则写入 schema 2.0 包列表。默认输出到标准输出，除非指定 `--output`。 |
| `cpc import --format json\|brewfile\|winget <文件\|-> [--dry-run] [--yes] [--json]` | 解析导出文件，预览新增项、未变化规则、冲突（保留本地定义）和跳过项，确认后把新增项和缺失的策略字段写入主配置文件（非交互终端需 `--yes`）。`--dry-run` 只显示预览；`--json` 输出带 `applied` 和 `plan` 的版本化信封。 |
| `cpc undo [op-id]` | 恢复最近（或指定）的隔离清理操作：放回文件并导入注册表导出。 |
| `cpc history [--json]` | 打印记录的安装/卸载/清理历史（最新的在最后）。 |
| `cpc schedule enable --at HH:MM [--mode notify\|auto]` | 安装当前用户的每日定时任务（macOS LaunchAgent、Windows 任务计划程序或 Linux systemd 用户定时器）。 |
| `cpc schedule disable` / `cpc schedule status` | 删除定时任务 / 查看是否已安装。 |
| `cpc tui` | 打开交互式终端界面，包含 Updates、System、Apps、Cleanup、Maintenance、Activity 和 Doctor 分区。 |
| `cpc sync [--remote <path>] [--gist] [--id <gist-id-or-url>] | 与同步文件夹或私有 GitHub Gist 进行三方合并（不带参数时使用设置中配置的 Gist）。 |
| `cpc learn <名称> [owner/repo]` | 在配置文件中添加或更新 GitHub 规则。不指定仓库时搜索 GitHub 并选择有把握的匹配。 |
| `cpc unlearn <名称> [--provider github\|winget\|msstore]` | 从主配置文件删除已学习的 host 规则（默认提供方为 `github`）。 |
| `cpc open --check \| --package <id> --provider <p> [--print] [--json]` | 在桌面应用中打开 `chipacabra://` deep link：`--check` 打开 Updates 视图并运行检查，`--package` 聚焦一个可用更新。`--print` 仅打印规范 URL 而不启动 GUI；`--json` 打印包含 `url`、`action`（更新还含 `provider`/`package`）的版本化信封。 |

### 选项

- `cpc learn` 会先检查已安装应用自带的 `app-update.yml`（若其中声明 `provider: github` 以及 `owner`/`repo`）；仓库仍会通过 GitHub API 验证，并且只有在当前平台有发布资源后才会保存规则。
- `cpc learn` 还接受 `--asset <子串>`（安装包名称过滤）和 `--silent-args <参数>`（静默安装参数）。显式 `--asset` 保存在当前 `os-arch` 键下的 `assets` 中，不影响其他平台。
- `cpc check`、`cpc upgrade` 和 `cpc maintenance` 支持可重复的 `--provider <p>`、`--only <id>` 和 `--exclude <id>`。`--provider` 限定来源；WSL 更新可使用 `wsl`、`wsl:<distro>` 或 `<provider>:<distro>`。`--only` 保留包 id、操作 id 或来源 id 匹配的更新/操作，`--exclude` 排除匹配项。包含过滤器取交集，`--exclude` 始终优先。在 `cpc check` 中过滤器影响显示的更新和退出码；来源错误仍会报告。
- `cpc upgrade` 需要 `--id`、`--all`、`--auto` 或 `--aur-all` 之一，可组合使用，共享过滤器会缩小选择范围。
- Arch Linux 上的 AUR 更新只能交互进行。来自 `--all` 或 `--id` 的 AUR 行会合并到一次辅助工具调用中（`paru -S ...`、`yay -S ...` 或 `pikaur -S ...`），整个操作使用同一个辅助工具：`--aur-helper <工具>` 覆盖已保存选择，存在多个已安装工具但没有选择时会给出明确错误。与 AUR 行一起选中的仓库更新先运行；如果失败则不启动 AUR 会话。没有 TTY 的宽泛 `--all`/`--auto`（或使用 `--json`）会跳过 AUR 行并给出警告，JSON 中会在 `results` 添加带 `reason: "interactive-required"` 的条目，而显式 AUR 请求会以 `interactive-required` 失败。AUR 更新永远不会用于 `cpc auto` 或计划运行。`--dry-run` 显示一条分组的会话命令，并说明 PKGBUILD 审查发生在辅助工具的交互式终端中，不由 Chipacabra 验证。`--dry-run` 会为每个选中的更新打印确切的底层命令（或直连下载方式）、提权需求与验证链而不执行安装；加上 `--json` 输出结构化 JSON。`--yes`（`-y`）确认提示，包括关闭阻塞进程。批处理默认在失败后继续（`--keep-going`）；`--stop-on-error` 在第一次失败后停止。批处理后 `cpc upgrade` 打印 `summary: <n> succeeded, <n> failed, <n> skipped` 和操作日志路径。`--close-blockers` 会在安装失败时关闭属于该应用的进程并重试一次；在交互式终端中会先询问。在尝试每个条目之前，`cpc upgrade` 还会检测阻塞其文件的进程并只询问一次是否关闭（指定 `--close-blockers` 或 `--yes` 时跳过询问）；拒绝关闭的进程会继续运行并显示恢复提示。文本和 JSON 中的失败条目会包含阻塞进程名称和提示。无人值守的 `cpc auto` 从不自动关闭阻塞进程。GUI 与 TUI 检查器也会在安装前预检阻塞进程，
显示阻塞进程名称与恢复提示并提供关闭后重试（TUI 在尝试受阻后按 `c`）。
- 权限和提权错误会带上按平台的恢复提示：macOS 在系统设置中授予 App Management 或完全磁盘访问权限；Windows 接受 UAC 或以管理员身份从终端运行；Linux 在终端中用 `sudo` 授权或安装 polkit。Linux 上特权的 CLI 批处理（`upgrade`、`maintenance`、`uninstall`）会在第一个特权步骤前只请求一次 `sudo -v`；交互式 `cpc upgrade` 在 Windows 上通过单个 elevated helper 进程和一次 UAC 提示运行机器范围更新，而用户级更新保持直接执行；`cpc auto` 及其他命令的机器范围工作仍需管理员终端或桌面应用。`--allow-publisher-change` 和 `--allow-weaker-evidence` 用于手动确认发布者身份或证据弱于上次已验证版本的安装；自动运行从不接受这些变化。
- 在 TUI 的 Updates 和 System 表格中，按 `S` 可在默认、名称、已安装版本、可用版本、
  提供方、安装日期和最后更新之间循环排序；日期列未知时显示 `-`，检查器会在版本下方
  显示来源信息行。
- 每个 `--json` 命令输出一个版本化信封：`{"schema": "chipacabra.cli.v1", "command": "<命令>", "data": ...}`。`data` 保留各命令自己的结构：例如检查快照、`--dry-run` 计划数组、含 `plan`、`blockers` 和 `versionEvidence` 的 `show` 输出，或含 `selected`、`total`、`succeeded`、`failed`、`skipped`、`cancelled`、`logPath` 以及逐项 `results`（含 `blockers`）的升级批处理摘要。
- `cpc open` 增加 `open` 载荷（`url`、`action`，更新时还有 `provider` 和 `package`）。Deep link 格式、各系统注册方式以及 Raycast/Alfred/Shortcuts 配方见[集成与自动化](integrations.md)。
- 版本依据在快照中记录为 `app.version_source`（`bundle`、`bundle-build`、`registry`、`executable-metadata`、`manager-json`、`winget-list`、`package-manifest`、`system-manager`），`cpc show` 分别报告已安装和可用版本的依据（例如已安装 `bundle`、可用 `appcast`）。macOS App Store 更新在安装后验证已安装应用包的版本；从不会从安装程序读取已安装版本。同一个物理应用会按确定性的来源优先级去重，详见[来源与验证](providers.md#结果合并)。
- 退出码：`cpc check` 使用 `0`（无匹配更新）、`10`（有匹配更新）和 `1`（至少一个来源失败，详情在标准错误）。`cpc self-update --check` 有更新时退出码为 10。`cpc auto` 在 `notify` 模式发现更新时退出 `10`，所有选中的自动更新成功时为 `0`，配置、来源或安装失败时为 `1`。`cpc doctor` 和修改类命令在检查或操作失败时退出码为 1。
- `cpc completions bash|zsh|fish|powershell` 和 `cpc man` 写入标准输出，并将关闭的管道视为成功。
- `cpc schedule enable` 会把配置文件和可执行文件解析为绝对路径，并每天在指定本地时间运行 `<cpc> --profile <路径> auto --mode <模式>`。任务以当前用户身份运行，不需要管理员权限。`cpc auto` 使用与普通检查相同的 `GITHUB_TOKEN`/`GH_TOKEN` 环境变量。在 Linux 上，计划任务是 systemd 用户定时器（`chipacabra.timer`），需要可用的 `systemctl --user` 会话。
- 在 Linux 上，特权包管理器操作通过 `sudo`（在终端完成一次交互式 `sudo -v` 授权后）或 `pkexec` 执行；Chipacabra 本身从不以 root 运行，非交互运行需要已缓存的 sudo 凭据或 polkit。
- `cpc history` 输出以制表符分隔的行：Unix 时间戳、操作（`install`、`uninstall`、`cleanup`）、`ok`/`failed`、名称、详情。历史保存在 `<cache>/chipacabra/history.json`（最近 200 条）。
- `cpc clean`、`cpc maintenance` 和 `cpc uninstall` 将数据输出到标准输出，进度和警告输出到标准错误。`--dry-run` 只打印计划；非 TTY 环境下修改系统需要 `--yes`。三者都支持 `--json`。

## 导出与导入

`cpc export` 和 `cpc import` 用于迁移和备份；`cpc sync` 与 Gist 仍是主要的配置传输方式。导出顺序确定且不包含时间戳。

```sh
cpc export --format json --output chipacabra-backup.json
cpc export --format brewfile > Brewfile
cpc export --format winget --output packages.json
cpc import --format json chipacabra-backup.json --dry-run
cpc import --format json chipacabra-backup.json --yes
cpc import --format winget packages.json --yes --json
```

- `json`（`chipacabra.export.v1`）包含配置规则和 `[policy]`，以及可移植的已安装软件摘要：名称、版本、来源和标识（cask、formula、bundle id、App Store id、winget id 等）。不包含本机的 `[network]` 设置、安装路径或其他本地路径。导入会恢复缺失的规则和未设置的策略字段；不同的本地规则或策略值会保留并报告为冲突。
- `brewfile` 从已安装的 Homebrew/App Store 元数据和 `brew`/`appstore` 规则生成 `tap`、`brew`、`cask` 和 `mas` 行。导入把 `brew` 和 `cask` 行映射为 `source = "formula"` 或 `source = "cask"` 的 `brew` 规则，把 `mas` 行映射为 `appstore` 规则，并把 `tap` 行作为说明展示，因为 tap 由 Homebrew 自身管理。
- `winget` 从 `winget list` 条目和 `winget` 配置规则写入兼容 `winget export`/`winget import` 的 schema 2.0 包列表。导入把 `winget` 和 `msstore` 来源映射为规则，能匹配时使用已安装应用的显示名称，否则回退到 winget 显示名称或包 id；无效 id 和未知来源会被跳过并报告。
- 导入会验证每条规则（名称和 id 非空、来源已知），去除完全相同的重复项，并且绝不会静默应用规则：它会显示预览并要求确认（非交互终端需 `--yes`）。只写入主 `apps.toml`，不会修改 `apps.d/*.toml` 片段。如启用同步，可运行 `cpc sync` 发布导入的配置。

## `check` 的输出

每个更新一行，以制表符分隔：

```text
7-Zip	24.09 -> 26.02	7zip.7zip	[winget]
ripgrep	14.1.0 -> 14.1.1	BurntSushi/ripgrep	[github]
curl	8.5.0-1 -> 8.5.0-2	curl	[wsl:Ubuntu]
```

- 来源列为 `[provider]`，WSL2 发行版内的软件包为 `[wsl:<distro>]`。Linux 主机软件包使用 `[linux]`、`[flatpak]` 或 `[snap]`。
- 同一次扫描发现的残留以 `leftover<TAB>名称<TAB>类型<TAB>详情` 打印，`类型` 为 `app`（孤立的卸载条目）、`shortcut`（损坏的 `.lnk`）、`wsl-config`/`wsl-orphan`（WSL 残留）、`linux-config`（已移除但遗留配置文件的 Linux 包）、`linux-orphan`（孤立的 Linux 依赖）、`autostart`（指向不存在程序的 LaunchAgent/Run 值）或 `orphan-data`（仅审查的 macOS 孤立应用数据）。
- 来源错误以 `error: ...` 输出到标准错误；某条规则失败不会隐藏其他规则发现的更新。只要有来源失败，`check` 就以非零状态退出。
- 没有可用更新时，`check` 打印 `everything is up to date`。

`upgrade` 对每个条目打印 `upgrading <名称> (<包>)`，然后打印 `done: <包>` 或 `failed: <名称> (<包>): <错误>`，随后打印 `summary: <n> succeeded, <n> failed, <n> skipped`；创建了日志文件时还会打印 `log: <路径>`。使用 `--json` 时只输出版本化批处理摘要信封。

## TUI

`cpc tui` 通过 `chipacabra-app` 在工作线程中执行检查和修改操作，并通过共享通道报告进度。启动时会立即从本地缓存恢复界面，同时在后台并行扫描主机应用、系统更新、WSL2（Windows）与自启动项；后台检查或安装期间仍可自由切换分区并查看右侧检查器（顶部显示紧凑的非阻塞进度条）。在宽终端下采用与桌面 GUI 一致的自适应三栏布局：左侧导航栏（实时计数）、中间工作区（工具栏与操作栏）以及右侧实时检查器（按 `I` 切换，包含自动预检阻塞进程、OSV 安全通告、配置规则标记和执行计划）。在窄终端（`80x24`+）下自动切换为紧凑顶部标签并隐藏次要日期/作用域列。默认启用鼠标点击与滚轮滚动，可在设置中开关。点击覆盖侧栏、标签、行、复选框、过滤/排序徽章、横幅以及所有弹窗列表与底部按钮；滚轮可滚动列表、检查器和打开的弹窗；点击非破坏性弹窗外部可将其关闭。

主要分区：`Updates`、`System`、`Apps`、`Startup`、`Cleanup`（残留项 + 缓存维护）、`Activity`。`Startup` 标签页在首次打开时延迟扫描；按 `v` 切换高级/系统条目，按 `D` 运行详细扫描（可能需要管理员权限）。`System` 显示操作系统更新（Windows Update 与驱动、macOS `softwareupdate`、Linux 发行版软件包与固件、Flatpak 运行时）；系统更新可以安装，但不能跳过或卸载；已安装/已暂存、仅等待重启的更新会标记为 `等待重启`，不可选中或重复安装。使用 `1`–`6` 或 `Tab` / `Shift+Tab` 切换；在任意位置均可打开 `Doctor`（`d`）、`Settings`（`s`）、`Quarantine / Undo`（`z`）、会话日志（`L`）和帮助（`?`）。

| 按键 | 动作 |
| --- | --- |
| `1`–`6`、`Tab`、`Shift+Tab` | 切换主要分区（后台检查或安装期间也可用）。 |
| `[`/`]` 或 `Left`/`Right` | 切换 Apps（`All`/`Up to date`/`WSL2` 或 Linux 上的 `System`/`No source`）、Startup（`全部`/`应用`/`任务与脚本`/`服务`/`扩展`）和 Cleanup（`Leftovers`/`Source cleanup`）子标签。 |
| `Up`/`Down` 或 `k`/`j` | 移动光标。 |
| `J`/`K` | 滚动右侧检查器面板。 |
| `PageUp`/`PageDown`、`Home`/`G` | 跳转 10 行或首行/末行（表格与弹窗均支持）。 |
| `Space` / `a` | 切换当前行 / 全部可见可选项（Cleanup 中不选 risky 项）。 |
| `/` 或 `Ctrl+K` | 实时搜索过滤（`Enter` 应用，`Ctrl+U` 清空，`Ctrl+W` 删词，`Esc` 清除）。 |
| `p` / `g` / `S` | 打开分类多选来源过滤弹窗（`p`）/ 切换平铺或按来源分组（`g`）/ 循环切换排序（`S`）。 |
| `u` | Updates / System：安装选中或当前更新（或整个 WSL2 发行版）。Cleanup：清理残留 / 运行维护。绝不执行卸载。 |
| `i` | Updates：打开定时跳过弹窗（7 天 / 30 天 / 永久）或恢复已跳过的更新（System 更新不可跳过）。 |
| `x` / `X` | 通过卸载预览弹窗卸载所选或当前应用（含可卸载的无来源应用）（`x`）/ 删除配置中已学习的来源规则（`X`）。 |
| `n` / `Enter` | 查看详情 / 发布说明 / 折叠分组 / 为无来源应用查找更新来源 / 在缓存维护中查看并单独清理路径。 |
| `o` / `e` / `y` | 在浏览器打开链接 / 在文件管理器显示安装或日志路径 / 复制 CLI 升级命令（OSC 52）。 |
| `r` / `R` | 刷新当前分区 / 重试失败的更新。 |
| `d` / `s` / `z` | 打开环境诊断（`f` 自动修复）、设置（检查更新、主题、图标颜色、语言、鼠标、忽略来源、macOS Touch ID、GitHub、支持逐条冲突解决的 Gist 同步、可自定义 `HH:MM` 时间的计划任务）或隔离区撤销选择器。 |
| `U` | 打开 cpc 自更新弹窗（启动时自动检查，有新版本时显示横幅和侧栏操作）。 |
| `I` / `L` / `?` | 切换检查器 / 切换会话日志 / 快捷键帮助。 |
| `Esc` / `c` | 清除过滤、关闭弹窗、取消运行中的检查或操作，或关闭阻塞进程并重试。 |
| `q` / `Ctrl-C` | 退出；等待当前修改操作结束。 |

设置（`s`）支持切换 `Terminal (ANSI)`（默认）、`One Dark` 和 `One Light` 主题，选择像素吉祥物**图标颜色**（`自动（单色）`、`薄荷绿`、`珊瑚橙`、`电光蓝`——在侧栏以及 `cpc` / `cpc doctor` 横幅中以 Unicode 半块像素绘制，并与桌面 GUI 共享），选择界面语言（`System`、`English`、`Русский`、`简体中文`、`Español`），开关鼠标支持，登录 GitHub（OAuth Device Flow 或 PAT），管理私有 Gist 配置同步、启用或禁用每日计划任务，以及检查 `cpc` 更新。自更新弹窗（`U` 或设置中的“检查更新”）验证已签名发布清单，带进度下载归档并安装新的 `cpc` 二进制文件；重启 `cpc` 后使用新版本。TUI 启动时也会检查一次更新，有新版本时显示非阻塞横幅。

每个修改操作都会把操作日志写入 `<cache>/chipacabra/logs/operations-<时间戳>-<pid>.log`，每行带经过秒数前缀；退出时 TUI 会打印日志路径。

## 本地状态和后台运行

- `<cache>/chipacabra/last-check.json` —— 最近一次检查的快照（更新、残留、错误字符串、无来源应用）。由 `check`、`upgrade`、`auto`、TUI 和 GUI 写入。
- `<cache>/chipacabra/trust.json` —— 直接下载更新的有界发布者/证据基线（签名者标识、证据标志、已验证版本）。
- `<cache>/chipacabra/history.json` —— 有上限的操作历史，供 `cpc history` 读取，GUI 启动时加载到 Activity 列表。
- `<cache>/chipacabra/logs/` —— 每次运行的操作日志。
- `<cache>/chipacabra/quarantine/<op-id>/` —— 清理/卸载移除的文件、删除注册表值的 `.reg` 导出和 `manifest.json`。超过 7 天或总共超过 512 MB 的条目会自动清理。`cpc undo` 恢复最近一次（或按 id）操作；`cpc leftovers` 显示每个条目的检测原因、大致大小和风险（`safe`、`review`、`risky`）。
- 定时运行：`cpc schedule enable --at 03:30 --mode notify`（默认）只检查并在有更新时发送系统通知。`--mode auto` 还会安装由 `auto = true` 规则或 `included_apps.txt` 允许列表放行（受 `excluded_apps.txt` 阻止）的更新，正常验证签名/SHA；失败项记录到历史和日志，其余继续。在 Linux 上任务是 systemd 用户定时器，通知在可用时通过 `notify-send` 发送。
- 无人值守列表、规则中的 `context = "user"|"elevated"|"system"`、静默退出码、日志以及 Task Scheduler/Intune 模板见[部署与无人值守运行](deployment.md)。

## GitHub 认证

`cpc auth login` 通过内置的 Chipacabra OAuth 应用启动 GitHub Device Flow（开发时可用
`CHIPACABRA_GITHUB_CLIENT_ID` 覆盖公开 client id），打印一次性代码、打开浏览器并等待确认。
`printf %s "$TOKEN" | cpc auth login --token-stdin` 改为验证 personal access
token。令牌保存在 macOS Keychain 或 Windows 凭据管理器中；其他系统（包括 Linux）保存到权限为 `0600` 的 `<cache>/chipacabra/github-token`。
`GITHUB_TOKEN` 和 `GH_TOKEN` 仍可作为环境变量后备。令牌用于搜索、发布和后续 Gist
同步，绝不会写入 `apps.toml`、日志或诊断。`cpc auth status` 显示登录名、令牌来源和
API 剩余配额和重置时间；`cpc auth logout` 删除已存储的令牌。Device Flow 的 OAuth App 注册见[开发文档](development.md#github-oauth-app)。

## `learn`

`cpc learn "Krita"` 在 GitHub 上搜索（`in:name,description`，按星标数优先）。对于 `AmneziaVPN` 这类驼峰名称，还会尝试拆分单词的查询和仅名称查询；评分考虑规范化名称、驼峰分词、仓库所有者与发布者的匹配、可执行文件元数据和描述。只有分数至少为 55 且领先第二名至少 20 时才自动选择匹配；否则列出最多五个候选（含星标、语言、描述和最后推送日期），并要求提供 GitHub 链接或 `owner/repo`。

`cpc learn "Krita" KDE/krita --asset=-setup.exe` 和 `cpc learn "AmneziaVPN" https://github.com/amnezia-vpn/amnezia-client/` 会直接写入规则；支持末尾斜杠、`.git`、发布页面链接和 `github.com/...` 链接。对已有规则执行 learn 时会合并：未提供的 `--asset` 或 `--silent-args` 保留旧值，而 `pin` 和 `sha256` 始终保留。`--asset` 会按当前平台写入 `assets`。配置文件保存到主配置文件路径（显式 `--profile`、本地 `./apps.toml` 或默认 XDG 路径；不会重写片段文件）。

`cpc unlearn "<名称>"` 删除已学习的 host 规则（`--provider winget` 或 `msstore` 用于包管理器规则）。若应用不再被其他提供方或规则覆盖，下次检查会重新显示为 **No source**。桌面 GUI 在 **Add source** 前显示匹配置信度、仓库/资源预览和验证方案；来源对话框中的 **Remove rule** 与 Inspector 中的 **Remove source rule** 可撤销已学习的来源。

## 缓存和日志

- Windows：`%LOCALAPPDATA%\chipacabra-cache\`
- macOS：`~/Library/Caches/chipacabra/`
- Linux：`$XDG_CACHE_HOME/chipacabra/` 或 `~/.cache/chipacabra/`

其中：`logs/` 存放操作日志，`github/` 存放带 ETag 缓存的 GitHub API 响应，`appstore/` 存放 iTunes 查询响应，`sparkle/` 存放缓存的 appcast。缓存未命中或写入失败只会多发一次请求。

## 示例

```sh
cpc scan --json | jq '.[] | select(.name | test("krita"; "i"))'
cpc check
cpc upgrade --id KDE/krita
cpc --profile ~/dotfiles/apps.toml tui
```
