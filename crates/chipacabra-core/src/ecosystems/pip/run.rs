//! Locates and runs pip through an interpreter or launcher script.

use std::process::Output;
use std::time::Duration;

use crate::providers::ProviderError;

use crate::ecosystems::command::{find_program, run_tool_env};

/// Runs pip arguments using the first available interpreter or pip script.
pub(crate) fn run_pip(args: &[&str], timeout: Duration) -> Result<Option<Output>, ProviderError> {
    run_pip_env(args, timeout, &[])
}

/// Runs pip with extra environment variables such as a configured index URL.
pub(crate) fn run_pip_env(
    args: &[&str],
    timeout: Duration,
    envs: &[(&str, &str)],
) -> Result<Option<Output>, ProviderError> {
    let mut candidates: Vec<(std::path::PathBuf, Vec<String>)> = Vec::new();
    for program in ["python", "python3"] {
        if let Some(path) = find_program(program) {
            let prefix = vec!["-m".to_owned(), "pip".to_owned()];
            candidates.push((path, prefix));
        }
    }
    for program in ["pip3", "pip"] {
        if let Some(path) = find_program(program)
            && !candidates.iter().any(|(existing, _)| existing == &path)
        {
            candidates.push((path, Vec::new()));
        }
    }
    run_pip_candidates(candidates, args, timeout, envs)
}

/// Runs pip through a Python interpreter as `python -m pip`.
///
/// Newer pip releases refuse to modify themselves when invoked through the
/// `pip` launcher and ask the caller to run `python -m pip` instead.
pub(crate) fn run_pip_via_interpreter(
    args: &[&str],
    timeout: Duration,
    envs: &[(&str, &str)],
) -> Result<Option<Output>, ProviderError> {
    let prefix = vec!["-m".to_owned(), "pip".to_owned()];
    let candidates: Vec<(std::path::PathBuf, Vec<String>)> = ["python", "python3"]
        .iter()
        .filter_map(|program| find_program(program).map(|path| (path, prefix.clone())))
        .collect();
    run_pip_candidates(candidates, args, timeout, envs)
}

/// Runs the first pip candidate that succeeds, keeping the last failure.
fn run_pip_candidates(
    candidates: Vec<(std::path::PathBuf, Vec<String>)>,
    args: &[&str],
    timeout: Duration,
    envs: &[(&str, &str)],
) -> Result<Option<Output>, ProviderError> {
    let mut last_failure = None;
    for (program, prefix) in candidates {
        let mut all: Vec<String> = prefix;
        all.extend(args.iter().map(|arg| (*arg).to_owned()));
        let borrowed: Vec<&str> = all.iter().map(String::as_str).collect();
        if let Some(output) = run_tool_env(&program, &borrowed, timeout, envs)? {
            if output.status.success() {
                return Ok(Some(output));
            }
            last_failure = Some(output);
        }
    }
    Ok(last_failure)
}
