# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.35.0

Redesigns desktop Settings into a dedicated full-page workspace tab, eliminates double administrator prompts when deleting macOS startup daemons, extends Touch ID support across all macOS privileged operations, and localizes autostart warnings.

### Features

- **Full-page Settings tab & macOS Touch ID at the top:** Settings now opens as a clean full-width tab (`Cmd+,` / `Ctrl+,` / `7`) without the empty Inspector pane or irrelevant toolbar search controls, grouped into **All**, **General**, **Account & Sync** and **Updates & Sources** sections. On macOS, **Touch ID** appears first under **Security** with a live status pill, Full Disk Access shortcut, one-click Terminal setup command copy and status refresh.
- **Unified macOS Touch ID elevation:** macOS uninstall cleanup, `softwareupdate`, `MacPorts` and `.pkg` installs now route through `privilege::run_admin_command`, so Touch ID (`pam_tid.so` in `/etc/pam.d/sudo_local`) works consistently everywhere.
- **Localized autostart warnings & operation logs:** autostart scan warnings (including macOS BTM detailed-scan prompts) now carry localized `TextMessage` payloads across `en`, `ru`, `es` and `zh`, and GUI autostart actions are recorded in `OperationLog` and `history.json`.

### Bug fixes

- **Single authorization prompt on macOS startup deletion:** deleting system `LaunchDaemon` entries now runs `launchctl bootout`, quarantine backup (`cp -p` + user `chown`) and file removal in one elevated command (with parent-directory ownership checks and batched related root leftover cleanup).
- **Clean cancellation & quarantine hygiene:** `osascript` wrappers and negative exit codes (`-128`) are stripped and normalized to `elevation cancelled` so user-dismissed prompts no longer show raw errors, and `quarantine::Session` removes empty quarantine folders on drop when an operation is cancelled or fails.
