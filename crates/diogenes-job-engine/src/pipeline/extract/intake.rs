//! Sorting an archive's entries into what is to be done with each.
//!
//! Entries are looked at in the archive's order, by one thread, whoever extracts them
//! afterwards: which of two entries of one name is the first must not depend on which
//! thread was faster.

use std::collections::BTreeMap;
use std::ffi::OsString;

use diogenes_archive_model::{ArchiveReported, EntryKind, EntryPath, EntryRecord, EntryRef, EntryTimestamp};
use diogenes_job_model::JobWireOsString;
use diogenes_job_proto::{DestinationNameChange, JobDiagnostic};

use super::entry::reported;
use super::notes::ExtractionNotes;
use super::selection::ExtractionSelection;
use super::trouble::EntryFailure;
use crate::pipeline::stage::{JobStage, JobStop};
use crate::plan::JobEntrySizeHistogram;
use crate::{DestinationAccess, DestinationName, DestinationNameClaims, DestinationNamingRules, destination_name};

/// An entry before this one has the name already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RepeatedName {
    /// `None`: the names are the same to the letter.
    pub(crate) only_because: Option<DestinationNameChange>,
}

/// A link, made after every file: what it leads to is then there, and no entry was
/// extracted through it.
#[derive(Debug)]
pub(crate) struct LinkToMake {
    pub(crate) ordinal: u64,
    pub(crate) path: EntryPath,
    pub(crate) modified: Option<EntryTimestamp>,
    pub(crate) name: DestinationName,
    pub(crate) repeated: Option<RepeatedName>,
    pub(crate) target: EntryPath,
    /// `target` is an entry, and not a text to put into the link.
    pub(crate) is_hard: bool,
}

/// What is to be done with one entry.
#[derive(Debug)]
pub(crate) enum EntryTask {
    /// Not one of those the job is about.
    NotAsked,
    /// Nothing to do any more: it was refused, and that was said.
    LeftOut(EntryFailure),
    Folder(DestinationName, DestinationAccess),
    File { name: DestinationName, repeated: Option<RepeatedName> },
    Link(Box<LinkToMake>),
}

/// The names given out so far, and the job's selection.
#[derive(Debug)]
pub(crate) struct ExtractionIntake {
    selection: ExtractionSelection,
    /// `None`: nothing is written, so no entry needs a name there.
    naming: Option<(DestinationNamingRules, DestinationNameClaims)>,
}

impl ExtractionIntake {
    pub(crate) fn new(selection: ExtractionSelection, naming: Option<DestinationNamingRules>) -> Self {
        Self { selection, naming: naming.map(|rules| (rules, DestinationNameClaims::new(rules))) }
    }

    pub(crate) fn selection(&self) -> &ExtractionSelection {
        &self.selection
    }

    /// `Err` ends the job: the archive is not the one the entries were chosen from.
    pub(crate) fn take(&mut self, record: &EntryRecord, notes: &ExtractionNotes, stage: &JobStage) -> Result<EntryTask, JobStop> {
        if !self.selection.takes(record)? {
            return Ok(EntryTask::NotAsked);
        }
        let path = &record.metadata.path;
        let kind = kind_of(record);
        if let EntryKind::Special(_) = kind {
            return Ok(EntryTask::LeftOut(EntryFailure::special_file(path)));
        }

        let name = match &self.naming {
            Some((rules, _)) => match destination_name(path, rules) {
                Ok(name) => name,
                Err(refusal) => return Ok(EntryTask::LeftOut(EntryFailure::refused_name(path, refusal))),
            },
            None => DestinationName { components: Vec::new(), changes: Vec::new() },
        };
        let is_folder = kind == EntryKind::Directory;
        let mut repeated = None;
        if let Some((_, claims)) = &mut self.naming {
            if let Err(collision) = claims.claim(&name, is_folder, record.ordinal) {
                repeated = Some(RepeatedName { only_because: collision.only_because });
            }
            if name.components.is_empty() && !is_folder {
                // A file that is the destination itself: there is no name to give it.
                return Ok(EntryTask::LeftOut(EntryFailure::name_taken_for_good(path)));
            }
            if !name.changes.is_empty() {
                let changed = || JobDiagnostic::DestinationNameChanged {
                    entry: path.clone(),
                    name: JobWireOsString::from_os_str(name.relative_path().as_os_str()),
                    changes: name.changes.clone(),
                };
                notes.note(path, changed, stage);
            }
        }

        let link = |name, repeated, target, is_hard| {
            EntryTask::Link(Box::new(LinkToMake { ordinal: record.ordinal, path: path.clone(), modified: reported(record.metadata.modified), name, repeated, target, is_hard }))
        };
        Ok(match kind {
            EntryKind::Directory => EntryTask::Folder(name, DestinationAccess::listed(&record.metadata)),
            EntryKind::File => EntryTask::File { name, repeated },
            EntryKind::Symlink { target } => link(name, repeated, target, false),
            EntryKind::Hardlink { target } => link(name, repeated, target, true),
            EntryKind::Special(_) => unreachable!("it was left out above"),
        })
    }

    pub(crate) fn finish(self) -> Result<(), JobStop> {
        self.selection.finish()
    }
}

/// If the archive does not say: a name that ends in a separator is a folder's, as every
/// format has it that has no other way to say so. Anything else has its data tried.
fn kind_of(record: &EntryRecord) -> EntryKind {
    match &record.metadata.kind {
        ArchiveReported::Reported(kind) => kind.clone(),
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend if record.metadata.path.decoded.ends_with('/') => EntryKind::Directory,
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => EntryKind::File,
    }
}

/// Everything a job with an index has to do, sorted before any of it is done.
///
/// Per entry this holds 96 bytes for a file, and for a link its two names; and each
/// folder's name once.
#[derive(Debug)]
pub(crate) struct GatheredEntries {
    pub(crate) files: Vec<EntryRef>,
    /// Of a name that another entry had first.
    pub(crate) repeated: Vec<(EntryRef, RepeatedName)>,
    pub(crate) links: Vec<LinkToMake>,
    /// Of the folders the archive has an entry for.
    pub(crate) folder_entries: Vec<(EntryPath, DestinationName)>,
    /// Those, and those that only a file's path names; with who may use them, which is what
    /// all their entries allow.
    pub(crate) folders: BTreeMap<Vec<OsString>, DestinationAccess>,
    pub(crate) sizes: JobEntrySizeHistogram,
    /// Of all entries the job is about. Those that were refused were counted already.
    pub(crate) entries: u64,
    /// `None`: of some it is not known.
    pub(crate) bytes: Option<u64>,
    pub(crate) top: TopFolder,
}

/// Whether everything lies in one folder of the archive's own, so that one rename can
/// commit it all (0008 §5, `StagedRoot`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TopFolder {
    NothingYet,
    /// With the first entry in it, which stands for it where an entry has to be named.
    One(OsString, Box<EntryPath>),
    Several,
}

impl GatheredEntries {
    pub(crate) fn new() -> Self {
        Self {
            files: Vec::new(),
            repeated: Vec::new(),
            links: Vec::new(),
            folder_entries: Vec::new(),
            folders: BTreeMap::new(),
            sizes: JobEntrySizeHistogram::EMPTY,
            entries: 0,
            bytes: Some(0),
            top: TopFolder::NothingYet,
        }
    }

    pub(crate) fn add(&mut self, record: &EntryRecord, task: EntryTask) {
        let path = &record.metadata.path;
        let entry = || EntryRef { ordinal: record.ordinal, check: record.check.clone() };
        match task {
            EntryTask::NotAsked | EntryTask::LeftOut(_) => return,
            EntryTask::Folder(name, access) => {
                self.top.add(&name, true, path);
                self.folders.entry(name.components.clone()).and_modify(|before| *before = before.and(access)).or_insert(access);
                self.folder_entries.push((path.clone(), name));
            }
            EntryTask::File { name, repeated } => {
                self.top.add(&name, false, path);
                self.add_parent(&name);
                self.sizes.add(record.metadata.size);
                self.bytes = match (self.bytes, record.metadata.size) {
                    // A total beyond any number is a lie and not a total.
                    (Some(bytes), ArchiveReported::Reported(size)) => bytes.checked_add(size),
                    _ => None,
                };
                match repeated {
                    None => self.files.push(entry()),
                    Some(repeated) => self.repeated.push((entry(), repeated)),
                }
            }
            EntryTask::Link(link) => {
                self.top.add(&link.name, false, path);
                self.add_parent(&link.name);
                self.links.push(*link);
            }
        }
        self.entries += 1;
    }

    fn add_parent(&mut self, name: &DestinationName) {
        if let Some((_, parent @ [_, ..])) = name.components.split_last()
            && !self.folders.contains_key(parent)
        {
            self.folders.insert(parent.to_vec(), DestinationAccess::AS_USUAL);
        }
    }
}

impl TopFolder {
    fn add(&mut self, name: &DestinationName, is_folder: bool, path: &EntryPath) {
        let Some(first) = name.components.first() else { return };
        if !is_folder && name.components.len() == 1 {
            *self = Self::Several;
        }
        match self {
            Self::NothingYet => *self = Self::One(first.clone(), Box::new(path.clone())),
            Self::One(top, _) if top == first => {}
            Self::One(..) | Self::Several => *self = Self::Several,
        }
    }
}
