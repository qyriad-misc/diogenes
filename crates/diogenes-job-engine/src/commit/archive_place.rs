//! Where an archive that a job makes or changes goes, and its staging (0008 §5,
//! `WholeArchive`).

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use diogenes_archive::JobStageContext;
use diogenes_archive_model::JobArchiveFingerprint;
use diogenes_job_model::{JobSyscall, JobWirePath};
use diogenes_job_proto::{JobDiagnostic, JobDurability, JobError, JobStagingPlan};

use super::held::NamedKind;
use super::job_destination::{no_staging_named, path_here};
use super::remove::{Removing, remove_tree, staging_stays};
use crate::destination_root::{failed, marked, wire};
use crate::local_archive::timestamp;
use crate::{DestinationAccess, DestinationError, DestinationName, DestinationRoot, DestinationSlot};

/// What the staged archive is called in the staging directory.
const STAGED: &str = "archive";
/// And what the old one is called there while they change places.
#[cfg(windows)]
const SET_ASIDE: &str = "original";

/// What becomes of an archive that is complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobArchiveCommit {
    /// It is a new one, and nothing may have its name.
    New,
    /// It takes the place of the one the job was about.
    Replace,
}

/// Why an archive did not get its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobArchiveCommitError {
    /// Nothing has changed, and what was staged is of no use to anybody. `Taken` for a new
    /// archive whose name something has.
    NotCommitted(DestinationError),
    /// It is finished, and the person can put it in its place by hand: one of
    /// `JobError::ReplaceLeft…`, which says what is where.
    LeftToThePerson(Box<JobError>),
}

impl From<DestinationError> for JobArchiveCommitError {
    fn from(error: DestinationError) -> Self {
        Self::NotCommitted(error)
    }
}

impl From<JobError> for JobArchiveCommitError {
    fn from(error: JobError) -> Self {
        Self::LeftToThePerson(Box::new(error))
    }
}

/// The place of one archive.
///
/// [`begin`](Self::begin) says where to write it, in a staging directory beside its
/// place, or, where no directory may be made, as a file of the same name with `.part`
/// (0008 A26). [`commit`](Self::commit) puts it in its place. Until then, and if that
/// fails, whatever was there is there.
#[derive(Debug)]
pub struct JobArchivePlace {
    archive: PathBuf,
    staging: PathBuf,
    staging_file: PathBuf,
    staged: Mutex<StagedArchive>,
}

#[derive(Debug, Default)]
struct StagedArchive {
    place: Option<StagedAs>,
    /// The staging directory, held: whatever has its name by the time of the commit.
    directory: Option<DestinationRoot>,
    /// Somebody was told that it is there and to put it in its place by hand.
    is_to_be_kept: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StagedAs {
    InADirectory,
    AsAFile,
}

impl JobArchivePlace {
    /// Touches nothing yet.
    pub fn new(archive: &JobWirePath, staging: &JobStagingPlan) -> Result<Self, Box<JobError>> {
        let files = staging.sibling_files();
        let (Some(directory), Some(file)) = (staging.directories.first(), files.first()) else { return Err(no_staging_named(archive)) };
        Ok(Self { archive: path_here(archive)?, staging: path_here(directory)?, staging_file: path_here(file)?, staged: Mutex::default() })
    }

    /// What could be left behind once [`begin`](Self::begin) was called.
    pub fn staging(&self) -> Vec<JobWirePath> {
        vec![wire(&self.staging), wire(&self.staging_file)]
    }

    /// Makes the staging, and an empty file in it whose path it returns: for an
    /// [`ArchiveSink`](diogenes_archive::ArchiveSink).
    ///
    /// It tries the directory first. "Not permitted" and "no access" are what a folder says
    /// that lets us have one file and no more (a document portal), and then the sibling
    /// file will do, which is said in a diagnostic: G1 holds as before.
    pub fn begin(&self, cx: &JobStageContext) -> Result<JobWirePath, DestinationError> {
        let directory = slot_of(&self.staging, cx)?;
        // One that is to replace another gets that one's access when it is complete. Until
        // then nobody knows who may read it.
        let is_there = marked(cx, JobSyscall::ReadMetadata, &self.archive, || Ok(self.archive.symlink_metadata().is_ok()))?;
        let access = if is_there { DestinationAccess::OWNER_ALONE } else { DestinationAccess::AS_USUAL };
        let (folder, name) = directory.held();
        match marked(cx, JobSyscall::CreateDirectory, &self.staging, || Ok(folder.make_private_folder(name)))? {
            Ok(()) => {
                self.staged().place = Some(StagedAs::InADirectory);
                let made = directory.open_folder(cx)?;
                self.staged().directory = Some(made.clone());
                let staged = slot_in(&made, STAGED.as_ref(), cx)?;
                staged.create_file_for(access, cx)?;
                Ok(wire(&staged.path()))
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                slot_of(&self.staging_file, cx)?.create_file_for(access, cx)?;
                self.staged().place = Some(StagedAs::AsAFile);
                let because = format!(
                    "no folder may be made beside “{}”, so the archive is written to a file there until it is complete: if the job is ended by force, “{}” can be left behind",
                    self.archive.display(),
                    self.staging_file.display(),
                );
                cx.note(JobDiagnostic::GuaranteeDegraded { because });
                Ok(wire(&self.staging_file))
            }
            Err(error) => marked(cx, JobSyscall::CreateDirectory, &self.staging, || Err(error)),
        }
    }

    /// Gives the staged archive, which is complete and closed, its name. Returns what it is
    /// then known by.
    ///
    /// If it takes another's place it gets that one's permissions, and is on the disk
    /// before it does so if `durability` says so. If the archive is a link, what it
    /// leads to is replaced and the link stays.
    pub fn commit(&self, how: JobArchiveCommit, durability: JobDurability, cx: &JobStageContext) -> Result<JobArchiveFingerprint, JobArchiveCommitError> {
        let staged_path = match self.staged().place {
            Some(StagedAs::InADirectory) => self.staging.join(STAGED),
            Some(StagedAs::AsAFile) => self.staging_file.clone(),
            None => return Err(failed(JobSyscall::Rename, &self.staging, &io::Error::new(io::ErrorKind::NotFound, "nothing was staged")).into()),
        };
        let directory = self.staged().directory.clone();
        let staged = match directory {
            Some(directory) => slot_in(&directory, STAGED.as_ref(), cx)?,
            None => slot_of(&staged_path, cx)?,
        };
        let place = match how {
            JobArchiveCommit::New => slot_of(&self.archive, cx)?,
            // The person's own link, followed as it was when the archive was read.
            JobArchiveCommit::Replace => match marked(cx, JobSyscall::ReadMetadata, &self.archive, || Ok(std::fs::canonicalize(&self.archive)))? {
                Ok(archive) => slot_of(&archive, cx)?,
                // Somebody took the old one away meanwhile, so the new one is all there is.
                Err(error) => {
                    self.staged().is_to_be_kept = true;
                    return Err(JobError::ReplaceLeftNameVacant { archive: wire(&self.archive), original: None, staged: wire(&staged_path), error: error.to_string() }.into());
                }
            },
        };
        // Windows' own function would put a folder aside too, and that is removed afterwards.
        if how == JobArchiveCommit::Replace && !matches!(place.kind(cx)?, Some(NamedKind::File)) {
            let error = io::Error::other("what has this name now is no file");
            return Err(self.left_original(&place, &staged, &error));
        }
        let is_to_be_synced = durability != JobDurability::None;

        let complete = {
            let (folder, name) = staged.held();
            let file = marked(cx, JobSyscall::Open, &staged_path, || if cfg!(windows) { File::options().read(true).write(true).open(&staged_path) } else { folder.open_file(name) })?;
            if how == JobArchiveCommit::Replace
                && let Err(error) = marked(cx, JobSyscall::Write, &staged_path, || Ok(take_over_permissions(&file, &place.path())))?
            {
                let because = format!("“{}” may now belong to somebody else, or be open to others than before, because its old owner and permissions could not be kept: {error}", place.path().display());
                cx.note(JobDiagnostic::GuaranteeDegraded { because });
            }
            if is_to_be_synced {
                marked(cx, JobSyscall::Sync, &staged_path, || file.sync_all())?;
            }
            marked(cx, JobSyscall::ReadMetadata, &staged_path, || file.metadata())?
        };

        match how {
            JobArchiveCommit::New => place.commit(&staged, cx)?,
            JobArchiveCommit::Replace => self.replace(&place, &staged, cx)?,
        }
        // The archive is there, so nothing from here on is a failure.
        if is_to_be_synced && let Err(error) = marked(cx, JobSyscall::Sync, &place.path(), || Ok(place.held().0.sync()))? {
            let because = format!("“{}” is complete, but the disk did not confirm its name, so the change can be lost if the power fails now: {error}", place.path().display());
            cx.note(JobDiagnostic::GuaranteeDegraded { because });
        }
        // As it is under its name, or else as it was before it had it.
        let there = marked(cx, JobSyscall::ReadMetadata, &place.path(), || Ok(place.path().symlink_metadata()))?.unwrap_or(complete);
        Ok(JobArchiveFingerprint { size: there.len(), modified: there.modified().ok().and_then(timestamp), zip_central_directory: None })
    }

    #[cfg(not(windows))]
    fn replace(&self, place: &DestinationSlot, staged: &DestinationSlot, cx: &JobStageContext) -> Result<(), JobArchiveCommitError> {
        let (folder, name) = place.held();
        let (from, existing) = staged.held();
        // Not `DestinationSlot::replace`, which copies to another disk under the final name:
        // the old archive may be the only one there is.
        let renamed = marked(cx, JobSyscall::Rename, &place.path(), || Ok(folder.rename_over(name, from, existing)))?;
        renamed.map_err(|error| self.left_original(place, staged, &error))
    }

    /// With a name to put the old one aside under, "the replaced file still exists with a
    /// different name" in the worst case, and not "no longer exists".
    #[cfg(windows)]
    fn replace(&self, place: &DestinationSlot, staged: &DestinationSlot, cx: &JobStageContext) -> Result<(), JobArchiveCommitError> {
        use windows_sys::Win32::Foundation::{ERROR_UNABLE_TO_MOVE_REPLACEMENT, ERROR_UNABLE_TO_MOVE_REPLACEMENT_2};

        let aside = (self.staged().place == Some(StagedAs::InADirectory)).then(|| self.staging.join(SET_ASIDE));
        let replaced = marked(cx, JobSyscall::Rename, &place.path(), || Ok(super::held::replace_file(&place.path(), &staged.path(), aside.as_deref())))?;
        let Err(error) = replaced else { return Ok(()) };
        let vacant = |original: Option<&Path>| {
            self.staged().is_to_be_kept = true;
            JobError::ReplaceLeftNameVacant { archive: wire(&place.path()), original: original.map(wire), staged: wire(&staged.path()), error: error.to_string() }.into()
        };
        Err(match error.raw_os_error().map(|code| code as u32) {
            Some(ERROR_UNABLE_TO_MOVE_REPLACEMENT) if aside.is_none() => vacant(None),
            Some(ERROR_UNABLE_TO_MOVE_REPLACEMENT_2) => vacant(aside.as_deref()),
            _ => self.left_original(place, staged, &error),
        })
    }

    fn left_original(&self, place: &DestinationSlot, staged: &DestinationSlot, error: &io::Error) -> JobArchiveCommitError {
        self.staged().is_to_be_kept = true;
        JobError::ReplaceLeftOriginal { archive: wire(&place.path()), staged: wire(&staged.path()), error: error.to_string() }.into()
    }

    /// The end of every job, whatever became of it. Removes the staging, unless an error
    /// told somebody to keep the finished archive in it. Returns what is still there and
    /// should not be.
    pub fn remove_what_is_not_kept(&self, cx: &JobStageContext) -> Vec<JobWirePath> {
        let (place, is_to_be_kept) = {
            let mut staged = self.staged();
            // Windows removes nothing that is held.
            staged.directory = None;
            (staged.place.take(), staged.is_to_be_kept)
        };
        let Some(place) = place.filter(|_| !is_to_be_kept) else { return Vec::new() };
        let path = match place {
            StagedAs::InADirectory => &self.staging,
            StagedAs::AsAFile => &self.staging_file,
        };
        let removed = slot_of(path, cx).map_err(|error| error.to_string()).and_then(|slot| {
            let (folder, name) = slot.held();
            remove_tree(folder, path.parent().unwrap_or(path), name, Removing::of(cx)).map_err(|error| error.to_string())
        });
        let Err(error) = removed else { return Vec::new() };
        cx.note(staging_stays(path, &error));
        vec![wire(path)]
    }

    fn staged(&self) -> MutexGuard<'_, StagedArchive> {
        self.staged.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The slot of a path that a person or the host chose, whose folder is followed wherever
/// it is.
fn slot_of(path: &Path, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else { return Err(DestinationError::Taken { path: wire(path) }) };
    slot_in(&DestinationRoot::open(folder, cx)?, name, cx)
}

fn slot_in(folder: &DestinationRoot, name: &OsStr, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
    folder.enter(&DestinationName { components: vec![OsString::from(name)], changes: Vec::new() }, cx)
}

/// A rename gives the name to another file, which is nobody's idea of changing an archive
/// that others may read, or may not.
#[cfg(unix)]
fn take_over_permissions(file: &File, from: &Path) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, fchown};

    let (old, new) = (std::fs::metadata(from)?, file.metadata()?);
    let owned = if (old.uid(), old.gid()) == (new.uid(), new.gid()) { Ok(()) } else { fchown(file, Some(old.uid()), Some(old.gid())) };
    // After the owner: a change of owner can take some of these away.
    file.set_permissions(std::fs::Permissions::from_mode(old.mode() & 0o7777))?;
    owned
}

/// `ReplaceFileW` does it.
#[cfg(not(unix))]
fn take_over_permissions(_file: &File, _from: &Path) -> io::Result<()> {
    Ok(())
}
