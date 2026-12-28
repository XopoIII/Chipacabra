//! Processes that keep an application's files busy during an update.
//!
//! When an installation fails, the frontend can ask [`detect`] which running
//! processes belong to the application and offer to close them and retry.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::model::{AppUpdate, InstallSource};

/// Timeout for the process listing command.
#[cfg(any(windows, target_os = "macos"))]
const LIST_TIMEOUT: Duration = Duration::from_secs(10);

/// Timeout for closing one process.
#[cfg(any(windows, target_os = "macos"))]
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// Pause after closing processes so they can release their files.
const CLOSE_GRACE: Duration = Duration::from_millis(600);

/// Actionable suffix printed after blocker names.
pub const HINT: &str = "close the blocking process(es) and retry, or pass --close-blockers";

/// One process that keeps the application's files busy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocker {
    /// Process name as reported by the operating system.
    pub name: String,
    /// Process identifier.
    pub pid: u32,
}

impl fmt::Display for Blocker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (pid {})", self.name, self.pid)
    }
}

/// Formats a list of blockers for a message.
pub fn describe(blockers: &[Blocker]) -> String {
    blockers
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Formats blockers with the recovery hint for logs and terminal output.
pub fn message(blockers: &[Blocker]) -> String {
    format!("blocked by: {} — {HINT}", describe(blockers))
}

/// Scope to inspect for blocking processes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum BlockerTarget {
    /// Dedicated application bundle or install directory.
    Directory(PathBuf),
    /// Single binary inside a shared bin directory (never scan sibling tools).
    Executable(PathBuf),
}

/// Directories shared by unrelated tools where scanning the parent directory
/// would flag or terminate unrelated running processes.
fn is_shared_bin_dir(dir: &Path) -> bool {
    let normalized = dir
        .to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "/bin"
            | "/sbin"
            | "/usr/bin"
            | "/usr/sbin"
            | "/usr/local/bin"
            | "/usr/local/sbin"
            | "/opt/homebrew/bin"
            | "/opt/homebrew/sbin"
            | "/opt/local/bin"
            | "/opt/local/sbin"
            | "/home/linuxbrew/.linuxbrew/bin"
    ) {
        return true;
    }
    [
        "/.local/bin",
        "/.cargo/bin",
        "/go/bin",
        "/.volta/bin",
        "/.bun/bin",
        "/.deno/bin",
        "/.rokit/bin",
        "/scoop/shims",
        "/microsoft/winget/links",
        "/microsoft/windowsapps",
        "/appdata/roaming/npm",
    ]
    .iter()
    .any(|suffix| normalized.ends_with(suffix))
}

/// Path scope whose contents belong to the application: bundle, single CLI
/// executable, dedicated executable directory or install location.
fn blocker_target(update: &AppUpdate) -> Option<BlockerTarget> {
    #[cfg(target_os = "macos")]
    if let Some(bundle) = update.app.meta.bundle_path.as_ref() {
        return Some(BlockerTarget::Directory(bundle.clone()));
    }
    let single_binary = update.app.meta.cli
        || update.app.source == InstallSource::CliTool
        || update.app.meta.ecosystem.is_some();
    if let Some(executable) = update.app.install.executable.as_ref() {
        if single_binary {
            return Some(BlockerTarget::Executable(executable.clone()));
        }
        if let Some(parent) = executable.parent()
            && !parent.as_os_str().is_empty()
        {
            return if is_shared_bin_dir(parent) {
                Some(BlockerTarget::Executable(executable.clone()))
            } else {
                Some(BlockerTarget::Directory(parent.to_path_buf()))
            };
        }
        return Some(BlockerTarget::Executable(executable.clone()));
    }
    if single_binary {
        return None;
    }
    update
        .app
        .install
        .location
        .as_ref()
        .filter(|location| !is_shared_bin_dir(location))
        .cloned()
        .map(BlockerTarget::Directory)
}

/// Finds running processes whose executable belongs to the application.
pub fn detect(update: &AppUpdate) -> Vec<Blocker> {
    let Some(target) = blocker_target(update) else {
        return Vec::new();
    };
    detect_target(&target)
}

#[cfg(target_os = "macos")]
fn detect_target(target: &BlockerTarget) -> Vec<Blocker> {
    use crate::providers::process::run_command;

    let output = match run_command("ps", &["-axo", "pid=,comm="], LIST_TIMEOUT) {
        Ok(output) if output.status.success() => output,
        _ => return Vec::new(),
    };
    let text = crate::text::decode_console(&output.stdout);
    parse_ps_output(&text, target, std::process::id())
}

/// Builds the PowerShell script that asks the Restart Manager which processes
/// use files for `target`.
#[cfg(windows)]
fn restart_manager_script(target: &BlockerTarget, self_pid: u32) -> String {
    let files_expr = match target {
        BlockerTarget::Directory(root) => {
            let escaped = root.to_string_lossy().replace('\'', "''");
            format!(
                "@(Get-ChildItem -LiteralPath '{escaped}' -Recurse -File -Include *.exe,*.dll -ErrorAction SilentlyContinue | Select-Object -First 128 -ExpandProperty FullName)"
            )
        }
        BlockerTarget::Executable(executable) => {
            let escaped = executable.to_string_lossy().replace('\'', "''");
            format!("@('{escaped}')")
        }
    };
    format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ChipRm {{
  [StructLayout(LayoutKind.Sequential)]
  public struct FILETIME {{ public uint dwLowDateTime; public uint dwHighDateTime; }}
  [StructLayout(LayoutKind.Sequential)]
  public struct RM_UNIQUE_PROCESS {{ public int dwProcessId; public FILETIME ProcessStartTime; }}
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  public struct RM_PROCESS_INFO {{
    public RM_UNIQUE_PROCESS Process;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=256)] public string strAppName;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=64)] public string strServiceShortName;
    public int ApplicationType; public uint AppStatus; public uint TSSessionId;
    [MarshalAs(UnmanagedType.Bool)] public bool bRestartable;
  }}
  [DllImport("rstrtmgr.dll", CharSet=CharSet.Unicode)]
  public static extern int RmStartSession(out uint handle, int flags, System.Text.StringBuilder key);
  [DllImport("rstrtmgr.dll")]
  public static extern int RmEndSession(uint handle);
  [DllImport("rstrtmgr.dll", CharSet=CharSet.Unicode)]
  public static extern int RmRegisterResources(uint handle, uint files, string[] paths, uint apps, RM_UNIQUE_PROCESS[] appList, uint services, string[] serviceNames);
  [DllImport("rstrtmgr.dll")]
  public static extern int RmGetList(uint handle, out uint needed, ref uint count, [In, Out] RM_PROCESS_INFO[] info, ref uint reasons);
}}
"@
$selfPid = {self_pid}
$files = {files_expr}
if ($files.Count -eq 0) {{ exit 1 }}
$session = [uint32]0
$key = New-Object System.Text.StringBuilder 256
if ([ChipRm]::RmStartSession([ref]$session, 0, $key) -ne 0) {{ exit 1 }}
try {{
  if ([ChipRm]::RmRegisterResources($session, [uint32]$files.Count, $files, 0, $null, 0, $null) -ne 0) {{ exit 1 }}
  $needed = [uint32]0
  $count = [uint32]0
  $reasons = [uint32]0
  $rc = [ChipRm]::RmGetList($session, [ref]$needed, [ref]$count, $null, [ref]$reasons)
  if ($rc -eq 234) {{
    $count = $needed
    $apps = New-Object 'ChipRm+RM_PROCESS_INFO[]' $count
    $rc = [ChipRm]::RmGetList($session, [ref]$needed, [ref]$count, $apps, [ref]$reasons)
  }} else {{ $apps = @() }}
  if ($rc -ne 0) {{ exit 1 }}
  foreach ($app in $apps) {{
    $pidValue = $app.Process.dwProcessId
    if ($pidValue -ne $selfPid) {{
      $name = try {{ (Get-Process -Id $pidValue -ErrorAction Stop).ProcessName }} catch {{ $app.strAppName }}
      Write-Output ("{{0}}|{{1}}" -f $pidValue, $name)
    }}
  }}
}} finally {{ [void][ChipRm]::RmEndSession($session) }}
"#
    )
}

#[cfg(windows)]
fn detect_target(target: &BlockerTarget) -> Vec<Blocker> {
    use base64::Engine as _;

    use crate::providers::process::run_command;

    let script = restart_manager_script(target, std::process::id());
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let output = match run_command(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded],
        LIST_TIMEOUT,
    ) {
        Ok(output) if output.status.success() => output,
        _ => return Vec::new(),
    };
    let text = crate::text::decode_console(&output.stdout);
    parse_ps_lines(&text, std::process::id())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn detect_target(_target: &BlockerTarget) -> Vec<Blocker> {
    Vec::new()
}

/// Parses `ps -axo pid=,comm=` output, keeping processes matching `target`.
#[cfg(target_os = "macos")]
fn parse_ps_output(text: &str, target: &BlockerTarget, self_pid: u32) -> Vec<Blocker> {
    let canonical = match target {
        BlockerTarget::Executable(path) => std::fs::canonicalize(path).ok(),
        BlockerTarget::Directory(_) => None,
    };
    let mut blockers = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((pid, comm)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let Ok(pid) = pid.parse::<u32>() else {
            continue;
        };
        if pid == self_pid {
            continue;
        }
        let comm = comm.trim();
        let matches = match target {
            BlockerTarget::Directory(root) => {
                let root = root.to_string_lossy();
                let root = root.trim_end_matches('/');
                if root.is_empty()
                    || comm.contains("/Contents/PlugIns/")
                    || comm.contains("/Contents/XPCServices/")
                {
                    false
                } else {
                    comm.strip_prefix(root)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
                }
            }
            BlockerTarget::Executable(path) => {
                comm == path.to_string_lossy()
                    || canonical
                        .as_ref()
                        .is_some_and(|resolved| comm == resolved.to_string_lossy())
            }
        };
        if !matches {
            continue;
        }
        let name = Path::new(comm).file_name().map_or_else(
            || comm.to_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        if blockers
            .iter()
            .any(|blocker: &Blocker| blocker.pid == pid && blocker.name == name)
        {
            continue;
        }
        blockers.push(Blocker { name, pid });
    }
    blockers
}

/// Parses PowerShell `pid|name` lines produced by the Windows helper.
#[cfg(any(windows, test))]
fn parse_ps_lines(text: &str, self_pid: u32) -> Vec<Blocker> {
    let mut blockers = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Some((pid, name)) = line.split_once('|') else {
            continue;
        };
        let Ok(pid) = pid.trim().parse::<u32>() else {
            continue;
        };
        if pid == self_pid || name.trim().is_empty() {
            continue;
        }
        blockers.push(Blocker {
            name: name.trim().to_owned(),
            pid,
        });
    }
    blockers
}

/// Asks the processes to close gracefully.
///
/// # Errors
/// Returns a description of processes that could not be signalled.
pub fn close(blockers: &[Blocker]) -> Result<(), String> {
    if blockers.is_empty() {
        return Ok(());
    }
    let mut errors = Vec::new();
    for blocker in blockers {
        let pid = blocker.pid.to_string();
        let result = close_one(&pid);
        if let Err(error) = result {
            errors.push(format!("{}: {error}", blocker.name));
        }
    }
    std::thread::sleep(CLOSE_GRACE);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// Signals one process by its decimal pid string.
#[cfg(target_os = "macos")]
fn close_one(pid: &str) -> Result<(), String> {
    use crate::providers::process::run_command;
    let output = run_command("/bin/kill", &["-TERM", "--", pid], CLOSE_TIMEOUT)
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(crate::text::decode_console(&output.stderr)
            .trim()
            .to_owned())
    }
}

/// Signals one process by its decimal pid string.
#[cfg(windows)]
fn close_one(pid: &str) -> Result<(), String> {
    use crate::providers::process::run_command;
    let output = run_command("taskkill", &["/PID", pid, "/T"], CLOSE_TIMEOUT)
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(crate::text::decode_console(&output.stderr)
            .trim()
            .to_owned())
    }
}

/// Signals one process by its decimal pid string.
#[cfg(not(any(windows, target_os = "macos")))]
fn close_one(_pid: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
#[path = "blockers_tests.rs"]
mod tests;
