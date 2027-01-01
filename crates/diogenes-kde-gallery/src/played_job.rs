//! The gallery plays the job host itself (0012 C5.5): a score of what a job says, one beat after the other, and
//! what it does when it is told something.
//!
//! **Every type here is of `diogenes-job-model`**, but for the stream a job speaks in and whoever hears it: `JobEvent`
//! and `JobObserver`, of `diogenes-job-proto`. `cargo xtask layout --check` fails on a third name of that crate (0052).
//! So a job is shown, and ends in every way there is, without a word about archives.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diogenes_job_model::{
    JobAccount, JobAccountCause, JobAccountFate, JobAccountItem, JobAccountPart, JobAmount, JobCommand, JobCommitReport, JobDoubt, JobEnd,
    JobFailure, JobFileFacts, JobFileKind, JobId, JobInPlace, JobItemLabel, JobOutcome, JobPauseOrigin, JobProgressSnapshot, JobPrompt, JobPromptAnswer, JobPromptId,
    JobPromptQuestion, JobQueueReason, JobState, JobSyscall, JobSyscallSite, JobTimestamp, JobTotal, JobWireOsString, JobWirePath,
    JobWorkerExit,
};
use diogenes_job_proto::{JobEvent, JobObserver};
use diogenes_ui_model::ChoiceId;

use crate::definition::{GOES_AS_CHOSEN, GOES_NOWHERE, GOES_UNDER, GOES_WITH_LOSSES};

/// One thing that a job says.
#[derive(Debug, Clone)]
pub enum JobBeat {
    Is(JobState),
    Has(JobProgressSnapshot),
    /// Nothing goes on until this has its answer.
    Asks(JobPromptQuestion),
    /// The last.
    Ends(JobEnd),
}

/// A job that does nothing, and says so as one does that works.
#[derive(Debug)]
pub struct PlayedJob {
    observer: Box<dyn JobObserver>,
    to_come: VecDeque<JobBeat>,
    /// What it did before it was paused or asked something.
    state: JobState,
    asks: Option<JobPromptId>,
    asked: u64,
    /// Pictures that it has lent, as it said last. They stay where they are if it is cancelled.
    done: u64,
    is_paused: bool,
    has_ended: bool,
    /// Everything it was told, in that order.
    pub heard: Vec<JobCommand>,
}

impl PlayedJob {
    pub fn new(observer: Box<dyn JobObserver>, score: Vec<JobBeat>) -> Self {
        Self { observer, to_come: score.into(), state: JobState::Planning, asks: None, asked: 0, done: 0, is_paused: false, has_ended: false, heard: Vec::new() }
    }

    /// Another score than the app has asked for.
    #[allow(dead_code, reason = "for a test, to which no dialog gives a folder")]
    pub fn begin_with(&mut self, score: Vec<JobBeat>) {
        self.to_come = score.into();
    }

    pub const fn has_ended(&self) -> bool {
        self.has_ended
    }

    /// The next beat. `false`: it stands still, or is over.
    pub fn play(&mut self) -> bool {
        if self.is_paused || self.asks.is_some() || self.has_ended {
            return false;
        }
        match self.to_come.pop_front() {
            Some(JobBeat::Is(state)) => {
                self.say(state.clone());
                self.state = state;
            }
            Some(JobBeat::Has(progress)) => {
                self.done = progress.entries.done;
                self.observer.progress(&progress);
            }
            Some(JobBeat::Asks(question)) => {
                self.asked += 1;
                let id = JobPromptId(self.asked);
                self.asks = Some(id);
                self.observer.event(&JobEvent::PromptRaised(JobPrompt { id, question }));
                self.say(JobState::AwaitingDecision { prompts: vec![id] });
            }
            Some(JobBeat::Ends(end)) => {
                self.has_ended = true;
                // There is no archive to say anything about.
                self.observer.ended(&end, None);
            }
            None => return false,
        }
        true
    }

    /// Does as it is told, and says that it does. Nothing, once it has ended: the click was on its way.
    pub fn hear(&mut self, command: JobCommand) {
        if self.has_ended {
            return;
        }
        self.heard.push(command.clone());
        match command {
            JobCommand::Pause => {
                self.is_paused = true;
                self.say(JobState::Paused { by: JobPauseOrigin::Command });
            }
            JobCommand::Resume => {
                self.is_paused = false;
                self.say(self.asks.map_or_else(|| self.state.clone(), |id| JobState::AwaitingDecision { prompts: vec![id] }));
            }
            JobCommand::Cancel => {
                (self.is_paused, self.asks) = (false, None);
                self.say(JobState::Cancelling);
                self.to_come = [JobBeat::Is(JobState::CleaningUp), JobBeat::Ends(cancelled(JobInPlace { things: self.done, may_be_more: false }))].into();
            }
            JobCommand::Answer { prompt, answer } => {
                if self.asks != Some(prompt) {
                    return;
                }
                self.asks = None;
                // Who gives no password is not told that it was wrong.
                if answer == JobPromptAnswer::Dismissed {
                    self.to_come.pop_front_if(|next| matches!(next, JobBeat::Asks(JobPromptQuestion::Password { attempt: 2.., .. })));
                }
                if !self.is_paused {
                    self.say(self.state.clone());
                }
            }
        }
    }

    fn say(&self, state: JobState) {
        self.observer.event(&JobEvent::StateChanged(state));
    }
}

/// How each job is to go. The app knows it when it starts one, and the store has no word for it.
#[derive(Debug, Clone, Default)]
pub struct HowJobsGo(Arc<Mutex<BTreeMap<JobId, ChoiceId>>>);

impl HowJobsGo {
    pub fn say(&self, job: JobId, goes: ChoiceId) {
        self.locked().insert(job, goes);
    }

    /// The score of this job.
    pub fn score_of(&self, job: JobId) -> Vec<JobBeat> {
        match self.locked().remove(&job) {
            Some(GOES_AS_CHOSEN) => through_little(completed(as_chosen())),
            Some(GOES_WITH_LOSSES) => through_little(completed(with_losses())),
            Some(GOES_NOWHERE) => through_little(failed()),
            Some(GOES_UNDER) => through_little(worker_died()),
            _ => through_everything(),
        }
    }

    fn locked(&self) -> MutexGuard<'_, BTreeMap<JobId, ChoiceId>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

const PICTURES: u64 = 24;
const BYTES: u64 = 24 * 1_500_000;

/// Every state but the two that somebody has to ask for, `Paused` and `Cancelling`, and every question.
pub fn through_everything() -> Vec<JobBeat> {
    use JobBeat::{Asks, Ends, Has, Is};
    vec![
        Is(JobState::Queued { reason: JobQueueReason::JobsAtOnce { limit: 4 } }),
        Is(JobState::Queued { reason: JobQueueReason::JobsOnDestinationDevice { limit: 1 } }),
        Is(JobState::Queued { reason: JobQueueReason::JobsUnfinished { limit: 8 } }),
        Is(JobState::Planning),
        Asks(JobPromptQuestion::GoAhead { doubt: JobDoubt::NotEnoughRoom { files: PICTURES, folders: 3, bytes: Some(BYTES), free_files: None, free_bytes: Some(BYTES / 2) } }),
        Is(JobState::Running),
        Has(JobProgressSnapshot { folders: JobAmount { done: 1, total: JobTotal::Known(3) }, ..progress(0, None) }),
        Has(progress(6, Some("Winkles/periwinkle 2.jpg"))),
        Asks(name_taken()),
        Has(progress(9, Some("Winkles/periwinkle 10.jpg"))),
        Asks(JobPromptQuestion::Password { for_entry: Some(label("Cowries/map cowrie.jpg")), attempt: 1 }),
        Asks(JobPromptQuestion::Password { for_entry: Some(label("Cowries/map cowrie.jpg")), attempt: 2 }),
        Has(progress(12, Some("Cowries/map cowrie.jpg"))),
        Asks(JobPromptQuestion::EntryFailed { entry: label("Whelks/dog whelk.jpg"), error: failure("The photograph is blurred.", Some("Take another one.")) }),
        Is(JobState::Stalled { site: JobSyscallSite { call: JobSyscall::Write, path: path("/mnt/beach/dog whelk.jpg") }, stalled_for: Duration::from_secs(40) }),
        Is(JobState::Running),
        Has(progress(PICTURES, None)),
        Is(JobState::Committing),
        Is(JobState::CleaningUp),
        Ends(completed(JobAccount::default())),
    ]
}

fn through_little(end: JobEnd) -> Vec<JobBeat> {
    vec![JobBeat::Is(JobState::Running), JobBeat::Has(progress(PICTURES / 2, Some("Whelks/red whelk.jpg"))), JobBeat::Ends(end)]
}

/// So many pictures, and one that is at work now.
fn progress(done: u64, current: Option<&str>) -> JobProgressSnapshot {
    JobProgressSnapshot {
        bytes: JobAmount { done: done * (BYTES / PICTURES), total: JobTotal::Known(BYTES) },
        entries: JobAmount { done, total: JobTotal::Known(PICTURES) },
        current_entry: current.map(label),
        bytes_per_second: (done > 0).then_some(1_500_000),
        folders: JobAmount { done: 3, total: JobTotal::Known(3) },
        removed: 0,
    }
}

fn name_taken() -> JobPromptQuestion {
    let facts = |file, size, seconds| JobFileFacts { label: label("periwinkle 2.jpg"), kind: JobFileKind::File, path: file, size: Some(size), modified: Some(JobTimestamp { seconds, nanos: 0 }) };
    JobPromptQuestion::Conflict { existing: facts(Some(path("/shore/periwinkle 2.jpg")), 1_400_000, 1_700_000_000), incoming: facts(None, 1_500_000, 1_750_000_000), refused: None }
}

/// What was there already stays, and somebody wanted that.
pub fn as_chosen() -> JobAccount {
    JobAccount::of(vec![JobAccountPart { cause: JobAccountCause::KeptExistingAsChosen, count: 3, named: Vec::new() }])
}

/// Something of each class there is.
pub fn with_losses() -> JobAccount {
    let named = |item: &str, fate| JobAccountItem { item: label(item), fate };
    let now_at = |file: &str| JobAccountFate::NowAt(JobWireOsString::Unix(file.as_bytes().to_vec()));
    let not_there = |what| JobAccountFate::NotThere(failure(what, Some("Look for another one on the beach.")));
    JobAccount::of(vec![
        JobAccountPart {
            cause: JobAccountCause::Damaged,
            count: 3,
            named: vec![named("Cowries/map cowrie.jpg", not_there("The shell is broken.")), named("Whelks/<b>dog</b> whelk.jpg", not_there("A hermit crab lives in it."))],
        },
        JobAccountPart { cause: JobAccountCause::IncompleteFileLeft, count: 1, named: vec![named("Whelks/red whelk.jpg", now_at("Whelks/red whelk.jpg.part"))] },
        JobAccountPart { cause: JobAccountCause::RenamedByRule, count: 1, named: vec![named("Winkles/aux.jpg", now_at("Winkles/_aux.jpg"))] },
        JobAccountPart { cause: JobAccountCause::KeptExistingAsChosen, count: 2, named: Vec::new() },
    ])
}

pub fn completed(account: JobAccount) -> JobEnd {
    let committed = JobCommitReport { entries_left_out: account.counts().entries_left_out(), ..JobCommitReport::default() };
    JobEnd::Reported(JobOutcome::Completed { committed, account })
}

/// As somebody asked, when so much of it was done. Nothing of that is taken back.
pub fn cancelled(in_place: JobInPlace) -> JobEnd {
    let committed = JobCommitReport { in_place, ..JobCommitReport::default() };
    JobEnd::Reported(JobOutcome::Cancelled { committed, abandoned: Vec::new(), debris: Vec::new() })
}

pub fn failed() -> JobEnd {
    let failure = failure("Nobody wants to borrow a shell.", Some("Ask somebody who collects them."));
    JobEnd::Reported(JobOutcome::Failed { failure, committed: JobCommitReport::default(), abandoned: Vec::new(), debris: Vec::new() })
}

/// The app says what its worker was doing: nobody else knows.
pub fn worker_died() -> JobEnd {
    let failure = failure("The borrower was carried off by the tide, with the photographs.", Some("Lend again when the water is low."));
    JobEnd::WorkerDied { failure, exit: JobWorkerExit::Signal(9), stderr_tail: "the water is rising".to_owned() }
}

fn failure(what: &str, remedy: Option<&str>) -> JobFailure {
    JobFailure { what: what.to_owned(), to: None, remedy: remedy.map(str::to_owned), way_past: None }
}

fn label(name: &str) -> JobItemLabel {
    JobItemLabel(name.to_owned())
}

fn path(path: &str) -> JobWirePath {
    JobWirePath { os: JobWireOsString::Unix(path.as_bytes().to_vec()), access_grant: None }
}
