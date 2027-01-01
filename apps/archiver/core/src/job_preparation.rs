//! A job, from what the app stated in `update` to what a host is given (0003 D1.3).
//!
//! What was stated is small, whatever the archive: a selection is some ranges of rows. What a
//! host needs may be a million entries. So the UI thread hands a [`JobPreparation`] on, and the
//! rest is done on another: one thread that prepares jobs in the order in which they were asked
//! for, and one of its own for each selection, which may take a while and holds up nobody else.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use diogenes_archive_model::{
    ArchiveDocumentBackendState, ArchiveOpenOptions, ArchiveVerb, BackendChoiceRequest, BackendExclusion, BackendRulePlatform, EntryRef, EntrySelection, choose_backend,
};
use diogenes_job_host::{JobHandle, JobHost};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome};
use diogenes_job_proto::{JobArchiveHold, JobKind, JobObserver, JobOnSupervisorLoss, JobPlanOverrides, JobSpec, JobStagingPlan, JobTuning};
use diogenes_store::job::{JobCommand, JobConflictPolicy, JobStartError, JobWirePath, JobWireOsString};
use diogenes_store::{DocumentLocation, JobRequest, JobWorkEntries, JobWorkKind, StoreJobObserver};

use crate::ArchiverBackendRules;

/// Everything a job's specification is made of, copied from the store in the turn in which the
/// job was asked for.
///
/// The store waits for the end of every job it has asked for. So one that is dropped without
/// having been started, because a thread could not be had or something panicked, says so.
#[derive(Debug)]
pub(crate) struct JobPreparation {
    pub request: JobRequest,
    /// What is known of the open document's archive, the seal of its listing above all: what the
    /// job is pinned to, however long its preparation takes. `None`: nobody has listed the archive to its end.
    pub known: Option<ArchiveDocumentBackendState>,
    /// What the job is held to (0068 section 2).
    pub held_to: JobArchiveHold,
    /// What a worker has died of with this document's archive (0007 D4.6).
    pub deadly: Vec<BackendExclusion>,
    pub platform: BackendRulePlatform,
    pub backends: Arc<ArchiverBackendRules>,
    pub jobs: Arc<dyn JobHost>,
    pub observer: Arc<StoreJobObserver>,
    pub line: Arc<PreparedJobLine>,
    /// The store has been told of the end, or the host will.
    pub is_handed_on: bool,
}

impl JobPreparation {
    /// Builds the specification and starts the job. `selected` is what the stated selection comes
    /// to, if it is one. **Not on the UI thread.**
    pub(crate) fn start(mut self, selected: Option<Vec<EntryRef>>) {
        if self.line.is_cancelled() {
            // Nothing was begun, so there is nothing for a host to stop and clean up.
            self.is_handed_on = true;
            let end = JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: Vec::new(), debris: Vec::new() };
            return self.observer.ended(&JobEnd::Reported(end), None);
        }
        // One observer for each job: it is what says whose events they are.
        let handle = self.jobs.start(self.specification(selected), self.observer.clone());
        self.is_handed_on = true;
        self.line.started(handle);
    }

    /// What the app stated, and what only this side knows.
    fn specification(&self, selected: Option<Vec<EntryRef>>) -> JobSpec {
        let JobRequest { id, work } = &self.request;
        let archive = wire_path(&work.archive);
        let (verb, kind, conflicts) = match &work.kind {
            JobWorkKind::List { reading } => {
                let options = ArchiveOpenOptions { reading: *reading, ..ArchiveOpenOptions::default() };
                // A listing writes nothing, so the policy means nothing to it.
                (ArchiveVerb::List, JobKind::List { archive, options }, JobConflictPolicy::Ask)
            }
            JobWorkKind::Extract { entries, destination, conflicts } => {
                let selection = self.entries_as_data(entries, selected);
                let verb = if selection == EntrySelection::All { ArchiveVerb::ExtractAll } else { ArchiveVerb::ReadEntries };
                let fingerprint = self.known.as_ref().map(|known| known.seal.archive.clone());
                (verb, JobKind::Extract { archive, fingerprint, held_to: self.held_to.clone(), selection, destination: destination.clone() }, *conflicts)
            }
        };

        // With a listing, this pins the job to it: to its backend, and to the options the archive was
        // opened with, so that what was opened anyway is extracted as it is shown (0007 D4.3;
        // 0024 item 2.4). Without one, the archive is opened as anybody would open it, and if it leads
        // to several contents the job ends by saying so (0024 item 2.6).
        let request = BackendChoiceRequest { platform: self.platform, verb, format: None };
        let exclusions = [&self.backends.exclusions[..], &self.deadly].concat();
        let backend = choose_backend(&request, &self.backends.rules, &exclusions, self.known.as_ref());

        JobSpec {
            id: *id,
            kind,
            backend,
            plan_overrides: JobPlanOverrides::default(),
            // The host names it after the job, in the destination, and writes the name down first.
            staging: JobStagingPlan { directories: Vec::new() },
            conflicts,
            prompts: work.prompts,
            // The host's to decide, and it tells the job what it decided.
            isolation: None,
            on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
            tuning: JobTuning::default(),
        }
    }

    /// "Everything" is said as that and not as a list, also where it was selected: a list of a
    /// million costs a hundred megabytes on its way, and only a whole archive can be given to a delegate.
    /// The listing's seal knows how many there are.
    ///
    /// Everything else is a list, however long, because each entry of one is checked before it is
    /// used. Of an `OrdinalRanges` only the ends are.
    fn entries_as_data(&self, stated: &JobWorkEntries, selected: Option<Vec<EntryRef>>) -> EntrySelection {
        match (stated, selected) {
            (JobWorkEntries::All, _) => EntrySelection::All,
            (JobWorkEntries::Selected(_), Some(entries)) if self.known.as_ref().is_some_and(|known| known.seal.entries == entries.len() as u64) => {
                EntrySelection::All
            }
            (JobWorkEntries::Selected(_), Some(entries)) => EntrySelection::Refs(entries),
            // To go on would be to extract something else than what was selected.
            (JobWorkEntries::Selected(selection), None) => panic!("{selection:?} was not turned into entries"),
        }
    }
}

impl Drop for JobPreparation {
    fn drop(&mut self) {
        if !self.is_handed_on {
            // The hook has reported the panic itself.
            let error = if std::thread::panicking() { "something went wrong in the app while it did so" } else { "the system started no thread for it" };
            self.observer.ended(&JobEnd::NotStarted { error: JobStartError::NotPrepared { error: error.to_owned() } }, None);
        }
    }
}

/// # Panics
///
/// For an archive inside another. The application starts no job on one before roadmap package M5.C.
fn wire_path(archive: &DocumentLocation) -> JobWirePath {
    match archive {
        DocumentLocation::File(path) => JobWirePath {
            os: JobWireOsString::from_os_str(path.as_os_str()),
            // What a sandboxed macOS app needs, and nothing gives us one yet.
            access_grant: None,
        },
        DocumentLocation::Nested { .. } => unimplemented!("a job on an archive inside another is roadmap package M5.C"),
    }
}

/// The way to tell a job something, from the moment it is asked for. What is said before it has been
/// started waits: a cancel that got lost would leave a job that nobody can see and everybody
/// believes to be stopping.
#[derive(Debug, Default)]
pub(crate) struct PreparedJobLine(Mutex<PreparedJobState>);

#[derive(Debug)]
enum PreparedJobState {
    /// With what it was told meanwhile, oldest first.
    Preparing(Vec<JobCommand>),
    Started(JobHandle),
}

impl Default for PreparedJobState {
    fn default() -> Self {
        Self::Preparing(Vec::new())
    }
}

impl PreparedJobLine {
    /// Returns at once: whoever else holds the lock only looks or adds.
    pub(crate) fn command(&self, command: JobCommand) {
        match &mut *self.state() {
            PreparedJobState::Preparing(waiting) => waiting.push(command),
            PreparedJobState::Started(job) => pass_on(job, command),
        }
    }

    fn is_cancelled(&self) -> bool {
        matches!(&*self.state(), PreparedJobState::Preparing(waiting) if waiting.contains(&JobCommand::Cancel))
    }

    fn started(&self, job: JobHandle) {
        let mut state = self.state();
        if let PreparedJobState::Preparing(waiting) = &mut *state {
            waiting.drain(..).for_each(|command| pass_on(&job, command));
        }
        *state = PreparedJobState::Started(job);
    }

    fn state(&self) -> MutexGuard<'_, PreparedJobState> {
        // Nothing that is done with it leaves it half changed.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn pass_on(job: &JobHandle, command: JobCommand) {
    match command {
        JobCommand::Pause => job.pause(),
        JobCommand::Resume => job.resume(),
        JobCommand::Cancel => job.cancel(),
        JobCommand::Answer { prompt, answer } => job.answer(prompt, answer),
    }
}

/// The thread that prepares every job whose entries need not be looked up. One, because a gesture
/// can start hundreds, and begun with the first of them.
#[derive(Debug, Default)]
pub(crate) struct JobPreparationThread(Option<Sender<JobPreparation>>);

impl JobPreparationThread {
    /// If there can be no thread, the job is dropped, and says so.
    pub(crate) fn submit(&mut self, job: JobPreparation) {
        if self.0.is_none() {
            self.0 = start_preparing();
        }
        if let Some(thread) = &self.0 {
            // An error cannot be: the thread ends when this sender goes, and survives a panic.
            let _ = thread.send(job);
        }
    }
}

fn start_preparing() -> Option<Sender<JobPreparation>> {
    let (jobs, to_prepare) = channel::<JobPreparation>();
    let prepare = move || {
        for job in to_prepare {
            // The hook has reported the panic, and the job, dropped by it, has told the store.
            let _ = catch_unwind(AssertUnwindSafe(|| job.start(None)));
        }
    };
    std::thread::Builder::new().name("archiver-prepare-jobs".to_owned()).spawn(prepare).ok().map(|_| jobs)
}
