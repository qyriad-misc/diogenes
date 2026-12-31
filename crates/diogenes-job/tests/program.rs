//! The worker as a program: what it says to whoever starts it, on the wire byte for byte
//! and on a command line. How it gets on with its host is tested with the host
//! (`crates/diogenes-job-host/tests/worker_process.rs`, `host_death.rs`).

#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;
#[cfg(target_os = "linux")]
#[allow(dead_code, reason = "shared with everybody who makes a zip")]
#[path = "../../../tests/corpus/generate/fixtures/zip.rs"]
mod zip;

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

use diogenes_job_model::{JobCommand, JobIsolation, JobIsolationReason, JobOutcome, JobPromptRoute};
use diogenes_job_proto::{ArchiveJobOutcome, JobEvent, JobHello, JobSpec};
use serde::Serialize;
use serde::de::DeserializeOwned;

use shared::{TemporaryFile, backend, chain, check_transcript, corpus, list_spec, wire};

fn worker() -> Command {
    let mut worker = Command::new(env!("CARGO_BIN_EXE_diogenes-job"));
    worker.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    worker
}

fn zip_spec(archive: &Path) -> JobSpec {
    list_spec(archive, chain([backend("rust-zip")], vec![]))
}

/// 0008 §2, as it is written there.
fn send(worker: &mut Child, message: &impl Serialize) {
    let body = postcard::to_stdvec(message).unwrap();
    let stdin = worker.stdin.as_mut().unwrap();
    stdin.write_all(&u32::try_from(body.len()).unwrap().to_le_bytes()).unwrap();
    stdin.write_all(&body).unwrap();
}

fn hear<T: DeserializeOwned>(worker: &mut Child) -> Option<T> {
    let stdout = worker.stdout.as_mut().unwrap();
    let mut length = [0; 4];
    stdout.read_exact(&mut length).ok()?;
    let mut body = vec![0; u32::from_le_bytes(length) as usize];
    stdout.read_exact(&mut body).unwrap();
    Some(postcard::from_bytes(&body).unwrap())
}

#[test]
fn it_says_who_it_is_and_does_a_job_and_ends() {
    let archive = corpus().join("zip/dup.zip");
    let mut worker = worker().spawn().unwrap();
    // Before anybody has said anything to it.
    let hello: JobHello = hear(&mut worker).unwrap();
    send(&mut worker, &hello);
    send(&mut worker, &(zip_spec(&archive), Vec::<JobCommand>::new()));
    let mut told = Vec::new();
    while let Some(event) = hear::<JobEvent>(&mut worker) {
        told.push(event);
    }
    check_transcript("list-zip.txt", &wire(&archive), &told);
    assert_eq!(worker.wait().unwrap().code(), Some(0));
}

#[test]
fn it_does_nothing_for_an_app_of_another_build_and_says_what_to_do() {
    let mut worker = worker().spawn().unwrap();
    hear::<JobHello>(&mut worker).unwrap();
    send(&mut worker, &JobHello { build_id: "0.0.0+of-tomorrow".to_owned() });
    // It may have ended before this arrives.
    let output = worker.wait_with_output().unwrap();
    assert_eq!((output.status.code(), output.stdout), (Some(3), vec![]));
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(said.contains("0.0.0+of-tomorrow") && said.contains("Quit the app and open it again"), "{said}");
}

#[test]
fn it_ends_when_whoever_started_it_leaves_before_there_is_a_job() {
    let mut worker = worker().spawn().unwrap();
    let hello: JobHello = hear(&mut worker).unwrap();
    send(&mut worker, &hello);
    drop(worker.stdin.take());
    assert_eq!(worker.wait().unwrap().code(), Some(0));
}

/// Without a host, by its name in a file or through a pipe.
fn headless(spec: &[u8], change: impl FnOnce(&mut Command)) -> Output {
    let mut command = worker();
    command.args(["--spec-json", "-", "--events", "json-lines"]);
    change(&mut command);
    let mut worker = command.spawn().unwrap();
    worker.stdin.take().unwrap().write_all(spec).unwrap();
    worker.wait_with_output().unwrap()
}

fn events(output: &[u8]) -> Vec<JobEvent> {
    output.split(|byte| *byte == b'\n').filter(|line| !line.is_empty()).map(|line| serde_json::from_slice(line).unwrap()).collect()
}

#[test]
fn a_person_can_have_a_job_done_and_reads_the_same_events() {
    let archive = corpus().join("zip/dup.zip");
    let spec = serde_json::to_vec(&zip_spec(&archive)).unwrap();
    let file = TemporaryFile::holding(&spec);
    let output = worker().arg("--spec-json").arg(&file.0).args(["--events", "json-lines"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let told = events(&output.stdout);
    assert_eq!(told[0], JobEvent::Hosted { isolation: JobIsolation::WorkerProcess, reason: JobIsolationReason::DefaultPolicy });
    check_transcript("list-zip.txt", &wire(&archive), &told);

    let output = headless(&spec, |_| ());
    assert_eq!(output.status.code(), Some(0));
    check_transcript("list-zip.txt", &wire(&archive), &events(&output.stdout));
}

/// A script reads one line, and does it by name, without our types. It learns from it how the job
/// ended, what the comparison of headers came to, with its end, and why it failed (0052; 0037).
#[test]
fn the_last_line_alone_says_how_it_ended_and_what_became_of_the_archive() {
    let last_line = |archive: &std::path::Path| {
        let output = headless(&serde_json::to_vec(&zip_spec(archive)).unwrap(), |_| ());
        let last = output.stdout.trim_ascii_end().rsplit(|byte| *byte == b'\n').next().unwrap();
        serde_json::from_slice::<serde_json::Value>(last).unwrap()
    };

    let listed = last_line(&corpus().join("zip/dup.zip"));
    let compared = &listed["Finished"]["archive"]["own_headers"]["Compared"];
    assert_eq!((&compared["entries"], &compared["end"]), (&2.into(), &"Finished".into()), "{listed}");
    assert!(listed["Finished"]["outcome"]["Completed"]["committed"]["entries_left_out"].is_u64(), "{listed}");
    assert!(listed["Finished"]["archive"]["error"].is_null(), "{listed}");

    let failed = last_line(&std::env::temp_dir().join("no such archive.zip"));
    assert_eq!(failed["Finished"]["archive"]["own_headers"], "NotCompared", "and no zero that stands for it: {failed}");
    assert!(failed["Finished"]["archive"]["error"]["ArchiveNotOpened"].is_object(), "{failed}");
    assert!(failed["Finished"]["outcome"]["Failed"]["failure"]["what"].is_string(), "{failed}");
}

#[test]
fn a_job_that_fails_or_makes_no_sense_is_seen_by_its_exit_code() {
    let missing = std::env::temp_dir().join("no such archive.zip");
    let output = headless(&serde_json::to_vec(&zip_spec(&missing)).unwrap(), |_| ());
    assert_eq!(output.status.code(), Some(1));
    assert!(matches!(events(&output.stdout).last(), Some(JobEvent::Finished(ArchiveJobOutcome { outcome: JobOutcome::Failed { .. }, .. }))));

    let misspelt = serde_json::to_string(&zip_spec(&missing)).unwrap().replace("\"conflicts\"", "\"conflict\"");
    let output = headless(misspelt.as_bytes(), |_| ());
    assert_eq!((output.status.code(), output.stdout), (Some(2), vec![]));
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(said.contains("unknown field `conflict`"), "{said}");

    // Nobody would answer.
    let asking = JobSpec { prompts: JobPromptRoute::Interactive, ..zip_spec(&corpus().join("zip/dup.zip")) };
    let output = headless(&serde_json::to_vec(&asking).unwrap(), |_| ());
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8(output.stderr).unwrap().contains("unattended"));
}

#[test]
fn a_command_line_that_is_not_understood_is_said_so() {
    let output = worker().arg("backup.zip").output().unwrap();
    assert_eq!((output.status.code(), output.stdout), (Some(2), vec![]));
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(said.contains("`backup.zip`") && said.contains("--help"), "{said}");

    let output = worker().arg("--help").output().unwrap();
    assert!(output.status.success() && String::from_utf8(output.stdout).unwrap().contains("--spec-json"));
}

/// 0036 §7, tests 1 and 6: 1.5 MB of zip that make 380,000 folders, 1900 deep, for 200 entries. By
/// itself the job is refused, and nothing is there; one of its files alone is not; and if its caller
/// knows better all of it is made, without a whole path in memory for each. That was 725 MB, and is
/// 63 in this build.
#[cfg(target_os = "linux")]
#[test]
fn a_small_archive_makes_many_folders_only_if_it_may_and_not_from_memory() {
    use diogenes_archive_model::{EntryPredicate, EntrySelection};
    use diogenes_job_model::JobUnlistedFolderLimit;
    use diogenes_job_proto::{ArchiveJobOutcome, ArchiveJobReport, JobError, JobKind, JobMakes, JobTuning};

    let entries: Vec<_> = (0..200).map(|number| zip::Entry::file(format!("{number:03}{}/f", "/d".repeat(1899)), "")).collect();
    let archive = TemporaryFile::holding(&zip::Zip::of(entries).bytes());
    // In memory if there is such a place: some disks take minutes to remove so many.
    let beside = [Path::new("/dev/shm"), &std::env::temp_dir()].into_iter().find(|folder| folder.is_dir()).unwrap().to_owned();
    let destination = beside.join(format!("diogenes-remembered-{}", std::process::id()));
    std::fs::create_dir(&destination).unwrap();
    let spec = |selection, tuning| {
        let kind = JobKind::Extract { archive: wire(&archive.0), fingerprint: None, held_to: diogenes_job_proto::JobArchiveHold::NoDocument, selection, destination: wire(&destination) };
        serde_json::to_vec(&JobSpec { kind, tuning, ..zip_spec(&archive.0) }).unwrap()
    };
    let is_empty = || std::fs::read_dir(&destination).unwrap().next().is_none();
    let makes = |entries| JobMakes { entries, files: entries, folders: entries * 1900, unlisted_folders: entries * 1900, bytes: Some(0) };
    let says_that_it_makes = |said: &[JobEvent]| said.iter().find_map(|event| if let JobEvent::Planned { makes, .. } = event { *makes } else { None });

    let output = headless(&spec(EntrySelection::All, JobTuning::default()), |_| ());
    let said = events(&output.stdout);
    let refused = JobError::MakesTooManyFolders { archive: wire(&archive.0), entries: 200, folders: 380_000, is_all: true };
    assert!(matches!(said.last(), Some(JobEvent::Finished(ArchiveJobOutcome { archive: ArchiveJobReport { error: Some(error), .. }, .. })) if *error == refused), "{:?}", said.last());
    assert_eq!((says_that_it_makes(&said), output.status.code(), is_empty()), (Some(makes(200)), Some(1), true));

    let one = EntrySelection::Predicate(EntryPredicate { globs: vec!["007/**".to_owned()] });
    let output = headless(&spec(one, JobTuning::default()), |_| ());
    let said = events(&output.stdout);
    assert_eq!((says_that_it_makes(&said), output.status.code(), is_empty()), (Some(makes(1)), Some(0), false));
    assert!(Command::new("rm").arg("-rf").arg(destination.join("007")).status().unwrap().success());

    let spec = spec(EntrySelection::All, JobTuning { unlisted_folders: JobUnlistedFolderLimit::Unlimited, ..JobTuning::default() });

    let mut command = worker();
    let mut worker = command.args(["--spec-json", "-", "--events", "json-lines"]).spawn().unwrap();
    worker.stdin.take().unwrap().write_all(&spec).unwrap();
    let mut output = worker.stdout.take().unwrap();
    let reading = std::thread::spawn(move || {
        let mut said = Vec::new();
        output.read_to_end(&mut said).unwrap();
        said
    });
    // It only grows, and is gone with the process.
    let mut peak = 0;
    while worker.try_wait().unwrap().is_none() {
        let status = std::fs::read_to_string(format!("/proc/{}/status", worker.id())).unwrap_or_default();
        let now = status.lines().find_map(|line| line.strip_prefix("VmHWM:")).and_then(|size| size.trim().strip_suffix("kB")?.trim().parse::<u64>().ok());
        peak = now.unwrap_or(peak);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let end = events(&reading.join().unwrap()).pop();
    let _ = std::process::Command::new("rm").arg("-rf").arg(&destination).status();
    assert!(matches!(&end, Some(JobEvent::Finished(ArchiveJobOutcome { outcome: JobOutcome::Completed { committed, .. }, .. })) if (committed.entries, committed.folders) == (200, 380_000)), "{end:?}");
    println!("at most {} MB", peak / 1024);
    assert!((1..150 * 1024).contains(&peak), "{peak} kB");
}

#[cfg(unix)]
mod interrupted {
    use std::io::{BufRead as _, BufReader};
    use std::path::PathBuf;

    use diogenes_job_model::JobState;
    use diogenes_job_proto::JobStagingPlan;

    use super::*;

    /// The archive is a pipe that nobody writes to, so the job is stuck when it is told.
    #[test]
    fn ctrl_c_stops_the_job_and_removes_what_it_staged() {
        let fifo = TemporaryFile::named("fifo.zip");
        assert!(Command::new("mkfifo").arg(&fifo.0).status().unwrap().success());
        let mut spec = zip_spec(&fifo.0);
        let staging = TemporaryFolder(std::env::temp_dir().join(format!("{}", std::process::id())).join(format!(".diogenes-staging-{:032x}", spec.id.0)));
        std::fs::create_dir_all(staging.0.join("folder")).unwrap();
        spec.staging = JobStagingPlan { directories: vec![wire(&staging.0)] };

        let mut command = worker();
        let mut worker = command.args(["--spec-json", "-", "--events", "json-lines"]).spawn().unwrap();
        worker.stdin.take().unwrap().write_all(&serde_json::to_vec(&spec).unwrap()).unwrap();
        let mut lines = BufReader::new(worker.stdout.take().unwrap()).lines().map(|line| serde_json::from_str::<JobEvent>(&line.unwrap()).unwrap());
        assert!(lines.any(|event| event == JobEvent::StateChanged(JobState::Planning)));

        assert!(Command::new("kill").args(["-INT", &worker.id().to_string()]).status().unwrap().success());
        assert!(matches!(lines.last(), Some(JobEvent::Finished(ArchiveJobOutcome { outcome: JobOutcome::Cancelled { .. }, .. }))));
        assert_eq!(worker.wait().unwrap().code(), Some(4));
        assert!(!staging.0.exists());
    }

    #[derive(Debug)]
    struct TemporaryFolder(PathBuf);

    impl Drop for TemporaryFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
        }
    }
}
