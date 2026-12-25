//! `cargo xtask check-platform-sources`
//!
//! Will fail on any non-Rust source file that is not on the allow-list with its justification (0006 D6.1).
//!
//! Not written yet: roadmap package M9.H owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "check-platform-sources",
    will: "fail on any non-Rust source file that is not on the allow-list with its justification",
    ruled_by: "0006 D6.1",
    roadmap_package: "M9.H",
    module: "xtask/src/check_platform_sources/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// This command's check, as `cargo xtask check` runs it (0009 D8).
pub fn check() -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
