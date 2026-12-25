//! `cargo xtask kde-vendor --from <checkout> | --check`
//!
//! Will copy the listed generated C++ units from a libqt6c checkout and rewrite VENDOR.toml, or verify every vendored file's hash (0004 D2.4).
//!
//! Not written yet: roadmap package M1.M owns this module.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};

pub const UNWRITTEN: UnwrittenCommand = UnwrittenCommand {
    spelling: "kde-vendor --from <checkout> | --check",
    will: "copy the listed generated C++ units from a libqt6c checkout and rewrite VENDOR.toml, or verify every vendored file's hash",
    ruled_by: "0004 D2.4",
    roadmap_package: "M1.M",
    module: "xtask/src/kde/",
};

pub fn run(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}

/// This command's check, as `cargo xtask check` runs it (0009 D8).
pub fn check() -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN))
}
