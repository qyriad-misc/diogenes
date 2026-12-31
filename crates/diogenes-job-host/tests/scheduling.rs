//! Which jobs run and which wait (0034; 0026 Deferred, "Starting hundreds
//! of jobs"), of jobs that are at work from their beginning to their end; `places.rs` has those that stand
//! still. With an engine that does what the test says, and in this process, which is what
//! both hosts have in common.

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::num::NonZeroU32;
use std::path::Path;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use diogenes_archive_model::{ArchiveOwnHeaders, EntrySelection};
use diogenes_job_host::{InProcessJobHost, JobHandle, JobHost, JobHostConfig, WorkerProcessJobHost};
use diogenes_job_model::{JobEnd, JobId, JobOutcome, JobProgressSnapshot, JobQueueReason, JobState};
use diogenes_job_proto::{ArchiveJobEnding, ArchiveJobFindings, ArchiveJobOutcome, JobArchiveHold, JobEvent, JobKind, JobObserver, JobSpec};

use processes::{Folder, Heard, LONG, Listener, events, until, worker};
use shared::{backend, chain, corpus, list_spec, wire};

/// Jobs that begin, and go on until they are let go.
#[derive(Debug, Default)]
struct Gate {
    jobs: Mutex<Jobs>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct Jobs {
    /// In the order they began.
    begun: Vec<u128>,
    let_go: Vec<u128>,
    everybody_may_go: bool,
    at_once: usize,
    most_at_once: usize,
}

impl Gate {
    fn pass(&self, job: JobId) {
        let mut jobs = self.jobs.lock().unwrap();
        jobs.begun.push(job.0);
        jobs.at_once += 1;
        jobs.most_at_once = jobs.most_at_once.max(jobs.at_once);
        let mut jobs = self.changed.wait_while(jobs, |jobs| !jobs.everybody_may_go && !jobs.let_go.contains(&job.0)).unwrap();
        jobs.at_once -= 1;
    }

    fn let_go(&self, job: u128) {
        self.jobs.lock().unwrap().let_go.push(job);
        self.changed.notify_all();
    }

    fn open(&self) {
        self.jobs.lock().unwrap().everybody_may_go = true;
        self.changed.notify_all();
    }

    fn begun(&self) -> Vec<u128> {
        self.jobs.lock().unwrap().begun.clone()
    }
}

fn gated(folder: &Folder, change: impl FnOnce(&mut JobHostConfig)) -> (InProcessJobHost, Arc<Gate>) {
    let gate = Arc::new(Gate::default());
    let mut config = folder.config(Path::new("no worker"));
    change(&mut config);
    let host = InProcessJobHost::running_with(
        {
            let gate = gate.clone();
            move |spec, _| {
                gate.pass(spec.id);
                ArchiveJobOutcome::completed(Default::default(), Default::default(), vec![], ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared })
            }
        },
        config,
    );
    (host, gate)
}

fn listing(id: u128) -> JobSpec {
    JobSpec { id: JobId(id), ..list_spec(Path::new("nowhere"), chain([], vec![])) }
}

fn extraction(id: u128, destination: &Path) -> JobSpec {
    let kind = JobKind::Extract { archive: wire(Path::new("nowhere")), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(destination) };
    JobSpec { kind, ..listing(id) }
}

fn queued(reason: JobQueueReason) -> JobEvent {
    JobEvent::StateChanged(JobState::Queued { reason })
}

#[test]
fn four_run_at_once_and_the_others_say_what_they_wait_for_and_come_in_order() {
    let folder = Folder::new();
    let (host, gate) = gated(&folder, |_| ());
    let jobs: Vec<_> = (0..20)
        .map(|id| {
            let (observer, heard) = Listener::new();
            (host.start(listing(id), observer), heard)
        })
        .collect();

    // The last to be told is the last in line.
    let mut told = Vec::new();
    while told.len() < 2 {
        if let Heard::Event(event) = jobs[19].1.recv_timeout(LONG).unwrap() {
            told.push(event);
        }
    }
    assert!(matches!(told[0], JobEvent::Hosted { .. }), "that comes first, whatever happens then: {told:?}");
    assert_eq!(told[1], queued(JobQueueReason::JobsAtOnce { limit: 4 }));
    until("four have begun", || gate.begun().len() == 4);

    gate.let_go(2);
    until("the next has begun", || gate.begun().len() == 5);
    assert_eq!(gate.begun()[4], 4);

    gate.open();
    jobs.iter().for_each(|(job, _)| assert!(matches!(job.wait().end, JobEnd::Reported(JobOutcome::Completed { .. }))));
    assert_eq!(gate.jobs.lock().unwrap().most_at_once, 4);
    assert!(events(&jobs[19].1).is_empty(), "each reason is told once, and where it runs");
    let queued_first = jobs[..4].iter().flat_map(|(_, heard)| events(heard)).filter(|event| matches!(event, JobEvent::StateChanged(_))).count();
    assert_eq!(queued_first, 0, "those that ran at once were never in line");
}

/// Two extractions into one folder take turns; a listing does not wait for them, and a caller
/// who knows its disk says so.
#[test]
fn one_job_writes_to_a_device_at_a_time_unless_the_caller_knows_better() {
    let folder = Folder::new();
    // Whatever this machine's disk is.
    let (host, gate) = gated(&folder, |config| config.believe_fast_devices = false);
    let (observer, heard) = Listener::new();
    let first = host.start(extraction(1, &folder.0), Listener::new().0);
    until("the first has begun", || gate.begun() == [1]);
    let second = host.start(extraction(2, &folder.join("not there yet")), observer);
    assert!(matches!(heard.recv_timeout(LONG).unwrap(), Heard::Event(JobEvent::Hosted { .. })));
    let Heard::Event(reason) = heard.recv_timeout(LONG).unwrap() else { panic!() };
    assert_eq!(reason, queued(JobQueueReason::JobsOnDestinationDevice { limit: 1 }));

    host.start(listing(3), Listener::new().0);
    until("the listing has begun", || gate.begun() == [1, 3]);
    gate.let_go(1);
    until("the second has its turn", || gate.begun() == [1, 3, 2]);
    gate.open();
    first.wait();
    second.wait();
    assert_eq!(folder.journals(), [""; 0]);

    let (host, gate) = gated(&folder, |config| config.jobs_on_a_slow_device = NonZeroU32::new(2).unwrap());
    let jobs = [4, 5].map(|id| host.start(extraction(id, &folder.0), Listener::new().0));
    until("both have begun", || gate.begun().len() == 2);
    gate.open();
    jobs.iter().for_each(|job| drop(job.wait()));
}

#[test]
fn a_job_that_is_cancelled_in_the_line_never_begins() {
    let folder = Folder::new();
    let (host, gate) = gated(&folder, |config| config.listings.at_work = NonZeroU32::MIN);
    host.start(listing(1), Listener::new().0);
    let waiting = host.start(listing(2), Listener::new().0);
    let last = host.start(listing(3), Listener::new().0);
    waiting.cancel();
    assert!(matches!(waiting.wait().end, JobEnd::Reported(JobOutcome::Cancelled { .. })), "while the first still runs");
    gate.open();
    last.wait();
    assert_eq!(gate.begun(), [1, 3]);
}

/// Panics as soon as it hears anything.
#[derive(Debug)]
struct PanickingObserver;

impl JobObserver for PanickingObserver {
    fn progress(&self, _: &JobProgressSnapshot) {}
    fn event(&self, _: &JobEvent) {
        panic!("the observer has a bug")
    }
    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
}

#[test]
fn an_observer_that_panics_in_the_line_holds_up_nobody_else() {
    let folder = Folder::new();
    let (host, gate) = gated(&folder, |config| config.listings.at_work = NonZeroU32::MIN);
    host.start(listing(1), Listener::new().0);
    let broken = host.start(listing(2), Arc::new(PanickingObserver));
    let last = host.start(listing(3), Listener::new().0);
    gate.open();
    broken.wait();
    last.wait();
}

/// Notes on which thread it is told, and where the journal goes that cannot be written.
#[derive(Debug)]
struct ThreadNotingObserver(Mutex<Sender<Option<String>>>);

impl JobObserver for ThreadNotingObserver {
    fn progress(&self, _: &JobProgressSnapshot) {}
    fn event(&self, _: &JobEvent) {
        self.0.lock().unwrap().send(std::thread::current().name().map(str::to_owned)).unwrap();
    }
    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
}

/// One gesture of a thousand files, on what stands for the UI thread. Nothing that can take
/// long is done there: no thread is started for a job, no process, nobody is told, and
/// no disk is asked.
///
/// The time is that of the middle one, so that what else runs on the machine
/// does not count, and the limit is what starting one process takes at best (0008 "What was
/// checked": 1.6 ms). Doing it there would fail this everywhere, whether or not the system can say
/// what it took from a thread (0026 item 5).
#[test]
fn starting_a_thousand_jobs_costs_the_calling_thread_next_to_nothing() {
    let folder = Folder::new();
    let (host, gate) = gated(&folder, |_| ());
    let (noted, threads) = channel();
    let observer = Arc::new(ThreadNotingObserver(Mutex::new(noted)));
    let mut specs: Vec<JobSpec> = (0..1000).map(|id| extraction(id, &folder.0)).collect();
    let mut costs = Vec::new();
    let mut jobs = Vec::new();
    let whole = Instant::now();
    for spec in specs.drain(..) {
        let before = Instant::now();
        let job = host.start(spec, observer.clone());
        costs.push(before.elapsed());
        jobs.push(job);
    }
    let whole = whole.elapsed();
    costs.sort();
    println!("a thousand jobs started in {whole:?}: {:?} for the middle one, {:?} for the slowest", costs[500], costs[999]);
    assert!(costs[500] < Duration::from_millis(1), "{:?}", costs[500]);

    gate.open();
    // Nobody is to be at work in the folder any more when it goes.
    jobs.iter().for_each(JobHandle::cancel);
    jobs.iter().for_each(|job| drop(job.wait()));
    let here = std::thread::current().name().map(str::to_owned);
    assert_ne!(threads.recv_timeout(LONG).unwrap(), here);
    assert!(gate.jobs.lock().unwrap().most_at_once <= 4);
}

/// The same with processes: there are never more than were allowed. Not of listings, of which one that
/// has everything and compares headers leaves its place to the next (0037 item 6).
#[test]
fn a_gesture_of_many_files_starts_a_few_processes_at_a_time() {
    let folder = Folder::new();
    let worker = folder.link(worker(), "one of many workers");
    let host = WorkerProcessJobHost::with(folder.config(&worker));
    let archive = corpus().join("zip/plain.zip");
    let kind = JobKind::Test { archive: wire(&archive), fingerprint: None, selection: EntrySelection::All };
    let jobs: Vec<JobHandle> = (0..100)
        .map(|id| host.start(JobSpec { id: JobId(id), kind: kind.clone(), ..list_spec(&archive, chain([backend("rust-zip")], vec![])) }, Listener::new().0))
        .collect();

    #[cfg(target_os = "linux")]
    let most = {
        let running = || {
            let processes = std::fs::read_dir("/proc").unwrap();
            processes.filter_map(|process| std::fs::read_link(process.ok()?.path().join("exe")).ok()).filter(|running| *running == worker).count()
        };
        let mut most = 0;
        let (ended, has_ended) = channel();
        let waiting = std::thread::spawn(move || {
            jobs.iter().for_each(|job| assert!(matches!(job.wait().end, JobEnd::Reported(JobOutcome::Completed { .. }))));
            ended.send(()).unwrap();
        });
        while has_ended.try_recv().is_err() && !waiting.is_finished() {
            most = most.max(running());
        }
        waiting.join().unwrap();
        most
    };
    #[cfg(target_os = "linux")]
    assert!((1..=4).contains(&most), "{most} at once");
    #[cfg(not(target_os = "linux"))]
    jobs.iter().for_each(|job| assert!(matches!(job.wait().end, JobEnd::Reported(JobOutcome::Completed { .. }))));
}
