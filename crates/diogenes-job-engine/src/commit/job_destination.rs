//! The destination of one extraction, and its staging.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use diogenes_archive::{ArchiveError, JobStageContext};
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobWirePath};
use diogenes_job_proto::{JobError, JobStagingPlan};

use super::probe::{NAMING_HERE, probe};
use super::remove::remove_tree;
use crate::destination_root::{failed, marked, wire};
use crate::device::device_report;
use crate::{DestinationAccess, DestinationError, DestinationName, DestinationNamingRules, DestinationRoot, DestinationSlot, JobDeviceAnswer, JobDeviceFacts};

/// Which of the two trees that an extraction writes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobDestinationTree {
    /// The job's own, until it is committed. Mirrors the destination.
    Staging,
    /// Where the person wanted it.
    Destination,
}

/// What a plan and the names depend on, as far as the destination can say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobDestinationFacts {
    pub device: JobDeviceFacts,
    /// A staging directory can be made, on the destination's own volume.
    pub can_stage: bool,
    pub naming: DestinationNamingRules,
}

/// The folder an `Extract` job writes to, and the staging directory the host named for
/// it (0008 §5: `StagedRoot`, `PerFile`, and `InPlaceBestEffort` without the staging).
///
/// It is asked by [`DestinationName`], and never by a path. For each call it goes through
/// [`DestinationRoot::enter`] anew, so that nothing is held for the thousands of entries
/// that may be waiting. Many threads may ask at once.
#[derive(Debug)]
pub struct JobDestination {
    /// Absolute, as the one below.
    destination: PathBuf,
    /// As the host named it; its last component is made.
    staging: PathBuf,
    /// What a caller who knows better said instead of having them found out.
    given_facts: Option<JobDestinationFacts>,
    trees: Mutex<OpenTrees>,
    made: Mutex<BTreeSet<PathBuf>>,
}

/// What is held for as long as the job runs.
#[derive(Debug, Default)]
struct OpenTrees {
    destination: Option<DestinationRoot>,
    /// The folder the staging directory is in, and the directory.
    beside: Option<DestinationRoot>,
    staging: Option<DestinationRoot>,
    /// Also if it could then not be opened.
    staging_was_made: bool,
    /// Folders on the way to the destination that were not there, topmost first.
    made_on_the_way: Vec<PathBuf>,
    /// Whoever asked for the facts has been told, and says it.
    it_is_known_what_is_weaker: bool,
}

impl JobDestination {
    /// Touches nothing yet: this may be called on a thread that must not wait. `Err` for
    /// paths of another kind of system, and if no staging was named.
    pub fn new(destination: &JobWirePath, staging: &JobStagingPlan) -> Result<Self, Box<JobError>> {
        let staging = staging.directories.first().ok_or_else(|| no_staging_named(destination))?;
        let (destination, staging) = (path_here(destination)?, path_here(staging)?);
        Ok(Self { destination, staging, given_facts: None, trees: Mutex::default(), made: Mutex::default() })
    }

    /// For a caller who knows better: [`facts`](Self::facts) then answers this and tries
    /// nothing.
    pub fn with_facts(self, facts: JobDestinationFacts) -> Self {
        Self { given_facts: Some(facts), ..self }
    }

    /// Finds out what the destination can do, by doing it in a staging directory that is
    /// removed again. If the destination is not there, it is not there afterwards either.
    ///
    /// Not being allowed to make that directory is a fact (`can_stage`); not being allowed
    /// to make a file either is an error, and so is a full or a read-only disk: nothing
    /// could be extracted there.
    ///
    /// If `atomic_no_replace` is `No`, whoever asked says so to the person (0008 §5 G4), and
    /// no commit says it again.
    pub fn facts(&self, cx: &JobStageContext) -> Result<JobDestinationFacts, DestinationError> {
        if let Some(facts) = self.given_facts {
            return Ok(facts);
        }
        let found = self.find_facts(cx);
        self.close_and_unmake(cx);
        if let Ok(JobDestinationFacts { device: JobDeviceFacts { atomic_no_replace: JobDeviceAnswer::No, .. }, .. }) = found {
            self.trees().it_is_known_what_is_weaker = true;
        }
        found
    }

    fn find_facts(&self, cx: &JobStageContext) -> Result<JobDestinationFacts, DestinationError> {
        let destination = self.destination(cx)?;
        let mut device = device_report(destination.path(), cx).facts;

        let staging = self.staging_slot(cx)?;
        let is_on_the_same_volume = {
            let volume = |root: &DestinationRoot| marked(cx, JobSyscall::ReadMetadata, root.path(), || root.held().volume());
            volume(&destination)? == volume(&self.beside(cx)?)?
        };
        let (folder, name) = staging.held();
        let path = staging.path();
        let cannot_stage = JobDestinationFacts { device: JobDeviceFacts { atomic_no_replace: JobDeviceAnswer::Unknown, ..device }, can_stage: false, naming: NAMING_HERE };
        match marked(cx, JobSyscall::CreateDirectory, &path, || Ok(folder.make_private_folder(name)))? {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                marked(cx, JobSyscall::Open, &path, || folder.create_file(name, DestinationAccess::OWNER_ALONE))?;
                marked(cx, JobSyscall::Remove, &path, || folder.remove_file(name))?;
                return Ok(cannot_stage);
            }
            Err(error) => return marked(cx, JobSyscall::CreateDirectory, &path, || Err(error)),
        }
        let probed = {
            let _inside = cx.entering(JobSyscallSite { call: JobSyscall::Open, path: wire(&path) });
            let probed = staging.open_folder(cx).map(|root| probe(root.held()));
            let _ = remove_tree(folder, name);
            probed?
        };
        if !is_on_the_same_volume {
            return Ok(JobDestinationFacts { naming: probed.naming, ..cannot_stage });
        }
        device.atomic_no_replace = probed.atomic_no_replace;
        Ok(JobDestinationFacts { device, can_stage: true, naming: probed.naming })
    }

    /// What could be left behind once [`begin`](Self::begin) was called.
    pub fn staging(&self) -> Vec<JobWirePath> {
        vec![wire(&self.staging)]
    }

    /// Makes the staging directory.
    pub fn begin(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        let staging = self.staging_slot(cx)?;
        let (folder, name) = staging.held();
        let path = staging.path();
        marked(cx, JobSyscall::CreateDirectory, &path, || folder.make_private_folder(name))?;
        self.trees().staging_was_made = true;
        let root = staging.open_folder(cx)?;
        self.trees().staging = Some(root);
        Ok(())
    }

    /// A new, empty file, with the folders it lies in.
    pub fn create_file(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<File, DestinationError> {
        self.create_file_for(tree, name, DestinationAccess::AS_USUAL, cx)
    }

    /// The same, open to nobody else than `access` says from the start.
    pub fn create_file_for(&self, tree: JobDestinationTree, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<File, DestinationError> {
        self.enter(tree, name, cx)?.create_file_for(access, cx)
    }

    /// `Ok` also if a folder, and not a link to one, is there.
    pub fn create_folder(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.create_folder_for(tree, name, DestinationAccess::AS_USUAL, cx)
    }

    /// The same, open to nobody else than `access` says. If this job made it before, on the
    /// way to something in it, it is closed to the others now; one that was there keeps the
    /// access it has.
    pub fn create_folder_for(&self, tree: JobDestinationTree, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<(), DestinationError> {
        let slot = self.enter(tree, name, cx)?;
        let is_new = slot.create_folder_telling(access, cx)?;
        if is_new {
            if tree == JobDestinationTree::Destination {
                self.made().insert(name.relative_path());
            }
        } else if access != DestinationAccess::AS_USUAL && (tree == JobDestinationTree::Staging || self.made().contains(&name.relative_path())) {
            slot.limit_folder(access, cx)?;
        }
        Ok(())
    }

    /// `target` from [`destination_link_target`](crate::destination_link_target), for the
    /// place that the link will have in the end.
    pub fn create_link(&self, tree: JobDestinationTree, name: &DestinationName, target: &Path, cx: &JobStageContext) -> Result<(), DestinationError> {
        // Only Windows' links say what they lead to. A link is made after what it leads to,
        // which by then is in one tree or the other.
        let is_a_folder = cfg!(windows) && {
            let folder = name.relative_path().parent().map(Path::to_owned).unwrap_or_default();
            [JobDestinationTree::Staging, JobDestinationTree::Destination].iter().any(|tree| self.path_of(*tree).join(&folder).join(target).is_dir())
        };
        self.enter(tree, name, cx)?.create_link_to(target, is_a_folder, cx)
    }

    /// A second name for the file `existing`, which this job made.
    pub fn create_hard_link(
        &self,
        tree: JobDestinationTree,
        name: &DestinationName,
        existing_tree: JobDestinationTree,
        existing: &DestinationName,
        cx: &JobStageContext,
    ) -> Result<(), DestinationError> {
        let existing = self.is_there(existing_tree, existing, cx)?;
        self.enter(tree, name, cx)?.create_hard_link(&existing, cx)
    }

    /// Moves what is staged as `staged` to `name` in one step, and only if that is free: a
    /// file, a link, or a folder with all that is in it.
    pub fn commit(&self, staged: &DestinationName, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        let staged = self.is_there(JobDestinationTree::Staging, staged, cx)?;
        self.enter(tree, name, cx)?.commit(&staged, cx)
    }

    /// The same over a file or a link that is there, because somebody decided so.
    pub fn replace(&self, staged: &DestinationName, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        let staged = self.is_there(JobDestinationTree::Staging, staged, cx)?;
        self.enter(tree, name, cx)?.replace(&staged, cx)
    }

    /// The same for a new file that was written into the destination itself, under a name of its
    /// own, because nothing can be staged.
    pub fn replace_from_beside(&self, written: &DestinationName, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        let written = self.is_there(JobDestinationTree::Destination, written, cx)?;
        self.enter(JobDestinationTree::Destination, name, cx)?.replace(&written, cx)
    }

    /// Removes one file or link. `Ok` if there is none.
    pub fn discard(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        match self.root(tree, cx)?.find(name, cx)? {
            Some(slot) => slot.remove(cx),
            None => Ok(()),
        }
    }

    /// Looks through what a facility staged with its own code (0016 item 3.7).
    pub fn vet(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.root(JobDestinationTree::Staging, cx)?.vet(cx)
    }

    /// The end of every job, whatever became of it: removes the staging directory and all
    /// that is in it, and if the job was stopped, the folders it made in the destination
    /// that are empty (0008 §4). Returns what is still there and should not be.
    pub fn remove_what_is_not_kept(&self, job_was_stopped: bool, cx: &JobStageContext) -> Vec<JobWirePath> {
        // Let go of first: Windows removes nothing that is held.
        let had_staging = {
            let mut trees = self.trees();
            trees.staging = None;
            std::mem::take(&mut trees.staging_was_made)
        };
        let mut left = Vec::new();
        if had_staging {
            let removed = self.staging_slot(cx).and_then(|staging| {
                let (folder, name) = staging.held();
                marked(cx, JobSyscall::Remove, &staging.path(), || remove_tree(folder, name))
            });
            if removed.is_err() {
                left = self.staging();
            }
        }
        if job_was_stopped {
            // The deepest first; one with something in it stays.
            for folder in std::mem::take(&mut *self.made()).into_iter().rev() {
                let name = DestinationName { components: folder.iter().map(OsString::from).collect(), changes: Vec::new() };
                if let Ok(Some(slot)) = self.destination(cx).and_then(|root| root.find(&name, cx)) {
                    let (parent, name) = slot.held();
                    let _ = marked(cx, JobSyscall::Remove, &slot.path(), || parent.remove_folder(name));
                }
            }
            self.close_and_unmake(cx);
        } else {
            *self.trees() = OpenTrees::default();
        }
        left
    }

    /// For messages, for looking at what is there, and for a
    /// [`DestinationApplier`](diogenes_archive::DestinationApplier).
    pub fn path(&self, tree: JobDestinationTree, name: &DestinationName) -> PathBuf {
        self.path_of(tree).join(name.relative_path())
    }

    fn path_of(&self, tree: JobDestinationTree) -> &Path {
        match tree {
            JobDestinationTree::Staging => &self.staging,
            JobDestinationTree::Destination => &self.destination,
        }
    }

    fn enter(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        let root = self.root(tree, cx)?;
        match tree {
            JobDestinationTree::Staging => root.enter(name, cx),
            JobDestinationTree::Destination => root.enter_telling(name, cx, &mut |folder| {
                self.made().insert(folder.to_owned());
            }),
        }
    }

    /// Something this job made earlier, so that the folders it is in are there.
    fn is_there(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        self.root(tree, cx)?.find(name, cx)?.ok_or_else(|| failed(JobSyscall::Open, &self.path(tree, name), &io::ErrorKind::NotFound.into()))
    }

    fn root(&self, tree: JobDestinationTree, cx: &JobStageContext) -> Result<DestinationRoot, DestinationError> {
        match tree {
            JobDestinationTree::Destination => self.destination(cx),
            JobDestinationTree::Staging => {
                let staging = self.trees().staging.clone();
                staging.ok_or_else(|| failed(JobSyscall::Open, &self.staging, &io::Error::new(io::ErrorKind::NotFound, "the staging directory was not made")))
            }
        }
    }

    /// Opened when it is first asked for, and made if it is not there: the person named it,
    /// so its path is followed wherever it goes.
    fn destination(&self, cx: &JobStageContext) -> Result<DestinationRoot, DestinationError> {
        let mut trees = self.trees();
        if let Some(destination) = &trees.destination {
            return Ok(destination.clone());
        }
        let missing: Vec<&Path> = self.destination.ancestors().take_while(|folder| matches!(folder.symlink_metadata(), Err(error) if error.kind() == io::ErrorKind::NotFound)).collect();
        for folder in missing.into_iter().rev() {
            match marked(cx, JobSyscall::CreateDirectory, folder, || std::fs::create_dir(folder)) {
                Ok(()) => trees.made_on_the_way.push(folder.to_owned()),
                Err(DestinationError::Taken { .. }) => {}
                Err(error) => return Err(error),
            }
        }
        let root = DestinationRoot::open(&self.destination, cx)?;
        if trees.it_is_known_what_is_weaker {
            root.it_is_known_what_is_weaker();
        }
        trees.destination = Some(root.clone());
        Ok(root)
    }

    /// The folder that the staging directory is in: the destination, unless whoever wrote
    /// the specification chose another.
    fn beside(&self, cx: &JobStageContext) -> Result<DestinationRoot, DestinationError> {
        let destination = self.destination(cx)?;
        let mut trees = self.trees();
        if let Some(beside) = &trees.beside {
            return Ok(beside.clone());
        }
        let beside = match self.staging.parent() {
            Some(folder) if folder == destination.path() => destination,
            Some(folder) => DestinationRoot::open(folder, cx)?,
            None => return Err(DestinationError::Taken { path: wire(&self.staging) }),
        };
        trees.beside = Some(beside.clone());
        Ok(beside)
    }

    fn staging_slot(&self, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        let name = self.staging.file_name().map(OsString::from).into_iter().collect();
        // Cleaning up goes on after a cancel: the context says whether it may.
        self.beside(cx)?.enter(&DestinationName { components: name, changes: Vec::new() }, cx)
    }

    /// Lets go of everything, and removes the folders that had to be made for the
    /// destination if they are empty.
    fn close_and_unmake(&self, cx: &JobStageContext) {
        let OpenTrees { made_on_the_way, .. } = std::mem::take(&mut *self.trees());
        for folder in made_on_the_way.iter().rev() {
            let _ = marked(cx, JobSyscall::Remove, folder, || std::fs::remove_dir(folder));
        }
    }

    fn trees(&self) -> MutexGuard<'_, OpenTrees> {
        self.trees.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn made(&self) -> MutexGuard<'_, BTreeSet<PathBuf>> {
        self.made.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// An absolute path of this system, whatever the current folder is later.
pub(super) fn path_here(path: &JobWirePath) -> Result<PathBuf, Box<JobError>> {
    let here = path.os.to_os_string().map(PathBuf::from).filter(|path| !path.as_os_str().is_empty()).and_then(|path| std::path::absolute(path).ok());
    here.ok_or_else(|| {
        let site = JobSyscallSite { call: JobSyscall::Open, path: path.clone() };
        Box::new(JobError::Io { site, error: "this is no path of this operating system".to_owned() })
    })
}

/// The host names it, and journals the name, before a job starts.
pub(super) fn no_staging_named(beside: &JobWirePath) -> Box<JobError> {
    let site = JobSyscallSite { call: JobSyscall::CreateDirectory, path: beside.clone() };
    Box::new(JobError::Io { site, error: "the job names no place for unfinished files beside it".to_owned() })
}

/// So that `?` on a cancel is the whole of stopping.
impl From<ArchiveError> for DestinationError {
    fn from(error: ArchiveError) -> Self {
        Self::Failed(error)
    }
}
