//! `cargo xtask explain <target> [--from <host>] [--require <cap>…]`
//!
//! Will print each build step, its disposition and its `because`, before anything compiles (0009 D8, D6).
//!
//! Not written yet: roadmap package M9.C owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "explain <target> [--from <host>] [--require <cap>…]",
    will: "print each build step, its disposition and its `because`, before anything compiles",
    ruled_by: "0009 D8, D6",
    roadmap_package: "M9.C",
    module: "xtask/src/explain/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
