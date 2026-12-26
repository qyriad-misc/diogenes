//! What an archive backend is: the traits for an entry-level backend, a
//! whole-verb delegate and a destination applier (0007 D1, D3).
//!
//! It also declares what a backend is handed while it works
//! ([`JobStageContext`], constructed by the engine) and the candidate set
//! ([`ArchiveCandidateSet`]: ids to code, for the process a job runs in), so
//! that a backend names both without linking the engine (0012 C2, C3).
//!
//! # Writing a backend
//!
//! Implement [`ArchiveBackend`] and what it hands out, in this order; each
//! step is usable without the next:
//!
//! 1. [`presence`](ArchiveBackend::presence) says what the backend could do
//!    and [`open`](ArchiveBackend::open) tries it on one file. Together with
//!    [`ArchiveSession::list`] that is a listing. What every backend must say
//!    alike has one function in `diogenes-archive-model`: an entry's name is
//!    `decode_entry_name`'s and its hazards `entry_path_hazards`', its check holds
//!    `stored_name_hash`, and what is a companion is `classify_entry_companion`'s
//!    to say.
//! 2. [`ArchiveSession::into_sequential`] reads every entry once, which any
//!    format allows; [`ArchiveSession::indexed`] and
//!    [`try_clone`](ArchiveSession::try_clone) read any entry, in parallel.
//!    The readers are owned and not borrowed: a decoder takes a
//!    [`reopen`](ArchiveSourceReader::reopen)ed reader for its own.
//! 3. [`ArchiveBackend::create`] and [`ArchiveSession::begin_rewrite`] write.
//!    Both have a default that declines.
//!
//! A facility that does a whole verb and cannot be asked about entries is an
//! [`ArchiveOperationDelegate`] instead. What a platform wants done to a file
//! once it is extracted, whoever extracted it, is a [`DestinationApplier`].
//!
//! # What holds everywhere
//!
//! - **Everything blocks.** These are called on the job's own threads, inside
//!   `run_job`, never on a UI thread. A facility with an event loop is adapted
//!   behind the blocking call and owns its loop on a thread of its own (0008
//!   §1.1).
//! - **Threads.** A backend, a delegate and an applier are shared by all of a
//!   job's threads. A session, a reader and a writer belong to one thread at a
//!   time and may be moved between them.
//! - **Stopping.** Call [`JobStageContext::checkpoint`] between chunks of at
//!   most 1 MiB and between entries. It blocks while the job is paused; when it
//!   answers `Err` the job is cancelled, so return `Cancelled` at once (`?`
//!   does) and clean nothing up: what was staged is the engine's to remove (0008
//!   §3). A method that is not handed a context uses a clone of the one its
//!   object was made with.
//! - **Calls that may never return** (a dead network share) are made inside a
//!   [`JobStageContext::entering`] guard, by whoever makes the call.
//! - **Readers carry typed errors.** Every `Read` that crosses this interface,
//!   in either direction, reports trouble as an [`ArchiveError`] inside an
//!   `io::Error`; [`ArchiveError::from_read_error`] takes it out again.
//! - **"Not reported" is an answer.** `ArchiveReported::NotReportedByBackend`
//!   means the archive may say and this backend did not; `NotStored` means the
//!   archive does not say. Never put a default in the place of either (0007
//!   D6).
//!
//! **"No ruling fixes this"** means here what it means in
//! `diogenes-job-model`: a ruling names the thing and does not say what is in
//! it, so it has the smallest shape its description allows, and whoever first
//! needs more of it may change it, in a "Seam change:" commit.
//!
//! [`testing`] has a complete miniature of all of this, over a toy format, for
//! the tests of whatever drives backends.
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.

mod applier;
mod backend;
mod candidates;
mod delegate;
mod error;
mod listing;
mod secrets;
mod source;
mod stage;
pub mod testing;
mod writer;

pub use applier::{ArchiveSourceMarker, DestinationApplier, DestinationApplierPlan, DestinationCompanionSource};
pub use backend::{ArchiveBackend, ArchiveIndexedReader, ArchiveSequentialReader, ArchiveSession, OwnHeaderComparison};
pub use candidates::{ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet, ArchiveCandidateSetProblem};
pub use delegate::{ArchiveDelegateReport, ArchiveOperationDelegate, ArchiveWholeVerb};
pub use error::{ArchiveEntryMismatch, ArchiveError, BackendAttemptError};
pub use listing::ArchiveListingDigest;
pub use secrets::ArchiveSecrets;
pub use source::{ArchiveSource, ArchiveSourceReader};
pub use stage::{
    JobCancelled, JobChildGuard, JobChildToken, JobStageContext, JobStageControl, JobStageCounters, JobSyscallGuard, JobSyscallToken,
};
pub use writer::{ArchiveRewriter, ArchiveSink, ArchiveWriteReport, ArchiveWriter, EntryWritten};
