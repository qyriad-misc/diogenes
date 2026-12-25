//! `cargo xtask windows-identity`
//!
//! Will pack, and given a certificate sign, the Windows identity package from `plans/windows/` (0005 D8–D9).
//!
//! Not written yet: roadmap package M8.Win-a owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "windows-identity",
    will: "pack, and given a certificate sign, the Windows identity package from `plans/windows/`",
    ruled_by: "0005 D8–D9",
    roadmap_package: "M8.Win-a",
    module: "xtask/src/windows_identity/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
