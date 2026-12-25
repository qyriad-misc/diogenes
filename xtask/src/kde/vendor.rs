//! `cargo xtask kde-vendor [--check]`
//!
//! Will vendor the generated C++ units of the KDE binding, or check them against their recorded hashes (0004 D2).
//!
//! Not written yet: roadmap package M1.M owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "kde-vendor [--check]",
    will: "vendor the generated C++ units of the KDE binding, or check them against their recorded hashes",
    ruled_by: "0004 D2",
    roadmap_package: "M1.M",
    module: "xtask/src/kde/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// This command's check, as `cargo xtask check` runs it (0009 D8).
pub fn check() -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
