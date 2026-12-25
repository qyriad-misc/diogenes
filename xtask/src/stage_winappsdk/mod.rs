//! `cargo xtask stage-winappsdk [--write]`
//!
//! Will unpack the Windows App SDK package into the files a Windows build stages, and write the reg-free WinRT class list (0005 D8–D9).
//!
//! Not written yet: roadmap package M8.Win-a owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "stage-winappsdk [--write]",
    will: "unpack the Windows App SDK package into the files a Windows build stages, and write the reg-free WinRT class list",
    ruled_by: "0005 D8–D9",
    roadmap_package: "M8.Win-a",
    module: "xtask/src/stage_winappsdk/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
