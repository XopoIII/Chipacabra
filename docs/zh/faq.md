# FAQ

[English](../faq.md) · [Русский](../ru/faq.md) · 简体中文

## 支持哪些平台？

Windows（包括 WSL2 发行版内的软件包）、macOS 和 Linux（XDG 桌面条目、Flatpak、Snap、`apt`/`dnf`/`pacman`/`zypper`/`apk` 发行版软件包、GitHub 发布和语言生态）。

## 为什么是“个人优先”？

它是为个人机器打造的——一台 Windows PC、一台 MacBook 和 Linux 桌面。不承诺支持，也不承诺路线图。`apps.toml` 配置文件描述个人机器，永远不会进入仓库。

## Chipacabra 与 UniGetUI、Topgrade 或直接使用 winget/brew 有何不同？

这些工具部分重叠，但解决的是不同问题：

- **[UniGetUI](https://github.com/marticliment/UniGetUI) 目前更有优势的地方：**
  UniGetUI 是由 Devolutions 支持的成熟产品，拥有 Authenticode 签名发布包、庞大社区以及完整的包管理器目录，适合浏览、搜索和安装新软件（支持 `.NET Tool`、`vcpkg`、`PowerShell Gallery` 以及软件包清单导入导出）。如果你主要需要一个带签名的包管理器图形商店，尤其是推荐给普通用户，UniGetUI 是很好的选择。
- **Chipacabra 的不同之处：**
  - **清单优先，而非包管理器优先：** Chipacabra 先扫描机器上真实安装的软件（Windows Uninstall 注册表、Program Files、AppX/MSIX、macOS `.app` 包、XDG `.desktop` 以及 `PATH` 中的独立工具和 AI CLI），能发现绕过 `winget` 或 `brew` 手动安装的应用，并通过 `cpc learn` 绑定到经验证的 GitHub Releases。
  - **覆盖包管理器之外的来源：** GitHub Releases、Sparkle appcast、Mac App Store、Roblox、WSL2 发行版（系统包管理器 + 全局语言生态），以及独立的 **System** 分区覆盖 Windows Update、Windows 驱动、macOS `softwareupdate`、Linux 发行版软件包与 `fwupd` 固件。
  - **透明执行与直连下载验证：** 通过 `winget` 或 `brew` 更新时，Chipacabra 不会代理或替换它们，而是直接运行原生 CLI 命令（可通过 `cpc upgrade --dry-run` 或检查器提前查看）。对于包管理器之外的直连下载，强制检查 SHA-256、平台签名（`WinVerifyTrust`、`codesign` + `spctl`、Sparkle EdDSA）、**发布者连续性**（`trust.json` 拒绝意外更换签名者或证据降级）以及可选版本冷静期（`auto_cooldown_days`）。
  - **可撤销的残留清理：** 检测孤立卸载项、损坏快捷方式、自启动项和孤立应用数据（区分 `safe`/`review`/`risky`），移入隔离区并支持 `cpc undo` 恢复。
  - **零遥测与原生 Rust：** 无分析上报或默认开启的遥测，提供确定性 `--json` 输出，同一套 Rust 核心驱动 CLI、TUI 和 Tauri GUI（`cargo install chipacabra-cli` 可直接从源码编译安装）。
- **对比 Topgrade 或原生 CLI：** Topgrade 按顺序批量执行各类更新器，原生 `winget`/`brew` 只了解自身管理的包；Chipacabra 提供统一清单、`--dry-run` 执行计划、发布说明、按版本 `skip`/`pin`、精细自动更新策略（`auto = true` + 冷静期）以及可撤销清理。

## 有签名的发布版本或安装程序吗？

还没有。GitHub Releases 会附上预编译的 CLI `cpc` 归档和桌面 GUI 安装包（macOS 的 `Chipacabra.app` 与 DMG、Windows 的当前用户 NSIS 安装程序，以及 Linux 归档、`.AppImage` 和 `.deb`），以及 `SHA256SUMS` 和 GitHub
构建来源证明。它们尚未代码签名或公证；macOS 应用只有 ad-hoc 签名，Linux 归档也未签名，因此 SmartScreen
和 Gatekeeper 可能会警告。请使用快速开始脚本安装，或从源码构建。从浏览器下载的 DMG 首次启动需手动确认一次（**打开** 或 **仍要打开**）；安装脚本会自行校验校验和并移除隔离标记。

## 为什么 `cargo install chipacabra-cli` 安装的是旧版本？

正式版本标签会通过 `.github/workflows/release.yml` 自动将 `chipacabra-core`、`chipacabra-app` 和 `chipacabra-cli` 发布到 crates.io，因此 `cargo install chipacabra-cli` 会安装最新稳定版。要试用 `main` 上尚未发布的改动，请在检出目录中执行 `cargo install --path crates/chipacabra-cli`，或运行 `cargo build --release`。

## 需要为每个应用写规则吗？

不需要。`winget`、`wsl`、`linux`、`flatpak`、`snap`、`brew`、`appstore`、`sparkle`、语言生态（`npm`、`nvm`、`cargo`、`pip`、`pipx`、`gem`、`go`）以及 CLI 扫描器会自行发现更新（WSL2 内适用于语言生态）。规则只用于 GitHub Releases 映射（主机或带 `distro` 的 WSL 规则）以及固定版本/静默参数。Codex CLI 等流行的独立 AI CLI 已内置仓库；其他工具请使用 `cpc learn`。

## 安装程序如何验证？

在已知校验和时检查 SHA-256，然后在 Windows 上验证 Authenticode，在 macOS 上验证 codesign + Gatekeeper，Sparkle 更新还会验证 EdDSA 签名。在 Linux 上，下载的 GitHub 资源必须提供匹配的 SHA-256，发行版软件包依赖其仓库签名。无法验证的文件会被删除并拒绝。详情见 [安全与信任](security.md)。

## Chipacabra 在 Linux 上以 root 运行吗？

不会。Chipacabra 以普通用户运行，只为单条包管理器命令提权：在终端完成交互式 `sudo -v` 授权后使用 `sudo`，或在桌面上使用 `pkexec`。以 root 运行 `cpc` 本身时，特权操作会被拒绝。

## 运行 `learn` 时配置文件会怎样？

`learn` 会合并到同名同来源的现有 GitHub 规则：未提供的 `--asset` 或 `--silent-args` 保留原值，而 `pin` 和 `sha256` 始终保留。

## WSL 软件包如何卸载？

WSL 软件包属于 Linux 发行版，通过其包管理器（`apt`、`dnf`、`pacman`、`zypper`、`apk`）以 root 身份或通过生态工具（`npm`、`nvm`、`cargo`、`pip`、`pipx`、`gem`、`go`）以默认用户身份卸载。GUI 会显示将在发行版内运行的命令。只列出和更新全局包；项目仓库及本地依赖不会被改动。通过 GitHub 安装的 WSL 包需手动管理。

## 在 Linux 上如何卸载应用？

发行版软件包通过拥有其桌面条目或可执行文件的包管理器卸载（`dpkg-query -S`、`pacman -Qo`、`rpm -qf` 或 `apk info -W`），Flatpak 应用使用 `flatpak uninstall`，Snap 包使用 `snap remove`。安装在 `~/.local` 下的用户级桌面条目和二进制文件会移入隔离区。特权命令使用 `sudo` 或 `pkexec`；Chipacabra 本身从不以 root 运行。

## 什么是 Leftovers？

文件已消失的孤立 Windows 卸载条目、开始菜单或桌面上损坏的 `.lnk` 快捷方式，以及 Linux 包管理器报告的残留配置或孤立包。它们不会出现在更新中，可以在 GUI 的 Leftovers 区域清理，或通过 `cpc check` 的输出看到。

## 更新包括驱动程序吗？

在 Windows 上，`drivers` 来源会通过 Windows Update Agent 查询 Microsoft Update 提供的驱动更新，与已安装的驱动版本比较，并通过一次提权提示安装选中的更新。卸载驱动行会用 `pnputil` 移除绑定的第三方驱动包，或在没有已安装包时隐藏 Windows Update 中的提议；移除驱动可能导致设备在 Windows 重新安装驱动前无法工作。

## 什么是 macOS 卸载预览？

在移除 macOS 应用前，Chipacabra 会列出发现的残留（缓存、偏好设置、容器、launch agents/daemons、收据、临时文件、隐私权限等）及其大小和风险标记。只删除选中的项目，涉及系统文件夹时只请求一次管理员权限。
