//! Safe version probing for standalone CLI executables.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::providers::process::run;

/// Timeout for one `--version` probe.
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// Runs `--version` on a CLI executable and returns its combined output.
pub(super) fn probe_version(path: &Path) -> Option<String> {
    let command = version_command(path);
    let output = run(command, PROBE_TIMEOUT).ok()?;
    let stdout = crate::text::decode_console(&output.stdout);
    let stderr = crate::text::decode_console(&output.stderr);
    let combined = format!("{stdout}\n{stderr}");
    let trimmed = combined.trim();
    (!trimmed.is_empty()).then(|| trimmed.chars().take(4096).collect())
}

/// Builds the platform-appropriate `--version` command for `path`.
fn version_command(path: &Path) -> Command {
    #[cfg(windows)]
    {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_lowercase);
        if matches!(extension.as_deref(), Some("cmd" | "bat")) {
            let mut command = Command::new("cmd");
            command.arg("/C").arg(path).arg("--version");
            return command;
        }
    }
    let mut command = Command::new(path);
    command.arg("--version");
    command
}

/// Extracts the first plausible version token from command output.
pub(super) fn parse_version(text: &str) -> Option<String> {
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c: char| {
            matches!(
                c,
                '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | ':' | '"' | '\''
            )
        });
        let candidate = token
            .strip_prefix(['v', 'V'])
            .unwrap_or(token)
            .trim_end_matches('.');
        if !looks_like_version(candidate) {
            continue;
        }
        let parsed = crate::version::AppVersion::parse(candidate);
        if !parsed.as_str().is_empty() {
            return Some(candidate.to_owned());
        }
    }
    None
}

/// Whether a token is a numeric dotted version such as `1.2.3` or `2026.1`.
fn looks_like_version(token: &str) -> bool {
    let mut digits = false;
    let mut dots = 0_u8;
    for character in token.chars() {
        if character.is_ascii_digit() {
            digits = true;
        } else if character == '.' {
            dots = dots.saturating_add(1);
        } else if !(matches!(character, '-' | '_' | '+') || character.is_ascii_alphabetic()) {
            return false;
        }
    }
    digits && dots > 0 && token.chars().next().is_some_and(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{looks_like_version, parse_version};

    #[test]
    fn parses_common_cli_version_outputs() {
        assert_eq!(
            parse_version("codex-cli 0.50.0\n"),
            Some("0.50.0".to_owned())
        );
        assert_eq!(
            parse_version("Antigravity 2.43.0 (build 7)"),
            Some("2.43.0".to_owned())
        );
        assert_eq!(
            parse_version("tool v1.2.3-beta.1"),
            Some("1.2.3-beta.1".to_owned())
        );
        assert_eq!(parse_version("no version here"), None);
    }

    #[test]
    fn rejects_non_numeric_tokens() {
        assert!(!looks_like_version("codex-cli"));
        assert!(!looks_like_version("v1"));
        assert!(looks_like_version("1.2.3"));
    }
}
