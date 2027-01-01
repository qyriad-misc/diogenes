//! The control thread: one job as an explicit state machine, driving a stage on
//! a thread of its own (0008 §1.1).
//!
//! It does no I/O, so whatever a disk does, commands are obeyed, events leave,
//! and a cancelled job ends (0008 §3): when it has taken back what it made, or when
//! the disk does not let it (0036 §5). It waits for the stage's next message at
//! most [`TICK`] at a time, since a `JobLink` can be polled and cannot wake
//! anyone.
//!
//! It climbs the cancel ladder ([`crate::cancel`]), and it alone says what state the
//! job is in: a stage only says what the job is doing if nothing keeps it from it.

use std::panic::resume_unwind;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use diogenes_archive::JobStageCounters;
use diogenes_archive_model::ArchiveOwnHeaders;
use diogenes_job_model::{
    JobAmount, JobCommand, JobCommitReport, JobId, JobItemLabel, JobPauseOrigin, JobProgressSnapshot, JobPrompt, JobPromptAnswer, JobPromptId,
    JobPromptQuestion, JobPromptRoute, JobState, JobSyscall, JobSyscallSite, JobTotal, JobWirePath,
};
use diogenes_job_proto::{ArchiveJobFindings, ArchiveJobOutcome, JobDiagnostic, JobError, JobEvent, JobTuning};

use super::ledger::JobDone;
use super::rate::JobRate;
use super::stage::{EngineStageControl, JobStage, JobStageEnd, JobStageMessage, JobStop};
use crate::JobLink;
use crate::cancel::{JobCancelLadder, JobCancelRung};

/// The longest a command waits to be noticed, and well below what a person
/// notices. No ruling fixes it.
const TICK: Duration = Duration::from_millis(20);

/// How long nobody must have been at work before the job is said to be parked. A
/// thread that hands something to another is not at work any more a moment before the
/// other is. No ruling fixes it.
const SURELY_PARKED: Duration = Duration::from_millis(40);

/// Messages on their way from the stages. With 4096 records in each, the most
/// that is held of a listing is a few batches, whatever its length.
const MESSAGES_IN_FLIGHT: usize = 2;

/// What the control thread needs to know of a job, whatever its kind.
#[derive(Debug)]
pub(crate) struct JobSupervision {
    pub(crate) id: JobId,
    /// What to name if the stage has to be given up on outside any marked call.
    pub(crate) archive: JobWirePath,
    pub(crate) prompts: JobPromptRoute,
    pub(crate) tuning: JobTuning,
}

/// Runs `work` on the thread `job-<id>/read` and the job's state machine on this
/// one, until the work is done or the thread is given up on.
///
/// The thread may outlive the call then, which is why `work` borrows nothing.
/// If `work` panics, so does this, with the same payload: what a panic means is
/// the venue's to say (`diogenes-job-host`).
pub(crate) fn supervise(
    job: JobSupervision,
    link: &mut dyn JobLink,
    work: impl FnOnce(&JobStage) -> Result<JobCommitReport, JobStop> + Send + 'static,
) -> ArchiveJobOutcome {
    let (sender, messages) = sync_channel(MESSAGES_IN_FLIGHT);
    let counters = Arc::<JobStageCounters>::default();
    let stage_control = Arc::new(EngineStageControl::new(job.id, sender, job.prompts));
    let stage = JobStage::new(counters.clone(), stage_control.clone());

    let now = Instant::now();
    let mut control = JobControlLoop {
        archive: job.archive,
        tuning: job.tuning,
        link,
        counters,
        stage: stage_control,
        phase: JobState::Planning,
        paused: false,
        open_prompts: Vec::new(),
        is_cancelled: false,
        ladder: None,
        stalled: None,
        last_activity: (now, (0, 0, 0)),
        idle_since: None,
        told_state: None,
        told_progress: (now, nothing_done()),
        told_calls: 0,
        rate: JobRate::default(),
        diagnostics: Vec::new(),
    };
    // Before there is a thread that could be quicker: a job that was paused while it
    // waited for its turn begins paused, and one that was cancelled does nothing.
    while let Some(command) = control.link.poll() {
        control.obey(command);
    }

    match std::thread::Builder::new().name(format!("job-{:032x}/read", job.id.0)).spawn(move || stage.run(work)) {
        Ok(thread) => control.run(messages, thread),
        Err(error) => {
            let site = JobSyscallSite { call: JobSyscall::Open, path: control.archive };
            let error = JobError::Io { site, error: format!("there could be no thread to read it on: {error}") };
            finish(control.link, nothing_done(), failed(error))
        }
    }
}

/// Of a job that never got to look at its archive.
pub(crate) fn nothing_done() -> JobProgressSnapshot {
    JobProgressSnapshot {
        bytes: JobAmount { done: 0, total: JobTotal::Known(0) },
        entries: JobAmount { done: 0, total: JobTotal::AtLeast(0) },
        current_entry: None,
        bytes_per_second: None,
        folders: JobAmount { done: 0, total: JobTotal::Known(0) },
        removed: 0,
    }
}

/// Before anything was committed or staged.
pub(crate) fn failed(error: JobError) -> ArchiveJobOutcome {
    let found = ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
    ArchiveJobOutcome::failed(error, JobCommitReport::default(), Vec::new(), Vec::new(), found)
}

/// The last two things any job says (0008 §3).
pub(crate) fn finish(link: &mut dyn JobLink, progress: JobProgressSnapshot, outcome: ArchiveJobOutcome) -> ArchiveJobOutcome {
    link.emit(JobEvent::Progress(progress));
    link.emit(JobEvent::Finished(outcome.clone()));
    outcome
}

/// What a job is doing is worked out, by [`JobControlLoop::state`], from facts
/// that change one at a time, so that resuming a job, answering it or a disk
/// coming back need not remember what it was doing before.
#[derive(Debug)]
struct JobControlLoop<'l> {
    archive: JobWirePath,
    tuning: JobTuning,
    link: &'l mut dyn JobLink,
    counters: Arc<JobStageCounters>,
    stage: Arc<EngineStageControl>,

    /// `Planning`, then `Running`: what it is doing if nothing keeps it from it.
    phase: JobState,
    paused: bool,
    open_prompts: Vec<(JobPromptId, JobPromptQuestion)>,
    is_cancelled: bool,
    /// From when the job was cancelled, or failed with threads still at work.
    ladder: Option<JobCancelLadder>,
    stalled: Option<JobState>,

    /// When something last moved, and what the counts were.
    last_activity: (Instant, (u64, u64, u64)),
    /// Since when every thread has been waiting for another, or for a person.
    idle_since: Option<Instant>,
    told_state: Option<JobState>,
    told_progress: (Instant, JobProgressSnapshot),
    /// The calls that there had been then.
    told_calls: u64,
    rate: JobRate,
    /// For the outcome, which repeats them.
    diagnostics: Vec<JobDiagnostic>,
}

impl JobControlLoop<'_> {
    fn run(mut self, messages: Receiver<JobStageMessage>, thread: JoinHandle<()>) -> ArchiveJobOutcome {
        loop {
            while let Some(command) = self.link.poll() {
                self.obey(command);
            }
            self.look_for_a_stall();
            self.look_who_is_idle();
            self.tell_state();

            match messages.recv_timeout(TICK) {
                Ok(JobStageMessage::Ended(end)) => {
                    // It has nothing left to do that could take long.
                    let _ = thread.join();
                    // If another stage was the reason, this one was only told to stop.
                    let end = self.stage.take_failure().unwrap_or(end);
                    return self.conclude(end);
                }
                Ok(message) => self.relay(message),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => unreachable!("`self.stage` holds a sender"),
            }

            if self.ladder.is_none() && self.stage.failing_since().is_some() {
                self.ladder = Some(JobCancelLadder::from_now(self.tuning.cancel_grace));
            }
            if self.is_cleaning_up() {
                // What was heard since the look above, which may have been long ago if whoever
                // is told things was slow.
                self.notice_activity();
                let silent_for = self.last_activity.0.elapsed();
                if self.ladder.is_some_and(|ladder| ladder.gives_up_on_silence(silent_for)) {
                    return self.give_up(silent_for);
                }
                self.tell_progress();
                continue;
            }
            match self.ladder.as_mut().map(|ladder| (ladder.rung(), ladder.elapsed())) {
                Some((JobCancelRung::GiveUp, waited)) => return self.give_up(waited),
                // Only what was under way before: what a stage began since, it began
                // to stop.
                Some((JobCancelRung::Interrupt, waited)) => self.stage.threads.interrupt_calls_older_than(waited),
                Some((JobCancelRung::Wait, _)) | None => {}
            }
            self.tell_progress();
        }
    }

    fn obey(&mut self, command: JobCommand) {
        match command {
            JobCommand::Pause => {
                self.paused = true;
                self.stage.set_paused(true);
            }
            JobCommand::Resume => {
                self.paused = false;
                self.stage.set_paused(false);
            }
            JobCommand::Cancel => {
                if !self.is_cancelled {
                    self.is_cancelled = true;
                    self.ladder.get_or_insert_with(|| JobCancelLadder::from_now(self.tuning.cancel_grace));
                    self.stage.cancel();
                    for (prompt, _) in std::mem::take(&mut self.open_prompts) {
                        self.link.emit(JobEvent::PromptWithdrawn(prompt));
                    }
                }
            }
            JobCommand::Answer { prompt, answer } => {
                // One that is not open was withdrawn, or answered already.
                if let Some(index) = self.open_prompts.iter().position(|(open, _)| *open == prompt) {
                    let (_, question) = self.open_prompts.remove(index);
                    // An answer to some other question chooses nothing, and the
                    // stage must not wait for a view that thinks it has answered.
                    let answer = if answers(&answer, &question) { answer } else { JobPromptAnswer::Dismissed };
                    self.stage.answer(prompt, answer);
                }
            }
        }
    }

    fn relay(&mut self, message: JobStageMessage) {
        match message {
            JobStageMessage::Event(event) => {
                match &*event {
                    JobEvent::Planned { .. } => self.phase = JobState::Running,
                    JobEvent::Entries(batch) => {
                        if let Some(record) = batch.last() {
                            self.stage.ledger.working_on(|| JobItemLabel(record.metadata.path.decoded.clone()));
                        }
                    }
                    _ => {}
                }
                self.link.emit(*event);
            }
            JobStageMessage::Phase(phase) => {
                self.phase = phase;
                // However long the threads took to come back, that is over.
                self.last_activity.0 = Instant::now();
                self.stalled = None;
            }
            JobStageMessage::Diagnostic { diagnostic, delivered } => {
                self.diagnostics.push(diagnostic.clone());
                self.link.emit(JobEvent::Diagnostic(diagnostic));
                drop(delivered);
            }
            JobStageMessage::Asked { prompt, question } => {
                // Asked as the cancel came: the stage has its answer already.
                if !self.is_cancelled {
                    self.open_prompts.push((prompt, question.clone()));
                    self.link.emit(JobEvent::PromptRaised(JobPrompt { id: prompt, question }));
                }
            }
            JobStageMessage::Ended(_) => unreachable!("`run` keeps this one"),
        }
    }

    fn is_cleaning_up(&self) -> bool {
        self.phase == JobState::CleaningUp
    }

    fn state(&self) -> JobState {
        if self.is_cleaning_up() {
            // Whatever it was told: nothing keeps it from that, and nothing hurries it.
            self.stalled.clone().unwrap_or(JobState::CleaningUp)
        } else if self.is_cancelled {
            JobState::Cancelling
        } else if self.paused {
            JobState::Paused { by: JobPauseOrigin::Command }
        } else if !self.open_prompts.is_empty() && self.is_parked() {
            JobState::AwaitingDecision { prompts: self.open_prompts.iter().map(|(prompt, _)| *prompt).collect() }
        } else {
            self.stalled.clone().unwrap_or_else(|| self.phase.clone())
        }
    }

    /// Whether nothing goes on until somebody answers. A job with a question open and
    /// other work to do is running (0008 §3).
    ///
    /// If the thread that asked is the only one there is, that is known at once;
    /// otherwise after [`SURELY_PARKED`].
    fn is_parked(&self) -> bool {
        self.idle_since.is_some_and(|since| since.elapsed() >= SURELY_PARKED || self.stage.threads.how_many_stages() == 1)
    }

    fn look_who_is_idle(&mut self) {
        self.idle_since = if self.stage.threads.any_busy() { None } else { self.idle_since.or_else(|| Some(Instant::now())) };
    }

    fn tell_state(&mut self) {
        let state = self.state();
        if self.told_state.as_ref() != Some(&state) {
            self.link.emit(JobEvent::StateChanged(state.clone()));
            self.told_state = Some(state);
        }
    }

    /// 0008 §3, "Stall": nothing has moved, and a thread is inside a call that
    /// may never return. `stalled` is set once and kept, so it is told once.
    fn look_for_a_stall(&mut self) {
        if !self.notice_activity() && self.stalled.is_none() && self.last_activity.0.elapsed() >= self.tuning.stall_after {
            self.stalled = self.stage.threads.inside().first().map(|call| JobState::Stalled { site: call.site.clone(), stalled_for: call.elapsed() });
        }
    }

    /// Whether something has moved since the last time.
    fn notice_activity(&mut self) -> bool {
        let now = (self.stage.threads.calls(), self.counters.entries.load(Ordering::Relaxed), self.counters.bytes.load(Ordering::Relaxed));
        if now == self.last_activity.1 {
            return false;
        }
        self.last_activity = (Instant::now(), now);
        self.stalled = None;
        true
    }

    /// At most one in `progress_cadence`, and only if something changed (0008
    /// §3). While the job cleans up that is also a call that came back and removed nothing:
    /// the host counts from the last thing it hears, and in a tree full of other people's
    /// files nothing may be removed for a long time (0036 §5).
    fn tell_progress(&mut self) {
        let (told_at, told) = &self.told_progress;
        // Whoever wants to hear of a job less often than that would take it for silent.
        let at_most = if self.is_cleaning_up() { self.tuning.cancel_grace / 2 } else { Duration::MAX };
        if told_at.elapsed() < self.tuning.progress_cadence.min(at_most) {
            return;
        }

        let done = self.counters.bytes.load(Ordering::Relaxed);
        if self.paused || self.stalled.is_some() {
            // It would be the speed of before.
            self.rate.forget();
        } else {
            self.rate.sample(done, Instant::now());
        }
        let snapshot = self.progress();
        // That time has passed is not a change, or a job that stands still would say so
        // ten times a second.
        let changed = snapshot != JobProgressSnapshot { bytes_per_second: snapshot.bytes_per_second, ..told.clone() };
        let calls = self.last_activity.1.0;
        let is_at_work = self.is_cleaning_up() && calls != self.told_calls;
        if changed || is_at_work || (snapshot.bytes_per_second.is_none() && told.bytes_per_second.is_some()) {
            self.link.emit(JobEvent::Progress(snapshot.clone()));
            self.told_progress = (Instant::now(), snapshot);
            self.told_calls = calls;
        }
    }

    fn progress(&self) -> JobProgressSnapshot {
        let now = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        let JobStageCounters { bytes, entries, folders, removed } = &*self.counters;
        let JobDone { entries, bytes, folders } = self.stage.ledger.amounts(now(entries), now(bytes), now(folders));
        JobProgressSnapshot { bytes, entries, current_entry: self.stage.ledger.sample_current_entry(), bytes_per_second: self.rate.per_second(), folders, removed: now(removed) }
    }

    /// # Panics
    ///
    /// If a stage did, with its payload.
    fn conclude(mut self, end: JobStageEnd) -> ArchiveJobOutcome {
        let end = match end {
            JobStageEnd::Done(end) => *end,
            JobStageEnd::Panicked(panic) => resume_unwind(panic),
        };
        let (committed, debris, found) = (self.stage.ledger.report(), self.stage.ledger.debris(), self.stage.ledger.findings());
        let mut progress = self.progress();
        let outcome = match end {
            Ok(committed) => {
                // It has seen the end of the archive, so there is no more to come.
                for amount in [&mut progress.entries, &mut progress.bytes, &mut progress.folders] {
                    amount.total = JobTotal::Known(amount.done);
                }
                ArchiveJobOutcome::completed(committed, self.stage.ledger.take_account(), std::mem::take(&mut self.diagnostics), found)
            }
            Err(JobStop::Cancelled) => ArchiveJobOutcome::cancelled(committed, Vec::new(), debris, found),
            Err(JobStop::Failed(error)) => ArchiveJobOutcome::failed(*error, committed, Vec::new(), debris, found),
        };
        finish(self.link, progress, outcome)
    }

    /// Rung 3 of the ladder: the threads stay where they are, and the outcome says
    /// which and where. What they staged is theirs still, so it is debris.
    fn give_up(self, waited: Duration) -> ArchiveJobOutcome {
        // For one that never looked at its context and marked no call, all that is
        // known is what it was given to read.
        let elsewhere = JobSyscallSite { call: JobSyscall::Read, path: self.archive.clone() };
        let abandoned = self.stage.threads.abandoned(&elsewhere, waited);
        let (committed, debris, found) = (self.stage.ledger.report_of_what_was_given_up(), self.stage.ledger.debris(), self.stage.ledger.findings_of_what_was_given_up());
        let progress = self.progress();
        let failed = match self.stage.take_failure() {
            Some(JobStageEnd::Panicked(panic)) => resume_unwind(panic),
            Some(JobStageEnd::Done(end)) => end.err(),
            None => None,
        };
        let outcome = match failed {
            Some(JobStop::Failed(error)) => ArchiveJobOutcome::failed(*error, committed, abandoned, debris, found),
            Some(JobStop::Cancelled) | None => ArchiveJobOutcome::cancelled(committed, abandoned, debris, found),
        };
        finish(self.link, progress, outcome)
    }
}

fn answers(answer: &JobPromptAnswer, question: &JobPromptQuestion) -> bool {
    match answer {
        JobPromptAnswer::Conflict { .. } | JobPromptAnswer::KeepBothAs { .. } => matches!(question, JobPromptQuestion::Conflict { .. }),
        JobPromptAnswer::Password { .. } => matches!(question, JobPromptQuestion::Password { .. }),
        JobPromptAnswer::EntryFailed { .. } => matches!(question, JobPromptQuestion::EntryFailed { .. }),
        JobPromptAnswer::GoAhead => matches!(question, JobPromptQuestion::GoAhead { .. }),
        JobPromptAnswer::Dismissed => true,
    }
}

#[cfg(test)]
mod tests {
    use diogenes_job_model::{JobConflictChoice, JobEntryFailedChoice, JobFileFacts, JobFileKind, JobOutcome, JobPassword, JobPromptScope, JobTypedName};

    use super::*;

    /// Any other is taken for no answer, or a password would be handed to whoever
    /// asked what to do with a file.
    #[test]
    fn only_an_answer_of_its_own_kind_answers_a_question() {
        let scope = JobPromptScope::ThisOne;
        let conflict = JobPromptAnswer::Conflict { choice: JobConflictChoice::Skip, scope };
        let password = JobPromptAnswer::Password { password: JobPassword("open sesame".to_owned()), scope };
        let entry_failed = JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Skip, scope };
        let typed = JobPromptAnswer::KeepBothAs { name: JobTypedName("b".to_owned()) };
        let facts = JobFileFacts { label: JobItemLabel("a".to_owned()), kind: JobFileKind::File, path: None, size: None, modified: None };
        let taken = JobPromptQuestion::Conflict { existing: facts.clone(), incoming: facts, refused: None };
        for (question, fit) in [(JobPromptQuestion::Password { for_entry: None, attempt: 1 }, [false, false, true, false, true]), (taken, [true, true, false, false, true])] {
            assert_eq!([&conflict, &typed, &password, &entry_failed, &JobPromptAnswer::Dismissed].map(|answer| answers(answer, &question)), fit);
        }
    }

    /// Slow to give its first command, as a control thread is on a machine with other work.
    #[derive(Debug)]
    struct SlowLink {
        commands: std::collections::VecDeque<JobCommand>,
        outcome: Option<ArchiveJobOutcome>,
    }

    impl JobLink for SlowLink {
        fn emit(&mut self, event: JobEvent) {
            if let JobEvent::Finished(outcome) = event {
                self.outcome = Some(outcome);
            }
        }

        fn poll(&mut self) -> Option<JobCommand> {
            std::thread::sleep(Duration::from_millis(50));
            self.commands.pop_front()
        }
    }

    /// Which of the two threads is the faster must not decide whether anything is done.
    #[test]
    fn what_a_job_was_told_before_it_began_holds_from_its_first_step() {
        use std::sync::atomic::AtomicBool;

        let went_on = Arc::new(AtomicBool::new(false));
        let archive = JobWirePath { os: diogenes_job_model::JobWireOsString::from_os_str("a.zip".as_ref()), access_grant: None };
        let job = JobSupervision { id: JobId(1), archive, prompts: JobPromptRoute::Unattended, tuning: JobTuning::default() };
        let mut link = SlowLink { commands: [JobCommand::Pause, JobCommand::Cancel].into(), outcome: None };
        let outcome = supervise(job, &mut link, {
            let went_on = went_on.clone();
            move |stage| {
                stage.cx.checkpoint()?;
                went_on.store(true, Ordering::Relaxed);
                Ok(JobCommitReport::default())
            }
        });
        assert!(!went_on.load(Ordering::Relaxed));
        assert!(matches!(outcome.outcome, JobOutcome::Cancelled { .. }), "{outcome:?}");
        assert_eq!(link.outcome, Some(outcome));
    }
}
