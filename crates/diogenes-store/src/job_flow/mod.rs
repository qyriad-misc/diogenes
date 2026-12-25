//! What the store does with what a job says, and with what is said to it.
//!
//! Written here: the job's state, progress, controls and end, and the seal of a
//! listing. A job's prompts, and re-listing after a worker has died, are roadmap
//! package M2.G.

use diogenes_job_proto::{JobEnd, JobEvent, JobOutcome};

use crate::collection::free_records;
use crate::document::DocumentState;
use crate::job::{JobCommand, JobControl, JobId, JobProgressSnapshot, JobState};
use crate::{
    DerivationRequest, DocumentId, Effect, JobWork, JobWorkKind, RequestAttendance, StoreDiagnostic, StoreJobEnding, StoreJobState,
    StoreState,
};

/// A job, and what is nobody's business but the store's.
#[derive(Debug)]
pub(crate) struct JobRecord {
    pub view: StoreJobState,
    /// Of the scope that started it; whatever is started when it ends inherits
    /// it (0013 C9.3).
    attendance: RequestAttendance,
    /// The document whose entries it reads, if it is a listing.
    pub lists: Option<DocumentId>,
}

impl StoreState {
    pub(crate) fn record_job(&mut self, job: JobId, work: &JobWork, attendance: RequestAttendance) {
        let (lists, destination) = match &work.kind {
            JobWorkKind::List { .. } => (work.document, None),
            JobWorkKind::Extract { destination, .. } => (None, Some(destination.clone())),
        };
        // Until the archive is listed to its end again, nothing says what its
        // entries' numbers mean.
        if let Some(document) = lists.and_then(|document| self.documents.get_mut(&document)) {
            let archive = &mut document.archive;
            archive.seal = None;
            archive.listing = Some(job);
            // What was observed is about entries. Where none are shown, it is about nothing.
            if archive.entries_of.is_none() {
                archive.facts = None;
            }
        }
        let view = StoreJobState {
            operation: work.operation,
            document: work.document,
            destination,
            state: JobState::Planning,
            progress: None,
            control_pending: None,
            ending: None,
        };
        self.jobs.insert(job, JobRecord { view, attendance, lists });
    }

    /// The three rules of 0012 C8. Nothing for a job that has ended or was never
    /// there: the click was in flight. A pending cancel absorbs whatever comes
    /// after it; what is pending already is not asked for twice.
    pub(crate) fn control_job(&mut self, job: JobId, control: JobControl) -> Option<Effect> {
        let view = &mut self.jobs.get_mut(&job)?.view;
        if view.ending.is_some() || view.control_pending == Some(JobControl::Cancel) || view.control_pending == Some(control) {
            return None;
        }
        view.control_pending = Some(control);
        Some(Effect::CommandJob { job, command: control.into() })
    }

    pub(crate) fn command_job(&mut self, job: JobId, command: JobCommand) -> Option<Effect> {
        match command {
            JobCommand::Pause => self.control_job(job, JobControl::Pause),
            JobCommand::Resume => self.control_job(job, JobControl::Resume),
            JobCommand::Cancel => self.control_job(job, JobControl::Cancel),
            command @ JobCommand::Answer { .. } => {
                self.jobs.get(&job).filter(|record| record.view.ending.is_none())?;
                Some(Effect::CommandJob { job, command })
            }
        }
    }

    pub(crate) fn job_event(&mut self, job: JobId, event: JobEvent) -> Result<Option<Effect>, StoreDiagnostic> {
        let record = running(&mut self.jobs, "Message::JobEvent", job)?;
        match event {
            JobEvent::StateChanged(state) => {
                if record.view.control_pending.is_some_and(|control| confirms(&state, control)) {
                    record.view.control_pending = None;
                }
                record.view.state = state;
            }
            JobEvent::Progress(progress) => record.view.progress = Some(progress),
            JobEvent::Planned { plan: _, resolution } => {
                if record.lists.is_some() {
                    if let Some((_, document)) = being_read_by(&mut self.documents, record, job) {
                        document.archive.facts.clone_from(&resolution.facts);
                        document.archive.resolution = Some(resolution);
                    }
                } else if let Some(document) = record.view.document.and_then(|document| self.documents.get_mut(&document)) {
                    document.archive.resolution = Some(resolution);
                }
            }
            JobEvent::Entries(batch) => {
                let document = being_read_by(&mut self.documents, record, job).map(|(id, document)| {
                    if !batch.is_empty() {
                        document.archive.entries_of = Some(job);
                    }
                    id
                });
                // Not looked into: moved on to a worker, whatever its size
                // (0003 D3). For a document that has closed, or is being read anew,
                // there is no one to want them.
                let Some(basis) = document.and_then(|document| self.listing_basis(document)) else {
                    free_records(batch);
                    return Ok(None);
                };
                return Ok(Some(Effect::Derive(DerivationRequest::Ingest { basis, listing: job, batch })));
            }
            JobEvent::Diagnostic(diagnostic) => self.diagnostics.write(StoreDiagnostic::Job { job, diagnostic: Box::new(diagnostic) }),
            // Where a job runs is no view's business. When that is not where it
            // should, the host sends a diagnostic as well.
            JobEvent::Hosted { .. } => {}
            // The host reports the end itself, and may know better: `JobEnded`.
            JobEvent::Finished(_) => {}
            event @ (JobEvent::PromptRaised(_) | JobEvent::PromptWithdrawn(_)) => {
                unimplemented!("{job:?} sent {event:?}; a job's prompts are roadmap package M2.G")
            }
            event @ JobEvent::BackendProbed(_) => unimplemented!("{job:?} sent {event:?}; probe results are roadmap package M6.C"),
        }
        Ok(None)
    }

    pub(crate) fn job_progressed(&mut self, job: JobId, progress: JobProgressSnapshot) -> Result<(), StoreDiagnostic> {
        running(&mut self.jobs, "Message::JobProgressed", job)?.view.progress = Some(progress);
        Ok(())
    }

    /// Records the end. Answers with who was there when the job was started, and
    /// with what a view is told.
    pub(crate) fn job_ended(&mut self, job: JobId, end: &JobEnd, effects: &mut Vec<Effect>) -> Result<(RequestAttendance, StoreJobEnding), StoreDiagnostic> {
        let record = running(&mut self.jobs, "Message::JobEnded", job)?;
        let ending = match (end, end.failure()) {
            (_, Some(failure)) => StoreJobEnding::Failed(failure),
            (JobEnd::Reported(JobOutcome::Completed { committed, .. }), None) => {
                StoreJobEnding::Completed { entries_left_out: committed.entries_left_out() }
            }
            // `failure` is `None` for these two outcomes only.
            (_, None) => StoreJobEnding::Cancelled,
        };
        record.view.control_pending = None;
        record.view.ending = Some(ending.clone());
        let attendance = record.attendance;

        match end {
            JobEnd::Reported(JobOutcome::Completed { committed, .. }) => {
                if let Some((id, DocumentState { archive, .. })) = being_read_by(&mut self.documents, record, job) {
                    archive.seal.clone_from(&committed.listing);
                    // It found nothing, and nothing has said so to the worker, which has
                    // the entries of an earlier listing: they are not in the archive.
                    if archive.entries_of.is_some_and(|earlier| earlier != job) {
                        archive.entries_of = None;
                        let basis = self.listing_basis(id);
                        effects.extend(basis.map(|basis| Effect::Derive(DerivationRequest::Ingest { basis, listing: job, batch: Vec::new() })));
                    }
                }
            }
            JobEnd::Reported(JobOutcome::Cancelled { debris, .. }) if !debris.is_empty() => {
                self.diagnostics.write(StoreDiagnostic::CancelledJobLeftFiles { job, left: debris.clone() });
            }
            JobEnd::Reported(_) | JobEnd::NotStarted { .. } | JobEnd::WorkerDied { .. } | JobEnd::Killed { .. } => {}
        }
        Ok((attendance, ending))
    }
}

type Jobs = std::collections::BTreeMap<JobId, JobRecord>;
type Documents = std::collections::BTreeMap<DocumentId, Box<DocumentState>>;

fn running<'a>(jobs: &'a mut Jobs, input: &'static str, job: JobId) -> Result<&'a mut JobRecord, StoreDiagnostic> {
    let record = jobs.get_mut(&job).ok_or(StoreDiagnostic::UnknownJob { input, job })?;
    if record.view.ending.is_some() { Err(StoreDiagnostic::JobAlreadyEnded { input, job }) } else { Ok(record) }
}

/// The document whose contents this job reads, unless it has closed, or another job has been
/// started to read them since. What an overtaken listing still says is about an archive as it
/// was, and must not be taken for what is being read now.
fn being_read_by<'a>(documents: &'a mut Documents, record: &JobRecord, job: JobId) -> Option<(DocumentId, &'a mut DocumentState)> {
    let id = record.lists?;
    documents.get_mut(&id).filter(|document| document.archive.listing == Some(job)).map(|document| (id, &mut **document))
}

/// Does this state show that the job has done as it was told?
fn confirms(state: &JobState, control: JobControl) -> bool {
    match control {
        JobControl::Pause => matches!(state, JobState::Paused { .. }),
        // A job told to go on may be doing anything but standing still.
        JobControl::Resume => !matches!(state, JobState::Paused { .. }),
        JobControl::Cancel => matches!(state, JobState::Cancelling | JobState::CleaningUp),
    }
}
