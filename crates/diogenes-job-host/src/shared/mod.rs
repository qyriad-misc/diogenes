//! What the host and the worker both have to do in the same way: speak in frames,
//! remove what a job staged, and say which build they are.
//!
//! `diogenes-job` compiles this directory into itself by its path. The worker may
//! not depend on this crate (0012 "The crates"), and of the crates that both depend on
//! none is about this: the models do no I/O, and the engine knows no host. One source for
//! both is what keeps the two ends from disagreeing (0032 item 6); so nothing in here names
//! an item of either crate.

pub(crate) mod frame;
pub(crate) mod staging;

/// This build, as `build.rs` worked it out from the sources of every crate a job
/// runs through (0008 §2). An app and a worker that say the same were made of the
/// same sources, in however many invocations of Cargo.
pub(crate) const BUILD_ID: &str = env!("DIOGENES_JOB_BUILD_ID");
