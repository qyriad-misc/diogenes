//! Where an extraction writes, as this package needs it from M2.C.
//!
//! The pipeline never makes, moves or removes anything on a disk: it asks here, by
//! [`DestinationName`], and whoever implements this goes through
//! [`DestinationRoot::enter`](crate::DestinationRoot::enter) each time (0016 item 3).
//! It takes names and not [`DestinationSlot`](crate::DestinationSlot)s, because a slot
//! holds folders open, and ten thousand entries may be waiting for one answer.

use std::fmt::Debug;
use std::fs::File;
use std::path::{Path, PathBuf};

use diogenes_archive::JobStageContext;
use diogenes_job_model::JobWirePath;

use crate::{DestinationError, DestinationName, DestinationNamingRules, JobDeviceFacts};

/// The two trees an extraction writes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ExtractionPlace {
    /// The job's own, beside what it will be committed to. Mirrors the destination.
    Staging,
    /// Where the person wanted it.
    Destination,
}

/// The destination of one job and its staging directory.
///
/// What every implementation must hold to:
///
/// - Nothing is replaced but by [`replace`](Self::replace). A name that is taken is
///   [`DestinationError::Taken`], by whatever it is taken: a file, a link (which is
///   not followed), a folder. So is a name behind something that is not a folder.
/// - Folders on the way to a name are made. It remembers which it made in the
///   destination, for [`remove_what_is_not_kept`](Self::remove_what_is_not_kept).
/// - Every system call is marked with the context it is given, and its errors carry
///   the path: a destination may stop answering at any of them.
/// - It is called from many threads at once, for different names.
pub(crate) trait ExtractionPlaces: Debug + Send + Sync {
    /// Asked once, on a stage's thread, before the plan is made. May do I/O.
    fn facts(&self, cx: &JobStageContext) -> Result<ExtractionPlacesFacts, DestinationError>;

    /// What could be left behind from [`begin`](Self::begin) on: the staging
    /// directory, as the host named and journalled it.
    fn staging(&self) -> Vec<JobWirePath>;

    /// Makes the staging directory. Not called if the plan stages nothing.
    fn begin(&self, cx: &JobStageContext) -> Result<(), DestinationError>;

    fn create_file(&self, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<File, DestinationError>;

    /// `Ok` also if a folder, and not a link to one, is there.
    fn create_folder(&self, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// `target` from [`destination_link_target`](crate::destination_link_target).
    fn create_link(&self, place: ExtractionPlace, name: &DestinationName, target: &Path, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// `existing` is a file this job committed to, or left at, that name in
    /// `existing_place`.
    fn create_hard_link(
        &self,
        place: ExtractionPlace,
        name: &DestinationName,
        existing_place: ExtractionPlace,
        existing: &DestinationName,
        cx: &JobStageContext,
    ) -> Result<(), DestinationError>;

    /// Moves what is staged as `staged` to `name`, in one step and only if that is
    /// free. A file, a link, or, for the top folder of a job that makes one, a folder.
    /// `place` is `Staging` for a second entry of one name in a tree that is not
    /// committed yet.
    fn commit(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// The same over what is there, because somebody decided so. Never over a folder:
    /// that is [`DestinationError::Taken`] still.
    fn replace(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// Removes one file or link. `Ok` if there is none.
    fn discard(&self, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// The end of every job, whatever became of it: removes the staging directory
    /// with all that is in it. If `job_was_stopped`, also those folders it made in the
    /// destination that are empty (0008 §4, "Directories"). Returns what is still
    /// there and should not be. Its context never cancels.
    fn remove_what_is_not_kept(&self, job_was_stopped: bool, cx: &JobStageContext) -> Vec<JobWirePath>;

    /// For messages, and for looking at a file that is there.
    fn path(&self, place: ExtractionPlace, name: &DestinationName) -> PathBuf;
}

/// What the plan and the names depend on.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExtractionPlacesFacts {
    pub(crate) device: JobDeviceFacts,
    pub(crate) can_stage: bool,
    pub(crate) naming: DestinationNamingRules,
}
