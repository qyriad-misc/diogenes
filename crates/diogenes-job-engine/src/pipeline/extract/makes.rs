//! How much an extraction makes, and who has to agree to it first (0036 sections 1 to 4).
//!
//! A path in an archive can go through two thousand folders and be packed to almost nothing, so a
//! file of 1.5 MB can have 380,000 of them made; and a disk can be full of files long before it is
//! full of bytes. Both are known before anything is written, if the archive has an index: then this
//! counts once, by the names that the files will have. If it has none, the folders are counted as
//! their entries come by, before each is made.
//!
//! Whoever is asked is asked about the whole job, and never about the entries beyond a limit: which
//! those are would depend on the order they are in.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::hash::{BuildHasher as _, Hasher as _, RandomState};
use std::io;

use diogenes_archive::JobCancelled;
use diogenes_job_model::{JobDoubt, JobPromptAnswer, JobPromptQuestion, JobRoomLacking, JobSyscall, JobSyscallSite, JobUnlistedFolderLimit, JobWirePath};
use diogenes_job_proto::{JobDiagnostic, JobError, JobMakes, JobRoomPolicy};

use super::entry::wire;
use super::intake::{GatheredEntries, GatheredFolder};
use super::places::{ExtractionPlace, ExtractionPlaces, ExtractionPlacesFacts};
use super::questions::NO_ANSWER_TO_ANOTHER;
use crate::destination_name::NameDifferencesIgnored;
use crate::pipeline::stage::{JobStage, JobStop};
use crate::{DestinationName, DestinationNamingRules};

/// How much a job may make without anybody's agreement: what its caller said (0036 sections 2, 3).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExtractionLimits {
    pub(crate) unlisted_folders: JobUnlistedFolderLimit,
    pub(crate) room: JobRoomPolicy,
}

// ---- an archive with an index ----------------------------------------------------------

/// `also_wanted`: entries that the job is about, and that were refused already.
pub(crate) fn what_it_makes(gathered: &GatheredEntries, also_wanted: u64, naming: DestinationNamingRules, stage: &JobStage) -> Result<JobMakes, JobCancelled> {
    let (all, listed) = count_folders(&gathered.folders, naming, stage)?;
    Ok(JobMakes {
        entries: gathered.entries + also_wanted,
        files: gathered.names,
        folders: all,
        unlisted_folders: all - listed,
        bytes: gathered.bytes_of_names,
    })
}

/// Of a sorted row of folders every one and all those above it, each once. No table is needed for
/// that: what a folder adds are the parts of its name that it does not share with the one before.
#[derive(Debug, Default)]
struct FoldersCounted<'f> {
    all: u64,
    listed: u64,
    before: Vec<&'f [u8]>,
    before_is_listed: bool,
}

impl<'f> FoldersCounted<'f> {
    /// The next one in the row. The same may come twice.
    fn add(&mut self, folder: impl Iterator<Item = &'f [u8]>, is_listed: bool) {
        let mut shared = 0;
        let mut is_new = false;
        for name in folder {
            if !is_new && self.before.get(shared) == Some(&name) {
                shared += 1;
                continue;
            }
            if !is_new {
                self.before.truncate(shared);
                is_new = true;
            }
            self.before.push(name);
            self.all += 1;
        }
        let was_listed = !is_new && self.before_is_listed;
        // The destination itself (`./`) is not made.
        if is_listed && !was_listed && !self.before.is_empty() {
            self.listed += 1;
        }
        self.before_is_listed = is_listed || was_listed;
    }
}

/// All of them, and those that are listed.
fn count_folders(folders: &BTreeMap<Vec<OsString>, GatheredFolder>, naming: DestinationNamingRules, stage: &JobStage) -> Result<(u64, u64), JobCancelled> {
    if naming.case_sensitive && naming.normalisation_sensitive {
        let mut counted = FoldersCounted::default();
        for (folder, GatheredFolder { is_listed, .. }) in folders {
            stage.cx.checkpoint()?;
            counted.add(folder.iter().map(|name| name.as_encoded_bytes()), *is_listed);
        }
        Ok((counted.all, counted.listed))
    } else {
        // `Docs/a` and `docs/b` are in one folder here, and need not be beside each other above. No
        // name has a zero in it.
        let ignored = NameDifferencesIgnored::by(&naming);
        let mut forms = Vec::with_capacity(folders.len());
        for (folder, GatheredFolder { is_listed, .. }) in folders {
            stage.cx.checkpoint()?;
            let mut form = Vec::new();
            for name in folder {
                ignored.append_form(name.as_encoded_bytes(), &mut form);
                form.push(0);
            }
            forms.push((form, *is_listed));
        }
        forms.sort_unstable();
        let mut counted = FoldersCounted::default();
        for (form, is_listed) in &forms {
            stage.cx.checkpoint()?;
            counted.add(form.split_inclusive(|byte| *byte == 0), *is_listed);
        }
        Ok((counted.all, counted.listed))
    }
}

/// The topmost names of what a job makes, for finding out whether some of it is there already.
#[derive(Debug, Default)]
pub(crate) struct FirstNames {
    names: BTreeSet<OsString>,
    /// Then nothing can be said of all of them.
    are_too_many: bool,
}

/// As many are looked for at the destination, if it seems to have too little room (0036 §3).
const MOST_FIRST_NAMES: usize = 1000;

impl FirstNames {
    pub(crate) fn add(&mut self, first: &OsStr) {
        if self.are_too_many || self.names.contains(first) {
            return;
        }
        self.are_too_many = self.names.len() == MOST_FIRST_NAMES;
        if self.are_too_many {
            self.names = BTreeSet::new();
        } else {
            self.names.insert(first.to_owned());
        }
    }

    /// Whether nothing of the job is at the destination. "No" also if that cannot be found out.
    fn are_all_new(&self, places: &dyn ExtractionPlaces, stage: &JobStage) -> Result<bool, JobCancelled> {
        for name in &self.names {
            stage.cx.checkpoint()?;
            let path = places.path(ExtractionPlace::Destination, &DestinationName { components: vec![name.clone()], changes: Vec::new() });
            let _inside = stage.cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: wire(&path) });
            if !std::fs::symlink_metadata(&path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
                return Ok(false);
            }
        }
        Ok(!self.are_too_many)
    }
}

/// Before the first thing is made: whether to go on, which is asked of whoever is there. `Err` if they
/// do not want to, or if nobody is there.
///
/// Folders are asked about first, and then room (0036 §4).
pub(crate) fn asks_whether_to_go_ahead(
    makes: &JobMakes,
    limits: ExtractionLimits,
    first_names: &FirstNames,
    places: &dyn ExtractionPlaces,
    facts: &ExtractionPlacesFacts,
    (archive, destination): (&JobWirePath, &JobWirePath),
    stage: &JobStage,
) -> Result<(), JobStop> {
    let JobMakes { entries, files, folders, unlisted_folders, bytes } = *makes;
    if !limits.unlisted_folders.allows(unlisted_folders, entries) {
        ask_about_folders(ManyFolders { entries, folders: unlisted_folders, is_all: true }, archive, stage)?;
    }

    let ExtractionPlacesFacts { free_files, free_bytes, .. } = *facts;
    if JobRoomLacking::of(files, folders, bytes, free_files, free_bytes).is_none() {
        return Ok(());
    }
    // An extraction that is repeated, and skips what is there, needs no room.
    let must_fit = limits.room == JobRoomPolicy::MustFit && first_names.are_all_new(places, stage)?;
    if !must_fit {
        stage.cx.note(JobDiagnostic::MayNotFit { destination: destination.clone(), makes: *makes, free_files, free_bytes });
        return Ok(());
    }
    let doubt = JobDoubt::NotEnoughRoom { files, folders, bytes, free_files, free_bytes };
    ask(doubt, || JobError::NotEnoughRoom { destination: destination.clone(), makes: *makes, free_files, free_bytes }, stage)
}

/// More that no entry stands for than there may be without somebody's agreement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ManyFolders {
    entries: u64,
    /// If not `is_all`, there are more than these.
    folders: u64,
    is_all: bool,
}

/// Waits on the calling thread. That of an archive without an index is the one that reads it, while
/// others write what it has read.
pub(crate) fn ask_about_folders(ManyFolders { entries, folders, is_all }: ManyFolders, archive: &JobWirePath, stage: &JobStage) -> Result<(), JobStop> {
    ask(JobDoubt::ManyUnlistedFolders { entries, folders, is_all }, || JobError::MakesTooManyFolders { archive: archive.clone(), entries, folders, is_all }, stage)
}

fn ask(doubt: JobDoubt, refused: impl FnOnce() -> JobError, stage: &JobStage) -> Result<(), JobStop> {
    // Of an unattended job nobody is asked, and it is dismissed at once.
    match stage.cx.ask(JobPromptQuestion::GoAhead { doubt })? {
        JobPromptAnswer::GoAhead => Ok(()),
        JobPromptAnswer::Dismissed => Err(refused().into()),
        JobPromptAnswer::Conflict { .. } | JobPromptAnswer::KeepBothAs { .. } | JobPromptAnswer::Password { .. } | JobPromptAnswer::EntryFailed { .. } => {
            unreachable!("{NO_ANSWER_TO_ANOTHER}")
        }
    }
}

// ---- an archive that is read in order ----------------------------------------------------

/// The folders of an archive without an index, counted before each is made, until somebody agrees or
/// the job ends. So what is remembered is bounded by the limit and by the entries that have gone by.
pub(crate) struct FoldersAsTheyCome {
    limit: JobUnlistedFolderLimit,
    ignored: NameDifferencesIgnored,
    /// Whether an entry stands for the folder, by a hash of its name without what does not count here.
    /// Keyed anew for each job, as `DestinationNameClaims` is and for the same reason.
    known: HashMap<u64, bool>,
    keys: RandomState,
    entries: u64,
    unlisted: u64,
}

impl FoldersAsTheyCome {
    /// `None`: nobody wants to know how many there are.
    pub(crate) fn new(limit: JobUnlistedFolderLimit, naming: DestinationNamingRules) -> Option<Box<Self>> {
        let counted = Self { limit, ignored: NameDifferencesIgnored::by(&naming), known: HashMap::new(), keys: RandomState::new(), entries: 0, unlisted: 0 };
        (limit != JobUnlistedFolderLimit::Unlimited).then(|| Box::new(counted))
    }

    /// Another entry that the job is about, of which nothing is made.
    pub(crate) fn passes_by(&mut self) {
        self.entries += 1;
    }

    /// Another entry, before it or a folder for it is made. A folder that was made on the way and is
    /// listed after all stops counting.
    pub(crate) fn come_to(&mut self, name: &DestinationName, is_folder: bool) -> Result<(), ManyFolders> {
        self.entries += 1;
        let mut hasher = self.keys.build_hasher();
        let mut form = Vec::new();
        for (above, component) in name.components.iter().enumerate() {
            let is_last = above + 1 == name.components.len();
            if is_last && !is_folder {
                break;
            }
            form.clear();
            self.ignored.append_form(component.as_encoded_bytes(), &mut form);
            // The length too, so that where one name ends counts.
            hasher.write_usize(form.len());
            hasher.write(&form);
            let folder = hasher.finish();
            match self.known.get_mut(&folder) {
                Some(is_listed) if is_last && !*is_listed => {
                    *is_listed = true;
                    self.unlisted -= 1;
                }
                Some(_) => {}
                None if is_last => drop(self.known.insert(folder, true)),
                None if self.limit.allows(self.unlisted + 1, self.entries) => {
                    self.unlisted += 1;
                    self.known.insert(folder, false);
                }
                None => return Err(ManyFolders { entries: self.entries, folders: self.unlisted, is_all: false }),
            }
        }
        Ok(())
    }
}

/// How many and not which: they are hashes.
impl fmt::Debug for FoldersAsTheyCome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { limit, entries, unlisted, .. } = self;
        f.debug_struct("FoldersAsTheyCome").field("limit", limit).field("entries", entries).field("unlisted", unlisted).finish_non_exhaustive()
    }
}
