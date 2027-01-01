//! What an extraction is tested with: a destination that does as it is told, and
//! archives that are not what they seem.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::fs::File;
use std::io;
use std::io::Read;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend};
use diogenes_archive::{
    ArchiveBackend, ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet, ArchiveError, ArchiveIndexedReader, ArchiveSecrets,
    ArchiveSequentialReader, ArchiveSession, ArchiveSource, BackendAttemptError, JobStageContext,
};
use diogenes_archive_model::{
    ArchiveListing, ArchiveSessionFacts, BackendCandidate, BackendId, BackendPresence, BackendRefusal, BackendRule, BackendRuleId, BackendRuleOrigin,
    BackendRuleScope, BackendSelfTestReport, EntryIndependence, EntryRef,
};
use diogenes_job_model::{
    JobAccount, JobAccountCause, JobAccountClass, JobAccountFate, JobAccountPart, JobCommand, JobId, JobOutcome, JobProgressSnapshot, JobPrompt,
    JobInPlace, JobPromptAnswer, JobPromptId,
};
use diogenes_job_proto::{ArchiveJobOutcome, ArchiveJobReport, JobArchiveHold, JobMakes, JobStagingPlan, JobTuning};

use super::super::*;
use crate::pipeline::control::{JobSupervision, supervise};
use crate::{DestinationNamingRules, JobDestination, JobDeviceFacts, JobLink};

/// A directory of its own, removed when it is dropped.
#[derive(Debug)]
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        loop {
            let path = std::env::temp_dir().join(format!("diogenes-extract-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                // Left by a run that was killed, whose number this one has again.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("{}: {error}", path.display()),
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Called with what is about to be made, on the thread that makes it. `Some`: that is
/// what comes of it.
type Interfere = dyn Fn(&str, ExtractionPlace, &Path, &JobStageContext) -> Option<Result<File, DestinationError>> + Send + Sync;

/// In `JobDestination`'s place, where a test has to interfere: two real trees, made with
/// `std::fs`, that trust every name. **Not** what keeps an extraction inside its
/// destination, and it says so by not being compiled into anything but these tests.
pub struct PlacesDouble {
    root: PathBuf,
    pub facts: ExtractionPlacesFacts,
    /// It takes names that differ by ASCII case for one, whatever the disk below does, and keeps the
    /// first.
    pub folds_case: bool,
    spelled: Mutex<BTreeMap<(PathBuf, OsString), OsString>>,
    /// As if somebody had every file of the destination open.
    pub keeps_what_is_discarded: bool,
    /// A look and a rename are one step to everybody else here, where the system has no
    /// such step or this does not know it.
    #[cfg(not(target_os = "linux"))]
    commit: Mutex<()>,
    folders_made: Mutex<Vec<PathBuf>>,
    /// Of each entry that stands for a folder in the destination.
    listed: Mutex<Vec<PathBuf>>,
    entries_taken_back: AtomicU64,
    /// What it says of whatever it replaces. When that was made it does not know.
    pub replaced: JobDestinationReplaced,
    /// Which threads made files, by path.
    pub made_by: Mutex<BTreeMap<String, String>>,
    pub interfere: Box<Interfere>,
}

impl fmt::Debug for PlacesDouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlacesDouble").field("root", &self.root).finish_non_exhaustive()
    }
}

pub const STAGING: &str = ".diogenes-staging-test";

impl PlacesDouble {
    /// A local disk that can do several things at once.
    pub fn new(root: &Path) -> Self {
        let device = JobDeviceFacts { seek_penalty: JobDeviceAnswer::No, remote: JobDeviceAnswer::No, atomic_no_replace: JobDeviceAnswer::Yes };
        Self {
            root: root.to_owned(),
            facts: ExtractionPlacesFacts { device, can_stage: true, naming: DestinationNamingRules::UNIX, free_bytes: None, free_files: None },
            folds_case: false,
            spelled: Mutex::default(),
            keeps_what_is_discarded: false,
            #[cfg(not(target_os = "linux"))]
            commit: Mutex::default(),
            folders_made: Mutex::default(),
            listed: Mutex::default(),
            entries_taken_back: AtomicU64::new(0),
            replaced: JobDestinationReplaced::FromBefore,
            made_by: Mutex::default(),
            interfere: Box::new(|_, _, _, _| None),
        }
    }

    pub fn interfering(self, interfere: impl Fn(&str, ExtractionPlace, &Path, &JobStageContext) -> Option<Result<File, DestinationError>> + Send + Sync + 'static) -> Self {
        Self { interfere: Box::new(interfere), ..self }
    }

    fn at(&self, place: ExtractionPlace, name: &DestinationName) -> PathBuf {
        let tree = match place {
            ExtractionPlace::Staging => self.root.join(STAGING),
            ExtractionPlace::Destination => self.root.clone(),
        };
        if !self.folds_case {
            return tree.join(name.relative_path());
        }
        // Whoever asks first says how it is spelled, or two threads would each make their own.
        let mut spelled = self.spelled.lock().unwrap();
        name.components.iter().fold(tree, |folder, name| {
            let there = std::fs::read_dir(&folder).into_iter().flatten().map(|entry| entry.unwrap().file_name());
            let same = there.into_iter().find(|there| there.eq_ignore_ascii_case(name));
            let first = spelled.entry((folder.clone(), name.to_ascii_lowercase())).or_insert_with(|| name.clone());
            folder.join(same.as_ref().unwrap_or(first))
        })
    }

    #[cfg(target_os = "linux")]
    fn rename_if_free(&self, from: &Path, to: &Path) -> io::Result<()> {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        Ok(renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE)?)
    }

    #[cfg(not(target_os = "linux"))]
    fn rename_if_free(&self, from: &Path, to: &Path) -> io::Result<()> {
        let _one_step = self.commit.lock().unwrap();
        if to.symlink_metadata().is_ok() {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        std::fs::rename(from, to)
    }

    fn make_parents(&self, path: &Path) -> io::Result<()> {
        // As a rule, and then this is one call.
        if path.parent().unwrap().is_dir() {
            return Ok(());
        }
        // Windows calls it a path that is not found.
        if path.ancestors().skip(1).any(Path::is_file) {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        let missing: Vec<PathBuf> = path.ancestors().skip(1).take_while(|folder| !folder.exists()).map(Path::to_owned).collect();
        std::fs::create_dir_all(path.parent().unwrap())?;
        self.folders_made.lock().unwrap().extend(missing);
        Ok(())
    }
}

fn result<T>(call: JobSyscall, path: &Path, result: io::Result<T>) -> Result<T, DestinationError> {
    result.map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists | io::ErrorKind::NotADirectory => DestinationError::Taken { path: wire(path) },
        io::ErrorKind::InvalidFilename => DestinationError::NoSuchName { path: wire(path), error: error.to_string() },
        _ => DestinationError::Failed(ArchiveError::io(JobSyscallSite { call, path: wire(path) }, &error)),
    })
}

impl ExtractionPlaces for PlacesDouble {
    fn facts(&self, _cx: &JobStageContext) -> Result<ExtractionPlacesFacts, DestinationError> {
        Ok(self.facts)
    }

    fn staging(&self) -> Vec<JobWirePath> {
        vec![wire(&self.root.join(STAGING))]
    }

    fn begin(&self, _cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.root.join(STAGING);
        result(JobSyscall::CreateDirectory, &path, std::fs::create_dir(&path))
    }

    fn create_file(&self, place: ExtractionPlace, name: &DestinationName, _access: DestinationAccess, cx: &JobStageContext) -> Result<File, DestinationError> {
        let path = self.at(place, name);
        let thread = std::thread::current().name().unwrap().rsplit('/').next().unwrap().to_owned();
        self.made_by.lock().unwrap().insert(name.relative_path().to_string_lossy().into_owned(), thread);
        if let Some(instead) = (self.interfere)("create", place, &path, cx) {
            return instead;
        }
        result(JobSyscall::Open, &path, self.make_parents(&path).and_then(|()| File::options().write(true).create_new(true).open(&path)))
    }

    fn create_folder(&self, place: ExtractionPlace, name: &DestinationName, _access: DestinationAccess, _cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.at(place, name);
        // Made first and looked at afterwards, as the real one does: a writer can make the same folder
        // for a file in it at any moment.
        match self.make_parents(&path).and_then(|()| std::fs::create_dir(&path)) {
            Ok(()) => {
                self.folders_made.lock().unwrap().push(path);
                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.symlink_metadata().is_ok_and(|there| there.is_dir()) => Ok(()),
            Err(error) => result(JobSyscall::CreateDirectory, &path, Err(error)),
        }
    }

    #[cfg(unix)]
    fn create_link(&self, place: ExtractionPlace, name: &DestinationName, target: &Path, _cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.at(place, name);
        result(JobSyscall::Open, &path, self.make_parents(&path).and_then(|()| std::os::unix::fs::symlink(target, &path)))
    }

    #[cfg(windows)]
    fn create_link(&self, place: ExtractionPlace, name: &DestinationName, target: &Path, _cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.at(place, name);
        result(JobSyscall::Open, &path, self.make_parents(&path).and_then(|()| std::os::windows::fs::symlink_file(target, &path)))
    }

    fn create_hard_link(
        &self,
        place: ExtractionPlace,
        name: &DestinationName,
        existing_place: ExtractionPlace,
        existing: &DestinationName,
        _cx: &JobStageContext,
    ) -> Result<(), DestinationError> {
        let path = self.at(place, name);
        result(JobSyscall::Open, &path, self.make_parents(&path).and_then(|()| std::fs::hard_link(self.at(existing_place, existing), &path)))
    }

    fn commit(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, cx: &JobStageContext) -> Result<(), DestinationError> {
        let (from, to) = (self.at(ExtractionPlace::Staging, staged), self.at(place, name));
        if let Some(instead) = (self.interfere)("commit", place, &to, cx) {
            return instead.map(drop);
        }
        result(JobSyscall::Rename, &to, self.make_parents(&to))?;
        result(JobSyscall::Rename, &to, self.rename_if_free(&from, &to))
    }

    fn replace(&self, staged: &DestinationName, place: ExtractionPlace, name: &DestinationName, _cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError> {
        let (from, to) = (self.at(ExtractionPlace::Staging, staged), self.at(place, name));
        if to.symlink_metadata().is_ok_and(|there| there.is_dir()) {
            return Err(DestinationError::Taken { path: wire(&to) });
        }
        result(JobSyscall::Rename, &to, self.make_parents(&to).and_then(|()| std::fs::rename(from, &to)))?;
        Ok(self.replaced)
    }

    fn replace_from_beside(&self, written: &DestinationName, name: &DestinationName, _cx: &JobStageContext) -> Result<JobDestinationReplaced, DestinationError> {
        let (from, to) = (self.at(ExtractionPlace::Destination, written), self.at(ExtractionPlace::Destination, name));
        result(JobSyscall::Rename, &to, std::fs::rename(from, &to))?;
        Ok(self.replaced)
    }

    fn discard(&self, place: ExtractionPlace, name: &DestinationName, _cx: &JobStageContext) -> Result<(), DestinationError> {
        let path = self.at(place, name);
        if self.keeps_what_is_discarded && place == ExtractionPlace::Destination {
            return result(JobSyscall::Remove, &path, Err(io::Error::other("it is in use")));
        }
        match std::fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => result(JobSyscall::Remove, &path, Err(error)),
            _ => Ok(()),
        }
    }

    fn keep_folder(&self, place: ExtractionPlace, name: &DestinationName) {
        if place == ExtractionPlace::Destination {
            self.listed.lock().unwrap().push(self.at(place, name));
        }
    }

    fn drop_unlisted_folders_from_staging(&self, _cx: &JobStageContext) -> Result<(), DestinationError> {
        Ok(())
    }

    fn remove_what_is_not_kept(&self, ending: JobDestinationEnding, cx: &JobStageContext) -> Vec<JobWirePath> {
        let staging = self.root.join(STAGING);
        let _ = (self.interfere)("remove", ExtractionPlace::Staging, &staging, cx);
        let removed = {
            let _inside = cx.entering(JobSyscallSite { call: JobSyscall::Remove, path: wire(&staging) });
            std::fs::remove_dir_all(&staging)
        };
        if ending == JobDestinationEnding::Stopped {
            let mut made = std::mem::take(&mut *self.folders_made.lock().unwrap());
            made.sort_by_key(|folder| std::cmp::Reverse(folder.components().count()));
            made.iter().for_each(|folder| drop(std::fs::remove_dir(folder)));
            let gone = self.listed.lock().unwrap().iter().filter(|folder| !folder.is_dir()).count();
            self.entries_taken_back.store(gone as u64, Ordering::Relaxed);
        }
        match removed {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                // As the real one says it. Without this a test that finds debris cannot say why.
                cx.note(JobDiagnostic::GuaranteeDegraded { because: format!("“{}” could not be removed: {error}", staging.display()) });
                vec![wire(&staging)]
            }
            _ => vec![],
        }
    }

    /// How many there are is for `JobDestination` to know.
    fn folders_there(&self) -> u64 {
        0
    }

    fn entries_taken_back(&self) -> u64 {
        self.entries_taken_back.load(Ordering::Relaxed)
    }

    fn path(&self, place: ExtractionPlace, name: &DestinationName) -> PathBuf {
        self.at(place, name)
    }
}

/// Every file and link below `root`, with its contents or `-> target`. Folders end in
/// `/` and are there only if they are empty.
pub fn tree(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, folder: &Path, found: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            let metadata = path.symlink_metadata().unwrap();
            if metadata.is_symlink() {
                found.insert(name, format!("-> {}", std::fs::read_link(&path).unwrap().display()).replace('\\', "/"));
            } else if metadata.is_dir() {
                let before = found.len();
                walk(root, &path, found);
                if found.len() == before {
                    found.insert(name + "/", String::new());
                }
            } else {
                found.insert(name, String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(root, root, &mut found);
    found
}

/// Every file, link and folder below `root`, with what tells it from another of its name: the number by which the disk
/// knows it, and for a file when it was last changed. The number alone does not do: ext4 gave that of a file which the
/// job had replaced to the next that it made, and that came to lie in the same place.
fn what_is_there(root: &Path) -> BTreeMap<PathBuf, (u64, i64, i64)> {
    let mut found = BTreeMap::new();
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        // The destination itself may not be there.
        for entry in std::fs::read_dir(&folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            let metadata = path.symlink_metadata().unwrap();
            if metadata.is_dir() {
                folders.push(path.clone());
            }
            #[cfg(unix)]
            let what = {
                use std::os::unix::fs::MetadataExt as _;
                if metadata.is_dir() { (metadata.ino(), 0, 0) } else { (metadata.ino(), metadata.ctime(), metadata.ctime_nsec()) }
            };
            #[cfg(not(unix))]
            let what = (0, 0, 0);
            found.insert(path, what);
        }
    }
    found
}

pub fn files<const N: usize>(expected: [(&str, &str); N]) -> BTreeMap<String, String> {
    expected.into_iter().map(|(name, contents)| (name.to_owned(), contents.to_owned())).collect()
}

/// A toy archive's backend that says something else about it than is true.
#[derive(Clone)]
pub struct AlteredBackend {
    /// Of a record, after its check was made: so a job finds the entry it asked for.
    pub alter: Arc<dyn Fn(&mut EntryRecord) + Send + Sync>,
    pub independence: Option<EntryIndependence>,
    /// Payload read, by any session.
    pub read: Arc<AtomicU64>,
    /// Before each read of payload.
    pub on_read: Arc<dyn Fn() + Send + Sync>,
    /// Read in order, the archive turns out to be damaged after that many entries.
    pub damaged_after: Option<u64>,
}

impl AlteredBackend {
    pub fn new() -> Self {
        Self { alter: Arc::new(|_| ()), independence: None, read: Arc::default(), on_read: Arc::new(|| ()), damaged_after: None }
    }

    pub fn altering(alter: impl Fn(&mut EntryRecord) + Send + Sync + 'static) -> Self {
        Self { alter: Arc::new(alter), ..Self::new() }
    }

    fn around(&self, inside: Box<dyn ArchiveSession>) -> AlteredSession {
        let mut facts = inside.facts().clone();
        facts.independence = self.independence.unwrap_or(facts.independence);
        AlteredSession { inside, by: self.clone(), facts }
    }
}

impl fmt::Debug for AlteredBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlteredBackend").field("independence", &self.independence).finish_non_exhaustive()
    }
}

impl ArchiveBackend for AlteredBackend {
    fn id(&self) -> BackendId {
        BackendId("toy".to_owned())
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        ToyArchiveBackend::new("toy").presence()
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        Ok(Box::new(self.around(ToyArchiveBackend::new("toy").open(source, options, cx)?)))
    }

    fn self_test(&self, _cx: &JobStageContext) -> BackendSelfTestReport {
        BackendSelfTestReport::default()
    }
}

#[derive(Debug)]
struct AlteredSession {
    inside: Box<dyn ArchiveSession>,
    by: AlteredBackend,
    facts: ArchiveSessionFacts,
}

impl ArchiveSession for AlteredSession {
    fn facts(&self) -> &ArchiveSessionFacts {
        &self.facts
    }

    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError> {
        let by = self.by.clone();
        self.inside.list(
            &mut |mut record| {
                (by.alter)(&mut record);
                sink(record)
            },
            cx,
        )
    }

    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
        if self.inside.indexed().is_some() { Some(self) } else { None }
    }

    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
        Ok(Box::new(self.by.around(self.inside.try_clone()?)))
    }

    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
        Ok(Box::new(AlteredSequentialReader { inside: self.inside.into_sequential()?, by: self.by }))
    }
}

impl ArchiveIndexedReader for AlteredSession {
    fn record(&mut self, entry: &EntryRef) -> Result<EntryRecord, ArchiveError> {
        let mut record = self.inside.indexed().unwrap().record(entry)?;
        (self.by.alter)(&mut record);
        Ok(record)
    }

    fn open_entry(&mut self, entry: &EntryRef, secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, ArchiveError> {
        let data = self.inside.indexed().unwrap().open_entry(entry, secrets)?;
        Ok(Box::new(CountedData { data, by: self.by.clone() }))
    }
}

#[derive(Debug)]
struct AlteredSequentialReader {
    inside: Box<dyn ArchiveSequentialReader>,
    by: AlteredBackend,
}

impl ArchiveSequentialReader for AlteredSequentialReader {
    fn next_entry(&mut self, secrets: &ArchiveSecrets) -> Result<Option<(EntryRecord, &mut dyn Read)>, ArchiveError> {
        let Some((mut record, data)) = self.inside.next_entry(secrets)? else { return Ok(None) };
        if self.by.damaged_after.is_some_and(|sound| record.ordinal >= sound) {
            return Err(ArchiveError::Damaged { what: "the archive ends here".to_owned() });
        }
        (self.by.alter)(&mut record);
        Ok(Some((record, data)))
    }
}

struct CountedData<'d> {
    data: Box<dyn Read + Send + 'd>,
    by: AlteredBackend,
}

impl fmt::Debug for CountedData<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CountedData").field("by", &self.by).finish_non_exhaustive()
    }
}

impl Read for CountedData<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        (self.by.on_read)();
        let count = self.data.read(buffer)?;
        self.by.read.fetch_add(count as u64, Ordering::Relaxed);
        Ok(count)
    }
}

/// What to do with an archive, and where: changed by a test before it is run.
pub struct Setting {
    pub scratch: Scratch,
    pub request: ExtractionRequest,
    pub tuning: JobTuning,
    places: Option<PlacesDouble>,
}

impl fmt::Debug for Setting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Setting").field("request", &self.request).finish_non_exhaustive()
    }
}

pub fn chain() -> BackendChoice {
    chain_of("toy")
}

pub fn chain_of(backend: &str) -> BackendChoice {
    let rule = BackendRule {
        id: BackendRuleId("test".to_owned()),
        when: BackendRuleScope::default(),
        order: vec![BackendCandidate::Backend(BackendId(backend.to_owned()))],
        because: "the test says so".to_owned(),
        origin: BackendRuleOrigin::ShippedDefault,
    };
    BackendChoice::Chain { rules: vec![rule], exclusions: vec![] }
}

pub fn among(backend: impl ArchiveBackend + 'static) -> ArchiveCandidateSet {
    let row = ArchiveCandidateRow { candidate: BackendCandidate::Backend(backend.id()), linkage: ArchiveCandidateLinkage::Backend(Arc::new(backend)) };
    ArchiveCandidateSet::new(vec![row], vec![]).unwrap()
}

impl Setting {
    /// Everything in `archive` into an empty folder, on four cores, with somebody there
    /// to ask, by whom nothing is decided beforehand.
    pub fn new(archive: &ToyArchive) -> Self {
        let scratch = Scratch::new();
        let path = scratch.0.join("archive.toy");
        std::fs::write(&path, archive.to_bytes()).unwrap();
        std::fs::create_dir(scratch.0.join("out")).unwrap();
        let places = PlacesDouble::new(&scratch.0.join("out"));
        // As good as for ever. A hosted Windows runner stands still for half a second now and then, and a
        // job that is stopped just then and gives up on its own cleaning says that its staging is left.
        let tuning = JobTuning { cancel_grace: LONGEST / 2, ..JobTuning::default() };
        let request = ExtractionRequest {
            archive: wire(&path),
            fingerprint: None,
            held_to: JobArchiveHold::NoDocument,
            selection: EntrySelection::All,
            backend: chain(),
            isolation: None,
            plan_overrides: JobPlanOverrides::default(),
            candidates: among(ToyArchiveBackend::new("toy")),
            conflicts: JobConflictPolicy::Ask,
            prompts: JobPromptRoute::Interactive,
            max_staged_uncommitted: tuning.max_staged_uncommitted,
            limits: ExtractionLimits { unlisted_folders: tuning.unlisted_folders, room: tuning.room },
            output: None,
            machine: JobMachineFacts { cores: 4.try_into().unwrap(), closing_is_slow: false },
        };
        Self { scratch, request, tuning, places: Some(places) }
    }

    pub fn out(&self) -> PathBuf {
        self.scratch.0.join("out")
    }

    pub fn put(self, name: &str, contents: &str) -> Self {
        let path = self.out().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
        self
    }

    pub fn through(mut self, backend: AlteredBackend) -> Self {
        self.request.candidates = among(backend);
        self
    }

    pub fn places(mut self, change: impl FnOnce(PlacesDouble) -> PlacesDouble) -> Self {
        self.places = self.places.map(change);
        self
    }

    /// To a destination with Windows' rules for names, which differ by case for nobody.
    pub fn with_names_as_on_windows(self) -> Self {
        self.places(|mut places| {
            places.facts.naming = DestinationNamingRules::WINDOWS;
            places.folds_case = true;
            places
        })
    }

    /// For a test in which something never comes back.
    pub fn giving_up_soon(mut self) -> Self {
        self.tuning.cancel_grace = Duration::from_millis(300);
        self
    }

    pub fn unattended(mut self) -> Self {
        self.request.prompts = JobPromptRoute::Unattended;
        self
    }

    pub fn run(self) -> Ran {
        self.run_replying(|_| vec![])
    }

    /// `reply` answers events with commands, on the control thread.
    pub fn run_replying(mut self, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> Ran {
        let places = Arc::new(self.places.take().unwrap());
        self.request.output = Some(ExtractionOutputRequest { destination: wire(&self.out()), places: places.clone() });
        self.run_with(reply, places)
    }

    /// Into the destination that ships, instead of the double.
    pub fn run_for_real(self) -> Ran {
        self.run_for_real_replying(|_| vec![])
    }

    pub fn run_for_real_replying(mut self, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> Ran {
        let staging = JobStagingPlan { directories: vec![wire(&self.out().join(STAGING))] };
        let places = Arc::new(JobDestination::new(&wire(&self.out()), &staging).unwrap());
        self.request.output = Some(ExtractionOutputRequest { destination: wire(&self.out()), places });
        let nobodys = Arc::new(PlacesDouble::new(&self.out()));
        let before = what_is_there(&self.out());
        if !before.is_empty() {
            // A file that is replaced is a stranger's if it is older than what the job has made, and the disk's clock goes in steps.
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let ran = self.run_with(reply, nobodys);
        ran.assert_what_is_in_place_is_true(&before);
        ran
    }

    /// Into `places`, where somebody interferes so that what is there is not what the job knows.
    pub fn run_in(mut self, places: JobDestination, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> Ran {
        self.request.output = Some(ExtractionOutputRequest { destination: wire(&self.out()), places: Arc::new(places) });
        let nobodys = Arc::new(PlacesDouble::new(&self.out()));
        self.run_with(reply, nobodys)
    }

    pub fn test(self, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> Ran {
        let places = Arc::new(PlacesDouble::new(&self.out()));
        self.run_with(reply, places)
    }

    fn run_with(self, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>, places: Arc<PlacesDouble>) -> Ran {
        let Self { scratch, mut request, tuning, places: _ } = self;
        request.max_staged_uncommitted = tuning.max_staged_uncommitted;
        request.limits = ExtractionLimits { unlisted_folders: tuning.unlisted_folders, room: tuning.room };
        let job = JobSupervision { id: JobId(7), archive: request.archive.clone(), prompts: request.prompts, tuning };
        let started = Instant::now();
        let mut link = ReplyingLink { started, events: Vec::new(), commands: VecDeque::new(), reply };
        let ArchiveJobOutcome { outcome, archive } = supervise(job, &mut link, move |stage| extract_archive(request, stage));
        let took = started.elapsed();
        let ran = Ran { outcome, archive, took, events: link.events, places, scratch };
        ran.assert_the_account_is_true();
        ran
    }
}

/// How many there are of one cause, and what is named of it: with where it is, or nothing.
pub type Told = (JobAccountCause, u64, Vec<(String, String)>);

/// How a job ended, and what it said, when.
#[derive(Debug)]
pub struct Ran {
    pub outcome: JobOutcome,
    pub archive: ArchiveJobReport,
    pub took: Duration,
    pub events: Vec<(Instant, JobEvent)>,
    pub places: Arc<PlacesDouble>,
    pub scratch: Scratch,
}

impl Ran {
    pub fn tree(&self) -> BTreeMap<String, String> {
        tree(&self.scratch.0.join("out"))
    }

    #[track_caller]
    pub fn report(&self) -> JobCommitReport {
        match &self.outcome {
            JobOutcome::Completed { committed, .. } => committed.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// Committed and left out, of a job that ran to its end.
    #[track_caller]
    pub fn counts(&self) -> (u64, u64) {
        let report = self.report();
        (report.entries, report.entries_left_out)
    }

    /// Of a job that ran to its end.
    #[track_caller]
    pub fn account(&self) -> &JobAccount {
        match &self.outcome {
            JobOutcome::Completed { account, .. } => account,
            other => panic!("{other:?}"),
        }
    }

    pub fn told(&self) -> Vec<Told> {
        let place = |fate: &JobAccountFate| match fate {
            JobAccountFate::NotThere(_) => String::new(),
            JobAccountFate::NowAt(place) => place.to_string_lossy().replace('\\', "/"),
        };
        let part = |part: &JobAccountPart| {
            let mut named: Vec<_> = part.named.iter().map(|item| (item.item.0.clone(), place(&item.fate))).collect();
            named.sort();
            (part.cause, part.count, named)
        };
        self.account().parts().iter().map(part).collect()
    }

    /// Whatever a test is about: the numbers add up (0033 section 1), and what is told to be
    /// somewhere is there, each once.
    fn assert_the_account_is_true(&self) {
        let makes = || self.events().find_map(|event| if let JobEvent::Planned { makes, .. } = event { *makes } else { None });
        let (committed, account) = match &self.outcome {
            JobOutcome::Completed { committed, account, .. } => (committed, account),
            // The others it never came to, or took back, and that is no matter of an account.
            JobOutcome::Cancelled { committed, .. } | JobOutcome::Failed { committed, .. } => {
                assert!(makes().is_none_or(|makes| committed.entries + committed.entries_left_out <= makes.entries), "more than was asked for: {committed:?}");
                return;
            }
        };
        // Against what was asked for, which was counted before anything was made. The report and the account are one
        // count, so holding them against each other finds no entry that vanishes without a word (0047, on 0033 no. 3).
        if let Some(makes) = makes() {
            assert_eq!(committed.entries + committed.entries_left_out, makes.entries, "of what was asked for; {committed:?}, {account:?}");
        }
        let mut places = std::collections::BTreeSet::new();
        for part in account.parts() {
            assert!(part.named.len() as u64 <= part.count && part.named.len() <= 500, "{part:?}");
            for item in &part.named {
                match (&item.fate, part.cause.class()) {
                    (JobAccountFate::NotThere(because), JobAccountClass::LeftOut) => assert!(because.to.is_none() && !because.what.is_empty(), "{item:?}"),
                    (JobAccountFate::NowAt(place), JobAccountClass::LeftIncomplete | JobAccountClass::CalledOtherwise) => {
                        let there = self.scratch.0.join("out").join(place.to_os_string().unwrap());
                        assert!(there.symlink_metadata().is_ok(), "{item:?} is not there: {:?}", self.tree());
                        // Several folders of the archive can be one here.
                        assert!(there.is_dir() || places.insert(there), "{item:?} is there twice");
                    }
                    _ => panic!("{item:?} of {:?}", part.cause),
                }
            }
        }
    }

    /// However it ended, and whatever a test is about (0070): each name below the destination that has another
    /// file than before has one of the job's.
    fn assert_what_is_in_place_is_true(&self, before: &BTreeMap<PathBuf, (u64, i64, i64)>) {
        let after = what_is_there(&self.scratch.0.join("out"));
        let new = after.iter().filter(|(path, what)| before.get(*path) != Some(what)).count() as u64;
        let (JobOutcome::Completed { committed, .. } | JobOutcome::Cancelled { committed, .. } | JobOutcome::Failed { committed, .. }) = &self.outcome;
        match committed.in_place {
            _ if cfg!(not(unix)) => {}
            in_place @ JobInPlace { may_be_more: true, .. } => assert!(in_place.things <= new, "{in_place:?}, and {new} are new: {:?}", self.tree()),
            in_place => assert_eq!(in_place.things, new, "{:?}", self.tree()),
        }
    }

    pub fn in_place(&self) -> (u64, bool) {
        let (JobOutcome::Completed { committed, .. } | JobOutcome::Cancelled { committed, .. } | JobOutcome::Failed { committed, .. }) = &self.outcome;
        (committed.in_place.things, committed.in_place.may_be_more)
    }

    pub fn plan(&self) -> &JobExecutionPlan {
        self.events().find_map(|event| if let JobEvent::Planned { plan, .. } = event { Some(plan) } else { None }).expect("it was planned")
    }

    /// `None`: it did not say.
    pub fn makes(&self) -> Option<JobMakes> {
        self.events().find_map(|event| if let JobEvent::Planned { makes, .. } = event { Some(*makes) } else { None }).expect("it was planned")
    }

    pub fn events(&self) -> impl Iterator<Item = &JobEvent> {
        self.events.iter().map(|(_, event)| event)
    }

    pub fn states(&self) -> Vec<&JobState> {
        self.events().filter_map(|event| if let JobEvent::StateChanged(state) = event { Some(state) } else { None }).collect()
    }

    pub fn prompts(&self) -> Vec<&JobPrompt> {
        self.events().filter_map(|event| if let JobEvent::PromptRaised(prompt) = event { Some(prompt) } else { None }).collect()
    }

    pub fn diagnostics(&self) -> Vec<&JobDiagnostic> {
        let all = self.events().filter_map(|event| if let JobEvent::Diagnostic(diagnostic) = event { Some(diagnostic) } else { None });
        all.filter(|diagnostic| !matches!(diagnostic, JobDiagnostic::BackendAttempting { .. })).collect()
    }

    /// Of entries that failed: their names and what was said.
    pub fn failures(&self) -> BTreeMap<String, String> {
        let failure = |diagnostic: &JobDiagnostic| match diagnostic {
            JobDiagnostic::EntryFailed { entry, error, diagnosis: _ } => Some((entry.decoded.clone(), error.what.clone())),
            _ => None,
        };
        self.diagnostics().into_iter().filter_map(failure).collect()
    }

    pub fn last_progress(&self) -> &JobProgressSnapshot {
        self.events().filter_map(|event| if let JobEvent::Progress(progress) = event { Some(progress) } else { None }).last().unwrap()
    }

    pub fn made_by(&self, name: &str) -> String {
        self.places.made_by.lock().unwrap()[name].clone()
    }
}

/// Longer than any of these jobs takes on any machine. Not for a measurement.
const LONGEST: Duration = Duration::from_secs(if cfg!(debug_assertions) { 120 } else { 3600 });

struct ReplyingLink<F> {
    started: Instant,
    events: Vec<(Instant, JobEvent)>,
    commands: VecDeque<JobCommand>,
    reply: F,
}

impl<F> fmt::Debug for ReplyingLink<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReplyingLink").field("events", &self.events).finish_non_exhaustive()
    }
}

impl<F: FnMut(&JobEvent) -> Vec<JobCommand>> JobLink for ReplyingLink<F> {
    fn emit(&mut self, event: JobEvent) {
        self.commands.extend((self.reply)(&event));
        self.events.push((Instant::now(), event));
    }

    fn poll(&mut self) -> Option<JobCommand> {
        // A job that waits for something that never comes would have the test do so too.
        // The control thread waits for nobody, so it is the one to say it.
        assert!(self.started.elapsed() < LONGEST, "the job does not end: {:?}", self.events.last());
        self.commands.pop_front()
    }
}

/// For `run_replying`: this answer to every question.
pub fn always(answer: JobPromptAnswer) -> impl FnMut(&JobEvent) -> Vec<JobCommand> {
    move |event| match event {
        JobEvent::PromptRaised(prompt) => vec![answered(prompt.id, answer.clone())],
        _ => vec![],
    }
}

pub fn answered(prompt: JobPromptId, answer: JobPromptAnswer) -> JobCommand {
    JobCommand::Answer { prompt, answer }
}
