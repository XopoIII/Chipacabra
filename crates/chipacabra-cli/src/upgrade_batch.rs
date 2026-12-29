//! Local and elevated batch execution shared by `cpc upgrade`.

use std::path::Path;

use anyhow::Result;

use chipacabra_app::{AppEvent, InstallResult, InstallSummary, OperationContext};
use chipacabra_core::config::Profile;
use chipacabra_core::model::AppUpdate;

/// Prints install progress/results and collects JSON rows for one batch.
pub(crate) struct BatchPrinter {
    pub(crate) json: bool,
    pub(crate) rows: Vec<serde_json::Value>,
}

impl BatchPrinter {
    pub(crate) fn new(json: bool) -> Self {
        Self {
            json,
            rows: Vec::new(),
        }
    }

    pub(crate) fn progress(&mut self, progress: &chipacabra_app::InstallProgress) {
        if !self.json {
            println!("upgrading {} ({})", progress.name, progress.package);
        }
    }

    pub(crate) fn result(&mut self, result: &InstallResult) {
        if self.json {
            self.rows.push(serde_json::json!({
                "name": result.name,
                "package": result.package,
                "ok": result.ok,
                "error": result.error,
                "blockers": result.blockers,
                "elapsedMs": result.elapsed_ms,
            }));
        } else if result.ok {
            println!("done: {}", result.package);
        } else {
            eprintln!(
                "failed: {} ({}): {}",
                result.name,
                result.package,
                result.error.as_deref().unwrap_or("unknown error")
            );
            if !result.blockers.is_empty() {
                eprintln!("{}", chipacabra_core::blockers::message(&result.blockers));
            }
        }
    }

    pub(crate) fn event(&mut self, event: AppEvent) {
        match event {
            AppEvent::InstallProgress(progress) => self.progress(&progress),
            AppEvent::InstallResult(result) => self.result(&result),
            _ => {}
        }
    }

    pub(crate) fn into_rows(self) -> Vec<serde_json::Value> {
        self.rows
    }
}

/// Runs one local install batch with preflight blockers and confirmation.
pub(crate) fn run_local(
    profile: &Profile,
    selected: &[AppUpdate],
    close_blockers: bool,
    stop_on_error: bool,
    json: bool,
    context: &OperationContext,
) -> (InstallSummary, Vec<serde_json::Value>) {
    let mut printer = BatchPrinter::new(json);
    let mut sink = |event: AppEvent| printer.event(event);
    let mut confirm_blockers = |blockers: &[chipacabra_core::blockers::Blocker]| {
        let message = format!(
            "blocked by: {}",
            chipacabra_core::blockers::describe(blockers)
        );
        if json {
            eprintln!("{message}");
        } else {
            println!("{message}");
        }
        let should_close = close_blockers || crate::commands::confirm_close_blockers();
        if !should_close {
            eprintln!("hint: close the blocking process and retry, or pass --close-blockers");
        }
        should_close
    };
    let policy = chipacabra_app::install::InstallBatchPolicy {
        stop_on_error,
        preflight_blockers: true,
    };
    let summary = chipacabra_app::install::install_batch_with_blockers_and_policy(
        profile,
        selected,
        context,
        &mut sink,
        &mut confirm_blockers,
        policy,
    );
    drop(sink);
    (summary, printer.into_rows())
}

/// Runs updates, routing machine-wide Windows updates through one elevated helper.
pub(crate) fn run_batch(
    profile: &Profile,
    profile_path: &Path,
    selected: &[AppUpdate],
    close_blockers: bool,
    stop_on_error: bool,
    json: bool,
    context: &OperationContext,
) -> Result<(InstallSummary, Vec<serde_json::Value>)> {
    #[cfg(windows)]
    if chipacabra_core::unattended::current_privilege()
        == chipacabra_core::unattended::Privilege::User
    {
        let (elevated, direct) =
            chipacabra_core::elevate::partition_updates(selected, Some("auto"));
        if !elevated.is_empty() {
            let notice = format!(
                "requesting administrator authorisation once for {} update(s)",
                elevated.len()
            );
            if json {
                eprintln!("{notice}");
            } else {
                println!("{notice}");
            }
            let (mut summary, mut rows) = crate::elevated_batch::run_elevated(
                profile_path,
                &elevated,
                close_blockers,
                stop_on_error,
                json,
            )?;
            if !summary.cancelled && !direct.is_empty() {
                let (direct_summary, direct_rows) = run_local(
                    profile,
                    &direct,
                    close_blockers,
                    stop_on_error,
                    json,
                    context,
                );
                merge_summary(&mut summary, direct_summary);
                rows.extend(direct_rows);
            }
            return Ok((summary, rows));
        }
    }
    #[cfg(not(windows))]
    let _ = profile_path;
    Ok(run_local(
        profile,
        selected,
        close_blockers,
        stop_on_error,
        json,
        context,
    ))
}

/// Merges one batch summary into another.
#[cfg(any(windows, test))]
fn merge_summary(into: &mut InstallSummary, other: InstallSummary) {
    into.succeeded = into.succeeded.saturating_add(other.succeeded);
    into.failed = into.failed.saturating_add(other.failed);
    into.cancelled |= other.cancelled;
    if other.log_path.is_some() {
        into.log_path = other.log_path;
    }
}

#[cfg(test)]
mod tests {
    use super::{BatchPrinter, merge_summary};
    use chipacabra_app::{InstallResult, InstallSummary};

    #[test]
    fn printer_collects_json_rows_and_summary_merges() {
        let mut printer = BatchPrinter::new(true);
        printer.result(&InstallResult {
            key: "winget:App".to_owned(),
            name: "App".to_owned(),
            package: "App".to_owned(),
            ok: true,
            error: None,
            blockers: Vec::new(),
            elapsed_ms: 12,
        });
        let rows = printer.into_rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["ok"], true);
        assert_eq!(rows[0]["elapsedMs"], 12);

        let mut first = InstallSummary {
            succeeded: 1,
            failed: 0,
            log_path: None,
            cancelled: false,
        };
        merge_summary(
            &mut first,
            InstallSummary {
                succeeded: 1,
                failed: 2,
                log_path: Some("log".to_owned()),
                cancelled: true,
            },
        );
        assert_eq!(first.succeeded, 2);
        assert_eq!(first.failed, 2);
        assert!(first.cancelled);
        assert_eq!(first.log_path.as_deref(), Some("log"));
    }
}
