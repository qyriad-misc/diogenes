//! A job is the same job whichever host runs it (0008 §1.3): "same `JobSpec` and fixture ⇒
//! same discrete-event sequence", and the same files afterwards.
//!
//! Every job here runs twice, once in this process and once in a worker, with the same
//! specification to the last bit and in the same place, which is made anew in between. So
//! nothing has to be translated before the two are compared, and a path or a number that
//! differs is a difference.
//!
//! # What may differ, and why
//!
//! All of it is in [`WhatWasSaid::of`] and [`Place::looks`], and nowhere else:
//!
//! - **`Hosted`**, which says which host it was. It is looked at by itself: one, the first event.
//! - **`Progress`**, of which only the latest counts (0008 §3), so how many arrive is a matter
//!   of time. The last one's amounts have to be the same; its speed is a clock's.
//! - **Where one batch of a listing ends and the next begins**: after 4096 entries or 50 ms.
//! - **The order of what is said about single entries by a job with several threads**, in the
//!   account at its end as well, which
//!   differs between two runs under one host as well. Every extraction is done once more by
//!   one thread, and then the order counts.
//! - **What the disk has room for**, which others change all the time.
//! - **How far a job had come** that is cancelled in the middle of an entry; and whether one that is
//!   resumed says that it is planning, which it may have done by the time it is asked.
//! - **The time of a file that the job itself has just made**, on disk. The engine sets none. Of
//!   every other file the time counts, and in a question it is the archive's.
//!
//! `Queued` may *not* differ: which jobs wait is decided in one place for both hosts (0008
//! amendment 37). `Stalled` is a clock's, and no job here is given the time to stall.

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[path = "scripted/engine.rs"]
mod scripted;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use diogenes_archive_model::{ArchiveOwnHeaders, BackendChoice, EntryPredicate, EntryRecord, EntryRef, EntrySelection, OwnHeaderComparisonEnd};
use diogenes_job_engine as the_real_engine;
use diogenes_job_engine::JobLink;
use diogenes_job_host::{InProcessJobHost, JobClassLimits, JobHandle, JobHost, JobHostConfig, WorkerProcessJobHost};
use diogenes_job_model::{
    JobAccount, JobAccountCause, JobAmount, JobConflictChoice, JobConflictPolicy, JobDoubt, JobEnd, JobIsolation, JobIsolationReason, JobOutcome,
    JobPassword, JobProgressSnapshot, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute, JobPromptScope, JobQueueReason,
    JobState, JobTypedName, JobUnlistedFolderLimit, JobWireOsString, JobWorkerExit,
};
use diogenes_job_proto::{
    ArchiveJobEnd, ArchiveJobEnding, ArchiveJobOutcome, ArchiveJobReport, JobArchiveHold, JobDiagnostic, JobError, JobEvent, JobKind, JobObserver, JobPipelineShape,
    JobSpec, JobTuning,
};

use processes::{Folder, Heard, LONG, Listener, example, names_in, one_large_entry, until, worker, zip};
use shared::{backend, chain, corpus, list_spec, listed, wire};

// ---- the two hosts --------------------------------------------------------------------------

#[derive(Debug)]
struct BothHosts {
    folder: Folder,
    in_process: InProcessJobHost,
    worker: WorkerProcessJobHost,
}

impl BothHosts {
    fn new() -> Self {
        Self::with(worker(), diogenes_job_engine::run_job, NonZeroU32::new(4).unwrap())
    }

    /// For one job that is to wait in the queue. A second might wait for the first by itself, whose
    /// place is free only a moment after its end was told.
    fn for_one_that_waits() -> Self {
        Self::with(worker(), diogenes_job_engine::run_job, NonZeroU32::MIN)
    }

    /// With the scripts of `tests/scripted/engine.rs` in the engine's place.
    fn scripted() -> Self {
        Self::with(&example("scripted_worker"), scripted::run, NonZeroU32::new(4).unwrap())
    }

    fn with(worker: &Path, run: fn(JobSpec, &mut dyn JobLink) -> ArchiveJobOutcome, at_once: NonZeroU32) -> Self {
        let folder = Folder::new();
        let other_jobs = JobClassLimits { at_work: at_once, unfinished: at_once };
        let config = JobHostConfig { other_jobs, jobs_on_a_slow_device: at_once, ..folder.config(worker) };
        Self { in_process: InProcessJobHost::running_with(run, config.clone()), worker: WorkerProcessJobHost::with(config), folder }
    }

    /// Runs `job` under each, and fails at the first difference. What it gives back is therefore
    /// what either of them said.
    fn same(&self, job: &Job<'_>) -> Ran {
        let place = Place(self.folder.join("place"));
        let [here, there] = [JobIsolation::InProcess, JobIsolation::WorkerProcess].map(|isolation| {
            place.make(job.with);
            let begun = SystemTime::now();
            let heard = match isolation {
                JobIsolation::InProcess => job.run(&self.in_process),
                JobIsolation::WorkerProcess => job.run(&self.worker),
            };
            let looks = place.looks(begun);
            assert_eq!(self.folder.journals(), [""; 0], "{}, {isolation:?}: a journal is left", job.name);
            Ran { said: WhatWasSaid::of(heard, isolation, job), looks }
        });

        const HERE_AND_THERE: &str = "in the app (left) and in a worker (right)";
        let name = &job.name;
        for (number, (here, there)) in here.said.events.iter().zip(&there.said.events).enumerate() {
            assert_eq!(here, there, "{name}: event {number}, {HERE_AND_THERE}");
        }
        assert_eq!(here.said, there.said, "{name}: what was said, {HERE_AND_THERE}");
        for path in here.looks.keys().chain(there.looks.keys()) {
            assert_eq!(here.looks.get(path), there.looks.get(path), "{name}: {}, {HERE_AND_THERE}", path.display());
        }
        here
    }
}

#[derive(Debug)]
struct Ran {
    said: WhatWasSaid,
    looks: BTreeMap<PathBuf, Looks>,
}

impl Ran {
    fn outcome(&self) -> &JobOutcome {
        let JobEnd::Reported(outcome) = &self.said.end.end else { panic!("{:?}", self.said.end) };
        outcome
    }

    /// Why it failed, if it did.
    fn error(&self) -> Option<&JobError> {
        match &self.said.end.archive {
            Some(ArchiveJobEnding::Reported(archive)) => archive.error.as_ref(),
            Some(ArchiveJobEnding::WorkerDied { .. }) | None => None,
        }
    }

    /// Committed, and left out, of a job that went to its end.
    fn counts(&self) -> (u64, u64) {
        let JobOutcome::Completed { committed, .. } = self.outcome() else { panic!("{:?}", self.said.end) };
        (committed.entries, committed.entries_left_out)
    }

    /// Of a job that went to its end: how many of each cause.
    fn causes(&self) -> Vec<(JobAccountCause, u64)> {
        let JobOutcome::Completed { account, .. } = self.outcome() else { panic!("{:?}", self.said.end) };
        account.parts().iter().map(|part| (part.cause, part.count)).collect()
    }

    fn states(&self) -> Vec<&JobState> {
        self.said.events.iter().filter_map(|event| if let JobEvent::StateChanged(state) = event { Some(state) } else { None }).collect()
    }

    fn questions(&self) -> Vec<&JobPromptQuestion> {
        self.said.events.iter().filter_map(|event| if let JobEvent::PromptRaised(prompt) = event { Some(&prompt.question) } else { None }).collect()
    }

    /// What is in a file of the destination.
    fn text(&self, name: &str) -> Option<&str> {
        self.looks.get(&Path::new("destination").join(name)).map(|looks| match &looks.is {
            Is::File(bytes) => std::str::from_utf8(bytes).unwrap(),
            other => panic!("{name}: {other:?}"),
        })
    }
}

// ---- a job, and what a person does about it --------------------------------------------------

struct Job<'j> {
    name: String,
    spec: JobSpec,
    /// What the destination has in it before, by name.
    with: &'j [(&'j str, &'j str)],
    in_the_queue: InTheQueue,
    /// Called with everything that is heard, on the thread that waits for the job.
    person: &'j (dyn Fn(&Heard, &JobHandle) + 'j),
    /// Whether what is said about single entries is said by one thread.
    is_in_order: bool,
    /// Whether it is known how far the job had come when it ended.
    is_as_far: bool,
    /// Whether it is known what the job had said when it was resumed.
    is_resumed_in_order: bool,
}

impl fmt::Debug for Job<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { name, spec, with, .. } = self;
        f.debug_struct("Job").field("name", name).field("spec", spec).field("with", with).finish_non_exhaustive()
    }
}

/// What a job is told while another is in front of it, so that it is known when it hears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InTheQueue {
    /// Nobody is in front of it.
    Nothing,
    ToPause,
    /// And it ends there.
    ToStop,
}

impl<'j> Job<'j> {
    fn new(name: impl Into<String>, spec: JobSpec) -> Self {
        // A disk that is slow today is no difference.
        let tuning = JobTuning {
            stall_after: Duration::from_secs(3600),
            cancel_grace: LONG,
            progress_cadence: Duration::from_millis(10),
            ..JobTuning::default()
        };
        Self { name: name.into(), spec: JobSpec { tuning, ..spec }, with: &[], in_the_queue: InTheQueue::Nothing, person: &|_, _| (), is_in_order: true, is_as_far: true, is_resumed_in_order: true }
    }

    fn run(&self, host: &dyn JobHost) -> WhatWasHeard {
        let in_front = (self.in_the_queue != InTheQueue::Nothing).then(|| InFront::start(host));
        let (observer, heard) = Listener::new();
        let handle = host.start(self.spec.clone(), observer);
        let hear = || heard.recv_timeout(LONG).ok();
        let mut in_line = Vec::new();
        if in_front.is_some() {
            while !matches!(in_line.last(), Some(Heard::Event(JobEvent::StateChanged(JobState::Queued { .. })))) {
                in_line.push(hear().unwrap_or_else(|| panic!("{}: it does not wait: {in_line:?}", self.name)));
            }
        }
        match self.in_the_queue {
            InTheQueue::Nothing => {}
            InTheQueue::ToPause => handle.pause(),
            InTheQueue::ToStop => {
                handle.cancel();
                handle.wait();
            }
        }
        drop(in_front);

        let mut in_line = in_line.into_iter();
        let (mut events, mut last_progress) = (Vec::new(), None);
        loop {
            let next = in_line.next().or_else(hear).unwrap_or_else(|| panic!("{}: nothing more is heard after {:#?}", self.name, events.last()));
            (self.person)(&next, &handle);
            match next {
                Heard::Event(event) => events.push(event),
                Heard::Progress(snapshot) => last_progress = Some(snapshot),
                Heard::Ended(end) => {
                    assert_eq!(handle.wait(), end);
                    return WhatWasHeard { events, last_progress, end };
                }
            }
        }
    }
}

#[derive(Debug)]
struct WhatWasHeard {
    events: Vec<JobEvent>,
    last_progress: Option<JobProgressSnapshot>,
    end: ArchiveJobEnd,
}

/// A job that is at work until this is dropped.
#[derive(Debug)]
struct InFront {
    job: JobHandle,
    let_go: Option<Sender<()>>,
}

impl InFront {
    fn start(host: &dyn JobHost) -> Self {
        /// Holds its job up where it is told that it runs.
        #[derive(Debug)]
        struct HoldsUp(Mutex<(Sender<()>, Receiver<()>)>);
        impl JobObserver for HoldsUp {
            fn progress(&self, _: &JobProgressSnapshot) {}
            fn event(&self, _: &JobEvent) {
                let held = self.0.lock().unwrap();
                let _ = held.0.send(());
                let _ = held.1.recv();
            }
            fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
        }
        let ((is_here, here), (let_go, held)) = (channel(), channel());
        let nowhere = list_spec(Path::new("nowhere"), chain([], vec![]));
        // Of the class of the jobs that wait behind it.
        let kind = JobKind::Test { archive: wire(Path::new("nowhere")), fingerprint: None, selection: EntrySelection::All };
        let job = host.start(JobSpec { id: diogenes_job_model::JobId(1), kind, isolation: Some(JobIsolation::InProcess), ..nowhere }, Arc::new(HoldsUp(Mutex::new((is_here, held)))));
        here.recv_timeout(LONG).unwrap();
        Self { job, let_go: Some(let_go) }
    }
}

impl Drop for InFront {
    fn drop(&mut self) {
        self.let_go.take();
        self.job.wait();
    }
}

// ---- what was said -------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
struct WhatWasSaid {
    events: Vec<JobEvent>,
    end: ArchiveJobEnd,
    /// Entries and bytes, of the last progress. `None` if there was none, or if nobody can know.
    amounts: Option<(JobAmount, JobAmount)>,
}

impl WhatWasSaid {
    fn of(heard: WhatWasHeard, isolation: JobIsolation, job: &Job<'_>) -> Self {
        let WhatWasHeard { events, last_progress, mut end } = heard;
        let mut events = events.into_iter();
        let hosted = JobEvent::Hosted { isolation, reason: JobIsolationReason::DefaultPolicy };
        assert_eq!(events.next(), Some(hosted), "{}: first it is said where the job runs", job.name);

        let mut kept: Vec<JobEvent> = Vec::new();
        for mut event in events {
            forget_what_is_free(&mut event);
            assert!(!matches!(event, JobEvent::Hosted { .. } | JobEvent::Progress(_)), "{}: {event:?}", job.name);
            match (event, kept.last_mut()) {
                (JobEvent::StateChanged(JobState::Planning), _) if !job.is_resumed_in_order => {}
                (JobEvent::Entries(more), Some(JobEvent::Entries(batch))) => batch.extend(more),
                // How often it is said is a matter of time, as a batch's size is.
                (JobEvent::OwnHeaders { compared: total, differ: more }, Some(JobEvent::OwnHeaders { compared, differ })) => {
                    *compared = total;
                    differ.extend(more);
                }
                (event, _) => kept.push(event),
            }
        }

        if !job.is_in_order {
            for some in kept.chunk_by_mut(|one, next| [one, next].iter().all(|event| matches!(event, JobEvent::Diagnostic(what) if is_about_an_entry(what)))) {
                some.sort_by_cached_key(|event| format!("{event:?}"));
            }
            for outcome in kept.iter_mut().filter_map(|event| if let JobEvent::Finished(outcome) = event { Some(outcome) } else { None }) {
                sort_what_is_about_entries(&mut outcome.outcome, &mut outcome.archive);
            }
            if let ArchiveJobEnd { end: JobEnd::Reported(outcome), archive: Some(ArchiveJobEnding::Reported(archive)) } = &mut end {
                sort_what_is_about_entries(outcome, archive);
            }
        }
        if let ArchiveJobEnd { end: JobEnd::Reported(outcome), archive: Some(ArchiveJobEnding::Reported(archive)) } = &mut end {
            forget_what_is_free_in(outcome, archive);
        }
        Self { events: kept, end, amounts: last_progress.filter(|_| job.is_as_far).map(|last| (last.entries, last.bytes)) }
    }
}

/// Only that it is known, where it is.
fn forget_what_is_free(event: &mut JobEvent) {
    match event {
        JobEvent::PromptRaised(JobPrompt { question: JobPromptQuestion::GoAhead { doubt: JobDoubt::NotEnoughRoom { free_files, free_bytes, .. } }, .. }) => {
            [free_files, free_bytes].into_iter().flatten().for_each(|free| *free = 0);
        }
        JobEvent::Finished(ArchiveJobOutcome { outcome, archive }) => forget_what_is_free_in(outcome, archive),
        _ => {}
    }
}

/// In the cause, and in the words that are made from it: between two jobs somebody else writes to the disk.
fn forget_what_is_free_in(outcome: &mut JobOutcome, archive: &mut ArchiveJobReport) {
    let (JobOutcome::Failed { failure, .. }, Some(error)) = (outcome, &mut archive.error) else { return };
    assert_eq!(*failure, error.failure(), "the words are those of the cause");
    if let JobError::NotEnoughRoom { free_files, free_bytes, .. } = error {
        [free_files, free_bytes].into_iter().flatten().for_each(|free| *free = 0);
    }
    *failure = error.failure();
}

fn sort_what_is_about_entries(outcome: &mut JobOutcome, archive: &mut ArchiveJobReport) {
    if let JobOutcome::Completed { account, .. } = outcome {
        let mut parts = account.parts().to_vec();
        parts.iter_mut().for_each(|part| part.named.sort_by_cached_key(|item| format!("{item:?}")));
        *account = JobAccount::of(parts);
        for some in archive.diagnostics.chunk_by_mut(|one, next| is_about_an_entry(one) && is_about_an_entry(next)) {
            some.sort_by_cached_key(|what| format!("{what:?}"));
        }
    }
}

fn is_about_an_entry(diagnostic: &JobDiagnostic) -> bool {
    matches!(
        diagnostic,
        JobDiagnostic::ConflictSkipped { .. } | JobDiagnostic::EntryFailed { .. } | JobDiagnostic::DestinationNameChanged { .. } | JobDiagnostic::ApplierResult { .. }
    )
}

// ---- what is on disk -------------------------------------------------------------------------

/// Everything a job is given to change, and what is beside it.
#[derive(Debug)]
struct Place(PathBuf);

/// Of a file that nobody has touched.
const LONG_AGO: Duration = Duration::from_secs(1_000_000_000);

impl Place {
    fn make(&self, with: &[(&str, &str)]) {
        // Windows may still have a file of the last job's open, for its scanner.
        until("the place is free", || !self.0.exists() || fs::remove_dir_all(&self.0).is_ok());
        let theirs = [("beside/theirs.txt", "beside"), ("theirs.txt", "above"), ("destination/mine.txt", "mine")];
        let within = with.iter().map(|(name, text)| (format!("destination/{name}"), *text));
        for (name, text) in theirs.map(|(name, text)| (name.to_owned(), text)).into_iter().chain(within) {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            File::options().write(true).open(&path).unwrap().set_modified(SystemTime::UNIX_EPOCH + LONG_AGO).unwrap();
        }
        // What is replaced is a stranger's if it is older than what the job has made, by the disk's clock, and that goes in steps (0070).
        thread::sleep(Duration::from_millis(50));
    }

    fn looks(&self, begun: SystemTime) -> BTreeMap<PathBuf, Looks> {
        let mut found = BTreeMap::new();
        let mut folders = vec![self.0.clone()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let metadata = path.symlink_metadata().unwrap();
                let is = if metadata.is_symlink() {
                    Is::Link(fs::read_link(&path).unwrap())
                } else if metadata.is_dir() {
                    folders.push(path.clone());
                    Is::Folder
                } else {
                    Is::File(fs::read(&path).unwrap())
                };
                // A folder's time is that of the last name in it, which is the job's; a link's is
                // its making. A clock that ticks slowly may put a new file a little before.
                let modified = metadata.modified().unwrap();
                let is_theirs = metadata.is_file() && modified < begun - Duration::from_secs(2);
                let modified = is_theirs.then_some(modified);
                found.insert(path.strip_prefix(&self.0).unwrap().to_owned(), Looks { is, permits: permits(&metadata), modified });
            }
        }
        found
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Looks {
    is: Is,
    /// All that the engine sets of a file beside what is in it, and what the system adds: the
    /// mode and the number of names, or the attributes on Windows.
    permits: String,
    /// `None`: it was made or changed since the job began.
    modified: Option<SystemTime>,
}

#[derive(PartialEq, Eq)]
enum Is {
    File(Vec<u8>),
    Folder,
    Link(PathBuf),
}

impl std::fmt::Debug for Is {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File(bytes) => write!(f, "a file of {} bytes: {:?}", bytes.len(), bytes[..bytes.len().min(200)].escape_ascii().to_string()),
            Self::Folder => write!(f, "a folder"),
            Self::Link(target) => write!(f, "a link to {}", target.display()),
        }
    }
}

#[cfg(unix)]
fn permits(metadata: &fs::Metadata) -> String {
    use std::os::unix::fs::MetadataExt as _;
    let names = if metadata.is_dir() { 0 } else { metadata.nlink() };
    format!("mode {:o}, owner {}:{}, {names} names", metadata.mode(), metadata.uid(), metadata.gid())
}

#[cfg(windows)]
fn permits(metadata: &fs::Metadata) -> String {
    use std::os::windows::fs::MetadataExt as _;
    format!("attributes {:#x}", metadata.file_attributes())
}

// ---- specifications ----------------------------------------------------------------------------

fn list(archive: &Path) -> JobSpec {
    list_spec(archive, chain([backend("rust-zip")], vec![]))
}

impl BothHosts {
    fn extract(&self, archive: &Path) -> JobSpec {
        let kind = JobKind::Extract {
            archive: wire(archive),
            fingerprint: None,
            held_to: JobArchiveHold::NoDocument,
            selection: EntrySelection::All,
            destination: wire(&self.folder.join("place").join("destination")),
        };
        JobSpec { kind, ..list(archive) }
    }

    /// The entries of a listing and nothing else, as the app asks for them: of the archive as
    /// it was, by the backend that listed it.
    fn extract_listed(&self, archive: &Path, listing: &Ran, wanted: impl Fn(&EntryRecord) -> bool) -> JobSpec {
        let seal = listed(&listing.said.events).unwrap().seal.clone();
        let mut spec = self.extract(archive);
        let JobKind::Extract { fingerprint, selection, .. } = &mut spec.kind else { unreachable!() };
        *fingerprint = Some(seal.archive.clone());
        *selection = EntrySelection::Refs(records(listing).filter(|record| wanted(record)).map(|record| EntryRef { ordinal: record.ordinal, check: record.check.clone() }).collect());
        spec.backend = BackendChoice::Pinned { seal, hand_off: None, exclusions: vec![] };
        spec
    }
}

fn records(listing: &Ran) -> impl Iterator<Item = &EntryRecord> {
    listing.said.events.iter().filter_map(|event| if let JobEvent::Entries(records) = event { Some(records) } else { None }).flatten()
}

/// One entry after the other, so that everything is said in one order.
fn by_one_thread(mut spec: JobSpec) -> JobSpec {
    spec.plan_overrides.shape = Some(JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 });
    spec
}

fn asking(spec: JobSpec) -> JobSpec {
    JobSpec { prompts: JobPromptRoute::Interactive, ..spec }
}

/// As planned, and by one thread.
fn both_ways<'j>(name: &str, spec: JobSpec) -> [Job<'j>; 2] {
    [Job { is_in_order: false, ..Job::new(name, spec.clone()) }, Job::new(format!("{name}, by one thread"), by_one_thread(spec))]
}

// ---- the jobs -----------------------------------------------------------------------------------

/// Listed, tested, extracted whole and extracted in part, each archive of the corpus: damaged
/// ones, ones that are no archives, and those that were made to get out of their destination.
#[test]
fn every_archive_of_the_corpus_is_the_same_job_under_both_hosts() {
    let hosts = BothHosts::new();
    let (mut listed, mut refused, mut whole, mut in_part, mut renamed) = (0, 0, 0, 0, 0);
    let mut causes = BTreeSet::new();
    for folder in ["zip", "tar", "escape"] {
        for name in names_in(&corpus().join(folder)).iter().filter(|name| name.ends_with(".zip") || name.ends_with(".tar")) {
            let archive = corpus().join(folder).join(name);
            let listing = hosts.same(&Job::new(format!("list {name}"), list(&archive)));
            let JobKind::Extract { archive: named, .. } = hosts.extract(&archive).kind else { unreachable!() };
            let test = JobKind::Test { archive: named, fingerprint: None, selection: EntrySelection::All };
            both_ways(&format!("test {name}"), JobSpec { kind: test, ..list(&archive) }).iter().for_each(|job| drop(hosts.same(job)));
            for job in both_ways(&format!("extract {name}"), hosts.extract(&archive)) {
                let ran = hosts.same(&job);
                assert_eq!((ran.text("mine.txt"), ran.looks.contains_key(Path::new("theirs.txt"))), (Some("mine"), true));
                if matches!(ran.outcome(), JobOutcome::Completed { .. }) {
                    causes.extend(ran.causes().into_iter().map(|(cause, _)| cause));
                }
                match ran.outcome() {
                    JobOutcome::Completed { committed, .. } if committed.entries_left_out == 0 => whole += 1,
                    JobOutcome::Completed { .. } => in_part += 1,
                    _ => refused += 1,
                }
                renamed += ran.said.events.iter().filter(|event| matches!(event, JobEvent::Diagnostic(JobDiagnostic::DestinationNameChanged { .. }))).count();
            }
            if matches!(listing.outcome(), JobOutcome::Completed { .. }) {
                listed += 1;
                let spec = hosts.extract_listed(&archive, &listing, |record| record.ordinal % 2 == 0);
                both_ways(&format!("extract every other entry of {name}"), spec).iter().for_each(|job| drop(hosts.same(job)));
            }
        }
    }
    // Two hosts that both do nothing are the same, too.
    println!("{listed} archives listed; {whole} extractions of everything, {in_part} of a part, {refused} refused, {renamed} names changed; told of {causes:?}");
    // The others have a job of their own below, or in the engine's tests.
    assert!(causes.is_superset(&BTreeSet::from([JobAccountCause::Damaged, JobAccountCause::NotSupported, JobAccountCause::NoPlaceForIt])), "{causes:?}");
    assert!(listed > 40 && whole > 20 && in_part > 20 && refused > 10 && renamed > 0);
}

/// 0037 item 3: entries, that they are all, and then what their own headers say. And a remark is
/// told by its number.
#[test]
fn a_listing_is_complete_before_anything_is_said_of_own_headers() {
    let hosts = BothHosts::new();
    for (name, differ, end) in [
        ("cdlh.zip", vec![0], OwnHeaderComparisonEnd::Finished),
        ("header-outside.zip", vec![0, 1], OwnHeaderComparisonEnd::Finished),
        ("headers-longer-than-file.zip", vec![], OwnHeaderComparisonEnd::LongerThanTheFile),
    ] {
        let ran = hosts.same(&Job::new(name, list(&corpus().join("zip").join(name))));
        let events = &ran.said.events;
        let [.., JobEvent::Entries(_), JobEvent::Listed(_), JobEvent::OwnHeaders { compared, differ: found }, JobEvent::Finished(ArchiveJobOutcome { outcome: JobOutcome::Completed { .. }, archive })] = &events[..] else {
            panic!("{name}: {events:#?}")
        };
        assert_eq!(found.iter().map(|remark| remark.ordinal).collect::<Vec<_>>(), differ, "{name}");
        assert!(matches!(&archive.own_headers, ArchiveOwnHeaders::Compared { entries, end: found, .. } if entries == compared && *found == end), "{name}: {archive:?}");
    }
}

#[test]
fn a_selection_is() {
    let hosts = BothHosts::new();
    let archive = corpus().join("zip/plain.zip");
    let listing = hosts.same(&Job::new("list", list(&archive)));
    let of_one = hosts.extract_listed(&archive, &listing, |record| record.metadata.path.decoded == "folder/stored.txt");
    let mut by_glob = of_one.clone();
    let JobKind::Extract { selection, .. } = &mut by_glob.kind else { unreachable!() };
    *selection = EntrySelection::Predicate(EntryPredicate { globs: vec!["folder/*".to_owned()] });
    for job in [("by number", of_one), ("by name", by_glob)].into_iter().flat_map(|(name, spec)| both_ways(name, spec)) {
        let ran = hosts.same(&job);
        assert!(ran.text("folder/stored.txt").is_some_and(|text| !text.is_empty()), "{}: {ran:#?}", job.name);
        assert_eq!(ran.text("deflated.txt"), None, "{}", job.name);
    }
}

const TAKEN: &[(&str, &str)] = &[("deflated.txt", "was here before"), ("folder/stored.txt", "and so was this")];

/// Of `plain.zip`, where the two names are [`TAKEN`]: what is under each afterwards.
fn texts(ran: &Ran) -> [Option<&str>; 4] {
    ["deflated.txt", "deflated (2).txt", "folder/stored.txt", "folder/stored (2).txt"].map(|name| ran.text(name))
}

const NEW: [&str; 2] = ["deflated\n", "stored\n"];

#[test]
fn a_name_that_is_taken_is_dealt_with_alike_by_every_standing_policy() {
    use JobConflictPolicy::{Ask, KeepBoth, Overwrite, Skip};

    let hosts = BothHosts::new();
    let [old_one, old_two] = [TAKEN[0].1, TAKEN[1].1];
    let [new_one, new_two] = NEW;
    for (conflicts, left) in [
        (Skip, [Some(old_one), None, Some(old_two), None]),
        (Overwrite, [Some(new_one), None, Some(new_two), None]),
        (KeepBoth, [Some(old_one), Some(new_one), Some(old_two), Some(new_two)]),
        // Nobody is there to be asked.
        (Ask, [Some(old_one), None, Some(old_two), None]),
    ] {
        let spec = JobSpec { conflicts, ..hosts.extract(&corpus().join("zip/plain.zip")) };
        for job in both_ways(&format!("{conflicts:?}"), spec) {
            let ran = hosts.same(&Job { with: TAKEN, ..job });
            assert_eq!(texts(&ran), left, "{conflicts:?}");
            let said = ran.said.events.iter().filter(|event| matches!(event, JobEvent::Diagnostic(JobDiagnostic::ConflictSkipped { .. })));
            assert_eq!(said.count(), if conflicts == Ask { 2 } else { 0 }, "{conflicts:?}");
            let told = match conflicts {
                Skip => vec![(JobAccountCause::KeptExistingAsChosen, 2)],
                Overwrite | KeepBoth => vec![],
                Ask => vec![(JobAccountCause::TakenAndNobodyAsked, 2)],
            };
            assert_eq!(ran.causes(), told, "{conflicts:?}");
        }
    }
}

/// Whether the job waits for an answer, and for nothing else any more. Whoever answers before
/// that races the job, under either host.
fn is_parked(heard: &Heard) -> Option<JobPromptId> {
    match heard {
        Heard::Event(JobEvent::StateChanged(JobState::AwaitingDecision { prompts })) => Some(prompts[0]),
        _ => None,
    }
}

fn overwrites(scope: JobPromptScope) -> JobPromptAnswer {
    JobPromptAnswer::Conflict { choice: JobConflictChoice::Overwrite, scope }
}

#[test]
fn a_name_that_is_taken_is_asked_about_alike() {
    let hosts = BothHosts::new();
    let [old_one, old_two] = [TAKEN[0].1, TAKEN[1].1];
    let [new_one, new_two] = NEW;
    let (old, new) = ([Some(old_one), None, Some(old_two), None], [Some(new_one), None, Some(new_two), None]);
    let typed = |name: &str| JobPromptAnswer::KeepBothAs { name: JobTypedName(name.to_owned()) };
    let (replace, dismissed) = (overwrites(JobPromptScope::ThisOne), JobPromptAnswer::Dismissed);
    let nothing_typed: [(&str, Option<&str>); 3] = [("typed.txt", None), ("folder/typed.txt", None), ("mine.txt", Some("mine"))];
    let too_long = "x".repeat(300);
    // The stored one comes first in the archive. An answer for each question; and what is left
    // under the two names, and under those that were typed.
    for (answers, left, left_as_typed) in [
        (vec![replace.clone(); 2], new, nothing_typed),
        (vec![overwrites(JobPromptScope::AllOfThisKind)], new, nothing_typed),
        (vec![dismissed.clone(); 2], old, nothing_typed),
        // Used as it was typed.
        (vec![typed("typed.txt"); 2], old, [("typed.txt", Some(new_one)), ("folder/typed.txt", Some(new_two)), ("mine.txt", Some("mine"))]),
        // Refused, by the rules and by the disk, and the question put again.
        (
            vec![typed(""), typed("../typed.txt"), typed("a\0b"), typed(&too_long), typed("typed.txt"), dismissed.clone()],
            old,
            [("typed.txt", None), ("folder/typed.txt", Some(new_two)), ("mine.txt", Some("mine"))],
        ),
        // Taken, and that file replaced.
        (vec![dismissed.clone(), typed("mine.txt"), replace.clone()], old, [("typed.txt", None), ("folder/typed.txt", None), ("mine.txt", Some(new_one))]),
    ] {
        let person = |heard: &Heard, job: &JobHandle| {
            if let Some(JobPromptId(number)) = is_parked(heard) {
                job.answer(JobPromptId(number), answers[number as usize - 1].clone());
            }
        };
        let spec = by_one_thread(asking(hosts.extract(&corpus().join("zip/plain.zip"))));
        let ran = hosts.same(&Job { with: TAKEN, person: &person, ..Job::new(format!("{answers:?}"), spec) });
        assert_eq!((ran.questions().len(), texts(&ran)), (answers.len(), left), "{answers:?}");
        assert_eq!(left_as_typed.map(|(name, _)| ran.text(name)), left_as_typed.map(|(_, text)| text), "{answers:?}");

        // What was refused comes back as it was typed, and with the reason, over both ways to the app.
        let is_refused = |name: &JobTypedName| !["typed.txt", "mine.txt"].contains(&&*name.0);
        let typed_in_vain: Vec<_> = answers.iter().filter_map(|answer| if let JobPromptAnswer::KeepBothAs { name } = answer { Some(name) } else { None }).filter(|name| is_refused(name)).collect();
        let refused = ran.questions().into_iter().filter_map(|question| if let JobPromptQuestion::Conflict { refused, .. } = question { refused.as_ref() } else { None });
        assert_eq!(refused.map(|refused| &refused.typed).collect::<Vec<_>>(), typed_in_vain, "{answers:?}");
    }
}

/// 0036 section 4: the two doubts, by a person who agrees, who leaves, and where nobody is.
#[test]
fn whether_to_go_ahead_is_asked_and_refused_alike() {
    let hosts = BothHosts::new();
    let archives: [(&str, Vec<zip::Entry>); 2] = [
        ("many folders", vec![zip::Entry::file("a/b/c/d/e/f", "deep"), zip::Entry::file("g", "flat")]),
        // Eight terabytes, by what it says.
        ("no room", (0..2000).map(|number| zip::Entry { size: 0xffff_fff0, method: zip::DEFLATE, ..zip::Entry::file(format!("big/{number}"), "") }).collect()),
    ];
    for (name, entries) in archives {
        let archive = hosts.folder.join(&format!("{name}.zip"));
        fs::write(&archive, zip::Zip::of(entries).bytes()).unwrap();
        let few = |mut job: Job<'static>| {
            job.spec.tuning.unlisted_folders = JobUnlistedFolderLimit::AtMost { always: 3, for_each_entry: 1 };
            job
        };
        let is_the_doubt = |question: &JobPromptQuestion| match question {
            JobPromptQuestion::GoAhead { doubt: JobDoubt::ManyUnlistedFolders { entries: 2, folders: 5, is_all: true } } => name == "many folders",
            JobPromptQuestion::GoAhead { doubt: JobDoubt::NotEnoughRoom { files: 2000, folders: 1, bytes: Some(_), free_bytes: Some(_), .. } } => name == "no room",
            _ => false,
        };
        let is_the_error = |error: &JobError| match error {
            JobError::MakesTooManyFolders { entries: 2, folders: 5, is_all: true, .. } => name == "many folders",
            JobError::NotEnoughRoom { .. } => name == "no room",
            _ => false,
        };

        let ran = hosts.same(&few(Job::new(format!("{name}, unattended"), hosts.extract(&archive))));
        assert!(matches!((ran.outcome(), ran.error()), (JobOutcome::Failed { .. }, Some(error)) if is_the_error(error)), "{name}: {:?}", ran.said.end);
        assert_eq!((ran.questions().len(), ran.looks.len()), (0, 5), "{name}: the destination is as it was");

        for answer in [None, Some(JobPromptAnswer::Dismissed), Some(JobPromptAnswer::GoAhead)] {
            // What says that it is so large is not.
            if answer == Some(JobPromptAnswer::GoAhead) && name == "no room" {
                continue;
            }
            let person = |heard: &Heard, job: &JobHandle| {
                if let Some(prompt) = is_parked(heard) {
                    match &answer {
                        Some(answer) => job.answer(prompt, answer.clone()),
                        None => job.cancel(),
                    }
                }
            };
            let job = few(Job::new(format!("{name}: {answer:?}"), asking(hosts.extract(&archive))));
            let ran = hosts.same(&Job { person: &person, ..job });
            assert!(ran.questions().len() == 1 && is_the_doubt(ran.questions()[0]), "{name}: {:?}", ran.questions());
            match (&answer, ran.outcome()) {
                (None, JobOutcome::Cancelled { .. }) => assert_eq!(ran.looks.len(), 5),
                (Some(JobPromptAnswer::Dismissed), JobOutcome::Failed { .. }) => assert!(ran.error().is_some_and(&is_the_error) && ran.looks.len() == 5, "{:?}", ran.error()),
                (Some(JobPromptAnswer::GoAhead), JobOutcome::Completed { committed, .. }) => assert_eq!((committed.entries, committed.folders, ran.text("g")), (2, 5, Some("flat"))),
                other => panic!("{name}: {other:?}"),
            }
        }
    }
}

/// By the backend that is shipped: it reads nothing that is encrypted, so nobody is asked, and
/// each such entry is left out with the reason.
#[test]
fn a_locked_entry_fails_alike() {
    let hosts = BothHosts::new();
    let mut locked = zip::Entry::file("locked.txt", "nobody reads this").flags(zip::FLAG_ENCRYPTED);
    locked.data.splice(..0, [0; 12]);
    let archive = hosts.folder.join("locked.zip");
    fs::write(&archive, zip::Zip::of([zip::Entry::file("open.txt", "open"), locked]).bytes()).unwrap();
    for job in both_ways("locked", asking(hosts.extract(&archive))) {
        let ran = hosts.same(&job);
        assert_eq!((ran.counts(), ran.text("open.txt"), ran.text("locked.txt")), ((1, 1), Some("open"), None));
        assert!(ran.questions().is_empty());
    }
}

/// See `tests/scripted/engine.rs` for why it is a script that asks.
#[test]
fn a_password_is_asked_for_and_arrives_alike() {
    let hosts = BothHosts::scripted();
    let password = |text: &str| JobPromptAnswer::Password { password: JobPassword(text.to_owned()), scope: JobPromptScope::ThisOne };
    for (name, answers, counts) in [
        ("the right one at once", vec![password(scripted::PASSWORD)], (1, 0)),
        ("a wrong one first", vec![password("sesame"), password(scripted::PASSWORD)], (1, 0)),
        ("dismissed", vec![JobPromptAnswer::Dismissed], (0, 1)),
    ] {
        let person = |heard: &Heard, job: &JobHandle| {
            if let Some(JobPromptId(attempt)) = is_parked(heard) {
                job.answer(JobPromptId(attempt), answers[attempt as usize - 1].clone());
            }
        };
        let ran = hosts.same(&Job { person: &person, ..Job::new(name, list(Path::new(scripted::ASKS))) });
        assert_eq!((ran.questions().len(), ran.counts()), (answers.len(), counts), "{name}");
        assert_eq!(ran.causes().len(), if counts.1 > 0 { 3 } else { 0 }, "{name}: whatever is in an account arrives");
    }

    let person = |heard: &Heard, job: &JobHandle| {
        if is_parked(heard).is_some() {
            job.cancel();
        }
    };
    let ran = hosts.same(&Job { person: &person, ..Job::new("cancelled", list(Path::new(scripted::ASKS))) });
    assert!(matches!(ran.outcome(), JobOutcome::Cancelled { .. }));
}

/// A process that dies and a thread that panics are told as one thing: with the same
/// exit, the same culprit, and the same last words but for how a process puts them.
#[test]
fn a_backend_that_dies_is_told_alike() {
    let hosts = BothHosts::scripted();
    let ends = [&hosts.in_process as &dyn JobHost, &hosts.worker].map(|host| {
        let WhatWasHeard { events, end, .. } = Job::new("dies", list(Path::new(scripted::DIES))).run(host);
        let ArchiveJobEnd { end: JobEnd::WorkerDied { exit, stderr_tail, failure }, archive: Some(ArchiveJobEnding::WorkerDied { candidate, last_entry }) } = end else { panic!("{end:?}") };
        assert!(stderr_tail.contains("one entry too many"), "{stderr_tail}");
        (events[1..].to_vec(), exit, candidate, last_entry, failure)
    });
    assert_eq!(ends[0], ends[1]);
    assert_eq!((ends[0].1, &ends[0].2), (JobWorkerExit::Code(101), &Some(backend(scripted::DIES))));
}

/// What the app is shown with by `cargo xtask verify`, since no two shipped backends disagree
/// on what is malformed yet.
#[test]
fn an_archive_that_one_backend_called_damaged_says_so_alike() {
    let folder = Folder::new();
    let archive = folder.0.join(scripted::OPENS_LENIENTLY);
    fs::copy(corpus().join("zip/plain.zip"), &archive).unwrap();
    let ran = BothHosts::scripted().same(&Job::new("lenient", list(&archive)));
    assert!(matches!(ran.outcome(), JobOutcome::Completed { .. }));
    let said = format!("{:?}", ran.said.events);
    assert_eq!(said.matches("OpenedLeniently").count(), 1, "{said}");
}

#[test]
fn a_job_that_is_cancelled_part_way_ends_alike() {
    let hosts = BothHosts::new();

    // While it waits for an answer, with one file at its place and another staged.
    let withdraws = |heard: &Heard, job: &JobHandle| {
        if is_parked(heard).is_some() {
            job.cancel();
        }
    };
    let spec = by_one_thread(asking(hosts.extract(&corpus().join("zip/plain.zip"))));
    let ran = hosts.same(&Job { with: &TAKEN[..1], person: &withdraws, ..Job::new("cancelled at a question", spec) });
    let JobOutcome::Cancelled { committed, abandoned, debris } = ran.outcome() else { panic!("{:?}", ran.said.end) };
    assert_eq!((committed.entries, abandoned.len(), debris.len()), (2, 0, 0), "the folder and what is in it");
    assert_eq!(texts(&ran), [Some(TAKEN[0].1), None, Some(NEW[1]), None], "what has its name keeps it");
    assert!(ran.said.events.iter().any(|event| matches!(event, JobEvent::PromptWithdrawn(_))));

    // A listed folder counts if it is there afterwards: not one that is empty and was taken back, and
    // one that something is in (0036 amendments 32 and 35).
    let listed = hosts.folder.join("listed-folders.zip");
    let file = |name: &str| zip::Entry::file(name, "new");
    for (name, before, expected) in [("nothing is there", vec![], (0, 0)), ("one of them is", vec![zip::Entry::file("filled/", ""), file("filled/in.txt")], (2, 1))] {
        let entries = [before, vec![zip::Entry::file("empty/", ""), file("deflated.txt")]].concat();
        fs::write(&listed, zip::Zip::of(entries).bytes()).unwrap();
        let spec = by_one_thread(asking(hosts.extract(&listed)));
        let ran = hosts.same(&Job { with: &TAKEN[..1], person: &withdraws, ..Job::new(format!("cancelled with listed folders: {name}"), spec) });
        let JobOutcome::Cancelled { committed, abandoned, debris } = ran.outcome() else { panic!("{:?}", ran.said.end) };
        assert_eq!(((committed.entries, committed.folders), abandoned.len(), debris.len()), (expected, 0, 0), "{name}");
        assert_eq!((ran.looks.contains_key(Path::new("destination/empty")), ran.text("deflated.txt")), (false, Some(TAKEN[0].1)), "{name}");
    }

    // In the middle of an entry.
    let large = one_large_entry(&hosts.folder);
    let in_the_middle = |heard: &Heard, job: &JobHandle| {
        if matches!(heard, Heard::Progress(snapshot) if snapshot.bytes.done > 0) {
            job.cancel();
        }
    };
    let ran = hosts.same(&Job { person: &in_the_middle, is_as_far: false, ..Job::new("cancelled in an entry", hosts.extract(&large)) });
    let JobOutcome::Cancelled { committed, abandoned, debris } = ran.outcome() else { panic!("{:?}", ran.said.end) };
    assert_eq!((committed.entries, abandoned.len(), debris.len()), (0, 0, 0));
    assert_eq!(ran.looks.len(), 5, "nothing is left of it: {:?}", ran.looks.keys());

    // Before it has begun.
    let one = BothHosts::for_one_that_waits();
    let ran = one.same(&Job { in_the_queue: InTheQueue::ToStop, ..Job::new("cancelled in the queue", one.extract(&large)) });
    assert_eq!(ran.said.events, [JobEvent::StateChanged(JobState::Queued { reason: JobQueueReason::JobsAtOnce { limit: 1 } })]);
}

#[test]
fn a_job_that_is_paused_and_resumed_goes_on_alike() {
    let hosts = BothHosts::new();
    let is_paused = |heard: &Heard| matches!(heard, Heard::Event(JobEvent::StateChanged(JobState::Paused { .. })));
    let paused_times = |ran: &Ran| ran.states().iter().filter(|state| matches!(state, JobState::Paused { .. })).count();

    // From the start: it was said while the job waited for its turn.
    let resumes = |heard: &Heard, job: &JobHandle| {
        if is_paused(heard) {
            job.resume();
        }
    };
    let one = BothHosts::for_one_that_waits();
    let spec = by_one_thread(one.extract(&corpus().join("zip/plain.zip")));
    let job = Job { in_the_queue: InTheQueue::ToPause, person: &resumes, is_resumed_in_order: false, ..Job::new("paused from the start", spec) };
    let ran = one.same(&job);
    assert!(matches!(ran.states()[..2], [JobState::Queued { .. }, JobState::Paused { .. }]), "{:?}", ran.states());
    assert_eq!((paused_times(&ran), texts(&ran)), (1, [Some(NEW[0]), None, Some(NEW[1]), None]));

    // Part-way, where it is known how far it has come: at a question.
    let was_paused = Mutex::new(false);
    let pauses = |heard: &Heard, job: &JobHandle| {
        let mut was_paused = was_paused.lock().unwrap();
        match is_parked(heard) {
            Some(prompt) if *was_paused => {
                job.answer(prompt, overwrites(JobPromptScope::ThisOne));
                *was_paused = false;
            }
            Some(_) => job.pause(),
            None if is_paused(heard) => {
                *was_paused = true;
                job.resume();
            }
            None => {}
        }
    };
    let spec = by_one_thread(asking(hosts.extract(&corpus().join("zip/plain.zip"))));
    let ran = hosts.same(&Job { with: TAKEN, person: &pauses, ..Job::new("paused at each question", spec) });
    assert_eq!((paused_times(&ran), texts(&ran)), (2, [Some(NEW[0]), None, Some(NEW[1]), None]));
}

#[test]
fn an_archive_that_has_changed_since_it_was_listed_is_refused_alike() {
    let hosts = BothHosts::new();
    let archive = hosts.folder.join("changing.zip");
    fs::copy(corpus().join("zip/plain.zip"), &archive).unwrap();
    let listing = hosts.same(&Job::new("list", list(&archive)));
    let spec = hosts.extract_listed(&archive, &listing, |_| true);
    assert_eq!(hosts.same(&Job::new("unchanged", spec.clone())).counts(), (3, 0));

    // Longer, and then only later.
    fs::write(&archive, [fs::read(&archive).unwrap(), vec![0]].concat()).unwrap();
    let refused = |ran: Ran| {
        let Some(JobError::ArchiveChangedSinceListed { archive: named, .. }) = ran.error() else { panic!("{ran:?}") };
        assert_eq!(named.os, JobWireOsString::from_os_str(archive.as_os_str()));
        assert_eq!(ran.looks.len(), 5, "nothing is made: {:?}", ran.looks.keys());
    };
    refused(hosts.same(&Job::new("longer", spec.clone())));
    fs::copy(corpus().join("zip/plain.zip"), &archive).unwrap();
    File::options().write(true).open(&archive).unwrap().set_modified(SystemTime::UNIX_EPOCH + LONG_AGO).unwrap();
    refused(hosts.same(&Job::new("of another time", spec)));
}
