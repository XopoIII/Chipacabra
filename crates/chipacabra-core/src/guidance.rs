//! Actionable recovery hints for common privileged-file errors.

/// Returns a platform-specific hint when `message` looks like an elevation or
/// protected-file error.
pub fn recovery_hint(message: &str) -> Option<&'static str> {
    let lower = message.to_ascii_lowercase();
    let looks_privileged = [
        "permission denied",
        "operation not permitted",
        "access is denied",
        "access denied",
        "requires administrator",
        "requires elevation",
        "administrator authorisation",
        "administrator authorization",
        "elevation",
        "app management",
        "full disk access",
        "not authorized",
        "not authorised",
        "sudo:",
        "pkexec",
        "the elevated helper",
        "requested operation requires elevation",
        "you don't have permission",
    ]
    .iter()
    .any(|needle| lower.contains(needle));
    if !looks_privileged {
        return None;
    }
    Some(platform_hint())
}

#[cfg(windows)]
fn platform_hint() -> &'static str {
    "accept the UAC prompt or run cpc from an elevated terminal, close blocking processes, then retry"
}

#[cfg(target_os = "macos")]
fn platform_hint() -> &'static str {
    "grant App Management or Full Disk Access in System Settings > Privacy & Security, then retry"
}

#[cfg(target_os = "linux")]
fn platform_hint() -> &'static str {
    "run from a terminal so sudo can authorise the batch, or install polkit (pkexec), then retry"
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn platform_hint() -> &'static str {
    "grant the required permissions and retry"
}

#[cfg(test)]
mod tests {
    use super::recovery_hint;

    #[test]
    fn recognizes_permission_and_elevation_errors() {
        for message in [
            "Permission denied (os error 13)",
            "Operation not permitted",
            "Access is denied",
            "The elevated helper failed: administrator authorisation was cancelled",
            "App Management permission is required",
            "requires administrator rights",
        ] {
            assert!(recovery_hint(message).is_some(), "{message}");
        }
        assert!(recovery_hint("disk full").is_none());
        assert!(recovery_hint("provider timed out").is_none());
    }
}
