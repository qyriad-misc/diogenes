//! A worker that misbehaves, for the tests of the host (`tests/worker_process.rs`): what a
//! real one does only when something is broken. How is in the name it is started under.
//!
//! What it has in common with `diogenes-job` are the same files.

#[allow(dead_code, reason = "the worker's")]
#[path = "../../diogenes-job/src/children.rs"]
mod children;
#[allow(dead_code, reason = "the host's and the worker's")]
#[path = "../src/shared/mod.rs"]
mod shared;

use std::fs::File;
use std::io::{Read as _, Write as _, stdin, stdout};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, BackendId};
use diogenes_job_model::{JobAmount, JobCommand, JobProgressSnapshot, JobState, JobTotal};
use diogenes_job_proto::{ArchiveJobFindings, ArchiveJobOutcome, JobDiagnostic, JobEvent, JobHello, JobKind, JobSpec};
use serde::Serialize;
use shared::frame::{LONGEST_MESSAGE, encoded, read_message};

fn main() {
    let program = std::env::current_exe().unwrap();
    let mut arguments = std::env::args_os().skip(1);
    match program.file_stem().unwrap().to_str().unwrap() {
        "says-nothing" => sleep(),
        "is-another-program" => println!("Usage: tar [OPTION...] [FILE]..."),
        "ends-at-once" => {
            eprintln!("cannot open shared object file: libmissing.so.1");
            std::process::exit(7)
        }
        "is-of-another-build" => {
            say(&JobHello { build_id: "0.0.0+of-yesterday".to_owned() });
            sleep()
        }
        "talks-nonsense" => {
            let _job = begin(arguments.nth(1).map(PathBuf::from));
            stdout().write_all(&[0xff; 100]).unwrap();
            stdout().flush().unwrap();
            sleep()
        }
        "crashes" => {
            let _job = begin(arguments.nth(1).map(PathBuf::from));
            (0..100).for_each(|line| eprintln!("line {line}"));
            std::process::abort()
        }
        "does-not-stop" => {
            let _job = begin(arguments.nth(1).map(PathBuf::from));
            sleep()
        }
        // Well-behaved, and slow: longer at cleaning up than its host would wait for one that
        // is silent.
        "takes-long-to-clean-up" => {
            let _job = begin(arguments.nth(1).map(PathBuf::from));
            hear_the_cancel();
            clean_up_for(Duration::from_millis(2500));
            let nothing = ArchiveJobOutcome::cancelled(Default::default(), Vec::new(), Vec::new(), ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared });
            say(&JobEvent::Finished(nothing))
        }
        "falls-silent-while-it-cleans-up" => {
            let _job = begin(arguments.nth(1).map(PathBuf::from));
            hear_the_cancel();
            clean_up_for(Duration::from_millis(1500));
            sleep()
        }
        // It has said so, and then does something else and is told to stop.
        "has-cleaned-up-before" => {
            let _job = begin(arguments.nth(1).map(PathBuf::from));
            say(&JobEvent::StateChanged(JobState::CleaningUp));
            say(&JobEvent::StateChanged(JobState::Running));
            hear_the_cancel();
            // Longer than its host is to wait, and not for ever, should that not end it.
            (0..150).for_each(|_| say_what_is_removed(0));
        }
        // Well-behaved, but for what it has started and lets go on.
        "hears-that-its-app-is-gone" => {
            let begun = begin(arguments.nth(1).map(PathBuf::from));
            std::io::copy(&mut stdin().lock(), &mut std::io::sink()).unwrap();
            begun.children.end_with_this_process()
        }
        // The child of one of the others: it has a file locked for as long as it lives.
        "child" => {
            let file = File::create(arguments.next().unwrap()).unwrap();
            file.lock().unwrap();
            println!("locked");
            sleep()
        }
        other => panic!("{other} is no way to misbehave"),
    }
}

/// What must stay as long as this process.
#[derive(Debug)]
struct Begun {
    children: children::Children,
    _journal: Option<File>,
}

/// All that a real worker does up to the middle of its job: it says hello, stages something,
/// has a backend announced, and starts a program. That one locks the "archive".
#[expect(clippy::zombie_processes, reason = "whether somebody else ends it is what is tested")]
fn begin(journal: Option<PathBuf>) -> Begun {
    let children = children::Children::end_together().unwrap();
    let journal = journal.map(|journal| File::open(journal).unwrap());
    journal.iter().for_each(|journal| journal.lock_shared().unwrap());

    say(&JobHello { build_id: shared::BUILD_ID.to_owned() });
    let mut input = stdin().lock();
    let hello: JobHello = read_message(&mut input, LONGEST_MESSAGE).unwrap().unwrap();
    assert_eq!(hello.build_id, shared::BUILD_ID);
    let (spec, _): (JobSpec, Vec<JobCommand>) = read_message(&mut input, LONGEST_MESSAGE).unwrap().unwrap();

    for directory in &spec.staging.directories {
        let directory = PathBuf::from(directory.os.to_os_string().unwrap());
        std::fs::create_dir_all(directory.join("folder")).unwrap();
        std::fs::write(directory.join("folder/half a file"), "hal").unwrap();
    }

    let JobKind::List { archive, .. } = spec.kind else { panic!("{spec:?}") };
    let child = std::env::current_exe().unwrap().with_file_name(format!("child{}", std::env::consts::EXE_SUFFIX));
    let mut child = Command::new(child);
    child.arg(archive.os.to_os_string().unwrap()).stdin(Stdio::null()).stdout(Stdio::piped());
    let mut child = child.spawn().unwrap();
    let mut locked = [0; 6];
    child.stdout.as_mut().unwrap().read_exact(&mut locked).unwrap();

    let candidate = BackendCandidate::Backend(BackendId("faulty".to_owned()));
    say(&JobEvent::Diagnostic(JobDiagnostic::BackendAttempting { candidate }));
    Begun { children, _journal: journal }
}

fn hear_the_cancel() {
    let mut input = stdin().lock();
    while read_message::<JobCommand>(&mut input, LONGEST_MESSAGE).unwrap() != Some(JobCommand::Cancel) {}
    say(&JobEvent::StateChanged(JobState::Cancelling));
}

fn clean_up_for(time: Duration) {
    let since = Instant::now();
    say(&JobEvent::StateChanged(JobState::CleaningUp));
    let mut removed = 0;
    while since.elapsed() < time {
        removed += 1;
        say_what_is_removed(removed);
    }
}

/// As often as a real one does.
fn say_what_is_removed(removed: u64) {
    std::thread::sleep(Duration::from_millis(100));
    let nothing = JobAmount { done: 0, total: JobTotal::Known(0) };
    say(&JobEvent::Progress(JobProgressSnapshot { bytes: nothing, entries: nothing, current_entry: None, bytes_per_second: None, folders: nothing, removed }));
}

fn say(message: &impl Serialize) {
    let mut output = stdout().lock();
    output.write_all(&encoded(message).unwrap()).unwrap();
    output.flush().unwrap();
}

/// Longer than any test waits, and not for ever, should one fail to end it.
fn sleep() {
    std::thread::sleep(Duration::from_secs(120));
}
