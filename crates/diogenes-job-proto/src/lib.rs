//! The job boundary as data: every type that crosses between the app and
//! a job, whether the job runs in a worker process or in-process. All of it
//! is `Debug + Clone + Serialize + Deserialize`, with no closure, `Arc` or
//! `Instant`; no I/O and no threads happen here (0008 §2–§3).
//!
//! Nothing is implemented here yet: roadmap package M0.2b
//! (`docs/roadmap.md`).
