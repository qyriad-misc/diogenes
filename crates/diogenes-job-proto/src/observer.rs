//! Who a host tells.

use std::fmt::Debug;

use diogenes_job_model::{JobEnd, JobProgressSnapshot};

use crate::{ArchiveJobEnding, JobEvent};

/// What a host calls as a job goes on (0008 §3). The app has one, provided by
/// the store, which only forwards to the store's inbox (0008 A5).
///
/// Called on the host's threads: an implementation must return at once and
/// must not call back into the host.
///
/// A trait in a data crate, admitted because every type in its signatures is
/// data declared in these crates, no method has a body, and nothing here holds
/// a `dyn` of it (0012 C4). It is here so that the store can implement it
/// without depending on the host.
pub trait JobObserver: Debug + Send + Sync {
    /// Latest wins: at most one wake pending, never a queue.
    fn progress(&self, snap: &JobProgressSnapshot);
    /// First in, first out; never coalesced, never dropped.
    fn event(&self, event: &JobEvent);
    /// Exactly once, last. `archive` is `None` if nothing was heard of an archive, which an
    /// archive's own job says too if no worker spoke (0052).
    fn ended(&self, end: &JobEnd, archive: Option<&ArchiveJobEnding>);
}
