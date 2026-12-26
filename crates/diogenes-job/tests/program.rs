//! The worker as a program: what it says to whoever starts it, on the wire byte for byte
//! and on a command line. How it gets on with its host is tested with the host
//! (`crates/diogenes-job-host/tests/worker_process.rs`, `host_death.rs`).

#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

use diogenes_job_model::{JobCommand, JobIsolation, JobIsolationReason, JobPromptRoute};
use diogenes_job_proto::{JobEvent, JobHello, JobOutcome, JobSpec};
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

#[test]
fn a_job_that_fails_or_makes_no_sense_is_seen_by_its_exit_code() {
    let missing = std::env::temp_dir().join("no such archive.zip");
    let output = headless(&serde_json::to_vec(&zip_spec(&missing)).unwrap(), |_| ());
    assert_eq!(output.status.code(), Some(1));
    assert!(matches!(events(&output.stdout).last(), Some(JobEvent::Finished(JobOutcome::Failed { .. }))));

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
        assert!(matches!(lines.last(), Some(JobEvent::Finished(JobOutcome::Cancelled { .. }))));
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
