//! Read-only autostart inventory.
//!
//! Collects every launch point that can start software at boot, login or with
//! the shell: registry Run keys, Startup folders, scheduled tasks, services,
//! launchd agents/daemons, BTM background items, systemd units and XDG
//! autostart entries. The basic scan runs without privileges; the detailed
//! scan additionally reads sources that need administrator rights (currently
//! the macOS Background Task Management database).

mod actions;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod types;
#[cfg(windows)]
mod windows;
#[cfg(any(windows, test))]
mod windows_parse;
#[cfg(any(windows, test))]
mod windows_tasks;

pub use actions::{StartupAction, StartupActionResult, StartupDeleteOptions, perform_action};
pub use types::{
    StartupEntry, StartupReport, StartupScope, StartupSource, StartupState, StartupTrigger,
};

/// Runs the basic, unprivileged autostart scan.
pub fn scan() -> StartupReport {
    scan_with(false)
}

/// Runs the detailed scan, which may prompt for administrator rights.
pub fn scan_detailed() -> StartupReport {
    scan_with(true)
}

/// Runs the scan, optionally including sources that need administrator rights.
pub fn scan_with(detailed: bool) -> StartupReport {
    #[cfg(target_os = "macos")]
    let mut report = macos::scan(detailed);
    #[cfg(windows)]
    let mut report = windows::scan(detailed);
    #[cfg(target_os = "linux")]
    let mut report = linux::scan(detailed);
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    let mut report = StartupReport {
        warnings: vec!["autostart scanning is not supported on this platform".to_owned()],
        ..StartupReport::default()
    };
    report.detailed = detailed;
    report.entries.sort_by(|left, right| {
        left.system
            .cmp(&right.system)
            .then_with(|| left.advanced.cmp(&right.advanced))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
    report.entries.dedup_by(|left, right| left.id == right.id);
    sort_and_dedup_warnings(&mut report);
    report
}

/// Sorts and deduplicates warnings while keeping localized messages aligned.
fn sort_and_dedup_warnings(report: &mut StartupReport) {
    if report.warning_messages.is_empty() {
        report.warnings.sort();
        report.warnings.dedup();
        return;
    }
    let mut pairs: Vec<(String, crate::i18n::TextMessage)> = report
        .warnings
        .drain(..)
        .enumerate()
        .map(|(index, warning)| {
            let message = report
                .warning_messages
                .get(index)
                .cloned()
                .unwrap_or_else(|| crate::i18n::TextMessage::new("", warning.clone()));
            (warning, message)
        })
        .collect();
    report.warning_messages.clear();
    pairs.sort_by(|left, right| left.0.cmp(&right.0));
    pairs.dedup_by(|left, right| left.0 == right.0);
    for (warning, message) in pairs {
        report.warnings.push(warning);
        report.warning_messages.push(message);
    }
}

/// Parses `@reboot` lines from a crontab document.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) fn parse_crontab(text: &str, location: &str, scope: StartupScope) -> Vec<StartupEntry> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || !trimmed.contains("@reboot") {
            continue;
        }
        let Some((_, rest)) = trimmed.split_once("@reboot") else {
            continue;
        };
        let rest = rest.trim();
        if rest.is_empty() {
            continue;
        }
        let (user, command) = if scope == StartupScope::Machine {
            match split_first_token(rest) {
                Some((user, command)) if !command.is_empty() && looks_like_cron_user(user) => {
                    (Some(user), command)
                }
                _ => (None, rest),
            }
        } else {
            (None, rest)
        };
        let program = command_program(command);
        let mut entry = StartupEntry::new(
            format!("cron:{location}:{index}"),
            format!("cron @reboot: {}", truncate(command, 60)),
            StartupSource::Cron,
            scope,
            StartupTrigger::Boot,
            location,
            command,
        );
        entry.program = program;
        if let Some(user) = user {
            entry.detail = format!("user {user}");
        }
        entry.advanced = true;
        entry.hidden = true;
        entry.can_delete = location != "crontab -l";
        entries.push(entry.detect_orphan());
    }
    entries
}

/// Splits the first whitespace-delimited token from the remaining command text.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn split_first_token(text: &str) -> Option<(&str, &str)> {
    let trimmed = text.trim();
    let split = trimmed.find(char::is_whitespace)?;
    let first = &trimmed[..split];
    let rest = trimmed[split..].trim();
    (!first.is_empty()).then_some((first, rest))
}

/// Returns whether a leading token in a system crontab looks like a username
/// rather than an executable path, quoted command or environment assignment.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn looks_like_cron_user(token: &str) -> bool {
    !token.is_empty() && !token.starts_with('.') && !token.contains(['/', '\\', '"', '\'', '='])
}

/// Shortens a string for a display name.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Expands `%VAR%` references case-insensitively using the current environment.
#[cfg(any(windows, test))]
pub(crate) fn expand_env_vars_for_windows(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        output.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else {
            output.push('%');
            output.push_str(after);
            return output;
        };
        let name = &after[..end];
        if let Some(value) = std::env::vars()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value)
        {
            output.push_str(&value);
        } else {
            output.push('%');
            output.push_str(name);
            output.push('%');
        }
        rest = &after[end + 1..];
    }
    output.push_str(rest);
    output
}

/// Returns the executable part of a command line, keeping quotes stripped.
pub(crate) fn command_program(command: &str) -> Option<String> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return None;
    }
    let program = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or_default()
    } else {
        trimmed.split_whitespace().next().unwrap_or_default()
    };
    let program = program.trim();
    (!program.is_empty()).then(|| program.to_owned())
}

/// Joins a program and arguments into a readable command line.
#[cfg(any(target_os = "macos", windows, test))]
pub(crate) fn join_command(program: &str, arguments: &[String]) -> String {
    if arguments.is_empty() {
        return quote_if_needed(program);
    }
    let mut out = quote_if_needed(program);
    for argument in arguments {
        out.push(' ');
        out.push_str(&quote_if_needed(argument));
    }
    out
}

/// Quotes one token when it contains whitespace.
#[cfg(any(target_os = "macos", windows, test))]
pub(crate) fn quote_if_needed(value: &str) -> String {
    if value.contains(char::is_whitespace) {
        format!("\"{}\"", value.trim_matches('"'))
    } else {
        value.to_owned()
    }
}

/// Pushes a warning only once.
#[cfg_attr(
    target_os = "macos",
    expect(dead_code, reason = "used by Windows and Linux autostart scanners")
)]
pub(crate) fn push_warning(warnings: &mut Vec<String>, warning: impl Into<String>) {
    let warning = warning.into();
    if !warnings.contains(&warning) {
        warnings.push(warning);
    }
}

/// Pushes a localized warning and its English fallback once.
pub(crate) fn push_warning_message(
    warnings: &mut Vec<String>,
    warning_messages: &mut Vec<crate::i18n::TextMessage>,
    message: crate::i18n::TextMessage,
) {
    if !warnings.contains(&message.fallback) {
        warnings.push(message.fallback.clone());
        warning_messages.push(message);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        StartupEntry, StartupScope, StartupSource, StartupTrigger, command_program, join_command,
    };

    #[test]
    fn parses_quoted_and_unquoted_programs() {
        assert_eq!(
            command_program("\"C:\\Program Files\\App\\app.exe\" --minimized").as_deref(),
            Some("C:\\Program Files\\App\\app.exe")
        );
        assert_eq!(
            command_program("/usr/bin/env python3 app.py").as_deref(),
            Some("/usr/bin/env")
        );
        assert_eq!(command_program("   "), None);
    }

    #[test]
    fn builds_command_lines_with_quotes() {
        assert_eq!(
            join_command(
                "/Applications/My App.app/x",
                &["--flag".to_owned(), "two words".to_owned()]
            ),
            "\"/Applications/My App.app/x\" --flag \"two words\""
        );
        assert_eq!(join_command("/bin/true", &[]), "/bin/true");
    }

    #[test]
    fn detects_missing_absolute_programs() {
        let present_path = std::env::current_exe().expect("current exe");
        let present = present_path.display().to_string();
        let mut present_entry = StartupEntry::new(
            "id",
            "present",
            StartupSource::Other,
            StartupScope::User,
            StartupTrigger::Login,
            "test",
            &present,
        );
        present_entry.program = Some(present);
        assert!(!present_entry.detect_orphan().orphaned);

        let missing_path = std::env::temp_dir().join("chipacabra-definitely-missing-program");
        let missing = missing_path.display().to_string();
        let mut missing_entry = StartupEntry::new(
            "id2",
            "missing",
            StartupSource::Other,
            StartupScope::User,
            StartupTrigger::Login,
            "test",
            &missing,
        );
        missing_entry.program = Some(missing);
        assert!(missing_entry.detect_orphan().orphaned);
    }

    #[test]
    fn parses_user_and_system_crontab_reboot_lines() {
        let user_entries = super::parse_crontab(
            "# comment\n@reboot /usr/bin/my-agent --bg\n",
            "crontab -l",
            StartupScope::User,
        );
        assert_eq!(user_entries.len(), 1);
        assert_eq!(
            user_entries[0].program.as_deref(),
            Some("/usr/bin/my-agent")
        );
        assert_eq!(user_entries[0].command, "/usr/bin/my-agent --bg");
        assert!(!user_entries[0].can_delete);

        let system_entries = super::parse_crontab(
            "@reboot root /usr/local/bin/backup --quiet\n",
            "/etc/cron.d/backup",
            StartupScope::Machine,
        );
        assert_eq!(system_entries.len(), 1);
        assert_eq!(
            system_entries[0].program.as_deref(),
            Some("/usr/local/bin/backup")
        );
        assert_eq!(system_entries[0].command, "/usr/local/bin/backup --quiet");
        assert_eq!(system_entries[0].detail, "user root");
        assert!(system_entries[0].can_delete);

        let userless_system_entries = super::parse_crontab(
            "@reboot /usr/local/bin/start.sh --now\n",
            "/etc/crontab",
            StartupScope::Machine,
        );
        assert_eq!(userless_system_entries.len(), 1);
        assert_eq!(
            userless_system_entries[0].program.as_deref(),
            Some("/usr/local/bin/start.sh")
        );
        assert_eq!(
            userless_system_entries[0].command,
            "/usr/local/bin/start.sh --now"
        );
        assert_eq!(userless_system_entries[0].detail, "");
    }
}
