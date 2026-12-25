//! The boundary that extraction does not cross (0016 item 3).
//!
//! Everything a job makes in a destination or in staging, it makes through
//! [`DestinationRoot::enter`]. The engine has no other code that creates, renames
//! or links a file there, and must not get any: a check made anywhere else is a
//! check of a name, and by the time the name is used the disk may say otherwise.

use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};

use diogenes_archive::{ArchiveError, JobStageContext};
use diogenes_job_model::JobWirePath;

use crate::{DestinationName, DestinationNameRefusal};

/// A folder that a job writes in and never out of: the destination, or a
/// staging directory.
#[derive(Debug)]
pub struct DestinationRoot {
    path: PathBuf,
}

/// Why something was not made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestinationError {
    /// It would be outside, or might be. `path` is what is in the way, or the
    /// link that points out. The entry is given up on, and never "fixed".
    Escapes { path: JobWirePath, refusal: DestinationNameRefusal },
    /// Something has the name. For a commit that is a conflict to be decided, and
    /// `path` one side of it.
    Taken { path: JobWirePath },
    /// Anything else, a cancel among it.
    Failed(ArchiveError),
}

impl DestinationRoot {
    /// `directory` must exist. The person chose it, so links that lead *to* it
    /// are followed; it is then held open, and is this folder whatever becomes of
    /// its name.
    ///
    /// # Panics
    ///
    /// Always, until roadmap package M2.C writes the body.
    pub fn open(directory: &Path, cx: &JobStageContext) -> Result<Self, DestinationError> {
        unimplemented!("DestinationRoot::open has only its signature until roadmap package M2.C; asked for {directory:?} with {cx:?}")
    }

    /// **The function that keeps extraction inside its destination.** The place
    /// for `name` below this root, with the folders on the way made if they are
    /// missing.
    ///
    /// What the body must guarantee, on every platform:
    ///
    /// - It goes from the held root one component at a time, and each folder is
    ///   opened relative to the one before and *held*, so that what was checked
    ///   is what is used.
    /// - It never goes through a link, wherever that points and whoever made it:
    ///   an entry of this archive, or the person last year. That is
    ///   `SymlinkEscape`, and never a reason to replace the link.
    /// - On Windows a link is a reparse point whose tag is a *name surrogate*
    ///   (junctions, symbolic links). Others are ordinary folders with a filter
    ///   behind them: a OneDrive folder is one, and is a usual place to extract
    ///   to.
    /// - It checks the components again (none empty, `.` or `..`, none with a
    ///   separator of the running system), because it cannot know who made `name`.
    ///
    /// `name` is not the root itself: that has nothing to make.
    ///
    /// # Panics
    ///
    /// Always, until roadmap package M2.C writes the body.
    pub fn enter(&self, name: &DestinationName, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        unimplemented!("DestinationRoot::enter has only its signature until roadmap package M2.C; asked for {name:?} in {:?} with {cx:?}", self.path)
    }

    /// Looks through a tree that a facility staged, before any of it is
    /// committed (0007 D4.5; 0008 A3). Follows no link. Refuses a link whose
    /// target [`destination_link_target`](crate::destination_link_target) would,
    /// a device, a socket, and a file with more names than the tree holds, since
    /// the others are outside.
    ///
    /// It says what the facility left in staging, and cannot say what it did
    /// elsewhere: that is the facility's own to prevent, and is why no delegate
    /// ships before it has passed the escape corpus (0016 item 3).
    ///
    /// # Panics
    ///
    /// Always, until roadmap package M2.C writes the body.
    pub fn vet(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        unimplemented!("DestinationRoot::vet has only its signature until roadmap package M2.C; asked for {:?} with {cx:?}", self.path)
    }
}

/// A name in a folder that is known to be inside, and held. The only thing that
/// can make, or move, a file there.
///
/// Each method acts on the name itself and never on what a link of that name
/// points to; none replaces what is there, and says [`DestinationError::Taken`].
/// Replacing is a decision somebody made about one conflict, and a function of its
/// own in M2.C's hands.
#[derive(Debug)]
pub struct DestinationSlot {
    parent: PathBuf,
    name: OsString,
}

impl DestinationSlot {
    /// For messages, and for a [`DestinationApplier`](diogenes_archive::DestinationApplier),
    /// which works by path on what was just staged.
    pub fn path(&self) -> PathBuf {
        self.parent.join(&self.name)
    }

    /// A new, empty file.
    ///
    /// # Panics
    ///
    /// Always, until roadmap package M2.C writes the body; so do the methods
    /// below.
    pub fn create_file(&self, cx: &JobStageContext) -> Result<File, DestinationError> {
        self.not_yet("create_file", cx)
    }

    /// `Ok` also if a folder, and not a link to one, is there: folders merge.
    pub fn create_folder(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.not_yet("create_folder", cx)
    }

    /// `target` from [`destination_link_target`](crate::destination_link_target).
    pub fn create_link(&self, target: &Path, cx: &JobStageContext) -> Result<(), DestinationError> {
        let _ = target;
        self.not_yet("create_link", cx)
    }

    /// A second name for `existing`, which must be a file of this job's and not a
    /// link.
    pub fn create_hard_link(&self, existing: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
        let _ = existing;
        self.not_yet("create_hard_link", cx)
    }

    /// Moves what is `staged` to this name in one step, if the name is free (0008
    /// §5, "no-replace"): a file, or a whole folder.
    pub fn commit(&self, staged: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
        let _ = staged;
        self.not_yet("commit", cx)
    }

    fn not_yet(&self, method: &str, cx: &JobStageContext) -> ! {
        unimplemented!("DestinationSlot::{method} has only its signature until roadmap package M2.C; asked of {:?} with {cx:?}", self.path())
    }
}
