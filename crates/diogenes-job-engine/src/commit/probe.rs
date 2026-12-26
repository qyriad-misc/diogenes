//! What a destination can do, found out by doing it.
//!
//! A table of file systems would be a guess about versions, mount options and what a
//! server on the other side allows. Trying costs a few calls, in the staging directory,
//! where nobody looks and whose name is journalled.

use std::ffi::OsStr;

use super::held::{HeldFolder, RenamedHow};
use crate::{DestinationAccess, DestinationCharacterRules, DestinationNamingRules, JobDeviceAnswer};

/// What is found in `folder`, which is empty and is empty again afterwards.
#[derive(Debug, Clone, Copy)]
pub(super) struct ProbedFolder {
    pub(super) atomic_no_replace: JobDeviceAnswer,
    pub(super) naming: DestinationNamingRules,
}

/// The platform's defaults, for a folder in which nothing can be tried.
pub(super) const NAMING_HERE: DestinationNamingRules = if cfg!(windows) {
    DestinationNamingRules::WINDOWS
} else if cfg!(target_os = "macos") {
    DestinationNamingRules::MACOS
} else {
    DestinationNamingRules::UNIX
};

/// Whatever cannot be tried stays the platform's default, or unknown.
pub(super) fn probe(folder: &HeldFolder) -> ProbedFolder {
    let make = |name: &str| folder.create_file(OsStr::new(name), DestinationAccess::OWNER_ALONE).map(drop);
    let remove = |name: &str| drop(folder.remove_file(OsStr::new(name)));
    let is_there = |name: &str| folder.look_at(OsStr::new(name)).is_ok_and(|thing| thing.is_some());

    let atomic_no_replace = match make("probe").and_then(|()| folder.rename_if_free("renamed".as_ref(), folder, "probe".as_ref())) {
        Ok(RenamedHow::InOneStep) => JobDeviceAnswer::Yes,
        Ok(RenamedHow::AfterLooking) => JobDeviceAnswer::No,
        Err(_) => JobDeviceAnswer::Unknown,
    };
    remove("probe");
    remove("renamed");

    let mut naming = NAMING_HERE;
    if make("Case").is_ok() {
        naming.case_sensitive = !is_there("cASE");
    }
    remove("Case");
    if make("\u{e9}").is_ok() {
        naming.normalisation_sensitive = !is_there("e\u{301}");
    }
    remove("\u{e9}");
    // A stick from a Windows machine takes no `?` here either. Windows itself always has
    // Windows' rules, for the sake of its other programs.
    if !cfg!(windows) {
        match make("what?") {
            Ok(()) => remove("what?"),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => naming.characters = DestinationCharacterRules::Windows,
            Err(_) => {}
        }
    }
    ProbedFolder { atomic_no_replace, naming }
}
