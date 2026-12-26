//! The real worker with another engine: `engine.rs` beside this in the place of `run_job`.
//!
//! All else is `diogenes-job`'s own code: how it greets, listens, tells, dies and holds its
//! children together. That code calls `diogenes_job_engine::run_job`, and here that name is this
//! crate, which has a function of that name and the rest from the real one.

extern crate diogenes_job_engine as the_real_engine;
extern crate self as diogenes_job_engine;

#[path = "../../../diogenes-job/src/children.rs"]
mod children;
mod engine;
#[path = "../../../diogenes-job/src/hosted.rs"]
mod hosted;
#[allow(dead_code, reason = "the host's and the worker's")]
#[path = "../../src/shared/mod.rs"]
mod shared;
#[path = "../../../diogenes-job/src/standard_streams.rs"]
mod standard_streams;

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

pub use engine::run as run_job;
pub use the_real_engine::{JobLink, remove_staged};

fn main() -> ExitCode {
    // `--journal <FILE>`, or nothing.
    hosted::serve_a_host(std::env::args_os().nth(2).map(PathBuf::from))
}

fn complain(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}
