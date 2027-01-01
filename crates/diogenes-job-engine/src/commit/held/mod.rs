//! A folder that is held open, and what can be done to one name in it.
//!
//! The whole of what this engine asks of a system to make, move or remove a file.
//! Every function takes a folder that is held and *one* name in it, never a path: so
//! there is nothing for the system to resolve but that name, and what it does with a
//! link of that name is said each time. What the systems promise, and where that is
//! written: `docs/research/commit-and-containment.md`.
//!
//! The names were checked by whoever calls this ([`crate::destination_root`]).

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub(crate) use unix::HeldFolder;
#[cfg(windows)]
pub(crate) use windows::{HeldFolder, replace_file};

/// What going one folder down came to.
#[derive(Debug)]
pub(crate) enum FolderStep {
    Folder(HeldFolder),
    /// Wherever it leads, and whoever made it.
    Link,
    NotAFolder,
    Missing,
}

/// What has a name, itself and not what it may point to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamedKind {
    File,
    Folder,
    /// On Windows a reparse point whose tag is a name surrogate: a junction too.
    Link,
    /// A device, a pipe, a socket.
    Other,
}

/// More than its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NamedThing {
    pub(crate) kind: NamedKind,
    /// Of one volume: two names with the same number are one file.
    pub(crate) file: u64,
    /// How many names the file has, wherever they are.
    pub(crate) names: u64,
}

/// When something was last changed, and a new name is a change too, by the clock of the disk it is on. Nobody
/// sets it, as they can the time that a file shows. Only for asking which of two things on one disk came first:
/// the numbers are the system's own, the larger unit first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ChangedAt(pub(crate) i64, pub(crate) i64);

/// How sure a rename was that the name was free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenamedHow {
    /// The system looked and renamed in one step: nothing can have been lost.
    InOneStep,
    /// The file system cannot, so somebody looked first. What took the name between
    /// the two is gone.
    #[cfg_attr(windows, expect(dead_code, reason = "every file system there can"))]
    AfterLooking,
}
