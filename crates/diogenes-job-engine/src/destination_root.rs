//! The boundary that extraction does not cross (0016 item 3).
//!
//! Everything a job makes in a destination or in staging, it makes through
//! [`DestinationRoot::enter`]. The engine has no other code that creates, renames
//! or links a file there, and must not get any: a check made anywhere else is a
//! check of a name, and by the time the name is used the disk may say otherwise.
//! `tests/only_commit_makes_files.rs` reads the source and holds it to that.
//!
//! What it rests on, for each system: `docs/research/commit-and-containment.md`.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::File;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use diogenes_archive::{ArchiveError, JobStageContext};
use diogenes_archive_model::{ArchiveReported, EntryMetadata, EntryUnixAttributes};
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath};
use diogenes_job_proto::JobDiagnostic;

use crate::commit::held::{FolderStep, HeldFolder, NamedKind, RenamedHow};
use crate::commit::moved::move_across;
use crate::{DestinationName, DestinationNameRefusal};

/// How often a folder is made again that somebody removes as soon as it is there.
const TRIES_TO_MAKE_A_FOLDER: u32 = 16;

/// Who but its owner may use something that a job makes, at the most (0032 item 19).
///
/// It holds from the moment the thing is there, since what is closed to others afterwards
/// was open to them until then. The person's `umask` can only take more away. It is about
/// others alone: that the owner may read and write is needed to finish the file, and that
/// something is read-only or can be run is an attribute, which appliers give it (0007 D6).
///
/// Where a file system or Windows knows no such modes, it says nothing: there a new file
/// is for whoever its folder is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DestinationAccess {
    /// Of a Unix mode, the six bits for the group and everybody.
    others: u32,
}

impl DestinationAccess {
    /// As any program makes a file: what the `umask` leaves.
    pub const AS_USUAL: Self = Self { others: 0o077 };
    pub const OWNER_ALONE: Self = Self { others: 0 };

    /// As the archive says of the entry. One that says nothing is made as usual.
    pub fn listed(entry: &EntryMetadata) -> Self {
        match &entry.unix {
            ArchiveReported::Reported(EntryUnixAttributes { mode: Some(mode), .. }) => Self { others: mode & 0o077 },
            _ => Self::AS_USUAL,
        }
    }

    /// Only who may by both.
    pub(crate) fn and(self, other: Self) -> Self {
        Self { others: self.others & other.others }
    }

    #[cfg(unix)]
    pub(crate) fn file_mode(self) -> u32 {
        0o600 | self.others & 0o066
    }

    #[cfg(unix)]
    pub(crate) fn folder_mode(self) -> u32 {
        0o700 | self.others
    }
}

/// A folder that a job writes in and never out of: the destination, or a
/// staging directory.
#[derive(Debug, Clone)]
pub struct DestinationRoot {
    path: PathBuf,
    held: Arc<HeldFolder>,
    /// Whether somebody has been told that a commit here can lose something. Once is
    /// enough: it is of the file system and not of the entry.
    said_what_is_weaker: Arc<AtomicBool>,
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
    /// There can be no such file here, now or later: a name or the whole path is longer than
    /// the system takes, or a character is one that the file system does not know. The rules
    /// for names cannot mend that (0007 amendment 44), and trying again does not help.
    NoSuchName { path: JobWirePath, error: String },
    /// Anything else, a cancel among it.
    Failed(ArchiveError),
}

/// For the log. What a person is told is made of what is typed.
impl fmt::Display for DestinationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Escapes { path, refusal } => write!(f, "“{}” is in the way: {refusal:?}", path.os.to_string_lossy()),
            Self::Taken { path } => write!(f, "something is called “{}” already", path.os.to_string_lossy()),
            Self::NoSuchName { path, error } => write!(f, "nothing can be called “{}”: {error}", path.os.to_string_lossy()),
            Self::Failed(error) => error.fmt(f),
        }
    }
}

impl DestinationRoot {
    /// `directory` must exist. The person chose it, so links that lead *to* it
    /// are followed; it is then held open, and is this folder whatever becomes of
    /// its name.
    pub fn open(directory: &Path, cx: &JobStageContext) -> Result<Self, DestinationError> {
        // For messages, and for whoever works by path: the current folder may change.
        let path = std::path::absolute(directory).unwrap_or_else(|_| directory.to_owned());
        let held = marked(cx, JobSyscall::Open, &path, || HeldFolder::open(&path))?;
        Ok(Self { path, held: Arc::new(held), said_what_is_weaker: Arc::default() })
    }

    /// **The function that keeps extraction inside its destination.** The place
    /// for `name` below this root, with the folders on the way made if they are
    /// missing.
    ///
    /// What the body guarantees, on every platform:
    ///
    /// - It goes from the held root one component at a time, and each folder is
    ///   opened relative to the one before and *held*, so that what was checked
    ///   is what is used. (On Linux the kernel does the same for the whole way in
    ///   one call, if nothing has to be made or refused.)
    /// - It never goes through a link, wherever that points and whoever made it:
    ///   an entry of this archive, or the person last year. That is
    ///   `SymlinkEscape`, and never a reason to replace the link.
    /// - On Windows a link is a reparse point whose tag is a *name surrogate*
    ///   (junctions, symbolic links). Others are ordinary folders with a filter
    ///   behind them: a OneDrive folder is one, and is a usual place to extract
    ///   to.
    /// - It checks the components again, because it cannot know who made `name`:
    ///   none is empty, `.` or `..`, none has a separator of the running system or
    ///   a NUL. On Windows none has a `:` either, which would name a stream of
    ///   another file or a drive, and none ends in a dot or a space, which every
    ///   function that takes a path drops.
    /// - It makes nothing so deep that no other program could open it by its path.
    ///   The system would say so of the path, and is only ever given one name.
    ///
    /// `name` is not the root itself: that has nothing to make.
    ///
    /// If somebody *moves* a folder out of the destination while this holds it, what
    /// is made then goes with it. That is where they put the folder that was asked
    /// for, and not somewhere the archive chose.
    pub fn enter(&self, name: &DestinationName, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        self.enter_telling(name, cx, &mut |_| ())
    }

    /// `made` is called for each folder this had to make, from the top down, with how deep it
    /// lies: 1 for one in the root itself. Its name is the one before that in `name`.
    pub(crate) fn enter_telling(&self, name: &DestinationName, cx: &JobStageContext, made: &mut dyn FnMut(usize)) -> Result<DestinationSlot, DestinationError> {
        self.go_to(name, cx, Some(made)).map(|slot| slot.expect("folders that are missing are made"))
    }

    /// The same without making anything: `None` if there is no such folder.
    pub(crate) fn find(&self, name: &DestinationName, cx: &JobStageContext) -> Result<Option<DestinationSlot>, DestinationError> {
        self.go_to(name, cx, None)
    }

    fn go_to(&self, name: &DestinationName, cx: &JobStageContext, mut made: Option<&mut dyn FnMut(usize)>) -> Result<Option<DestinationSlot>, DestinationError> {
        cx.checkpoint().map_err(|cancelled| DestinationError::Failed(cancelled.into()))?;
        let full_path = || self.path.join(name.relative_path());
        if let Some(refusal) = name.components.iter().find_map(|component| refusal_of(component)) {
            return Err(DestinationError::Escapes { path: wire(&full_path()), refusal });
        }
        let Some((last, folders)) = name.components.split_last() else {
            return Err(DestinationError::Taken { path: wire(&self.path) });
        };
        let length = length_of(&self.path) + name.components.iter().map(|component| 1 + length_of(component.as_ref())).sum::<usize>();
        if length >= HeldFolder::LONGEST_PATH {
            let too_long = io::Error::new(io::ErrorKind::InvalidFilename, format!("its path would have {length} characters, and none longer than {} can be opened", HeldFolder::LONGEST_PATH - 1));
            return Err(error_at(JobSyscall::Open, &full_path(), &too_long));
        }

        let slot = |parent, parent_path| Some(DestinationSlot { parent, parent_path, name: last.clone(), said_what_is_weaker: self.said_what_is_weaker.clone() });
        if folders.is_empty() {
            return Ok(slot(self.held.clone(), self.path.clone()));
        }
        let parent_path = self.path.join(folders.iter().collect::<PathBuf>());
        {
            let _inside = cx.entering(JobSyscallSite { call: JobSyscall::Open, path: wire(&parent_path) });
            if let Some(parent) = self.held.descend(folders) {
                return Ok(slot(Arc::new(parent), parent_path));
            }
        }

        let (mut at, mut path) = (self.held.clone(), self.path.clone());
        for (above, folder) in folders.iter().enumerate() {
            // For each: there can be two thousand, and on NTFS making them takes longer than a
            // cancelled job has to stop.
            cx.checkpoint().map_err(|cancelled| DestinationError::Failed(cancelled.into()))?;
            path.push(folder);
            let mut tries = 0;
            at = loop {
                match marked(cx, JobSyscall::Open, &path, || at.step(folder))? {
                    FolderStep::Folder(next) => break Arc::new(next),
                    FolderStep::Link => return Err(DestinationError::Escapes { path: wire(&path), refusal: DestinationNameRefusal::SymlinkEscape }),
                    FolderStep::NotAFolder => return Err(DestinationError::Taken { path: wire(&path) }),
                    FolderStep::Missing if made.is_none() => return Ok(None),
                    FolderStep::Missing if tries == TRIES_TO_MAKE_A_FOLDER => return Err(failed(JobSyscall::Open, &path, &io::ErrorKind::NotFound.into())),
                    FolderStep::Missing => {}
                }
                tries += 1;
                match marked(cx, JobSyscall::CreateDirectory, &path, || at.make_folder(folder, DestinationAccess::AS_USUAL)) {
                    Ok(()) => made.iter_mut().for_each(|made| made(above + 1)),
                    // Another thread's, or anybody's. What it is, the next look says.
                    Err(DestinationError::Taken { .. }) => {}
                    Err(error) => return Err(error),
                }
            };
        }
        Ok(slot(at, path))
    }

    /// Looks through a tree that a facility staged, before any of it is
    /// committed (0007 D4.5; 0008 A3). Follows no link. Refuses a link whose
    /// target [`destination_link_target`](crate::destination_link_target) would,
    /// a device, a pipe, a socket, and a file with more names than the tree holds,
    /// since the others are outside.
    ///
    /// It says what the facility left in staging, and cannot say what it did
    /// elsewhere: that is the facility's own to prevent, and is why no delegate
    /// ships before it has passed the escape corpus (0016 item 3).
    pub fn vet(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        let refused = |path: &Path| Err(DestinationError::Escapes { path: wire(path), refusal: DestinationNameRefusal::SymlinkEscape });
        // Files with several names: how many, and how many of them were seen. Where the
        // first was, to say something of.
        let mut several: HashMap<u64, (u64, u64, PathBuf)> = HashMap::new();
        // By their names and not held: a tree may be deeper than a process may hold.
        let mut to_do: Vec<Vec<OsString>> = vec![Vec::new()];
        while let Some(components) = to_do.pop() {
            cx.checkpoint().map_err(|cancelled| DestinationError::Failed(cancelled.into()))?;
            let below: PathBuf = components.iter().collect();
            let folder_path = self.path.join(&below);
            let mut folder = self.held.clone();
            for component in &components {
                folder = match marked(cx, JobSyscall::Open, &folder_path, || folder.step(component))? {
                    FolderStep::Folder(next) => Arc::new(next),
                    // It was a folder when it was listed.
                    _ => return refused(&folder_path),
                };
            }

            for (name, kind) in marked(cx, JobSyscall::ReadMetadata, &folder_path, || folder.names(usize::MAX))? {
                let path = folder_path.join(&name);
                match kind {
                    NamedKind::Folder => to_do.push([&components[..], &[name]].concat()),
                    NamedKind::Other => return refused(&path),
                    NamedKind::Link => {
                        let target = marked(cx, JobSyscall::ReadMetadata, &path, || folder.link_target(&name))?;
                        if !stays_inside(&target, components.len()) {
                            return refused(&path);
                        }
                    }
                    NamedKind::File => {
                        let Some(thing) = marked(cx, JobSyscall::ReadMetadata, &path, || folder.look_at(&name))? else { continue };
                        if thing.names > 1 {
                            several.entry(thing.file).or_insert((thing.names, 0, path)).1 += 1;
                        }
                    }
                }
            }
        }
        match several.into_values().find(|(names, seen, _)| names > seen) {
            Some((_, _, path)) => refused(&path),
            None => Ok(()),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn held(&self) -> &HeldFolder {
        &self.held
    }

    /// Somebody else has said it, or will.
    pub(crate) fn it_is_known_what_is_weaker(&self) {
        self.said_what_is_weaker.store(true, Ordering::Relaxed);
    }
}

/// A name in a folder that is known to be inside, and held. The only thing that
/// can make, or move, a file there.
///
/// Each method acts on the name itself and never on what a link of that name
/// points to. None replaces what is there, and says [`DestinationError::Taken`],
/// but for [`replace`](Self::replace), which is for when somebody has decided so
/// about one conflict.
#[derive(Debug)]
pub struct DestinationSlot {
    parent: Arc<HeldFolder>,
    parent_path: PathBuf,
    name: OsString,
    said_what_is_weaker: Arc<AtomicBool>,
}

impl DestinationSlot {
    /// For messages, and for a [`DestinationApplier`](diogenes_archive::DestinationApplier),
    /// which works by path on what was just staged.
    pub fn path(&self) -> PathBuf {
        self.parent_path.join(&self.name)
    }

    /// A new, empty file.
    pub fn create_file(&self, cx: &JobStageContext) -> Result<File, DestinationError> {
        self.create_file_for(DestinationAccess::AS_USUAL, cx)
    }

    /// The same, open to nobody else than `access` says from the start.
    pub fn create_file_for(&self, access: DestinationAccess, cx: &JobStageContext) -> Result<File, DestinationError> {
        marked(cx, JobSyscall::Open, &self.path(), || self.parent.create_file(&self.name, access))
    }

    /// `Ok` also if a folder, and not a link to one, is there: folders merge.
    pub fn create_folder(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.create_folder_telling(DestinationAccess::AS_USUAL, cx).map(drop)
    }

    /// Whether it was this that made it. One that is there keeps the access it has.
    pub(crate) fn create_folder_telling(&self, access: DestinationAccess, cx: &JobStageContext) -> Result<bool, DestinationError> {
        match marked(cx, JobSyscall::CreateDirectory, &self.path(), || self.parent.make_folder(&self.name, access)) {
            Ok(()) => Ok(true),
            Err(DestinationError::Taken { path }) => match self.kind(cx)? {
                Some(NamedKind::Folder) => Ok(false),
                _ => Err(DestinationError::Taken { path }),
            },
            Err(error) => Err(error),
        }
    }

    /// Closes a folder that this job made to whomever `access` leaves out.
    pub(crate) fn limit_folder(&self, access: DestinationAccess, cx: &JobStageContext) -> Result<(), DestinationError> {
        marked(cx, JobSyscall::CreateDirectory, &self.path(), || self.parent.limit_folder(&self.name, access))
    }

    /// `target` from [`destination_link_target`](crate::destination_link_target). Where
    /// a link has to say whether it leads to a folder (Windows), it says what is there
    /// now, and to a file if nothing is.
    pub fn create_link(&self, target: &Path, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.create_link_to(target, cfg!(windows) && self.parent_path.join(target).is_dir(), cx)
    }

    pub(crate) fn create_link_to(&self, target: &Path, is_a_folder: bool, cx: &JobStageContext) -> Result<(), DestinationError> {
        marked(cx, JobSyscall::Open, &self.path(), || self.parent.create_link(&self.name, target, is_a_folder))
    }

    /// A second name for `existing`, which must be a file of this job's and not a
    /// link.
    pub fn create_hard_link(&self, existing: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
        match existing.kind(cx)? {
            Some(NamedKind::File) => marked(cx, JobSyscall::Open, &self.path(), || self.parent.create_hard_link(&self.name, &existing.parent, &existing.name)),
            // Whose file it leads to nobody here knows.
            Some(NamedKind::Link) => Err(DestinationError::Escapes { path: wire(&existing.path()), refusal: DestinationNameRefusal::SymlinkEscape }),
            Some(NamedKind::Folder | NamedKind::Other) => Err(DestinationError::Taken { path: wire(&existing.path()) }),
            None => Err(failed(JobSyscall::Open, &existing.path(), &io::ErrorKind::NotFound.into())),
        }
    }

    /// Moves what is `staged` to this name in one step, if the name is free (0008
    /// §5, "no-replace"): a file, or a whole folder.
    ///
    /// Where the file system cannot do that, somebody looks first, and a diagnostic
    /// says what may be lost: once for each root. Another volume, mounted in a folder
    /// of the destination, gets a copy, and a diagnostic too.
    pub fn commit(&self, staged: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.path();
        let renamed = {
            let _inside = cx.entering(JobSyscallSite { call: JobSyscall::Rename, path: wire(&path) });
            self.parent.rename_if_free(&self.name, &staged.parent, &staged.name)
        };
        match renamed {
            Ok(RenamedHow::InOneStep) => Ok(()),
            Ok(RenamedHow::AfterLooking) => {
                self.say_what_is_weaker(cx, || NAMES_CAN_BE_LOST.to_owned());
                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
                self.say_what_is_weaker(cx, || on_another_disk(&self.parent_path));
                move_across(staged, self, cx)
            }
            Err(error) => Err(error_at(JobSyscall::Rename, &path, &error)),
        }
    }

    /// The same over what is there, because somebody decided so. A link is replaced and
    /// not what it points to; a folder never is, and stays [`DestinationError::Taken`].
    pub fn replace(&self, staged: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.path();
        if self.kind(cx)? == Some(NamedKind::Folder) {
            return Err(DestinationError::Taken { path: wire(&path) });
        }
        let renamed = {
            let _inside = cx.entering(JobSyscallSite { call: JobSyscall::Rename, path: wire(&path) });
            self.parent.rename_over(&self.name, &staged.parent, &staged.name)
        };
        match renamed {
            Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
                self.say_what_is_weaker(cx, || on_another_disk(&self.parent_path));
                self.replace_by_a_copy(staged, cx)
            }
            Err(error) => Err(error_at(JobSyscall::Rename, &path, &error)),
            Ok(()) => Ok(()),
        }
    }

    /// For a `staged` on another disk. What is there goes when all of the copy is beside it:
    /// the disk may be full, and then the person still has the old one.
    fn replace_by_a_copy(&self, staged: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
        let mut number = 0u32;
        let copy = loop {
            number += 1;
            let beside = Self { parent: self.parent.clone(), parent_path: self.parent_path.clone(), name: format!("{REPLACING}{number}").into(), said_what_is_weaker: self.said_what_is_weaker.clone() };
            match move_across(staged, &beside, cx) {
                Ok(()) => break beside,
                // Another thread's, or what somebody was killed over.
                Err(DestinationError::Taken { .. }) => {}
                Err(error) => return Err(error),
            }
        };
        marked(cx, JobSyscall::Rename, &self.path(), || self.parent.rename_over(&self.name, &copy.parent, &copy.name)).inspect_err(|_| {
            let _ = copy.remove(cx);
        })
    }

    /// Removes the file or link of this name, and never a folder. `Ok` if there is none.
    pub(crate) fn remove(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        marked(cx, JobSyscall::Remove, &self.path(), || match self.parent.remove_file(&self.name) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            removed => removed,
        })
    }

    pub(crate) fn kind(&self, cx: &JobStageContext) -> Result<Option<NamedKind>, DestinationError> {
        marked(cx, JobSyscall::ReadMetadata, &self.path(), || self.parent.look_at(&self.name)).map(|thing| thing.map(|thing| thing.kind))
    }

    /// The folder of this name, as a root of its own: for the staging directory, once it is
    /// made. By the name in the folder that is held, and not by its path: between the
    /// making and the opening it can become a link, in a folder that others may write to.
    pub(crate) fn open_folder(&self, cx: &JobStageContext) -> Result<DestinationRoot, DestinationError> {
        let path = self.path();
        match marked(cx, JobSyscall::Open, &path, || self.parent.step(&self.name))? {
            FolderStep::Folder(held) => Ok(DestinationRoot { path, held: Arc::new(held), said_what_is_weaker: Arc::default() }),
            FolderStep::Link => Err(DestinationError::Escapes { path: wire(&path), refusal: DestinationNameRefusal::SymlinkEscape }),
            FolderStep::NotAFolder => Err(DestinationError::Taken { path: wire(&path) }),
            FolderStep::Missing => Err(failed(JobSyscall::Open, &path, &io::ErrorKind::NotFound.into())),
        }
    }

    pub(crate) fn held(&self) -> (&HeldFolder, &OsStr) {
        (&self.parent, &self.name)
    }

    fn say_what_is_weaker(&self, cx: &JobStageContext, because: impl FnOnce() -> String) {
        if !self.said_what_is_weaker.swap(true, Ordering::Relaxed) {
            cx.note(JobDiagnostic::GuaranteeDegraded { because: because() });
        }
    }
}

/// What a new file is called, with a number, until it takes the place of another where it
/// cannot come from staging in one step.
pub(crate) const REPLACING: &str = ".diogenes-replacing-";

/// 0008 §5 G4.
pub(crate) const NAMES_CAN_BE_LOST: &str = "the destination cannot give a file a name only if it is free, in one step: a file that another program makes under the same name in that moment can be lost";

fn on_another_disk(folder: &Path) -> String {
    format!("“{}” is on another disk than the folder it is in, so files are copied there under their final names: if the job is ended by force, one can be left incomplete", folder.display())
}

/// A name that is not one, or not everybody's.
fn refusal_of(component: &OsStr) -> Option<DestinationNameRefusal> {
    let name = component.as_encoded_bytes();
    if name.contains(&0) {
        return Some(DestinationNameRefusal::Nul);
    }
    let is_no_name = matches!(name, b"" | b"." | b"..") || name.contains(&b'/');
    if is_no_name || cfg!(windows) && (name.contains(&b'\\') || matches!(name.last(), Some(b'.' | b' '))) {
        return Some(DestinationNameRefusal::ParentTraversal);
    }
    (cfg!(windows) && name.contains(&b':')).then_some(DestinationNameRefusal::DriveLetter)
}

/// Whether a link `depth` folders below the root leads somewhere below the root, as
/// [`destination_link_target`](crate::destination_link_target) has it: climbing first, no
/// further than it is deep, and descending after.
fn stays_inside(target: &Path, depth: usize) -> bool {
    let climbs = target.components().take_while(|component| *component == Component::ParentDir).count();
    let descends = |component: Component<'_>| matches!(component, Component::Normal(_) | Component::CurDir);
    !target.as_os_str().is_empty() && climbs <= depth && target.components().skip(climbs).all(descends)
}

#[cfg(unix)]
fn length_of(path: &Path) -> usize {
    path.as_os_str().len()
}

#[cfg(windows)]
fn length_of(path: &Path) -> usize {
    use std::os::windows::ffi::OsStrExt as _;
    path.as_os_str().encode_wide().count()
}

pub(crate) fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

/// `act` marked as a call that may never return, and its error with where it happened.
pub(crate) fn marked<T>(cx: &JobStageContext, call: JobSyscall, path: &Path, act: impl FnOnce() -> io::Result<T>) -> Result<T, DestinationError> {
    let done = {
        let _inside = cx.entering(JobSyscallSite { call, path: wire(path) });
        act()
    };
    done.map_err(|error| error_at(call, path, &error))
}

fn error_at(call: JobSyscall, path: &Path, error: &io::Error) -> DestinationError {
    match error.kind() {
        // The last two of a rename onto a folder.
        io::ErrorKind::AlreadyExists | io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::IsADirectory => DestinationError::Taken { path: wire(path) },
        io::ErrorKind::InvalidFilename => DestinationError::NoSuchName { path: wire(path), error: error.to_string() },
        // `EILSEQ`: APFS takes no name with a character that its Unicode lacks.
        _ if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => DestinationError::NoSuchName { path: wire(path), error: error.to_string() },
        _ => failed(call, path, error),
    }
}

pub(crate) fn failed(call: JobSyscall, path: &Path, error: &io::Error) -> DestinationError {
    DestinationError::Failed(ArchiveError::io(JobSyscallSite { call, path: wire(path) }, error))
}
