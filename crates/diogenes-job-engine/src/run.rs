//! Running one job, wherever that is.

use std::fmt::Debug;

use diogenes_archive::ArchiveCandidateSet;
use diogenes_archive_candidates::linked_archive_candidates;
use diogenes_job_model::JobCommand;
use diogenes_job_proto::{JobEvent, JobOutcome, JobSpec};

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
/// call this one.
///
/// # Panics
///
/// Always, until roadmap package M1.I. See [`run_job_among`].
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink) -> JobOutcome {
    run_job_among(spec, link, linked_archive_candidates())
}

/// Runs a job to its end among `candidates`: the real choice, for tests and for
/// a caller who knows better (0012 C3).
///
/// Blocks the calling thread, which becomes the job's control thread, until the
/// job has ended and its threads have finished or been given up on (0008 §3).
/// It knows nothing about where it runs (0008 §1.2). What it finds out goes
/// through `link`, `Finished` last, holding the outcome that is also returned;
/// `Hosted` is the host's to send, before this is called.
///
/// `spec.backend` names candidates by id; an id `candidates` does not have is
/// passed over as `NotInThisBuild` and is not an error of its own.
///
/// What a candidate returns from `open` is believed (0016 item 1). `Refused` is
/// recorded and the next is tried. `Cancelled` ends the job as cancelled, `Io` as
/// `JobError::Io`, and `PasswordRequired` as `JobError::PasswordRequired` for no
/// entry in particular.
///
/// # Panics
///
/// Always, until roadmap package M1.I writes the body (a `List` job; the other
/// kinds are M2's). It has no way to report that as an outcome: no `JobError`
/// means "not written yet", and one that nearly fits would be believed.
pub fn run_job_among(spec: JobSpec, link: &mut dyn JobLink, candidates: &ArchiveCandidateSet) -> JobOutcome {
    unimplemented!(
        "run_job has only its signature until roadmap package M1.I; asked for {:?} over {link:?} among {:?}",
        spec.kind,
        candidates.rows(),
    )
}
