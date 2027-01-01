//! Where an extraction writes, as the pipeline needs it, and the one that is real
//! ([`JobDestination`]).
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

use crate::{DestinationAccess, DestinationError, DestinationName, DestinationNamingRules, JobDestination, JobDestinationEnding, JobDestinationFacts, JobDestinationReplaced, JobDestinationTree, JobDeviceFacts};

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
/// - Folders on the way to a name are made. It counts, with the context it is given, those that it
///   makes where the job's folders are to be. It remembers which it made in the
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

    /// Open to nobody else than `access` says, from the start.
    fn create_file(&self, place: ExtractionPlace, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<File, DestinationError>;

    /// `Ok` also if a folder, and not a link to one, is there. `access` as for a file, also
    /// if the job made it earlier with a wider one.
    fn create_folder(&self, place: ExtractionPlace, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// An entry stands for this folder, so it stays if the job is not stopped, whatever
    /// comes of the entries in it.
    fn keep_folder(&self, place: ExtractionPlace, name: &DestinationName);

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
    /// that is [`DestinationError::Taken`] still. What was there before.
    fn replace(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError>;

    /// The same with a file of the destination in the place of a staged one: for a job that
    /// stages nothing.
    fn replace_from_beside(&self, written: &DestinationName, name: &DestinationName, cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError>;

    /// Removes one file or link. `Ok` if there is none.
    fn discard(&self, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// Removes from the staging the empty folders that no entry stands for, before the top
    /// folder is committed with all that is in it (0036 §5). An error is only of having
    /// been told to stop, or of there being no staging.
    fn drop_unlisted_folders_from_staging(&self, cx: &JobStageContext) -> Result<(), DestinationError>;

    /// The end of every job, whatever became of it: removes the staging directory
    /// with all that is in it; and in the destination those folders it made that are empty,
    /// all of them if the job was stopped, and those that no entry stands for if something
    /// was left out (0008 §4, "Directories"; 0036 §5). Marks and counts each thing it
    /// removes. Returns what is still there and should not be. Its context never cancels.
    fn remove_what_is_not_kept(&self, ending: JobDestinationEnding, cx: &JobStageContext) -> Vec<JobWirePath>;

    /// Folders in the destination that this job made and that are there still. Of all of the job after
    /// [`remove_what_is_not_kept`](Self::remove_what_is_not_kept).
    fn folders_there(&self) -> u64;

    /// How many of the entries that [`keep_folder`](Self::keep_folder) was told of have no folder any more.
    /// Likewise after the removal, which takes them back only from a job that was stopped.
    fn entries_taken_back(&self) -> u64;

    /// For messages, and for looking at a file that is there.
    fn path(&self, place: ExtractionPlace, name: &DestinationName) -> PathBuf;
}

/// What the plan and the names depend on.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExtractionPlacesFacts {
    pub(crate) device: JobDeviceFacts,
    pub(crate) can_stage: bool,
    pub(crate) naming: DestinationNamingRules,
    /// `None`: there is no limit, or it is not said.
    pub(crate) free_bytes: Option<u64>,
    pub(crate) free_files: Option<u64>,
}

impl From<ExtractionPlace> for JobDestinationTree {
    fn from(place: ExtractionPlace) -> Self {
        match place {
            ExtractionPlace::Staging => Self::Staging,
            ExtractionPlace::Destination => Self::Destination,
        }
    }
}

impl ExtractionPlaces for JobDestination {
    fn facts(&self, cx: &JobStageContext) -> Result<ExtractionPlacesFacts, DestinationError> {
        let JobDestinationFacts { device, can_stage, naming, free_bytes, free_files } = self.facts(cx)?;
        Ok(ExtractionPlacesFacts { device, can_stage, naming, free_bytes, free_files })
    }

    fn staging(&self) -> Vec<JobWirePath> {
        self.staging()
    }

    fn begin(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.begin(cx)
    }

    fn create_file(&self, place: ExtractionPlace, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<File, DestinationError> {
        self.create_file_for(place.into(), name, access, cx)
    }

    fn create_folder(&self, place: ExtractionPlace, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.create_folder_for(place.into(), name, access, cx)
    }

    fn keep_folder(&self, place: ExtractionPlace, name: &DestinationName) {
        self.keep_folder(place.into(), name);
    }

    fn create_link(&self, place: ExtractionPlace, name: &DestinationName, target: &Path, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.create_link(place.into(), name, target, cx)
    }

    fn create_hard_link(
        &self,
        place: ExtractionPlace,
        name: &DestinationName,
        existing_place: ExtractionPlace,
        existing: &DestinationName,
        cx: &JobStageContext,
    ) -> Result<(), DestinationError> {
        self.create_hard_link(place.into(), name, existing_place.into(), existing, cx)
    }

    fn commit(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.commit(staged, place.into(), name, cx)
    }

    fn replace(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError> {
        self.replace(staged, place.into(), name, cx)
    }

    fn replace_from_beside(&self, written: &DestinationName, name: &DestinationName, cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError> {
        self.replace_from_beside(written, name, cx)
    }

    fn discard(&self, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.discard(place.into(), name, cx)
    }

    fn drop_unlisted_folders_from_staging(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.drop_unlisted_folders_from_staging(cx)
    }

    fn remove_what_is_not_kept(&self, ending: JobDestinationEnding, cx: &JobStageContext) -> Vec<JobWirePath> {
        self.remove_what_is_not_kept(ending, cx)
    }

    fn folders_there(&self) -> u64 {
        self.folders_there()
    }

    fn entries_taken_back(&self) -> u64 {
        self.entries_taken_back()
    }

    fn path(&self, place: ExtractionPlace, name: &DestinationName) -> PathBuf {
        self.path(place.into(), name)
    }
}
