# <img src="crates/chipacabra-gui/icons/icon.svg" width="40" height="40" alt="Chipacabra 图标" align="absmiddle"> Chipacabra

[English](README.md) · [Русский](README.ru.md) · 简体中文

[![发布版本](https://img.shields.io/github/v/release/XopoIII/Chipacabra?style=flat-square&color=61afef)](https://github.com/XopoIII/Chipacabra/releases)
[![crates.io](https://img.shields.io/crates/v/chipacabra-cli?style=flat-square&color=fc8d62)](https://crates.io/crates/chipacabra-cli)
[![CI](https://img.shields.io/github/actions/workflow/status/XopoIII/Chipacabra/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/XopoIII/Chipacabra/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.101%2B-dea584?style=flat-square)](rust-toolchain.toml)
[![许可证](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-50a14f?style=flat-square)](LICENSE-MIT)

**面向 Windows、macOS 和 Linux 的本机清单优先软件更新工具。** 先扫描机器上真正已安装的软件（包括包管理器之外的应用和独立 AI CLI），透明委托给你已在使用的包管理器，在运行前验证每个直连安装程序，通过可撤销隔离区清理残留，并支持 CLI（`cpc`）、交互式 TUI 或桌面 GUI — 零遥测。

> [!NOTE]
> 这是 [@Xopoiii](https://github.com/Xopoiii) 的个人项目，首先为自己的机器而做。不承诺支持，暂未购买代码签名证书——预编译归档附带 `SHA256SUMS` 与 GitHub 构建来源证明（`gh attestation verify`），CLI 也可直接从源码构建（`cargo install chipacabra-cli`）；请谨慎使用。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/zh/gui-overview-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/zh/gui-overview-light.png">
    <img src="docs/screenshots/zh/gui-overview-dark.png" width="840" alt="Chipacabra 桌面 GUI — 更新与检查器">
  </picture>
  <br>
  <sub>桌面 GUI（One Dark / One Light）— 三栏布局，支持原生应用图标、发布说明和软件包检查器</sub>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/zh/tui-overview-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/zh/tui-overview-light.png">
    <img src="docs/screenshots/zh/tui-overview-dark.png" width="840" alt="Chipacabra 交互式 TUI — 更新与实时检查器">
  </picture>
  <br>
  <sub>交互式 TUI（<code>cpc tui</code>）— 自适应三栏终端界面，支持鼠标与键盘操作、实时检查器及 Terminal / One Dark / One Light 主题</sub>
</p>

<details>
<summary>更多截图 — 浅色主题、WSL2、残留清理、应用列表与 TUI 界面</summary>
<br>
<p align="center">
  <img src="docs/screenshots/zh/gui-overview-light.png" width="48%" alt="桌面 GUI — One Light 浅色主题">
  <img src="docs/screenshots/zh/gui-wsl2.png" width="48%" alt="桌面 GUI — WSL2 发行版更新">
  <br>
  <sub>GUI · One Light 浅色主题 &nbsp;·&nbsp; GUI · WSL2 发行版（<code>apt</code>、<code>pacman</code>、全局语言生态）</sub>
</p>
<p align="center">
  <img src="docs/screenshots/zh/gui-cleanup.png" width="48%" alt="桌面 GUI — 残留清理与来源缓存维护">
  <img src="docs/screenshots/zh/gui-apps.png" width="48%" alt="桌面 GUI — 应用列表、WSL2 与查找来源">
  <br>
  <sub>GUI · 残留清理、隔离区撤销与来源缓存 &nbsp;·&nbsp; GUI · 已最新、WSL2 与无来源应用（<code>查找来源</code>）</sub>
</p>
<p align="center">
  <img src="docs/screenshots/zh/tui-cleanup.png" width="48%" alt="交互式 TUI — 残留清理与维护">
  <img src="docs/screenshots/zh/tui-apps.png" width="48%" alt="交互式 TUI — 应用列表与检查器">
  <br>
  <sub>TUI · 残留清理与来源维护 &nbsp;·&nbsp; TUI · 应用分类视图与实时检查器</sub>
</p>
</details>

## 核心特性

- **真实清点与多来源检查** — 扫描 Windows、macOS 和 Linux 上实际安装的应用，检查 `winget`、`roblox`、Scoop、Chocolatey、Microsoft Store、Windows Update 驱动、Homebrew、MacPorts、Mac App Store、Sparkle、GitHub Releases、WSL2 发行版、Linux 发行版软件包（`apt`、`dnf`、`pacman`、`zypper`、`apk`）、通过 `paru`/`yay`/`pikaur` 在交互式终端中更新 Arch AUR、Flatpak、Snap 及全局语言生态（`npm`、`nvm`、`cargo`、`pip`、`pipx`、`gem`、`go`）。参见 [扫描、更新来源与验证](docs/zh/providers.md) 与 [WSL2 更新](docs/zh/wsl.md)。
- **CLI 工具与 AI 助手** — 发现 `PATH` 和用户 bin 目录中的独立可执行文件（Codex CLI、Claude Code、Gemini CLI、Antigravity CLI 及任何其他 CLI），并通过其包管理器或经过验证的 GitHub Releases 资源（强制 SHA-256 与原子替换二进制）更新。
- **安装前严格验证与透明执行** — 对于包管理器（`winget`、`brew`、`apt` 等），Chipacabra 直接调用原生 CLI，并在运行前展示确切命令（`cpc upgrade --dry-run`、`cpc show` 与检查器）。对于直连下载（GitHub Releases、Sparkle、Roblox、独立 CLI），强制验证 SHA-256、Authenticode / codesign + Gatekeeper / Sparkle EdDSA 及**发布者连续性**（`trust.json`），支持可选冷静期（`auto_cooldown_days`）；无法验证的文件一律拒绝运行。参见 [安全与信任](docs/zh/security.md)。
- **自启动项清单与可逆管理** — 扫描 Windows 的 `Run`/`RunOnce`、启动文件夹、计划任务、服务、驱动与扩展点，macOS 的 `launchd` 与 BTM 后台项，以及 Linux 的 `systemd`、XDG 自启动与 `cron`/`rc.local`，按**应用**、**任务与脚本**、**服务**、**扩展**分标签展示，支持停止/启动、启用/禁用以及带隔离区撤销的删除（`cpc startup`）。
- **安全卸载与残留清理** — 卸载前预览残留项，清理文件移入隔离区支持撤销（`cpc undo`），并检测孤立卸载条目、损坏快捷方式、自启动项和 WSL 残留（`cpc leftovers`）。
- **定时任务与配置同步** — 支持每日定时检查（`cpc schedule`）、环境诊断（`cpc doctor`）、操作历史（`cpc history`），以及通过本地路径或私有 GitHub Gist 同步 `apps.toml`（`cpc sync`）。

## 为什么选择 Chipacabra？（对比 UniGetUI、Topgrade 或原生 CLI）

Chipacabra 不是软件商店，也不是对 `winget` 的黑盒封装。如果你需要一个成熟、经过代码签名的包管理器商店来浏览并安装新软件，[UniGetUI](https://github.com/marticliment/UniGetUI) 非常出色。Chipacabra 解决的是不同的问题：

- **从真实本机清单出发** — 发现绕过 `winget` 或 `brew` 手动安装的应用，以及 `PATH` 中的独立工具与 AI CLI，并可通过 `cpc learn` 绑定到经验证的 GitHub Releases。
- **超越包管理器** — 在同一处覆盖 Sparkle、Mac App Store、Roblox、WSL2 发行版、系统更新、Windows 驱动与 Linux 固件（`fwupd`）。
- **透明执行与直连验证** — 通过 `cpc upgrade --dry-run` 或检查器查看确切的底层命令与验证链，强制发布者连续性（`trust.json`），零遥测。
- **可撤销清理** — 发现孤立注册表项、损坏快捷方式、自启动残留和应用数据残留，移入隔离区并支持 `cpc undo` 一键恢复。

完整对比见 [FAQ](docs/zh/faq.md#chipacabra-与-unigetuitopgrade-或直接使用-wingetbrew-有何不同)。

## 快速开始

用一条命令安装最新的 Chipacabra 桌面应用和 `cpc` CLI。

macOS 和 Linux：

```sh
curl -fsSL https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.sh | sh
```

Windows（PowerShell）：

```powershell
irm https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.ps1 | iex
```

Homebrew（macOS 桌面应用与 CLI，Linux CLI）：

```sh
brew tap XopoIII/tap
brew install --cask chipacabra   # macOS 桌面应用
brew install cpc                 # CLI 与交互式 TUI
```

Scoop（Windows CLI）：

```powershell
scoop bucket add xopoiii https://github.com/XopoIII/scoop-bucket
scoop install xopoiii/cpc
```

安装脚本会在安装前用 `SHA256SUMS` 校验两个归档。macOS 上会把 `Chipacabra.app` 装到
`/Applications`（需要时会请求管理员权限）并在 Launch Services 注册，把 `cpc` 装到
`~/.local/bin` 并在缺少时写入 zsh 配置。Linux 上会把 `cpc` 和桌面应用装到 `~/.local/bin`，并在 `~/.local/share/applications` 添加桌面条目。Windows 上会为当前用户安装桌面应用并创建开始菜单和桌面快捷方式，把
`cpc.exe` 装到 `%LOCALAPPDATA%\Programs\chipacabra`（并加入用户 `PATH`）。安装完成后，
脚本会询问要启动桌面应用、`cpc tui` 还是什么都不启动。要固定版本、仅安装 `cpc`
（跳过桌面应用）或更换目录，请设置 `CHIPACABRA_VERSION=vX.Y.Z`、`CHIPACABRA_CLI_ONLY=1`、
`CHIPACABRA_INSTALL_DIR`、`CHIPACABRA_APP_DIR`（macOS）或
`CHIPACABRA_LAUNCH=gui|tui|none`；`CHIPACABRA_NO_LAUNCH=1` 可跳过询问。若想先检查脚本，
可先把它下载为文件再运行。

也可以从 [GitHub Releases](https://github.com/Xopoiii/Chipacabra/releases) 手动下载预编译归档：

| 归档 | 平台 |
| --- | --- |
| `cpc-x86_64-pc-windows-msvc.zip` | Windows x64 CLI（`cpc.exe`） |
| `chipacabra-gui-x86_64-pc-windows-msvc-setup.exe` | Windows x64 桌面应用 |
| `cpc-aarch64-apple-darwin.tar.gz` | macOS Apple Silicon CLI（`cpc`） |
| `chipacabra-gui-aarch64-apple-darwin.dmg` | macOS Apple Silicon 桌面应用（DMG） |
| `chipacabra-gui-aarch64-apple-darwin.tar.gz` | macOS Apple Silicon 桌面应用（`Chipacabra.app`） |
| `cpc-x86_64-apple-darwin.tar.gz` | macOS Intel CLI（`cpc`） |
| `chipacabra-gui-x86_64-apple-darwin.dmg` | macOS Intel 桌面应用（DMG） |
| `chipacabra-gui-x86_64-apple-darwin.tar.gz` | macOS Intel 桌面应用（`Chipacabra.app`） |
| `cpc-x86_64-unknown-linux-gnu.tar.gz` | Linux x64 CLI（`cpc`） |
| `chipacabra-gui-x86_64-unknown-linux-gnu.tar.gz` | Linux x64 桌面应用 |
| `Chipacabra-x86_64.AppImage` | Linux x64 桌面应用（`.AppImage`，附带用于 AppImageUpdate / Gear Lever 的 `.zsync`） |
| `chipacabra-gui-x86_64-unknown-linux-gnu.deb` | Linux x64 桌面应用（`.deb`） |

解压前请将每个归档哈希与 `SHA256SUMS` 中对应行比对。归档、安装程序、校验和及安装脚本
带有 GitHub 构建来源证明（`gh attestation verify <archive> --repo Xopoiii/Chipacabra`）。
每个版本还包含 `SIGNING.txt`，说明产物是否已代码签名。在配置仓库签名 secret 之前，
版本不会进行代码签名或公证（见[包管理器清单](docs/zh/packaging.md#签名)），因此
SmartScreen 和 Gatekeeper 可能会提示警告；目前 macOS 应用仅有 ad-hoc 签名，Windows
安装程序、Linux 归档、`.AppImage` 和 `.deb` 包也未签名。没有 Apple Developer ID 时，
从浏览器下载的 DMG 中的应用首次启动需手动确认一次（右键 **打开**，或
**系统设置 → 隐私与安全性 → 仍要打开**）；安装脚本在自行校验 SHA-256 后会移除隔离标记。

从源码构建需要 **Rust 1.101+**（桌面 GUI 另需 **Node.js 22.12+**）。

```sh
# 从源码安装 CLI（`cpc`）
cargo install --path crates/chipacabra-cli

cpc scan                  # 列出已安装应用
cpc check                 # 检查所有来源的更新
cpc tui                   # 交互式更新界面
cpc upgrade --all         # 安装所有可用更新
cpc learn "Krita"         # 搜索并添加 GitHub/包管理器来源
```

**桌面 GUI**（Tauri v2 + SolidJS 2）：

```sh
cd crates/chipacabra-gui/ui && npm install && cd ..
./ui/node_modules/.bin/tauri dev     # Windows: ui\node_modules\.bin\tauri.cmd dev
```

私有机器规则保存在已被 git 忽略的 `apps.toml` 中（示例见 [`configs/apps.example.toml`](configs/apps.example.toml)）。

## 文档

完整的英文、俄文和简体中文文档发布于 **[xopoiii.github.io/Chipacabra/zh/](https://xopoiii.github.io/Chipacabra/zh/)**：

| 指南 | 内容 |
| --- | --- |
| [CLI 与 TUI](docs/zh/cli.md) | `cpc` 命令、参数、TUI 快捷键、定时任务与日志 |
| [桌面 GUI 与卸载](docs/zh/gui.md) | 窗口布局、检查器、Settings/Gist 同步、卸载预览与残留清理 |
| [配置文件 (`apps.toml`)](docs/zh/profile.md) | 规则字段、版本固定、安装包筛选与 `learn` 合并 |
| [来源与验证](docs/zh/providers.md) | 扫描器、支持的更新来源、签名与 SHA-256 校验 |
| [WSL2 更新](docs/zh/wsl.md) | 发行版发现、系统包管理器、WSL 语言生态与 GitHub 规则 |
| [安全与信任](docs/zh/security.md) | 验证策略、威胁模型与 [`SECURITY.md`](SECURITY.md) |
| [构建与开发](docs/zh/development.md) | 目录结构、构建、测试与 lint 检查 |
| [FAQ](docs/zh/faq.md) | 支持平台、发布方式、crates.io 与常见问题 |

另见：[文档目录](docs/zh/README.md) · [参与贡献](CONTRIBUTING.md) · [更新日志](CHANGELOG.zh.md) · [发布说明](RELEASE_NOTES.zh.md)

## 许可证

采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双重许可。
