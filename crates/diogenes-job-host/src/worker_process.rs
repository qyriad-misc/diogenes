//! A job in a process of its own.

use std::sync::Arc;

use diogenes_job_proto::{JobObserver, JobSpec};

use crate::{JobHandle, JobHost};

/// Runs each job in a `diogenes-job` process of its own, and supervises it
/// (0008 §1.3): the default. A crash or a hang there ends the job and not the
/// app, and there is always a survivor who knows what to clean up.
///
/// The worker is found relative to the running executable;
/// `DIOGENES_JOB_WORKER` overrides that for development (0008 "Consequences",
/// Motion 09; 0009 D7.6).
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct WorkerProcessJobHost {}

impl WorkerProcessJobHost {
    pub fn new() -> Self {
        Self {}
    }
}

impl JobHost for WorkerProcessJobHost {
    /// # Panics
    ///
    /// Always, until roadmap package M2.A writes the body.
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        unimplemented!("WorkerProcessJobHost::start has only its signature until roadmap package M2.A; asked for {:?} for {observer:?}", spec.kind)
    }
}
