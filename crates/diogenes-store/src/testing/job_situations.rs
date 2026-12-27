//! Every situation that a job which has not ended can be in, as far as its line goes by it, for whoever shows jobs: to compare what is
//! told of each, over all of them (0054 section 9).

use std::time::Duration;

use diogenes_job_proto::JobEvent;
use diogenes_ui_model::Platform;

use crate::job::{
    JobAmount, JobConflictPolicy, JobControl, JobFailure, JobId, JobItemLabel, JobPauseOrigin, JobProgressSnapshot, JobPrompt, JobPromptId, JobPromptQuestion, JobPromptRoute, JobQueueReason, JobState, JobSyscall,
    JobSyscallSite, JobTotal, JobWireOsString, JobWirePath,
};
use super::{OPERATION_EXTRACT, OPERATION_RENAME, PARAM_NAME, RecordingApplication, SYNTHETIC_APP};
use crate::{
    AppState, ChangeSet, DocumentLocation, Intent, JobWork, JobWorkEntries, JobWorkKind, Message, OperationSubject, ParamValue, RequestOrigin, StoreInput, StoreInstanceNonce, StoreState, update,
};

/// One of them. Some cannot come about with the engine that there is, and nothing here says which.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobSituation {
    /// What the job has said last that it does.
    pub state: JobState,
    /// What it has said last of how far it is.
    pub progress: Option<JobProgressSnapshot>,
    /// Whether it has asked something that is not answered.
    pub asks: bool,
    /// What somebody has asked of it since.
    pub control: Option<JobControl>,
}

impl JobSituation {
    /// Every state, with every kind of progress, with a question or none, and with each thing that somebody can ask of it or nothing.
    pub fn every() -> Vec<Self> {
        const PROMPT: JobPromptId = JobPromptId(1);
        let site = JobSyscallSite { call: JobSyscall::Write, path: JobWirePath { os: JobWireOsString::Unix(b"/mnt/nas/a".to_vec()), access_grant: None } };
        let states = [
            JobState::Queued { reason: JobQueueReason::JobsAtOnce { limit: 4 } },
            JobState::Queued { reason: JobQueueReason::JobsOnDestinationDevice { limit: 1 } },
            JobState::Queued { reason: JobQueueReason::JobsUnfinished { limit: 8 } },
            JobState::Planning,
            JobState::Running,
            JobState::Paused { by: JobPauseOrigin::Command },
            JobState::AwaitingDecision { prompts: vec![PROMPT] },
            JobState::Stalled { site, stalled_for: Duration::from_secs(5) },
            JobState::Cancelling,
            JobState::Committing,
            JobState::CleaningUp,
        ];
        let none = JobAmount { done: 0, total: JobTotal::Known(0) };
        let of = |bytes: JobAmount, folders: JobAmount| JobProgressSnapshot { bytes, entries: bytes, current_entry: None, bytes_per_second: None, folders, removed: 0 };
        let progresses = [
            None,
            // Of empty files alone.
            Some(of(none, none)),
            Some(of(JobAmount { done: 1000, total: JobTotal::Known(2000) }, none)),
            Some(of(JobAmount { done: 1000, total: JobTotal::AtLeast(2000) }, none)),
            Some(of(JobAmount { done: 1000, total: JobTotal::Unknown }, none)),
            Some(of(JobAmount { done: 0, total: JobTotal::Known(2000) }, JobAmount { done: 12, total: JobTotal::Known(38) })),
            Some(of(none, JobAmount { done: 12, total: JobTotal::Unknown })),
        ];
        let mut every = Vec::new();
        for state in states {
            for progress in &progresses {
                for asks in [false, true] {
                    for control in [None, Some(JobControl::Pause), Some(JobControl::Resume), Some(JobControl::Cancel)] {
                        // The store has no question open of a job that is to stop, and asks nothing more of one that says it does.
                        let is_stopping = state == JobState::Cancelling;
                        if (asks && (control == Some(JobControl::Cancel) || is_stopping)) || (is_stopping && control.is_some()) {
                            continue;
                        }
                        every.push(Self { state: state.clone(), progress: progress.clone(), asks, control });
                    }
                }
            }
        }
        every
    }

    /// A store in which one job is in it: started for a person, and told everything through [`update`](crate::update).
    pub fn brought_about(&self) -> (AppState<RecordingApplication>, JobId) {
        let destination = JobWirePath { os: JobWireOsString::Unix(b"/out".to_vec()), access_grant: None };
        let kind = JobWorkKind::Extract { entries: JobWorkEntries::All, destination, conflicts: JobConflictPolicy::Ask };
        let work = JobWork { operation: OPERATION_EXTRACT, document: None, archive: DocumentLocation::File("/a.zip".into()), kind, prompts: JobPromptRoute::Interactive };
        // This operation is done in `perform`, which starts the job that the application has been given.
        let application = RecordingApplication { jobs_on_perform: [work].into(), ..RecordingApplication::default() };
        let mut state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application };
        let mut changed = ChangeSet::new(&SYNTHETIC_APP);
        let arguments = vec![(PARAM_NAME, ParamValue::Text("b".to_owned()))];
        let asked = Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Application, arguments, origin: RequestOrigin::FileManager };
        update(&mut state, StoreInput::Intent(asked), &mut changed);
        let (job, _) = state.store.view().jobs().next().expect("the application starts a job");
        for input in self.inputs(job) {
            update(&mut state, input, &mut changed);
        }
        (state, job)
    }

    /// What brings a job into it that has just been started.
    pub fn inputs(&self, job: JobId) -> Vec<StoreInput> {
        let failed = JobFailure { what: "This entry is damaged.".to_owned(), to: None, remedy: None, way_past: None };
        let question = JobPromptQuestion::EntryFailed { entry: JobItemLabel("a".to_owned()), error: failed };
        let asks = JobEvent::PromptRaised(JobPrompt { id: JobPromptId(1), question });
        let says = |event| StoreInput::Message(Message::JobEvent { job, event });
        let mut inputs = vec![says(JobEvent::StateChanged(self.state.clone()))];
        inputs.extend(self.progress.clone().map(JobEvent::Progress).map(says));
        inputs.extend(self.control.map(|control| StoreInput::Intent(Intent::JobControlRequested { job, control })));
        inputs.extend(self.asks.then_some(asks).map(says));
        inputs
    }
}
