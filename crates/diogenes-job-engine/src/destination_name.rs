//! What an entry's file is called on disk, which is not what the archive calls
//! it (0007 D6).
//!
//! Three questions about names, each pure, so that every platform's answers can
//! be tested on any (0016 item 3): what one entry is called
//! ([`destination_name`]), what a link may point to
//! ([`destination_link_target`]), and whether two entries want one name
//! ([`DestinationNameClaims`]). None of them keeps a job inside its destination.
//! A name that is harmless as text can still lead through a link, and only the
//! disk knows: that is [`DestinationRoot::enter`](crate::DestinationRoot::enter)'s
//! to refuse, last and for every file.

use std::ffi::OsString;
use std::path::PathBuf;

use diogenes_archive_model::EntryPath;
use diogenes_job_proto::DestinationNameChange;
use serde::{Deserialize, Serialize};

/// A name this destination accepts, and everything that was done to get it
/// (0007 D6). Each change becomes a `JobDiagnostic`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestinationName {
    /// The folders below the destination, and last the entry itself. Each is one
    /// name: never empty, `.` or `..`, and without anything that separates or
    /// names a drive under the rules it was made by. Empty if the entry is the
    /// destination itself (`./`), for which there is nothing to make.
    ///
    /// Parts and not one string, because the separator is the running system's
    /// and the rules are the destination's: a FAT stick on Linux has Windows'
    /// characters and `/` (0016 item 3).
    pub components: Vec<OsString>,
    pub changes: Vec<DestinationNameChange>,
}

impl DestinationName {
    /// Below the destination, with this system's separator. For showing, and for
    /// a function that is given its root apart; joining it to a root and opening
    /// the result is what [`DestinationRoot::enter`](crate::DestinationRoot::enter)
    /// is there to prevent.
    pub fn relative_path(&self) -> PathBuf {
        self.components.iter().collect()
    }
}

/// Why no file is made for an entry. Never "fixed" (0007 D6): a path that tries
/// to leave the destination is not a spelling mistake.
///
/// The first four are about a name alone and come from [`destination_name`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DestinationNameRefusal {
    Absolute,
    ParentTraversal,
    DriveLetter,
    Nul,
    /// The path leads through a link, or the entry is a link whose target may be
    /// outside. Wherever a link in the way points *now*, following it would make
    /// the answer depend on what else is on the disk. From
    /// [`DestinationRoot::enter`](crate::DestinationRoot::enter) and
    /// [`destination_link_target`].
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
/// D6). Pure: it looks at no disk and sees one entry.
///
/// `/` separates, and under Windows' rules `\` does too: elsewhere that is a
/// letter. Empty and `.` components are left out. `DriveLetter` is refused under
/// Windows' rules only; elsewhere `C:` is a name. `EntryPath::hazards` is not
/// consulted: it takes the wider reading, for showing.
///
/// What it cannot know it never reports (0016 item 3): `CaseFoldCollision` and
/// `NormalisationCollision` are [`DestinationNameClaims`]', `SymlinkEscape` is
/// [`DestinationRoot::enter`](crate::DestinationRoot::enter)'s and
/// [`destination_link_target`]'s, and `LongPathPrefixed` is reported by the root,
/// which knows the full path.
///
/// # Panics
///
/// Always, until roadmap package M2.D writes the body.
pub fn destination_name(entry: &EntryPath, rules: &DestinationNamingRules) -> Result<DestinationName, DestinationNameRefusal> {
    unimplemented!("destination_name has only its signature until roadmap package M2.D; asked for {entry:?} under {rules:?}")
}

/// What to write into a link called `link` for its `target` to be the same
/// place at the destination, or `SymlinkEscape` if that may be outside (0007 D6;
/// 0016 item 3). Pure.
///
/// Allowed is a relative target that climbs first and descends after, and climbs
/// no further than `link` is deep: `../lib/x` and not `lib/../x`. The second form
/// is refused even when it looks harmless, because `lib` may itself be a link,
/// and then `..` is not what the text says it is. With that, a chain of links
/// that each pass stays inside.
///
/// The target's parts are renamed as [`destination_name`] renames them, so that
/// the link still finds an entry that had to be. For a hard link it is not this:
/// its target is another entry, entered like one.
///
/// # Panics
///
/// Always, until roadmap package M2.D writes the body.
pub fn destination_link_target(
    link: &DestinationName,
    target: &EntryPath,
    rules: &DestinationNamingRules,
) -> Result<PathBuf, DestinationNameRefusal> {
    unimplemented!("destination_link_target has only its signature until roadmap package M2.D; asked for {link:?} to {target:?} under {rules:?}")
}

/// The names one job has given out, so that two entries that want one are
/// noticed before the second takes it for a file that was there already (0007
/// D6; 0016 item 3).
///
/// Names count as equal by the destination's rules for case and normalisation. A
/// folder may be claimed often, and by the path of an entry inside it. The file
/// system has its own tables for both and the last word: a pair this misses is
/// met by the commit, which never replaces unasked.
///
/// One for a job, in memory a hash for each name and not the name.
#[derive(Debug)]
pub struct DestinationNameClaims {
    rules: DestinationNamingRules,
}

/// Who has the name already (0016 item 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestinationNameCollision {
    /// The entry that claimed it first: "a conflict … naming both entries".
    pub with_ordinal: u64,
    /// `CaseFoldCollision` or `NormalisationCollision`; `None` if the names are
    /// the same.
    pub only_because: Option<DestinationNameChange>,
}

impl DestinationNameClaims {
    pub fn new(rules: DestinationNamingRules) -> Self {
        Self { rules }
    }

    /// Takes `name` for the entry of that ordinal. After an `Err` the name is
    /// still the first entry's, and the second is a conflict under
    /// `JobConflictPolicy`.
    ///
    /// # Panics
    ///
    /// Always, until roadmap package M2.D writes the body.
    pub fn claim(&mut self, name: &DestinationName, is_folder: bool, ordinal: u64) -> Result<(), DestinationNameCollision> {
        unimplemented!(
            "DestinationNameClaims::claim has only its signature until roadmap package M2.D; asked for {name:?} (folder: {is_folder}, entry {ordinal}) under {:?}",
            self.rules,
        )
    }
}
