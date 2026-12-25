//! `cargo xtask matrix --write | --check`
//!
//! Will write `docs/build-matrix.md` from the build model, or fail if the checked-in file is not what it would write (0009 D8, D10).
//!
//! Not written yet: roadmap package M9.C owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "matrix --write | --check",
    will: "write `docs/build-matrix.md` from the build model, or fail if the checked-in file is not what it would write",
    ruled_by: "0009 D8, D10",
    roadmap_package: "M9.C",
    module: "xtask/src/matrix/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// This command's check, as `cargo xtask check` runs it (0009 D8).
pub fn check() -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
