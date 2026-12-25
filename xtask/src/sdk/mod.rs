//! `cargo xtask sdk fetch <target> [--write-pin]`
//!
//! Will fetch and verify what a target is compiled against; the only networked step (0009 D8, D5.5).
//!
//! Not written yet. Roadmap package M9.B has `sdk fetch --write-pin` in its
//! "done when"; the roadmap names no owner for this directory (M9.B owns
//! `crates/diogenes-buildkit`, M9.C the other command modules), so who edits
//! it is theirs to settle.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "sdk fetch <target> [--write-pin]",
    will: "fetch and verify what a target is compiled against; the only networked step",
    ruled_by: "0009 D8, D5.5",
    roadmap_package: "M9.B (the fetch is its; the roadmap names no owner for this module)",
    module: "xtask/src/sdk/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
