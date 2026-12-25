//! `cargo xtask kde-check`
//!
//! Will hold the KDE binding's hand-written supplement to its budget and its table (0004 D4).
//!
//! Not written yet: roadmap package M1.M owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "kde-check",
    will: "hold the KDE binding's hand-written supplement to its budget and its table",
    ruled_by: "0004 D4",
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
