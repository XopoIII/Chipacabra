//! Operation timeout overrides, retry policy and per-thread timeout scopes.
//!
//! The core is async-free: provider commands run synchronously on scoped
//! threads. A profile `[timeouts]` table can shorten or extend the default
//! command/HTTP budgets for checks and installs and enable retries for
//! read-only check timeouts. Scopes are thread-local and inherited by the
//! bounded worker pool.

use std::cell::RefCell;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Highest retry count accepted from profile configuration.
pub const MAX_RETRIES: u32 = 3;

/// Optional timeout overrides from the profile `[timeouts]` table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TimeoutConfig {
    /// Timeout for one read-only provider check command, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_seconds: Option<u64>,
    /// Timeout for one update/install command, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_seconds: Option<u64>,
    /// Timeout for one HTTP request, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http_seconds: Option<u64>,
    /// Retries for timed-out read-only check commands (0-3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retries: Option<u32>,
}

impl TimeoutConfig {
    /// Whether no timeout override is configured.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.check_seconds.is_none()
            && self.install_seconds.is_none()
            && self.http_seconds.is_none()
            && self.retries.is_none()
    }

    /// Validates configured timeout values.
    ///
    /// # Errors
    /// Returns a human-readable description when a value is out of range.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("check_seconds", self.check_seconds),
            ("install_seconds", self.install_seconds),
            ("http_seconds", self.http_seconds),
        ] {
            if value == Some(0) {
                return Err(format!("timeouts.{name} must be at least 1 second"));
            }
            if value.is_some_and(|seconds| seconds > 24 * 60 * 60) {
                return Err(format!("timeouts.{name} must not exceed 86400 seconds"));
            }
        }
        if self.retries.is_some_and(|retries| retries > MAX_RETRIES) {
            return Err(format!(
                "timeouts.retries must be between 0 and {MAX_RETRIES}"
            ));
        }
        Ok(())
    }

    /// Effective check command timeout override, when configured.
    #[must_use]
    pub fn check_timeout(&self) -> Option<Duration> {
        self.check_seconds.map(Duration::from_secs)
    }

    /// Effective install command timeout override, when configured.
    #[must_use]
    pub fn install_timeout(&self) -> Option<Duration> {
        self.install_seconds.map(Duration::from_secs)
    }

    /// Effective HTTP request timeout override, when configured.
    #[must_use]
    pub fn http_timeout(&self) -> Option<Duration> {
        self.http_seconds.map(Duration::from_secs)
    }
}

/// Which operation currently owns the timeout scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Read-only provider check (check timeout and retries apply).
    Check,
    /// Update/install operation (install timeout applies, no retries).
    Install,
}

/// Active timeout configuration and mode on the current thread.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ActiveTimeouts {
    config: TimeoutConfig,
    mode: Mode,
}

thread_local! {
    /// Per-thread timeout scope installed by [`scope_check`] / [`scope_install`].
    static ACTIVE: RefCell<Option<ActiveTimeouts>> = const { RefCell::new(None) };
}

/// Runs `operation` inside a read-only check timeout scope.
pub fn scope_check<T>(config: &TimeoutConfig, operation: impl FnOnce() -> T) -> T {
    scope(
        ActiveTimeouts {
            config: *config,
            mode: Mode::Check,
        },
        operation,
    )
}

/// Runs `operation` inside an install/update timeout scope.
pub fn scope_install<T>(config: &TimeoutConfig, operation: impl FnOnce() -> T) -> T {
    scope(
        ActiveTimeouts {
            config: *config,
            mode: Mode::Install,
        },
        operation,
    )
}

/// Installs an already captured timeout scope on the current thread.
pub(crate) fn scope_captured<T>(
    active: Option<ActiveTimeouts>,
    operation: impl FnOnce() -> T,
) -> T {
    match active {
        Some(active) => scope(active, operation),
        None => operation(),
    }
}

/// Captures the current thread's timeout scope for a worker thread.
pub(crate) fn capture() -> Option<ActiveTimeouts> {
    ACTIVE.with(|cell| *cell.borrow())
}

/// Installs a timeout scope on the current thread and restores the previous
/// one when `operation` returns or panics.
fn scope<T>(active: ActiveTimeouts, operation: impl FnOnce() -> T) -> T {
    struct Restore(Option<ActiveTimeouts>);

    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            ACTIVE.with(|cell| {
                *cell.borrow_mut() = previous;
            });
        }
    }
    let previous = ACTIVE.with(|cell| cell.borrow_mut().replace(active));
    let _restore = Restore(previous);
    operation()
}

/// Applies the configured command timeout override for the active scope.
pub(crate) fn command_timeout(base: Duration) -> Duration {
    ACTIVE.with(|cell| {
        let Some(active) = *cell.borrow() else {
            return base;
        };
        match active.mode {
            Mode::Check => active.config.check_timeout().unwrap_or(base),
            Mode::Install => active.config.install_timeout().unwrap_or(base),
        }
    })
}

/// Applies the configured HTTP timeout override when a scope is active.
pub(crate) fn http_timeout(base: Duration) -> Duration {
    ACTIVE.with(|cell| {
        cell.borrow()
            .and_then(|active| active.config.http_timeout())
            .unwrap_or(base)
    })
}

/// Number of retries for timed-out read-only check commands.
pub(crate) fn check_retries() -> u32 {
    ACTIVE.with(|cell| match *cell.borrow() {
        Some(ActiveTimeouts {
            config,
            mode: Mode::Check,
        }) => config.retries.unwrap_or(0).min(MAX_RETRIES),
        _ => 0,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{
        TimeoutConfig, check_retries, command_timeout, http_timeout, scope_check, scope_install,
    };

    #[test]
    fn validates_bounds_and_defaults() {
        let default = TimeoutConfig::default();
        assert!(default.is_default());
        assert!(default.validate().is_ok());
        assert_eq!(default.check_timeout(), None);
        assert_eq!(default.install_timeout(), None);
        assert_eq!(default.http_timeout(), None);

        let configured = TimeoutConfig {
            check_seconds: Some(30),
            install_seconds: Some(600),
            http_seconds: Some(15),
            retries: Some(2),
        };
        assert!(!configured.is_default());
        assert!(configured.validate().is_ok());
        assert_eq!(configured.check_timeout(), Some(Duration::from_secs(30)));
        assert_eq!(configured.install_timeout(), Some(Duration::from_secs(600)));
        assert_eq!(configured.http_timeout(), Some(Duration::from_secs(15)));

        for bad in [
            TimeoutConfig {
                check_seconds: Some(0),
                ..TimeoutConfig::default()
            },
            TimeoutConfig {
                install_seconds: Some(0),
                ..TimeoutConfig::default()
            },
            TimeoutConfig {
                http_seconds: Some(0),
                ..TimeoutConfig::default()
            },
            TimeoutConfig {
                check_seconds: Some(86_401),
                ..TimeoutConfig::default()
            },
            TimeoutConfig {
                retries: Some(4),
                ..TimeoutConfig::default()
            },
        ] {
            assert!(bad.validate().is_err());
        }
        assert!(
            TimeoutConfig {
                retries: Some(0),
                ..TimeoutConfig::default()
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn scopes_restore_previous_state_and_inherit_nested_overrides() {
        let base = Duration::from_secs(120);
        let config = TimeoutConfig {
            check_seconds: Some(5),
            install_seconds: Some(600),
            http_seconds: Some(3),
            retries: Some(2),
        };
        assert_eq!(command_timeout(base), base);
        assert_eq!(http_timeout(base), base);
        assert_eq!(check_retries(), 0);

        scope_check(&config, || {
            assert_eq!(command_timeout(base), Duration::from_secs(5));
            assert_eq!(http_timeout(base), Duration::from_secs(3));
            assert_eq!(check_retries(), 2);
            scope_install(&config, || {
                assert_eq!(command_timeout(base), Duration::from_secs(600));
                assert_eq!(http_timeout(base), Duration::from_secs(3));
                assert_eq!(check_retries(), 0);
            });
            assert_eq!(command_timeout(base), Duration::from_secs(5));
            assert_eq!(check_retries(), 2);
        });
        assert_eq!(command_timeout(base), base);
        assert_eq!(http_timeout(base), base);
        assert_eq!(check_retries(), 0);

        let defaults = TimeoutConfig::default();
        scope_check(&defaults, || {
            assert_eq!(command_timeout(base), base);
            assert_eq!(http_timeout(base), base);
            assert_eq!(check_retries(), 0);
        });
    }
}
