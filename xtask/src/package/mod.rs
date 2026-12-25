//! `cargo xtask package <target> [--deliverable …] [--prefix …] [--destdir …] [--libexecdir …] [--require <cap>…] [--allow-host-sdk <reason>]`
//!
//! Will produce a target's deliverables from the product table (0009 D8, D9).
//!
//! Not written yet: roadmap package M9.C owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "package <target> [--deliverable …] [--prefix …] [--destdir …] [--libexecdir …] [--require <cap>…] [--allow-host-sdk <reason>]",
    will: "produce a target's deliverables from the product table",
    ruled_by: "0009 D8, D9",
    roadmap_package: "M9.C",
    module: "xtask/src/package/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// `bundle --require shortcuts` is how 0006 spelled `package macos-aarch64
/// --require shortcuts`; the old spelling stays as an alias (0009 D8).
pub const UNWRITTEN_BUNDLE: UnwrittenCommand = UnwrittenCommand {
    spelling: "bundle --require shortcuts",
    will: "do what `package macos-aarch64 --require shortcuts` does; it is that command's old spelling",
    ruled_by: "0006 A3; 0009 D8",
    roadmap_package: "M9.C",
    module: "xtask/src/package/",
};

pub fn run_bundle(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN_BUNDLE))
}
