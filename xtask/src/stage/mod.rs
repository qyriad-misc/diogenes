//! `cargo xtask stage <target>`
//!
//! Will lay a built target out as installed under `target/stage/<target>/`, which is what runs (0009 D7.1, D8).
//!
//! Not written yet: roadmap package M1.P owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "stage <target>",
    will: "lay a built target out as installed under `target/stage/<target>/`, which is what runs",
    ruled_by: "0009 D7.1, D8",
    roadmap_package: "M1.P",
    module: "xtask/src/stage/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
