# 发布检查清单

[English](../release-checklist.md) · [Русский](../ru/release-checklist.md) · 中文

在创建发布标签前使用本清单。自动化部分是安全的本地试运行：它运行打包验证和所有发布时
仓库检查，不会修改 git、访问网络或外部软件渠道：

```sh
sh scripts/release-checklist.sh --dry-run
```

CI 在每次推送的静态检查任务中运行相同的试运行。带 `--dry-run` 时脚本打印标签和 push
命令但不创建任何内容。不带 `--dry-run` 时，只有检查通过、工作区干净且标签不存在时才会
创建本地带注释标签 `vX.Y.Z`；push 标签始终手动执行。底层命令见
[包管理器清单](packaging.md) 和[构建与开发](development.md)。

## 试运行验证的内容

- **项目版本：** `Cargo.toml` workspace 版本与 `chipacabra-core`/`chipacabra-app` 依赖
  版本、`crates/chipacabra-gui/Cargo.toml`、`tauri.conf.json`、`ui/package.json`、
  `ui/package-lock.json` 两个版本字段以及 `Sidebar.tsx` 中的 GUI 版本必须一致，与发布
  workflow 的 preflight 检查相同。
- **打包验证：** `python3 scripts/test_package_manifests.py` 使用合成资源生成并检查
  WinGet（GUI 和 CLI）、Homebrew cask/formula、Scoop 和 AUR 输出，验证归档确定性并在缺少
  资源时失败；`python3 scripts/test_deployment_templates.py` 验证无人值守部署模板。
- **社区文件：** `python3 scripts/check-community.py` 检查 issue 模板、私有安全公告链接、
  `CONTRIBUTING.md` 以及本清单脚本的关联检查。
- **签名钩子：** `python3 scripts/check-release-signing.py` 检查发布 workflow 的 Windows
  Authenticode 与 macOS Developer ID/公证钩子是否仅在配置仓库 secret 时启用、验证已签名
  产物并在 `SIGNING.txt` 中标注未签名路径；无需证书或 secret。
- **仓库静态检查：** 文件大小、产物仅英文、文档镜像与链接、workflow action 固定版本、
  本地化键一致性和 RTL 安全布局审计。

完整代码检查仍由发布提交上的 CI 提供（格式化、clippy、core 和 GUI 测试、前端构建与
覆盖率、依赖策略、站点构建）；打标签前等待 `main` 上的 CI 全绿。

## 手动发布步骤

1. 确认发布范围，并确保 `main` 的 CI 通过。
2. 在 `Cargo.toml`（workspace 与依赖固定版本）、`crates/chipacabra-gui/Cargo.toml`、
   `crates/chipacabra-gui/tauri.conf.json`、`crates/chipacabra-gui/ui/package.json`、
   `crates/chipacabra-gui/ui/package-lock.json` 和
   `crates/chipacabra-gui/ui/src/components/Sidebar.tsx` 中升级版本。
3. 同时更新 `CHANGELOG.md` / `CHANGELOG.ru.md` / `CHANGELOG.zh.md` 和
   `RELEASE_NOTES.md` / `RELEASE_NOTES.ru.md` / `RELEASE_NOTES.zh.md`。发行说明只描述当前
   版本：替换上一个版本的段落，不要在文件中累积所有版本（历史保留在更新日志和 GitHub
   Releases 中）。检查文档没有宣称尚未实现的提供方、安装渠道或签名保证。
4. 对照已发布功能和限制，审阅 issue 模板、`CONTRIBUTING.md` 以及
   [docs/README.md](README.md) 中的指南。
5. 运行 `sh scripts/release-checklist.sh --dry-run` 并修复所有失败。
6. 提交发布改动并创建带注释标签：

   ```sh
   git tag -a vX.Y.Z -m "chipacabra vX.Y.Z"
   git push origin vX.Y.Z
   ```

7. 关注 `.github/workflows/release.yml`：preflight 检查标签与所有项目版本一致；workflow
   为所有平台构建并 smoke 测试 CLI 和 GUI，生成并验证发布清单和包管理器清单，将
   `chipacabra-packaging.tar.gz`、`SHA256SUMS`、`SIGNING.txt`、安装包/归档和来源
   attestation 上传到 GitHub Release，并为稳定标签发布 crates。配置签名 secret 时，
   workflow 会验证 Windows Authenticode 与 macOS Developer ID/公证/装订，验证失败则构建
   失败；未配置 secret 时 `SIGNING.txt` 会明确标注产物未签名。
8. 验证 GitHub Release 资源和 attestation，然后在提交前于 Windows 本地验证生成的 WinGet
   清单：

   ```sh
   winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/<version>
   winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/CLI/<version>
   ```

   按[包管理器清单](packaging.md)提交 WinGet、Homebrew、Scoop 和 AUR 更新。只有渠道真正
   上线后才更新 README 中的安装说明。
9. 对于预发布标签（带后缀的版本，如 `v0.26.0-rc.1`），确认 prerelease 标记，不要发布稳定
   渠道公告。

## 对比与路线图说明的门槛

在分发渠道（WinGet、Homebrew、Scoop、AUR 或其他实际渠道）和 P0 项目（包括签名/公证和
受支持的发布渠道）上线之前，不要发布单独的对比或路线图说明。绝不要夸大尚未实现的支
持。现有 FAQ 对比只能描述当前行为和限制；见 [FAQ](faq.md) 和[安全策略](security.md)。
