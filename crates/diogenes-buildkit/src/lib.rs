//! The build's I/O: toolchain probes, the SDK fetch, the `cc` and Swift
//! helpers, staging, and the linked-closure check. A dependency of `xtask`
//! and a build-dependency of build scripts (0009 D2–D4, D7.4).
//!
//! | Module | What it does |
//! |---|---|
//! | [`targets`] | reads `targets/<name>.toml`, and says what `flake.lock` pinned |
//! | [`probe`] | how a probe that found nothing says so |
//! | [`closure`] | what a linked file asks the loader for, and whether it may |
//! | [`staging`] | lays files out as installed |
//!
//! The SDK fetch and the `cc` and Swift helpers are roadmap package M9.B's
//! (`docs/roadmap.md`).

pub mod closure;
pub mod probe;
pub mod staging;
pub mod targets;

use std::fmt;
use std::path::{Path, PathBuf};

/// A file or directory that could not be read, written or understood.
#[derive(Debug)]
pub struct BuildFileError {
    /// "read", "remove": what was tried.
    pub doing: &'static str,
    pub path: PathBuf,
    pub problem: String,
}

impl BuildFileError {
    pub(crate) fn new(doing: &'static str, path: &Path, problem: impl fmt::Display) -> Self {
        Self { doing, path: path.to_owned(), problem: problem.to_string() }
    }
}

impl fmt::Display for BuildFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not {} {}: {}", self.doing, self.path.display(), self.problem)
    }
}

impl std::error::Error for BuildFileError {}
