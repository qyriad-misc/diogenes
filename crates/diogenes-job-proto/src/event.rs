//! What a job says while it runs.

use diogenes_archive_model::{BackendProbe, BackendResolution, EntryRecord};
use diogenes_job_model::{JobIsolation, JobIsolationReason, JobProgressSnapshot, JobPrompt, JobPromptId, JobState};
use serde::{Deserialize, Serialize};

use crate::{JobDiagnostic, JobExecutionPlan, JobOutcome};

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
    Planned { plan: JobExecutionPlan, resolution: BackendResolution },
    StateChanged(JobState),
    /// The ONLY lossy variant: latest wins.
    Progress(JobProgressSnapshot),
    PromptRaised(JobPrompt),
    /// The question no longer needs an answer, and any view of it should go.
    PromptWithdrawn(JobPromptId),
    Diagnostic(JobDiagnostic),
    /// From a `List` job: at most 4096 entries or 50 ms' worth.
    Entries(JobEntryBatch),
    /// From a `ProbeBackends` job: one for each candidate, sent as soon as it
    /// has been probed. The next one may crash the process, and what is known by
    /// then must have left it (0014 item 1).
    BackendProbed(BackendProbe),
    /// Always last from the engine. A job can end without it: see
    /// [`JobEnd`](crate::JobEnd).
    Finished(JobOutcome),
}

/// Consecutive records of a listing (0007 D5: "`JobEntryBatch` =
/// `Vec<EntryRecord>`").
///
/// To be consumed, never collected. A record is everything a backend said, 720
/// bytes and its text on a 64-bit machine, so a million kept whole are most of
/// a gigabyte. The engine folds each into the seal's digest and sends it on; the
/// store's derivation worker turns each batch into columns (0003 D5).
pub type JobEntryBatch = Vec<EntryRecord>;
