//! Freeing document-sized values without the UI thread waiting for it.

use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};

use diogenes_job_proto::{JobDiagnostic, JobEntryBatch};

use crate::job::JobAccount;

/// From this many entries on it is worth handing on. Freeing a million takes about
/// 5 ms (release build, measured 2026-12-25), so this many take a tenth of
/// `UPDATE_BUDGET`; handing them on takes some microseconds.
const WORTH_A_THREAD: usize = 40_000;

/// Drops what a snapshot or a table of `entries` entries was made of, on another
/// thread if it is large.
///
/// Whoever lets go last frees, and that is mostly the UI thread: the store
/// installing the next snapshot, an adapter replacing `shown`, a window closing.
/// None of them can know that it is the last, so the values see to it
/// themselves.
///
/// **This helps only if `parts` were allocated on another thread too**, as they are by
/// the derivation workers. glibc gives memory back to the arena it came from, and holds
/// that arena's lock while it does: 4 ms for a heap of 64 MiB. A UI thread that had
/// allocated them itself would wait that long in its next `malloc`, whoever frees
/// (`docs/research/store-collections-at-scale.md`, "The 4 ms on the hosted runner").
pub(super) fn free_elsewhere<T: Send + 'static>(entries: usize, parts: T) {
    if entries >= WORTH_A_THREAD
        && let Some(thread) = THE_ONE_THAT_FREES.get_or_init(start_freeing)
    {
        // An error, or no thread at all: they are dropped here, late, and nothing worse.
        let _ = thread.send(Box::new(move || drop(parts)));
    }
}

type Freeing = Box<dyn FnOnce() + Send>;

/// One thread for all, and not one for each. To start one, whoever does needs the lock of the process's
/// address space, for its stack, and the thread before may be holding that while it gives a snapshot
/// back: the UI thread then waited up to 2 ms, where it was to be spared the wait
/// (`docs/research/store-collections-at-scale.md`, "The thread that was to spare a wait").
static THE_ONE_THAT_FREES: OnceLock<Option<Sender<Freeing>>> = OnceLock::new();

fn start_freeing() -> Option<Sender<Freeing>> {
    let (thread, to_free) = channel::<Freeing>();
    std::thread::Builder::new().name("diogenes-free".to_owned()).spawn(move || to_free.into_iter().for_each(|free| free())).ok().map(|_| thread)
}

/// Drops a batch that nobody wants, on another thread if that takes longer than
/// handing it on. A record is several allocations and not a row of a column.
pub(crate) fn free_records(batch: JobEntryBatch) {
    free_elsewhere(batch.len().saturating_mul(COLUMN_ROWS_A_RECORD_IS_WORTH), batch);
}

/// By allocations: a record's path, its encoding's name, and what else it has. An item of an account has a
/// name, a reason and what can be done.
const COLUMN_ROWS_A_RECORD_IS_WORTH: usize = 10;

/// Drops the accounts of ended jobs, and what one said for the log, likewise.
pub(crate) fn free_accounts(accounts: Vec<JobAccount>, diagnostics: Vec<JobDiagnostic>) {
    let named: usize = accounts.iter().flat_map(JobAccount::parts).map(|part| part.named.len()).sum();
    free_elsewhere((named + diagnostics.len()).saturating_mul(COLUMN_ROWS_A_RECORD_IS_WORTH), (accounts, diagnostics));
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread::{self, ThreadId};

    use super::*;

    /// Says on which thread it was let go of.
    #[derive(Debug)]
    struct Probe(mpsc::Sender<ThreadId>);

    impl Drop for Probe {
        fn drop(&mut self) {
            let _ = self.0.send(thread::current().id());
        }
    }

    /// No session that is timed can hold this: what giving memory back costs is the allocator's
    /// to say, and in one that had its reasons to keep it the million rows cost nothing.
    #[test]
    #[expect(clippy::disallowed_methods, reason = "a test, which waits for the thread that frees")]
    fn what_is_large_goes_on_another_thread_and_what_is_small_where_it_is() {
        let freed_on = |entries| {
            let (freed, on) = mpsc::channel();
            free_elsewhere(entries, Probe(freed));
            on.recv().unwrap()
        };
        let elsewhere = freed_on(WORTH_A_THREAD);
        assert_ne!(elsewhere, thread::current().id());
        assert_eq!(freed_on(WORTH_A_THREAD), elsewhere, "to start another could wait for this one");
        assert_eq!(freed_on(WORTH_A_THREAD - 1), thread::current().id());
    }
}
