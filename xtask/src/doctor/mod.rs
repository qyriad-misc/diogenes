//! `cargo xtask doctor [<target>]`
//!
//! Will print this host's route, holes and probe results for each target, and its pins against what was found (0009 D8, D6).
//!
//! Not written yet: roadmap package M9.C owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "doctor [<target>]",
    will: "print this host's route, holes and probe results for each target, and its pins against what was found",
    ruled_by: "0009 D8, D6",
    roadmap_package: "M9.C",
    module: "xtask/src/doctor/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
