//! The job worker: the process a job runs in by default, exchanging
//! length-prefixed frames with its host over stdin and stdout, and the
//! headless entry point (`--spec-json … --events json-lines`) (0008 §1.3, §2).
//!
//! It links no GUI library. It registers no backend: the engine runs every
//! job among `diogenes-archive-candidates`' one list, which is where
//! backends are linked. This crate has exactly one Cargo feature,
//! `kde-kio-archive`, which forwards to that crate (0009 D4.3; 0012 C3).
//!
//! Nothing is implemented here yet: roadmap package M2.A
//! (`docs/roadmap.md`).

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!(
        "diogenes-job: there is nothing to run yet. This program is roadmap package M2.A \
         (docs/roadmap.md)."
    );
    ExitCode::from(EXIT_NOT_YET_IMPLEMENTED)
}

/// Not success: nothing here may look as if it had worked.
const EXIT_NOT_YET_IMPLEMENTED: u8 = 1;
