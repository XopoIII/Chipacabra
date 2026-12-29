//! PTY host-environment sanitization and output buffering for AUR terminals.
//!
//! Buffers early PTY output and completion events until the webview registers
//! its listeners and calls `aur_terminal_attach`, avoiding dropped initial
//! prompts or fast-exit errors.

use std::sync::{Arc, Mutex};

use chipacabra_app::aur::AurSessionSummary;
use portable_pty::CommandBuilder;
use tauri::{AppHandle, Emitter};

/// Maximum buffered output bytes kept in memory before the webview attaches.
const MAX_BUFFERED_BYTES: usize = 512 * 1024;

/// Final event emitted once an AUR helper session ends.
#[derive(Debug, Clone)]
pub(crate) enum TerminalCompletion {
    /// Helper exited and outcomes were summarized.
    Finished(AurSessionSummary),
    /// Helper could not be completed or summarized.
    Failed(String),
}

/// Internal gate state shared across reader, waiter and attach handler.
#[derive(Debug, Default)]
struct GateInner {
    attached: bool,
    buffered_bytes: usize,
    chunks: Vec<Vec<u8>>,
    completion: Option<TerminalCompletion>,
}

/// Synchronizes PTY event emission with webview listener attachment.
#[derive(Debug, Clone, Default)]
pub(crate) struct OutputGate {
    inner: Arc<Mutex<GateInner>>,
}

impl OutputGate {
    /// Emits `chunk` immediately once attached, or buffers it until attach.
    pub(crate) fn push_output(&self, app: &AppHandle, chunk: Vec<u8>) {
        if let Some(to_emit) = self.record_chunk(chunk) {
            let _ = app.emit("aur-terminal-output", to_emit);
        }
    }

    /// Emits `completion` immediately once attached, or stores it for replay.
    pub(crate) fn finish(&self, app: &AppHandle, completion: TerminalCompletion) {
        if let Some(to_emit) = self.record_completion(completion) {
            emit_completion(app, to_emit);
        }
    }

    /// Marks the webview as attached and flushes any buffered output and exit.
    pub(crate) fn attach(&self, app: &AppHandle) {
        let (chunks, completion) = self.take_buffered();
        for chunk in chunks {
            let _ = app.emit("aur-terminal-output", chunk);
        }
        if let Some(completion) = completion {
            emit_completion(app, completion);
        }
    }

    /// Records a chunk when not yet attached, returning it to emit when attached.
    fn record_chunk(&self, chunk: Vec<u8>) -> Option<Vec<u8>> {
        let Ok(mut guard) = self.inner.lock() else {
            return Some(chunk);
        };
        if guard.attached {
            return Some(chunk);
        }
        if guard.buffered_bytes.saturating_add(chunk.len()) <= MAX_BUFFERED_BYTES {
            guard.buffered_bytes = guard.buffered_bytes.saturating_add(chunk.len());
            guard.chunks.push(chunk);
        }
        None
    }

    /// Records completion when not yet attached, returning it when attached.
    fn record_completion(&self, completion: TerminalCompletion) -> Option<TerminalCompletion> {
        let Ok(mut guard) = self.inner.lock() else {
            return Some(completion);
        };
        if guard.attached {
            return Some(completion);
        }
        guard.completion = Some(completion);
        None
    }

    /// Marks attached and drains buffered state.
    fn take_buffered(&self) -> (Vec<Vec<u8>>, Option<TerminalCompletion>) {
        let Ok(mut guard) = self.inner.lock() else {
            return (Vec::new(), None);
        };
        guard.attached = true;
        guard.buffered_bytes = 0;
        (std::mem::take(&mut guard.chunks), guard.completion.take())
    }
}

/// Emits the final terminal event to the webview.
fn emit_completion(app: &AppHandle, completion: TerminalCompletion) {
    match completion {
        TerminalCompletion::Finished(summary) => {
            let _ = app.emit("aur-terminal-finished", &summary);
        }
        TerminalCompletion::Failed(message) => {
            let _ = app.emit("aur-terminal-failed", message);
        }
    }
}

/// Applies host `PATH` and Linux `AppImage` environment isolation to a PTY
/// command so tools such as `pikaur` (Python) and `pacman` load host libraries.
pub(crate) fn apply_host_env(command: &mut CommandBuilder) {
    for (key, value) in chipacabra_core::process_env::host_env_adjustments() {
        match value {
            Some(val) => command.env(key, val),
            None => command.env_remove(key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OutputGate, TerminalCompletion};

    #[test]
    fn buffers_output_and_completion_until_attach() {
        let gate = OutputGate::default();
        assert!(gate.record_chunk(b"hello ".to_vec()).is_none());
        assert!(gate.record_chunk(b"world".to_vec()).is_none());
        assert!(
            gate.record_completion(TerminalCompletion::Failed("boom".to_owned()))
                .is_none()
        );

        let (chunks, completion) = gate.take_buffered();
        assert_eq!(chunks, vec![b"hello ".to_vec(), b"world".to_vec()]);
        assert!(matches!(completion, Some(TerminalCompletion::Failed(msg)) if msg == "boom"));

        assert_eq!(gate.record_chunk(b"live".to_vec()), Some(b"live".to_vec()));
        assert!(
            gate.record_completion(TerminalCompletion::Failed("after".to_owned()))
                .is_some()
        );
    }
}
