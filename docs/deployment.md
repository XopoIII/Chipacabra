# Deployment and unattended runs

English · [Russian](ru/deployment.md) · [Chinese](zh/deployment.md)

`cpc auto` is the unattended entry point for Task Scheduler, Intune, systemd and
similar tools. `cpc sync`/Gist remains the transport for synchronizing profiles between
machines; deployment files hold machine-local allow/block lists and profile rules.

## Unattended interface

```sh
cpc auto [--mode notify|auto] [--dry-run] [--silent] [--log <path>] \
  [--include-list <path>] [--exclude-list <path>]
```

- `--mode notify` (default) only checks and notifies; `--mode auto` installs eligible
  updates and notifies about the result.
- `--silent` suppresses native notifications and normal standard output; errors still go
  to standard error. Use it with an explicit `--log <path>` for Intune or Task
  Scheduler.
- `--log <path>` appends the unattended audit log to a stable path (parent directories
  are created). Without it, a log file under `<cache>/chipacabra/logs/` is created and
  its path is printed when not silent. The log records the start header, active
  privilege, list paths, each offered update with its decision and context, install
  results and the inner install batch log path.
- `--dry-run` runs the check and prints the effective list files/patterns, allowlisted
  profile rules, active privilege and per-update decision/context without installing,
  notifying, writing a snapshot or creating a log. It exits `0` unless a provider fails
  or the configuration is invalid.
- Exit codes: `0` — completed (no updates, or all selected updates succeeded);
  `10` — `notify` mode found updates; `1` — configuration/list error, provider failure
  or at least one install failed. Intune scripts should map both `0` and `10` to success.

Example dry-run output:

```text
mode: auto
privilege: user
include-list: /etc/chipacabra/included_apps.txt (1 pattern(s))
  include: Mozilla*
exclude-list: /etc/chipacabra/excluded_apps.txt (1 pattern(s))
  exclude: Firefox
rules:
  auto 7-Zip (winget/7zip.7zip host) context=user
ALLOW	Mozilla Firefox	Mozilla.Firefox	[winget]	context=user	source=include-list	included by pattern "Mozilla*"
SKIP	7-Zip	7zip.7zip	[winget]	context=elevated	context-unavailable: execution context elevated requires administrator/elevated privileges; current privilege is user
summary: 1 eligible, 2 offered, 0 provider error(s)
```

## Allow and block lists

Plain-text WAU-style lists live next to the active profile as `included_apps.txt` and
`excluded_apps.txt`; `--include-list <path>` and `--exclude-list <path>` override the
paths (an explicit override must exist). A missing default file is an empty list.

```text
# included_apps.txt
Mozilla*
7-Zip
*Edge?

# excluded_apps.txt
Mozilla Firefox
```

- One pattern per line; whitespace is trimmed, blank lines and lines starting with `#`
  are ignored.
- Matching is case-insensitive and covers the whole value: `*` matches any sequence of
  characters and `?` matches one character. A pattern matches the application display
  name, its normalized name and the provider package id.
- Precedence: (1) an exclude-list match always blocks, including TOML rules with
  `auto = true`; (2) otherwise the update is allowlisted by a matching TOML rule with
  `auto = true` or an include-list match; (3) `[policy]` cooldown/major/security limits
  must allow it; (4) the execution context must be supported by the provider and
  satisfied by the current process. Anything else is skipped and reported in the
  preview and audit log.

The lists apply to unattended `cpc auto --mode auto` runs. `cpc upgrade --auto` remains
the manual TOML-driven command.

## Execution context

A profile rule can request an execution context (`context` in `apps.toml`):

```toml
[[apps]]
name = "7-Zip"
provider = "winget"
id = "7zip.7zip"
auto = true
context = "system"
```

- `user` (default when omitted): install as the current user, preserving existing
  provider behavior.
- `elevated`: the provider must run with administrator/elevated privileges. On Windows
  this requires an elevated process (for example an elevated terminal or a scheduled
  task with highest privileges); on Linux/macOS use root or cached `sudo -n`
  authorization (interactive CLI batches may authorize `sudo -v` once).
- `system`: the provider must run in a system-wide service context — Windows SYSTEM or
  Unix root. Intune system scripts and the SYSTEM scheduled task provide this context.

Support matrix:

| Context | Providers |
| --- | --- |
| `user` | all providers |
| `elevated` | `winget`, `msstore`, `chocolatey`, `macports`, `appstore`, `brew`, `windows-update`, `drivers`, `macos-update`, `linux`, `snap`, `firmware`, `flatpak-runtime` |
| `system` | `winget`, `msstore`, `chocolatey`, `windows-update`, `drivers`, `linux`, `snap`, `firmware`, `flatpak-runtime` |

An exact package-id match wins over a display-name match when looking up a rule's
context. Chipacabra never escalates silently: unsupported or unavailable contexts are
reported by `cpc auto` as skipped with a reason and audit-log line; manual, TUI and GUI
installs fail that item with an explicit error. Each install batch log records the
requested context, provider support and active privilege.

## Windows Task Scheduler

A ready-to-edit template is in `configs/deployment/windows-task.xml`. It runs daily at
03:30 as `SYSTEM` with highest privileges:

```text
cpc.exe --profile "C:\ProgramData\Chipacabra\apps.toml" auto --mode auto --silent --log "C:\ProgramData\Chipacabra\auto.log"
```

Adjust `Command`, `Arguments`, paths and the trigger, then register it from an elevated
prompt:

```powershell
schtasks /Create /TN "Chipacabra\AutoUpdate" /XML .\configs\deployment\windows-task.xml /F
```

For a per-user task change `UserId`/`LogonType` in the XML. Use the `system` context
only with the SYSTEM principal; an elevated administrator task satisfies `elevated`.

## Intune

Use the paired platform scripts in `configs/deployment/`:

- `intune-detect.ps1` reports compliant when `cpc.exe` and its audit log exist; adjust
  the paths or last-run rule to match your policy.
- `intune-remediate.ps1` runs `cpc auto --mode auto --silent --log ...` as SYSTEM and
  maps exit codes `0`/`10` to success.

Deploy them as a Windows Remediation (or platform script) in 64-bit PowerShell with
**Run this script using the logged-on credentials** set to **No** so it runs as SYSTEM,
and place `apps.toml`, `included_apps.txt` / `excluded_apps.txt` and `cpc.exe` at the
configured `ProgramData`/`Program Files` paths. Validate the templates locally with:

```sh
python3 scripts/test_deployment_templates.py
```
