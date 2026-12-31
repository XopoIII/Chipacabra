//! Bounded, deterministic parallel mapping and per-manager locks.
//!
//! Results are returned in the same order as the input items, and small
//! batches run on the caller thread without spawning workers. Worker threads
//! inherit the active cancellation and timeout scopes.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};

/// Maximum worker threads used for I/O-bound provider lookups.
///
/// Provider checks mostly wait on subprocesses and network responses, so this
/// is a concurrency cap rather than a CPU-core count. Six keeps package
/// managers busy without oversubscribing CPU or triggering lock contention.
pub(crate) const MAX_WORKERS: usize = 6;

/// Managers currently locked by one operation.
static ACTIVE_MANAGERS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
/// Notified whenever a manager lock is released.
static MANAGERS_FREE: Condvar = Condvar::new();

/// RAII guard that releases one manager lock on drop.
pub(crate) struct ManagerGuard {
    key: String,
}

impl Drop for ManagerGuard {
    fn drop(&mut self) {
        if let Ok(mut active) = ACTIVE_MANAGERS.lock() {
            active.remove(&self.key);
        }
        MANAGERS_FREE.notify_all();
    }
}

/// Acquires the exclusive lock for one package-manager name.
///
/// Different managers can run concurrently; operations on the same manager
/// are serialized so parallel checks never drive one package manager at once.
pub(crate) fn lock_manager(key: &str) -> ManagerGuard {
    let key = key.to_ascii_lowercase();
    let mut active = ACTIVE_MANAGERS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    while active.contains(&key) {
        active = MANAGERS_FREE
            .wait(active)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
    active.insert(key.clone());
    drop(active);
    ManagerGuard { key }
}

/// Maps a provider id to the shared package manager it drives.
pub(crate) fn manager_for_provider(provider: &str) -> String {
    match provider {
        "winget" | "msstore" => "winget".to_owned(),
        "linux" | "aur" => "linux-packages".to_owned(),
        "flatpak" | "flatpak-runtime" => "flatpak".to_owned(),
        "drivers" | "windows-update" => "windows-update".to_owned(),
        "pip" | "pipx" => "python-packages".to_owned(),
        other => other.to_ascii_lowercase(),
    }
}

/// Acquires the exclusive manager lock shared by `provider`.
pub(crate) fn lock_provider(provider: &str) -> ManagerGuard {
    lock_manager(&manager_for_provider(provider))
}

/// Maps `items` with at most [`MAX_WORKERS`] threads, preserving order.
pub(crate) fn map<T, R, F>(items: &[T], operation: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(usize, &T) -> R + Sync,
{
    if items.len() <= 1 {
        return items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                run_in_scope(
                    crate::cancel::capture().as_ref(),
                    crate::timeouts::capture(),
                    || operation(index, item),
                )
            })
            .collect();
    }
    let worker_count = items.len().min(MAX_WORKERS);
    let next = AtomicUsize::new(0);
    let cancel_token = crate::cancel::capture();
    let active_timeouts = crate::timeouts::capture();
    let results: Vec<(usize, R)> = std::thread::scope(|scope| {
        let next_ref = &next;
        let operation_ref = &operation;
        let handles: Vec<_> = (0..worker_count)
            .map(|_| {
                let cancel_token = cancel_token.clone();
                let inherited_timeouts = active_timeouts;
                scope.spawn(move || {
                    worker(
                        next_ref,
                        operation_ref,
                        items,
                        cancel_token.as_ref(),
                        inherited_timeouts,
                    )
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    });
    let mut by_index: BTreeMap<usize, R> = results.into_iter().collect();
    (0..items.len())
        .filter_map(|index| by_index.remove(&index))
        .collect()
}

/// One worker loop consuming sequential indexes from the shared queue.
fn worker<T, R, F>(
    next: &AtomicUsize,
    operation: &F,
    items: &[T],
    cancel: Option<&crate::cancel::CancelToken>,
    timeouts: Option<crate::timeouts::ActiveTimeouts>,
) -> Vec<(usize, R)>
where
    T: Sync,
    R: Send,
    F: Fn(usize, &T) -> R + Sync,
{
    let mut local = Vec::new();
    loop {
        let index = next.fetch_add(1, Ordering::Relaxed);
        if index >= items.len() {
            break;
        }
        let item = &items[index];
        let value = run_in_scope(cancel, timeouts, || operation(index, item));
        local.push((index, value));
    }
    local
}

/// Runs `operation` with inherited cancellation and timeout scopes.
fn run_in_scope<T>(
    cancel: Option<&crate::cancel::CancelToken>,
    timeouts: Option<crate::timeouts::ActiveTimeouts>,
    operation: impl FnOnce() -> T,
) -> T {
    crate::timeouts::scope_captured(timeouts, || match cancel {
        Some(token) => crate::cancel::scope(token, operation),
        None => operation(),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier, Mutex};
    use std::time::Duration;

    use super::{MAX_WORKERS, lock_manager, lock_provider, manager_for_provider, map};

    #[test]
    fn preserves_order_and_indexes() {
        let items: Vec<u32> = (0..10).collect();
        let results = map(&items, |index, value| (index, *value * 2));
        assert_eq!(
            results,
            items
                .iter()
                .map(|value| (*value as usize, *value * 2))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            map::<u32, u32, _>(&[], |_, value| *value),
            Vec::<u32>::new()
        );
        assert_eq!(map(&[7u32], |_, value| *value), vec![7]);
    }

    #[test]
    fn bounded_workers_preserve_order_with_uneven_latencies() {
        let items: Vec<usize> = (0..10).collect();
        let active = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let results = map(&items, |index, _| {
            let current = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(current, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis((9 - index) as u64 * 3));
            active.fetch_sub(1, Ordering::SeqCst);
            index * 10
        });
        assert_eq!(results, (0..10).map(|index| index * 10).collect::<Vec<_>>());
        assert!(peak.load(Ordering::SeqCst) <= MAX_WORKERS);
        assert!(peak.load(Ordering::SeqCst) > 1);
    }

    #[test]
    fn inherits_cancellation_scope_in_workers() {
        let token = crate::cancel::CancelToken::new();
        token.request();
        let results = crate::cancel::scope(&token, || {
            map(&[1u8, 2, 3, 4, 5], |_, _| crate::cancel::is_requested())
        });
        assert_eq!(results, vec![true; 5]);
    }

    #[test]
    fn shared_manager_lock_excludes_overlap_but_other_managers_run() {
        let manager = format!("test-manager-{}", std::process::id());
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let barrier = Arc::new(Barrier::new(4));
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        for index in 0..2 {
            let manager = manager.clone();
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            let barrier = Arc::clone(&barrier);
            let log = Arc::clone(&log);
            handles.push(std::thread::spawn(move || {
                barrier.wait();
                let _guard = lock_manager(&manager);
                let current = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(current, Ordering::SeqCst);
                log.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .push((index, std::time::Instant::now()));
                std::thread::sleep(Duration::from_millis(120));
                active.fetch_sub(1, Ordering::SeqCst);
            }));
        }
        let other_a = format!("{manager}-other-a");
        let other_b = format!("{manager}-other-b");
        for (key, delay) in [(other_a, 80u64), (other_b, 80)] {
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            let barrier = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                barrier.wait();
                let _guard = lock_manager(&key);
                let current = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(current, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(delay));
                active.fetch_sub(1, Ordering::SeqCst);
            }));
        }
        for handle in handles {
            handle.join().expect("thread completes");
        }
        // The two same-manager operations cannot overlap; with the two other
        // managers active concurrently, the peak is above one but never more
        // than three allowed distinct managers.
        assert!(peak.load(Ordering::SeqCst) >= 2);
        let entries = log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        assert_eq!(entries.len(), 2);
        let mut elapsed: Vec<_> = entries.into_iter().map(|(_, at)| at).collect();
        elapsed.sort();
        assert!(elapsed[1].duration_since(elapsed[0]) >= Duration::from_millis(100));
    }

    #[test]
    fn winget_and_msstore_share_one_manager_key() {
        assert_eq!(manager_for_provider("winget"), "winget");
        assert_eq!(manager_for_provider("msstore"), "winget");
        assert_eq!(manager_for_provider("linux"), manager_for_provider("aur"));
        let key = format!("test-provider-lock-{}", std::process::id());
        // Locking a unique provider name twice from one scope would deadlock
        // unless the first guard is released; verify drop releases it.
        {
            let _guard = lock_provider(&key);
        }
        let _guard = lock_provider(&key);
    }
}
