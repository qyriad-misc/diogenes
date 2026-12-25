//! The job boundary as data: the specification of a job, its one typed
//! event stream and its outcome, whether the job runs in a worker process
//! or in-process; and the `JobObserver` trait. All of the data is `Debug +
//! Clone + Serialize + Deserialize`, with no closure, `Arc` or `Instant`;
//! no I/O and no threads happen here (0008 §2–§3; 0012 C4).
//!
//! What a view or a commander reads about a job is not here but below, in
//! `diogenes-job-model`, which names no archive type. This crate depends on
//! both data crates and re-exports neither (0012 "The crates", E1).
//!
//! Nothing is implemented here yet: roadmap package M0.2b
//! (`docs/roadmap.md`).
