//! Freeing document-sized values without the UI thread waiting for it.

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
pub(super) fn free_elsewhere<T: Send + 'static>(entries: usize, parts: T) {
    if entries >= WORTH_A_THREAD {
        // If no thread can be had, the closure is dropped here with all that is
        // in it: late, and nothing worse.
        let _ = std::thread::Builder::new().name("diogenes-free".to_owned()).spawn(move || drop(parts));
    }
}
