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

仅当配置了下方的签名 secret 时，发布产物才会进行代码签名和公证。未配置时 workflow
保持未签名路径：Windows 和 Linux 产物未签名，macOS GUI 应用仅做 ad-hoc 签名，且每个
版本都会附带 `SIGNING.txt` 资源说明各平台的签名状态。密钥和证书绝不会保存到仓库、
生成的清单或发布归档中；代码签名 secret 与用于签名更新产物的
`TAURI_SIGNING_PRIVATE_KEY` 相互独立。

### Windows Authenticode

配置以下 GitHub Actions secret：

- `WINDOWS_CERTIFICATE`：base64 编码的 PFX 代码签名证书（例如在 PowerShell 中运行
  `[Convert]::ToBase64String([IO.File]::ReadAllBytes('certificate.pfx'))`）；
- `WINDOWS_CERTIFICATE_PASSWORD`：PFX 文件密码。

workflow 会把证书导入 runner 的 `CurrentUser\My` 存储，使用 `signtool` 为 `cpc.exe`
签名（SHA-256 摘要与 DigiCert 时间戳），并把 `certificateThumbprint`、
`digestAlgorithm: sha256` 和 `timestampUrl` 传给 Tauri 构建，使 GUI 可执行文件和 NSIS
安装程序在 Tauri 生成 Minisign 更新签名之前完成 Authenticode 签名。随后 workflow 用
`Get-AuthenticodeSignature` 验证每个已签名产物。若未配置 secret，同一构建保持未签名，
`SIGNING.txt` 也会如实标注。

### macOS Developer ID 与公证

配置以下 GitHub Actions secret：

- `MACOS_CERTIFICATE`：base64 编码的 Developer ID Application `.p12` 证书（例如
  `openssl base64 -A -in certificate.p12 -out certificate-base64.txt`）；
- `MACOS_CERTIFICATE_PASSWORD`：`.p12` 文件密码；
- `MACOS_SIGNING_IDENTITY`：身份名称，例如
  `Developer ID Application: Your Name (TEAMID)`；
- 公证凭据：要么使用 App Store Connect API 密钥（`MACOS_NOTARY_KEY` 为 base64 编码
  的 `.p8` 密钥，另需 `MACOS_NOTARY_KEY_ID` 和 `MACOS_NOTARY_ISSUER`），要么使用
  Apple ID（`MACOS_NOTARY_APPLE_ID`、`MACOS_NOTARY_PASSWORD`（app-specific password）
  和 `MACOS_NOTARY_TEAM_ID`）。

workflow 会把证书导入临时钥匙串，为 `cpc` CLI 可执行文件启用 hardened runtime 并加
时间戳签名，并让 Tauri 为 GUI 应用包签名和公证。随后 workflow 对 DMG 进行公证与装订，
执行 `codesign --verify --deep --strict`、`codesign -dv`、`spctl --assess` 和
`xcrun stapler validate` 验证（任何检查失败都会使构建失败），最后删除钥匙串和 API
密钥。未配置签名 secret 时，macOS 应用保持 ad-hoc 签名，CLI 可执行文件保持未签名。

### 用户会看到什么以及如何验证

未签名的 Windows 安装程序会触发 Microsoft Defender SmartScreen 的“unknown publisher”
警告；已签名构建会显示发布者名称，但新证书仍可能需要时间积累 SmartScreen 信誉。未签名
或 ad-hoc 的 macOS 构建会触发 Gatekeeper 警告（“unidentified developer” /
“cannot be verified”）；Developer ID + 公证 + 装订可让下载的应用正常打开。Linux 软件包
不签名，依赖 `SHA256SUMS` 和仓库签名。

每个版本都包含 `SHA256SUMS` 和 `SIGNING.txt` 状态文件，所有资源都带有 GitHub 构建来源
证明。验证下载的资源：

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <asset> --repo Xopoiii/Chipacabra
```

在 Windows 上可用 `Get-AuthenticodeSignature <file>`（状态为 `Valid`）或
`signtool verify /pa /v <file>` 验证 Authenticode。在 macOS 上可用
`codesign --verify --deep --strict Chipacabra.app`、
`spctl --assess --type execute Chipacabra.app` 和
`xcrun stapler validate Chipacabra.app` 验证应用或 DMG；CLI 可执行文件可用
`codesign --verify --strict cpc` 验证。
