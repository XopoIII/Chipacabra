# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.27.0

新增持久化更新视图、按分类多选的来源筛选器、贯穿 GUI/TUI/CLI/auto 的忽略来源策略、带依赖感知的保守 Ruby gem 更新（完整支持 macOS/Linux 平台后缀 gem），以及带隔离区清理的只读 Windows 文件关联诊断。

### 亮点

- **持久化更新视图与分类来源筛选：** 分组模式、折叠分组、来源筛选和忽略来源会保存在本地设置中。GUI 来源筛选支持按“应用程序 / 语言生态 / 系统”多选，并在 Updates、System 和 Apps 间共享，刷新或切换标签页时不重置。
- **忽略来源：** 在“设置 → 已忽略的来源”中标记的来源会保留在库存和可折叠分组中，不参与全选、`cpc upgrade --all` 和 `cpc auto`（`ignored-provider`），但仍可通过 `--provider` 或 `--id` 显式更新。
- **更安全的 Ruby gem 更新：** 主机、WSL 和 macOS 提权路径统一使用 `gem update --conservative --no-document <gem>`，跳过仅作为默认 gem 的包，基于 `gem dependency --local` 在检查器中标注被其他 gem 依赖的包并在批量选择中默认跳过，并正确解析 `arm64-darwin` 等平台后缀 gem。
- **Windows 文件关联诊断：** 新增只读 `cpc associations [--json]` 与 `cpc doctor` 检查，将失效的用户级 ProgID 作为 `orphanedAssociation` 残留项导出到隔离区（支持 `cpc clean` 清理与 `cpc undo` 恢复，绝不写入 `UserChoice`），并在 macOS 与 Linux 上保持无警告运行。
- **发布与打包完善：** GitHub Release 说明和更新器 `latest.json` 仅包含当前版本内容，同步内置 TUI 语言目录以保证 `crates.io` 打包无误，并在 README 中补充已发布的 Homebrew 和 Scoop 安装渠道。
