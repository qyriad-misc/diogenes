//! A platform facility that performs a whole verb (0007 D1, D3).

use std::fmt::Debug;

use diogenes_archive_model::{ArchiveCreateOptions, ArchiveDelegateId, ArchiveDelegatePresence, ArchiveDelegateTerms, ArchiveFormat, BackendRefusal};
use diogenes_job_model::JobWirePath;
use diogenes_job_proto::JobStagingPlan;
use serde::{Deserialize, Serialize};

use crate::{ArchiveError, JobStageContext};

/// Something that extracts or makes a whole archive and cannot be asked about
/// entries: gnome-autoar, `ditto`, Windows' `tar.exe` (0007 D1). A trait apart
/// from [`ArchiveBackend`](crate::ArchiveBackend), because as one it would have
/// to lie or leave things out.
///
/// One value per process, shared by the job's threads.
pub trait ArchiveOperationDelegate: Debug + Send + Sync {
    /// The same every time, and the same as the row's in the candidate set.
    fn id(&self) -> ArchiveDelegateId;

    /// Finds the facility, as [`ArchiveBackend::presence`](crate::ArchiveBackend::presence)
    /// does. A program run as a child is `BackendCodeKind::Rust`: its crash is
    /// its own.
    fn presence(&self) -> Result<ArchiveDelegatePresence, BackendRefusal>;

    /// Whether it would do this, and what the job gives up if it does. Decided
    /// from the verb alone, without opening the archive. `NotOffered` for a
    /// verb or format it cannot do; `Unsupported` for an option it cannot
    /// honour. Whether the terms are acceptable is the engine's question.
    fn offers(&self, verb: &ArchiveWholeVerb) -> Result<ArchiveDelegateTerms, BackendRefusal>;

    /// Does it, and returns when it is done. Called only after `offers` agreed
    /// to the same verb.
    ///
    /// Writes only inside the staging directory, of which there is exactly one
    /// for a whole verb. The engine, never the facility, commits: it vets the
    /// staged tree and compares it with the listing first (0007 D4.5). What
    /// lies in staging after an error is the engine's to remove.
    ///
    /// Keep to the terms: report with `add_bytes` or `add_entry` exactly what
    /// `progress` says, and end when `cx` is cancelled. One that is `Cooperative`
    /// checkpoints, which is also how the job is paused; one that is `KillOnly`
    /// cannot be paused. A child process is
    /// [registered](JobStageContext::register_child) so that it dies with the
    /// job, and its failure is
    /// [`FacilityFailed`](ArchiveError::FacilityFailed) with its own words. Not
    /// permitted: work done by a process outside the job's tree, such as a
    /// D-Bus service (0007 D7).
    fn run(&self, verb: &ArchiveWholeVerb, staging: &JobStagingPlan, cx: &JobStageContext) -> Result<ArchiveDelegateReport, ArchiveError>;
}

/// What a delegate can be asked to do (0007 D3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveWholeVerb {
    /// Everything in `archive`, into the staging directory.
    ExtractAll { archive: JobWirePath, format: ArchiveFormat },
    /// One archive in the staging directory, holding `inputs` at its root. It
    /// is the only thing there afterwards; its name is not looked at.
    Compress { inputs: Vec<JobWirePath>, format: ArchiveFormat, options: ArchiveCreateOptions },
}

/// What a delegate has to say when it is done (0007 D3). What it *did* is not
/// here: the engine reads that from the staged tree, whoever wrote it. No
/// ruling fixes this shape.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveDelegateReport {
    /// Warnings of a run that succeeded, in the facility's own words.
    pub warnings: Vec<String>,
}
