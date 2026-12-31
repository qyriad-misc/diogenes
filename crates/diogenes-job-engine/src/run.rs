//! Running one job, wherever that is.

use std::fmt::Debug;
use std::sync::Arc;

use diogenes_archive::ArchiveCandidateSet;
use diogenes_archive_candidates::linked_archive_candidates;
use diogenes_archive_model::{BackendCandidate, BackendChoice, BackendRefusal};
use diogenes_job_model::{JobCommand, JobWirePath};
use diogenes_job_proto::{ArchiveJobOutcome, JobArchiveHold, JobError, JobEvent, JobKind, JobSpec};

use crate::pipeline::control::{JobSupervision, failed, finish, nothing_done, supervise};
use crate::JobDestination;
use crate::pipeline::extract::{ExtractionLimits, ExtractionOutputRequest, ExtractionRequest, extract_archive};
use crate::plan::JobMachineFacts;
use crate::list::{ListingRequest, list_archive};

/// The engine's only view of its venue (0008 §3): a pipe to another process, or
/// two queues to another thread. Implemented by a host, and by the worker's
/// `main`.
///
/// Called from the job's control thread alone, which is why neither method
/// takes `&self` and the trait does not ask for `Send`.
pub trait JobLink: Debug {
    /// Delivers one event, in order. Only `Progress` may be dropped, and only
    /// for a later one.
    ///
    /// The event has left this process, or is where the host will find it if
    /// this thread dies, when the call returns: `BackendAttempting` names the
    /// culprit of the crash that may come next (0007 D4.2).
    ///
    /// There is no result. A link whose other end is gone answers the next
    /// [`poll`](Self::poll) with `Cancel`, so that the job cleans up after itself
    /// (0008 §5 G2 rules the effect; that it travels this way is a reading).
    fn emit(&mut self, event: JobEvent);

    /// The next command that has arrived, or `None` if there is none now. Does
    /// not block.
    fn poll(&mut self) -> Option<JobCommand>;
}

/// Runs a job to its end among the candidates this build carries,
/// [`linked_archive_candidates`] (0008 §3's signature; 0012 C3). Both hosts
/// call this one. See [`run_job_among`].
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink) -> ArchiveJobOutcome {
    run_job_among(spec, link, linked_archive_candidates())
}

/// Runs a job to its end among `candidates`: the real choice, for tests and for
/// a caller who knows better (0012 C3).
///
/// Blocks the calling thread, which becomes the job's control thread, until the
/// job has ended and its threads have finished or been given up on (0008 §3). It
/// does no I/O on it: a dead disk delays neither a command nor an event.
/// It knows nothing about where it runs (0008 §1.2). What it finds out goes
/// through `link`, `Finished` last, holding the outcome that is also returned;
/// `Hosted` is the host's to send, before this is called.
///
/// `spec.backend` names candidates by id; an id `candidates` does not have is
/// passed over as `NotInThisBuild` and is not an error of its own.
///
/// `spec.isolation` is read as where the job *is*, so a host writes its decision
/// there. A candidate that runs foreign code is refused (`NeedsWorkerIsolation`,
/// 0007 D4.8) unless it says `WorkerProcess`: also if it says nothing, since a
/// crash in somebody's app is the worse mistake.
///
/// What a candidate returns from `open` is believed (0016 item 1). `Refused` is
/// recorded and the next is tried. `Cancelled` ends the job as cancelled, `Io` as
/// `JobError::Io`, `PasswordRequired` as `JobError::PasswordRequired` for no
/// entry in particular, and `Disputed` as `JobError::ArchiveDisputed` (0024).
///
/// Only `List`, `Extract` and `Test` jobs are done yet. The other kinds that name an archive
/// fail without touching it, and the failure says which roadmap package does them.
///
/// # Panics
///
/// If a candidate panics, with its payload, after the panic has been reported on
/// its own thread: there is no outcome, as there is none if it takes the process
/// down, and the host concludes the same from both (`JobEnd::WorkerDied`).
///
/// For `ProbeBackends`, until roadmap package M6.C. It has no archive that a
/// `JobError` could be about, and reporting candidates it did not look at would
/// be believed.
pub fn run_job_among(spec: JobSpec, link: &mut dyn JobLink, candidates: &ArchiveCandidateSet) -> ArchiveJobOutcome {
    let JobSpec { id, kind, backend, plan_overrides, staging, conflicts, prompts, isolation, on_supervisor_loss: _, tuning } = spec;
    match kind {
        JobKind::List { archive, options } => {
            let job = JobSupervision { id, archive: archive.clone(), prompts, tuning };
            let request = ListingRequest { archive, options, backend, isolation, plan_overrides, candidates: candidates.clone() };
            supervise(job, link, move |stage| list_archive(request, stage))
        }
        JobKind::Extract { archive, fingerprint, held_to, selection, destination } => {
            let places = match JobDestination::new(&destination, &staging) {
                Ok(places) => Arc::new(places),
                Err(error) => return finish(link, nothing_done(), failed(*error)),
            };
            let request = ExtractionRequest {
                archive: archive.clone(),
                fingerprint,
                held_to,
                selection,
                backend,
                isolation,
                plan_overrides,
                candidates: candidates.clone(),
                conflicts,
                prompts,
                max_staged_uncommitted: tuning.max_staged_uncommitted,
                limits: ExtractionLimits { unlisted_folders: tuning.unlisted_folders, room: tuning.room },
                output: Some(ExtractionOutputRequest { destination, places }),
                machine: JobMachineFacts::here(),
            };
            supervise(JobSupervision { id, archive, prompts, tuning }, link, move |stage| extract_archive(request, stage))
        }
        JobKind::Test { archive, fingerprint, selection } => {
            let request = ExtractionRequest {
                archive: archive.clone(),
                fingerprint,
                held_to: JobArchiveHold::NoDocument,
                selection,
                backend,
                isolation,
                plan_overrides,
                candidates: candidates.clone(),
                conflicts,
                prompts,
                max_staged_uncommitted: tuning.max_staged_uncommitted,
                limits: ExtractionLimits { unlisted_folders: tuning.unlisted_folders, room: tuning.room },
                output: None,
                machine: JobMachineFacts::here(),
            };
            supervise(JobSupervision { id, archive, prompts, tuning }, link, move |stage| extract_archive(request, stage))
        }
        JobKind::Add { archive, .. } => not_written_yet(link, archive, &backend, candidates, "adding to an archive or creating one", "M5.A"),
        JobKind::Delete { archive, .. } => not_written_yet(link, archive, &backend, candidates, "deleting from an archive", "M5.A"),
        JobKind::ProbeBackends => unimplemented!("probing the archive backends is not written yet; it is roadmap package M6.C"),
    }
}

/// Nobody in this build can do it, which is what the outcome says, of each
/// candidate that would have been asked.
fn not_written_yet(
    link: &mut dyn JobLink,
    archive: JobWirePath,
    choice: &BackendChoice,
    candidates: &ArchiveCandidateSet,
    what: &str,
    package: &str,
) -> ArchiveJobOutcome {
    let mut asked = candidates_named(choice);
    if asked.is_empty() {
        asked = candidates.rows().iter().map(|row| row.candidate.clone()).collect();
    }
    let because = format!("{what} is not written yet; it is roadmap package {package}");
    let passed_over = asked.into_iter().map(|candidate| (candidate, BackendRefusal::NotInThisBuild { because: because.clone() })).collect();
    finish(link, nothing_done(), failed(JobError::NoBackendAccepted { archive, passed_over }))
}

/// Whichever format the archive turns out to have, each once.
fn candidates_named(choice: &BackendChoice) -> Vec<BackendCandidate> {
    let mut named: Vec<BackendCandidate> = match choice {
        BackendChoice::Chain { rules, .. } => rules.iter().flat_map(|rule| rule.order.clone()).collect(),
        BackendChoice::Pinned { seal, .. } => vec![BackendCandidate::Backend(seal.backend.clone())],
        BackendChoice::Delegate { delegate, otherwise, .. } => {
            [vec![BackendCandidate::Delegate(delegate.clone())], candidates_named(otherwise)].concat()
        }
    };
    let mut seen = Vec::new();
    named.retain(|candidate| {
        let is_new = !seen.contains(candidate);
        seen.push(candidate.clone());
        is_new
    });
    named
}
