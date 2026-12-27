//! What the end of an archive's job says besides how it ended (0052).
//!
//! How it ended is [`JobOutcome`] and [`JobEnd`], which name no archive and are of
//! `diogenes-job-model`. What is here travels beside them in one message, since whoever reads an
//! end decides from both. A fact about an archive that is wanted later goes into
//! [`ArchiveJobReport`] and not into the end: an application without archives hears nothing of it.

use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, EntryPath, JobArchiveFingerprint};
use diogenes_job_model::{JobAbandonedWorker, JobAccount, JobCommitReport, JobEnd, JobOutcome, JobStartError, JobWirePath, JobWorkerExit};
use serde::{Deserialize, Serialize};

use crate::failure::of_worker_death;
use crate::{JobDiagnostic, JobError};

/// What the engine says about itself: [`JobEvent::Finished`](crate::JobEvent::Finished).
///
/// Made by one of three functions, so that the words of a failure and its typed cause cannot
/// disagree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveJobOutcome {
    pub outcome: JobOutcome,
    pub archive: ArchiveJobReport,
}

/// What a job learnt that is about its archive, and why it failed if it did.
///
/// No `Default`: whoever ends a job says each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveJobReport {
    /// The archive as this job left it, if it changed or created it: its new
    /// modification time reaches the platform shell from here, without asking
    /// the disk (0008 A7; 0006 D2.4).
    pub changed: Option<JobArchiveFingerprint>,
    /// How the entries' own headers compared with the index: of a `List` job those of every
    /// entry, and of another those whose data it read. For the log and for scripts, which see
    /// from its end whether a zero means that there is nothing (0037 items 4.6 and 5.4).
    pub own_headers: ArchiveOwnHeaders,
    /// The typed cause, for the log and for scripts. `Some` exactly if the outcome is
    /// `Failed`, whose `failure` is its words.
    pub error: Option<JobError>,
    /// Of a job that ran to its end, else empty. For the log: nothing is told from them.
    pub diagnostics: Vec<JobDiagnostic>,
}

/// What a job had found out about its archive when it ended, however it did: the part of an
/// [`ArchiveJobReport`] that each of the three endings has. It does not cross by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveJobFindings {
    /// See [`ArchiveJobReport::changed`].
    pub changed: Option<JobArchiveFingerprint>,
    /// See [`ArchiveJobReport::own_headers`].
    pub own_headers: ArchiveOwnHeaders,
}

impl ArchiveJobOutcome {
    /// See [`JobOutcome::Completed`].
    pub fn completed(committed: JobCommitReport, account: JobAccount, diagnostics: Vec<JobDiagnostic>, found: ArchiveJobFindings) -> Self {
        Self { outcome: JobOutcome::Completed { committed, account }, archive: found.reported(None, diagnostics) }
    }

    /// See [`JobOutcome::Cancelled`].
    pub fn cancelled(committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath>, found: ArchiveJobFindings) -> Self {
        Self { outcome: JobOutcome::Cancelled { committed, abandoned, debris }, archive: found.reported(None, Vec::new()) }
    }

    /// See [`JobOutcome::Failed`]. The words are made here, from the cause (0012 C5.2).
    pub fn failed(error: JobError, committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath>, found: ArchiveJobFindings) -> Self {
        Self { outcome: JobOutcome::Failed { failure: error.failure(), committed, abandoned, debris }, archive: found.reported(Some(error), Vec::new()) }
    }
}

impl ArchiveJobFindings {
    fn reported(self, error: Option<JobError>, diagnostics: Vec<JobDiagnostic>) -> ArchiveJobReport {
        let Self { changed, own_headers } = self;
        ArchiveJobReport { changed, own_headers, error, diagnostics }
    }
}

/// What is known of the archive when a host ends the job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(clippy::large_enum_variant, reason = "as 0052 section 2 writes it; there is one per job")]
pub enum ArchiveJobEnding {
    Reported(ArchiveJobReport),
    /// It went away without an outcome. `candidate` is from the last
    /// `JobDiagnostic::BackendAttempting` the host saw, and an input to that
    /// candidate's health (0007 D4.6). `None` if the worker died before trying
    /// any, which is nobody's strike (0014 item 2). `last_entry` is from the last
    /// entries that were told of, so near the culprit and not proof of it.
    WorkerDied { candidate: Option<BackendCandidate>, last_entry: Option<EntryPath> },
}

/// Both sides of an end. A host makes it and hands it on whole: a worker's death without what it
/// was reading with is a listing that is never tried another way, and nothing would say so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveJobEnd {
    pub end: JobEnd,
    /// `None` if nothing was heard of an archive: the job never began, or was killed.
    pub archive: Option<ArchiveJobEnding>,
}

impl ArchiveJobEnd {
    /// As the engine says it.
    pub fn reported(outcome: ArchiveJobOutcome) -> Self {
        let ArchiveJobOutcome { outcome, archive } = outcome;
        Self { end: JobEnd::Reported(outcome), archive: Some(ArchiveJobEnding::Reported(archive)) }
    }

    /// Nobody opened an archive.
    pub fn not_started(error: JobStartError) -> Self {
        Self { end: JobEnd::NotStarted { error }, archive: None }
    }

    /// The worker went away without an outcome. What a person is told says whether it had
    /// begun with the archive.
    pub fn worker_died(exit: JobWorkerExit, candidate: Option<BackendCandidate>, last_entry: Option<EntryPath>, stderr_tail: String) -> Self {
        let failure = of_worker_death(exit, candidate.as_ref(), last_entry.as_ref());
        Self { end: JobEnd::WorkerDied { failure, exit, stderr_tail }, archive: Some(ArchiveJobEnding::WorkerDied { candidate, last_entry }) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_has_its_typed_cause_beside_it_and_nothing_else_has_one() {
        let found = || ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
        let nothing = JobCommitReport::default;
        let error = JobError::DelegateResultDiffers { delegate: diogenes_archive_model::ArchiveDelegateId("d".to_owned()), difference: "one is missing".to_owned() };

        let ended = [
            ArchiveJobOutcome::completed(nothing(), JobAccount::default(), Vec::new(), found()),
            ArchiveJobOutcome::cancelled(nothing(), Vec::new(), Vec::new(), found()),
            ArchiveJobOutcome::failed(error, nothing(), Vec::new(), Vec::new(), found()),
        ];
        for ArchiveJobOutcome { outcome, archive } in ended {
            match (outcome, archive.error) {
                (JobOutcome::Failed { failure, .. }, Some(error)) => assert_eq!(failure, error.failure()),
                (JobOutcome::Completed { .. } | JobOutcome::Cancelled { .. }, None) => {}
                (outcome, error) => panic!("{outcome:?} beside {error:?}"),
            }
        }
    }
}
