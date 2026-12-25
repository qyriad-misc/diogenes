//! A job on a thread of this process.

use std::sync::Arc;

use diogenes_job_proto::{JobObserver, JobSpec};

use crate::{JobHandle, JobHost};

/// Runs each job on threads of the calling process (0008 §1.3): for tests, for
/// a platform rule that forbids the worker, and when the worker cannot be
/// started. It cannot kill a job, so a thread stuck in the kernel leaks until
/// its call returns (0008 §3); and a crash in a backend is the app's.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct InProcessJobHost {}

impl InProcessJobHost {
    pub fn new() -> Self {
        Self {}
    }
}

impl JobHost for InProcessJobHost {
    /// # Panics
    ///
    /// Always, until roadmap package M1.I writes the body.
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        unimplemented!("InProcessJobHost::start has only its signature until roadmap package M1.I; asked for {:?} for {observer:?}", spec.kind)
    }
}
