//! The control thread: one job as an explicit state machine, driving a stage on
//! a thread of its own (0008 §1.1).
//!
//! It does no I/O, so whatever a disk does, commands are obeyed, events leave,
//! and a cancelled job ends (0008 §3). It waits for the stage's next message at
//! most [`TICK`] at a time, since a `JobLink` can be polled and cannot wake
//! anyone.
//!
//! Of 0008 §3's cancel ladder this has rung 1, the token, and rung 3, giving up
//! on a thread. Rung 2, interrupting a system call on Windows, is roadmap package
//! M2.B's, as is a job with more than one stage.

use std::panic::resume_unwind;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use diogenes_archive::JobStageCounters;
use diogenes_job_model::{
    JobAmount, JobCommand, JobId, JobItemLabel, JobPauseOrigin, JobProgressSnapshot, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion,
    JobPromptRoute, JobState, JobSyscall, JobSyscallSite, JobTotal, JobWirePath,
};
use diogenes_job_proto::{
    JobAbandonedWorker, JobCommitReport, JobDiagnostic, JobError, JobEvent, JobOutcome, JobTuning,
};

use crate::JobLink;
use crate::pipeline::stage::{EngineStageControl, JobStage, JobStageEnd, JobStageMessage, JobStop};

/// The longest a command waits to be noticed, and well below what a person
/// notices. No ruling fixes it.
const TICK: Duration = Duration::from_millis(20);

/// Messages on their way from the stage. With 4096 records in each, the most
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
) -> JobOutcome {
    let (sender, messages) = sync_channel(MESSAGES_IN_FLIGHT);
    let counters = Arc::<JobStageCounters>::default();
    let stage_control = Arc::new(EngineStageControl::new(sender, job.prompts));
    let stage = JobStage::new(counters.clone(), stage_control.clone());

    let thread_name = format!("job-{:032x}/read", job.id.0);
    let spawned = std::thread::Builder::new().name(thread_name.clone()).spawn(move || stage.run(work));
    let thread = match spawned {
        Ok(thread) => thread,
        Err(error) => {
            let site = JobSyscallSite { call: JobSyscall::Open, path: job.archive };
            let error = JobError::Io { site, error: format!("there could be no thread to read it on: {error}") };
            return finish(link, nothing_done(), failed(error));
        }
    };

    let now = Instant::now();
    JobControlLoop {
        archive: job.archive,
        tuning: job.tuning,
        link,
        counters,
        stage: stage_control,
        thread_name,
        phase: JobState::Planning,
        paused: false,
        open_prompts: Vec::new(),
        cancelling_since: None,
        stalled: None,
        last_activity: (now, (0, 0, 0)),
        told_state: None,
        current_entry: None,
        told_progress: (now, nothing_done()),
        diagnostics: Vec::new(),
    }
    .run(messages, thread)
}

/// A listing moves no payload, and there will be none.
fn listing_progress(entries: u64, total: Option<u64>, current_entry: Option<JobItemLabel>) -> JobProgressSnapshot {
    JobProgressSnapshot {
        bytes: JobAmount { done: 0, total: JobTotal::Known(0) },
        entries: JobAmount { done: entries, total: total.map_or(JobTotal::AtLeast(entries), JobTotal::Known) },
        current_entry,
        bytes_per_second: None,
    }
}

pub(crate) fn nothing_done() -> JobProgressSnapshot {
    listing_progress(0, None, None)
}

/// A listing commits nothing and stages nothing.
pub(crate) fn failed(error: JobError) -> JobOutcome {
    JobOutcome::Failed { error, committed: JobCommitReport::default(), abandoned: Vec::new(), debris: Vec::new() }
}

fn cancelled(abandoned: Vec<JobAbandonedWorker>) -> JobOutcome {
    JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned, debris: Vec::new() }
}

/// The last two things any job says (0008 §3).
pub(crate) fn finish(link: &mut dyn JobLink, progress: JobProgressSnapshot, outcome: JobOutcome) -> JobOutcome {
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
    thread_name: String,

    /// `Planning`, then `Running`: what it is doing if nothing keeps it from it.
    phase: JobState,
    paused: bool,
    open_prompts: Vec<(JobPromptId, JobPromptQuestion)>,
    cancelling_since: Option<Instant>,
    stalled: Option<JobState>,

    /// When something last moved, and what the counts were.
    last_activity: (Instant, (u64, u64, u64)),
    told_state: Option<JobState>,
    current_entry: Option<JobItemLabel>,
    told_progress: (Instant, JobProgressSnapshot),
    /// For the outcome, which repeats them.
    diagnostics: Vec<JobDiagnostic>,
}

impl JobControlLoop<'_> {
    fn run(mut self, messages: Receiver<JobStageMessage>, thread: JoinHandle<()>) -> JobOutcome {
        loop {
            while let Some(command) = self.link.poll() {
                self.obey(command);
            }
            self.look_for_a_stall();
            self.tell_state();

            match messages.recv_timeout(TICK) {
                Ok(JobStageMessage::Ended(end)) => {
                    // It has nothing left to do that could take long.
                    let _ = thread.join();
                    return match end {
                        JobStageEnd::Done(end) => self.conclude(*end),
                        JobStageEnd::Panicked(panic) => resume_unwind(panic),
                    };
                }
                Ok(message) => self.relay(message),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => unreachable!("`self.stage` holds a sender"),
            }

            if self.cancelling_since.is_some_and(|since| since.elapsed() >= self.tuning.cancel_grace) {
                return self.give_up();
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
                if self.cancelling_since.is_none() {
                    self.cancelling_since = Some(Instant::now());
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
                        self.current_entry = batch.last().map(|record| JobItemLabel(record.metadata.path.decoded.clone()));
                    }
                    _ => {}
                }
                self.link.emit(*event);
            }
            JobStageMessage::Diagnostic { diagnostic, delivered } => {
                self.diagnostics.push(diagnostic.clone());
                self.link.emit(JobEvent::Diagnostic(diagnostic));
                drop(delivered);
            }
            JobStageMessage::Asked { prompt, question } => {
                // Asked as the cancel came: the stage has its answer already.
                if self.cancelling_since.is_none() {
                    self.open_prompts.push((prompt, question.clone()));
                    self.link.emit(JobEvent::PromptRaised(JobPrompt { id: prompt, question }));
                }
            }
            JobStageMessage::Ended(_) => unreachable!("`run` keeps this one"),
        }
    }

    fn state(&self) -> JobState {
        if self.cancelling_since.is_some() {
            JobState::Cancelling
        } else if self.paused {
            JobState::Paused { by: JobPauseOrigin::Command }
        } else if !self.open_prompts.is_empty() {
            // The one stage is the one that asked, so there is no other work.
            JobState::AwaitingDecision { prompts: self.open_prompts.iter().map(|(prompt, _)| *prompt).collect() }
        } else {
            self.stalled.clone().unwrap_or_else(|| self.phase.clone())
        }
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
        let now = (self.stage.syscalls(), self.counters.entries.load(Ordering::Relaxed), self.counters.bytes.load(Ordering::Relaxed));
        if now != self.last_activity.1 {
            self.last_activity = (Instant::now(), now);
            self.stalled = None;
        } else if self.stalled.is_none() && self.last_activity.0.elapsed() >= self.tuning.stall_after {
            self.stalled = self.stage.inside().first().map(|call| JobState::Stalled { site: call.site.clone(), stalled_for: call.elapsed() });
        }
    }

    /// At most one in `progress_cadence`, and only if something changed (0008
    /// §3).
    fn tell_progress(&mut self) {
        let (told_at, told) = &self.told_progress;
        if told_at.elapsed() < self.tuning.progress_cadence {
            return;
        }
        let snapshot = self.progress(None);
        if snapshot != *told {
            self.link.emit(JobEvent::Progress(snapshot.clone()));
            self.told_progress = (Instant::now(), snapshot);
        }
    }

    /// `total`: how many entries there are, once that is known.
    fn progress(&self, total: Option<u64>) -> JobProgressSnapshot {
        let entries = self.counters.entries.load(Ordering::Relaxed);
        listing_progress(entries, total, self.current_entry.clone())
    }

    fn conclude(mut self, end: Result<JobCommitReport, JobStop>) -> JobOutcome {
        let outcome = match end {
            Ok(committed) => JobOutcome::Completed { committed, diagnostics: std::mem::take(&mut self.diagnostics) },
            Err(JobStop::Cancelled) => cancelled(Vec::new()),
            Err(JobStop::Failed(error)) => failed(*error),
        };
        let total = match &outcome {
            JobOutcome::Completed { committed, .. } => committed.listing.as_ref().map(|seal| seal.entries),
            JobOutcome::Cancelled { .. } | JobOutcome::Failed { .. } => None,
        };
        let progress = self.progress(total);
        finish(self.link, progress, outcome)
    }

    /// Rung 3 of the ladder: the thread stays where it is, and the outcome says
    /// so.
    fn give_up(self) -> JobOutcome {
        let mut abandoned: Vec<JobAbandonedWorker> = self.stage.inside().into_iter().map(|call| call.abandoned()).collect();
        if abandoned.is_empty() {
            // It never looked at its context and marked no call, so this cannot
            // say where it is, only what it was given to read.
            abandoned.push(JobAbandonedWorker {
                thread: self.thread_name.clone(),
                site: JobSyscallSite { call: JobSyscall::Read, path: self.archive.clone() },
                for_: self.cancelling_since.map_or(Duration::ZERO, |since| since.elapsed()),
            });
        }
        let progress = self.progress(None);
        finish(self.link, progress, cancelled(abandoned))
    }
}

fn answers(answer: &JobPromptAnswer, question: &JobPromptQuestion) -> bool {
    match answer {
        JobPromptAnswer::Conflict { .. } => matches!(question, JobPromptQuestion::Conflict { .. }),
        JobPromptAnswer::Password { .. } => matches!(question, JobPromptQuestion::Password { .. }),
        JobPromptAnswer::EntryFailed { .. } => matches!(question, JobPromptQuestion::EntryFailed { .. }),
        JobPromptAnswer::Dismissed => true,
    }
}

#[cfg(test)]
mod tests {
    use diogenes_job_model::{JobConflictChoice, JobEntryFailedChoice, JobPassword, JobPromptScope};

    use super::*;

    /// Any other is taken for no answer, or a password would be handed to whoever
    /// asked what to do with a file.
    #[test]
    fn only_an_answer_of_its_own_kind_answers_a_question() {
        let scope = JobPromptScope::ThisOne;
        let conflict = JobPromptAnswer::Conflict { choice: JobConflictChoice::Skip, scope };
        let password = JobPromptAnswer::Password { password: JobPassword("open sesame".to_owned()), scope };
        let entry_failed = JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Skip, scope };
        let question = JobPromptQuestion::Password { for_entry: None, attempt: 1 };
        assert_eq!([&conflict, &password, &entry_failed, &JobPromptAnswer::Dismissed].map(|answer| answers(answer, &question)), [false, true, false, true]);
    }
}
