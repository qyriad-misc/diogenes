//! That the ruled signatures are the ruled signatures (0008 §3).

use std::sync::Arc;

use diogenes_job_host::{InProcessJobHost, JobHandle, JobHost, WorkerProcessJobHost};
use diogenes_job_model::{JobId, JobProgressSnapshot, JobPromptAnswer, JobPromptId};
use diogenes_job_proto::{ArchiveJobEnd, JobObserver, JobSpec};

#[test]
fn the_signatures_are_as_ruled() {
    let _: fn(&InProcessJobHost, JobSpec, Arc<dyn JobObserver>) -> JobHandle = JobHost::start;
    let _: fn(&JobHandle) -> JobId = JobHandle::id;
    let _: fn(&JobHandle) -> JobProgressSnapshot = JobHandle::progress;
    let _: [fn(&JobHandle); 3] = [JobHandle::pause, JobHandle::resume, JobHandle::cancel];
    let _: fn(&JobHandle, JobPromptId, JobPromptAnswer) = JobHandle::answer;
    let _: fn(&JobHandle) -> ArchiveJobEnd = JobHandle::wait;
}

#[test]
fn both_hosts_are_shared_between_threads_behind_the_one_trait() {
    let hosts: [Arc<dyn JobHost>; 2] = [Arc::new(InProcessJobHost::new()), Arc::new(WorkerProcessJobHost::new())];
    std::thread::spawn(move || assert_eq!(hosts.len(), 2)).join().unwrap();
}
