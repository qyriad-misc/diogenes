//! The destination of one extraction, and its staging.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use diogenes_archive::{ArchiveError, JobStageContext};
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobWirePath};
use diogenes_job_proto::{JobDiagnostic, JobError, JobStagingPlan};

use super::held::{ChangedAt, HeldFolder};
use super::made_folders::MadeFolders;
use super::probe::{NAMING_HERE, probe};
use super::remove::{Removing, remove_tree, staging_stays};
use crate::destination_root::{failed, marked, wire};
use crate::device::{JobDeviceReport, device_report};
use crate::{DestinationAccess, DestinationError, DestinationName, DestinationNamingRules, DestinationRoot, DestinationSlot, JobDeviceAnswer, JobDeviceFacts};

/// Which of the two trees that an extraction writes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobDestinationTree {
    /// The job's own, until it is committed. Mirrors the destination.
    Staging,
    /// Where the person wanted it.
    Destination,
}

/// How the job came to its end, which decides what becomes of the folders it made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobDestinationEnding {
    /// Everything it was asked for is there.
    Complete,
    /// It went through all entries, and some were left out: folders that were only made on
    /// the way to one of those are of no use to anybody.
    SomethingLeftOut,
    /// It was cancelled, or failed.
    Stopped,
}

/// What had a name before something of the job's was put in its place.
///
/// A file cannot be asked whose it is. Its number does not say it: ext4 gives the number of a file that was
/// removed to the next one, and FAT and some network disks number the same file anew. So this says only what is
/// certain, by the disk's own clock, and the caller knows the names that the job has given (0070).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobDestinationReplaced {
    /// It was free by then.
    Nothing,
    /// Something that nobody has changed since before this job made anything, so it is none of the job's.
    FromBefore,
    /// Something that has come or changed since, of the job's or of somebody else's; or the disk does not say when.
    SomethingNewer,
}

/// What a plan and the names depend on, as far as the destination can say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobDestinationFacts {
    pub device: JobDeviceFacts,
    /// A staging directory can be made, on the destination's own volume.
    pub can_stage: bool,
    pub naming: DestinationNamingRules,
    /// That may still be written, and files and folders that may still be made, before the job makes
    /// any. `None`: there is no limit, or it is not said.
    pub free_bytes: Option<u64>,
    pub free_files: Option<u64>,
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
    /// In the destination.
    made: Mutex<MadeFolders>,
    /// Of the staging directory only the folders that somebody asked for by name, which is
    /// done where the whole tree gets its name at once. Otherwise it mirrors the destination
    /// and goes as a whole.
    made_in_staging: Mutex<MadeFolders>,
    /// In the destination, by this job, less those that it took back.
    folders_there: AtomicU64,
    /// The same of the staging directory, where it is all of it that gets its name.
    folders_staged: AtomicU64,
    /// Entries that stand for the destination itself, which is no folder in it.
    entries_for_the_destination: AtomicU64,
    /// Entries that stood for folders in the destination that are not there any more.
    entries_taken_back: AtomicU64,
    /// When the first thing was made here, by the destination's own clock.
    first_made: OnceLock<ChangedAt>,
}

/// What is held for as long as the job runs.
#[derive(Debug, Default)]
struct OpenTrees {
    destination: Option<DestinationRoot>,
    /// The folder the staging directory is in, and the directory.
    beside: Option<DestinationRoot>,
    staging: Option<DestinationRoot>,
    /// Also if it could then not be opened, and if it is what is left of finding out the facts.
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
        Ok(Self { destination, staging, given_facts: None, trees: Mutex::default(), made: Mutex::new(MadeFolders::new(NAMING_HERE)), made_in_staging: Mutex::new(MadeFolders::new(NAMING_HERE)), folders_there: AtomicU64::new(0), folders_staged: AtomicU64::new(0), entries_for_the_destination: AtomicU64::new(0), entries_taken_back: AtomicU64::new(0), first_made: OnceLock::new() })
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
            self.names_are_by(facts.naming);
            return Ok(facts);
        }
        let found = self.find_facts(cx);
        if let Ok(facts) = &found {
            self.names_are_by(facts.naming);
        }
        let is_staging_left = self.trees().staging_was_made;
        self.close_and_unmake(cx);
        self.trees().staging_was_made = is_staging_left;
        if let Ok(JobDestinationFacts { device: JobDeviceFacts { atomic_no_replace: JobDeviceAnswer::No, .. }, .. }) = found {
            self.trees().it_is_known_what_is_weaker = true;
        }
        found
    }

    /// Which names are one here. Asked before anything is made.
    fn names_are_by(&self, rules: DestinationNamingRules) {
        for tree in [JobDestinationTree::Staging, JobDestinationTree::Destination] {
            self.made_in(tree).go_by(rules);
        }
    }

    fn find_facts(&self, cx: &JobStageContext) -> Result<JobDestinationFacts, DestinationError> {
        let destination = self.destination(cx)?;
        let JobDeviceReport { facts: mut device, free_bytes, free_files, .. } = device_report(destination.path(), cx);

        let staging = self.staging_slot(cx)?;
        let is_on_the_same_volume = {
            let volume = |root: &DestinationRoot| marked(cx, JobSyscall::ReadMetadata, root.path(), || root.held().volume());
            volume(&destination)? == volume(&self.beside(cx)?)?
        };
        let (folder, name) = staging.held();
        let path = staging.path();
        let cannot_stage = JobDestinationFacts { device: JobDeviceFacts { atomic_no_replace: JobDeviceAnswer::Unknown, ..device }, can_stage: false, naming: NAMING_HERE, free_bytes, free_files };
        match marked(cx, JobSyscall::CreateDirectory, &path, || Ok(folder.make_private_folder(name)))? {
            // Another disk has another clock.
            Ok(()) if !is_on_the_same_volume => {}
            Ok(()) => self.note_when(folder, name, &path, cx),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                marked(cx, JobSyscall::Open, &path, || folder.create_file(name, DestinationAccess::OWNER_ALONE))?;
                if is_on_the_same_volume {
                    self.note_when(folder, name, &path, cx);
                }
                marked(cx, JobSyscall::Remove, &path, || folder.remove_file(name))?;
                return Ok(cannot_stage);
            }
            Err(error) => return marked(cx, JobSyscall::CreateDirectory, &path, || Err(error)),
        }
        let (probed, removed) = {
            let _inside = cx.entering(JobSyscallSite { call: JobSyscall::Open, path: wire(&path) });
            let probed = staging.open_folder(cx).map(|root| probe(root.held()));
            (probed, remove_tree(folder, self.beside_path(), name, Removing::UNHEARD))
        };
        if let Err(error) = removed {
            self.trees().staging_was_made = true;
            cx.note(staging_stays(&path, &error));
        }
        let probed = probed?;
        if !is_on_the_same_volume {
            return Ok(JobDestinationFacts { naming: probed.naming, ..cannot_stage });
        }
        device.atomic_no_replace = probed.atomic_no_replace;
        Ok(JobDestinationFacts { device, can_stage: true, naming: probed.naming, free_bytes, free_files })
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
        if self.trees().staging_was_made {
            // Of this job, and empty but for what was tried in it.
            marked(cx, JobSyscall::Remove, &path, || remove_tree(folder, self.beside_path(), name, Removing::UNHEARD))?;
        }
        marked(cx, JobSyscall::CreateDirectory, &path, || folder.make_private_folder(name))?;
        self.trees().staging_was_made = true;
        self.note_when(folder, name, &path, cx);
        let root = staging.open_folder(cx)?;
        self.trees().staging = Some(root);
        Ok(())
    }

    /// `name` was made just now, and is the first if nothing was noted before.
    fn note_when(&self, folder: &HeldFolder, name: &OsStr, path: &Path, cx: &JobStageContext) {
        if self.first_made.get().is_none()
            && let Ok(Some(made)) = marked(cx, JobSyscall::ReadMetadata, path, || folder.changed_at(name))
        {
            let _ = self.first_made.set(made);
        }
    }

    /// Of what is about to be replaced. Whatever takes its place between this and the replacing is not seen.
    fn what_is_at(&self, slot: &DestinationSlot, cx: &JobStageContext) -> JobDestinationReplaced {
        let (folder, name) = slot.held();
        let path = slot.path();
        if let Some(first) = self.first_made.get()
            && let Ok(Some(there)) = marked(cx, JobSyscall::ReadMetadata, &path, || folder.changed_at(name))
        {
            return if there < *first { JobDestinationReplaced::FromBefore } else { JobDestinationReplaced::SomethingNewer };
        }
        match slot.kind(cx) {
            Ok(None) => JobDestinationReplaced::Nothing,
            Ok(Some(_)) | Err(_) => JobDestinationReplaced::SomethingNewer,
        }
    }

    /// A new, empty file, with the folders it lies in.
    pub fn create_file(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<File, DestinationError> {
        self.create_file_for(tree, name, DestinationAccess::AS_USUAL, cx)
    }

    /// The same, open to nobody else than `access` says from the start.
    pub fn create_file_for(&self, tree: JobDestinationTree, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<File, DestinationError> {
        let file = self.enter(tree, name, cx)?.create_file_for(access, cx)?;
        self.note_filled(tree, name);
        Ok(file)
    }

    /// `Ok` also if a folder, and not a link to one, is there.
    pub fn create_folder(&self, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        self.create_folder_for(tree, name, DestinationAccess::AS_USUAL, cx)
    }

    /// The same, open to nobody else than `access` says. If this job made it before, on the
    /// way to something in it, it is closed to the others now; one that was there keeps the
    /// access it has.
    pub fn create_folder_for(&self, tree: JobDestinationTree, name: &DestinationName, access: DestinationAccess, cx: &JobStageContext) -> Result<(), DestinationError> {
        let slot = self.enter_noting(tree, name, true, cx)?;
        let is_new = slot.create_folder_telling(access, cx)?;
        if is_new {
            self.is_made(tree, cx);
            self.remember_made(tree, name, &[name.components.len()]);
        } else if access != DestinationAccess::AS_USUAL && (tree == JobDestinationTree::Staging || self.made_in(tree).is_made(&name.components)) {
            slot.limit_folder(access, cx)?;
        }
        Ok(())
    }

    /// An entry stands for this folder: it belongs there also if nothing is in it, unless the
    /// job is stopped.
    pub fn keep_folder(&self, tree: JobDestinationTree, name: &DestinationName) {
        if name.components.is_empty() && tree == JobDestinationTree::Destination {
            self.entries_for_the_destination.fetch_add(1, Ordering::Relaxed);
        }
        self.made_in(tree).note_listed(&name.components);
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
        self.enter(tree, name, cx)?.create_link_to(target, is_a_folder, cx)?;
        self.note_filled(tree, name);
        Ok(())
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
        self.enter(tree, name, cx)?.create_hard_link(&existing, cx)?;
        self.note_filled(tree, name);
        Ok(())
    }

    /// Moves what is staged as `staged` to `name` in one step, and only if that is free: a
    /// file, a link, or a folder with all that is in it.
    pub fn commit(&self, staged: &DestinationName, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        let staged = self.is_there(JobDestinationTree::Staging, staged, cx)?;
        self.enter(tree, name, cx)?.commit(&staged, cx)?;
        self.note_filled(tree, name);
        if tree == JobDestinationTree::Destination {
            // If folders are counted in the staging, this is the one with all of them in it.
            self.folders_there.fetch_add(self.folders_staged.swap(0, Ordering::Relaxed), Ordering::Relaxed);
        }
        Ok(())
    }

    /// The same over a file or a link that is there, because somebody decided so. What it was.
    pub fn replace(&self, staged: &DestinationName, tree: JobDestinationTree, name: &DestinationName, cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError> {
        let staged = self.is_there(JobDestinationTree::Staging, staged, cx)?;
        let slot = self.enter(tree, name, cx)?;
        let replaced = self.what_is_at(&slot, cx);
        slot.replace(&staged, cx)?;
        self.note_filled(tree, name);
        Ok(replaced)
    }

    /// The same for a new file that was written into the destination itself, under a name of its
    /// own, because nothing can be staged.
    pub fn replace_from_beside(&self, written: &DestinationName, name: &DestinationName, cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError> {
        let written = self.is_there(JobDestinationTree::Destination, written, cx)?;
        let slot = self.enter(JobDestinationTree::Destination, name, cx)?;
        let replaced = self.what_is_at(&slot, cx);
        slot.replace(&written, cx)?;
        Ok(replaced)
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

    /// Removes the empty folders of the staging directory that no entry stands for, before all
    /// of it gets its name at once: what they were made for was left out (0036 §5). Stops if
    /// the job is told to.
    pub fn drop_unlisted_folders_from_staging(&self, cx: &JobStageContext) -> Result<(), DestinationError> {
        let made = self.made_in(JobDestinationTree::Staging).taken();
        let staging = self.root(JobDestinationTree::Staging, cx)?;
        // Nobody else puts anything there. What stays is in the way of nobody.
        let left = made.take_back(staging.held(), staging.path(), false, &Removing::of(cx));
        self.folders_staged.fetch_sub(left.gone, Ordering::Relaxed);
        Ok(())
    }

    /// The end of every job, whatever became of it: removes the staging directory and all
    /// that is in it, and of the folders that the job made in the destination those that are
    /// empty and of no use now (0008 §4, 0036 §5): all of them if it was stopped, and
    /// otherwise, if entries were left out, those that no entry stands for. One in which
    /// something is that the job did not put there stays, and a diagnostic says so.
    ///
    /// Takes as long as there is something to remove, and reports each thing. Returns what
    /// is still there of the staging.
    pub fn remove_what_is_not_kept(&self, ending: JobDestinationEnding, cx: &JobStageContext) -> Vec<JobWirePath> {
        // Let go of first: Windows removes nothing that is held.
        let had_staging = {
            let mut trees = self.trees();
            trees.staging = None;
            std::mem::take(&mut trees.staging_was_made)
        };
        let mut left = Vec::new();
        if had_staging {
            let removed = self.staging_slot(cx).map_err(|error| error.to_string()).and_then(|staging| {
                let (folder, name) = staging.held();
                remove_tree(folder, self.beside_path(), name, Removing::of(cx)).map_err(|error| error.to_string())
            });
            if let Err(error) = removed {
                cx.note(staging_stays(&self.staging, &error));
                left = self.staging();
            }
        }

        let made = self.made_in(JobDestinationTree::Destination).taken();
        let is_stopped = ending == JobDestinationEnding::Stopped;
        if ending != JobDestinationEnding::Complete
            && !made.is_empty()
            && let Ok(destination) = self.destination(cx)
        {
            let stayed = made.take_back(destination.held(), destination.path(), is_stopped, &Removing::of(cx));
            self.folders_there.fetch_sub(stayed.gone, Ordering::Relaxed);
            self.entries_taken_back.fetch_add(stayed.entries_gone, Ordering::Relaxed);
            if let Some(because) = stayed.what_to_say() {
                cx.note(JobDiagnostic::GuaranteeDegraded { because });
            }
        }
        if is_stopped {
            if self.close_and_unmake(cx) {
                self.entries_taken_back.fetch_add(self.entries_for_the_destination.swap(0, Ordering::Relaxed), Ordering::Relaxed);
            }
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
        self.enter_noting(tree, name, tree == JobDestinationTree::Destination, cx)
    }

    /// `is_noted`: the folders that are made on the way are remembered, also if it is not
    /// come to the end of it.
    fn enter_noting(&self, tree: JobDestinationTree, name: &DestinationName, is_noted: bool, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        let mut made = Vec::new();
        let slot = self.root(tree, cx)?.enter_telling(name, cx, &mut |depth| {
            made.push(depth);
            if is_noted {
                self.is_made(tree, cx);
            }
        });
        if is_noted && !made.is_empty() {
            self.remember_made(tree, name, &made);
        }
        slot
    }

    /// [`is_made`](Self::is_made) was said of each of them. One that was made before, and removed by somebody,
    /// is one folder all the same.
    fn remember_made(&self, tree: JobDestinationTree, name: &DestinationName, depths: &[usize]) {
        let again = self.made_in(tree).note_made(&name.components, depths);
        self.count_of_folders(tree).fetch_sub(again, Ordering::Relaxed);
    }

    /// One more folder is where the job makes its folders (0036 §1). One that only mirrors another in the
    /// staging is not.
    fn is_made(&self, tree: JobDestinationTree, cx: &JobStageContext) {
        cx.add_folder();
        self.count_of_folders(tree).fetch_add(1, Ordering::Relaxed);
    }

    fn count_of_folders(&self, tree: JobDestinationTree) -> &AtomicU64 {
        match tree {
            JobDestinationTree::Staging => &self.folders_staged,
            JobDestinationTree::Destination => &self.folders_there,
        }
    }

    /// Folders in the destination that this job made and that are there still, as far as it knows.
    pub fn folders_there(&self) -> u64 {
        self.folders_there.load(Ordering::Relaxed)
    }

    /// How many of the entries that [`keep_folder`](Self::keep_folder) was told of have no folder any more,
    /// because the job was stopped and [`remove_what_is_not_kept`](Self::remove_what_is_not_kept) took it back.
    pub fn entries_taken_back(&self) -> u64 {
        self.entries_taken_back.load(Ordering::Relaxed)
    }

    /// Something that the job made has the name `name` for good, if that is in the
    /// destination.
    fn note_filled(&self, tree: JobDestinationTree, name: &DestinationName) {
        if tree == JobDestinationTree::Destination
            && let Some((_, folder)) = name.components.split_last()
        {
            self.made_in(tree).note_filled(folder);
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

    /// Of the folder that the staging directory is in.
    fn beside_path(&self) -> &Path {
        self.staging.parent().unwrap_or(&self.staging)
    }

    fn staging_slot(&self, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError> {
        let name = self.staging.file_name().map(OsString::from).into_iter().collect();
        // Cleaning up goes on after a cancel: the context says whether it may.
        self.beside(cx)?.enter(&DestinationName { components: name, changes: Vec::new() }, cx)
    }

    /// Lets go of everything, and removes the folders that had to be made for the
    /// destination if they are empty. Whether the destination is one that is gone by that.
    fn close_and_unmake(&self, cx: &JobStageContext) -> bool {
        let OpenTrees { made_on_the_way, .. } = std::mem::take(&mut *self.trees());
        let mut is_destination_gone = false;
        for folder in made_on_the_way.iter().rev() {
            let removed = Removing::of(cx).remove(folder, || std::fs::remove_dir(folder));
            let is_gone = removed.map_or_else(|error| error.kind() == io::ErrorKind::NotFound, |()| true);
            is_destination_gone |= is_gone && *folder == self.destination;
        }
        is_destination_gone
    }

    fn trees(&self) -> MutexGuard<'_, OpenTrees> {
        self.trees.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn made_in(&self, tree: JobDestinationTree) -> MutexGuard<'_, MadeFolders> {
        let made = match tree {
            JobDestinationTree::Staging => &self.made_in_staging,
            JobDestinationTree::Destination => &self.made,
        };
        made.lock().unwrap_or_else(PoisonError::into_inner)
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
