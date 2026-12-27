//! What a job says while it runs.

use diogenes_archive_model::{ArchiveListing, BackendProbe, BackendResolution, EntryOwnHeaderDisagreement, EntryRecord};
use diogenes_job_model::{JobIsolation, JobIsolationReason, JobProgressSnapshot, JobPrompt, JobPromptId, JobState};
use serde::{Deserialize, Serialize};

use crate::{ArchiveJobOutcome, JobDiagnostic, JobExecutionPlan};

/// The one typed stream a job emits, in order (0008 §3; kept whole by 0012
/// C5).
///
/// Everything but `Progress` is delivered first in, first out, never merged
/// and never dropped, because each says something no later event repeats. That
/// is affordable only while the number of events does not follow the number of
/// entries; `Entries` is batched for this reason (0008 "Revisit if").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(clippy::large_enum_variant, reason = "as 0008 §3 writes it; the two large variants are each sent once per job")]
pub enum JobEvent {
    /// Always first, and from the host: where the job runs and why there.
    Hosted { isolation: JobIsolation, reason: JobIsolationReason },
    /// Why this backend, or this delegate, and why this shape. Who was chosen
    /// is `resolution.chosen` and is said nowhere else (0014 item 2). A
    /// `ProbeBackends` job chooses nobody and does not send this.
    ///
    /// `makes` is `Some` for an `Extract` of an archive with an index, and is said before anything is
    /// made (0036 section 1). A `Test` and a `List` make nothing, and what an archive without an index
    /// has made is known at its end.
    Planned { plan: JobExecutionPlan, resolution: BackendResolution, makes: Option<JobMakes> },
    StateChanged(JobState),
    /// The ONLY lossy variant: latest wins.
    Progress(JobProgressSnapshot),
    PromptRaised(JobPrompt),
    /// The question no longer needs an answer, and any view of it should go.
    PromptWithdrawn(JobPromptId),
    Diagnostic(JobDiagnostic),
    /// From a `List` job: at most 4096 entries or 50 ms' worth.
    Entries(JobEntryBatch),
    /// From a `List` job, once, after the last `Entries`: everything there is, was sent.
    ///
    /// The document is complete from here on, however the job ends (0037 item 3). The seal
    /// counts and digests every record, so it cannot exist earlier, and a listing that was
    /// stopped before has none: its entries can be shown, and no job can address them, because
    /// there is nothing to pin the job to (0007 D4.3; 0014 item 5).
    Listed(ArchiveListing),
    /// From a `List` job, after `Listed`: how far the entries' own headers have been compared
    /// with the index. `compared` is the total so far, and `differ` those that were found since
    /// the last of these, in the listing's order. At least every 500 ms while there is progress;
    /// at most 4096 remarks in one. How it ended is in
    /// [`ArchiveJobReport::own_headers`](crate::ArchiveJobReport::own_headers).
    OwnHeaders { compared: u64, differ: Vec<EntryOwnHeaderRemark> },
    /// From a `ProbeBackends` job: one for each candidate, sent as soon as it
    /// has been probed. The next one may crash the process, and what is known by
    /// then must have left it (0014 item 1).
    BackendProbed(BackendProbe),
    /// Always last from the engine. A job can end without it: see
    /// [`ArchiveJobEnd`](crate::ArchiveJobEnd).
    Finished(ArchiveJobOutcome),
}

/// What a job makes if nothing of it is there yet (0036 section 1). Without what is staged on the
/// way: that is there twice for a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobMakes {
    /// Entries the job is about, folders' entries among them.
    pub entries: u64,
    /// Files and links, each name once, unless the job was told to keep both of two that share one. A
    /// hard link is no thing of its own, but another name of a file.
    pub files: u64,
    /// Every folder, listed or only on the way to something, as the destination tells names apart.
    pub folders: u64,
    /// Of those, the ones that no entry stands for.
    pub unlisted_folders: u64,
    /// Listed sizes. `None`: of some it is not known.
    pub bytes: Option<u64>,
}

/// That the own header of the entry of this number says something else than the index (0037
/// item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryOwnHeaderRemark {
    pub ordinal: u64,
    pub disagrees: EntryOwnHeaderDisagreement,
}

/// Consecutive records of a listing (0007 D5: "`JobEntryBatch` =
/// `Vec<EntryRecord>`").
///
/// To be consumed, never collected. A record is everything a backend said, 720
/// bytes and its text on a 64-bit machine, so a million kept whole are most of
/// a gigabyte. The engine folds each into the seal's digest and sends it on; the
/// store's derivation worker turns each batch into columns (0003 D5).
pub type JobEntryBatch = Vec<EntryRecord>;
