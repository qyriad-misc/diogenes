//! What an entry's file is called on disk, which is not what the archive calls
//! it (0007 D6).

use std::ffi::OsString;

use diogenes_archive_model::EntryPath;
use diogenes_job_proto::DestinationNameChange;
use serde::{Deserialize, Serialize};

/// A name this destination accepts, and everything that was done to get it
/// (0007 D6). Each change becomes a `JobDiagnostic`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestinationName {
    /// Relative to the destination, every component of the entry's path, with
    /// the destination's separator (no ruling says whether it is that or one
    /// component). Data until a file is made with it, so
    /// another platform's names can be computed, and tested, here.
    pub name: OsString,
    pub changes: Vec<DestinationNameChange>,
}

/// Why no file is made for an entry. Never "fixed" (0007 D6): a path that tries
/// to leave the destination is not a spelling mistake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DestinationNameRefusal {
    Absolute,
    ParentTraversal,
    DriveLetter,
    Nul,
    /// The path leads through a link that points out of the destination.
    SymlinkEscape,
}

/// What names a destination accepts: its platform's defaults, refined by the
/// device probe (0007 D6), since a FAT stick on Linux has Windows' rules for
/// characters. Chosen from the *destination's* facts and never from
/// `cfg(target_os)`, so that every platform's rules are tested on each. No
/// ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DestinationNamingRules {
    pub characters: DestinationCharacterRules,
    /// `a` and `A` can both exist.
    pub case_sensitive: bool,
    /// Composed and decomposed forms of one name can both exist.
    pub normalisation_sensitive: bool,
}

impl DestinationNamingRules {
    pub const UNIX: Self = Self { characters: DestinationCharacterRules::Unix, case_sensitive: true, normalisation_sensitive: true };
    pub const MACOS: Self = Self { characters: DestinationCharacterRules::Macos, case_sensitive: false, normalisation_sensitive: false };
    pub const WINDOWS: Self = Self { characters: DestinationCharacterRules::Windows, case_sensitive: false, normalisation_sensitive: true };
}

/// Which of 0007 D6's three sets of rules a name's characters follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DestinationCharacterRules {
    /// The UTF-8 of the decoded name; the stored bytes if decoding was lossy.
    Unix,
    /// As Unix, but the file system refuses what is not UTF-8.
    Macos,
    /// Reserved names and characters, trailing dots and spaces, long paths.
    Windows,
}

/// What the file for `entry` is called at a destination with these rules (0007
/// D6). Pure: it looks at no disk.
///
/// It sees one entry. `CaseFoldCollision`, `NormalisationCollision`,
/// `SymlinkEscape` and `LongPathPrefixed` depend on the other entries or on
/// where the destination is, which 0007's signature does not pass; whoever
/// writes the body has to say who finds those.
///
/// # Panics
///
/// Always, until roadmap package M2.D writes the body.
pub fn destination_name(entry: &EntryPath, rules: &DestinationNamingRules) -> Result<DestinationName, DestinationNameRefusal> {
    unimplemented!("destination_name has only its signature until roadmap package M2.D; asked for {entry:?} under {rules:?}")
}
