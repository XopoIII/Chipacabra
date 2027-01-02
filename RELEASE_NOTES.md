# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.33.0

Adds cross-platform autostart inventory and reversible management across CLI, TUI and desktop GUI, with entity tabs and Windows/Linux verification fixes.

### Features

- **Autostart inventory (`cpc startup`, TUI & GUI):** scans Windows `Run`/`RunOnce`, Startup folders, scheduled tasks, services, drivers, Winlogon, Active Setup, AppInit, IFEO, WMI subscriptions and shell extensions; macOS `launchd` agents/daemons, system extensions, cron and `--detailed` BTM background items; Linux `systemd` units, XDG autostart and `--detailed` cron/`rc.local`.
- **Reversible actions & quarantine undo:** stop/start live entries, disable/enable through native OS switches, and delete entries into quarantine (including Windows Task Scheduler XML backup/restore via `cpc undo`), with optional related leftover cleanup and linked application navigation/uninstall.
- **Entity tabs & localized badges:** GUI and TUI separate autostart items into **All**, **Apps**, **Tasks & scripts**, **Services** and **Extensions** with live counters, grouped **All** sections, script detection and localized source/state/trigger/scope chips in en/es/ru/zh.

### Bug fixes

- **Windows scanning & display:** uses PowerShell `Get-ScheduledTask` so non-admin scans see scheduled tasks, preserves unquoted paths with spaces without false `orphaned` flags, repairs CP1252-misdecoded UTF-8 service display names, fixes WMI binding serialization and machine-scope `StartupFolder` toggles, and flattens `cpc startup` CLI arguments on Windows.
- **Linux XDG, cron & systemd:** scans `~/.config/autostart` before `/etc/xdg/autostart` so user `Hidden=true` overrides take effect, parses the user column in system crontabs, supports actions on `cron:`/`rc-local:` entries, and stops/reloads `systemd` units on delete.
