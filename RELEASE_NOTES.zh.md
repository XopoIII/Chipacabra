# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.29.0

通过严格的 Oxc 检查与格式化规则、模块化 GUI 代码结构、对话框与状态播报的无障碍改进以及依赖更新，全面提升前端与发布质量。

### 亮点

- **严格的前端质量门禁：** Oxlint 与 Oxfmt 启用全部 correctness、suspicious、pedantic 和 perf 规则为错误，并采用 clippy 风格限制（认知复杂度 15、嵌套深度 5、参数 4、单文件 500 行、单函数 120 行、禁止 `any` 和非空断言）。500 行上限现已覆盖 `.rs`、`.ts`、`.tsx` 和 `.css`。
- **模块化 GUI 架构：** `App.tsx` 从约 3800 行缩减至约 34 行，hook 与控制器移入 `src/app/`，对话框、检查器、清理、更新和列表视图拆分为专注模块，CSS 拆分为 `src/styles/*.css`，测试按功能拆分，行为保持不变。
- **无障碍：** 所有对话框共享焦点陷阱：自动聚焦首个控件、在对话框内循环 Tab/Shift+Tab，并在关闭时恢复原焦点；状态栏改为实时 `<output>` 区域，错误通知使用 `role="alert"`，`:focus-visible` 样式覆盖链接、textarea 和可聚焦元素。
- **构建与 CI 加固：** CI 与 pre-commit 新增 shellcheck、`CHIPACABRA_CLI_ONLY=1` 安装脚本 smoke 测试以及安装/部署脚本的 PowerShell 语法检查；Vitest 覆盖率阈值为语句 99%、函数 98%、分支 90%、行 99%；前端构建将 vendor、xterm 和 lucide 拆分为独立 chunk，构建不再有体积警告。
- **依赖更新与修复：** 更新了 Rust workspace 与 GUI 锁文件、前端（`lucide-solid` 1.97）和文档站点（Astro 7.5.5、Starlight 0.43.4）依赖；为 ureq 3.6.1 的 plain-HTTP 代理转发行为补充测试；修复了检查器复制反馈、活动来源列表和应用坞筛选器中的 Solid 开发期响应式警告，并在测试中屏蔽了 jsdom canvas 警告。
