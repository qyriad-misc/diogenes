//! The job hosts: [`JobHost`], the host that spawns `diogenes-job` as a
//! worker process, the host that runs a job in-process, and the staging
//! journal (0008 §2, §5).
//!
//! It depends on the engine only for the in-process host, and on no toolkit
//! (0008 §2). Both hosts call `run_job`, so both know the same candidates
//! (0012 C3).
//!
//! These are the signatures only (roadmap package M0.3c). Whatever has no body
//! yet panics, naming the package that owns it: M1.I for [`InProcessJobHost`]
//! and [`JobHandle`], M2.A for [`WorkerProcessJobHost`] and the journal. M2.A
//! also adds `JobHostConfig`, 0008's place for the limits and policies a caller
//! can change, in `src/config.rs` (0016 item 6; `docs/roadmap.md`).

mod handle;
mod in_process;
mod worker_process;

use std::fmt::Debug;
use std::sync::Arc;

use diogenes_job_proto::{JobObserver, JobSpec};

pub use handle::JobHandle;
pub use in_process::InProcessJobHost;
pub use worker_process::WorkerProcessJobHost;

/// What starts and supervises jobs (0008 §3).
pub trait JobHost: Debug + Send + Sync {
    /// Starts a job, or queues it, and returns at once.
    ///
    /// Performs NO I/O on the calling thread, which may be the UI thread (the
    /// journal may live on a slow home). Failures arrive as `JobEnd::NotStarted`
    /// (0008 §3): there is always a handle, and `observer` always hears of an
    /// end, exactly once and last. Its first event is `JobEvent::Hosted`.
    ///
    /// `observer` is called on the host's threads, and may be before this
    /// returns. The host keeps it until it has told it of the end.
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle;
}
