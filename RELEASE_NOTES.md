# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.30.0

Adds built-in macOS application sources so common self-updating and first-party applications no longer appear under **No source**.

### Highlights

- **macOS built-in source registry:** applications are matched by `CFBundleIdentifier` (with display-name fallback). Zed (`dev.zed.Zed`) and Happ (`com.happ.www`) use built-in GitHub Releases rules; VLC (`org.videolan.vlc`) and Blender (`org.blenderfoundation.blender`) use the new `firstparty` provider that reads official release indexes, selects the newest stable macOS image for the current architecture, verifies the published SHA-256 checksum and installs through macOS codesign/Gatekeeper verification and publisher continuity.
- **Self-updating apps:** `KSUpdateURL` from `Info.plist` recognizes Google Chrome, Chrome Beta, Canary and other Keystone applications generically; Roblox Player/Studio (`roblox`) and Chipacabra (`self-update`) are classified as self-managed on macOS instead of unmanaged.
- **Real update checks:** VLC 3.0.21 → 3.0.24 and Happ 4.4.8 → 4.8.17 are offered, while Zed 1.33.0 and Blender 5.3.1 are reported as up to date with their built-in source labels.
- **Tests and documentation:** unit tests cover the macOS registry, index parsing, architecture asset selection, checksum extraction, GitHub built-in rules, scanner `KSUpdateURL` metadata and managed coverage; provider documentation is updated in English, Russian and Chinese.
