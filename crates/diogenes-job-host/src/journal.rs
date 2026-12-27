//! The staging journal: what makes a job's unfinished files findable when nobody who
//! knew of them is left (0008 §5 G2).
//!
//! # Who owns a journal
//!
//! Before a job that writes is started, `<state-dir>/jobs/<job-id>.journal` says what it
//! may leave. The host holds a **shared lock** on that file for as long as it cares for the
//! job, and so does the worker, from before its hello until its process ends. The sweep takes
//! an **exclusive lock**, which the system grants only when both are gone. So a journal
//! that can be locked belongs to nobody alive, whichever of two died first, and whatever
//! has become of their process ids.
//!
//! The locks are the system's (`flock`, `LockFileEx`): they go when their process does,
//! by whatever death. Where a file system has none, no journal there is ever
//! believed to be nobody's, and the sweep says so.
//!
//! # What may be removed
//!
//! A journal is a file in a folder that others can write to, or that a disk has garbled,
//! and what it names is removed with everything in it. So only what has the name that this
//! very job's staging must have is, whatever else is written there.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use diogenes_job_model::{JobId, JobLeftBecause, JobLeftPlace, JobSweepFinding, JobWireOsString, JobWirePath};
use diogenes_job_proto::JobStagingPlan;
use serde::{Deserialize, Serialize};

use crate::JobHostConfig;
use crate::shared::staging::{remove_staged, staged_places, staging_name};

const ENDING: &str = "journal";
/// While it is being written. Nothing has been staged yet then.
const ENDING_WHILE_WRITTEN: &str = "journal-new";

/// How long a journal is kept that names a folder which is not there: the disk may be in
/// a drawer, or the folder deleted, and nothing can tell.
const KEPT_FOR: Duration = Duration::from_secs(60 * 24 * 60 * 60);

/// A journal is read by whichever build runs next, so it is JSON, a field that is not
/// known is passed over, and what the fields mean does not change.
#[derive(Debug, Serialize, Deserialize)]
struct JournalRecord {
    /// In hexadecimal, as in the names.
    job: String,
    /// Which app wrote it, for a person who finds the file.
    #[serde(default)]
    app_process: u32,
    #[serde(default)]
    build_id: String,
    places: Vec<JournalledPlace>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JournalledPlace {
    os: JobWireOsString,
    /// The same, for a person.
    #[serde(default)]
    shown: String,
}

fn journals_in(state_directory: &Path) -> PathBuf {
    state_directory.join("jobs")
}

/// One job's journal, which nobody sweeps while this exists.
#[derive(Debug)]
pub(crate) struct JobJournal {
    path: PathBuf,
    /// Has the lock.
    #[expect(dead_code, reason = "to be held")]
    file: File,
    /// What it cannot be relied on for, in whole sentences for the log.
    is_weaker: Vec<String>,
}

impl JobJournal {
    /// Writes down what `job` may leave, and has it on the disk before it returns.
    pub(crate) fn write(state_directory: &Path, job: JobId, staging: &JobStagingPlan, build_id: &str) -> Result<Self, (PathBuf, io::Error)> {
        Self::write_locking(state_directory, job, staging, build_id, File::lock_shared)
    }

    fn write_locking(state_directory: &Path, job: JobId, staging: &JobStagingPlan, build_id: &str, lock: impl FnOnce(&File) -> io::Result<()>) -> Result<Self, (PathBuf, io::Error)> {
        let folder = journals_in(state_directory);
        let hex = format!("{:032x}", job.0);
        let path = folder.join(format!("{hex}.{ENDING}"));
        let failed = |error| (path.clone(), error);

        let places = staged_places(staging).into_iter().map(|place| from_everywhere(place.os)).map(|os| JournalledPlace { shown: os.to_string_lossy(), os }).collect();
        let record = JournalRecord { job: hex.clone(), app_process: std::process::id(), build_id: build_id.to_owned(), places };
        let text = serde_json::to_vec_pretty(&record).map_err(io::Error::other).map_err(failed)?;

        make_private_folder(&folder).map_err(failed)?;
        // Under another name until it is locked, or a sweep that came between would find
        // it nobody's.
        let unfinished = folder.join(format!("{hex}.{ENDING_WHILE_WRITTEN}"));
        let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&unfinished).map_err(failed)?;
        // Written before it is locked: Windows lets nobody write to what is locked, not even
        // who locked it.
        file.write_all(&text).and_then(|()| file.sync_all()).map_err(failed)?;
        let mut is_weaker = Vec::new();
        // Without locks nobody will sweep it either, so the job may go ahead.
        if let Err(error) = lock(&file) {
            is_weaker.push(format!(
                "“{}”, which says where this job keeps unfinished files, could not be locked: {error}. If the app is ended by force, the next one may leave them where they are; then they can be deleted by hand",
                path.display()
            ));
        }
        std::fs::rename(&unfinished, &path).map_err(failed)?;
        // That it is there, too. Only a Unix can say that of a folder.
        #[cfg(unix)]
        if let Err(error) = File::open(&folder).and_then(|folder| folder.sync_all()) {
            is_weaker.push(format!(
                "that “{}” is there, which says where this job keeps unfinished files, may not be on the disk yet: {error}. If the power fails, nobody will remove them",
                path.display()
            ));
        }
        Ok(Self { path, file, is_weaker })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn is_weaker(&self) -> &[String] {
        &self.is_weaker
    }

    /// Nothing is left that it names.
    pub(crate) fn forget(self) -> io::Result<()> {
        std::fs::remove_file(&self.path)
    }
}

/// The same place whatever the current folder is of whoever reads it: the next launch is
/// started from somewhere else.
fn from_everywhere(place: JobWireOsString) -> JobWireOsString {
    let absolute = place.to_os_string().and_then(|path| std::path::absolute(path).ok());
    absolute.map_or(place, |path| JobWireOsString::from_os_str(path.as_os_str()))
}

/// Whoever reads these learns what somebody extracted, and where.
fn make_private_folder(folder: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}

/// Removes what jobs of earlier runs left behind, on a thread of its own, and has each
/// finding told there as soon as it is known (0008 §5 G2). To be called once when an app
/// starts. If the system gives no thread, that is told on the calling one, and nothing is swept this time.
///
/// Any number of instances may do this at any time, also while jobs run in all of them:
/// see [`JobSweepFinding::InUse`].
///
/// One journal is done after another. If one names a device that does not answer, those
/// after it wait for the next launch.
pub fn sweep_in_background(config: &JobHostConfig, told: impl FnMut(JobSweepFinding) + Send + 'static) {
    let Some(state_directory) = config.state_directory.clone() else { return };
    sweep_on(|sweeping| std::thread::Builder::new().name("job-sweep".to_owned()).spawn(sweeping).map(drop), state_directory, told);
}

fn sweep_on(thread: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>, state_directory: PathBuf, told: impl FnMut(JobSweepFinding) + Send + 'static) {
    let folder = journals_in(&state_directory);
    // Nobody else has it for as long as there is a thread that sweeps.
    let told = Arc::new(Mutex::new(told));
    let tells = told.clone();
    let started = thread(Box::new(move || {
        let mut told = tells.lock().unwrap_or_else(PoisonError::into_inner);
        sweep(&state_directory, &mut *told);
    }));
    if let Err(error) = started {
        let mut told = told.lock().unwrap_or_else(PoisonError::into_inner);
        told(JobSweepFinding::NotUnderstood { journal: wire(&folder), error: format!("the system gave no thread to look through it: {error}") });
    }
}

/// The same on the calling thread, until it is done. For a command that is asked to.
pub fn sweep(state_directory: &Path, told: &mut dyn FnMut(JobSweepFinding)) {
    let folder = journals_in(state_directory);
    let listing = match std::fs::read_dir(&folder) {
        Ok(listing) => listing,
        // Nothing has ever been written.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(error) => return told(JobSweepFinding::NotUnderstood { journal: wire(&folder), error: error.to_string() }),
    };
    for entry in listing {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(error) => return told(JobSweepFinding::NotUnderstood { journal: wire(&folder), error: error.to_string() }),
        };
        match path.extension().and_then(|ending| ending.to_str()) {
            Some(ENDING) => {
                if let Some(finding) = sweep_one(&path).unwrap_or_else(|error| Some(JobSweepFinding::NotUnderstood { journal: wire(&path), error })) {
                    told(finding);
                }
            }
            Some(ENDING_WHILE_WRITTEN) => {
                if let Err(error) = drop_unfinished(&path) {
                    told(JobSweepFinding::NotUnderstood { journal: wire(&path), error: format!("it was never finished, and could not be deleted: {error}") });
                }
            }
            _ => {}
        }
    }
}

/// `Ok(None)`: its owner has just finished with it.
fn sweep_one(path: &Path) -> Result<Option<JobSweepFinding>, String> {
    let hex = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    let job = u128::from_str_radix(hex, 16).ok().map(JobId).filter(|job| format!("{:032x}", job.0) == hex);
    let job = job.ok_or("its name is not that of a job")?;

    // For writing, because an exclusive lock on a network file system asks for that.
    let mut file = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(Some(JobSweepFinding::InUse { job })),
        Err(TryLockError::Error(error)) => return Err(format!("whether anybody still uses it cannot be found out here: {error}")),
    }

    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|error| error.to_string())?;
    let record: JournalRecord = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let name = staging_name(job);
    let names = [name.clone(), format!("{name}.part")];
    let mut places = Vec::new();
    for JournalledPlace { os, shown } in record.places {
        let path = os.to_os_string().map(PathBuf::from);
        let is_this_job_s = path.as_deref().and_then(Path::file_name).is_some_and(|name| names.iter().any(|staging| name == staging.as_str()));
        if !is_this_job_s {
            return Err(format!("it names “{shown}”, which is not what the staging of this job is called"));
        }
        places.push(JobWirePath { os, access_grant: None });
    }

    let missing: Vec<_> = places.iter().filter(|place| !its_folder_is_there(place)).cloned().collect();
    let removal = remove_staged(places);
    let mut left: Vec<_> = removal.left.into_iter().map(|left| JobLeftPlace { place: left.place, because: JobLeftBecause::NotRemoved(left.error.to_string()) }).collect();
    if left.is_empty() && !missing.is_empty() {
        let age = file.metadata().and_then(|metadata| metadata.modified()).ok().and_then(|written| written.elapsed().ok());
        if age.is_some_and(|age| age >= KEPT_FOR) {
            std::fs::remove_file(path).map_err(|error| error.to_string())?;
            return Ok(Some(JobSweepFinding::GivenUp { job, places: missing }));
        }
    }
    // Also if something else could not be removed: whoever hears of the one is to hear of the other.
    for place in missing {
        if !left.iter().any(|left| left.place == place) {
            left.push(JobLeftPlace { place, because: JobLeftBecause::FolderNotThere });
        }
    }
    if !left.is_empty() {
        return Ok(Some(JobSweepFinding::CouldNotRemove { job, left }));
    }
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.to_string()),
        _ => Ok(Some(JobSweepFinding::Cleaned { job, removed: removal.removed })),
    }
}

/// If not, that nothing is found in it does not say that nothing is left.
fn its_folder_is_there(place: &JobWirePath) -> bool {
    let path = place.os.to_os_string().map(PathBuf::from);
    path.as_deref().and_then(Path::parent).is_some_and(|folder| folder.as_os_str().is_empty() || folder.exists())
}

/// One that was never finished, so that no job was started. After a while: its writer may
/// be about to lock it.
fn drop_unfinished(path: &Path) -> io::Result<()> {
    let age = path.metadata().and_then(|metadata| metadata.modified()).ok().and_then(|written| written.elapsed().ok());
    if age.is_some_and(|age| age >= Duration::from_secs(60 * 60)) {
        // Another instance may have been here first.
        return std::fs::remove_file(path).or_else(|error| if error.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(error) });
    }
    Ok(())
}

fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JOB: JobId = JobId(0xabc);

    /// A state directory and a place to extract to.
    #[derive(Debug)]
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("diogenes-journal-{}-{name}", std::process::id()));
            std::fs::create_dir_all(folder.join("destination")).unwrap();
            Self(folder)
        }

        /// As a job leaves it whose processes have died.
        fn abandoned(&self) -> PathBuf {
            let staging = self.0.join("destination").join(staging_name(JOB));
            std::fs::create_dir(&staging).unwrap();
            std::fs::write(staging.join("half a file"), "hal").unwrap();
            let plan = JobStagingPlan { directories: vec![wire(&staging)] };
            drop(JobJournal::write(&self.0, JOB, &plan, "a build").unwrap());
            staging
        }

        fn journal(&self) -> PathBuf {
            self.0.join("jobs").join(format!("{:032x}.journal", JOB.0))
        }

        fn sweep(&self) -> Vec<JobSweepFinding> {
            let mut findings = Vec::new();
            sweep(&self.0, &mut |finding| findings.push(finding));
            findings
        }

        fn age(&self, path: &Path, age: Duration) {
            let file = File::options().write(true).open(path).unwrap();
            file.set_modified(std::time::SystemTime::now() - age).unwrap();
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_journal_is_nobody_s_only_when_all_who_held_it_have_let_go() {
        let folder = Folder::new("held");
        assert_eq!(folder.sweep(), [], "there is no folder of journals yet");
        let staging = folder.abandoned();
        // As the worker takes it.
        let worker = File::open(folder.journal()).unwrap();
        worker.lock_shared().unwrap();
        assert_eq!(folder.sweep(), [JobSweepFinding::InUse { job: JOB }]);
        assert!(staging.exists());

        drop(worker);
        assert_eq!(folder.sweep(), [JobSweepFinding::Cleaned { job: JOB, removed: vec![wire(&staging)] }]);
        assert!(!staging.exists() && !folder.journal().exists());
        assert_eq!(folder.sweep(), []);
    }

    /// A job in the app has no worker that could hold it as well, and one in a worker has none
    /// yet while that is being started.
    #[test]
    fn the_app_alone_is_enough_to_keep_a_journal() {
        let folder = Folder::new("alone");
        let staging = folder.0.join("destination").join(staging_name(JOB));
        let journal = JobJournal::write(&folder.0, JOB, &JobStagingPlan { directories: vec![wire(&staging)] }, "a build").unwrap();
        assert_eq!(folder.sweep(), [JobSweepFinding::InUse { job: JOB }]);
        journal.forget().unwrap();
        assert_eq!(folder.sweep(), []);
    }

    /// A command line may be given a folder without saying where that is.
    #[test]
    fn a_journal_says_in_full_where_a_job_stages() {
        let folder = Folder::new("relative");
        let staging = Path::new("out").join(staging_name(JOB));
        let journal = JobJournal::write(&folder.0, JOB, &JobStagingPlan { directories: vec![wire(&staging)] }, "a build").unwrap();
        let record: JournalRecord = serde_json::from_slice(&std::fs::read(journal.path()).unwrap()).unwrap();
        assert_eq!(record.places[0].os, wire(&std::path::absolute(&staging).unwrap()).os);
        assert!(record.places.iter().all(|place| Path::new(&place.shown).is_absolute()));
    }

    /// Whoever can write to the folder of journals must not be able to have anything removed.
    #[test]
    fn a_journal_that_names_anything_but_its_own_staging_removes_nothing() {
        let folder = Folder::new("forged");
        let staging = folder.abandoned();
        let other = folder.0.join("destination").join(staging_name(JobId(0xdef)));
        std::fs::create_dir(&other).unwrap();
        for forged in [folder.0.join("destination"), other.clone(), staging.join("..")] {
            let places = [&staging, &forged].map(|place| JournalledPlace { os: wire(place).os, shown: place.display().to_string() });
            let record = JournalRecord { job: String::new(), app_process: 0, build_id: String::new(), places: places.into() };
            std::fs::write(folder.journal(), serde_json::to_vec(&record).unwrap()).unwrap();
            let findings = folder.sweep();
            assert!(matches!(&findings[..], [JobSweepFinding::NotUnderstood { error, .. }] if error.contains("not what the staging of this job is called")), "{findings:?}");
            assert!(staging.exists() && other.exists() && folder.journal().exists());
        }
        std::fs::write(folder.journal(), "{").unwrap();
        assert!(matches!(folder.sweep()[..], [JobSweepFinding::NotUnderstood { .. }]));
    }

    /// The next launch may be of a later build.
    #[test]
    fn a_journal_of_another_build_is_understood() {
        let folder = Folder::new("later");
        let staging = folder.abandoned();
        let mut record: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.journal()).unwrap()).unwrap();
        record["what a later build adds"] = 1.into();
        record.as_object_mut().unwrap().remove("app_process");
        std::fs::write(folder.journal(), record.to_string()).unwrap();
        assert!(matches!(&folder.sweep()[..], [JobSweepFinding::Cleaned { removed, .. }] if *removed == [wire(&staging)]));
    }

    #[test]
    fn a_disk_that_is_away_is_waited_for_and_not_for_ever() {
        let folder = Folder::new("away");
        folder.abandoned();
        std::fs::rename(folder.0.join("destination"), folder.0.join("in a drawer")).unwrap();
        for days in [0, 59] {
            folder.age(&folder.journal(), Duration::from_secs(days * 24 * 60 * 60));
            assert!(matches!(&folder.sweep()[..], [JobSweepFinding::CouldNotRemove { left, .. }] if left.len() == 2 && left.iter().all(|left| left.because == JobLeftBecause::FolderNotThere)), "after {days} days");
        }
        folder.age(&folder.journal(), KEPT_FOR);
        assert!(matches!(&folder.sweep()[..], [JobSweepFinding::GivenUp { places, .. }] if places.len() == 2));
        assert!(!folder.journal().exists());
    }

    /// One disk is away, and on another something stays. Who is told of the second is told of the first.
    #[cfg(unix)]
    #[test]
    fn a_disk_that_is_away_is_told_beside_what_could_not_be_removed() {
        use std::os::unix::fs::PermissionsExt as _;
        let folder = Folder::new("both");
        let staging = folder.abandoned();
        let away = folder.0.join("in a drawer").join(staging_name(JOB));
        drop(JobJournal::write(&folder.0, JOB, &JobStagingPlan { directories: vec![wire(&staging), wire(&away)] }, "a build").unwrap());
        let mode = |mode| std::fs::set_permissions(staging.parent().unwrap(), std::fs::Permissions::from_mode(mode)).unwrap();
        mode(0o500);
        // Whoever may do everything can remove it all the same, and then this shows nothing.
        let may_do_everything = std::fs::write(staging.parent().unwrap().join("probe"), "").is_ok();
        let findings = folder.sweep();
        mode(0o700);
        if may_do_everything {
            return;
        }
        let [JobSweepFinding::CouldNotRemove { left, .. }] = &findings[..] else { panic!("{findings:?}") };
        let why = |place: &Path| left.iter().find(|left| left.place == wire(place)).map(|left| &left.because);
        assert!(matches!(why(&staging), Some(JobLeftBecause::NotRemoved(_))) && why(&away) == Some(&JobLeftBecause::FolderNotThere), "{left:?}");
    }

    #[test]
    fn a_journal_that_is_being_written_is_left_to_its_writer() {
        let folder = Folder::new("written");
        let unfinished = folder.0.join("jobs").join(format!("{:032x}.{ENDING_WHILE_WRITTEN}", JOB.0));
        std::fs::create_dir(folder.0.join("jobs")).unwrap();
        std::fs::write(&unfinished, "").unwrap();
        assert_eq!(folder.sweep(), []);
        assert!(unfinished.exists());
        folder.age(&unfinished, Duration::from_secs(60 * 60));
        assert_eq!(folder.sweep(), []);
        assert!(!unfinished.exists());
    }

    /// The job goes on, and the log has what cannot be relied on.
    #[test]
    fn a_journal_that_cannot_be_locked_says_so() {
        let folder = Folder::new("unlocked");
        let plan = JobStagingPlan { directories: vec![wire(&folder.0.join("destination").join(staging_name(JOB)))] };
        let journal = JobJournal::write_locking(&folder.0, JOB, &plan, "a build", |_| Err(io::Error::other("no locks here"))).unwrap();
        let [weaker] = journal.is_weaker() else { panic!("{journal:?}") };
        assert!(weaker.contains(&folder.journal().display().to_string()) && weaker.contains("no locks here"), "{weaker}");
        assert!(JobJournal::write(&folder.0, JOB, &plan, "a build").unwrap().is_weaker().is_empty());
    }

    #[test]
    fn a_sweep_without_a_thread_says_so_and_touches_nothing() {
        let folder = Folder::new("threadless");
        let staging = folder.abandoned();
        let (tell, told) = std::sync::mpsc::channel();
        sweep_on(|_| Err(io::Error::other("no more threads")), folder.0.clone(), move |finding| tell.send(finding).unwrap());
        assert!(matches!(told.try_recv(), Ok(JobSweepFinding::NotUnderstood { journal, error }) if journal == wire(&folder.0.join("jobs")) && error.contains("no more threads")));
        assert!(staging.exists());
    }

    /// A folder has the name of one, and that is not removed as a file.
    #[cfg(unix)]
    #[test]
    fn an_unfinished_journal_that_stays_is_told_of() {
        let folder = Folder::new("stays");
        let unfinished = folder.0.join("jobs").join(format!("{:032x}.{ENDING_WHILE_WRITTEN}", JOB.0));
        std::fs::create_dir_all(&unfinished).unwrap();
        File::open(&unfinished).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(60 * 60)).unwrap();
        assert!(matches!(&folder.sweep()[..], [JobSweepFinding::NotUnderstood { journal, .. }] if *journal == wire(&unfinished)), "{:?}", folder.sweep());
    }

    /// As an app does it when it starts.
    #[test]
    fn the_sweep_in_the_background_does_what_the_other_does() {
        let folder = Folder::new("background");
        let staging = folder.abandoned();
        let (tell, told) = std::sync::mpsc::channel();
        let config = JobHostConfig { state_directory: Some(folder.0.clone()), ..JobHostConfig::default() };
        sweep_in_background(&config, move |finding| tell.send(finding).unwrap());
        assert_eq!(told.recv_timeout(Duration::from_secs(60)), Ok(JobSweepFinding::Cleaned { job: JOB, removed: vec![wire(&staging)] }));
        assert!(!staging.exists());
    }

    #[test]
    fn every_finding_is_a_sentence_that_names_what_it_is_about() {
        let place = wire(Path::new("/mnt/nas/.diogenes-staging-abc"));
        let findings = [
            JobSweepFinding::Cleaned { job: JOB, removed: vec![place.clone()] },
            JobSweepFinding::CouldNotRemove { job: JOB, left: vec![JobLeftPlace { place: place.clone(), because: JobLeftBecause::NotRemoved("no such device".to_owned()) }] },
            JobSweepFinding::GivenUp { job: JOB, places: vec![place] },
        ];
        for finding in findings {
            let said = finding.to_string();
            assert!(said.contains("/mnt/nas/.diogenes-staging-abc") && said.contains("abc") && said.ends_with('.'), "{said}");
        }
    }
}
