//! What `update` asks to be done elsewhere (0003 D1.3).

use std::fmt::Debug;
use std::path::PathBuf;
use std::time::Duration;

use crate::job::{JobCommand, JobId};
use crate::{DerivationRequest, FactRequest, JobRequest, PlaceSearchId, StoreView};

/// Something the store wants done and may not do itself, as data (0003 D1.3).
#[derive(Debug, Clone)]
pub enum Effect {
    /// Not yet a `JobSpec`: turning a selection into entry ids is O(selected),
    /// so a worker thread does that, builds the specification, and calls
    /// `JobHost::start` with
    /// [`StoreInbox::observer`](crate::StoreInbox::observer) of `id`. If that
    /// cannot be done, post the [`JobEnded`](crate::Message::JobEnded) that says
    /// so: the store waits for the end of every job it has asked for.
    StartJob(JobRequest),
    /// Pass a command on to a job that was started.
    CommandJob {
        /// Which job.
        job: JobId,
        /// The command.
        command: JobCommand,
    },
    /// Work for the derivation workers.
    Derive(DerivationRequest),
    /// Find out where each of these files is, as the system resolves its path (0066). Post exactly one
    /// [`PlacesFound`](crate::Message::PlacesFound) for it, within `patience`, whatever the disk does: a request of
    /// somebody's waits for it, and it may be about a drive that never answers.
    FindPlaces {
        /// To be given back.
        search: PlaceSearchId,
        /// Whole paths, each once.
        files: Vec<PathBuf>,
        /// [`StoreTuning::place_patience`](crate::StoreTuning::place_patience).
        patience: Duration,
    },
    /// Facts that a part in view shows are to be worked out: for
    /// [`DerivationWorkers::derive_facts`](crate::DerivationWorkers::derive_facts). It comes after the
    /// `update` that caused it, when the store has published what the facts are about, and so
    /// not from [`update`](crate::update) itself.
    DeriveFacts(FactRequest),
}

/// Does what effects ask. The app supplies one; tests use
/// [`testing::RecordingExecutor`](crate::testing::RecordingExecutor).
pub trait EffectExecutor: Debug {
    /// Called on the UI thread, in the order the effects were caused, right
    /// after the `update` that caused them. **May only put the work somewhere
    /// else and return** (0003 D1.3): no file system, no waiting, and nothing
    /// proportional to a document. Results come back through the inbox.
    ///
    /// `view` is the store as that `update` left it: what a job's specification
    /// needs of the store's small state is read here, the listing's seal above
    /// all ([`StoreView::archive_state`]; 0014 item 5), and the platform a
    /// backend is chosen for ([`StoreView::platform`]). Copy it; the worker
    /// cannot read the store. (No ruling fixes this signature, and none says
    /// how the executor gets the seal.)
    fn execute(&mut self, effect: Effect, view: StoreView<'_>);
}
