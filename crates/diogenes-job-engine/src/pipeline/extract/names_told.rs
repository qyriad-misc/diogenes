//! Which names a person is told of (0033 section 1, "When a name is told").
//!
//! Only when the thing is there, and with the name it has then. What was planned is no news: an
//! entry that is skipped because `ab_c` exists has no other name, and `ab_c` is the person's own.
//! And each file and folder once, for its own name: twenty files in a folder that had to be
//! renamed are one renamed folder.
//!
//! A name is another one if it reads otherwise than in the list. One that lost something in decoding
//! mostly does not, and nobody misses the file: only the log has it (0047 item 6).
//!
//! What is merged is known from the names, by the destination's rules, and between folders of the
//! archive. A folder that was there before and differs from the archive's by case is not
//! noticed: the disk is not asked what each folder is really called.

use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::hash::{BuildHasher as _, Hasher as _};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use diogenes_archive_model::EntryPath;
use diogenes_job_model::{JobAccountCause, JobAccountFate, JobAccountItem, JobItemLabel, JobWireOsString};
use diogenes_job_proto::{DestinationNameChange, JobDiagnostic};

use super::notes::ExtractionNotes;
use super::trouble::label;
use crate::destination_name::NameDifferencesIgnored;
use crate::pipeline::stage::JobStage;
use crate::{DestinationCharacterRules, DestinationName, DestinationNamingRules};

/// Whose choice a name was that is not the archive's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameChosenBy {
    /// Somebody typed it, or chose "Keep Both", now or beforehand. They know.
    TheCaller,
    /// The job, which found the name taken and asked nobody.
    TheJob,
}

/// What has been told, and what is to be known for it.
#[derive(Debug)]
pub(crate) struct NamesTold {
    rules: DestinationNamingRules,
    ignored: NameDifferencesIgnored,
    /// Names that differ can be one name here.
    can_merge: bool,
    /// Some folder is spelled in more than one way.
    some_merge: AtomicBool,
    /// Something is told to be at a place, where something else can come to be.
    some_have_places: AtomicBool,
    keys: RandomState,
    state: Mutex<NamesToldState>,
}

/// Hashes, keyed anew for each job, so that a million names are some megabytes.
#[derive(Debug, Default)]
struct NamesToldState {
    /// How a folder is spelled when it is made, by its place with all differences left out that do
    /// not count here. Empty where no two names are one.
    spelled: HashMap<u64, Box<OsStr>>,
    /// The folders told of, by what the archive calls them.
    folders: HashSet<u64>,
    /// Where a file is that was told of, likewise without differences, and for which cause.
    places: HashMap<u64, JobAccountCause>,
}

/// A place as the disk has it, made from the top down.
#[derive(Debug, Default)]
struct PlaceHere {
    key: u64,
    path: PathBuf,
}

impl NamesTold {
    /// By any rules if nothing is written, since then nothing gets a name.
    pub(crate) fn new(rules: DestinationNamingRules) -> Self {
        Self {
            rules,
            ignored: NameDifferencesIgnored::by(&rules),
            can_merge: !rules.case_sensitive || !rules.normalisation_sensitive,
            some_merge: AtomicBool::new(false),
            some_have_places: AtomicBool::new(false),
            keys: RandomState::new(),
            state: Mutex::default(),
        }
    }

    /// `folder` is what comes next. `true`: it, or one on the way to it, is new and could be spelled in
    /// another way later, so the caller makes it now, before anybody else can: the disk calls a
    /// folder by the first of its spellings, and then that is this one. To be called by one thread.
    pub(crate) fn comes_to(&self, folder: &[OsString]) -> bool {
        if !self.can_merge {
            return false;
        }
        let mut state = self.state();
        let before = state.spelled.len();
        self.way_into(folder, &mut state);
        state.spelled.len() > before
    }

    /// `path`'s folder is there, as `name`.
    pub(crate) fn folder_is_there(&self, path: &EntryPath, name: &DestinationName, notes: &ExtractionNotes, stage: &JobStage) {
        if self.may_be_told(name) {
            self.tell_of_folders(path, name, &name.components, notes, stage);
        }
    }

    /// `path`'s file or link is there, as `given`, chosen by whom. `wanted` is what the rules made
    /// of the archive's name.
    pub(crate) fn file_is_there(&self, path: &EntryPath, wanted: &DestinationName, given: &DestinationName, by: NameChosenBy, notes: &ExtractionNotes, stage: &JobStage) {
        let is_as_wanted = wanted.components.last() == given.components.last();
        if is_as_wanted && !self.may_be_told(wanted) && !self.some_have_places.load(Ordering::Relaxed) {
            return;
        }
        let Some((file, folders)) = given.components.split_last() else { return };
        let mut place = self.tell_of_folders(path, wanted, folders, notes, stage);
        self.go_to_file(&mut place, file);
        self.is_not_there_any_more(place.key, stage);

        let (as_listed, was_changed) = self.as_listed(path, wanted).last().copied().unwrap_or_default();
        // One that lost something in decoding reads here as it does in the list (0047 item 6), but if it had to
        // make way: two of them can be one name.
        let lost_something = wanted.changes.contains(&DestinationNameChange::InvalidUtf8Replaced) && as_listed.contains(char::REPLACEMENT_CHARACTER);
        let cause = match by {
            // What the rules changed the archive never had, whatever became of it after that.
            _ if was_changed || (lost_something && !is_as_wanted) => JobAccountCause::RenamedByRule,
            NameChosenBy::TheJob if !is_as_wanted => JobAccountCause::RenamedBecauseTaken,
            NameChosenBy::TheJob | NameChosenBy::TheCaller => return,
        };
        self.has_a_place(cause, path, place, stage);
    }

    /// What is left of `path`'s file could not be removed, and lies at `name`.
    pub(crate) fn incomplete_file_is_left(&self, path: &EntryPath, name: &DestinationName, stage: &JobStage) {
        let Some((file, folders)) = name.components.split_last() else { return };
        let mut place = self.way_into(folders, &mut self.state());
        self.go_to_file(&mut place, file);
        self.is_not_there_any_more(place.key, stage);
        self.has_a_place(JobAccountCause::IncompleteFileLeft, path, place, stage);
    }

    /// The one new folder that all of it lies in did not get the name `top`, which was taken, but
    /// `given`. `first` is an entry in it.
    pub(crate) fn top_folder_is(&self, first: &EntryPath, top: &OsStr, given: &OsStr, stage: &JobStage) {
        let moved = |place: &JobWireOsString| {
            let Some(place) = place.to_os_string() else { return place.clone() };
            let is_in_it = |(depth, component): (usize, Component<'_>)| depth == 0 && component == Component::Normal(top);
            let anew = Path::new(&place).components().enumerate().map(|(depth, component)| if is_in_it((depth, component)) { given } else { component.as_os_str() });
            wire_name(&anew.collect::<PathBuf>())
        };
        stage.ledger().account(|account| account.move_places(moved));

        let as_listed = self.listed_components(first).next().unwrap_or_default();
        if self.state().folders.insert(self.keys.hash_one(as_listed)) {
            let item = || JobAccountItem { item: JobItemLabel(as_listed.to_owned()), fate: JobAccountFate::NowAt(wire_name(Path::new(given))) };
            stage.ledger().account(|account| account.add(JobAccountCause::RenamedBecauseTaken, item));
        }
    }

    // ---- folders ----------------------------------------------------------------------------

    /// Whether a rule changed anything of `name`, or a folder on its way may be called otherwise.
    fn may_be_told(&self, name: &DestinationName) -> bool {
        let is_a_change = |change: &DestinationNameChange| !matches!(change, DestinationNameChange::LongPathPrefixed | DestinationNameChange::StoredBytesUsedVerbatim);
        name.changes.iter().any(is_a_change) || self.some_merge.load(Ordering::Relaxed)
    }

    /// Tells of each of `folders`, which something of the archive is in or which is an entry itself,
    /// unless that has been done. `name` is of `path`, by the rules, and begins with them.
    fn tell_of_folders(&self, path: &EntryPath, name: &DestinationName, folders: &[OsString], notes: &ExtractionNotes, stage: &JobStage) -> PlaceHere {
        let as_listed = if self.may_be_told(name) { self.as_listed(path, name) } else { Vec::new() };
        let mut place = PlaceHere::default();
        let mut listed = String::new();
        for (depth, folder) in folders.iter().enumerate() {
            let mut state = self.state();
            let merged = self.go_into(&mut place, folder, &mut state);
            let Some((as_listed, was_changed)) = as_listed.get(depth) else { continue };
            if depth > 0 {
                listed.push('/');
            }
            listed.push_str(as_listed);
            let cause = match merged {
                // As for a file: the archive's name is nowhere, merged or not.
                _ if *was_changed => JobAccountCause::RenamedByRule,
                Some(_) => JobAccountCause::FoldersMerged,
                None => continue,
            };
            if !state.folders.insert(self.keys.hash_one(&listed)) {
                continue;
            }
            drop(state);

            let now_at = wire_name(&place.path);
            // What a rule changed was noted when the entries were gathered.
            if let Some(because) = merged {
                let changed = || JobDiagnostic::DestinationNameChanged { entry: path.clone(), name: now_at.clone(), changes: vec![because] };
                notes.note(path, changed, stage);
            }
            let item = || JobAccountItem { item: JobItemLabel(listed.clone()), fate: JobAccountFate::NowAt(now_at.clone()) };
            stage.ledger().account(|account| account.add(cause, item));
        }
        place
    }

    fn way_into(&self, folders: &[OsString], state: &mut NamesToldState) -> PlaceHere {
        let mut place = PlaceHere::default();
        for folder in folders {
            self.go_into(&mut place, folder, state);
        }
        place
    }

    /// One folder further. By how much its name differs from the one it was made with, if it does.
    fn go_into(&self, place: &mut PlaceHere, folder: &OsStr, state: &mut NamesToldState) -> Option<DestinationNameChange> {
        place.key = self.key(place.key, folder);
        if !self.can_merge {
            place.path.push(folder);
            return None;
        }
        let spelled = state.spelled.entry(place.key).or_insert_with(|| folder.into());
        place.path.push(&**spelled);
        if **spelled == *folder {
            return None;
        }
        self.some_merge.store(true, Ordering::Relaxed);
        let but_for_normalisation = NameDifferencesIgnored::by(&DestinationNamingRules { case_sensitive: true, ..self.rules });
        let form = |name: &OsStr| {
            let mut form = Vec::new();
            but_for_normalisation.append_form(name.as_encoded_bytes(), &mut form);
            form
        };
        Some(if form(spelled) == form(folder) { DestinationNameChange::NormalisationCollision } else { DestinationNameChange::CaseFoldCollision })
    }

    fn go_to_file(&self, place: &mut PlaceHere, file: &OsStr) {
        place.key = self.key(place.key, file);
        place.path.push(file);
    }

    fn key(&self, folder: u64, component: &OsStr) -> u64 {
        let mut form = Vec::new();
        self.ignored.append_form(component.as_encoded_bytes(), &mut form);
        let mut hasher = self.keys.build_hasher();
        hasher.write_u64(folder);
        hasher.write(&form);
        hasher.finish()
    }

    // ---- what is at a place --------------------------------------------------------------------

    fn has_a_place(&self, cause: JobAccountCause, path: &EntryPath, place: PlaceHere, stage: &JobStage) {
        self.state().places.insert(place.key, cause);
        self.some_have_places.store(true, Ordering::Relaxed);
        stage.ledger().account(|account| account.add(cause, || JobAccountItem { item: label(path), fate: JobAccountFate::NowAt(wire_name(&place.path)) }));
    }

    /// Something has just got this place, so whatever was told to be there has been replaced.
    fn is_not_there_any_more(&self, place: u64, stage: &JobStage) {
        if !self.some_have_places.load(Ordering::Relaxed) {
            return;
        }
        let Some(cause) = self.state().places.remove(&place) else { return };
        let is_it = |other: &JobWireOsString| {
            let other = other.to_os_string().unwrap_or_default();
            Path::new(&other).components().fold(0, |folder, component| self.key(folder, component.as_os_str())) == place
        };
        stage.ledger().account(|account| account.take_back(cause, is_it));
    }

    // ---- what the archive says -----------------------------------------------------------------

    /// What the archive calls each component of `name`, as somebody reads it in the list, and whether a rule
    /// made another of it.
    fn as_listed<'p>(&self, path: &'p EntryPath, name: &DestinationName) -> Vec<(&'p str, bool)> {
        // Then the bytes differ, and it reads the same.
        let is_verbatim = name.changes.contains(&DestinationNameChange::StoredBytesUsedVerbatim);
        let was_changed = |(listed, here): (&'p str, &OsString)| (listed, listed.as_bytes() != here.as_encoded_bytes() && !is_verbatim);
        self.listed_components(path).zip(&name.components).map(was_changed).collect()
    }

    /// As [`destination_name`](crate::destination_name) takes a name apart.
    fn listed_components<'p>(&self, path: &'p EntryPath) -> impl Iterator<Item = &'p str> + use<'p> {
        let is_windows = self.rules.characters == DestinationCharacterRules::Windows;
        path.decoded.split(move |character| character == '/' || (is_windows && character == '\\')).filter(|part| !matches!(*part, "" | "."))
    }

    fn state(&self) -> MutexGuard<'_, NamesToldState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn wire_name(path: &Path) -> JobWireOsString {
    JobWireOsString::from_os_str(path.as_os_str())
}
