//! For tests with real child processes: the programs, a place for them, and what an
//! observer hears.
//!
//! The worker is another package's program, which Cargo does not build for these tests. So
//! they ask it to, with the settings they were built with: a second or two if it is up to
//! date, on every machine that has run them at all.

#[path = "../../../../tests/corpus/generate/fixtures/zip.rs"]
pub mod zip;

use std::fs::File;
use std::io::{Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use diogenes_job_host::{JobHostConfig, JobWorkerLocation, JobWorkerUnavailablePolicy};
use diogenes_job_model::{JobEnd, JobProgressSnapshot};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, JobEvent, JobObserver};

/// Longer than anything here takes on a slow machine.
pub const LONG: Duration = Duration::from_secs(60);

/// The real `diogenes-job`.
pub fn worker() -> &'static Path {
    static WORKER: OnceLock<PathBuf> = OnceLock::new();
    WORKER.get_or_init(|| built(&["--package", "diogenes-job", "--bin", "diogenes-job"]))
}

/// Of this package.
pub fn example(name: &str) -> PathBuf {
    built(&["--package", "diogenes-job-host", "--example", name])
}

fn built(what: &[&str]) -> PathBuf {
    // One at a time in this process, or all its threads would wait for Cargo's lock and say so.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _alone = ONE_AT_A_TIME.lock();

    // `target/debug/deps/<this test>`: the same directory, so that what is there is used.
    let this_test = std::env::current_exe().unwrap();
    let target = this_test.ancestors().find(|directory| directory.join("CACHEDIR.TAG").is_file());
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
    cargo.current_dir(env!("CARGO_MANIFEST_DIR")).args(["build", "--locked", "--message-format", "json"]).args(what);
    if let Some(target) = target {
        cargo.arg("--target-dir").arg(target);
    }
    if !cfg!(debug_assertions) {
        cargo.arg("--release");
    }
    let output = cargo.output().unwrap();
    assert!(output.status.success(), "{what:?} cannot be built:\n{}", String::from_utf8_lossy(&output.stderr));

    let messages = String::from_utf8(output.stdout).unwrap();
    let executable = messages.lines().rev().find_map(|line| {
        let message: serde_json::Value = serde_json::from_str(line).ok()?;
        Some(PathBuf::from(message.get("executable")?.as_str()?))
    });
    executable.unwrap_or_else(|| panic!("Cargo names no executable for {what:?}:\n{messages}"))
}

/// A folder of a test's own, which goes when the test ends. Its name is one that a careless
/// command line would come apart at.
///
/// It is beside the programs and not in the system's temporary directory, so that they can be
/// linked into it: one that was copied can be busy still when it is started.
#[derive(Debug)]
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new() -> Self {
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let programs = std::env::current_exe().unwrap().parent().unwrap().to_owned();
        // Windows has no name with a double quote.
        let quote = if cfg!(windows) { '\'' } else { '"' };
        let folder = programs.join(format!("a {quote}folder{quote} with späces & more {}-{count}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        Self(folder)
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// `program` under another name, here.
    pub fn link(&self, program: &Path, name: &str) -> PathBuf {
        let link = self.join(&format!("{name}{}", std::env::consts::EXE_SUFFIX));
        std::fs::hard_link(program, &link).unwrap();
        link
    }

    /// A host that starts `worker`, keeps its journals here, and does not make do without.
    pub fn config(&self, worker: &Path) -> JobHostConfig {
        JobHostConfig {
            worker: JobWorkerLocation::At(worker.to_owned()),
            on_worker_unavailable: JobWorkerUnavailablePolicy::Refuse,
            state_directory: Some(self.join("state")),
            hello_within: LONG,
            ..JobHostConfig::default()
        }
    }

    /// The names of what is in the folder of journals.
    pub fn journals(&self) -> Vec<String> {
        names_in(&self.join("state").join("jobs"))
    }
}

pub fn names_in(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).into_iter().flatten();
    let mut names: Vec<String> = entries.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

impl Drop for Folder {
    fn drop(&mut self) {
        // Windows removes no program that has only just ended.
        until("the folder can be removed", || std::fs::remove_dir_all(&self.0).is_ok() || std::thread::panicking());
    }
}

/// A zip in `folder` with one entry of half a gibibyte, `large`: whoever extracts it is surely
/// still at it when something happens to them.
///
/// Its data is a hole in the file, so that nobody has to write it first, and its checksum is
/// wrong, so that a job which does get to the end of it is noticed.
pub fn one_large_entry(folder: &Folder) -> PathBuf {
    const SIZE: u32 = 1 << 29;
    let without_data = zip::Zip::of([zip::Entry { size: SIZE, claimed_packed_size: Some(SIZE), ..zip::Entry::file("large", "") }]).bytes();
    let end_at = without_data.len() - zip::end_record(&zip::End { disk: 0, entries: 1, directory_len: 0, directory_at: 0 }, b"").len();
    let (header, directory) = without_data[..end_at].split_at(30 + "large".len());
    // The directory is as it was, and the record at the end has to say where it is now.
    let directory_at = header.len() as u64 + u64::from(SIZE);
    let end = zip::End { disk: 0, entries: 1, directory_len: directory.len() as u64, directory_at };

    let path = folder.join("large.zip");
    let mut file = File::create(&path).unwrap();
    file.write_all(header).unwrap();
    file.seek(SeekFrom::Start(directory_at)).unwrap();
    file.write_all(&[directory, &zip::end_record(&end, b"")].concat()).unwrap();
    path
}

pub fn until(what: &str, is_so: impl Fn() -> bool) {
    let since = Instant::now();
    while !is_so() {
        assert!(since.elapsed() < LONG, "waited in vain: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[derive(Debug, Clone)]
#[expect(clippy::large_enum_variant, reason = "a test makes a few dozen")]
pub enum Heard {
    Progress(JobProgressSnapshot),
    Event(JobEvent),
    Ended(ArchiveJobEnd),
}

#[derive(Debug)]
pub struct Listener(Mutex<Sender<Heard>>);

impl Listener {
    pub fn new() -> (Arc<Self>, Receiver<Heard>) {
        let (sender, receiver) = channel();
        (Arc::new(Self(Mutex::new(sender))), receiver)
    }

    fn hear(&self, heard: Heard) {
        let _ = self.0.lock().unwrap().send(heard);
    }
}

impl JobObserver for Listener {
    fn progress(&self, snap: &JobProgressSnapshot) {
        self.hear(Heard::Progress(snap.clone()));
    }

    fn event(&self, event: &JobEvent) {
        self.hear(Heard::Event(event.clone()));
    }

    fn ended(&self, end: &JobEnd, archive: Option<&ArchiveJobEnding>) {
        self.hear(Heard::Ended(ArchiveJobEnd { end: end.clone(), archive: archive.cloned() }));
    }
}

/// Everything but progress and the end, once the job has ended.
pub fn events(heard: &Receiver<Heard>) -> Vec<JobEvent> {
    let mut events = Vec::new();
    loop {
        match heard.recv_timeout(LONG).unwrap() {
            Heard::Event(event) => events.push(event),
            Heard::Progress(_) => {}
            Heard::Ended(_) => return events,
        }
    }
}
