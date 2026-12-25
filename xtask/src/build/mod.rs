//! `cargo xtask build <target>`
//!
//! Will build one target's product binaries, one Cargo invocation each, as the build model resolves it for this host (0009 D7, D8).
//!
//! Not written yet: roadmap package M9.C owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "build <target>",
    will: "build one target's product binaries, one Cargo invocation each, as the build model resolves it for this host",
    ruled_by: "0009 D7, D8",
    roadmap_package: "M9.C",
    module: "xtask/src/build/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
