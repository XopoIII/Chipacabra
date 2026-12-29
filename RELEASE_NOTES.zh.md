# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.26.1

修复 `chipacabra-cli` 在 `crates.io` 上的打包问题，使 `cargo install chipacabra-cli` 能够连同全部内置 TUI 语言目录（`en`、`ru`、`zh`、`es`）正常构建，并在 GitHub Releases 与 crates.io 同步发布完整 v0.26 功能。

### 亮点

- **修复 `crates.io` 打包（`chipacabra-cli`）：** 将 TUI JSON 本地化目录与 `manifest.json` 镜像至 `crates/chipacabra-cli/locales/`（由 `scripts/check-locales.mjs` 逐字节校验），确保 `cargo package`、`cargo publish` 和 `cargo install chipacabra-cli` 在所有平台顺利完成。

## Chipacabra v0.26.0

新增交互式 Arch Linux AUR 支持（`paru`/`yay`/`pikaur`）、确定性导出/导入与无人值守部署、`chipacabra://` deep link、自定义软件源发现、定时跳过与带超时的有界并发检查、阻塞进程预检与 Windows 单次 UAC 升级、原生 macOS 通知、西班牙语界面与社区本地化管线，以及包管理器发布清单。

### 亮点

- **交互式 Arch Linux AUR 支持（#9）：** 通过已安装的 `paru`、`yay` 或 `pikaur` 在 System 分区与 `pacman` 并列检查 AUR 更新（显示来源、版本、VCS `devel` 标记、通过缓存 AUR RPC 分类 AUR/本地/未知外部包，并遵守 `IgnorePkg`/`IgnoreGroup`）。所选 AUR 包在仓库更新后合并为一次交互式调用（`<helper> -S ...`），提供单独的 **更新全部 AUR** 操作（`cpc upgrade --aur-all`）、桌面 GUI 内嵌 xterm.js PTY 终端（支持 Linux AppImage 主机环境隔离与早期输出缓冲），并严格拒绝 root 或无人值守运行。
- **更快速可靠的检查与版本策略：** 独立提供方在有界确定性工作池中并发运行，配备按管理器锁与可选 `[timeouts]`。新增 `skip_until` 定时跳过（`cpc skip --until 7d`、GUI 7/30 天/永久选项）、`major_only` 策略、更新列表排序、GUI/TUI 检查器中的安装日期与来源证据、阻塞进程预检与关闭重试，以及 Windows 上机器范围 `cpc upgrade` 的单次 UAC 提权。
- **自定义源、deep link 与 CLI 体验：** 在 `cpc doctor` 中发现 Homebrew 自定义 tap（`brew_tap`）、Scoop bucket（`scoop_bucket`）与本机 npm/pip/Cargo 注册表；升级 `cpc learn` 的 GUI 预览与撤销流程（`cpc unlearn`）；新增 `chipacabra://check`、`chipacabra://update/<provider>/<package>` 与 `cpc open`，以及 `cpc export`/`cpc import`、`cpc completions`/`cpc man`、共享过滤器、XDG `apps.toml` + `apps.d/`、`[network]`/`[mirrors]` 代理与无人值守名单和执行上下文。
- **原生 macOS 通知、西班牙语界面与打包清单：** 打包的 `Chipacabra.app` 通过 `UNUserNotificationCenter`（及供 CLI/计划任务调用的 `--notify`）显示带 Chipacabra 图标的原生通知；GUI/TUI 字符串迁移至 `locales/` 下的 Weblate/Crowdin 兼容 JSON 目录，新增西班牙语（`es`）界面与 RTL 安全布局；发布附带确定性 WinGet/Homebrew/Scoop/AUR 清单（`chipacabra-packaging.tar.gz`）、`SIGNING.txt` 及条件化签名/公证钩子。

## Chipacabra v0.25.1

防止 Chipacabra 通过 PATH 扫描运行或卸载自身，将 Windows 缓存和状态移出安装目录，并新增 Alpine WSL 的 `apk` 支持以及更清晰的未管理应用处理。

### 亮点

- **更安全的 PATH 扫描与自我保护：** 独立 CLI 发现不再探测卸载程序、安装程序、更新程序、崩溃辅助程序，以及名称含 Chipacabra 或位于其安装目录内的文件；也拒绝从运行中的 Chipacabra 卸载自身。Windows 自更新和安装脚本以 `/UPDATE` 模式运行 NSIS 安装程序，旧目录清理会比较规范化路径。
- **独立的 Windows 缓存目录与迁移：** 状态、历史、隔离区、日志和默认配置已从 `%LOCALAPPDATA%\chipacabra`（与 `%LOCALAPPDATA%\Chipacabra` 应用安装目录冲突）迁移到 `%LOCALAPPDATA%\chipacabra-cache`，首次启动时自动迁移已知现有数据。
- **Alpine WSL `apk` 支持：** 通过 `apk version -l '<'` 发现和检查 Alpine 发行版，通过 `apk --no-interactive upgrade` 更新、`apk --no-interactive del` 卸载，并提供 `apk cache clean` 清理操作；主机上的 Alpine Linux 由 `linux` 提供器支持。
- **改进未管理应用解析：** cargo 安装的可执行文件映射到 cargo 包，并跳过 WinGet/rustup 重复项；内置 GitHub 源覆盖 Kimi Code、chai 和 fd（支持标签前缀）；Chipacabra、Edge 和 AppX 包被识别为自管理；可在 GUI 中卸载可移除的未管理应用；Windows Update 为重复 KB 条目显示版本标签。

## Chipacabra v0.24.7

在应用保持打开期间每天检查一次 Chipacabra 桌面应用与 `cpc` CLI 的更新，不扫描已安装应用。

### 亮点

- **后台每日自更新检查：** 当桌面应用保持打开（包括隐藏到托盘）时，后台监视器每小时唤醒一次并每 24 小时检查一次 Chipacabra 桌面应用和 `cpc` CLI 的新版本。侧栏更新按钮会刷新，并为每个新发现的版本显示一次系统通知。

## Chipacabra v0.24.6

修复应用报告带厂商后缀的版本而 winget 认为版本相同时的虚假 winget 更新提示。

### 亮点

- **消除 FFmpeg / winget 规则的虚假更新：** 显式 winget 配置规则现在从 `winget list --id <id> --exact` 读取已安装版本，并优先于应用或 CLI 报告的版本。Gyan FFmpeg 的 `9.1-full_build-www.gyan.dev` 会被识别为 winget 已报告的同一版本 `9.1`，不再重复提示更新。

## Chipacabra v0.24.5

修复独立 CLI 卸载后仍残留二进制文件的问题，并让 Windows 快捷方式图标刷新为所选吉祥物颜色而不是停留在旧缓存图标。

### 亮点

- **CLI 工具真正卸载：** 卸载 Claude Code 等独立 CLI 时只删除其可执行文件（移入隔离区可撤销），而不是报告移除 0 个路径并保留应用及其更新行；macOS 卸载计划也会列出可执行文件。
- **Windows 快捷方式图标刷新：** 开始菜单、桌面和固定任务栏快捷方式会重写为生成的匹配颜色 ICO，更新卸载项的 `DisplayIcon`，并触发资源管理器图标通知和 `ie4uinit -show`，在更新及颜色/主题变更后替换旧的缓存方块图标。
- **Linux 启动器缓存刷新：** 更改吉祥物颜色时重写用户 hicolor 启动器 PNG 并刷新图标缓存。

## Chipacabra v0.24.4

修复更新对话框的双重滚动条，按系统语言本地化发行说明，并让 Windows/Linux 图标和吉祥物颜色符合 Windows 11 原生规范。

### 亮点

- **更新对话框单一滚动条：** 发行说明不再拥有嵌套滚动区域，整个对话框统一滚动。
- **系统语言发行说明：** 俄语和中文系统从 `latest.json` 读取翻译后的 `notesRu` / `notesZh` 发行说明，其他语言回退到英文。
- **Windows 11 风格图标：** Windows/Linux 标准应用图标改为透明背景和更大的吉祥物，而不是深色底板，并重新生成了内置 PNG/ICO 资源。
- **所有图标使用所选颜色：** 吉祥物颜色和主题设置现在还会更新 Windows 开始菜单、桌面和固定任务栏快捷方式图标（生成的多尺寸 `.ico`）以及可写的 Linux 用户启动器图标，同时保留实时更新的托盘、窗口、Dock 和侧边栏图标。

## Chipacabra v0.24.3

修复了将无关二进制误识别为 Antigravity CLI 的内置 CLI 检测问题，并让 Windows/Linux 任务栏图标与其他原生应用图标大小一致。

### 亮点

- **消除虚假的 Antigravity CLI 更新：** 内置 CLI 来源现在按可执行文件名（`agy`、`codex`、`claude`、`opencode`）而不是显示名称匹配。第三方 `antigravity.exe`（Antigravity Client）会显示为普通 CLI，不再收到会覆盖它的 `agy` 更新；直接安装 `agy` 也会拒绝替换非 `agy` 目标。
- **更新后开始菜单名称首字母大写：** Windows 开始菜单和桌面快捷方式会在安装和更新时重新创建为 `Chipacabra.lnk`，迁移旧的小写 `chipacabra.lnk` 快捷方式；`install.ps1` 不再在清理旧名称时删除刷新后的快捷方式。
- **更大的任务栏/窗口吉祥物图标：** Windows 和 Linux 的标准应用图标底板中的吉祥物现已填满底板，与其他已打开程序在任务栏中的视觉大小一致，并重新生成了 PNG/ICO 资源。

## Chipacabra v0.24.2

修复当前运行的应用本身没有新版本时，TUI 和 GUI 头部仍显示多余自更新提示的问题。

### 主要变化

- **消除 TUI 重复版本号：** 顶部品牌栏更新徽章仅在 `cpc` 本身存在更高版本时显示，避免独立桌面端落后时出现两个相同版本号。
- **更安静的 GUI 头部图标：** 静默启动检查期间不再闪烁加载图标，且在目标版本与当前版本一致时保持隐藏。

## Chipacabra v0.24.1

修复 Linux `.AppImage` 在 Arch Linux 等较新发行版上的子进程环境污染、Ubuntu 22.04/Debian 上 Unix 超时终止进程组的严重缺陷、`pipx` 错误报告以及 AppImageHub 目录兼容性。

### 主要变化

- **Linux `.AppImage` 环境隔离（#7）：** 桌面 `.AppImage` 启动的外部命令（`pacman`、`flatpak`、`fwupdmgr`、`pip`、`pipx`、`xdg-open` 等）现在会在清理掉 `$APPDIR` 相关的 `LD_LIBRARY_PATH`、`PYTHONHOME`、`PYTHONPATH`、`PATH`、`XDG_DATA_DIRS` 和 GTK/GIO 变量后运行，避免在比 Ubuntu 22.04 更新的发行版上出现 `symbol lookup error` 和 Python 启动崩溃。
- **安全的 Unix 超时终止：** 修复 `kill -KILL -- -<pid>`（并保护 `pid > 1`），防止 Ubuntu 22.04/Debian 的 `procps-ng` 在子命令超时时将负 PGID 误解析为 `kill(0)` 或 `kill(-1)`。
- **更准确的 `pipx` 报错与 AppImageHub 命名：** `pipx list` 在解析 JSON 前先检查命令退出状态；发布的 AppImage 资源重命名为 `Chipacabra-x86_64.AppImage`（`v0.24.0` 的应用内更新会通过 `latest.json` 无缝迁移）。

## Chipacabra v0.24.0

在 GUI 和 TUI 的图标与版本号旁新增统一的一键全量更新按钮，并在每次更新前展示透明的执行与验证计划。

### 主要变化

- **顶部更新图标与一键全量自更新（GUI 与 TUI）：** 检测到新版本时，桌面 GUI 和 TUI 都会在品牌图标、名称和版本号旁显示紧凑的更新图标。点击即可打开更新弹窗，在 macOS、Windows 和 Linux（独立包、`.deb`、`.AppImage`）上一键同时更新桌面应用与 `cpc` CLI/TUI，完成后自动重启进入新版本。
- **完整的 `cpc self-update`：** `cpc self-update` 默认同步更新已安装的桌面 GUI 和 `cpc`（可使用 `--cli-only` 仅更新 CLI）。
- **执行与验证计划：** CLI（`cpc upgrade --dry-run`）、TUI 检查器和 GUI 检查器现在会在执行更新前清楚展示更新机制、命令、权限需求及签名校验步骤。

## Chipacabra v0.23.5

新增支持应用内更新与 `zsync` 增量更新的官方 Linux x86_64 `.AppImage` 发布包，并修复 Linux 上 `.deb` 包的应用内自更新。

### 主要变化

- **带自动更新的官方 Linux `.AppImage`（#3）：** 每个版本现在都会发布 `chipacabra-gui-x86_64-unknown-linux-gnu.AppImage`（基于 `ubuntu-22.04` / glibc 2.35 构建，兼容 Ubuntu 22.04+、Debian 12+、Mint 21+、Fedora、Arch 等发行版）及 `chipacabra-gui-x86_64-unknown-linux-gnu.AppImage.zsync`。应用内更新通过 `tauri-plugin-updater`（`latest.json`）校验 Minisign 签名后原子替换 `.AppImage` 并重启；Gear Lever、AppImageUpdate 等外部 AppImage 管理器也可通过内嵌的 `gh-releases-zsync` 元数据进行增量更新。
- **修复 Linux `.deb` 应用内更新：** `.deb` 安装包现在通过 `tauri-plugin-updater`（`latest.json` 中的 `linux-x86_64-deb`，调用 `pkexec dpkg -i`）完成签名更新，而通过 `install.sh` 安装的独立归档继续使用已签名的 `chipacabra-release.json`。

## Chipacabra v0.23.4

修复 macOS `.dmg` 镜像中 `Applications` 符号链接导致的安装失败、Homebrew 多 keg 版本识别问题，并优化系统更新重启提示。

### 主要变化

- **macOS DMG 符号链接修复：** `.dmg`/`.zip` 安装器查找 `.app` 时不再跟随符号链接（例如 `Applications -> /Applications`），避免 Sparkle/GitHub 更新时 `ditto` 报错。
- **准确的 Homebrew formula 版本：** Cellar 中保留多个旧 keg 时，现在优先显示当前激活的 `linked_keg`（或最新 keg），不再误报旧版本。
- **更清晰的重启提示：** 尚未安装的系统更新现在显示**“安装后需重启”**并在详情面板说明不会自动重启，与已准备就绪的**“等待重启”**状态明确区分。

## Chipacabra v0.23.3

修复 macOS/Linux 上探测 CLI 版本及执行提供程序命令时的子进程超时死锁问题。

### 主要变化

- **Unix 进程组超时清理：** 子进程现在运行在独立进程组（`process_group(0)`）中，超时或取消时会终止整个进程树（`kill -KILL -<pgid>`），不再因孤儿进程占用管道而卡死。

## Chipacabra v0.23.2

支持 HTML/Markdown/纯文本发布说明渲染，并优化更新列表多徽章行的版本号换行。

### 主要变化

- **富文本发布说明：** Sparkle HTML、转义 HTML、GitHub Markdown 与纯文本发布说明现在可在 GUI Inspector 中安全美观地渲染，并在 TUI 和 `cpc show` 中以清晰文本显示。
- **多标签行清晰显示版本号：** 当一行包含多个徽章（如 `macOS 更新`、`大版本`、`等待重启`）时，版本号会整齐换行而不再被截断。
- **CI 修复：** 修复 Windows 测试编译中的 Unix 专用导入告警。

## Chipacabra v0.23.1

修复 macOS 上 Codex CLI (`codex`)、Antigravity CLI (`agy`)、Claude Code (`claude`) 和 OpenCode 的 CLI 更新检测与安装。

### 主要变化

- **开箱即用的 CLI 更新：** `codex`、`agy`（通过官方清单与 SHA-512 校验）、`claude` 和 `opencode` 无需手动添加 GitHub 规则即可自动出现在**更新**和**已是最新**列表中。
- **安全的跨平台 CLI 安装：** GitHub CLI 资产选择严格匹配系统、架构、命令名与压缩格式；版本化目录安装的 Codex 和 Claude Code 委托其内置 `update` 命令完成升级。
- **更干净、更快速的 macOS CLI 扫描：** 过滤 `.app` 符号链接、`/Library/*`、Cryptex、Rokit、RubyGems 包装脚本及辅助/备份文件，对 `PATH` 同名命令去重并并行探测版本，同时为从 Finder 启动的 GUI 补充 `~/.opencode/bin` 和 `~/.claude/{bin,local}`。
- **安装脚本与测试修复：** 修复 `install.sh` 的 `shellcheck` 告警与 APFS 下 `CHIPACABRA_APP_DIR` 尾部斜杠处理，补充 CLI/GUI 的 `CLI Tool` 标签，并隔离 `chipacabra-app` 测试不受本地 Gist 同步影响。

## Chipacabra v0.23.0

Chipacabra 命名、标准安装程序与快捷方式、统一 TUI 图标以及 CLI/AI 助手更新。

### 主要变化

- **全面使用 Chipacabra：** 产品、应用包、快捷方式、窗口、托盘、TUI/CLI 横幅和文档均使用 **Chipacabra** 名称；仓库链接指向 `Xopoiii/Chipacabra`。
- **标准安装体验：** macOS 发布 DMG，并通过管理员提示将 `Chipacabra.app` 安装到 `/Applications`，注册 Launch Services 并配置 zsh 的 `PATH`；Windows NSIS 始终创建桌面和开始菜单快捷方式，设置图标与元数据，`install.ps1` 会修复快捷方式并迁移旧安装。
- **CLI 工具与 AI 助手：** 发现 `PATH` 和用户 bin 目录中的独立可执行文件（Codex CLI、Claude Code、Gemini CLI、Antigravity CLI 及任何其他 CLI），并显示在应用/更新列表中；独立 GitHub 更新要求 SHA-256 并原子替换二进制。提供程序命令获得补充的 `PATH`，因此从 Finder 启动 GUI 也能找到 Homebrew/npm 工具。
- **统一 TUI 图标：** 用一套 ASCII 单宽度图标替换混合宽度的表情符号，设置图标与标签对齐。

## Chipacabra v0.22.0

全新像素风 Chupacabra 吉祥物，并支持在 GUI、TUI、托盘和 CLI 中切换图标颜色。

### 主要更新

- **像素风 Chupacabra 吉祥物：** 统一的 `13x12` 像素矩阵按各平台规范生成清晰的桌面应用图标（macOS `.icns` `824/1024` 圆角矩形，Windows/Linux `.ico` 与 PNG `896/1024`）、GUI 与文档站点 SVG，以及终端半块像素图。
- **全局可选图标颜色：** 在 GUI 或 TUI 设置中切换 `自动`（跟随明暗主题的单色）、`薄荷绿`、`珊瑚橙` 或 `电光蓝`，实时同步更新 GUI 侧栏、macOS 程序坞与菜单栏、Windows/Linux 托盘与窗口图标、TUI 侧栏及 CLI 横幅。
- **终端像素渲染：** `cpc tui`、`cpc` 和 `cpc doctor` 直接在终端中以真彩色、16 色 ANSI 或单色半块字符绘制吉祥物。
- **等待重启的系统更新：** 已暂存的 macOS 更新、标记了 `RebootRequired` 的 Windows Update 以及等待重启的 Linux `fwupd` 固件在 GUI、TUI 和 CLI 中都会明确显示**等待重启**，不可勾选并防止重复安装。

## Chipacabra v0.21.0

并发清理和卸载，不再阻塞不相关的更新。

### 主要更新

- 更新、卸载和清理期间仍可使用标签页、选择、筛选器和 Inspector。
- 更新批次运行时可以删除不相关的应用和残留项。
- 服务器端资源声明保护队列中的每个更新、重叠路径、共享包管理器和独占操作，并返回明确的冲突错误。

### 重要

- 涉及同一应用、同一路径、同一包管理器/缓存或全局系统状态的操作仍会等待当前操作完成。
- 破坏性操作会在后端再次校验，避免过期的界面状态绕过保护。

## Chipacabra v0.20.1

修复 macOS 系统更新、Ruby gem 和 Homebrew 失败检测的补丁版本。

### 修复

- macOS 系统更新现在显示已安装的 macOS 或 Safari 版本，并接受包含不换行空格的 `softwareupdate` 标签，因此可以从 Chipacabra 安装 macOS 更新。
- Ruby 默认 gem 现在可正确解析，`bundler` 达到所提供版本后不再被报告为失败。
- Homebrew 升级失败现在包含 stdout 诊断，链接错误会显示冲突文件。

## Chipacabra v0.20.0

系统更新分区、启动时自更新以及更新的依赖。

### 亮点

- **System 分区：** TUI 和桌面 GUI 中新增独立的顶级 **System** 标签，列出操作系统更新：Windows Update（系统更新和驱动）、macOS `softwareupdate`、Linux 发行版软件包与固件（`fwupd`）以及 Flatpak 运行时。系统更新可以安装，但不能跳过或卸载。
- **自更新：** TUI 在启动时检查 `cpc` 更新，并提供带进度的自更新弹窗（`U` 或设置）。桌面应用在启动时检查更新，显示带下载进度的横幅，可在设置中更新已安装的 `cpc` CLI，并在 Linux 上通过已签名发布清单自更新。
- **Linux 自更新：** `cpc self-update` 现在支持 Linux；已签名清单包含 Linux CLI 和桌面应用资源。
- **依赖：** 两个 workspace 的 Rust 依赖以及桌面 GUI 的 npm 包已更新到最新版本。

### 重要

- 部分操作系统更新安装后需要重启；Chipacabra 从不自动重启机器。
- Windows Update 和 `softwareupdate` 安装可能需要数分钟且没有分步进度。

## Chipacabra v0.19.1

包含 CI 和测试修复的补丁版本；用户可见行为未改变。

### 修复

- 修复残留代码中的 Linux clippy 和测试（`leftovers/assess.rs`、`leftovers/orphans.rs`）。
- Windows self-update 归档测试现在使用预期的二进制文件名（`self_update/archive.rs`）。
- macOS arm64 CI 现在在 `macos-15` 上运行。
- 更新 GUI 开发工具，覆盖存在漏洞的 `parse5` 依赖。

### 重要

- 未改变用户可见行为。本版本在 v0.19.0 之后基于通过检查的 `main` 重新构建。

## Chipacabra v0.19.0

已签名自更新、发布者连续性、更安全的清理、更新策略和漏洞公告查询。

### 主要更新

- **已签名自更新：** `cpc self-update` 检查经 Minisign 签名的发布清单，验证归档 SHA-256 和 `--version` 冒烟测试后原子替换 CLI。桌面应用可在设置中通过已签名的 Tauri updater 检查并安装更新。
- **发布者连续性：** 下载的安装程序和包会与已安装应用的发布者标识及本地信任账本（`trust.json`）比对；发布者变更或加密证据变弱会被拒绝，除非用 `--allow-publisher-change` / `--allow-weaker-evidence` 手动确认。
- **更安全的清理：** 隔离或注册表导出失败时会保留原项目而不是永久删除；包含文档、数据库或嵌套可执行文件的孤立文件夹标记为 `risky`，绝不会被批量选中；忽略符号链接。
- **更新策略：** 可选的 `[policy]` 支持 `auto_cooldown_days`、`auto_major_upgrades` 和 `security_advisories`；Sparkle appcast 解析支持 critical 更新、最低自动更新版本、发布日期和分阶段发布。
- **OSV 公告：** 启用 `security_advisories = true` 时，过时的生态包会在 OSV.dev 上比较；`cpc show` 报告已修复、仍存在和新引入的公告，自动安装可为纯安全修复绕过冷却期。
- **来源学习：** `learn` 从内置 `app-update.yml` 读取 `provider: github` 提示，验证仓库并要求当前平台有兼容的发布资源。
- **更快检查：** 独立的 GitHub 规则和 Sparkle 源使用并行获取，并保持确定性的结果顺序。

### 重要

- 桌面应用在 macOS 上仍为 ad-hoc 签名、Windows 上未签名，因此 Gatekeeper 和 SmartScreen 仍可能警告；更新签名独立于操作系统代码签名进行验证。
- OSV 查询为显式选项，启用时会将精确的包名/版本发送到 `osv.dev`。
- 现有配置文件在未设置新的 `[policy]` 选项时保持旧行为。
- CLI 清单签名私钥保存在 GitHub Actions secret 中；丢失后将无法更新已安装的副本。


## Chipacabra v0.18.0

Linux 支持版本。

### 亮点

- Linux 主机支持：XDG 桌面条目扫描器、Flatpak 和 Snap 清单、在单独的 **系统软件包**
  分类中显示 `apt`、`dnf`、`pacman` 和 `zypper` 系统包、语言生态以及强制
  SHA-256 校验的 GitHub Releases。
- Linux 来源通过发行版管理器安装 `.deb`/`.rpm`，AppImage、归档、`.sh` 安装程序和
  二进制文件安装到 `~/.local`。Chipacabra 从不以 root 运行：特权命令通过 `sudo`
  （终端授权后）或 `pkexec` 执行。
- Linux 残留清理、缓存维护操作、`cpc doctor` 检查、用于 `cpc schedule` 的 systemd
  用户定时器、TUI 的 **系统** 标签页和桌面 GUI。
- GitHub Releases 现在发布 Linux x64 CLI、GUI 归档和 `.deb`，`scripts/install.sh`
  也支持 Linux。

### 重要

- Linux 没有针对下载的 GitHub 资源的平台签名校验，因此需要匹配的 SHA-256；发行版
  软件包依赖其仓库签名。
- macOS 应用只有 ad-hoc 签名，Windows 安装程序未代码签名或公证，因此 Gatekeeper 和
  SmartScreen 可能会警告。安装程序不会自动更新任何内容。
