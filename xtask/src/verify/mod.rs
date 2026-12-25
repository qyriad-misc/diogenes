//! `cargo xtask verify <target>`
//!
//! Will stage a target, run it where this host can, and leave a screenshot and its accessibility and automation dumps (0009 D8; 0001 Deferred 1).
//!
//! Not written yet: roadmap package M1.P owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "verify <target>",
    will: "stage a target, run it where this host can, and leave a screenshot and its accessibility and automation dumps",
    ruled_by: "0009 D8; 0001 Deferred 1",
    roadmap_package: "M1.P",
    module: "xtask/src/verify/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// `verify-windows` is how 0005 spelled the tier-2 driver of `verify
/// windows-*`; the old spelling stays as an alias (0009 D8).
pub const UNWRITTEN_VERIFY_WINDOWS: UnwrittenCommand = UnwrittenCommand {
    spelling: "verify-windows",
    will: "launch the Windows build, dump its UI Automation tree and compare it with WINDOWS_PLAN; \
           it is the old spelling of `verify windows-*`'s tier-2 driver",
    ruled_by: "0005 D9–D10, A3; 0009 D8",
    roadmap_package: "M8.Win-h",
    module: "xtask/src/verify/windows/",
};

pub fn run_verify_windows(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN_VERIFY_WINDOWS))
}
