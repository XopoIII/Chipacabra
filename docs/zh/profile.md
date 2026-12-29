# 配置文件 (`apps.toml`)

[English](../profile.md) · [Русский](../ru/profile.md) · 简体中文

配置文件是本机状态：它列出应用的显式规则，永远不会提交到仓库。默认配置文件按以下顺序解析：`--profile` 指定的路径、当前目录中已存在的 `apps.toml`，然后是 `$XDG_CONFIG_HOME/chipacabra/apps.toml` 或 `~/.config/chipacabra/apps.toml`（相对路径的 `XDG_CONFIG_HOME` 会被忽略，符合 XDG 基准目录规范）。此规则适用于 Windows、macOS 和 Linux；GUI 使用相同顺序。活动配置文件旁边的 `apps.d/*.toml` 片段文件会合并到其中。

从别人仓库拿到的配置文件是可执行输入：请像对待代码一样对待它。

## 结构

```toml
schema = 2

[[apps]]
name = "7-Zip"
provider = "winget"
id = "7zip.7zip"

[[apps]]
name = "ripgrep"
provider = "github"
id = "BurntSushi/ripgrep"
asset = "-x86_64-pc-windows-msvc.zip"
silent_args = "/S"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[[apps]]
name = "Krita"
provider = "winget"
id = "KDE.Krita"
skip = ["6.0.0"]
skip_until = { "6.0.1" = "2026-01-15" }
auto = true

[[apps]]
name = "gopls"
provider = "github"
id = "golang/tools"
distro = "Ubuntu"
asset = "linux-amd64.tar.gz"
silent_args = "/usr/local"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
```

| 字段 | 必填 | 含义 |
| --- | --- | --- |
| `name` | 是 | 已安装应用的显示名称，与 `scan` 输出一致（或 WSL 发行版内的包名）。按规范化名称匹配。 |
| `provider` | 是 | 来源标识：`winget`、`msstore` 或 `github`。其他来源（`wsl`、`linux`、`flatpak`、`snap`、`brew`、`appstore`、`sparkle`）和语言生态（`npm`、`nvm`、`cargo`、`pip`、`pipx`、`gem`、`go`）无需配置规则。 |
| `id` | 是 | 来源特定的标识：winget 包 id、Microsoft Store 产品 id，或 GitHub 的 `owner/repo`。 |
| `source` | 否 | 可选的来源子类型，例如从 Brewfile 导入的 Homebrew 规则的 `cask` 或 `formula`。 |
| `context` | 否 | 可选的安装执行上下文：`user`（默认）、`elevated` 或 `system`；来源不支持或权限不足时会明确失败，不会静默提权。参见[部署与无人值守运行](deployment.md#执行上下文)。 |
| `pin` | 否 | 固定的版本。设置后该规则的更新会被跳过。 |
| `asset` | 否 | GitHub 发布包名称的子串，例如 `-setup.exe`。 |
| `assets` | 否 | 按平台覆盖的映射，例如 `assets = { "macos-aarch64" = "macos-arm64", "windows-x86_64" = "win-x64.exe" }`。查找顺序为 `os-arch`、`os`，最后是旧的 `asset`。 |
| `silent_args` | 否 | 传给安装程序的静默安装参数；按 Windows 引号规则拆分。对于 WSL 归档，这是解压目录（默认 `/usr/local`）；在 Linux 主机上归档解压到 `silent_args` 或 `~/.local/opt/<名称>`；对于 `.sh` 资源，这是脚本参数。 |
| `sha256` | 否 | 下载文件的预期 SHA-256，十六进制或带 `sha256:` 前缀。除非 GitHub 发布资源摘要，否则 Linux 主机和 WSL 安装都必须提供。 |
| `skip` | 否 | 永久跳过的已提供版本，直到出现其他版本；按版本比较（`v1.0` 等于 `1.0`）。 |
| `skip_until` | 否 | 跳过已提供版本直到 `YYYY-MM-DD` 日期（内联表，例如 `{ "6.0.1" = "2026-01-15" }`）；到该日期后再次提供。过期条目会被忽略。 |
| `major_only` | 否 | 可选的 `true`/`false` 覆盖全局 `[policy] major_only` 过滤器。启用后只提供 major 版本更新；被隐藏的更新仍显示在 Skipped 分区，恢复其中一个会把该规则设为 `false`。 |
| `auto` | 否 | `true` 允许无人值守运行（`cpc upgrade --auto`、`cpc auto --mode auto`）安装该规则的更新。默认 `false`。 |
| `distro` | 否 | GitHub Releases 规则针对的 WSL 发行版；省略时表示主机（Windows、macOS 或 Linux）。 |

规则由 `name` + `provider` + `distro` 标识；保存相同的组合会替换原规则。配置文件写入 `schema = 2`。没有该字段的旧配置按 schema 1 处理并在加载时迁移；现有 `pin` 和永久 `skip` 列表会保留。不支持的新 schema 版本和无效的 `skip_until` 日期会明确报错。同步时 `skip` 列表取并集，临时跳过对同一版本保留较晚的结束日期，`major_only` 和 `auto` 按普通字段合并（真实冲突会报告）。带注释的示例配置见 [`configs/apps.example.toml`](../../configs/apps.example.toml)。

## 查找、片段与变量

- 片段文件位于活动配置文件旁边的 `apps.d/*.toml`（例如默认配置文件的 `~/.config/chipacabra/apps.d/`，或本地 `apps.toml` 的 `./apps.d/`）。在读入主配置文件后，按文件名升序读取片段。
- 如果相同 `name` + `provider` + `distro` 的规则出现在多个文件中，保留第一个定义（主配置文件优先，其次是文件名更早的片段），忽略后续定义。`[policy]` 按字段分别合并；值冲突时保留第一个定义。冲突不会被悄悄忽略：`cpc doctor` 会列出涉及的文件和被忽略的定义。
- 只加载普通 `*.toml` 文件。`apps.d` 中的隐藏文件、子目录和其他扩展名会被忽略，`cpc doctor` 会连同解析出的配置路径和按顺序加载的文件一起显示。
- 主配置文件和片段中的字符串值可以用 `${NAME}` 引用环境变量（例如 `asset = "${CHIPACABRA_ASSET}"` 或 `silent_args = "/D=${INSTALL_DIR}"`）。展开只执行一次；未定义的变量或格式错误的 `${...}` 会报错并指出变量名、字段路径（例如 `apps[0].id`）和文件路径。其他 `$` 文本保持原样。
- 修改规则的操作（`cpc learn`、`skip`/`unskip` 以及 GUI/TUI 操作）写入主配置文件；片段文件永远不会被重写。`cpc sync` 只同步主配置文件，因此片段保持为本机局部配置。

## 网络、代理与镜像

可选的顶层 `[network]` 表用于按生态系统配置镜像和端点。配置加载时会校验这些值；无效值会以 `network.<字段>` 报错，而不会悄悄回退到公共端点。端点必须使用 `https://`（仅 loopback 主机允许明文 `http://`），不能包含凭据、查询或片段。

```toml
[network]
github_api = "https://github.example.com/api/v3"  # GitHub Enterprise / API 镜像
npm_registry = "https://registry.example.com"     # 作为 npm_config_registry 传给 npm
pip_index = "https://pypi.example.com/simple"     # 作为 PIP_INDEX_URL 传给 pip/pipx
pypi_json = "https://pypi.example.com/pypi"       # pipx 直接元数据查询
cargo_registry = "https://crates.example.com/api/v1" # 兼容 crates.io 的元数据 API
go_proxy = "https://goproxy.example.com"          # 作为 GOPROXY 传给 Go 更新
osv_api = "https://osv.example.com"               # OSV 漏洞查询 API 基址
```

| 字段 | 默认值 | 使用者 |
| --- | --- | --- |
| `github_api` | `https://api.github.com` | GitHub Releases/get、`learn` 搜索、Gist 同步、doctor 登录检查 |
| `npm_registry` | 未设置（npm 配置） | `npm outdated`、`npm install -g` |
| `pip_index` | 未设置（pip 配置） | `pip list --outdated`、`pip install`、`pipx upgrade` |
| `pypi_json` | `https://pypi.org/pypi` | pipx 直接版本元数据查询 |
| `cargo_registry` | `https://crates.io/api/v1` | 兼容 crates.io 的版本检查 |
| `go_proxy` | `https://proxy.golang.org` | 版本检查与 `go install` 的 `GOPROXY` |
| `osv_api` | `https://api.osv.dev` | OSV 批量查询端点（`/v1/querybatch`） |

- HTTP 客户端遵循 `HTTPS_PROXY`、`HTTP_PROXY`、`ALL_PROXY`、`NO_PROXY` 及其小写变体；Windows 上未设置代理环境变量时使用当前用户的系统代理。`cpc doctor` 不会打印代理凭据。
- 未设置 npm/pip/Go 镜像字段时，不会改动管理器自己的配置，因此私有 `.npmrc`、pip 配置、Cargo registry 替换和 Git 凭据仍然可用。设置 `npm_registry`/`pip_index`/`go_proxy` 时，配置值会显式传给对应命令。
- `cargo_registry` 只改变用于检查更新的兼容 crates.io 的元数据端点。crate 安装使用 Cargo 自身的 registry 配置，Chipacabra 不会自动更新从私有或 git 来源安装的 crate（它们会显示为由其来源管理）。
- `cpc doctor`（**Package sources**）列出从本机配置发现的自定义 Homebrew tap、Scoop bucket 和 npm/pip/Cargo 注册表。npm/pip 条目标记为受支持，因为这些工具会读取自身配置；Cargo 自定义注册表和 `crates-io` 替换标记为不支持，直到通过 `[network] cargo_registry` 配置兼容端点。
- `[network]` 是本机配置，不会通过 `cpc sync` 或 Gist 同步。WSL2 内的生态系统命令使用发行版内部配置，而不是主机的 `[network]` 表。

## 超时与重试

可选的顶层 `[timeouts]` 表覆盖命令和 HTTP 超时预算，并为只读检查命令的超时启用重试。
与 `[network]` 一样，它是本机配置，不会同步。

```toml
[timeouts]
check_seconds = 120      # 只读提供方检查命令（默认按提供方）
install_seconds = 900    # 更新/安装命令（默认按提供方）
http_seconds = 60        # 单次 HTTP 请求（默认按客户端）
retries = 1              # 检查超时重试次数，0-3（默认 0）
```

- 单位为秒；`0` 会被拒绝，大于 86400 的值无效。
- `check_seconds` 覆盖只读检查的提供方默认超时；`install_seconds` 覆盖更新/安装命令的默认超时；`http_seconds` 应用于通过共享网络代理创建的所有 HTTP 客户端。
- `retries` 仅适用于只读检查超时，绝不用于安装或其他修改操作；每次尝试使用相同超时预算。挂起命令会连同进程树一起终止，错误会报告命令、超时预算和尝试次数。
- 独立提供方检查通过有界工作池（最多四个工作线程）运行，结果顺序确定；共享包管理器通过按管理器的锁串行化。不会启动后台轮询循环。

## 自动更新策略

可选的顶层 `[policy]` 仅控制 `auto = true` 的无人值守安装；手动 `cpc upgrade --all`/`--id` 和 GUI 选择不受限制。

```toml
[policy]
auto_cooldown_days = 7         # 省略或 0 表示关闭
auto_major_upgrades = false    # 省略保持旧行为（允许自动 major 升级）
major_only = true              # 仅提供 major 版本更新（可选）
security_advisories = true     # 可选启用 OSV 公告查询
```

- `auto_cooldown_days`：当发布日期已知时（GitHub Releases、winget、Microsoft Store、Mac App Store、Windows 驱动和 Sparkle），自动运行会跳过早于该天数的新版本。修复已知公告且未引入新公告的安全更新，以及 Sparkle 重要更新，可绕过冷却期。
- `auto_major_upgrades = false`：不会自动安装新的 major 版本（仍可手动安装）；版本未知时保持旧行为。
- `major_only = true`：全局只提供 major 版本更新。被隐藏的更新保留在 Skipped 分区，可通过规则的 `major_only = false` 恢复；当已安装或提供的 major 版本未知时也会隐藏。系统更新忽略该过滤器。
- Sparkle appcast 还会为自动运行提供 `minimumAutoupdateVersion` 和分阶段发布延迟；重要更新只绕过冷却/分阶段限制。
- 缺少发布日期时按旧行为允许，而不是安全保证。

## 规则如何生效

- **`winget`**：带 `pin` 的规则会让该包 id 从 `check` 中隐藏；匹配时不区分大小写。发现的更新来自 `winget upgrade`；显式规则还会通过 `winget show` 检查包 id，从而映射未在该表中列出的已安装应用。
- **`msstore`**：显式规则会把已安装应用映射到 Microsoft Store 产品 id；最新兼容包版本来自公开的 Microsoft Store 显示目录（失败时回退到 `winget show --source msstore`），并通过 `winget install --source msstore` 安装更新。
- **`github`**：只有当至少有一条 `provider = "github"` 的规则时才会运行。规则的 `name` 必须匹配已安装的应用；带 `pin` 的规则被跳过。发布版本与已安装版本比较，当版本更新或已安装版本未知时选择最新发布。没有 `distro` 的规则针对主机；带有 `distro = "<名称>"` 的规则针对该 WSL 发行版内已安装的生态包。
- **`brew`**：`brew outdated --json=v2 --greedy` 中固定的 formula 和 cask 会被跳过；cask 按紧凑名称与扫描到的 `.app` 包匹配。
- **任何来源**：`skip` 永久隐藏列出的版本，`skip_until` 仅隐藏版本到 `YYYY-MM-DD` 日期（不含该日期，到该日期后再次提供），按规则名称或包 id 匹配。`cpc skip <包>`（临时跳过可用 `--until YYYY-MM-DD`、`--until 7d`/`2w` 或 `--days N`）、TUI 跳过键和 GUI 跳过对话框（永久、7 或 30 天）都会更新这些列表；`cpc unskip <包>` 会清空它们。同步时 skip 列表取并集，同一版本的临时跳过保留较晚的结束日期。
- **仅 major 过滤器**：`[policy] major_only = true` 或规则 `major_only = true` 会隐藏未提升首位数字 major 的更新；规则值覆盖全局策略。这些更新保留在 Skipped 分区，恢复其中一个会把该规则设为 `major_only = false`。`pin` 规则和管理器的固定（`brew pin`、`choco pin`、带 `pin` 的 winget 规则）仍然有效，不会被跳过或过滤操作覆盖。
- **无人值守运行**：`auto = true` 表示该规则可在 `cpc upgrade --auto` 和 `cpc auto --mode auto` 中无需询问地安装。任何来源都适用（对自动发现的来源，添加匹配 `name` 或 `id` 的规则）；没有 `auto` 的规则永远不会自动安装；仍会执行正常的签名验证和 skip 规则。

## 安装包选择与验证

对于 GitHub 发布，来源只保留当前平台的安装包（Windows 上 `.exe`/`.msi`；macOS 上 `.dmg`/`.pkg`/`.zip`；Linux 上为 Linux 软件包和归档）。如果 `assets` 中有当前 `os-arch` 或 `os` 的条目，就用它的子串选择安装包；否则使用旧的 `asset`。没有模式时优先当前 CPU 架构（`arm64`/`aarch64` 或 `x64`/`x86_64`，接受 universal 构建），然后按通常的 MSI、macOS 归档或 Linux 软件包顺序选择。因此同步的规则可以同时包含 Windows、macOS 和 Linux 的安装包。对于带有 `distro` 的规则，除非显式 `asset`/`assets` 模式匹配其他文件，否则使用 Linux 包和归档（`.deb`、`.rpm`、`.tar.gz`/`.tgz`/`.tar.xz`、`.zip`、`.AppImage`、`.sh`）。Linux 主机和 WSL 安装都必须提供 SHA-256（规则的 `sha256` 或 GitHub 资源摘要）。在 Linux 主机上，`.deb`/`.rpm` 包通过发行版管理器以管理员权限安装，AppImage、归档、`.sh` 安装程序和二进制文件安装到 `~/.local`；在 WSL 内资源以 root 身份安装，详见 [WSL2 更新](wsl.md)。普通 Linux 发行版没有平台签名校验，因此校验和是信任基础。SHA-256 来自规则中的 `sha256` 或 GitHub 发布的包摘要；只有匹配时才会运行安装程序。在 Windows 和 macOS 上文件之后还必须通过平台签名验证才能执行；在 Linux 上强制 SHA-256 就是信任基础——见 [安全与信任](security.md)。

## 多机同步

`cpc sync --remote <路径>` 将本地配置与同步文件夹中的副本合并（iCloud Drive、OneDrive、Dropbox、Syncthing 或 git checkout）。`cpc sync --gist`（或 `--id <id或URL>`）改用私有 GitHub Gist：首次运行会查找包含 `chipacabra-apps.toml` 文件且描述为 `chipacabra profile` 的现有 Gist，没有则创建。GUI 设置面板可以启用、关联、立即同步或断开同一个 Gist；启用同步后，GUI/CLI/TUI 会在检查前拉取，并在 `learn` 后推送。需要令牌具有 `gist` scope。

## `learn` 与合并

`cpc learn <名称> [owner/repo]` 写入一条 GitHub 规则。如果已存在同名同来源的规则，`learn` 会合并：未提供的 `--asset` 或 `--silent-args` 保留原值，`pin` 和 `sha256` 始终保留。显式 `--asset`（或 GUI 安装包选择器）保存在当前 `os-arch` 键下的 `assets` 中，不影响其他平台；自动选择不会固定安装包。不指定仓库参数时，`learn` 搜索 GitHub，只在匹配有把握且无歧义时才自动接受；否则列出候选并要求 `owner/repo`。`cpc unlearn <名称> [--provider github|winget|msstore]` 从主配置文件删除已学习的 host 规则；GUI 来源选择器在保存前显示置信度、仓库/安装包预览和验证方案，**Remove rule** / **Remove source rule** 可在配置文件中撤销规则。见 [CLI 和 TUI](cli.md#learn)。
