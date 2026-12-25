//! Freeing document-sized values without the UI thread waiting for it.

use diogenes_job_proto::JobEntryBatch;

/// From this many entries on it is worth a thread. Freeing a million takes about
/// 5 ms (release build, measured 2026-12-25), so this many take a tenth of
/// `UPDATE_BUDGET`; starting a thread takes less.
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
    if entries >= WORTH_A_THREAD {
        // If no thread can be had, the closure is dropped here with all that is
        // in it: late, and nothing worse.
        let _ = std::thread::Builder::new().name("diogenes-free".to_owned()).spawn(move || drop(parts));
    }
}

/// Drops a batch that nobody wants, on another thread if that takes longer than
/// starting one. A record is several allocations and not a row of a column.
pub(crate) fn free_records(batch: JobEntryBatch) {
    free_elsewhere(batch.len().saturating_mul(COLUMN_ROWS_A_RECORD_IS_WORTH), batch);
}

/// By allocations: a record's path, its encoding's name, and what else it has.
const COLUMN_ROWS_A_RECORD_IS_WORTH: usize = 10;
