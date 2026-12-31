//! What a job that stands still keeps, and what it leaves to others (0034), with the real engine
//! and under both hosts.
//!
//! "At once" is never measured. Where something must not wait for another job, that job does not
//! end before it: a host that made it wait would make these tests wait in vain.

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[allow(dead_code, reason = "each test file uses some of it")]
#[path = "scripted/engine.rs"]
mod scripted;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::cell::RefCell;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diogenes_archive_model::EntrySelection;
use diogenes_job_engine as the_real_engine;
use diogenes_job_engine::JobLink;
use diogenes_job_host::{InProcessJobHost, JobClassLimits, JobHandle, JobHost, JobHostConfig, WorkerProcessJobHost};
use diogenes_job_model::{
    JobConflictChoice, JobConflictPolicy, JobEnd, JobId, JobOutcome, JobProgressSnapshot, JobPromptAnswer, JobPromptId, JobPromptRoute,
    JobPromptScope, JobQueueReason, JobState,
};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, ArchiveJobOutcome, JobArchiveHold, JobEvent, JobKind, JobObserver, JobSpec, JobTuning};

use processes::{Folder, Heard, LONG, Listener, example, one_large_entry, until, worker, zip};
use shared::{backend, chain, corpus, list_spec, wire};

// ---- the hosts, and jobs for them ------------------------------------------------------------------

/// `scenario` with each host, in a folder of its own on a disk that is taken for slow.
fn under_both(change: impl Fn(&mut JobHostConfig), scenario: impl Fn(&dyn JobHost, &Folder)) {
    under_both_with(worker(), diogenes_job_engine::run_job, change, scenario);
}

fn under_both_with(
    worker: &Path,
    run: fn(JobSpec, &mut dyn JobLink) -> ArchiveJobOutcome,
    change: impl Fn(&mut JobHostConfig),
    scenario: impl Fn(&dyn JobHost, &Folder),
) {
    for in_process in [true, false] {
        println!("{}", if in_process { "in this process" } else { "in workers" });
        let folder = Folder::new();
        // Whatever this machine's disk is.
        let mut config = JobHostConfig { believe_fast_devices: false, ..folder.config(worker) };
        change(&mut config);
        if in_process {
            scenario(&InProcessJobHost::running_with(run, config), &folder);
        } else {
            scenario(&WorkerProcessJobHost::with(config), &folder);
        }
        assert_eq!(folder.journals(), [""; 0]);
    }
}

fn limits(at_work: u32, unfinished: u32) -> JobClassLimits {
    JobClassLimits { at_work: NonZeroU32::new(at_work).unwrap(), unfinished: NonZeroU32::new(unfinished).unwrap() }
}

fn listing(archive: &Path) -> JobSpec {
    static COUNT: AtomicU32 = AtomicU32::new(1);
    // A disk that is slow today does not make a job stall.
    let tuning = JobTuning { stall_after: Duration::from_secs(3600), progress_cadence: Duration::from_millis(10), ..JobTuning::default() };
    JobSpec { id: JobId(COUNT.fetch_add(1, Ordering::Relaxed).into()), tuning, ..list_spec(archive, chain([backend("rust-zip")], vec![])) }
}

fn extraction(archive: &Path, destination: &Path) -> JobSpec {
    let kind = JobKind::Extract { archive: wire(archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(destination) };
    JobSpec { kind, conflicts: JobConflictPolicy::Ask, prompts: JobPromptRoute::Interactive, ..listing(archive) }
}

#[cfg(unix)]
fn stalling_after(stall_after: Duration, spec: JobSpec) -> JobSpec {
    JobSpec { tuning: JobTuning { stall_after, ..spec.tuning.clone() }, ..spec }
}

/// A job, and what it has said.
#[derive(Debug)]
struct Started {
    handle: JobHandle,
    heard: Receiver<Heard>,
    said: RefCell<Vec<Heard>>,
}

impl Started {
    fn on(host: &dyn JobHost, spec: JobSpec) -> Self {
        let (observer, heard) = Listener::new();
        Self { handle: host.start(spec, observer), heard, said: RefCell::default() }
    }

    /// Before it begins, so that it writes nothing.
    fn paused_on(host: &dyn JobHost, spec: JobSpec) -> Self {
        let job = Self::on(host, spec);
        job.handle.pause();
        job.until_it_says("that it is paused", |state| matches!(state, JobState::Paused { .. }));
        job
    }

    fn hear(&self, within: Duration) -> bool {
        self.heard.recv_timeout(within).map(|heard| self.said.borrow_mut().push(heard)).is_ok()
    }

    fn states(&self) -> Vec<JobState> {
        while self.hear(Duration::ZERO) {}
        self.said.borrow().iter().filter_map(|heard| if let Heard::Event(JobEvent::StateChanged(state)) = heard { Some(state.clone()) } else { None }).collect()
    }

    /// Of all it will say, from the next on.
    fn until_it_says(&self, what: &str, is_it: impl Fn(&JobState) -> bool) -> JobState {
        loop {
            assert!(self.hear(LONG), "it never says {what}: {:?}", self.states());
            match self.said.borrow().last() {
                Some(Heard::Event(JobEvent::StateChanged(state))) if is_it(state) => return state.clone(),
                Some(Heard::Ended(end)) => panic!("it ends, and never said {what}: {end:?}"),
                _ => {}
            }
        }
    }

    fn waits_for(&self, reason: JobQueueReason) {
        self.until_it_says(&format!("{reason:?}"), |state| *state == JobState::Queued { reason });
    }

    fn runs(&self) {
        self.until_it_says("that it runs", |state| *state == JobState::Running);
    }

    fn has_begun(&self) -> bool {
        self.states().iter().any(|state| !matches!(state, JobState::Queued { .. }))
    }

    fn has_ended(&self) -> bool {
        self.states();
        matches!(self.said.borrow().last(), Some(Heard::Ended(_)))
    }

    /// The number of its next question, once nothing else goes on.
    fn asks(&self) -> JobPromptId {
        let state = self.until_it_says("that it waits for an answer", |state| matches!(state, JobState::AwaitingDecision { .. }));
        let JobState::AwaitingDecision { prompts } = state else { unreachable!() };
        prompts[0]
    }

    fn skip(&self, prompt: JobPromptId) {
        self.handle.answer(prompt, JobPromptAnswer::Conflict { choice: JobConflictChoice::Skip, scope: JobPromptScope::ThisOne });
    }

    /// As `JobHandle::wait`, which waits for ever.
    fn end(&self) -> ArchiveJobEnd {
        loop {
            if let Some(Heard::Ended(end)) = self.said.borrow().last() {
                // Its place is free a moment after its end was told.
                return end.clone();
            }
            assert!(self.hear(LONG), "it does not end: {:?}", self.states());
        }
    }

    fn completes(&self) {
        let end = self.end();
        assert!(matches!(end.end, JobEnd::Reported(JobOutcome::Completed { .. })), "{end:?}");
    }

    fn cancel(&self) {
        self.handle.cancel();
        let end = self.end();
        assert!(matches!(end.end, JobEnd::Reported(JobOutcome::Cancelled { .. })), "{end:?}");
    }
}

/// A job that is at work until it is let go: whoever hears that it runs does not come back.
#[derive(Debug)]
struct AtWork {
    handle: JobHandle,
    begun: Receiver<()>,
    let_go: Sender<()>,
}

impl AtWork {
    fn on(host: &dyn JobHost, spec: JobSpec) -> Self {
        #[derive(Debug)]
        struct HoldsUp(Mutex<(Sender<()>, Receiver<()>)>);
        impl JobObserver for HoldsUp {
            fn progress(&self, _: &JobProgressSnapshot) {}
            fn event(&self, event: &JobEvent) {
                if *event == JobEvent::StateChanged(JobState::Running) {
                    let held = self.0.lock().unwrap();
                    let _ = held.0.send(());
                    let _ = held.1.recv();
                }
            }
            fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
        }
        let ((is_here, begun), (let_go, held)) = (channel(), channel());
        Self { handle: host.start(spec, Arc::new(HoldsUp(Mutex::new((is_here, held))))), begun, let_go }
    }

    fn begins(&self) {
        self.begun.recv_timeout(LONG).expect("it never begins");
    }

    fn has_begun(&self) -> bool {
        self.begun.try_recv().is_ok()
    }

    fn end(self) {
        drop(self.let_go);
        self.handle.cancel();
        self.handle.wait();
    }
}

/// An archive of eight small files, and a folder where all their names are taken.
fn eight_taken_names(folder: &Folder) -> (PathBuf, PathBuf) {
    let names: Vec<String> = (0..8).map(|number| format!("{number}.txt")).collect();
    let (archive, destination) = (folder.join("eight.zip"), folder.join("taken"));
    fs::write(&archive, zip::Zip::of(names.iter().map(|name| zip::Entry::file(name, "new")).collect::<Vec<_>>()).bytes()).unwrap();
    fs::create_dir(&destination).unwrap();
    names.iter().for_each(|name| fs::write(destination.join(name), "old").unwrap());
    (archive, destination)
}

const PLAIN: &str = "zip/plain.zip";

/// Long enough that a job which could begin would have.
const A_WHILE: Duration = Duration::from_millis(300);

// ---- 0034 item 7 -----------------------------------------------------------------------------------

#[test]
fn an_archive_opens_beside_as_many_paused_extractions_as_there_may_be() {
    under_both(|_| (), |host, folder| {
        let large = one_large_entry(folder);
        let paused: Vec<Started> = (0..8).map(|number| Started::paused_on(host, extraction(&large, &folder.join(&format!("to {number}"))))).collect();
        Started::on(host, listing(&corpus().join(PLAIN))).completes();

        let ninth = Started::on(host, extraction(&corpus().join(PLAIN), &folder.join("to 9")));
        ninth.waits_for(JobQueueReason::JobsUnfinished { limit: 8 });
        assert!(paused.iter().all(|job| !job.has_ended()));

        // And one that is cancelled in this line ends there.
        let tenth = Started::on(host, extraction(&corpus().join(PLAIN), &folder.join("to 10")));
        tenth.waits_for(JobQueueReason::JobsUnfinished { limit: 8 });
        tenth.cancel();
        assert!(!tenth.has_begun() && !ninth.has_begun());

        paused[3].cancel();
        ninth.completes();
        paused.iter().for_each(|job| job.handle.cancel());
        paused.iter().for_each(|job| drop(job.end()));
    });
}

#[test]
fn a_paused_extraction_leaves_its_disk_to_another_and_goes_on_beside_it() {
    under_both(|_| (), |host, folder| {
        let large = one_large_entry(folder);
        let first = Started::on(host, extraction(&large, &folder.join("first")));
        first.runs();
        first.handle.pause();
        first.until_it_says("that it is paused", |state| matches!(state, JobState::Paused { .. }));
        let second = Started::on(host, extraction(&large, &folder.join("second")));
        second.runs();

        let bytes = |job: &Started| job.handle.progress().bytes.done;
        let before = [&first, &second].map(bytes);
        first.handle.resume();
        first.runs();
        let third = Started::on(host, extraction(&large, &folder.join("third")));
        third.waits_for(JobQueueReason::JobsOnDestinationDevice { limit: 1 });
        until("both get on", || bytes(&first) > before[0] && bytes(&second) > before[1]);
        assert!(!first.has_ended() && !second.has_ended(), "this is no proof on a machine as fast as this");

        // One too many went on. When one of the two has ended there is still no room.
        first.cancel();
        std::thread::sleep(Duration::from_millis(100));
        assert!(!third.has_begun() || second.has_ended());
        second.handle.cancel();
        second.end();
        third.runs();
        third.cancel();
    });
}

#[test]
fn whoever_answers_soon_is_asked_everything_before_another_begins() {
    under_both(|_| (), |host, folder| {
        let (archive, destination) = eight_taken_names(folder);
        let asks = Started::on(host, extraction(&archive, &destination));
        let mut prompt = asks.asks();
        let other = Started::on(host, extraction(&corpus().join(PLAIN), &folder.join("other")));
        other.waits_for(JobQueueReason::JobsOnDestinationDevice { limit: 1 });
        for question in 1..=8 {
            std::thread::sleep(Duration::from_millis(100));
            assert!(!other.has_begun(), "during question {question}");
            asks.skip(prompt);
            if question < 8 {
                prompt = asks.asks();
            }
        }
        asks.completes();
        other.completes();
    });
}

#[test]
fn a_question_that_stays_open_leaves_the_disk_to_another_and_a_late_answer_takes_effect_at_once() {
    const PATIENCE: Duration = Duration::from_millis(500);
    under_both(|config| config.answer_expected_within = PATIENCE, |host, folder| {
        let (archive, destination) = eight_taken_names(folder);
        let asks = Started::on(host, extraction(&archive, &destination));
        let mut prompt = asks.asks();
        let asked = Instant::now();
        let other = AtWork::on(host, extraction(&corpus().join(PLAIN), &folder.join("other")));
        other.begins();
        // The question was asked a little before that was heard here.
        assert!(asked.elapsed() + Duration::from_millis(200) > PATIENCE, "it began after {:?}", asked.elapsed());

        // The other does not end before all of this.
        for question in 1..=8 {
            asks.skip(prompt);
            if question < 8 {
                prompt = asks.asks();
            }
        }
        asks.completes();
        other.end();
    });
}

#[test]
fn a_job_pauses_and_goes_on_and_pauses_beside_one_that_took_its_place() {
    under_both(|config| config.other_jobs = limits(1, 8), |host, folder| {
        let first = Started::on(host, extraction(&one_large_entry(folder), &folder.join("first")));
        first.runs();
        first.handle.pause();
        first.until_it_says("that it is paused", |state| matches!(state, JobState::Paused { .. }));
        let other = AtWork::on(host, extraction(&corpus().join(PLAIN), &folder.join("other")));
        other.begins();

        first.handle.resume();
        first.runs();
        first.handle.pause();
        first.until_it_says("that it is paused again", |state| matches!(state, JobState::Paused { .. }));
        // Each once, so the host has not added any of its own.
        let states = first.states();
        let is_paused: Vec<bool> = states.iter().filter(|state| !matches!(state, JobState::Planning)).map(|state| matches!(state, JobState::Paused { .. })).collect();
        assert_eq!(is_paused, [false, true, false, true], "{states:?}");

        first.cancel();
        other.end();
    });
}

/// An archive on a server that has gone: whoever opens it waits until this is dropped.
#[cfg(unix)]
#[derive(Debug)]
struct DeadShare(PathBuf);

#[cfg(unix)]
impl DeadShare {
    fn new(folder: &Folder, name: &str) -> Self {
        let pipe = folder.join(name);
        assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
        Self(pipe)
    }
}

#[cfg(unix)]
impl Drop for DeadShare {
    fn drop(&mut self) {
        // Fails if nobody waits any more. A thread of this process would wait for ever.
        let _ = rustix::fs::open(&self.0, rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK, rustix::fs::Mode::empty());
    }
}

#[cfg(unix)]
#[test]
fn an_archive_opens_beside_others_on_a_share_that_does_not_answer() {
    const STALLS: Duration = Duration::from_secs(1);
    under_both(|_| (), |host, folder| {
        let shares: Vec<DeadShare> = (0..4).map(|number| DeadShare::new(folder, &format!("gone {number}.zip"))).collect();
        let stuck: Vec<Started> = shares.iter().map(|share| Started::on(host, stalling_after(STALLS, listing(&share.0)))).collect();
        until("all four have begun", || stuck.iter().all(Started::has_begun));
        let fifth = Started::on(host, listing(&corpus().join(PLAIN)));
        fifth.waits_for(JobQueueReason::JobsAtOnce { limit: 4 });
        fifth.completes();
        // The first of them that stalled was enough.
        let is_stalled = |job: &Started| matches!(job.states().last(), Some(JobState::Stalled { .. }));
        assert!(stuck.iter().any(is_stalled) && !stuck.iter().any(Started::has_ended));
        stuck.iter().for_each(|job| job.handle.cancel());
        drop(shares);
        stuck.iter().for_each(|job| drop(job.end()));
    });
}

#[cfg(unix)]
#[test]
fn an_extraction_that_stalls_keeps_its_disk_and_nothing_else() {
    under_both(|config| config.other_jobs = limits(1, 8), |host, folder| {
        let share = DeadShare::new(folder, "gone.zip");
        let stuck = Started::on(host, stalling_after(Duration::from_millis(500), extraction(&share.0, &folder.join("one"))));
        stuck.until_it_says("that it is stalled", |state| matches!(state, JobState::Stalled { .. }));

        let to_the_same = Started::on(host, extraction(&corpus().join(PLAIN), &folder.join("two")));
        to_the_same.waits_for(JobQueueReason::JobsOnDestinationDevice { limit: 1 });
        let writes_nowhere = JobKind::Test { archive: wire(&corpus().join(PLAIN)), fingerprint: None, selection: EntrySelection::All };
        Started::on(host, JobSpec { kind: writes_nowhere, ..listing(Path::new("")) }).completes();
        assert!(!to_the_same.has_begun());

        stuck.handle.cancel();
        drop(share);
        stuck.end();
        to_the_same.completes();
    });
}

// ---- 0037 item 6 -----------------------------------------------------------------------------------

/// They also stall and go on after they have listed everything, and are not at work again by that.
#[test]
fn an_archive_opens_beside_others_whose_headers_are_still_compared() {
    let change = |config: &mut JobHostConfig| config.listings = limits(2, 3);
    under_both_with(&example("scripted_worker"), scripted::run, change, |host, folder| {
        let archive = folder.join(scripted::COMPARES_SLOWLY);
        fs::copy(corpus().join(PLAIN), &archive).unwrap();
        // It runs before that too, and whoever resumes it then has told it nothing: it would compare for ever.
        let compares = |job: &Started| {
            job.until_it_says("that it is stalled", |state| matches!(state, JobState::Stalled { .. }));
            job.runs();
        };
        let comparing: Vec<Started> = (0..3)
            .map(|_| {
                let job = Started::on(host, listing(&archive));
                compares(&job);
                job
            })
            .collect();
        // They are bounded all the same.
        let fourth = Started::on(host, listing(&archive));
        fourth.waits_for(JobQueueReason::JobsUnfinished { limit: 3 });
        comparing[0].handle.resume();
        comparing[0].completes();
        compares(&fourth);
        for job in comparing[1..].iter().chain([&fourth]) {
            job.handle.resume();
            job.completes();
        }
    });
}

// ---- what comes between ----------------------------------------------------------------------------

/// Whoever goes on takes a place that nobody had to give: until it is free, nobody else begins.
#[test]
fn as_long_as_one_too_many_is_at_work_nobody_begins() {
    let change = |config: &mut JobHostConfig| {
        config.other_jobs = limits(2, 8);
        config.jobs_on_a_slow_device = NonZeroU32::new(8).unwrap();
    };
    under_both(change, |host, folder| {
        let to = |name: &str| folder.join(name);
        let plain = corpus().join(PLAIN);
        let paused = Started::paused_on(host, extraction(&one_large_entry(folder), &to("paused")));
        let [one, other] = ["one", "other"].map(|name| AtWork::on(host, extraction(&plain, &to(name))));
        one.begins();
        other.begins();
        paused.handle.resume();
        paused.runs();

        let waiting = AtWork::on(host, extraction(&plain, &to("waiting")));
        one.end();
        std::thread::sleep(A_WHILE);
        assert!(!waiting.has_begun() || paused.has_ended(), "two are still at work");
        paused.handle.cancel();
        waiting.begins();
        paused.end();
        other.end();
        waiting.end();
    });
}

/// It never says that it has ended, nor what it was doing last.
#[test]
fn a_job_that_dies_gives_its_place_back() {
    under_both_with(&example("scripted_worker"), scripted::run, |config| config.listings = limits(1, 1), |host, _| {
        let jobs: Vec<Started> = (0..3).map(|_| Started::on(host, listing(Path::new(scripted::DIES)))).collect();
        for job in &jobs {
            assert!(matches!(job.end().end, JobEnd::WorkerDied { .. }));
        }
    });
}
