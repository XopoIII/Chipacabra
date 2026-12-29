//! Windows single-UAC elevated batch helper for `cpc upgrade`.
//!
//! The parent writes a job file, starts the same `cpc` executable with
//! `--elevated-install <job.json>` through one UAC prompt, tails JSON-line
//! events written by the helper and prints them through the shared batch
//! printer. The helper runs the normal batch with preflight blockers and
//! operation logging; `close_blockers` lets `--close-blockers`/`--yes` behave
//! the same way inside the elevated process.

/// Runs the hidden elevated helper mode when `cpc` was launched for it.
pub(crate) fn maybe_run_helper() -> Option<i32> {
    #[cfg(windows)]
    {
        windows::maybe_run_helper()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
pub(crate) use windows::run_elevated;

#[cfg(windows)]
mod windows {
    use std::fs::OpenOptions;
    use std::io::Write as _;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use anyhow::{Result, anyhow, bail};
    use chipacabra_app::install::InstallBatchPolicy;
    use chipacabra_app::{
        AppEvent, InstallProgress, InstallResult, InstallSummary, OperationContext,
    };
    use chipacabra_core::config::Profile;
    use chipacabra_core::model::AppUpdate;
    use serde::{Deserialize, Serialize};

    use crate::upgrade_batch::BatchPrinter;

    /// Timeout for the whole elevated CLI batch.
    const HELPER_TIMEOUT: Duration = Duration::from_hours(4);
    /// Polling interval while tailing helper events.
    const TAIL_INTERVAL: Duration = Duration::from_millis(100);

    /// Job handed to the elevated CLI helper.
    #[derive(Debug, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ElevatedJob {
        profile_path: String,
        updates: Vec<AppUpdate>,
        events_path: String,
        close_blockers: bool,
        stop_on_error: bool,
    }

    /// Event streamed by the elevated CLI helper.
    #[derive(Debug, Serialize, Deserialize)]
    #[serde(tag = "kind", rename_all = "camelCase")]
    enum HelperEvent {
        Progress { progress: InstallProgress },
        Result { result: InstallResult },
        Finished { summary: InstallSummary },
    }

    /// Hidden helper entry point.
    pub(super) fn maybe_run_helper() -> Option<i32> {
        let mut args = std::env::args().skip(1);
        if args.next().as_deref() != Some("--elevated-install") {
            return None;
        }
        let job = args.next()?;
        Some(run_helper(Path::new(&job)))
    }

    /// Runs the elevated batch and appends JSON-line events.
    fn run_helper(job_path: &Path) -> i32 {
        let job: ElevatedJob = match read_job(job_path) {
            Ok(job) => job,
            Err(_) => return 1,
        };
        let profile =
            Profile::load_or_default_merged(Path::new(&job.profile_path)).unwrap_or_default();
        let events_path = PathBuf::from(&job.events_path);
        let mut sink = |event: AppEvent| match event {
            AppEvent::InstallProgress(progress) => {
                append_event(&events_path, &HelperEvent::Progress { progress });
            }
            AppEvent::InstallResult(result) => {
                append_event(&events_path, &HelperEvent::Result { result });
            }
            _ => {}
        };
        let auto_close = job.close_blockers;
        let mut confirm_blockers = |_blockers: &[chipacabra_core::blockers::Blocker]| auto_close;
        let policy = InstallBatchPolicy {
            stop_on_error: job.stop_on_error,
            preflight_blockers: true,
        };
        let context = OperationContext::new();
        let summary = chipacabra_app::install::install_batch_with_blockers_and_policy(
            &profile,
            &job.updates,
            &context,
            &mut sink,
            &mut confirm_blockers,
            policy,
        );
        append_event(&events_path, &HelperEvent::Finished { summary });
        0
    }

    /// Parent-side elevated batch runner.
    pub(crate) fn run_elevated(
        profile_path: &Path,
        updates: &[AppUpdate],
        close_blockers: bool,
        stop_on_error: bool,
        json: bool,
    ) -> Result<(InstallSummary, Vec<serde_json::Value>)> {
        let dir = unique_dir()?;
        let events_path = dir.join("events.jsonl");
        let job_path = dir.join("job.json");
        let job = ElevatedJob {
            profile_path: profile_path.to_string_lossy().into_owned(),
            updates: updates.to_vec(),
            events_path: events_path.to_string_lossy().into_owned(),
            close_blockers,
            stop_on_error,
        };
        std::fs::write(&job_path, serde_json::to_vec(&job)?)
            .map_err(|error| anyhow!("cannot write elevated job: {error}"))?;
        let exe = std::env::current_exe()
            .map_err(|error| anyhow!("cannot locate executable: {error}"))?;
        let args = vec![
            "--elevated-install".to_owned(),
            job_path.to_string_lossy().into_owned(),
        ];
        let waiter = std::thread::spawn(move || {
            chipacabra_core::elevate::run_program_elevated(&exe, &args, HELPER_TIMEOUT)
        });
        let mut tail = EventTail::new(events_path);
        let mut printer = BatchPrinter::new(json);
        let mut finished = None;
        while !waiter.is_finished() {
            for event in tail.read() {
                apply_event(event, &mut printer, &mut finished);
            }
            std::thread::sleep(TAIL_INTERVAL);
        }
        for event in tail.read() {
            apply_event(event, &mut printer, &mut finished);
        }
        let launch = waiter.join();
        let _ = std::fs::remove_dir_all(&dir);
        match launch {
            Err(_) => bail!("elevated helper panicked"),
            Ok(Err(chipacabra_core::elevate::ElevateError::Cancelled)) => {
                bail!("administrator authorisation was cancelled")
            }
            Ok(Err(chipacabra_core::elevate::ElevateError::Timeout)) => {
                bail!("elevated helper timed out")
            }
            Ok(Err(chipacabra_core::elevate::ElevateError::Failed(message))) => bail!(message),
            Ok(Ok(output)) if !output.status.success() => {
                bail!("elevated helper exited with {}", output.status)
            }
            Ok(Ok(_)) => {}
        }
        let summary =
            finished.ok_or_else(|| anyhow!("elevated helper did not report the batch result"))?;
        Ok((summary, printer.into_rows()))
    }

    /// Applies one helper event to the printer/result state.
    fn apply_event(
        event: HelperEvent,
        printer: &mut BatchPrinter,
        finished: &mut Option<InstallSummary>,
    ) {
        match event {
            HelperEvent::Progress { progress } => printer.progress(&progress),
            HelperEvent::Result { result } => printer.result(&result),
            HelperEvent::Finished { summary } => *finished = Some(summary),
        }
    }

    /// Reads the job JSON file.
    fn read_job(path: &Path) -> Result<ElevatedJob, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }

    /// Appends one JSON line and flushes it for the parent tail.
    fn append_event(path: &Path, event: &HelperEvent) {
        let Ok(line) = serde_json::to_string(event) else {
            return;
        };
        let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
            return;
        };
        let _ = writeln!(file, "{line}");
        let _ = file.flush();
    }

    /// Creates a unique temporary directory for one elevated job.
    fn unique_dir() -> Result<PathBuf> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "chipacabra-elevated-cli-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir)
            .map_err(|error| anyhow!("cannot create temp dir: {error}"))?;
        Ok(dir)
    }

    /// Incremental JSON-lines reader for the helper event file.
    struct EventTail {
        path: PathBuf,
        offset: u64,
        pending: String,
    }

    impl EventTail {
        fn new(path: PathBuf) -> Self {
            Self {
                path,
                offset: 0,
                pending: String::new(),
            }
        }

        fn read(&mut self) -> Vec<HelperEvent> {
            let Ok(bytes) = std::fs::read(&self.path) else {
                return Vec::new();
            };
            let length = bytes.len() as u64;
            if length <= self.offset {
                return Vec::new();
            }
            let start = usize::try_from(self.offset).unwrap_or(bytes.len());
            self.offset = length;
            self.pending
                .push_str(&String::from_utf8_lossy(&bytes[start..]));
            let mut events = Vec::new();
            while let Some(position) = self.pending.find('\n') {
                let line: String = self.pending.drain(..=position).collect();
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(event) = serde_json::from_str::<HelperEvent>(line) {
                    events.push(event);
                }
            }
            events
        }
    }

    #[cfg(test)]
    mod tests {
        use super::{ElevatedJob, EventTail, HelperEvent, run_helper};
        use chipacabra_app::{InstallResult, InstallSummary};

        #[test]
        fn helper_writes_finished_event_for_empty_batch() {
            let dir = std::env::temp_dir().join(format!(
                "chipacabra-elevated-cli-test-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("temp dir");
            let events = dir.join("events.jsonl");
            let job = ElevatedJob {
                profile_path: dir.join("apps.toml").to_string_lossy().into_owned(),
                updates: Vec::new(),
                events_path: events.to_string_lossy().into_owned(),
                close_blockers: false,
                stop_on_error: false,
            };
            let job_path = dir.join("job.json");
            std::fs::write(&job_path, serde_json::to_vec(&job).expect("job")).expect("write job");
            assert_eq!(run_helper(&job_path), 0);
            let mut tail = EventTail::new(events);
            let parsed = tail.read();
            assert!(matches!(
                parsed.as_slice(),
                [HelperEvent::Finished { summary }]
                    if summary.succeeded == 0 && summary.failed == 0
            ));
            let _ = std::fs::remove_dir_all(&dir);
        }

        #[test]
        fn event_tail_parses_result_and_summary_lines() {
            let dir = std::env::temp_dir().join(format!(
                "chipacabra-elevated-cli-tail-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("temp dir");
            let path = dir.join("events.jsonl");
            let result = HelperEvent::Result {
                result: InstallResult {
                    key: "winget:App".to_owned(),
                    name: "App".to_owned(),
                    package: "App".to_owned(),
                    ok: true,
                    error: None,
                    blockers: Vec::new(),
                    elapsed_ms: 3,
                },
            };
            let finished = HelperEvent::Finished {
                summary: InstallSummary {
                    succeeded: 1,
                    failed: 0,
                    log_path: Some("log".to_owned()),
                    cancelled: false,
                },
            };
            let text = format!(
                "{}\n{}\n",
                serde_json::to_string(&result).expect("result"),
                serde_json::to_string(&finished).expect("finished")
            );
            std::fs::write(&path, text).expect("write events");
            let mut tail = EventTail::new(path);
            let events = tail.read();
            assert_eq!(events.len(), 2);
            assert!(matches!(&events[0], HelperEvent::Result { result } if result.ok));
            assert!(matches!(
                &events[1],
                HelperEvent::Finished { summary } if summary.succeeded == 1
            ));
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
