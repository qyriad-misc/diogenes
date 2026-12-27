//! An app with nothing but its jobs, for the tests that end one, or run two
//! (`tests/host_death.rs`).
//!
//! ```text
//! host_process run <STATE-DIRECTORY> <WORKER> <SPEC-JSON>          run a job
//! host_process run-paused <STATE-DIRECTORY> <WORKER> <SPEC-JSON>   run one that is paused from the start
//! host_process sweep <STATE-DIRECTORY>                             what an app does when it starts
//! ```
//!
//! It prints each thing it hears on a line, as `Debug` has it.

use std::path::PathBuf;
use std::sync::Arc;

use diogenes_job_host::{JobHost, JobHostConfig, JobWorkerLocation, JobWorkerUnavailablePolicy, WorkerProcessJobHost, sweep};
use diogenes_job_model::{JobEnd, JobProgressSnapshot};
use diogenes_job_proto::{ArchiveJobEnding, JobEvent, JobObserver};

#[derive(Debug)]
struct PrintingObserver;

impl JobObserver for PrintingObserver {
    fn progress(&self, _: &JobProgressSnapshot) {}

    fn event(&self, event: &JobEvent) {
        println!("{event:?}");
    }

    fn ended(&self, end: &JobEnd, archive: Option<&ArchiveJobEnding>) {
        println!("{end:?}, {archive:?}");
    }
}

fn main() {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    match &arguments[..] {
        [verb, state_directory, worker, spec] if ["run", "run-paused"].iter().any(|run| verb.as_os_str() == *run) => {
            let host = WorkerProcessJobHost::with(JobHostConfig {
                state_directory: Some(state_directory.clone()),
                worker: JobWorkerLocation::At(worker.clone()),
                on_worker_unavailable: JobWorkerUnavailablePolicy::Refuse,
                ..JobHostConfig::default()
            });
            let spec = serde_json::from_str(&std::fs::read_to_string(spec).unwrap()).unwrap();
            let handle = host.start(spec, Arc::new(PrintingObserver));
            if verb.as_os_str() == "run-paused" {
                handle.pause();
            }
            handle.wait();
        }
        [verb, state_directory] if verb.as_os_str() == "sweep" => sweep(state_directory, &mut |finding| println!("{finding:?}")),
        other => panic!("{other:?}: see the source"),
    }
}
