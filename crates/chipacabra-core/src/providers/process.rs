//! Running provider commands with a timeout.
//!
//! Output is captured through pipes, so this is meant for commands that print
//! a bounded amount of text; a child flooding a pipe could block until the
//! timeout kills it.

use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use wait_timeout::ChildExt;

use super::ProviderError;

/// `CREATE_NO_WINDOW`: keeps child processes from flashing a console.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Maximum command description length included in timeout errors.
const COMMAND_DESCRIPTION_LIMIT: usize = 160;

/// Event delivered to an observed command while it is running.
pub(crate) enum ProcessEvent<'a> {
    /// A chunk arrived from stdout or stderr.
    Output {
        /// Raw bytes as read from the pipe.
        bytes: &'a [u8],
    },
    /// The process produced no output for one polling interval.
    Tick,
}

/// Runs a command while reporting output chunks and idle ticks.
///
/// `timeout` still bounds the whole run, exactly like [`run`]. Active
/// `[timeouts]` scopes can override the budget; read-only check scopes also
/// retry timed-out attempts according to the configured retry count.
///
/// # Errors
/// Returns [`ProviderError`] when the command cannot be started or times out.
pub(crate) fn run_observed<F>(
    mut command: Command,
    timeout: Duration,
    mut observer: F,
) -> Result<Output, ProviderError>
where
    F: FnMut(ProcessEvent<'_>),
{
    prepare_command(&mut command);
    let step = describe_command(&command);
    let timeout = crate::timeouts::command_timeout(timeout);
    let max_attempts = crate::timeouts::check_retries().saturating_add(1);
    let mut attempt = 1;
    loop {
        match run_once(&mut command, timeout, &step, attempt, &mut observer) {
            Err(ProviderError::Timeout { .. })
                if attempt < max_attempts && !crate::cancel::is_requested() =>
            {
                attempt += 1;
            }
            result => return result,
        }
    }
}

/// Runs one attempt of a prepared command while reporting output chunks.
fn run_once<F>(
    command: &mut Command,
    timeout: Duration,
    step: &str,
    attempt: u32,
    observer: &mut F,
) -> Result<Output, ProviderError>
where
    F: FnMut(ProcessEvent<'_>),
{
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .spawn()
        .map_err(|error| ProviderError::Unavailable(format!("{program}: {error}")))?;
    let (sender, receiver) = mpsc::channel::<(bool, Vec<u8>)>();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_sender = sender.clone();
    let stdout_thread = thread::spawn(move || pump(stdout_pipe, false, stdout_sender));
    let stderr_thread = thread::spawn(move || pump(stderr_pipe, true, sender));
    let started = Instant::now();
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut status = None;
    loop {
        if crate::cancel::is_requested() {
            terminate(&mut child);
            return Err(ProviderError::Cancelled);
        }
        let elapsed = started.elapsed();
        if elapsed >= timeout {
            terminate(&mut child);
            return Err(timeout_error(step, timeout, attempt));
        }
        let wait = Duration::from_millis(100).min(timeout.saturating_sub(elapsed));
        match receiver.recv_timeout(wait) {
            Ok((is_stderr, bytes)) => {
                if is_stderr {
                    stderr.extend_from_slice(&bytes);
                } else {
                    stdout.extend_from_slice(&bytes);
                }
                observer(ProcessEvent::Output { bytes: &bytes });
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                observer(ProcessEvent::Tick);
                if status.is_none()
                    && let Ok(Some(exited)) = child.try_wait()
                {
                    status = Some(exited);
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = match status {
        Some(status) => status,
        None => wait_for_exit(&mut child, &program, started, timeout, step, attempt)?,
    };
    let _ = stdout_thread.join();
    let _ = stderr_thread.join();
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

/// Builds a bounded command description for hung-step errors.
fn describe_command(command: &Command) -> String {
    let mut text = command.get_program().to_string_lossy().into_owned();
    for arg in command.get_args() {
        text.push(' ');
        text.push_str(&arg.to_string_lossy());
    }
    if text.chars().count() > COMMAND_DESCRIPTION_LIMIT {
        let mut shortened: String = text.chars().take(COMMAND_DESCRIPTION_LIMIT - 3).collect();
        shortened.push_str("...");
        shortened
    } else {
        text
    }
}

/// Formats a timeout budget for user-facing errors.
fn format_timeout(timeout: Duration) -> String {
    let millis = timeout.as_millis();
    if millis == 0 {
        "<1ms".to_owned()
    } else if millis < 1000 {
        format!("{millis}ms")
    } else if timeout.subsec_millis() == 0 {
        format!("{}s", timeout.as_secs())
    } else {
        format!("{:.2}s", timeout.as_secs_f64())
    }
}

/// Builds the explicit hung-step timeout error.
pub(crate) fn timeout_error(step: &str, timeout: Duration, attempts: u32) -> ProviderError {
    ProviderError::Timeout {
        step: step.to_owned(),
        timeout: format_timeout(timeout),
        attempts,
    }
}

/// Applies host environment sanitization, PATH, piped stdio, and platform
/// process-tree isolation to `command`.
fn prepare_command(command: &mut Command) {
    crate::process_env::apply_host_env(command);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }
}

/// Waits for `child` to exit within the remaining budget after its pipes close.
fn wait_for_exit(
    child: &mut std::process::Child,
    program: &str,
    started: Instant,
    timeout: Duration,
    step: &str,
    attempt: u32,
) -> Result<std::process::ExitStatus, ProviderError> {
    loop {
        if crate::cancel::is_requested() {
            terminate(child);
            return Err(ProviderError::Cancelled);
        }
        let elapsed = started.elapsed();
        if elapsed >= timeout {
            terminate(child);
            return Err(timeout_error(step, timeout, attempt));
        }
        let wait = Duration::from_millis(100).min(timeout.saturating_sub(elapsed));
        match child.wait_timeout(wait) {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(error) => {
                terminate(child);
                return Err(ProviderError::Unavailable(format!(
                    "{program}: waiting failed: {error}"
                )));
            }
        }
    }
}

/// Kills a child process and its process tree, then reaps it.
fn terminate(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        let pid = child.id().to_string();
        let _ = Command::new("taskkill")
            .args(["/PID", &pid, "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(unix)]
    {
        let pid = child.id();
        if pid > 1 {
            // Pass `--` before the negative PGID so procps-ng's `kill` (e.g.
            // on Ubuntu 22.04) never parses digits of `-<pid>` as flags or as
            // `kill(-1)` / `kill(0)`.
            let group = format!("-{pid}");
            let mut command = Command::new("kill");
            crate::process_env::apply_host_env(&mut command);
            let _ = command
                .args(["-KILL", "--", &group])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Copies one pipe into the observation channel until it closes.
fn pump<R: Read>(pipe: Option<R>, stderr: bool, sender: mpsc::Sender<(bool, Vec<u8>)>) {
    let Some(mut pipe) = pipe else {
        return;
    };
    let mut buffer = [0u8; 8192];
    loop {
        match pipe.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                if sender.send((stderr, buffer[..read].to_vec())).is_err() {
                    break;
                }
            }
        }
    }
}

/// Runs a command with a timeout, capturing its output.
///
/// # Errors
/// Returns [`ProviderError`] when the command cannot be started or times out.
pub(crate) fn run_command(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<Output, ProviderError> {
    let mut command = Command::new(program);
    command.args(args);
    run(command, timeout)
}

/// Runs a prepared command with a timeout, capturing its output.
///
/// # Errors
/// Returns [`ProviderError`] when the command cannot be started or times out.
pub(crate) fn run(command: Command, timeout: Duration) -> Result<Output, ProviderError> {
    run_observed(command, timeout, |_| {})
}

/// Splits a profile argument string into arguments, honoring double quotes.
///
/// Whitespace outside quotes separates arguments. Inside quotes it is kept;
/// runs of backslashes before a quote follow the Windows rules (pairs become
/// literal backslashes, an odd trailing one escapes the quote).
pub(crate) fn split_args(input: &str) -> Vec<String> {
    let chars: Vec<char> = input.chars().collect();
    let mut args = Vec::new();
    let mut current = String::new();
    let mut started = false;
    let mut quoted = false;
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        if character == '\\' {
            let mut backslashes = 0;
            while index + backslashes < chars.len() && chars[index + backslashes] == '\\' {
                backslashes += 1;
            }
            if index + backslashes < chars.len() && chars[index + backslashes] == '"' {
                for _ in 0..backslashes / 2 {
                    current.push('\\');
                }
                if backslashes % 2 == 0 {
                    quoted = !quoted;
                } else {
                    current.push('"');
                }
                started = true;
                index += backslashes + 1;
                continue;
            }
            for _ in 0..backslashes {
                current.push('\\');
            }
            started = true;
            index += backslashes;
            continue;
        }
        if character == '"' {
            quoted = !quoted;
            started = true;
        } else if character.is_whitespace() && !quoted {
            if started {
                args.push(std::mem::take(&mut current));
                started = false;
            }
        } else {
            current.push(character);
            started = true;
        }
        index += 1;
    }
    if started {
        args.push(current);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::split_args;
    use crate::providers::ProviderError;
    use crate::timeouts::{TimeoutConfig, scope_check, scope_install};

    fn split(input: &str) -> Vec<String> {
        split_args(input)
    }

    fn slow_command() -> std::process::Command {
        #[cfg(windows)]
        {
            let mut command = std::process::Command::new("cmd");
            command.args(["/C", "ping -n 6 127.0.0.1 > nul"]);
            command
        }
        #[cfg(not(windows))]
        {
            let mut command = std::process::Command::new("/bin/sh");
            command.args(["-c", "sleep 60 & sleep 60"]);
            command
        }
    }

    #[test]
    fn splits_plain_arguments_on_whitespace() {
        assert_eq!(split("/S  /NORESTART"), ["/S", "/NORESTART"]);
        assert_eq!(split("   "), Vec::<String>::new());
    }

    #[test]
    fn keeps_quoted_spaces_in_one_argument() {
        assert_eq!(
            split(r#"/DIR="C:\Program Files\App" /S"#),
            [r"/DIR=C:\Program Files\App", "/S"]
        );
    }

    #[test]
    fn handles_escaped_quotes_and_backslashes() {
        assert_eq!(split(r#"/name="a \"b\"" /S"#), [r#"/name=a "b""#, "/S"]);
        assert_eq!(
            split(r#"/DIR="C:\Program Files\App\\""#),
            [r"/DIR=C:\Program Files\App\"]
        );
        assert_eq!(split(r"a\\b"), [r"a\\b"]);
    }

    #[test]
    fn timeout_kills_child_process_tree_and_reports_hung_step() {
        let started = std::time::Instant::now();
        let error = super::run(slow_command(), std::time::Duration::from_millis(250))
            .expect_err("command should time out");
        let ProviderError::Timeout {
            step,
            timeout,
            attempts,
        } = error
        else {
            panic!("expected timeout error, got a different error");
        };
        assert!(step.contains(if cfg!(windows) { "cmd" } else { "sh" }));
        assert_eq!(timeout, "250ms");
        assert_eq!(attempts, 1);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(3),
            "timed-out process tree held pipes open: {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn check_scope_retries_timed_out_read_only_commands() {
        let config = TimeoutConfig {
            check_seconds: Some(1),
            retries: Some(1),
            ..TimeoutConfig::default()
        };
        let started = std::time::Instant::now();
        let error = scope_check(&config, || {
            super::run(slow_command(), std::time::Duration::from_secs(120))
        })
        .expect_err("command should time out on every attempt");
        let ProviderError::Timeout {
            timeout, attempts, ..
        } = error
        else {
            panic!("expected timeout error");
        };
        assert_eq!(timeout, "1s");
        assert_eq!(attempts, 2);
        let elapsed = started.elapsed();
        assert!(elapsed >= std::time::Duration::from_millis(1500));
        assert!(elapsed < std::time::Duration::from_secs(6));
    }

    #[test]
    fn install_scope_overrides_timeout_without_retrying() {
        let config = TimeoutConfig {
            install_seconds: Some(1),
            retries: Some(3),
            ..TimeoutConfig::default()
        };
        let started = std::time::Instant::now();
        let error = scope_install(&config, || {
            super::run(slow_command(), std::time::Duration::from_millis(250))
        })
        .expect_err("command should time out");
        let ProviderError::Timeout {
            attempts, timeout, ..
        } = error
        else {
            panic!("expected timeout error");
        };
        assert_eq!(attempts, 1);
        assert_eq!(timeout, "1s");
        assert!(started.elapsed() >= std::time::Duration::from_millis(800));
        assert!(started.elapsed() < std::time::Duration::from_secs(3));
    }
}
