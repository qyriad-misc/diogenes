//! The job hosts: [`JobHost`], the host that spawns `diogenes-job` as a
//! worker process, the host that runs a job in-process, and the staging
//! journal (0008 §2, §5).
//!
//! It depends on the engine only for the in-process host, and on no toolkit
//! (0008 §2). Both hosts call `run_job`, so both know the same candidates
//! (0012 C3).
//!
//! What a caller can choose is [`JobHostConfig`]. An app calls [`sweep_in_background`] once
//! when it starts, for what jobs of an earlier run may have left.
//!
//! A job, by module: `scheduling` lets it wait or run, `hosting` sees it from there to its
//! end, `in_process` or `worker_process` (with `worker_child`) carries what is said, and
//! `journal` remembers what it may leave. No module assumes that the app has a window
//! (0027).
//!
//! And [`FilePlaces`], which no job needs: it asks off the UI thread where a file is, so that
//! a file which is opened by two paths is one document (0066). It is here because asking a
//! disk that may never answer is this crate's trade.

mod config;
mod device;
mod handle;
mod hosting;
mod in_process;
mod journal;
mod places;
mod scheduling;
mod shared;
mod worker_child;
mod worker_process;

use std::fmt::Debug;
use std::sync::Arc;

use diogenes_job_proto::{JobObserver, JobSpec};

pub use config::{JobClassLimits, JobHostConfig, JobIsolationPolicy, JobWorkerLocation, JobWorkerUnavailablePolicy};
pub use handle::JobHandle;
pub use in_process::InProcessJobHost;
pub use journal::{sweep, sweep_in_background};
pub use places::{FilePlaceNotFound, FilePlaces};
pub use worker_process::WorkerProcessJobHost;

/// What starts and supervises jobs (0008 §3).
pub trait JobHost: Debug + Send + Sync {
    /// Starts a job, or queues it, and returns at once.
    ///
    /// Performs NO I/O on the calling thread, which may be the UI thread (the
    /// journal may live on a slow home). Failures arrive as `JobEnd::NotStarted`
    /// (0008 §3): there is always a handle, and `observer` always hears of an
    /// end, exactly once and last. Its first event is `JobEvent::Hosted`. A job that
    /// had to wait hears that before it waits; if there is then no worker for it, it
    /// hears a second one, which holds.
    ///
    /// `observer` is called on the host's threads, and may be before this
    /// returns. The host keeps it until it has told it of the end.
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle;
}
