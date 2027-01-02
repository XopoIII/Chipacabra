# 更新日志

[English](CHANGELOG.md) · [Русский](CHANGELOG.ru.md) · 简体中文

All notable changes to chipacabra, from the first public release. Releases are tagged in
git; the latest published release notes are also in [English](RELEASE_NOTES.md),
[Russian](RELEASE_NOTES.ru.md) and [Chinese](RELEASE_NOTES.zh.md).

## v0.35.1 - 2027-01-02

### 新功能
- 桌面 GUI 全屏「设置」标签页：以独立侧边栏页面替代原设置弹窗（支持 `Cmd+,` / `Ctrl+,` / `7` 快捷键），在设置页隐藏右侧检查器与搜索过滤栏，按**全部**、**常规**、**账户与同步**、**更新与来源**分区并采用响应式双列卡片布局；在 macOS 上将**触控 ID**安全卡片置顶展示，提供状态徽章、完全磁盘访问权限入口、一键复制终端命令及状态刷新按钮。
- 统一 macOS 全部提权操作的触控 ID 支持：将应用卸载清理、`softwareupdate`、`MacPorts` 与 `.pkg` 安装流程统一接入 `privilege::run_admin_command`，启用 `pam_tid.so` 后均可使用指纹授权。
- 自启动扫描警告全量本地化（`StartupReport.warning_messages` 覆盖 `en`/`ru`/`es`/`zh`，含 macOS BTM 提示与错误），并将 GUI 自启动操作记录至 `OperationLog` 与 `history.json`。

### 修复
- 修复删除 macOS 系统 `LaunchDaemon` 时弹出两次管理员密码提示的问题：将 `launchctl bootout`、隔离区备份（`cp -p` + 用户 `chown`）与删除合并为单次提权命令，检查父目录权限（`/Library/LaunchAgents`、`/Library/LaunchDaemons`），并批量清理关联的 root 权限自启动残留。
- 修复 `osascript` 原始错误包装与负数退出码（`0:270: execution error: ... (-128)`）：用户取消授权统一归类为 `elevation cancelled`，不再显示红色报错横幅，并为 `quarantine::Session` 增加 `Drop` 清理逻辑，避免取消删除后遗留空隔离区目录。
- 修复通过终端启用触控 ID 后旧错误提示未清除的问题，并统一设置页操作按钮图标尺寸。

## v0.34.0 - 2027-01-02

### 新功能
- TUI（`cpc tui`）与桌面 GUI 实现完整功能对齐：启动时从本地缓存即时恢复（`tui-cache.json`，兼容回退到 `last-check.json`），主机应用、系统更新、WSL2 和自启动在后台独立并行扫描并带代数保护；后台检查或安装期间可自由切换分区和查看右侧检查器（顶部显示紧凑两行非阻塞进度条，按 `Esc` 可取消）。
- 新增交互式 TUI 弹窗与操作：定时跳过弹窗（`i`：7 天 / 30 天 / 永久）与动态跳过/恢复按钮，按 `X` 删除配置中已学习的来源规则；分类多选来源过滤弹窗（`p`：应用 / 生态 / 系统），跨标签页与重启保持；缓存维护中的逐路径查看与单独清理（`Enter`/`p`）；设置中的逐条 Gist 同步冲突解决（`l`/`r`/`L`/`R`/`Enter`）、自定义计划任务时间（`HH:MM`）和 macOS Touch ID 开关；增强的“查找来源”预览（版本对比、降级警告、匹配置信度、删除已有规则）以及从 WSL2 发行版分组标题直接更新/卸载整个发行版。
- 全面优化鼠标、键盘与响应式体验：统一弹窗框架提供固定可点击底部按钮栏，所有列表行、复选框、分组标题、横幅、排序、过滤和 WSL2 进度均可点击；水平命中区严格裁切；检查器/详情/诊断滚动不越界；支持长按连发（`KeyEventKind::Repeat`）和 `Ctrl+U`/`Ctrl+W` 文本编辑；窄终端（`80x24`）自动切换紧凑顶部标签、工具栏和自适应表格列。
- 检查器增强与完整本地化：光标聚焦自动预检阻塞进程、OSV 安全通告、策略提示、`newer_than_source` 警告卡片、版本与配置规则来源展示、`en`/`ru`/`zh`/`es` 全量自启动/维护/分类本地化，以及活动记录底部操作栏（详情、会话日志、显示日志）。

### 修复
- 修复 `has_modal_open()` 遗漏 `StartupDelete`、`AurPicker`、`Skip`、`ProviderFilter` 与 `MaintenancePaths` 弹窗的问题，统一渲染/键盘/鼠标三处弹窗 Z 序，防止关闭“查找来源”后旧后台响应重新弹窗，并在 Linux `sudo` 授权和交互式 AUR 会话前后安全关闭/恢复鼠标捕获并清屏重绘。
- 修复自启动删除弹窗对已更新、待更新及可卸载无来源应用的关联查找，无关联应用时禁用 `[u]`，新增服务/驱动删除警告，支持通过 `CheckResults::find_target`/`remove_target` 卸载带卸载命令的无来源应用，并在卸载与隔离区撤销后自动刷新自启动列表。

## v0.33.0 - 2027-01-02

### 新功能
- 跨平台自启动项清单与可逆管理（`cpc startup`、TUI **启动项** 分区和桌面 GUI **启动项** 标签页）：扫描 Windows 的 `Run`/`RunOnce`、启动文件夹、计划任务（通过 PowerShell `Get-ScheduledTask`）、服务、驱动、Winlogon、Active Setup、AppInit、IFEO、WMI 订阅和外壳扩展；macOS 的 `launchd` 代理/守护进程、系统扩展、cron 及 `--detailed` BTM 后台项；Linux 的 `systemd` 单元、XDG 自启动及 `--detailed` cron/`rc.local`。
- 可逆自启动操作：停止/启动运行中的条目、通过系统原生开关启用/禁用（`StartupApproved`、`schtasks`、服务 `Start`、`launchctl`、`systemctl`、XDG `Hidden=true` 覆盖）以及带隔离区备份的删除（包括 Windows 计划任务 XML 备份与 `cpc undo` 恢复），支持可选清理相关残留与跳转/卸载关联应用。
- GUI 和 TUI 新增按实体分类的标签页与本地化标签（**全部**、**应用**、**任务与脚本**、**服务**、**扩展**），带实时计数、**全部**视图分组、脚本识别、彩色本地化来源标签以及 en/es/ru/zh 状态/触发/范围标签。

### 修复
- 修复 Windows 无引号含空格路径（如 `C:\Program Files\...`）被截断并误报 `orphaned` 的问题，修复按 CP1252 误解码的 UTF-8 服务显示名（如 Google Update），修复 WMI 订阅绑定序列化以及机器级 `StartupFolder` 审批注册表项选择。
- 修复 Linux XDG 自启动目录优先级，使 `~/.config/autostart` 用户覆盖优先于 `/etc/xdg/autostart`；正确解析系统 crontab（`/etc/crontab`、`/etc/cron.d/*`）中的用户列；支持对 `--detailed` 的 `cron:`/`rc-local:` 条目执行操作；删除 `systemd` 单元时先停止并执行 `daemon-reload`；操作后刷新保留 `detailed` 状态。
- 展平 `cpc startup` 参数结构以避免 Windows 上 clap 嵌套栈溢出，在 `canDelete` 为 false 时禁用 GUI 删除按钮，隔离区撤销后同步刷新启动项列表，并补齐 en/ru/zh 文档。

## v0.32.0 - 2027-01-01

### 新功能
- 可配置的桌面文字大小：“设置 → 外观”新增“标准”、“大”和“超大”预设并保存在本地存储中；所有 GUI 字体大小改为 `--fs-*` 整像素令牌，侧边栏、导航、控件、标签、行和分段使用布局令牌；视觉契约测试校验这些预设。
- 降级保护：`AppVersion::numeric_cmp` 和 `AppUpdate::would_downgrade` 在提供方去重前屏蔽早于已安装应用的更新，为 `UpToDateApp`/`UpToDateView` 添加 `newer_than_source` 标注，在界面显示警告标签和检查器卡片，新增 `ProviderError::Downgrade` 安装拒绝及“查找来源”预览警告，TUI 也会标记此类行。
- 诚实的部分检查状态：GUI 分别跟踪应用和系统提供方错误，用带失败数量和重试按钮的检查不完整警告替代“一切均为最新”空状态，默认展开提供方错误，在状态栏报告失败来源；TUI 的空 Updates/System 屏幕显示失败数量；en/es/ru/zh 新增本地化字符串。
- 更新 GUI 的 `zbus` 锁文件至 5.19.3 以修复 RUSTSEC-2026-0752。

### 修复
- 提供方失败后 GUI 和 TUI 不再声称一切均为最新，过时的 cask/来源元数据也不再覆盖较新的已安装应用。

## v0.31.0 - 2027-01-01

### 新功能
- 应用与系统独立扫描：内核新增 `check_host_apps_with_progress` 和 `check_system_with_progress`，GUI 并发调用 `check_updates` 与 `check_system_updates`，各自拥有进度事件、版本代次、缓存、跳过/安装处理和托盘计数。“系统”标签页不再等待应用检查，“应用程序”和“清理”会显示各自的扫描卡片。
- 持久化 GUI 检查缓存（`gui-cache.json`）：冷启动时立即恢复应用、系统和 WSL 视图并触发后台刷新，不再显示空标签页；刷新期间缓存行保持可见。
- 并行扫描：macOS 清单同时运行 `system_profiler`、Spotlight、Homebrew、MacPorts 和文件系统遍历；`pkgutil --files` 与 `mdls` 探测使用有界工作池；平台、生态和 CLI 清单阶段并行执行；提供方与生态检查合并到同一个六 I/O 工作线程池。
- 所有 GUI 语言目录新增本地化进度阶段（`progress.stage.checkingSystemUpdates`）。

### 修复
- 可验证的 Homebrew 卸载：`AppMeta.brew_path` 记录拥有软件包的 brew 可执行文件；扫描、检查、升级、卸载、cask zap 查询和维护统一使用该路径（优先本机原生前缀，避免 PATH 歧义）。执行 `brew uninstall` 后检查 `Cellar`/`Caskroom` keg 与 `opt` 链接是否已消失，若仍残留则用 `brew uninstall --force` 重试，若软件包仍存在则返回明确错误，不再静默报告成功。
- 即使通过绝对可执行文件路径调用，Homebrew 清单命令仍会保留 `HOMEBREW_NO_AUTO_UPDATE` 等静默标志。

## v0.30.2 - 2027-01-01

### 修复
- 修复 Linux `AppImage` 自更新后将旧挂载环境传给重启应用的问题：重新启动前会清除 `AppImage` 运行时变量和旧挂载路径，宿主命令环境清理会移除任何 `AppImage` 挂载或解压目录中的路径（不限于当前 `$APPDIR`）。这解决了应用内更新后首次启动时 `pacman`、`paru`、`flatpak` 和 `fwupdmgr` 加载旧内置库并报 `symbol lookup error` 的问题（#12）。

## v0.30.0 - 2026-12-31

### 新功能
- 新增按 bundle id（并提供显示名称回退）索引的 macOS 内置应用来源注册表及 Google `KSUpdateURL` plist 检测；`macos_apps` 将 Zed 和 Happ 映射到内置 GitHub Releases 规则，将 VLC 和 Blender 映射到新的 `firstparty` 官方发布索引提供方，并将 Chrome/Chrome Beta/Canary、Roblox Player/Studio 与 Chipacabra 归类为自管理，从而不再出现在**无来源**中。
- 第一方 macOS 发布提供方（`firstparty`）：解析 VLC（`get.videolan.org/vlc/last/macosx/`）和 Blender（`download.blender.org/release/`）索引，为 CPU 架构选择最新稳定资源，下载 `.dmg`，校验厂商 SHA-256 文件，并通过 codesign/Gatekeeper 与发布者连续性检查安装。
- GitHub 提供方注册内置 macOS 应用规则（Zed、Happ），按 bundle id 匹配，并在没有配置文件规则时也启用 GitHub 阶段；已是最新条目显示内置来源标签。
- 扫描器记录 `KSUpdateURL`；文档（英/俄/中）与测试覆盖新注册表、索引解析器、校验和、资源选择和覆盖范围。

## v0.29.0 - 2026-12-30

### 新功能
- 严格的前端质量门禁：Oxlint 与 Oxfmt 启用全部 correctness、suspicious、pedantic 和 perf 规则为错误，并采用 clippy 风格限制（认知复杂度 15、max-depth 5、max-params 4、max-lines 500、max-lines-per-function 120、禁止 `any` 与非空断言）；`npm run check` 接入 CI 和 lefthook；500 行文件上限扩展到被跟踪的 `.ts`、`.tsx` 和 `.css` 文件。
- 模块化 GUI 架构：`App.tsx` 从约 3800 行拆分为 `src/app/` 下的 hook、控制器与视图组件；Dialogs、Inspector、CleanupView、UpdatesView、Sidebar、Toolbar、AppsView、utils/types 与 releaseNotes 拆分为专注模块并保持公共导出不变；CSS 拆分为 `src/styles/*.css`；测试按功能拆分并共享测试夹具。
- 无障碍：对话框共享焦点陷阱（`ModalBackdrop` 中的 `trapDialogFocus`），自动聚焦首个控件、循环 Tab/Shift+Tab 并在关闭时恢复焦点；状态栏改为实时 `<output>` 区域，错误通知使用 `role="alert"`，`:focus-visible` 覆盖链接、textarea 和可聚焦元素。
- CI 与构建加固：CI 和 pre-commit 新增 shellcheck、针对 `CHIPACABRA_CLI_ONLY=1` 的 `scripts/test-install-scripts.sh` smoke 测试以及安装/部署脚本的 PowerShell 语法解析；Vitest 覆盖率阈值设为语句 99%、函数 98%、分支 90%、行 99%；前端构建将 vendor、xterm 与 lucide 拆分为独立 chunk，构建无体积警告。
- 依赖更新：Rust workspace 与 GUI 锁文件（ureq 3.6.1、thiserror 2.0.27、plist 1.11.1、flate2 1.2.0 等兼容更新）、前端（`lucide-solid` 1.97.0）和文档站点（Astro 7.5.5、Starlight 0.43.4、`@astrojs/sitemap` 3.7.8）。

### 修复
- 将 plain-HTTP 代理测试调整为 ureq 3.6.1 的 HTTP 代理 absolute-form 转发行为，并增加 Host 请求头断言。
- 移除 Solid 开发期响应式警告：检查器复制反馈改由受跟踪的 effect 重置，活动来源列表按提供方名称设置 key，应用坞筛选 effect 从计算阶段读取 provider filter。
- 通过共享的 `vitest.setup.ts` 屏蔽前端测试中的 jsdom canvas 警告；文档与开发指南同步更新新的质量门禁和覆盖率阈值。

## v0.28.0 - 2026-12-30

### 新功能
- 窗口与托盘生命周期设置：在 GUI 设置中新增**关闭到托盘**和**最小化到托盘**开关（默认均关闭，关闭窗口会完全退出应用且不残留后台 WebView2 进程）。启用任一选项后，关闭或最小化会销毁 WebView2 窗口而非隐藏它，在保持托盘图标存活的同时释放内存，重新打开时从进程内缓存快速恢复窗口。
- 无 WebView 的托盘后台自更新检查：主窗口关闭到托盘时，每小时唤醒的后台监视器直接在 Rust 中检查桌面端和 `cpc` CLI 更新，并使用 GUI 语言目录发送本地化系统通知，无需拉起 webview。
- 长应用列表分页：GUI 的 Apps 标签页中**已是最新**和 **WSL2** 列表每次渲染 80 行并提供**显示更多**（停靠的 WSL2 列表滚动到底部时自动加载下一页），显著降低包含数千个软件包时的 DOM 和渲染进程内存占用。
- 可选仅 CLI/TUI 安装模式：`scripts/install.ps1` 和 `scripts/install.sh` 新增 `CHIPACABRA_CLI_ONLY=1` 支持，可仅安装 `cpc`（CLI 与交互式 TUI）而不下载或安装桌面 GUI。

### 修复
- 修复窗口关闭到托盘后点击托盘菜单 **Check for updates** 丢失触发的问题：请求会排队等待重建的 webview 挂载后立即执行全新检查，而非停留在缓存结果。
- 窗口在安装进行中关闭到托盘并重新打开时可无缝接管实时进度并在后台恢复缓存视图，撤销隔离区清理和删除来源规则后正确失效缓存，重建窗口时立即应用匹配当前浅色/深色主题的图标。
- 将共享的 GUI 视图模型提取至 `chipacabra-app`，拆分 `install/outcome.rs`，并扩充 Rust 与前端缓存恢复测试覆盖。

## v0.27.0 - 2026-12-29

### 新功能
- 持久化更新视图：分组模式、折叠的来源分组、来源筛选和忽略来源保存在本地设置中。GUI 的来源筛选支持多选，并按应用程序 / 语言生态 / 系统分类，在 Updates、System、Apps 间共享，显示已筛选/已忽略计数、明确的空状态，刷新或切换分区时不再静默重置。
- 忽略来源：在“设置 → 已忽略的来源”中标记的来源仍保留在库存和 `cpc check` 中，在 GUI/TUI 的“已忽略的来源”可折叠分组中显示，不参与全选、`cpc upgrade --all` 和 `cpc auto`（`ignored-provider` 决策），仍可通过 `--provider` 或 `--id` 显式更新。
- 更安全的 Ruby gem 更新：主机、WSL 和 macOS 提权路径统一使用 `gem update --conservative --no-document <gem>`，不再隐式升级无关依赖；默认跳过仅作为 Ruby 默认 gem 的包；本地 `gem dependency --local` 规格会在检查器中标注被其他已安装 gem 依赖的包，全选 / `cpc upgrade --all` 默认跳过仅作为依赖的 gem（显式选择时仍可更新）；依赖冲突会给出可操作提示。
- Windows 文件关联诊断：新增只读的 `cpc associations [--json]` 报告和 `cpc doctor` 的“文件关联”检查；失效的用户级 ProgID 作为 `orphanedAssociation` 残留项导出到隔离区，可用 `cpc clean` 清理并用 `cpc undo` 恢复，绝不修改 `UserChoice`。
- 更新了文档（en/ru/zh）和语言目录；新增测试覆盖视图设置、来源分类筛选、忽略来源选择、CLI/auto 行为、gem 参数与默认 gem 过滤及关联命令解析。

### 修复
- 修复了关联残留模块在非 Windows 平台上的编译，并同步了内置 TUI 语言目录与根目录语言目录。
- 修复了带平台后缀的 Ruby gem（如 Apple Silicon 上的 `arm64-darwin` 和 `x86_64-linux-gnu`）在 `gem list --local`、`gem outdated`、更新后版本校验以及 `gem dependency --local` 标题中的解析，确保平台 gem 显示纯净版本号并保留运行时依赖关系图。
- 将 `RELEASE_NOTES*.md`、GitHub Release 正文和更新器 `latest.json` 说明严格限定为当前版本，并清理了 README 中重复的 Homebrew/Scoop 安装章节。

## v0.26.1 - 2026-12-29

### 修复
- 将 TUI 本地化目录和 `manifest.json` 镜像打包进 `crates/chipacabra-cli/locales/`（由 `scripts/check-locales.mjs` 逐字节校验一致），使 `cargo publish` 和 `cargo install chipacabra-cli` 能够直接从 crates.io 正常构建。

## v0.26.0 - 2026-12-29

### 功能
- 包管理器发布清单：每次发布都会在 `chipacabra-packaging.tar.gz` 中生成确定性的 WinGet、Homebrew cask/formula、Scoop 与 AUR（`chipacabra-bin`）清单，附带离线校验测试及符合 `brew style` 的 `depends_on :macos`。
- CLI 易用性与版本化 JSON：新增 shell 补全（`cpc completions`）、man 手册（`cpc man`）、共享更新过滤器（`--provider`、`--exclude`、`--major`、`--minor`、`--patch`、`--security` 等）以及所有 `--json` 命令统一的 `chipacabra.cli.v1` 信封格式。
- 配置、代理与可移植性：新增 XDG 配置发现（`~/.config/chipacabra/apps.toml`）、`apps.d/*.toml` 片段合并与旧 GUI 配置迁移，支持本机 `[network]` / `[mirrors]` 代理和私有端点配置，提供确定性 `cpc export` / `cpc import`（`json`、`brewfile`、`winget`），以及无人值守 `included_apps.txt` / `excluded_apps.txt` 名单、`user`/`elevated`/`system` 执行上下文和 Windows 任务计划程序与 Intune 部署模板。
- 条件化发布代码签名：配置仓库 secret 时，发布 workflow 支持 Windows Authenticode（`WINDOWS_CERTIFICATE` / `WINDOWS_CERTIFICATE_PASSWORD`、`signtool`、Tauri 安装程序签名及 `Get-AuthenticodeSignature` 验证）以及 macOS Developer ID 签名与公证/装订（`MACOS_CERTIFICATE` / `MACOS_CERTIFICATE_PASSWORD` / `MACOS_SIGNING_IDENTITY`、`MACOS_NOTARY_KEY` 或 `MACOS_NOTARY_APPLE_ID` 凭据、`codesign` hardened runtime、`notarytool`、`stapler`、`spctl` 验证）；未签名路径仍然可用，每个版本附带 `SIGNING.txt` 状态文件，打包文档说明了 secret、验证方法及 SmartScreen/Gatekeeper 行为。
- 阻塞进程与提权体验：GUI 和 TUI 检查器现在会在安装前检测阻塞进程，显示进程名与恢复提示并提供关闭后重试；Windows 上的交互式 `cpc upgrade` 通过单个 elevated helper 进程（一次 UAC 提示）运行机器范围更新，流式输出进度/结果、记录阻塞进程与恢复提示，而用户级更新保持直接执行。
- 发布响应：新增 GitHub issue 表单（bug、feature request、私有安全公告指针以及 contributing/docs 链接）、简短指向开发/本地化/打包指南的 CONTRIBUTING.md、可执行的发布检查清单（`docs/release-checklist.md` en/ru/zh 与 `scripts/release-checklist.sh --dry-run`，验证版本、打包清单、部署模板、社区文件和静态检查）、CI 试运行/社区检查，以及记录在案的对比/路线图说明门槛（渠道和 P0 项上线前不发布）。
- 本地化管线：GUI 和 TUI 字符串保存在 `locales/` 下兼容 Weblate/Crowdin 的扁平 JSON 目录中，配有共享 `manifest.json`、语言回退与缺失键测试、基于逻辑属性的 RTL 安全布局审计、按文档流程添加的西班牙语（`es`）界面目录、`docs/localization.md`（en/ru/zh）贡献指南，以及通过 `scripts/check-locales.mjs` 运行的 CI 键/占位符一致性检查。
- 集成与自动化：新增由桌面应用处理的 `chipacabra://check` 与 `chipacabra://update/<provider>/<package>` deep link（单实例，Windows/macOS/Linux 仅按当前用户注册，不新增权限），`cpc open` 辅助命令支持 `--print`/`--json` 并使用 `chipacabra.cli.v1` 版本化信封，同时在 `docs/integrations.md`（en/ru/zh）中记录 Raycast/Alfred/PowerShell jq 配方及托盘/菜单栏一致性。
- 自定义软件源与无来源应用接入：识别 Homebrew 自定义 tap 和 Scoop bucket 并记录来源（`brew_tap`、`scoop_bucket`），由各自管理器检查和更新；无需网络即可发现本机 npm/pip/Cargo 注册表配置并在 `cpc doctor`（**Package sources**）中显示，自定义或 git 来源的 Cargo 包在检查中明确标记为不支持。`cpc learn` 成为完整的 GUI 流程，提供启发式匹配置信度、仓库/资源预览、执行与验证方案，并可在来源对话框和 Inspector 中撤销/删除规则（`cpc unlearn`、规则按钮）；不内置应用目录。
- 并发与挂起保护：独立提供方检查通过有界且结果顺序确定的工作池运行，相关提供方通过按管理器的锁共享包管理器；工作线程继承取消与超时作用域。新增可选的本机 `[timeouts]` 配置（`check_seconds`、`install_seconds`、`http_seconds`、`retries`）；超时命令会连同进程树终止，并报告挂起的命令、预算和尝试次数，只读检查支持有限重试。未添加后台轮询循环。
- 版本语义与跳过：可选 `skip_until` 临时跳过（GUI 对话框提供永久/7/30 天；`cpc skip --until YYYY-MM-DD|Nd|Nw` 与 `--days N`；过期后再次提供）、全局 `[policy] major_only` 与按规则的 `major_only` 过滤器及恢复覆盖；`schema = 2` 配置迁移保留 `pin` 和 `skip` 列表；版本解析忽略 `+` 构建元数据，为发布/包选择增加确定性平局规则，并加固 `v` 前缀、厂商后缀、构建日期和多安装版本的测试夹具。管理器的固定仍然优先。
- 更新可见性：行显示提供方/来源详情、安装日期（Windows 注册表 `InstallDate`、macOS Homebrew 元数据及 `.app` 包时间戳）和来自历史的最后更新日期；缺失值标记为“未知”。GUI/TUI 检查器显示来源、安装位置和版本依据并提供复制操作，发布说明位于更新操作上方；更新列表可排序（GUI 排序下拉框，TUI `S` 键）。快照字段保持可选且向后兼容。
- 通过已安装的 `paru`、`yay` 或 `pikaur` 辅助工具新增 Arch Linux AUR 支持：在 System 分区检查并显示来源、已安装/可用版本及 VCS“新提交”标记；通过缓存的 AUR RPC 查询为 pacman 清单标记来源（仓库、AUR、本地、未知外部）。
- 选择性 AUR 更新在仓库更新之后把所有选中的包合并到一次交互式辅助工具调用；“更新全部 AUR”是 CLI（`cpc upgrade --aur-all`）、TUI 和桌面 GUI 中的单独显式操作。保存的辅助工具偏好和按操作选择器解决存在多个工具的情况。
- 桌面 GUI 通过 PTY（`portable-pty`）在内嵌 xterm.js 终端中运行 AUR 辅助工具，保留 PKGBUILD 审查、密钥导入和 sudo 提示；TUI 临时把真实终端交给辅助工具。
- AUR 更新只能交互进行，永远不会在无人值守或计划运行时使用；拒绝以 root 运行，从不传递跳过审查的标志，也不保存终端输出。
- 原生 macOS 通知：打包后的 `Chipacabra.app` 使用 `UNUserNotificationCenter`（并为 `cpc` 与计划运行提供 `--notify` 辅助入口），让 macOS 横幅显示 Chipacabra 应用图标而非 Script Editor。

### 修复
- 修复在真实 Arch Linux 上发现的 AUR 辅助工具输出处理问题：从可用版本中移除 `yay` 的更新时长后缀（`[64d6h]`），在 `paru`/`yay`/`pikaur` 与 `pacman -Qu` 中跳过带 `[ignored]` 标记的行以保持 pacman 的 `IgnorePkg`/`IgnoreGroup` 权威性，将 `latest-commit` VCS 更新标记为 `devel`，并正确解析带填充空格的 `pikaur` 输出。AUR 检查现在与更新会话一样拒绝以 root 运行；非交互的宽泛 `cpc upgrade --all`/`--auto --json` 会在 `results` 中附带 `reason: "interactive-required"` 的已跳过 AUR 行。
- 加固 GUI AUR PTY 会话：向 `portable-pty` 命令应用 Linux AppImage 主机环境隔离，避免 `pikaur`（Python）与 `pacman` 在 `.AppImage` 内崩溃；将 root 拒绝检查前移至 PTY 启动之前；并在 `<AurTerminal>` 完成事件监听挂载前缓冲早期输出与结束事件（`aur_terminal_attach`）。
- 加固 macOS 提供方与诊断：在 App Store 批处理与 Touch ID `sudo` 中保留超时与取消作用域，修复 MacPorts 提权 AppleScript 的 `PATH` 分隔符，将过期 Homebrew formula 与扫描清单匹配以保留 `brew_tap` 来源，发现 XDG 与 macOS Application Support 中的 `pip.conf`，允许 JSON 导入 `aur` 规则，在计划任务中从主机 `PATH` 解析 `cpc`，并在尚未记录辅助路径时回退查找 `/Applications/Chipacabra.app`。
- 修复 `.github/workflows/release.yml` 中 macOS 签名校验在 `pipefail` 模式下 `grep -q` 的 `shellcheck`（`SC2337`）隐患。

## v0.25.1 - 2026-12-28

### 新功能
- 为 Alpine WSL 发行版和主机上的 Alpine Linux 新增 `apk` 支持：发现、通过 `apk version -l '<'` 检查更新、通过 `apk --no-interactive upgrade`/`del` 更新和卸载、残留清理命令，以及 `apk cache clean` 维护操作。
- 扩展未管理应用解析：cargo 安装的可执行文件映射到 cargo 包并跳过 WinGet/rustup 重复项；内置 GitHub 源覆盖 Kimi Code、chai 和 fd（支持标签前缀）；Chipacabra/Edge/AppX 包被识别为自管理；可移除的未管理应用在 GUI 中提供卸载操作；Windows Update 为重复 KB 条目显示版本标签。
- 为截图/视频工具新增脚本化 TUI 演示视频关键帧导出器。

### 修复
- 加固独立 CLI 扫描：卸载程序、安装程序、更新程序、崩溃辅助程序以及 Chipacabra 自身的文件和安装目录不再被探测或列出，防止 PATH 发现启动卸载程序（例如 Chipacabra 自己的卸载程序）。
- 拒绝从运行中的 Chipacabra 卸载自身。
- 将 Windows 缓存、历史、隔离区、日志和默认配置从安装目录 `%LOCALAPPDATA%\chipacabra` 移到 `%LOCALAPPDATA%\chipacabra-cache`，首次启动时自动迁移已知的旧文件。
- Windows 自更新和 `install.ps1` 使用 `/UPDATE` 启动 NSIS 安装程序，清理前比较规范化路径，并修复 GUI clippy 警告和未管理应用操作覆盖。
- Cargo 清单辅助函数在 Unix 目标上不再产生警告，自身安装路径检查在所有平台上保持一致。

## v0.24.7 - 2026-12-28

### 新功能
- 桌面 GUI 现在会在应用保持打开（包括驻留托盘）期间每 24 小时检查 Chipacabra 桌面应用与 `cpc` CLI 的更新，不扫描已安装应用。后台监视器每小时唤醒一次，更新侧栏更新按钮，并为每个新发现的版本显示一次系统通知。

## v0.24.6 - 2026-12-28

### 修复
- 修复显式配置文件 winget 规则在被发现应用报告带构建后缀的版本（例如 FFmpeg `9.1-full_build-www.gyan.dev` 与 winget 的 `9.1`）时误报更新的问题：规则检查现在从 `winget list --id <id> --exact` 读取已安装版本并优先使用它，而不是应用/CLI 报告的版本，因此相同版本不会再被提示更新。

## v0.24.5 - 2026-12-28

### 修复
- 修复独立 CLI 工具（Claude Code、Codex 等单文件工具）无法真正卸载的问题：现在只删除其可执行文件（移入隔离区以便撤销），不再出现“已移除 0 个路径”却仍保留应用和更新项目的假成功；macOS 卸载计划也会包含 CLI 可执行文件。
- 修复 Windows 开始菜单、桌面和固定任务栏快捷方式图标在更新或更改颜色/主题后不刷新的问题：重写图标位置，更新卸载项的 `DisplayIcon` 注册表值，并触发资源管理器图标通知和 `ie4uinit -show` 以替换陈旧缓存图标。
- 更改吉祥物颜色时重写 Linux hicolor 启动器 PNG 并触发 `gtk-update-icon-cache`。

## v0.24.4 - 2026-12-28

### 修复
- 移除了桌面更新对话框中发行说明的内层滚动条，现在整个对话框只使用单一滚动区域。
- 自更新发行说明会按系统语言选择：俄语（`ru`）和中文（`zh`）系统从 `latest.json` 读取翻译后的 `notesRu` / `notesZh` 字段，其他语言或缺少翻译时回退到英文。
- 按照 Windows 11 透明图标规范重新设计了 Windows/Linux 标准应用图标：移除背景底板，使用透明背景和更大的吉祥物（宽度 `936/1024`），并重新生成了内置 PNG/ICO 资源。
- 选定的吉祥物颜色和主题现在也会应用到 Windows 开始菜单、桌面和固定任务栏快捷方式图标（生成的多尺寸 `.ico`）以及可写的 Linux 用户启动器图标，此外还有实时更新的托盘、窗口、Dock 和侧边栏图标。

## v0.24.3 - 2026-12-28

### 修复
- 修复了独立 CLI 匹配逻辑：内置工具现在按可执行文件名（`agy`、`codex`、`claude`、`opencode`）识别，而不是按显示名称识别。第三方 `antigravity.exe`（Antigravity Client）不再被误标为 Google Antigravity CLI，也不会再收到来自官方 `agy` 清单的虚假 `1.0.82 -> 1.6.4` 更新；直接安装 `agy` 时也会拒绝覆盖非 `agy` 目标。
- Windows 开始菜单和桌面快捷方式现在会在安装和更新时重新创建为 `Chipacabra.lnk`，迁移旧版本留下的小写 `chipacabra.lnk` 快捷方式；修复了 `install.ps1` 在清理旧名称时删除已刷新快捷方式的问题。
- 放大了 Windows/Linux 标准应用图标底板内的吉祥物，使窗口和任务栏图标与其他已打开程序的原生图标大小一致，并重新生成了内置 PNG/ICO 资源。

## v0.24.2 - 2026-12-28

### 修复
- 当当前运行的 `cpc` 本身没有更新的版本时，隐藏 TUI 顶部品牌栏的自更新徽章（`rail.rs`），避免仅独立桌面 GUI 落后时同时显示两个相同版本号（如 `v0.24.1` 与 `^ v0.24.1`）。
- 防止桌面 GUI 侧边栏更新图标（`App.tsx`）在静默后台检查期间闪烁加载动画，并在 `version === currentVersion` 时隐藏更新提示。

## v0.24.1 - 2026-12-28

### 修复
- 隔离从 Linux `.AppImage` 启动的外部宿主命令环境（`process_env::apply_host_env`）：在子进程中清理指向 `$APPDIR` 的 `LD_LIBRARY_PATH`、`PATH`、`PYTHONHOME`、`PYTHONPATH`、`XDG_DATA_DIRS`、`GTK_*`、`GIO_MODULE_DIR` 以及 AppImage 运行时变量，同时保持 GUI 主进程环境不变，修复 Arch Linux 等较新发行版上 `pacman`、`flatpak`、`fwupdmgr` 的 `symbol lookup error` 以及 `pip`、`pipx` 的 Python 启动崩溃（#7）。
- 修复 Unix 子进程组超时终止（`providers::process::terminate`）：增加 `pid > 1` 保护并在负 PGID 前传递 `--`（`kill -KILL -- -<pid>`），避免 Ubuntu 22.04/Debian 的 `procps-ng` `getopt` 缺陷在缺少 `--` 时误向 `0` 或 `-1` 发送 `SIGKILL`。
- 修复 `pipx list --json` 未先检查退出码的问题，失败时直接报告真实 stderr 错误而非 `invalid JSON: EOF`（#7）。
- 将发布的 Linux AppImage 重命名为 `Chipacabra-x86_64.AppImage`（同步更新 `.sig`、`.zsync` 和内嵌 `gh-releases-zsync` 元数据），并清理 README 标题以符合 AppImageHub 目录规范。

## v0.24.0 - 2026-12-27

### 新功能
- 在桌面 GUI 和 TUI 的顶部品牌栏（紧邻 Chipacabra 图标、名称与版本号）新增统一的一键更新图标，替代原有分散的横幅与底部入口。
- 新增跨平台一键全量自更新（`chipacabra-core::self_update::locate`、`gui_install`、`chipacabra-app::self_update::full`）：无论从 GUI、TUI 点击安装还是运行 `cpc self-update`，都会在 macOS、Windows 和 Linux（独立包、`.deb`、`.AppImage`）上同步更新所有已安装组件（桌面 GUI 与 `cpc` CLI/TUI），提供分步进度、TUI 弹窗鼠标按钮以及 GUI 和 TUI 的自动重启（CLI 仍支持 `--cli-only`）。
- 在 CLI（`cpc upgrade --dry-run`）、TUI 检查器和 GUI 检查器中新增透明的执行与验证计划，在安装前展示具体的更新机制、命令、管理员权限需求及加密校验步骤。

## v0.23.5 - 2026-12-27

### 新功能
- 新增官方 Linux x86_64 `.AppImage` 桌面版发布包（基于 `ubuntu-22.04` / glibc 2.35 构建以兼容更多发行版），支持双重自动更新：通过 `tauri-plugin-updater`（`latest.json` + 内置 Minisign 公钥）进行应用内签名更新，并内嵌 `gh-releases-zsync` 元数据及 `.AppImage.zsync` 文件供 Gear Lever / AppImageUpdate 增量更新（#3）。

### 修复
- 修复 Linux `.deb` 安装包的应用内自更新：将 `BundleType::Deb`（与 `AppImage` 一同）路由至 `tauri-plugin-updater`（`latest.json` 中的 `linux-x86_64-deb`，通过 `pkexec dpkg -i` 安装），同时保留 `install.sh` 独立 `.tar.gz` 安装使用已签名的 `chipacabra-release.json` 清单。

## v0.23.4 - 2026-12-27

### 修复
- 修复 macOS 上 `.dmg` / `.zip` 应用安装器（`providers::mac_install`）跟随挂载镜像中符号链接（如 `Applications -> /Applications`）导致旧应用移走后 `ditto` 报错 `Cannot get the real path for source` 的问题：现在通过 `DirEntry::file_type()` 跳过符号链接，并优先选择路径最浅的匹配 `.app`。
- 修复 Homebrew formula 多版本共存时的版本识别（`scan::macos` 和 `providers::brew`）：Cellar 中存在多个 keg 时，现在优先使用 `linked_keg` 或最新已安装版本，而不是最早的旧版本。
- 优化 GUI 和 TUI 中系统更新的重启提示（将“需要重启”改为“安装后需重启”，并在详情面板补充不会自动重启的说明），与已准备就绪的“等待重启”状态清晰区分。

## v0.23.3 - 2026-12-27

### 修复
- 修复 Unix 平台上 `providers::process` 子进程超时的死锁问题：当超时命令（例如 CLI `--version` 探测）派生出继续占用 `stdout`/`stderr` 管道的子进程时，现在会在独立进程组（`process_group(0)`）中运行并在超时时终止整个进程组（`kill -KILL -<pgid>`），同时超时/取消路径不再阻塞等待管道读取线程。

## v0.23.2 - 2026-12-27

### 新功能
- 在 GUI Inspector 中新增安全的发布说明富文本渲染，支持 HTML（含 Sparkle 源及转义 HTML 实体）、Markdown/GFM（标题、列表、任务项、加粗/斜体/删除线、行内与块级代码、引用、分隔线与可点击 `http(s)` 链接）及纯文本，同时在 TUI 和 `cpc show` 中将 HTML 清理为易读文本。

### 修复
- 更新列表行中的徽章与版本行在标签较多（如 `macOS 更新`、`大版本`、`等待重启`）时会自动换行，版本号不再被截断成省略号。
- 为测试中的 Unix 专用导入 `is_ruby_gem_binstub` 添加 `#[cfg(unix)]`，修复 Windows clippy 检查。

## v0.23.1 - 2026-12-27

### 新功能
- 为 **Antigravity CLI (`agy`)** 新增基于官方清单与 SHA-512 校验的更新检查与原子替换安装，并确保即使配置文件中没有手动 `github` 规则，也能自动检查 **Codex CLI (`codex`)**、**Claude Code (`claude`)** 与 **OpenCode (`opencode`)** 的更新。

### 修复
- 修复未配置手动 `github` 规则时跳过内置 CLI 检查的问题，并修复 `unmanaged_apps_with_updates`，使已是最新版的内置 CLI 显示在**已是最新**而非**无来源**。
- 修复 GitHub 独立 CLI 资产选择逻辑：按操作系统、架构、命令名与支持的压缩格式严格过滤（避免 macOS 选择 `.zst`、Windows `.exe`、桌面安装包或无关二进制），并对版本化目录安装的 Codex 和 Claude Code 委托其内置 `update` 命令。
- 清理 macOS CLI 扫描噪音：跳过 `.app` 符号链接、`/Library/*`、Cryptex 路径、Rokit 垫片、RubyGems 包装脚本与内部辅助/备份文件，按 `PATH` 命令名去重并并行探测 `--version`，同时将 `~/.opencode/bin`、`~/.claude/{bin,local}`、`~/.codex/bin` 与 Windows `%LOCALAPPDATA%\agy\bin` 加入补充 `PATH`。
- 补充 CLI/GUI 的 `CLI Tool` 来源标签及中英俄三语翻译，修复 `install.sh` 的 `shellcheck` 提示与大小写不敏感 APFS 下尾部斜杠路径安全问题，并修复 `chipacabra-app` 测试受本地 Gist 同步影响的问题。

## v0.23.0 - 2026-12-27

### 新功能
- 产品与仓库显示名称改为 **Chipacabra**，包括 macOS 应用包（`Chipacabra.app`）、窗口标题、托盘菜单、TUI/CLI 横幅、GUI 文案与文档。技术标识符、crate 名称、`cpc` 和配置路径保持小写。
- 新增独立 CLI 发现：`PATH` 与用户 bin 目录中的可执行文件（Codex CLI、Claude Code、Gemini CLI、Antigravity CLI 及其他 AI 助手）会出现在清单中。流行工具内置 GitHub 仓库；独立 GitHub 更新会校验 SHA-256 并原子替换二进制。
- 提供程序命令现在会获得补充的 `PATH`（包含 Homebrew、npm、cargo、go、bun、pnpm 等用户目录），从 Finder 启动 GUI 时也能找到它们。
- macOS 构建发布带拖拽到“应用程序”布局的 DMG；`install.sh` 会在需要时请求管理员权限将 `Chipacabra.app` 安装到 `/Applications`，校验校验和后移除隔离标记、在 Launch Services 注册，并把 `~/.local/bin` 加入 zsh 配置。
- Windows NSIS 通过安装 hook 始终创建桌面快捷方式，使用应用图标作为安装/卸载程序图标，并设置发布者与描述元数据；`install.ps1` 会检查并修复快捷方式，并迁移旧的小写安装。

### 修复
- 将 TUI 图标统一为一套单宽度 ASCII 图标；设置齿轮不再渲染为紧贴文字的宽 emoji，所有图标对齐到同一列。

## v0.22.0 - 2026-12-26

### 功能
- 将通用立方体图标和 `cp` 文本徽章替换为基于统一 `13x12` 像素网格（`chipacabra_core::brand`）的像素风 Chupacabra 吉祥物，并遵循各平台视觉规范（macOS `824/1024` 圆角矩形与 `~15pt` 菜单栏尺寸，Windows/Linux `896/1024`），覆盖 macOS、Windows、Linux、桌面 GUI、TUI、CLI 以及文档网站。
- 在桌面 GUI 和 TUI 的设置中新增**图标颜色**选择（`自动`自适应单色、`薄荷绿`、`珊瑚橙`、`电光蓝`），持久化到 `gui-settings.json`，并实时更新 GUI 侧栏、macOS 程序坞与菜单栏模板图标、Windows/Linux 托盘和窗口图标、TUI 导航栏和 CLI 横幅。
- 在 `cpc tui`、`cpc` 和 `cpc doctor` 中新增 Unicode 半块像素吉祥物横幅，遵循所选图标颜色、终端主题和 `NO_COLOR`。
- 新增跨平台检测已安装/已暂存但等待重启的系统更新：覆盖 macOS（Update 卷中的 `SystemVersion.plist`）、Windows（`IUpdate.RebootRequired`）和 Linux 固件（`fwupd` 的 `needs-reboot` / `needs-activation`）；GUI、TUI 和 CLI 现在会将其标记为**等待重启**、在 Inspector 中说明状态并阻止重复安装。

## v0.21.0 - 2026-12-26

### 功能
- 更新、卸载或清理运行时，导航、选择和 Inspector 查看不再被锁定。
- 新增更新、卸载、残留清理和维护操作的服务器端资源声明：更新批次运行时可以删除不相关的应用和残留，同时保护队列中的更新、重叠路径和共享包管理器。
- 新增按操作取消（`cancel_operation`）、活动操作快照（`active_operations`）以及用于并发操作的独立日志/日志文件。

## v0.20.1 - 2026-12-26

### 修复
- macOS 系统更新检查现在显示已安装的 macOS 和 Safari 版本，并接受包含不换行空格的 `softwareupdate` 标签。
- 修复 gem 版本校验将 Ruby 默认 gem（如 `bundler (default: 4.1.4, 4.1.3)`）误判为过旧的问题。
- Homebrew 升级失败错误现在包含 `stdout` 诊断，链接冲突会列出冲突文件。

## v0.20.0 - 2026-12-26

### 新功能
- 在 TUI 和桌面 GUI 中新增独立的顶级 **System** 分区，用于操作系统更新：`windows-update`（非驱动类 Windows Update 软件更新）、`macos-update`（`softwareupdate`）、Linux `firmware`（`fwupdmgr`）、`flatpak-runtime`，以及现有的 Linux 系统软件包和 Windows Update 驱动。系统更新不能跳过或卸载，且不受配置文件跳过规则影响。
- 新增启动时自动检查更新和交互式自更新流程：TUI 提供自更新弹窗（`U` 或设置）、进度条、启动横幅和侧栏操作；桌面 GUI 提供带下载进度的更新横幅，可在设置中更新已安装的 `cpc` CLI，并在 Linux 上通过已签名发布清单自更新。
- 签名 CLI 清单新增 Linux `cpc` 资源以及桌面应用 `guiAssets`。
- 更新了两个 workspace 的 Rust 依赖以及桌面 GUI 的 npm 包。

## v0.19.1 - 2026-12-24

### 修复
- 修复残留代码中的 Linux clippy 和测试（`leftovers/assess.rs`、`leftovers/orphans.rs`）。
- Windows self-update 归档测试改用预期的二进制文件名（`self_update/archive.rs`）。
- macOS arm64 CI 的 runner 切换为 `macos-15`。
- 更新 GUI 开发工具，覆盖存在漏洞的 `parse5` 依赖。
- 未改变用户可见行为；本次发布基于通过检查的 `main` 重新构建。

## v0.19.0 - 2026-12-24

### 功能
- 新增 `cpc self-update`：使用经 Minisign 签名的发布清单（`chipacabra-release.json`），验证 SHA-256/大小，解压归档并原子替换二进制文件；拒绝开发构建。
- 设置中新增通过已签名 Tauri updater 检查并安装桌面应用更新。
- 新增发布者身份固定（macOS Team ID、Windows 证书主题）与本地信任账本；发布者变更和证据变弱需要显式手动标志。
- 新增可选 `[policy]` 设置：发布冷却、手动 major 升级、OSV 公告查询，以及 Sparkle critical/phased/minimum-auto 提示。
- `learn` 可从自带 `app-update.yml` 读取提示（`provider: github`，验证 owner/repo）。
- 显式启用后使用 OSV 公告比较丰富生态包更新；`cpc show` 和 JSON 显示已修复/仍存在/新引入的公告。
- 独立 GitHub 规则和 Sparkle 源并行加载，同时保持确定性输出顺序。

### 修复与清理安全
- 隔离或注册表导出失败时保留残留项目，而不是永久删除。
- 包含文档、数据库或嵌套可执行文件的孤立应用数据文件夹标记为 `risky`，忽略符号链接，并在清理前重新评估风险。
- 所有 GitHub Actions 固定到 commit SHA，添加检查脚本，并把可变的 actionlint 下载替换为固定校验解压。

## v0.18.0 - 2026-12-23

### Linux 支持

- 新增 Linux 主机后端：XDG 桌面条目扫描器、Flatpak 和 Snap 清单，以及用于
  `apt`、`dnf`、`pacman` 和 `zypper` 软件的 `linux` 来源，并单独显示在
  **系统软件包** 分类中。
- 在 Linux 主机上启用语言生态和 GitHub Releases：自动选择 Linux 资源，强制要求
  SHA-256 校验，`.deb`/`.rpm` 通过发行版管理器安装，AppImage、归档、`.sh` 和
  二进制文件安装到 `~/.local`。
- 新增 Flatpak 和 Snap 来源，以及通过所属包管理器、Flatpak/Snap 命令或用户级桌面
  条目清理来卸载 Linux 应用。
- 新增 Linux 残留清理、缓存维护操作、`cpc doctor` 检查和用于 `cpc schedule`
  的 systemd 用户定时器。
- Chipacabra 在 Linux 上从不以 root 运行：特权命令逐条通过 `sudo`（交互式
  `sudo -v` 授权后）或 `pkexec` 提权。
- 新增 TUI 的 **系统** 标签页和通过 `pkexec` 的 Linux 桌面 GUI 支持；CI 在
  Linux 上构建 GUI，发布版本包含 Linux x64 CLI、GUI 归档和 `.deb`；`install.sh`
  现在也支持 Linux。

## v0.17.3 - 2026-12-23

- GUI 现在可以逐条规则解决配置同步冲突，WSL 更新操作已右对齐。
### 修复与更安全的清理

- 桌面 GUI 和 TUI 中的应用与更新搜索现在只匹配应用名称和包 ID；来源、版本、发布者及其他元数据不再参与文本搜索。按来源筛选仍由单独的来源过滤器负责。
- 清理操作完成后按钮会立即恢复可用；清理计划只在后台为受影响的来源重新计算，操作后的更新检查不再阻塞界面。
- 维护操作可展开完整的路径详情并显示每条路径的大小；基于路径的操作会为每条路径提供独立的确认清理按钮，后端会验证所选路径确实属于该操作。
- macOS 系统诊断日志现在使用管理员权限运行 `/usr/bin/log erase --all` 而不是 `rm -rf`；已移除受保护的 CoreSimulator dyld 缓存清理项，并去除管理员命令错误中的 `osascript` 包装。

## v0.17.2 - 2026-12-23

### 文档与 TUI

- 替换过时截图，新增英文、俄文和简体中文本地化高 DPI 截图（`docs/screenshots/{en,ru,zh}/`），覆盖桌面 GUI（One Dark / One Light 更新页、WSL2、清理、应用）和交互式 `cpc tui`（One Dark / One Light 更新页、清理、应用）。
- 新增可复现的截图生成脚本（`scripts/gen-screenshots.mjs`），渲染真实 SolidJS GUI 与真实 `ratatui` 帧，并使用原生 `.app` 图标。
- 重写三种语言的 README 截图展示区：带主题自适应切换的 GUI 与 TUI 主视觉，以及可折叠图库。
- TUI 左侧导航栏从 22 列加宽到 24 列，避免宽布局下清理大小徽章（`610.0 MiB`）被截断。

## v0.17.1 - 2026-12-23

### TUI

- 修正 `u` / `x` 的职责：`u` 只执行更新、清理或维护，绝不卸载；`x` 在 Updates 和 Apps 中卸载选中（或当前）应用，并已显示在 Updates 操作栏中。卸载过程新增独立进度界面，卸载失败会显示在日志和提示条中。
- 鼠标输入更可靠：显示捕获错误、每帧处理所有待处理终端事件、窄顶栏中的 Doctor/Settings 可点击、点击区域考虑宽 Unicode 字符、弹窗列表支持滚轮滚动、点击非破坏性弹窗外部可关闭弹窗，并修复低矮终端中的弹窗滚动。
- `n` 在 Apps、Cleanup 和 Activity 中打开详情；Apps 操作提示与当前行类型一致。帮助已提供英文、俄文和中文版本，Windows 系统语言现在通过操作系统区域设置检测。
- 修复筛选与选择：`a` 会选择 WSL 更新，隐藏项不会保持选中，筛选覆盖显示字段（已安装版本、发布者、路径、本地化标签、残留风险/大小），应用类型标签已本地化，过期或不兼容的来源筛选会重置，计数保持一致。
- 更新英文、俄文和中文 CLI/TUI 文档。

## v0.17.0 - 2026-12-23

### TUI

- `cpc tui` 全面重构：采用与桌面 GUI 一致的自适应三栏组件布局——左侧导航栏（实时计数与 Doctor 状态）、中间工具栏（搜索/来源过滤/分组）、工作区与操作栏，以及右侧实时检查器（按 `I` 切换，`J`/`K` 或鼠标滚轮滚动）。布局可自适应至 80x24 终端。
- 主题系统：默认 `Terminal (ANSI)`，另提供 `One Dark` 与 `One Light` truecolor 主题；界面本地化（`System`、`English`、`Русский`、`简体中文`）；默认启用鼠标点击与滚轮支持并可在设置中关闭。主题、语言和鼠标偏好保存在 `gui-settings.json`。
- Updates 与 Apps 功能对齐：来源过滤（`p`）、平铺 / 按来源分组（`g`）与可折叠分组、可折叠的 WSL2 与 Skipped 区域（Windows 上后台扫描 WSL2）、Apps 分段子标签（`All`、`Up to date`、`WSL2`、`No source`）。
- 交互式卸载预览弹窗（单项与批量，macOS 可选择残留项）、非阻塞的来源查找（含 GitHub 发布预览与资产选择），以及阻塞进程、更新/来源/同步错误和中断批处理的上下文提示条。
- 统一的 Cleanup 分区（残留项按类型和大小排序并显示可释放总量，异步加载缓存维护）、隔离区撤销选择器（`z`）、会话日志窗口（`L`）、Doctor 弹窗（`d`）与自动修复报告、OSC 52 复制 CLI 命令（`y`）、打开发布链接（`o`）和显示路径（`e`）。
- 设置弹窗（`s`）：主题、语言、鼠标、GitHub 认证（Device Flow / PAT 与 API 配额）、Gist 配置同步（启用、关联、立即同步、断开、删除）以及每日计划任务。
- 新增 TUI 状态、i18n、格式化和宽/窄布局渲染测试；更新英文、俄文和中文的 CLI/TUI 文档。

## v0.16.2 - 2026-12-22

### 共享应用层

- 新增 `chipacabra-app`：CLI、TUI 和 GUI 共享的用例层，涵盖检查、批量安装、skip/learn、清理、维护、卸载规划与执行、诊断、GitHub 认证、Gist 同步和计划任务。进度和逐项结果通过类型化 `AppEvent` 传递；取消使用带作用域的 `CancelToken`，同时保留旧的进程级标志作为后备。
- GUI 的清理、维护、doctor 修复、GitHub 认证、Gist 同步、来源搜索和单项卸载现在委托给共享服务；托盘、Touch ID、提权和 App Store 批量安装等平台助手仍留在 GUI 适配器中。

### CLI

- 新命令：`cpc clean`（别名 `cleanup`）、`cpc maintenance`、`cpc uninstall`、`cpc quarantine` 和 `cpc doctor --fix`；`cpc apps` 是 `cpc scan` 的别名。破坏性命令先显示计划，支持 `--dry-run`、`--yes` 和 `--json`，非 TTY 环境需要 `--yes`，数据输出到 stdout，进度和错误输出到 stderr。
- `cpc check`、`show`、`skip`、`unskip`、`upgrade`、`auto`、leftovers、undo、doctor、history、schedule、sync 和 auth 均通过共享应用服务执行。

### TUI

- `cpc tui` 现在包含六个分区（Updates、Apps、Cleanup、Maintenance、Activity、Doctor），支持数字/Tab 切换、确认弹窗、取消运行中的操作、详情窗口和分区帮助。
- Updates 显示安装阶段、跳过行及 skip/unskip、阻塞进程重试和提供程序错误。Apps 显示最新、WSL 和无来源应用，支持卸载和来源选择（GitHub、包管理器、可选资产）。Cleanup 按风险/大小/原因清理残留并撤销隔离；Maintenance 运行来源缓存清理；Activity 和 Doctor 显示历史、检查和安全的自动修复。
- 新增无头渲染、状态、取消和来源选择器测试。

### 测试与文档

- 新增 `chipacabra-app` 单元测试、CLI 集成测试和 TUI 测试；更新英文、俄文和中文的 CLI、TUI 与开发文档。

## v0.16.1 - 2026-12-22

### 发布与安装

- GitHub Releases 现在包含桌面 GUI：适用于 macOS Apple Silicon 和 Intel 的 `chipacabra.app` 归档（ad-hoc 签名），以及 Windows x64 的当前用户 NSIS 安装程序。发布 workflow 会根据标签校验所有项目版本，检查 macOS 包元数据，对 macOS 应用进行 ad-hoc 签名，并为 CLI 和 GUI 资源生成 `SHA256SUMS` 与来源证明。
- `install.sh` 和 `install.ps1` 现在会同时安装桌面应用和 `cpc`，在修改系统前用 `SHA256SUMS` 校验两个归档，并在安装后询问要启动桌面应用、`cpc tui` 还是什么都不启动。`CHIPACABRA_LAUNCH=gui|tui|none` 或 `CHIPACABRA_NO_LAUNCH=1` 控制该询问，`CHIPACABRA_APP_DIR` 可更改 macOS 应用目录。
- 英文、俄文和中文的 README、FAQ、GUI 与开发指南说明了桌面下载、安装位置和未签名二进制文件的警告。

## v0.16.0 - 2026-12-22

### 发布与安装

- GitHub Releases 现在通过 `.github/workflows/release.yml` 发布适用于 Windows x64、macOS Apple Silicon 和 macOS Intel 的预编译 `cpc` 归档，并附上 `SHA256SUMS` 与 GitHub 构建来源证明。该 workflow 会校验标签与 workspace 版本是否一致，并对原生二进制做冒烟测试。
- 一键安装脚本 `install.sh`（macOS）和 `install.ps1`（Windows）会下载最新发布，用 `SHA256SUMS` 校验归档，把 `cpc` 安装到用户目录并打印后续步骤。`CHIPACABRA_VERSION` 可固定版本，`CHIPACABRA_INSTALL_DIR` 可更改安装目录。
- README、FAQ 和开发指南已用英语、俄语和中文说明下载、校验和与 attestation 验证以及发布流程。

## v0.15.0 - 2026-12-22

### 提供程序与 Windows 清单

- 显式 `msstore` 配置规则现在从公开的 Microsoft Store 显示目录解析最新的兼容包版本，支持 ETag 缓存并在失败时回退到 `winget show`。更新通过 `winget install --source msstore` 安装，因为 `winget upgrade` 看不到 Store 目录版本。
- 自更新或由系统/厂商管理的 Windows 组件（Steam 内容、Office Click-to-Run、Visual Studio Installer/SDK 组件、Windows Update 组件、NVIDIA/Intel/Realtek 驱动和 HP 打印机软件）被归类为已管理（`steam`、`office`、`visual-studio`、`windows-update`、`nvidia`、`intel`、`realtek`、`hp`），显示在 **已是最新** 而不是 **无来源**。
- 没有自动来源的厂商应用（CryptoPro、Rostelecom/Госуслуги 插件）仍留在 **无来源**，并给出具体说明。

## v0.14.0 - 2026-12-22

### 桌面 GUI

- 清理范围新增 Windows 存储：浏览器配置文件缓存（Chrome、Edge、Brave、Chromium、Yandex 和 Firefox）、Zed、VS Code 和 TabNine 缓存、崩溃转储和 VS Code 日志、`%LOCALAPPDATA%\npm-cache` 中的 npm 缓存、GUI WebView 缓存，以及通过一次管理员授权清理 Windows Update、传递优化和错误报告等系统缓存。
- WSL2 清理新增 nvm 下载缓存、uv 缓存、pnpm 存储和 goimports 缓存操作。
- 应用标签页新增分段筛选 **All / Up to date / WSL2 / No source**；**WSL2** 和 **No source** 改为停靠在操作栏上方的可折叠手风琴，标题始终可见，内部行宽与主机应用一致。工具栏来源筛选器也列出 **WSL2** 和 **No source**。
- 清理操作的内联确认将取消叉号放在确认按钮左侧的预留位置，使按钮的位置和尺寸保持不变。

### 提供程序与可靠性

- nvm 更新（宿主机和 WSL2）在安装新版本并迁移全局包后会移除被替换的 Node 版本，修复 Node.js 更新反复出现的问题。
- WSL2 中通过 nvm 卸载 Node 版本时，会先切换到其他已安装版本（如果它是唯一版本则停用 nvm）并更新默认别名，然后再卸载。
- WSL2 中 pip 更新遇到 Debian 管理的依赖导致 `RECORD file not found` 时，会使用 `--ignore-installed` 重试。
- Go 工具（宿主机和 WSL2）使用 `go version -m` 记录的包路径进行安装，修复 `staticcheck` 等嵌套命令的 `go install` 失败。
- WSL2 npm 卸载预览和日志会标明目标 nvm Node 版本。

## v0.13.0 - 2026-12-22

### 桌面 GUI

- 应用标签页新增 **WSL2** 区域：按发行版分组列出 APT、DNF、Pacman、Zypper 以及全局 npm、nvm、Cargo、pip、pipx、gem 和 Go 环境的已安装包，显示包管理器、已安装版本和可用更新，并支持通过现有预览批量卸载。
- WSL2 更新现在向底栏报告下载和安装阶段、已下载字节、已知总大小以及根据发行版缓存采样的传输速度。
- 清理标签页新增 WSL2 操作：APT/DNF/Pacman/Zypper 缓存和 autoremove、npm 缓存/npx/日志、pip 缓存、Cargo 注册表和 git 缓存、`gem cleanup`/gem 缓存及 Go 缓存。
- 选择大量应用进行批量卸载时，卸载列表不再折叠成空白条；模态卡片保持高度并可滚动。
- WSL2 发行版标题和操作按钮会换行显示，不再溢出。
- 用户范围的更新和按用户安装的工具现在在提权的 Windows 辅助进程之外运行，而机器范围的 winget 和 GitHub 安装仍共用一个 UAC 提示。

### 提供程序与可靠性

- WSL2 pip 检查会跳过 `/usr/lib` 下由 Debian/Ubuntu 管理的分发包，避免 `RECORD file not found` 失败；WSL2 npm 更新安装检查提供的兼容版本而非 `@latest`，修复旧 Node 版本上的 `EBADENGINE`。
- 主机 npm 更新同样固定为提供的版本；pip 检查优先使用 `python -m pip`，并在启动器拒绝运行时回退到下一个候选。
- 控制台输出解码现在识别带 BOM 和不带 BOM 的 UTF-16LE/UTF-16BE，修复诊断中乱码的 `wsl.exe --status` 输出。
- winget 对用户范围包报告明确的管理员上下文错误；当安装多个版本且提示无可用升级时重试，并在全新安装前移除所有已安装版本。
- Windows 注册表扫描将 Qt maintenance tool 图标路径解析为实际产品可执行文件，并在可执行文件报告较新版本时采用该版本。
- 存在过期重复项时，Roblox 保留最新的已安装条目。

## v0.12.0 - 2026-12-22

### 桌面 GUI

- 来源清理现在也覆盖包管理器之外的存储：在 `~/Programming`、`~/Projects`、`~/Developer`、`~/src` 和 `~/code` 下通过 `CACHEDIR.TAG` 发现的 Cargo `target/` 构建目录（可用 `CHIPACABRA_PROJECT_ROOTS` 覆盖）、Chrome/Brave/Edge 缓存和浏览器更新下载、Zed 与 TabNine 缓存、超过 7 天的临时文件和用户日志，以及 Chipacabra 的 WebView 缓存。macOS 还提供 CoreSimulator dyld 缓存和系统诊断日志清理，只需一次管理员授权。
- 按文件年龄过滤的清理操作在预览时只统计真正会被删除的文件。即使没有活动的更新来源，清理标签页也会保留来源清理区域，并把残留项体积标为可清理而不是可释放。
- Cargo 注册表缓存操作还会清理稀疏注册表索引。
- 隔离区在 CLI 和 GUI 启动时自动按 7 天 / 512 MB 清理，残留项清理说明会提示文件在清理或 `cpc undo` 前仍保留在隔离区。
- macOS 孤立数据检测不再把已安装应用的 helper/companion bundle（Telegram、Bitwarden、Keka 等）或 Chipacabra 自身数据当作残留项。

### CLI

- 新增 `cpc storage [--path <dir>] [--limit N] [--files <MB>] [--json]`，显示指定路径下最大的目录以及可选的大文件。

### 文档

- 以英文、俄文和中文记录了存储清理、隔离区自动清理和 `cpc storage`。

## v0.11.0 - 2026-12-22

### 桌面 GUI

- 清理标签页为每个活动来源添加清理操作：Homebrew 旧版本、未使用依赖和缓存；npm 缓存、旧 npx 包和日志；pip 缓存；Cargo 注册表和 git 缓存；`gem cleanup`、RubyGems 缓存和损坏的 gem 安装；App Store 缓存和下载；GitHub 发布缓存；以及旧的 Chipacabra 操作日志。每个操作都显示预览、大小、确认和结果。
- 清理在底栏显示实时进度（当前项目或命令行、计数，以及总量未知时的动画进度条），并可停止。删除所有残留项改为可取消的后端批量操作，带进度和部分结果。
- 过长的命令输出从尾部截取摘要；Homebrew 部分清理失败时显示简短警告，不再输出整个 `Removing:` 日志。
- 残留项移到来源清理上方，支持删除全部和按组删除，并在加载清理选项时显示加载占位块。
- 窄窗口下底栏进度条移动到文字下方，不再遮挡下载速度。
- Touch ID 设置会说明 macOS 何时需要“完全磁盘访问权限”，并提供打开隐私设置的按钮；清理 `osascript` 错误包装。
- App Store 单项更新和 Homebrew 升级现在转发提供程序进度，包括通过缓存采样估算 Homebrew 下载速度。

### 提供程序与可靠性

- 版本比较正确处理混合字母数字预发布版本（`10.1beta04` > `10.0.3`），不再向 beta 应用推荐旧稳定版降级。
- Sparkle 按构建版本（`sparkle:version`）选择 appcast 项并检查已安装 bundle 的构建号，修复因异常 `shortVersionString`（如 Ghostty 旧提交哈希条目）导致的误报更新。
- Cargo 更新保留原始安装的 features（`--features cli`），重型构建最长等待 60 分钟，并在完成后验证已安装版本。
- `gem` 优先使用 Homebrew Ruby，对受保护目录回退到 `--user-install` 或在 macOS 请求管理员权限，检测返回码为 0 的 `RubyGems` 错误，验证安装版本并过滤损坏扩展警告。
- pip 自升级对 Homebrew 管理的 pip 使用 `--ignore-installed` 回退，删除过期分发元数据并验证最终版本。

## v0.10.0 - 2026-12-21

### 桌面 GUI

- 添加实时安装进度：下载显示已传输大小、总大小和速度，winget 阶段（准备、下载、校验、安装）、重试提示以及底栏中的安装计时器。
- 成功更新的项目在结果到达后立即从更新列表移除；失败项目保留并显示简短的首行错误，完整详情位于活动记录和日志提示中。
- 在禁用的“更新”按钮上悬停时显示“停止”按钮。它会终止当前进程树并停止剩余项目，已完成的更新保持生效。
- 支持从更新标签页、应用标签页和 WSL2 发行版批量卸载，提供统一预览、进度、逐项结果和失败重试。宿主机卸载共享一次 UAC 提示。
- 提权安装 helper 现在自行维护操作日志、历史记录、active-operation journal 和心跳。关闭 GUI 不会中断批次，重启后会重新连接实时进度或记录中断标记。
- 为 GitHub 设备代码添加复制按钮，并列出 GitHub 上的配置 Gist，方便选择并关联另一台机器的 Gist。
- 活动记录最多保留 200 条；历史详情包含更新前后版本和耗时。

### 提供程序与可靠性

- winget 临时网络错误最多重试三次并提供分类错误消息。安装技术变化（PowerShell MSI → MSIX）时先卸载旧版本，失效包尝试直接安装，并在一次重试前关闭阻塞应用。
- pip 拒绝修改自身时通过 `python -m pip` 重试自升级；pip 更新和卸载会传入 `--break-system-packages`，旧版 pip 自动回退。
- 为 GitHub Releases、Roblox、Sparkle、macOS 安装器和 WSL 添加带进度的流式下载。Windows 控制台输出先按 UTF-8 解码，失败后回退 CP866。
- WSL npm 预览不再把 Node 版本文本追加到 shell 命令中。

## v0.9.2 - 2026-12-21

### 桌面 GUI

- 为 GUI 添加英语、俄语和简体中文本地化。默认跟随系统语言（不支持时回退英语），设置中提供 System / English / Русский / 简体中文 选择，可立即切换并持久保存。进度、诊断、历史、清理和来源错误改为带键消息，工具和系统的原始输出保持不变。
- 为 macOS 管理员授权添加 Touch ID 支持。可在设置中于 `/etc/pam.d/sudo_local` 启用 `pam_tid.so`；特权操作通过 `sudo` 使用 Touch ID 认证，并可回退到密码输入。
- 选中的 Mac App Store 更新现在以一次特权批处理执行，只请求一次密码/Touch ID，同时保留每个应用的进度、结果和日志。
- 失败的更新保留在列表中，显示包含具体错误的汇总横幅，并提供重试失败项与打开 Activity 的按钮；来源错误横幅新增“重新检查”。
- Inspector 启动时显示概览，切换标签时不再自动选择第一行。
- 清理属于 root 的 launchd 自启动残留时会请求管理员权限；下载失败和应用扩展产生的误报阻塞提示已移除。

### 来源与可靠性

- Mac App Store 包捕获现在会在下载开始时立即硬链接最新的 `.pkg`，跟踪 inode/大小/mtime，校验归档，快速轮询短暂存在的 `receipt`，必要时回退到已安装的 MAS receipt。
- Sparkle 下载不再受 10 MiB 限制；根据 appcast 长度允许最大 512 MiB 的归档，修复 Keka 等大型更新。
- 在 `docs/gui.md` 和 `docs/development.md`（含俄语与中文镜像）中记录本地化、Touch ID 和 App Store 行为。

## v0.9.1 - 2026-12-21

### 文档与 GUI 细节

- 使用新版三栏 GUI 的高分辨率截图替换旧截图（`overview-dark`、`overview-light`、`wsl2`、`cleanup`、`apps`）。
- 精简并更新 `README.md`、`README.ru.md` 和 `README.zh.md`，加入自适应浅色/深色主题的主图、可折叠截图画廊以及指向 `docs/` 与文档站的简洁目录表。
- 更新 `scripts/build-docs-site.mjs`，在构建文档站时正确重写 HTML `<img src>` / `<source srcset>` 以及嵌套徽章链接。
- 更新 GUI 侧边栏中的版本标识以匹配当前版本。

## v0.9.0 - 2026-12-21

### 桌面 GUI 重构

- 桌面窗口改为三栏布局：左侧导航栏包含各分区实时计数、WSL2 状态、Undo cleanup、Doctor 和 Settings；中间工作区包含统一工具栏（实时搜索、来源过滤、平铺/按来源分组、刷新）和底部操作栏；右侧 Inspector 在宽度小于 840 px 时变为滑出抽屉。默认窗口为 960×660（最小 600×520），支持 System / Dark / Light 主题。
- SolidJS 前端拆分为多个模块（`Sidebar`、`Toolbar`、`UpdatesView`、`AppsView`、`CleanupView`、`ActivityView`、`Inspector`、`Dialogs`）。Inspector 显示发布者、来源与包 ID（可复制）、发现来源、bundle ID、安装路径及在文件管理器中显示、原始版本、可复制的 `cpc` 命令以及带发布页面链接的 release notes。
- **Up to date** 与 **No update source** 合并到 **Apps** 标签页，并提供分段过滤；卸载预览现在也支持已是最新和已跳过的应用，而不仅是待更新应用。新增 Settings（Appearance/GitHub/Gist sync）、带 **Fix all** 的 Environment diagnostics、快捷键（`/`/`⌘K`、`1`–`4`、`⌘R`、`Esc`）以及更安全的 `open_url`/`reveal_path` 命令。
- **Cleanup** 残留项按类别分组，显示可回收空间、风险标签并支持行内删除；修复了长列表被裁剪而无法滚动的问题。
- WSL2 后台结果合并现在覆盖 skipped、up-to-date、leftover 和 unmanaged 条目，并在详细对话框中显示进度错误。

### 来源与提供程序

- 新增 Windows 版 **Roblox** 提供程序（Player 和 Studio）：从 `Roblox*Beta.exe` 读取已安装产品版本，查询 Roblox LIVE client-version API，提供 `setup.rbxcdn.com` 上对应版本的安装程序，并在运行前验证 Authenticode。`winget` 现在跳过 Roblox 引导程序包，注册表扫描会读取真实产品二进制的元数据。
- macOS 新增 Ghostty 的自动 Sparkle 检测：当 `com.mitchellh.ghostty` 具有 `SUPublicEDKey` 但没有 `SUFeedURL` 时，扫描器使用官方稳定 appcast `https://release.files.ghostty.org/appcast.xml`。appcast 解析器现在也支持 `sparkle:fullReleaseNotesLink`。
- GitHub 仓库预览现在将缺失的 `/releases/latest`（HTTP 404）视为没有已发布版本，并显示可操作的警告，而不再报告提供程序 HTTP 404 错误。

### 修复与维护

- 修复 macOS 上 operations checks 的构建，并更新提供程序覆盖与测试。
- 更新英文、俄文和中文文档、README 与 `llms.txt`。

## v0.8.1 - 2026-12-21

### WSL2 与 GUI

- WSL2 检查现在在主机应用列表加载完成后于后台运行，窗口可立即使用，无需等待 WSL2 包。刷新时会丢弃过期的后台结果。
- 页脚显示旋转的 WSL2 进度指示器（即使 Windows 关闭动画也会旋转），包含当前阶段和百分比；点击可打开详细进度窗口，查看阶段记录和错误。
- 成功更新的主机应用会立即移入 **Up to date**，并显示新版本、显示名称和来源，而不是等到下次刷新前消失。

### Windows 更新与卸载

- 修复了 Windows 提权卸载在卸载程序写入错误信息但退出码为 0 时误报失败的问题；注册表清理将已删除的键视为成功，路径清理会短暂重试以适配异步 NSIS 卸载程序。
- 提权的 PowerShell 辅助脚本改为隐藏启动，卸载和包管理器更新时不再闪现控制台窗口。
- Chocolatey 的 MSI 更新（包括 `nodejs`/`nodejs.install`）会传递 Restart Manager 属性，避免 Windows Installer 因等待重启无法重启的进程而卡住近一分钟。页脚在安装或卸载期间也会显示旋转指示器。

## v0.8.0 - 2026-12-21

### 语言生态

- 在 Windows 和 macOS 上新增 `npm`、`nvm`、`cargo`、`pip`、`pipx`、`gem` 和 `go`
  来源；它们的包会进入扫描清单和 **Up to date**，支持带命令预览的更新与卸载，且不会被视为无来源应用。
- 在 WSL2 发行版内加入相同的生态：系统 npm 和每个 nvm Node 版本的全局 npm 包、nvm Node
  版本、`cargo install` 程序、全局 pip 包、pipx 环境、gem 以及 Go 工具。项目仓库、虚拟环境和项目
  `node_modules` 永远不会被检查或更新。
- WSL 生态检查从 `$HOME` 运行，忽略 `/mnt` 和项目内 `node_modules`，清除项目环境覆盖，并且 pip
  只使用全局基础 Python 解释器。
- 更新键和 GUI 行包含生态变体（例如 nvm Node 版本），以便分别更新不同环境；WSL 行会显示其管理器和变体。

### GitHub Releases 与 WSL 规则

- GitHub 配置文件规则可以通过 `distro = "<名称>"` 指向 WSL 发行版。未指定资源模式时优先选择
  Linux 软件包和归档；在以 root 身份安装到发行版内之前，必须匹配规则中的 `sha256` 或 GitHub 资源摘要。
- 规则同步和 skip/upsert 身份包含 `distro`，使主机规则与 WSL 规则保持独立。

### 卸载与 GUI

- 修复了 Windows 提权卸载在卸载程序向 stderr 写入内容但退出码为 0 时误报失败的问题；路径清理会短暂重试，
  避免异步 NSIS 卸载程序产生虚假的“文件正在使用”警告。
- WSL 生态行显示管理器和变体标签，按行锁定 `pacman`，并支持生态包的卸载预览。
- 更新了英文、俄文和中文文档、README、配置示例和 `llms.txt`。

## v0.7.0 - 2026-12-21

### 来源与无来源应用

- **No update source** 现在在所有提供程序运行后计算，并排除已出现在更新、已跳过或已是最新列表中的应用；可识别 `PowerShell` / `PowerShell 7.6.x` 之类的规范化重名，忽略无来源 ARP 条目，并过滤内置 Microsoft AppX 组件。
- 修复 `winget` 表格在宽列坍缩为单个空格时的解析（恢复 Google Chrome 等行），并修复带 Available 列的 `winget list` 解析。
- `winget` 和 `msstore` 显式配置规则现在通过 `winget show` 检查包，并可管理未出现在 `winget upgrade` 表格中的应用。
- **Find source** 同时搜索 GitHub、winget 和 Microsoft Store 包，显示来源与版本候选，保存所选规则并立即检查应用；即使 GitHub 搜索失败，包候选仍然可用。
- 无来源的驱动和系统组件行会说明更新方式：Windows Update、OEM/Intel/NVIDIA 工具、Microsoft Store、Steam、Office Click-to-Run 或 Edge 更新器。

### Desktop GUI 与 Windows

- **No update source** 现在与 WSL、Up to date、Skipped、Leftovers 和 Activity 一样可折叠。
- 底部诊断、刷新和设置按钮统一为 32x32、相同图标、悬停样式和 8px 间距；底部内边距保持对称。
- 修复 Windows 构建/开发问题：`providers::macports` 在所有平台可用且 macOS 辅助函数按 cfg 限制，`lucide-solid` 在 Windows 上为 Vite/Solid 输出 file URL，残留自启动扫描使用 `map_or_else`。

## v0.6.0 - 2026-12-20

### 更新来源与扫描

- Scoop 包从 `~/scoop` 和全局清单发现，Chocolatey 包从 `lib` 目录的 `.nuspec` 发现，MacPorts 端口通过 `port installed` 发现；它们会加入受管理清单并在 GUI 中显示来源。
- Scoop、Chocolatey 和 MacPorts 的更新可通过各自的包管理器卸载。Chocolatey 的升级和卸载通过一次 UAC 提权执行；MacPorts 使用管理员授权提示。
- Windows 新增孤立数据复核扫描（`%APPDATA%`/`%LOCALAPPDATA%`）以及检查计划任务是否指向缺失的可执行文件；新增 `cpc orphans [--json]` 命令。
- Windows 阻塞进程检测改用 Restart Manager API。

### GitHub 来源、认证与同步

- `learn --asset` 和 GUI 新增的安装包下拉框会把显式选择保存到当前 `os-arch` 的 `assets` 中；自动选择不会固定安装包。
- TUI 在 GitHub 搜索结果不明确或为空时提供候选选择器和手动 URL/`owner/repo` 输入；匹配逻辑跟踪 `updated_at` 并增加描述/平台加分；仓库搜索使用 ETag 缓存。
- Gist 同步在并发修改时重试，CLI 和 TUI 在 `skip`/`unskip` 后推送，显示 Gist 链接和上次同步摘要，逐行列出冲突，本地设置使用 `0600` 权限，并新增带确认的 **Delete Gist** 操作。
- `doctor` 检查 Windows Update 驱动来源并显示最近的来源错误；令牌检查显示 API 重置时间；Tauri 登录命令改用文档中的名称。

### GUI、TUI 与文档

- Leftovers 标题显示将释放的总空间；设置中说明 classic 和 fine-grained 令牌的 scope；TUI 底栏报告配置同步错误。
- 更新了英文、俄文和中文文档，包括贡献者 OAuth App 注册说明。

## v0.5.1 - 2026-12-20

### 修复

- 版本比较支持分别报告短版本和数字 build 的 macOS 应用（`5.1.1` + `10` 对应发布标签 `5.1.1.10`），不再为 AmneziaVPN 错误提示更新。
- 添加 GitHub 来源时只检查新规则，不重新扫描所有提供程序和应用；结果直接更新列表、unmanaged 应用和托盘计数。
- 没有更新的受管理应用显示在 **Up to date** 区域及来源，添加来源后应用不再从窗口中消失。
- 跳过的更新列在 **Skipped** 区域并可逐个恢复；**Skip** 和 **Restore** 显示内联加载状态并阻止重复点击。
- 清理后的 leftovers 立即从列表移除，review 说明改为信息提示，已删除条目会被正确清理。

### 桌面 GUI

- 操作按钮高度现在与相邻输入框一致。
- **Activity** 默认折叠，并与 WSL、**Up to date**、**Skipped** 和 **Leftovers** 使用相同的可折叠标题样式。
- 自定义 SVG 和字符图标已替换为支持 tree-shaking 的 `lucide-solid` 按图标导入；小型兼容层为 Solid 2 提供 `splitProps`。

## v0.5.0 - 2026-12-19

### 诊断与来源查找

- 底部的 `doctor` 徽标现在是按钮：打开面板显示所有环境检查、详情和 **Check again**；来源检查错误会逐条列出。
- **No update source** 区域新增 `?` 按钮，解释应用为什么没有可用来源。
- 更智能的 GitHub 搜索：拆分 CamelCase 单词、尝试多组查询、按发布者给仓库所有者评分；`AmneziaVPN` 可以找到 `amnezia-vpn/amnezia-client`。
- **Find source** 打开仓库选择器：显示候选的描述、星标、语言、最后推送时间和 archived/fork 标记，支持手动输入 GitHub 链接或 `owner/repo`，并在保存前预览最新发布版和兼容安装包。
- `cpc learn` 接受 GitHub 链接（含 `.git` 或发布页面路径）；存在歧义时显示更详细的候选。

### GitHub 认证与 API 限额

- GitHub OAuth Device Flow（使用内置的 Chipacabra OAuth 应用）以及个人访问令牌后备方案；点击登录会自动在浏览器打开并显示一次性代码。
- 令牌保存在 macOS Keychain 或 Windows 凭据管理器中；`GITHUB_TOKEN` 和 `GH_TOKEN` 仍作为环境变量后备。密钥不会进入配置文件、日志、诊断或同步文件。
- 新的 **Settings** 对话框：GitHub 登录、输入令牌、显示账号登录名和 API 剩余配额、退出登录。
- 统一的 GitHub 客户端报告认证与限流错误及重置时间；`cpc auth login|status|logout` 和 `cpc doctor` 使用同一账号。

### 配置同步与平台安装包

- 私有 GitHub Gist 同步：设置中的 **Sync across machines** 可启用、关联、立即同步或断开；GUI、CLI、TUI 会在检查前自动拉取，并在 `learn`/skip 后推送。冲突会列出且不会覆盖任一方配置。
- 规则中的 `assets` 映射保存按平台/架构区分的安装包模式（`macos-aarch64`、`windows-x86_64` 等）；旧的 `asset` 仍兼容。GitHub 发布优先选择当前 CPU 架构。
- `cpc sync` 除 `--remote` 外还支持 `--gist` 和 `--id <gist-id-or-url>`。
- 文档和 README 已更新为英语、俄语和中文。

## v0.4.0 - 2026-12-18

重要版本：日常使用体验、后台检查、可撤销的安全清理以及新的来源。

- **发布说明**来自 GitHub Releases、Sparkle 和 Mac App Store（`cpc show`、TUI `n`、GUI **i**）。
- 按规则跳过版本（`cpc skip`/`unskip`、GUI **Skip**、TUI `i`）。
- 安装失败时检测**阻塞进程**；CLI `--close-blockers`、TUI `c`、GUI **Close & retry**。
- **没有更新来源的应用**（`cpc scan --unmanaged`，GUI 的 **No update source** 区域和 **Find source**）。
- **托盘/菜单栏计数器**：图标标题和提示显示更新数量，菜单包含 **Open Chipacabra**、**Check for updates (N)** 和 **Quit Chipacabra**；关闭窗口会隐藏到托盘。
- **`cpc doctor [--json]`**、带退出码 0/10/1 的 `cpc check --json`、`last-check.json`、`history.json` 和 `cpc history`、每日定时任务（LaunchAgent / Task Scheduler）、系统通知、`cpc auto --mode notify|auto`、`auto = true` 白名单和 `cpc upgrade --auto`。
- **隔离区与撤销**：删除的文件和 `.reg` 导出保存在 `<cache>/chipacabra/quarantine/<op-id>/`；`cpc undo [op-id]` 和 GUI **Undo** 可恢复最近一次清理。7 天或 512 MB 后自动清理。
- **残留说明**：原因、大致大小和风险（`safe`、`review`、`risky`）；`cpc leftovers [--json]`；可发现孤立自启动项和 macOS `~/Library` 数据（仅 review）。
- **新来源**：Scoop、Chocolatey、Microsoft Store（`winget --source msstore`）和 MacPorts；更新了来源合并优先级。
- Windows 和 macOS 的卸载/清理在可行时使用隔离区；文档更新为三种语言。

## v0.3.1 - 2026-12-18

- 没有 Windows Update 版本的驱动和更新行现在显示 `latest` 和发布日期，而不是溢出标题。
- 恢复驱动卸载：第三方驱动包通过一次 UAC 提示运行 `pnputil /delete-driver <oemNN.inf> /uninstall /force`；没有已安装包的更新提议会在 Windows Update 中隐藏。
- 卸载预览只显示有意义的说明；加强清理并更新三种语言文档。

## v0.3.0 - 2026-12-18

- **WSL2 卸载与残留**：按包显示卸载预览，清理残留配置和孤立包。
- 通过 Windows Update Agent 的 **Windows 驱动来源**，比较已安装驱动并且只需一次 UAC 提示。
- **配置同步**（`cpc sync --remote <path>` / `CHIPACABRA_SYNC_PATH`），支持三方合并与冲突报告。
- **可靠的 Windows 卸载**：机器级应用通过一个提权助手卸载；MSI 1605 错误回退为直接清理；根据卸载程序路径推断安装目录；记录操作日志。
- **GUI 刷新**：带真实阶段的全宽进度条、扁平单块布局、搜索移到来源过滤旁、默认折叠的 WSL/Leftovers 区域、不再显示重复关闭按钮。

## v0.2.0 - 2026-12-18

- 通过 `apt`、`dnf`、`pacman` 和 `zypper` 的 **WSL2 包更新**；一个发行版失败不会影响其他发行版。
- **GUI 中的 WSL 区域**：计数、包管理器和每个发行版的更新按钮；主 Update 和 Select all 只作用于主机应用。
- 孤立卸载条目和损坏快捷方式的 **Leftovers 清理**，带删除和确认；过时条目不再出现在更新列表。
- Windows GUI 中的**卸载预览和执行**；CLI/TUI 显示 `wsl:<distro>` 更新和 leftover 行。

## v0.1.1 - 2026-12-18

- **Mac App Store 可靠性**：如果 `mas` 在下载后卡住，用 `/usr/sbin/installer` 安装保存的 `.pkg`，恢复 receipt 并验证安装版本；停止残留的 `mas` 进程。
- 缺少 `mas` 时通过 Homebrew 自动安装；修复管理员权限下 `mas` 的运行环境。
- 失败的更新保留可重试，成功的行立即从列表移除；Sparkle 重试并使用缓存后备；GUI 增加来源过滤、全宽错误、长版本和逗号分隔版本处理以及更大的垃圾桶图标。

## v0.1.0 - 2026-12-17

- 首个公开版本：Windows 扫描器（注册表、Program Files、AppX/MSIX）、`winget` 来源、GitHub Releases 来源和 `cpc learn` 规则、安装程序验证、CLI 和 TUI；二进制重命名为 `cpc`。
- macOS 支持：`.app`/Spotlight/`system_profiler` 清单、Homebrew cask 和 formula、Mac App Store、Sparkle appcast、原生应用图标、带可选残留和一次管理员提示的 macOS 卸载预览。
- Windows 和 macOS 的桌面 GUI（Tauri v2 + SolidJS），使用不透明窗口和 macOS 原生 overlay 标题栏；`apps.toml` 配置文件和为同步准备好的结构。
