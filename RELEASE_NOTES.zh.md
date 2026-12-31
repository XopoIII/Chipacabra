# 发布说明

[English](RELEASE_NOTES.md) · [Русский](RELEASE_NOTES.ru.md) · 简体中文

## Chipacabra v0.30.0

新增内置 macOS 应用来源，使常见的自更新应用和第一方应用不再出现在**无来源**中。

### 亮点

- **macOS 内置来源注册表：**按 `CFBundleIdentifier` 匹配应用（并提供显示名称回退）。Zed（`dev.zed.Zed`）和 Happ（`com.happ.www`）使用内置 GitHub Releases 规则；VLC（`org.videolan.vlc`）和 Blender（`org.blenderfoundation.blender`）使用新的 `firstparty` 提供方，读取官方发布索引，为当前架构选择最新稳定 macOS 镜像，校验厂商发布的 SHA-256 校验和，并通过 macOS codesign/Gatekeeper 和发布者连续性检查安装。
- **自更新应用：**通过 `Info.plist` 中的 `KSUpdateURL` 通用识别 Google Chrome、Chrome Beta、Canary 及其他 Keystone 应用；Roblox Player/Studio（`roblox`）和 Chipacabra（`self-update`）在 macOS 上归类为自管理而非无来源。
- **真实更新检查：**提供 VLC 3.0.21 → 3.0.24 和 Happ 4.4.8 → 4.8.17 更新，而 Zed 1.33.0 与 Blender 5.3.1 显示为已是最新并带有内置来源标签。
- **测试与文档：**单元测试覆盖 macOS 注册表、索引解析、架构资源选择、校验和提取、GitHub 内置规则、`KSUpdateURL` 扫描元数据和管理覆盖范围；提供方文档已更新英语、俄语和中文版本。
