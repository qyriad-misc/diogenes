//! What the store does with what a job says, and with what is said to it.
//!
//! Here: the job's start, state, progress, controls and end. Beside it: when a listing is
//! complete, which is before its job ends (`listed`), what a job asks (`questions`), and listing
//! again after a worker has died (`relisting`), what an ended job tells (`accounts`), when it is put away (`put_away`) and
//! when it is forgotten (`forgetting`), and the end of the app, which may have to wait for
//! jobs (`quitting`).
//!
//! Every input is about one job, and nothing here goes through the others (0026 item 1).

mod accounts;
mod forgetting;
mod listed;
mod put_away;
mod questions;
mod quitting;
mod relisting;

pub(crate) use accounts::JobAccountsKept;
pub(crate) use forgetting::EndedJobs;
pub(crate) use quitting::{QuitProgress, WHILE_QUITTING, refused_while_quitting};

use std::collections::BTreeMap;

use diogenes_archive_model::{ArchiveReadingChoice, BackendCandidate};
use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_job_proto::{ArchiveJobEnding, JobEvent};
use diogenes_ui_model::{OperationJobServes, OperationRuns};

use accounts::JobAccountNumber;

use crate::collection::free_records;
use crate::document::DocumentState;
use crate::job::{JobCommand, JobControl, JobId, JobProgressSnapshot, JobPromptId, JobPromptRoute, JobState};
use crate::{
    DerivationRequest, DocumentId, Effect, JobRequest, JobWork, JobWorkKind, PromptId, RequestAttendance, StoreDiagnostic, StoreJobEnding,
    StoreJobState, StoreState,
};

/// A job, and what is nobody's business but the store's.
#[derive(Debug)]
pub(crate) struct JobRecord {
    pub view: StoreJobState,
    /// Whatever is started when it ends inherits this, and so does a listing that takes its place.
    pub begun: JobBegun,
    /// What it reads, if it is a listing.
    lists: Option<JobListing>,
    /// It is a listing that has sent everything, and so has ended for everybody who looks at it
    /// ([`StoreJobState::ending`]), while its worker compares what the archive says twice.
    compares: bool,
    /// The listing that says which entries it is about, if there was a complete one when it
    /// began. Not for a listing.
    entries_from: Option<JobId>,
    pub(crate) serves: OperationJobServes,
    prompts: JobPromptRoute,
    /// Somebody has cancelled it, or it has said that it is stopping. For good, whatever it says after
    /// that: `CleaningUp` alone does not tell, since a job that ran to its end cleans up as well.
    is_stopping: bool,
    /// Its questions that are open, set aside or not, by its own number for each.
    pub asks: BTreeMap<JobPromptId, PromptId>,
    /// The names that go with its end, if there are any and they have not had to go.
    account: Option<JobAccountNumber>,
}

/// How a job came to be started: what decides whom its questions and its refusals reach.
#[derive(Debug, Clone, Copy)]
pub(crate) struct JobBegun {
    /// Of the scope that started it (0013 C9.3).
    pub attendance: RequestAttendance,
    /// In whose window a person did what began it, if it was in one.
    pub made_in: Option<DocumentId>,
    /// A person did something, and it comes of that (0030 item 3).
    pub follows_from_a_gesture: bool,
    /// By a request whose caller waits for its end, or has. One who waits for a job that somebody
    /// else began is none: they never said that they would tell that person anything.
    pub for_a_caller: bool,
}

/// The entries of which document, and how: to be able to do it again.
#[derive(Debug, Clone, Copy)]
struct JobListing {
    document: DocumentId,
    reading: ArchiveReadingChoice,
}

/// What an end comes to, for those who are told of it.
#[derive(Debug)]
pub(crate) struct JobHasEnded {
    /// Of whoever caused the job.
    pub attendance: RequestAttendance,
    pub ending: StoreJobEnding,
    /// It was a listing nobody had told to stop, and its worker died of this.
    pub listing_died_of: Option<BackendCandidate>,
}

impl JobRecord {
    /// The document whose entries it reads, if it is a listing.
    pub(crate) fn lists_for(&self) -> Option<DocumentId> {
        self.lists.map(|lists| lists.document)
    }

    /// Whether a host still has it.
    pub(crate) fn is_at_work(&self) -> bool {
        self.view.ending.is_none() || self.compares
    }
}

impl StoreState {
    /// The one place where a job begins.
    pub(crate) fn start_job(&mut self, mut work: JobWork, begun: JobBegun, effects: &mut Vec<Effect>) -> JobId {
        let job = self.next_job_id();

        if begun.attendance == RequestAttendance::Unattended && work.prompts == JobPromptRoute::Interactive {
            work.prompts = JobPromptRoute::Unattended;
            self.diagnostics.write(StoreDiagnostic::PromptRouteCorrected { job, operation: work.operation });
        }
        let declared = self.definition.operations.iter().find(|declared| declared.id == work.operation);
        let serves = match declared.map(|declared| declared.runs) {
            // Without a document there is none whose closing could stop it.
            Some(OperationRuns::AsJob { serves, .. }) if work.document.is_some() => serves,
            Some(OperationRuns::AsJob { .. }) => OperationJobServes::ThePerson,
            // The mistake that loses nothing (0027 item 1.3).
            Some(OperationRuns::InUpdate) | None => {
                self.diagnostics.write(StoreDiagnostic::JobWithoutActivity { job, operation: work.operation });
                OperationJobServes::ThePerson
            }
        };

        if let Some(overtaken) = self.record_job(job, &work, begun, serves) {
            // Nobody wants to know any more what the last listing still compares.
            if self.jobs.get(&overtaken).is_some_and(|overtaken| overtaken.compares) {
                effects.extend(self.control_job(overtaken, JobControl::Cancel));
            }
            self.may_be_forgotten(overtaken);
        }
        let document = work.document;
        effects.push(Effect::StartJob(JobRequest { id: job, work }));

        let is_wanted = match (serves, document.and_then(|document| self.documents.get_mut(&document))) {
            (OperationJobServes::ThePerson, _) => {
                self.jobs_for_the_person.insert(job);
                self.add_to_unfinished_jobs(job);
                true
            }
            (OperationJobServes::TheDocument, Some(document)) => document.jobs.insert(job),
            (OperationJobServes::TheDocument, None) => false,
        };
        if let Some(document) = document.filter(|_| !is_wanted) {
            self.diagnostics.write(StoreDiagnostic::JobForClosedDocument { job, document });
        }
        if !is_wanted || self.is_ending() {
            // It is started all the same, so that whoever waits for its end hears of one.
            effects.extend(self.control_job(job, JobControl::Cancel));
        }
        job
    }

    /// The listing whose place it takes, if there was one.
    fn record_job(&mut self, job: JobId, work: &JobWork, begun: JobBegun, serves: OperationJobServes) -> Option<JobId> {
        let (lists, destination) = match &work.kind {
            JobWorkKind::List { reading } => (work.document.map(|document| JobListing { document, reading: *reading }), None),
            JobWorkKind::Extract { destination, .. } => (None, Some(destination.clone())),
        };
        // Until the archive is listed to its end again, nothing says what its
        // entries' numbers mean.
        let mut overtaken = None;
        if let Some(document) = lists.and_then(|lists| self.documents.get_mut(&lists.document)) {
            let archive = &mut document.archive;
            archive.deadly.clear();
            archive.seal = None;
            archive.rows_have_failed = false;
            overtaken = archive.listing.replace(job);
            // What was observed is about entries. Where none are shown, it is about nothing.
            if archive.entries_of.is_none() {
                archive.facts = None;
                archive.own_headers = None;
                archive.is_told_otherwise = false;
            }
        }
        let its_document = work.document.filter(|_| lists.is_none()).and_then(|document| self.documents.get(&document));
        let entries_from = its_document.and_then(|document| document.archive.listing.filter(|_| document.archive.seal.is_some()));
        let view = StoreJobState {
            operation: work.operation,
            document: work.document,
            archive: work.archive.clone(),
            destination,
            state: JobState::Planning,
            progress: None,
            control_pending: None,
            ending: None,
            put_away: false,
        };
        self.jobs.insert(job, JobRecord { view, begun, lists, compares: false, entries_from, serves, prompts: work.prompts, is_stopping: false, asks: BTreeMap::new(), account: None });
        overtaken
    }

    /// The three rules of 0012 C8. Nothing for a job that has ended or was never
    /// there: the click was in flight. One that has ended for everybody and still compares can
    /// be cancelled and nothing else. A cancel absorbs whatever comes after it, while it is
    /// pending and when the job has said that it is stopping; what is pending already is not asked for twice.
    ///
    /// What a cancelled job has asked goes at once: no answer makes a difference any more.
    pub(crate) fn control_job(&mut self, job: JobId, control: JobControl) -> Option<Effect> {
        let record = self.jobs.get_mut(&job)?;
        if record.compares && control == JobControl::Cancel && !record.is_stopping {
            record.is_stopping = true;
            return Some(Effect::CommandJob { job, command: control.into() });
        }
        if record.view.ending.is_some() || record.view.control_pending == Some(control) {
            return None;
        }
        let was_stopping = record.is_stopping;
        if !was_stopping {
            record.view.control_pending = Some(control);
        }
        if control == JobControl::Cancel {
            record.is_stopping = true;
            self.withdraw_questions_of(job);
        }
        if was_stopping {
            return None;
        }
        Some(Effect::CommandJob { job, command: control.into() })
    }

    pub(crate) fn command_job(&mut self, job: JobId, command: JobCommand) -> Option<Effect> {
        match command {
            JobCommand::Pause => self.control_job(job, JobControl::Pause),
            JobCommand::Resume => self.control_job(job, JobControl::Resume),
            JobCommand::Cancel => self.control_job(job, JobControl::Cancel),
            JobCommand::Answer { prompt, answer } => {
                self.jobs.get(&job).filter(|record| record.view.ending.is_none())?;
                self.withdraw_job_question(job, prompt);
                Some(Effect::CommandJob { job, command: JobCommand::Answer { prompt, answer } })
            }
        }
    }

    pub(crate) fn job_event(&mut self, job: JobId, event: JobEvent) -> Result<Option<Effect>, StoreDiagnostic> {
        let started = self.jobs_started();
        let record = running(&mut self.jobs, started, "Message::JobEvent", job)?;
        if record.compares {
            return self.event_after_listed(job, event);
        }
        match event {
            JobEvent::StateChanged(state) => {
                if record.view.control_pending.is_some_and(|control| confirms(&state, control)) {
                    record.view.control_pending = None;
                }
                record.is_stopping |= state == JobState::Cancelling;
                record.view.state = state;
            }
            JobEvent::Progress(progress) => record.view.progress = Some(progress),
            JobEvent::Planned { plan: _, resolution, makes: _ } => {
                if record.lists.is_some() {
                    if let Some((_, document)) = being_read_by(&mut self.documents, record, job) {
                        document.archive.is_opened(resolution);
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
            JobEvent::Listed(listing) if record.lists.is_some() => return Ok(self.is_listed(job, listing)),
            JobEvent::Listed(_) => return Err(StoreDiagnostic::EventOfAnotherKindOfJob { job, event: "Listed" }),
            // Its document has closed, and this and the cancel have crossed.
            JobEvent::OwnHeaders { .. } if record.lists.is_some() => {}
            JobEvent::OwnHeaders { .. } => return Err(StoreDiagnostic::EventOfAnotherKindOfJob { job, event: "OwnHeaders" }),
            JobEvent::Diagnostic(diagnostic) => self.diagnostics.write(StoreDiagnostic::Job { job, diagnostic: Box::new(diagnostic) }),
            // Where a job runs is no view's business. When that is not where it
            // should, the host sends a diagnostic as well.
            JobEvent::Hosted { .. } => {}
            // The host reports the end itself, and may know better: `JobEnded`.
            JobEvent::Finished(_) => {}
            JobEvent::PromptRaised(prompt) => return Ok(self.job_asks(job, prompt)),
            JobEvent::PromptWithdrawn(prompt) => self.withdraw_job_question(job, prompt),
            // No job that is started here probes. What does, and where this goes, is roadmap package M6.C.
            JobEvent::BackendProbed(_) => return Err(StoreDiagnostic::EventOfAnotherKindOfJob { job, event: "BackendProbed" }),
        }
        Ok(None)
    }

    pub(crate) fn job_progressed(&mut self, job: JobId, progress: JobProgressSnapshot) -> Result<(), StoreDiagnostic> {
        let started = self.jobs_started();
        running(&mut self.jobs, started, "Message::JobProgressed", job)?.view.progress = Some(progress);
        Ok(())
    }

    /// Records the end.
    pub(crate) fn job_ended(&mut self, job: JobId, end: &JobEnd, archive: Option<&ArchiveJobEnding>, effects: &mut Vec<Effect>) -> Result<JobHasEnded, StoreDiagnostic> {
        let started = self.jobs_started();
        let record = running(&mut self.jobs, started, "Message::JobEnded", job)?;
        if record.compares {
            return Ok(self.comparison_ended(job, end, archive));
        }
        let ending = match (end, end.failure()) {
            (_, Some(failure)) => StoreJobEnding::Failed(failure),
            (JobEnd::Reported(JobOutcome::Completed { committed, account, .. }), None) => self.completed(job, committed.entries_left_out(), account),
            // `failure` is `None` for these two outcomes only.
            (_, None) => StoreJobEnding::Cancelled { in_place: end.in_place().unwrap_or_default(), left_behind: end.left_behind() },
        };
        let record = running(&mut self.jobs, started, "Message::JobEnded", job)?;
        let listing_died_of = match archive {
            Some(ArchiveJobEnding::WorkerDied { candidate, .. }) if record.lists.is_some() && !record.is_stopping => candidate.clone(),
            _ => None,
        };
        record.view.control_pending = None;
        record.view.ending = Some(ending.clone());
        let attendance = record.begun.attendance;
        let serves_document = record.view.document.filter(|_| record.serves == OperationJobServes::TheDocument);

        self.hear_of_own_headers(job, end, archive);
        match end {
            // A listing that has not said `Listed` before has no seal.
            JobEnd::Reported(JobOutcome::Completed { .. }) => effects.extend(self.show_that_nothing_was_found(job)),
            JobEnd::Reported(JobOutcome::Cancelled { committed, debris, .. }) => {
                if !committed.in_place.is_nothing() {
                    self.diagnostics.write(StoreDiagnostic::CancelledJobLeftInPlace { job, in_place: committed.in_place });
                }
                if !debris.is_empty() {
                    self.diagnostics.write(StoreDiagnostic::CancelledJobLeftFiles { job, left: debris.clone() });
                }
            }
            JobEnd::Reported(JobOutcome::Failed { .. }) | JobEnd::NotStarted { .. } | JobEnd::WorkerDied { .. } | JobEnd::Killed { .. } => {}
        }

        match serves_document {
            Some(document) => drop(self.documents.get_mut(&document).map(|document| document.jobs.remove(&job))),
            None => {
                self.jobs_for_the_person.remove(&job);
                self.remove_from_unfinished_jobs(job);
            }
        }
        // A worker that died has withdrawn nothing.
        self.withdraw_questions_of(job);
        self.may_be_forgotten(job);
        Ok(JobHasEnded { attendance, ending, listing_died_of })
    }
}

/// The ids that this store has given out.
#[derive(Debug, Clone, Copy)]
pub(crate) struct JobsStarted {
    pub first: JobId,
    /// None has been given out yet if this is less than `first`.
    pub last: JobId,
}

impl JobsStarted {
    fn include(self, job: JobId) -> bool {
        (self.first..=self.last).contains(&job)
    }
}

fn running<'a>(jobs: &'a mut BTreeMap<JobId, JobRecord>, started: JobsStarted, input: &'static str, job: JobId) -> Result<&'a mut JobRecord, StoreDiagnostic> {
    let Some(record) = jobs.get_mut(&job) else {
        // One that was forgotten had ended.
        return Err(if started.include(job) { StoreDiagnostic::JobAlreadyEnded { input, job } } else { StoreDiagnostic::UnknownJob { input, job } });
    };
    if !record.is_at_work() { Err(StoreDiagnostic::JobAlreadyEnded { input, job }) } else { Ok(record) }
}

/// The document whose contents this job reads, unless it has closed, or another job has been
/// started to read them since. What an overtaken listing still says is about an archive as it
/// was, and must not be taken for what is being read now.
fn being_read_by<'a>(documents: &'a mut BTreeMap<DocumentId, Box<DocumentState>>, record: &JobRecord, job: JobId) -> Option<(DocumentId, &'a mut DocumentState)> {
    let id = record.lists_for()?;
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
