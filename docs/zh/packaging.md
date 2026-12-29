# 包管理器清单

[English](../packaging.md) · [Русский](../ru/packaging.md) · 简体中文

Chipacabra 会在每次发布时根据发布资源生成可直接提交的包管理器清单。这些清单会放在
GitHub Release 的 `chipacabra-packaging.tar.gz` 中；它们不会自动发布到外部仓库。

## 本地生成

在 `dist/` 中准备发布资源（或从发布页下载）并运行：

```sh
python scripts/build-package-manifests.py \
  --version 0.25.1 \
  --dist dist \
  --out target/packaging \
  --date 2026-12-28
```

脚本需要以下八个发布资源：

- `chipacabra-gui-x86_64-pc-windows-msvc-setup.exe`
- `cpc-x86_64-pc-windows-msvc.zip`
- `chipacabra-gui-aarch64-apple-darwin.dmg` 和
  `chipacabra-gui-x86_64-apple-darwin.dmg`
- `cpc-aarch64-apple-darwin.tar.gz` 和 `cpc-x86_64-apple-darwin.tar.gz`
- `cpc-x86_64-unknown-linux-gnu.tar.gz`
- `Chipacabra-x86_64.AppImage`

脚本会生成确定性的 `dist/chipacabra-packaging.tar.gz`，其中包含：

- `winget/manifests/x/Xopoiii/...` — 按 `microsoft/winget-pkgs` 目录布局组织的 WinGet
  多文件清单：`Xopoiii.Chipacabra`（GUI NSIS 安装程序）和 `Xopoiii.Chipacabra.CLI`
  （便携式 `cpc.exe`）；
- `homebrew/Casks/chipacabra.rb` — macOS DMG 的 Homebrew cask；
- `homebrew/Formula/cpc.rb` — macOS 和 Linux 上 `cpc` CLI 的 Homebrew formula；
- `scoop/cpc.json` — Windows CLI 压缩包的 Scoop 清单；
- `aur/chipacabra-bin/` — AUR `PKGBUILD`、`.SRCINFO`、桌面入口和图标。

所有输出只取决于资源字节、版本和 `--date`，因此相同输入的两次运行会产生逐字节相同的
文件和归档。缺少或为空的资源会在写入任何内容前导致失败。

## 验证

```sh
python scripts/test_package_manifests.py
```

在安装了 WinGet 的 Windows 上，提交 pull request 前请验证生成的 WinGet 清单：

```sh
winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/0.25.1
winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/CLI/0.25.1
```

发布用的 Linux runner 没有 `winget validate`，因此发布工作流通过测试套件和严格的资源
检查进行离线验证；提交时请在本机运行 WinGet 验证。

## 发布工作流

`.github/workflows/release.yml` 会在组装好发布资源和更新清单后运行生成器。生成的
`chipacabra-packaging.tar.gz` 会加入 `SHA256SUMS`、纳入构建来源证明，并随发布资源一起
上传。重新运行发布工作流会重新生成并替换它。打标签前请运行
`sh scripts/release-checklist.sh --dry-run`；见[发布检查清单](release-checklist.md)。

## 提交通道

这些通道需要维护者账号和外部审核；只有通道正式可用后，才更新主 README 中的安装说明。

- **WinGet**（`Xopoiii.Chipacabra`、`Xopoiii.Chipacabra.CLI`）：fork
  `microsoft/winget-pkgs`，从归档中把两个版本目录复制到 `manifests/x/Xopoiii/`，验证
  后提交 pull request。安装程序目前未签名；WinGet 接受未签名清单，但签名可以消除
  SmartScreen 警告。
- **Homebrew tap**：将 `Casks/chipacabra.rb` 和 `Formula/cpc.rb` 发布到
  `Xopoiii/homebrew-tap` 仓库（或在 macOS 签名/公证满足其政策后提交到
  `homebrew/cask`）。
- **Scoop**：将 `bucket/cpc.json` 放入 Scoop bucket 仓库，或提交到
  `ScoopInstaller/Main`。
- **AUR**：发布归档中的 `chipacabra-bin` 目录；手动修改 PKGBUILD 后用
  `makepkg --printsrcinfo` 重新生成 `.SRCINFO`。

## 签名

清单可用于当前的未签名产物，但要在首次运行时获得干净的信任体验，仍需要 Windows
Authenticode 签名以及 macOS Developer ID 签名和公证。该工作记录在本地工作计划中；
密钥和证书绝不会保存到仓库或生成的清单里。
