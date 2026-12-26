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
//!
//! What each platform does with a name, on which versions, and where that is
//! written down: `docs/research/destination-names.md`.

mod claims;
mod same_name;
#[cfg(test)]
mod tests;
mod windows;

pub use claims::{DestinationNameClaims, DestinationNameCollision};
pub(crate) use same_name::NameDifferencesIgnored;

use std::ffi::OsString;
use std::path::{Component, PathBuf};

use diogenes_archive_model::{EntryNameUnits, EntryPath};
use diogenes_job_proto::DestinationNameChange;
use serde::{Deserialize, Serialize};

/// A name this destination accepts, and everything that was done to get it
/// (0007 D6). Each change becomes a `JobDiagnostic`.
///
/// A proposal, and its fields are public so that a caller who knows better can
/// make another: with other [`DestinationNamingRules`], or by putting another
/// name in place of a component. Claims and
/// [`DestinationRoot::enter`](crate::DestinationRoot::enter) ask only what the
/// name is, not where it came from, and `enter` checks it again.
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
    /// Each kind once, however often and in however many components it was done:
    /// a name may be 64 KiB of `?`, and this is said to a person.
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
    /// As Unix, but the file system refuses what is not UTF-8. A `:` is a letter
    /// here, which the Finder shows as `/`.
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
/// A name with several faults is refused for the first of `Absolute`,
/// `DriveLetter`, `ParentTraversal`, `Nul`: where it leads says more about an
/// archive than that it cannot be written. A `..` is refused also where it would
/// lead back inside (`a/../b`), and wherever it stands.
///
/// If decoding was lossy, Unix gets the stored bytes. Where there are none (the
/// archive stores UTF-16, or the backend did not hand them over), and at every
/// other destination, the name keeps the U+FFFD that decoding put in, reported as
/// `InvalidUtf8Replaced`.
///
/// A name that is too long is not shortened: 0007 D6 has no change for that, and
/// a cut name can be another entry's. The system refuses it, by name.
///
/// What it cannot know it never reports (0016 item 3): `CaseFoldCollision` and
/// `NormalisationCollision` are [`DestinationNameClaims`]', `SymlinkEscape` is
/// [`DestinationRoot::enter`](crate::DestinationRoot::enter)'s and
/// [`destination_link_target`]'s, and `LongPathPrefixed` is reported by the root,
/// which knows the full path.
pub fn destination_name(entry: &EntryPath, rules: &DestinationNamingRules) -> Result<DestinationName, DestinationNameRefusal> {
    let spelling = DestinationSpelling::of(entry, rules);
    if spelling.is_absolute() {
        return Err(DestinationNameRefusal::Absolute);
    }
    if spelling.starts_with_a_drive() {
        return Err(DestinationNameRefusal::DriveLetter);
    }
    if spelling.parts().any(|part| part == b"..") {
        return Err(DestinationNameRefusal::ParentTraversal);
    }
    if spelling.has_nul() {
        return Err(DestinationNameRefusal::Nul);
    }

    let mut changes: Vec<_> = spelling.change.into_iter().collect();
    let components = spelling.parts().map(|part| component_for(part, rules, &mut changes)).collect();
    Ok(DestinationName { components, changes })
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
/// A target that stays inside and has a NUL in it is refused as `Nul`. An empty
/// one stays empty, for the system to refuse: nothing it could be made into is
/// what the archive says.
pub fn destination_link_target(
    link: &DestinationName,
    target: &EntryPath,
    rules: &DestinationNamingRules,
) -> Result<PathBuf, DestinationNameRefusal> {
    let spelling = DestinationSpelling::of(target, rules);
    if spelling.is_absolute() || spelling.starts_with_a_drive() {
        return Err(DestinationNameRefusal::SymlinkEscape);
    }
    let climbs = spelling.parts().take_while(|part| *part == b"..").count();
    let folders_above_the_link = link.components.len().saturating_sub(1);
    if climbs > folders_above_the_link || spelling.parts().skip(climbs).any(|part| part == b"..") {
        return Err(DestinationNameRefusal::SymlinkEscape);
    }
    if spelling.has_nul() {
        return Err(DestinationNameRefusal::Nul);
    }

    if spelling.name.is_empty() {
        return Ok(PathBuf::new());
    }
    let mut path: PathBuf = std::iter::repeat_n(Component::ParentDir, climbs).collect();
    // Said of the entry that has the name, if there is one, and there is no place
    // here to say it again.
    let mut changes = Vec::new();
    path.extend(spelling.parts().skip(climbs).map(|part| component_for(part, rules, &mut changes)));
    if path.as_os_str().is_empty() {
        path.push(Component::CurDir);
    }
    Ok(path)
}

/// The units a file is named from, before any rule has looked at them, and what
/// was already done to arrive at them.
#[derive(Debug)]
struct DestinationSpelling<'a> {
    /// UTF-8, except for an entry's stored bytes under Unix' rules.
    name: &'a [u8],
    change: Option<DestinationNameChange>,
    characters: DestinationCharacterRules,
}

impl<'a> DestinationSpelling<'a> {
    fn of(entry: &'a EntryPath, rules: &DestinationNamingRules) -> Self {
        let characters = rules.characters;
        let decoded = entry.decoded.as_bytes();
        if !entry.decoding.lossy {
            return Self { name: decoded, change: None, characters };
        }
        match (characters, entry.stored_units()) {
            // The rules are the destination's, but the string is this system's,
            // and Windows' cannot hold any bytes.
            (DestinationCharacterRules::Unix, Some(EntryNameUnits::Bytes(stored))) if cfg!(unix) => {
                Self { name: stored, change: Some(DestinationNameChange::StoredBytesUsedVerbatim), characters }
            }
            _ => Self { name: decoded, change: Some(DestinationNameChange::InvalidUtf8Replaced), characters },
        }
    }

    fn separates(&self, unit: u8) -> bool {
        match self.characters {
            DestinationCharacterRules::Unix | DestinationCharacterRules::Macos => unit == b'/',
            DestinationCharacterRules::Windows => matches!(unit, b'/' | b'\\'),
        }
    }

    /// The components that name something, `..` among them.
    fn parts(&self) -> impl Iterator<Item = &'a [u8]> {
        self.name.split(|unit| self.separates(*unit)).filter(|part| !matches!(*part, b"" | b"."))
    }

    fn is_absolute(&self) -> bool {
        self.name.first().is_some_and(|unit| self.separates(*unit))
    }

    /// Of the first part and not of the name, since leaving out the `./` of
    /// `./C:/x` would put the drive first.
    fn starts_with_a_drive(&self) -> bool {
        self.characters == DestinationCharacterRules::Windows
            && matches!(self.parts().next(), Some([letter, b':', ..]) if letter.is_ascii_alphabetic())
    }

    fn has_nul(&self) -> bool {
        self.name.contains(&0)
    }
}

/// `part` is not empty, `.` or `..`, and holds no separator of these rules.
fn component_for(part: &[u8], rules: &DestinationNamingRules, changes: &mut Vec<DestinationNameChange>) -> OsString {
    match rules.characters {
        DestinationCharacterRules::Unix | DestinationCharacterRules::Macos => os_string(part),
        // Text already: only Unix' rules take stored bytes.
        DestinationCharacterRules::Windows => windows::component(&String::from_utf8_lossy(part), changes).into(),
    }
}

#[cfg(unix)]
fn os_string(name: &[u8]) -> OsString {
    use std::os::unix::ffi::OsStringExt as _;
    OsString::from_vec(name.to_vec())
}

/// Nothing is lost here: [`DestinationSpelling::of`] takes stored bytes on Unix only.
#[cfg(not(unix))]
fn os_string(name: &[u8]) -> OsString {
    String::from_utf8_lossy(name).into_owned().into()
}
