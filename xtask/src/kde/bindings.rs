//! `cargo xtask kde-bindings --write | --check`
//!
//! Will write the raw Rust declarations of the KDE binding, or check that the checked-in ones are current (0004 D2.5).
//!
//! Not written yet: roadmap package M1.M owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "kde-bindings --write | --check",
    will: "write the raw Rust declarations of the KDE binding, or check that the checked-in ones are current",
    ruled_by: "0004 D2.5",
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
