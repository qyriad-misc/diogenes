//! The job worker: the process a job runs in by default, exchanging
//! length-prefixed frames with its host over stdin and stdout, and the
//! headless entry point (`--spec-json … --events json-lines`) (0008 §1.3, §2).
//!
//! It links no GUI library. Backends are crates, not features (0009 D4.3):
//! the floor everywhere; the `dlopen` backends on every Linux build, where
//! 0007's candidate table and not the link decides whether they are
//! consulted; the macOS and Windows delegates on their own OS; and
//! `kde-kio-archive` behind the one Cargo feature this crate has.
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
