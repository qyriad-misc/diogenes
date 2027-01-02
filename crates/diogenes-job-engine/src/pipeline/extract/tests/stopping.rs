//! Standing still, being stuck, and ending: pause, stall, and the cancel ladder.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use diogenes_archive::JobStageContext;
use diogenes_archive::testing::ToyArchive;
use diogenes_job_model::{JobCommand, JobOutcome, JobPauseOrigin};

use super::super::*;
use super::support::*;

fn many(count: usize) -> ToyArchive {
    (0..count).fold(ToyArchive::independent(), |archive, number| archive.file(format!("d{}/f{number}", number % 10), "some contents"))
}

/// Each file takes five milliseconds to make.
fn slowly(setting: Setting, made: Arc<AtomicU32>) -> Setting {
    setting.places(|places| {
        places.interfering(move |what, _, _, _| {
            if what == "create" {
                std::thread::sleep(Duration::from_millis(5));
                made.fetch_add(1, Ordering::Relaxed);
            }
            None
        })
    })
}

#[test]
fn a_paused_job_stands_still_and_goes_on_where_it_was() {
    let made = Arc::new(AtomicU32::new(0));
    let mut setting = slowly(Setting::new(&many(400)), made.clone());
    setting.tuning.progress_cadence = Duration::from_millis(20);
    let (mut paused, mut resumed) = (false, false);
    let ran = setting.run_replying(|event| match event {
        JobEvent::Progress(progress) if progress.entries.done > 10 && !paused => {
            paused = true;
            vec![JobCommand::Pause]
        }
        // This holds up the control thread, which has nobody to tell anything meanwhile.
        JobEvent::StateChanged(JobState::Paused { by: JobPauseOrigin::Command }) => {
            // Every worker may finish the entry it has.
            std::thread::sleep(Duration::from_millis(150));
            let settled = made.load(Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(300));
            assert_eq!(settled, made.load(Ordering::Relaxed), "nothing was made in 300 ms");
            assert!(settled < 400);
            resumed = true;
            vec![JobCommand::Resume]
        }
        _ => vec![],
    });
    assert!(resumed);
    assert_eq!(ran.counts(), (400, 0));
    let states = ran.states();
    let paused = states.iter().position(|state| matches!(state, JobState::Paused { .. })).unwrap();
    assert_eq!(states[paused + 1], &JobState::Running);
}

/// Rung 1, which is enough for a job that is only busy.
#[test]
fn a_cancelled_job_leaves_whole_files_and_nothing_else() {
    for commit in [JobCommitUnit::PerFile, JobCommitUnit::StagedRoot, JobCommitUnit::InPlaceBestEffort] {
        let archive = (0..400).fold(ToyArchive::independent(), |archive, number| archive.file(format!("top/d{}/f{number}", number % 200), "some contents"));
        let mut setting = slowly(Setting::new(&archive), Arc::default());
        setting.request.plan_overrides.commit = Some(commit);
        setting.tuning.progress_cadence = Duration::from_millis(20);
        // For slow machines, to remove a few hundred small files.
        setting.tuning.cancel_grace = Duration::from_secs(20);
        let ran = setting.run_replying(|event| match event {
            JobEvent::Progress(progress) if progress.entries.done > 20 => vec![JobCommand::Cancel],
            _ => vec![],
        });
        let JobOutcome::Cancelled { committed, abandoned, debris } = &ran.outcome else { panic!("{:?}", ran.outcome) };
        assert_eq!((abandoned.len(), debris.len()), (0, 0), "{:?}", ran.diagnostics());
        let tree = ran.tree();
        assert!(tree.iter().all(|(_, contents)| contents == "some contents"), "no folder without a file, and no half file: {tree:?}");
        assert_eq!(tree.len() as u64, committed.entries);
        match commit {
            JobCommitUnit::StagedRoot => assert_eq!(committed.entries, 0),
            _ => assert!((1..400).contains(&committed.entries), "{committed:?}"),
        }
        assert!(ran.states().contains(&&JobState::Cancelling));
    }
}

/// The first stage finds that the archive ends too early while its writers are at work. They
/// come back before the staging is removed, and nobody of the job writes after its end: in
/// the app's own process they would go on for as long as that does.
#[test]
fn a_job_that_fails_ends_when_its_threads_have() {
    let archive = (0..40).fold(ToyArchive::sequential(), |archive, number| archive.file(format!("d/f{number}"), "some contents"));
    let made = Arc::new(AtomicU32::new(0));
    let mut setting = Setting::new(&archive).through(AlteredBackend { damaged_after: Some(30), ..AlteredBackend::new() }).places(|places| {
        let made = made.clone();
        places.interfering(move |what, _, _, _| {
            if what == "create" {
                std::thread::sleep(Duration::from_millis(50));
                made.fetch_add(1, Ordering::Relaxed);
            }
            None
        })
    });
    // This is about threads that come back, however long the machine keeps them from it: nobody is to be
    // given up on. Two hosted runners took longer than the 300 ms that a setting begins with.
    setting.tuning.cancel_grace = Duration::from_secs(20);
    let ran = setting.run();
    let made_then = made.load(Ordering::Relaxed);
    let (JobOutcome::Failed { committed, abandoned, debris, .. }, Some(JobError::ArchiveDamaged { .. })) = (&ran.outcome, &ran.archive.error) else { panic!("{:?}", ran.outcome) };
    assert_eq!((abandoned.len(), debris.len()), (0, 0), "{:?}", ran.diagnostics());
    let tree = ran.tree();
    assert!(!tree.keys().any(|name| name.starts_with(STAGING)), "{tree:?}");
    assert_eq!(tree.len() as u64, committed.entries);

    // Nobody else has these places: each thread of the job had a share in them.
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!((made.load(Ordering::Relaxed), Arc::strong_count(&ran.places)), (made_then, 1), "its threads are gone");
}

/// What is told of a job from the moment that it cleans up.
fn from_cleaning_up_on(ran: &Ran) -> impl Iterator<Item = &JobEvent> {
    ran.events().skip_while(|event| !matches!(event, JobEvent::StateChanged(JobState::CleaningUp)))
}

/// With `cleaning` called while it cleans up; and slow enough to be cancelled before its end.
fn cancelled_and_cleaning(cleaning: impl Fn(&JobStageContext, &JobSyscallSite) + Send + Sync + 'static) -> Setting {
    let mut setting = Setting::new(&many(400)).places(|places| {
        places.interfering(move |what, _, path, cx| {
            match what {
                "remove" => cleaning(cx, &JobSyscallSite { call: JobSyscall::Remove, path: wire(path) }),
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
            None
        })
    });
    setting.tuning.cancel_grace = Duration::from_millis(600);
    setting.tuning.stall_after = Duration::from_millis(400);
    setting.tuning.progress_cadence = Duration::from_millis(20);
    setting
}

fn cancel_when_it_runs(event: &JobEvent) -> Vec<JobCommand> {
    if matches!(event, JobEvent::StateChanged(JobState::Running)) { vec![JobCommand::Cancel] } else { vec![] }
}

/// The first run in which every call was as short as it was meant to be, as `run` says beside it. A hosted Windows runner kept a
/// call of 50 ms for 420, and by then the job is right to call itself stalled: such a run says nothing about how it judges a busy one.
fn unless_the_machine_stood_still(run: impl Fn() -> (Ran, bool)) -> Ran {
    const ATTEMPTS: u32 = 20;
    for attempt in 1..=ATTEMPTS {
        match run() {
            (ran, true) => return ran,
            (_, false) => println!("observed: the machine stood still in run {attempt}"),
        }
    }
    panic!("the machine stood still in each of {ATTEMPTS} runs, so this was not tested");
}

/// 0036 §5, 1 and 3: tens of thousands of folders were left among somebody's files, because
/// `cancel_grace` was over while they were being removed. Each call takes a while here and all
/// of them much longer than that.
#[test]
fn a_job_that_is_busy_cleaning_up_is_let_finish_and_is_not_called_stalled() {
    for removes in [true, false] {
        let ran = unless_the_machine_stood_still(|| {
            let longest = Arc::new(std::sync::Mutex::new(Duration::ZERO));
            let longest_call = longest.clone();
            let setting = cancelled_and_cleaning(move |cx, site| {
                for _ in 0..30 {
                    let since = std::time::Instant::now();
                    let marked = cx.entering(site.clone());
                    std::thread::sleep(Duration::from_millis(50));
                    drop(marked);
                    if removes {
                        cx.add_removed();
                    }
                    let mut longest = longest_call.lock().unwrap();
                    *longest = longest.max(since.elapsed());
                }
            });
            let stall_after = setting.tuning.stall_after;
            let ran = setting.run_replying(cancel_when_it_runs);
            let longest = *longest.lock().unwrap();
            (ran, longest < stall_after.mul_f32(0.7))
        });
        let JobOutcome::Cancelled { abandoned, debris, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
        assert_eq!((abandoned.len(), debris.len()), (0, 0), "{:?}", ran.diagnostics());
        assert!(ran.took >= Duration::from_millis(1500), "{:?}", ran.took);
        assert!(ran.states().ends_with(&[&JobState::Cancelling, &JobState::CleaningUp]), "{:?}", ran.states());

        // 0036 §5, 2: the host goes by what it hears, also of a job that finds nothing it may
        // remove.
        let heard: Vec<u64> = from_cleaning_up_on(&ran).filter_map(|event| if let JobEvent::Progress(progress) = event { Some(progress.removed) } else { None }).collect();
        assert!(heard.len() >= 10, "{heard:?}");
        assert!(heard.is_sorted());
        assert_eq!(heard.last(), Some(&if removes { 30 } else { 0 }));
    }
}

/// 0036 §7, test 4: a device that does not answer is given up on `cancel_grace` after the last
/// thing that it did, and not after the cancel.
#[test]
fn a_removal_that_does_not_return_is_given_up_on() {
    let (let_go, held) = std::sync::mpsc::channel::<()>();
    let (held, stuck_since) = (std::sync::Mutex::new(held), Arc::new(std::sync::Mutex::new(None)));
    let setting = cancelled_and_cleaning({
        let stuck_since = stuck_since.clone();
        move |cx, site| {
            for _ in 0..10 {
                let marked = cx.entering(site.clone());
                std::thread::sleep(Duration::from_millis(100));
                drop(marked);
            }
            let _marked = cx.entering(site.clone());
            *stuck_since.lock().unwrap() = Some(std::time::Instant::now());
            let _ = held.lock().unwrap().recv();
        }
    });
    let grace = setting.tuning.cancel_grace;
    let ran = setting.run_replying(cancel_when_it_runs);
    let silent_for = stuck_since.lock().unwrap().expect("it was not given up on before").elapsed();
    let JobOutcome::Cancelled { abandoned, debris, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    let [worker] = &abandoned[..] else { panic!("{abandoned:?}") };
    assert_eq!((worker.site.call, debris.len()), (JobSyscall::Remove, 1));
    assert!(worker.for_ >= grace.mul_f32(0.9) && silent_for >= grace, "{worker:?}, {silent_for:?}");
    assert!(silent_for < grace + Duration::from_secs(10), "{silent_for:?}");
    assert!(matches!(ran.states().last(), Some(JobState::Stalled { site, .. }) if site.call == JobSyscall::Remove), "{:?}", ran.states());
    // It cannot be both.
    drop(let_go);
}

/// Whoever is told things may take their time over it, and that is not the job's silence.
#[test]
fn a_job_is_not_given_up_on_because_whoever_listens_is_slow() {
    let setting = cancelled_and_cleaning(|cx, site| {
        for _ in 0..20 {
            let _marked = cx.entering(site.clone());
            std::thread::sleep(Duration::from_millis(50));
        }
    });
    let mut was_slow = false;
    let ran = setting.run_replying(|event| {
        if *event == JobEvent::StateChanged(JobState::CleaningUp) {
            was_slow = true;
            std::thread::sleep(Duration::from_millis(700));
        }
        cancel_when_it_runs(event)
    });
    assert!(was_slow);
    let JobOutcome::Cancelled { abandoned, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    assert_eq!(abandoned.len(), 0);
}

/// 0036 §5, 4, on the disk that is there, however the files get to their places.
#[test]
fn a_folder_that_was_only_made_for_what_was_left_out_goes_and_a_listed_one_stays() {
    // They hold less than they say.
    let lies = |record: &mut EntryRecord| {
        if record.metadata.path.decoded.ends_with("damaged") {
            record.metadata.size = diogenes_archive_model::ArchiveReported::Reported(99);
        }
    };
    let fill = |archive: ToyArchive| {
        archive
            .file("top/only/for/damaged", "x")
            .folder("top/listed/alone")
            .folder("top/listed/before")
            .file("top/listed/before/on/the/way/damaged", "x")
            .file("top/both/for/damaged", "x")
            .file("top/both/sound", "sound")
    };
    use JobCommitUnit::{InPlaceBestEffort, PerFile, StagedRoot};
    for (archive, commit) in [(ToyArchive::independent(), StagedRoot), (ToyArchive::independent(), PerFile), (ToyArchive::independent(), InPlaceBestEffort), (ToyArchive::sequential(), PerFile)] {
        let mut setting = Setting::new(&fill(archive)).through(AlteredBackend::altering(lies)).unattended();
        setting.request.plan_overrides.commit = Some(commit);
        // One that is the person's, empty, and in nobody's way.
        std::fs::create_dir(setting.out().join("theirs")).unwrap();
        let ran = setting.run_for_real();
        assert_eq!((ran.counts(), ran.plan().commit), ((3, 3), commit));
        let expected = files([("theirs/", ""), ("top/both/sound", "sound"), ("top/listed/alone/", ""), ("top/listed/before/", "")]);
        assert_eq!(ran.tree(), expected, "{commit:?}");
        let left = ran.diagnostics().into_iter().filter(|diagnostic| format!("{diagnostic:?}").contains("which this job made")).count();
        assert_eq!(left, 0, "nobody wonders about these: {:?}", ran.diagnostics());
    }
}

/// A write that never ends, on every system: into a pipe that is full. Where the system can
/// interrupt it (rung 2, Windows alone) the thread comes back, before it would be given up
/// on, and everything is cleaned up. Elsewhere it is given up on.
#[test]
fn a_write_that_is_stuck_is_interrupted_or_given_up_on() {
    const STALL_AFTER: Duration = Duration::from_millis(100);
    let (reader, writer) = std::io::pipe().unwrap();
    #[cfg(unix)]
    let pipe = std::fs::File::from(std::os::fd::OwnedFd::from(writer));
    #[cfg(windows)]
    let pipe = std::fs::File::from(std::os::windows::io::OwnedHandle::from(writer));
    let pipe = std::sync::Mutex::new(Some(pipe));

    let mut setting = Setting::new(&ToyArchive::independent().file("stuck", vec![b'x'; 4 << 20]).file("other", "1")).places(|places| {
        places.interfering(move |what, _, path, cx| match what {
            "create" if path.ends_with("stuck") => pipe.lock().unwrap().take().map(Ok),
            // As long as on a slow machine, every time.
            "remove" => {
                let _marked = cx.entering(JobSyscallSite { call: JobSyscall::Remove, path: wire(path) });
                std::thread::sleep(3 * STALL_AFTER);
                None
            }
            _ => None,
        })
    });
    setting.tuning.stall_after = STALL_AFTER;
    // Long where the thread is to come back in half of it, and nobody waits for the rest.
    setting.tuning.cancel_grace = if cfg!(windows) { Duration::from_secs(10) } else { Duration::from_millis(500) };
    let grace = setting.tuning.cancel_grace;
    let mut cancelled = None;
    let ran = setting.run_replying(|event| match event {
        // Another call may stand still for a while too, and is not what this is about: a thread that came back has its file
        // removed, and that took a hosted Windows runner as long.
        JobEvent::StateChanged(JobState::Stalled { site, .. }) if site.call == JobSyscall::Write && cancelled.is_none() => {
            cancelled = Some(std::time::Instant::now());
            vec![JobCommand::Cancel]
        }
        _ => vec![],
    });

    let took = cancelled.unwrap().elapsed();
    let JobOutcome::Cancelled { committed, abandoned, debris } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    assert_eq!(committed.entries, 1);
    if cfg!(windows) {
        assert_eq!((abandoned.len(), debris.len()), (0, 0), "after {took:?}: {:?}", ran.outcome);
        assert!(took >= grace / 2, "{took:?}");
    } else {
        assert_eq!((abandoned.len(), debris.len()), (1, 1));
        assert!(took >= grace, "{took:?}");
    }
    // Lets a thread that was given up on go.
    drop(reader);
}

/// Real pipes: the one thing on this system that takes a system call and never gives it
/// back, which a dead network mount does too.
#[cfg(unix)]
mod stuck {
    use std::fs::File;
    use std::io::Read as _;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use diogenes_job_model::JobAbandonedWorker;

    use super::*;

    fn make_fifo(path: &Path) {
        assert!(std::process::Command::new("mkfifo").arg(path).status().unwrap().success());
    }

    /// The file `name` is a pipe, opened as any file is, and its calls are marked as the
    /// contract with `places` has it.
    fn with_a_pipe(setting: Setting, name: &'static str, pipe: PathBuf) -> Setting {
        setting.giving_up_soon().places(|places| {
            places.interfering(move |what, _, path, cx| {
                if what != "create" || !path.ends_with(name) {
                    return None;
                }
                let site = JobSyscallSite { call: JobSyscall::Open, path: wire(&pipe) };
                let marked = cx.entering(site.clone());
                let opened = File::options().write(true).open(&pipe);
                drop(marked);
                Some(opened.map_err(|error| DestinationError::Failed(ArchiveError::io(site, &error))))
            })
        })
    }

    fn abandoned(ran: &Ran) -> &[JobAbandonedWorker] {
        let JobOutcome::Cancelled { abandoned, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
        abandoned
    }

    /// **A thread blocked on a FIFO is reported abandoned.** Rung 3: nobody reads the pipe,
    /// so opening it for writing does not return, and neither would anything that waited
    /// for it.
    #[test]
    fn a_thread_that_never_gets_its_file_is_given_up_on_by_name_and_place() {
        for (kind, thread) in [(ToyArchive::independent(), "write-"), (ToyArchive::sequential(), "write-")] {
            let archive = (0..50).fold(kind.file("stuck", "x"), |archive, number| archive.file(format!("f{number}"), "x"));
            let mut setting = Setting::new(&archive);
            let pipe = setting.scratch.0.join("pipe");
            make_fifo(&pipe);
            setting.tuning.stall_after = Duration::from_millis(100);
            let setting = with_a_pipe(setting, "stuck", pipe.clone());
            let grace = setting.tuning.cancel_grace;
            let mut cancelled = None;
            let ran = setting.run_replying(|event| match event {
                JobEvent::StateChanged(JobState::Stalled { site, stalled_for }) => {
                    assert_eq!((site.call, &site.path), (JobSyscall::Open, &wire(&pipe)));
                    assert!(*stalled_for >= Duration::from_millis(100));
                    cancelled = Some(Instant::now());
                    vec![JobCommand::Cancel]
                }
                _ => vec![],
            });

            // One, and not those that only wait for it.
            let [worker] = abandoned(&ran) else { panic!("{:?}", ran.outcome) };
            assert!(worker.thread.starts_with("job-00000000000000000000000000000007/") && worker.thread.contains(thread), "{worker:?}");
            assert_eq!((worker.site.call, &worker.site.path), (JobSyscall::Open, &wire(&pipe)));
            assert!(worker.for_ >= grace + Duration::from_millis(100), "{worker:?}");
            let took = cancelled.unwrap().elapsed();
            assert!(took >= grace, "it had its time to come back");
            assert!(took < grace + Duration::from_secs(10), "{took:?}");

            // Each file goes to its place by itself here, so what the others did stays. What it was at
            // is debris.
            let JobOutcome::Cancelled { committed, debris, .. } = &ran.outcome else { unreachable!() };
            assert_eq!((committed.entries, debris.len()), (50, 1), "the other workers went on without it");

            // The thread is let go, so that this process does not collect them.
            drop(File::open(&pipe));
        }
    }

    /// The same half way in: the pipe takes 64 KiB and no more. What was read of the archive
    /// meanwhile is what fits the lane, whatever is left of the entry.
    #[test]
    fn a_destination_that_stops_taking_bytes_stops_the_reading_too() {
        const CHUNK: u32 = 100_000;
        let backend = AlteredBackend::new();
        let read = backend.read.clone();
        let mut setting = Setting::new(&ToyArchive::independent().file("stuck", vec![b'x'; 20 << 20])).through(backend);
        let pipe = setting.scratch.0.join("pipe");
        make_fifo(&pipe);
        // Both ends, or the opening would wait: a reader that does not read.
        let reader = File::options().read(true).write(true).open(&pipe).unwrap();
        setting.tuning.stall_after = Duration::from_millis(100);
        setting.request.plan_overrides = JobPlanOverrides { stream_threshold: Some(1), chunk: Some(CHUNK), depth: Some(4), ..Default::default() };
        let ran = with_a_pipe(setting, "stuck", pipe).run_replying(|event| match event {
            JobEvent::StateChanged(JobState::Stalled { site, .. }) => {
                assert_eq!(site.call, JobSyscall::Write);
                vec![JobCommand::Cancel]
            }
            _ => vec![],
        });
        let [worker] = abandoned(&ran) else { panic!("{:?}", ran.outcome) };
        assert!(worker.thread.ends_with("/write-2"), "the lane's writer, not its decoder: {worker:?}");
        assert_eq!(worker.site.call, JobSyscall::Write);
        let read = read.load(Ordering::Relaxed);
        assert!(read <= 4 * u64::from(CHUNK), "{read} bytes were read, and the lane holds four chunks");
        drop(reader);
    }

    /// Being stuck is not an error and not a timeout: when the device comes back so does
    /// the job, and says so.
    #[test]
    fn a_stall_is_withdrawn_when_bytes_move_again() {
        let contents = vec![b'x'; 1 << 20];
        let mut setting = Setting::new(&ToyArchive::independent().file("stuck", &contents).file("other", "1"));
        let pipe = setting.scratch.0.join("pipe");
        make_fifo(&pipe);
        setting.tuning.stall_after = Duration::from_millis(100);
        let mut reader = None;
        let mut setting = with_a_pipe(setting, "stuck", pipe.clone());
        // It is not a file, so there is nothing to commit.
        setting.request.plan_overrides.commit = Some(JobCommitUnit::InPlaceBestEffort);
        let ran = setting.run_replying(|event| match event {
            JobEvent::StateChanged(JobState::Stalled { .. }) if reader.is_none() => {
                let pipe = pipe.clone();
                reader = Some(std::thread::spawn(move || {
                    // Slowly, so that there is a while in which it is neither stuck nor done.
                    let (mut pipe, mut read, mut buffer) = (File::open(pipe).unwrap(), Vec::new(), [0; 64 * 1024]);
                    loop {
                        match pipe.read(&mut buffer).unwrap() {
                            0 => break read,
                            count => read.extend_from_slice(&buffer[..count]),
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }));
                vec![]
            }
            _ => vec![],
        });
        assert_eq!(ran.counts(), (2, 0));
        assert_eq!(reader.unwrap().join().unwrap(), contents);
        let states = ran.states();
        let stalled = states.iter().position(|state| matches!(state, JobState::Stalled { .. })).unwrap();
        assert_eq!(states[stalled + 1], &JobState::Running);
    }

    /// A job that fails has the same ladder as one that is cancelled: whoever is stuck then
    /// is given its time, and no more.
    #[test]
    fn a_job_that_fails_does_not_wait_for_a_thread_that_is_stuck() {
        let mut setting = Setting::new(&ToyArchive::independent().file("stuck", "x").file("bad", "x").file("a", "1"));
        let pipe = setting.scratch.0.join("pipe");
        make_fifo(&pipe);
        // The entry is another one when its data is wanted.
        let looked = Arc::new(AtomicU32::new(0));
        let backend = AlteredBackend::altering(move |record| {
            if record.metadata.path.decoded == "bad" && looked.fetch_add(1, Ordering::Relaxed) == 0 {
                record.check.stored_name_hash ^= 1;
            }
        });
        setting = with_a_pipe(setting.through(backend), "stuck", pipe.clone());
        let started = Instant::now();
        let ran = setting.run();
        let (JobOutcome::Failed { abandoned, .. }, Some(JobError::ListingNoLongerMatches { .. })) = (&ran.outcome, &ran.archive.error) else { panic!("{:?}", ran.outcome) };
        assert_eq!((abandoned.len(), abandoned[0].site.call), (1, JobSyscall::Open));
        assert!(started.elapsed() < Duration::from_secs(10));
        drop(File::open(&pipe));
    }

    /// The process ends although a thread of it never will. In a process of its own: this
    /// test runs itself again, and that one returns from `main` with the thread stuck.
    #[test]
    fn the_process_can_exit_with_a_thread_that_is_stuck() {
        const AGAIN: &str = "DIOGENES_TEST_EXIT_WHILE_STUCK";
        if let Some(pipe) = std::env::var_os(AGAIN) {
            let mut setting = Setting::new(&ToyArchive::independent().file("stuck", "x"));
            setting.tuning.stall_after = Duration::from_millis(50);
            let ran = with_a_pipe(setting, "stuck", pipe.into()).run_replying(|event| match event {
                JobEvent::StateChanged(JobState::Stalled { .. }) => vec![JobCommand::Cancel],
                _ => vec![],
            });
            println!("abandoned {}", abandoned(&ran).len());
            return;
        }

        let scratch = Scratch::new();
        let pipe = scratch.0.join("pipe");
        make_fifo(&pipe);
        let this_test = std::thread::current().name().unwrap().to_owned();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &this_test, "--nocapture"])
            .env(AGAIN, &pipe)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if started.elapsed() > Duration::from_secs(30) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("it did not exit");
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let mut said = String::new();
        child.stdout.unwrap().read_to_string(&mut said).unwrap();
        assert!(status.success() && said.contains("abandoned 1"), "{status}: {said}");
    }
}
