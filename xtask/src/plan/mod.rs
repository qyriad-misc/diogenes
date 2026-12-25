//! `cargo xtask plan --write | --check | --explain <platform> <wire-id> | --report`
//!
//! Will resolve the definition for all four platforms and write, check, explain or summarise the plans under `plans/` (0001 D3.3–D3.5).
//!
//! Not written yet: roadmap package M1.E owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "plan --write | --check | --explain <platform> <wire-id> | --report",
    will: "resolve the definition for all four platforms and write, check, explain or summarise the plans under `plans/`",
    ruled_by: "0001 D3.3–D3.5",
    roadmap_package: "M1.E",
    module: "xtask/src/plan/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// This command's check, as `cargo xtask check` runs it (0009 D8).
pub fn check() -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
