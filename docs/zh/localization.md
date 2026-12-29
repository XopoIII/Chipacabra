# 本地化

[English](../localization.md) · [Русский](../ru/localization.md) · 中文

Chipacabra 将桌面 GUI、TUI 和文档站点的字符串保存在扁平键值 JSON 目录中，翻译者可以在
Weblate 或 Crowdin 中工作，无需修改应用代码。英文是权威版本；缺少翻译的键会回退到英文，
未知系统语言也会回退到英文。

## 源码结构

```text
locales/
  manifest.json          # 支持的语言、本地名称、方向与 htmlLang
  gui/<code>.json        # 桌面 GUI 目录，例如 en.json、ru.json、zh.json、es.json
  tui/<code>.json        # 终端界面目录
site/i18n/
  en.mjs, ru.mjs, zh.mjs # 文档站点导航与描述
```

- `locales/gui/` 和 `locales/tui/` 下的每个文件都是扁平 UTF-8 JSON 对象，键为字符串，值为
  非空字符串：`{"nav.updates": "Updates", ...}`。这些 JSON 文件可直接用于 Weblate 的
  **JSON file**（单语言）格式以及 Crowdin 的 **JSON** 格式，无需单独的导出步骤。
- `en.json` 是该组件的权威键集合（GUI 和 TUI 使用独立目录，因为 TUI 有自己精简的字符串
  集）。其他语言必须包含完全相同的键和非空值。
- 命名占位符如 `{count}`、`{provider}`、`{percent}` 必须原样保留；只翻译周围文本和词序。
  TUI 目录中的 `settings.lang.native` 必须等于 `locales/manifest.json` 中的 `nativeName`。
- `locales/manifest.json` 按界面顺序列出支持的语言：`code`、`nativeName`、`direction`
  （`ltr` 或 `rtl`）以及可选的 `htmlLang`（例如 `zh` 映射为 `zh-CN`）。GUI 根据该清单设置
  `document.documentElement.lang` 和 `dir`。
- 桌面 GUI 在构建时根据清单和 JSON 文件发现目录；TUI 将 `locales/tui/<code>.json` 编译
  进 `cpc`，并在 `crates/chipacabra-cli/src/tui/i18n/mod.rs` 中保留一条表项。
- 文档站点目前仍只用英文、俄文和简体中文发布页面（`docs/<lang>/` 与
  `site/i18n/<lang>.mjs`）；添加文档语言是单独的、更大的翻译工作，见下文。

## 添加或更新语言

1. 复制 `locales/gui/en.json` 为 `locales/gui/<code>.json` 并翻译值。
   TUI 同理：`locales/tui/en.json` → `locales/tui/<code>.json`。
2. 在 `locales/manifest.json` 中添加条目：
   ```json
   { "code": "it", "nativeName": "Italiano", "direction": "ltr" }
   ```
   使用简短且可作为文件名的代码，与目录文件名一致。
3. 对 TUI，将 `locales/manifest.json` 和 `locales/tui/<code>.json` 同步复制到
   `crates/chipacabra-cli/locales/`（以便 `cargo publish` 打包），并在
   `crates/chipacabra-cli/src/tui/i18n/mod.rs` 的 `CATALOG_SOURCES` 中添加
   `("<code>", include_str!("../../../locales/tui/<code>.json"))`。
4. 运行检查和测试：
   ```sh
   node scripts/check-locales.mjs
   node scripts/check-rtl.mjs
   cargo test --workspace
   npm run test --prefix crates/chipacabra-gui/ui
   ```
   GUI 语言选择、系统语言检测和 TUI 语言循环会自动从清单和目录表读取新语言；无需复制任何
   界面组件。
5. 提交包含目录和清单改动的 pull request。CI 会在每次推送时检查键一致性、占位符一致性、
   非空值以及 TUI 目录表。

更新翻译时，只需修改现有语言文件中的值，不要改动英文键和占位符。多余或缺失的键都会使
`scripts/check-locales.mjs` 失败。

## Weblate 与 Crowdin

两个服务都可以直接指向此仓库结构：

- **Weblate**（每个组件）：添加格式为 **JSON file**、monolingual 的组件，源文件
  `locales/gui/en.json`，翻译文件掩码 `locales/gui/*.json`（再加一个使用
  `locales/tui/en.json` / `locales/tui/*.json` 的组件）。启用仓库同步或通过 pull request
  拉取翻译；在组件语言设置中把 Weblate 语言代码（如 `zh_Hans`）映射为仓库代码 `zh`。
- **Crowdin**：添加 JSON 文件源组，源文件 `locales/gui/en.json`，翻译模式
  `locales/gui/%two_letters_code%.json`，TUI 同理。如果 Crowdin 对清单中的语言使用区域代码，
  请设置语言映射。

Weblate/Crowdin 的 pull request 只修改 `locales/**/*.json`；请用上述相同检查进行审核。
`locales/manifest.json` 在仓库中维护，不参与翻译。

## 回退、缺失键与 RTL

- **回退：** GUI 的 `translate()` 以及 TUI 的 `pick()`/`t()` 先查当前语言，再查英文，最后
  返回原始键（TUI 返回 `?`）。后端结构化消息在键未知时回退到内嵌的英文 `fallback` 文本。
  前端测试覆盖缺少键的部分目录，TUI 测试覆盖相同的查找表回退与未知键处理。
- **缺失键测试：** `crates/chipacabra-gui/ui/src/i18n/i18n.test.ts` 验证每个支持的语言都有
  英文键集合，并用部分目录测试回退；`crates/chipacabra-cli/src/tui/i18n/mod.rs` 测试键
  一致性、非空值、清单与表顺序以及部分目录的英文回退。
- **RTL 安全布局：** GUI 的全部 CSS 使用逻辑属性（`inset-inline-*`、`margin-inline-*`、
  `padding-inline-*`、`border-inline-*`、`text-align: start/end`），不确定进度动画有显式的
  `:dir(rtl)` 覆盖。清单的 `direction` 设置 `<html>` 的 `dir`，因此 RTL 语言只需要清单条目
  和目录。`node scripts/check-rtl.mjs`（以及 `styles.test.ts`）审计 GUI/页面 CSS 和内联样式，
  拒绝物理的 `left`/`right` 属性。

## 文档语言

文档站点（`site/`）和根目录的 `README*.md`/`CHANGELOG*.md` 镜像仍使用英文、俄文和简体中文。
添加其他文档语言需要为每个英文页面创建 `docs/<lang>/` 镜像，添加 `site/i18n/<lang>.mjs` 和
`scripts/build-docs-site.mjs`/`site/astro.config.mjs` 中的 `<lang>` 条目，并更新
`scripts/check-docs.sh` 以检查新镜像。应用界面语言与文档语言相互独立：西班牙语界面目录已按
上述流程添加，未复制任何组件。

## CI 检查

`.github/workflows/ci.yml` 在静态检查任务中运行 `node scripts/check-locales.mjs` 和
`node scripts/check-rtl.mjs`。GUI 前端测试与 Rust workspace 测试在常规测试矩阵中覆盖缺失键、
回退和清单一致性测试。
