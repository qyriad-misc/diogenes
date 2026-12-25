//! `cargo xtask sdk fetch <target> [--write-pin]`
//!
//! Will fetch and verify what a target is compiled against; the only networked step (0009 D8, D5.5).
//!
//! Not written yet: roadmap package M9.B owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "sdk fetch <target> [--write-pin]",
    will: "fetch and verify what a target is compiled against; the only networked step",
    ruled_by: "0009 D8, D5.5",
    roadmap_package: "M9.B",
    module: "xtask/src/sdk/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
