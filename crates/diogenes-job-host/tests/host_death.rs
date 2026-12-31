//! What becomes of a job when its app dies, and what the next app does about it (0008 §5
//! G2). Every process here is a real one: the app is `examples/host_process.rs`.

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::io::{BufRead as _, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};

use diogenes_archive_model::EntrySelection;
use diogenes_job_host::sweep;
use diogenes_job_model::{JobId, JobIsolation, JobPromptRoute, JobSweepFinding, JobWirePath};
use diogenes_job_proto::{JobArchiveHold, JobKind, JobSpec, JobStagingPlan};

use processes::{Folder, example, names_in, one_large_entry, until, worker};
use shared::{backend, chain, corpus, list_spec, wire};

const JOURNAL: &str = "00000000000000000123456789abcdef.journal";

/// An app with one job that has staged something.
#[derive(Debug)]
struct App {
    process: Child,
    says: BufReader<ChildStdout>,
    staging: PathBuf,
}

impl App {
    /// The job lists `archive`, and may write as well: what it staged is made here, since
    /// a listing makes nothing.
    fn start(folder: &Folder, worker: &Path, archive: &Path) -> Self {
        let mut spec = list_spec(archive, chain([backend("rust-zip")], vec![]));
        let staging = folder.join(&format!(".diogenes-staging-{:032x}", spec.id.0));
        spec.staging = JobStagingPlan { directories: vec![wire(&staging)] };
        // Patience with a thread that is stuck, in which a test can look.
        spec.tuning.cancel_grace = std::time::Duration::from_secs(2);
        std::fs::create_dir_all(staging.join("folder")).unwrap();
        std::fs::write(staging.join("folder/half a file"), "hal").unwrap();
        std::fs::write(part_of(&staging), "hal").unwrap();
        Self::run("run-paused", folder, worker, &spec, staging)
    }

    fn run(verb: &str, folder: &Folder, worker: &Path, spec: &JobSpec, staging: PathBuf) -> Self {
        let written = folder.join("spec.json");
        std::fs::write(&written, serde_json::to_string(spec).unwrap()).unwrap();

        let mut app = Command::new(example("host_process"));
        app.arg(verb).args([&folder.join("state"), worker, &written]).stdin(Stdio::null()).stdout(Stdio::piped());
        let mut process = app.spawn().unwrap();
        let says = BufReader::new(process.stdout.take().unwrap());
        Self { process, says, staging }
    }

    fn says(&mut self, words: &str) {
        let mut heard = String::new();
        loop {
            let mut line = String::new();
            assert_ne!(self.says.read_line(&mut line).unwrap(), 0, "it never said {words}:\n{heard}");
            if line.contains(words) {
                return;
            }
            heard += &line;
        }
    }

    /// As the system does it, without a chance to do anything.
    fn die(&mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
    }

    fn is_staging_whole(&self) -> bool {
        self.staging.join("folder/half a file").is_file() && part_of(&self.staging).is_file()
    }

    fn is_staging_gone(&self) -> bool {
        !self.staging.exists() && !part_of(&self.staging).exists()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn part_of(staging: &Path) -> PathBuf {
    let mut name = staging.as_os_str().to_owned();
    name.push(".part");
    name.into()
}

fn findings(folder: &Folder) -> Vec<JobSweepFinding> {
    let mut findings = Vec::new();
    sweep(&folder.join("state"), &mut |finding| findings.push(finding));
    findings
}

const THE_JOB: JobId = JobId(0x0123_4567_89ab_cdef);

/// "Host dies ⇒ worker sees EOF on its control pipe, cancels, removes its staging, exits."
#[test]
fn a_worker_whose_app_was_killed_cleans_up_and_ends() {
    let folder = Folder::new();
    // Under a name by which it can be found.
    let worker = folder.link(worker(), "worker of a dead app");
    let mut app = App::start(&folder, &worker, &corpus().join("zip/dup.zip"));
    app.says("Paused");
    assert!(app.is_staging_whole());
    assert_eq!(folder.journals(), [JOURNAL]);

    app.die();
    until("the worker has cleaned up", || app.is_staging_gone() && folder.journals().is_empty());
    #[cfg(target_os = "linux")]
    until("the worker has ended", || !is_running(&worker));
    assert_eq!(findings(&folder), [], "there is nothing for the next app to do");
}

/// An app with an extraction in the middle: it has asked what to do with a name that is
/// taken, and holds the new file in its staging meanwhile.
fn extracting(folder: &Folder, isolation: Option<JobIsolation>) -> (App, PathBuf) {
    let (mut app, destination) = extract(folder, &corpus().join("zip/plain.zip"), isolation);
    app.says("PromptRaised");
    // Nothing else goes on by then, so what follows is not a matter of speed.
    app.says("AwaitingDecision");
    assert_eq!(std::fs::read_to_string(app.staging.join("deflated.txt")).unwrap(), "deflated\n", "the new file is staged");
    assert_eq!(folder.journals(), [JOURNAL]);
    (app, destination)
}

/// The destination has a `deflated.txt` already.
fn extract(folder: &Folder, archive: &Path, isolation: Option<JobIsolation>) -> (App, PathBuf) {
    let destination = folder.join("destination");
    std::fs::create_dir(&destination).unwrap();
    std::fs::write(destination.join("deflated.txt"), "was here before").unwrap();
    let mut spec = list_spec(archive, chain([backend("rust-zip")], vec![]));
    spec.kind = JobKind::Extract {
        archive: wire(archive),
        fingerprint: None,
        held_to: JobArchiveHold::NoDocument,
        selection: EntrySelection::All,
        destination: wire(&destination),
    };
    spec.prompts = JobPromptRoute::Interactive;
    spec.isolation = isolation;
    let staging = destination.join(format!(".diogenes-staging-{:032x}", spec.id.0));
    (App::run("run", folder, worker(), &spec, staging), destination)
}

fn assert_whole_files_and_nothing_else(destination: &Path) {
    assert_eq!(names_in(destination), ["deflated.txt", "folder"]);
    assert_eq!(std::fs::read_to_string(destination.join("deflated.txt")).unwrap(), "was here before");
    assert_eq!(std::fs::read_to_string(destination.join("folder/stored.txt")).unwrap(), "stored\n");
}

/// The same with a job that writes.
#[test]
fn an_extraction_whose_app_was_killed_leaves_whole_files_and_nothing_else() {
    let folder = Folder::new();
    let (mut app, destination) = extracting(&folder, None);
    app.die();
    until("the worker has cleaned up", || app.is_staging_gone() && folder.journals().is_empty());
    assert_whole_files_and_nothing_else(&destination);
}

/// And in the middle of a file.
#[test]
fn half_a_file_goes_with_the_app_that_was_extracting_it() {
    let folder = Folder::new();
    let (mut app, destination) = extract(&folder, &one_large_entry(&folder), None);
    until("some of it is there", || std::fs::metadata(app.staging.join("large")).is_ok_and(|file| file.len() > 0));
    app.die();
    let mut said = String::new();
    app.says.read_to_string(&mut said).unwrap();
    assert!(said.contains("Running") && !said.contains("Finished"), "it was still at work: {said}");
    until("the worker has cleaned up", || app.is_staging_gone() && folder.journals().is_empty());
    assert_eq!(names_in(&destination), ["deflated.txt"]);
}

/// The other host's job dies with its app, so nobody cleans up until the next app starts,
/// and that one finds in the journal what to remove.
#[test]
fn an_extraction_that_was_killed_with_its_app_is_cleaned_up_by_the_next_one() {
    let folder = Folder::new();
    let (mut app, destination) = extracting(&folder, Some(JobIsolation::InProcess));
    app.die();
    assert!(app.staging.join("deflated.txt").is_file(), "nobody is left who could remove it");
    assert_eq!(folder.journals(), [JOURNAL]);
    assert_the_next_app_removes(&folder, vec![wire(&app.staging)]);
    assert_whole_files_and_nothing_else(&destination);
}

/// An archive decides how deep its folders are, and a system how many of them one process may
/// hold open: 1024 on most Linux desktops, 256 on macOS.
#[cfg(unix)]
#[test]
fn a_staged_tree_deeper_than_a_process_may_hold_open_is_swept_too() {
    let folder = Folder::new();
    let (mut app, _) = extracting(&folder, Some(JobIsolation::InProcess));
    let deep: PathBuf = std::iter::repeat_n("d", if cfg!(target_os = "macos") { 300 } else { 1500 }).collect();
    std::fs::create_dir_all(app.staging.join(deep)).unwrap();
    app.die();

    let program = example("host_process");
    let said = std::cell::RefCell::new(String::new());
    until("nobody holds the journal", || {
        let sweep = Command::new("sh").args(["-c", "ulimit -n 128 && exec \"$0\" sweep \"$1\""]).arg(&program).arg(folder.join("state")).output().unwrap();
        *said.borrow_mut() = String::from_utf8(sweep.stdout).unwrap();
        !said.borrow().contains("InUse")
    });
    let said = said.into_inner();
    assert!(said.contains("Cleaned") && !app.staging.exists(), "{said}");
    assert_eq!(folder.journals(), [""; 0]);
}

/// Whoever dies, and whenever: each file that has its name is whole, and when everybody who
/// was left has done his part nothing else is there (0008 §5 G1, G2).
#[test]
fn whoever_is_killed_at_whatever_moment_leaves_whole_files_and_nothing_else() {
    let contents = |number: usize| format!("{number} ").repeat(if number == 7 { 1 << 20 } else { 200 + number });
    let entries: Vec<_> = (0..400).map(|number| processes::zip::Entry::file(format!("folder/{}/{number}.txt", number % 9), contents(number))).collect();
    let bytes = processes::zip::Zip::of(entries).bytes();

    let mut found_at_work = [0, 0];
    for round in 0..24u64 {
        let folder = Folder::new();
        let archive = folder.join("a.zip");
        std::fs::write(&archive, &bytes).unwrap();
        let worker = folder.link(worker(), &format!("worker {} of a job that ends badly {round}", std::process::id()));
        let destination = folder.join("destination");
        // Half of them into a folder that is new, and is committed as a whole.
        let is_merged = round % 2 == 0;
        std::fs::create_dir_all(destination.join(if is_merged { "folder/3" } else { "other" })).unwrap();
        let mut spec = list_spec(&archive, chain([backend("rust-zip")], vec![]));
        spec.kind = JobKind::Extract { archive: wire(&archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(&destination) };
        let staging = destination.join(format!(".diogenes-staging-{:032x}", spec.id.0));
        let mut app = App::run("run", &folder, &worker, &spec, staging);
        app.says("Planned");
        // From the first moment of the work to beyond its end.
        std::thread::sleep(std::time::Duration::from_millis(round / 2 * 3));
        found_at_work[usize::from(is_merged)] += u32::from(app.staging.exists());

        let (kills_app, kills_worker) = [(true, false), (false, true), (true, true)][round as usize % 3];
        if kills_app {
            app.die();
        }
        if kills_worker {
            // It may have ended by itself.
            let _ = kill_every(&worker);
        }
        if !kills_app {
            let mut said = String::new();
            app.says.read_to_string(&mut said).unwrap();
            let exit = app.process.wait().unwrap();
            assert!(exit.success(), "round {round}: {exit:?}, {said}");
            assert!(!app.staging.exists() && folder.journals().is_empty(), "the app has cleaned up before it said the end");
        }
        until("somebody has cleaned up", || {
            findings(&folder);
            !app.staging.exists() && folder.journals().is_empty()
        });

        let mut whole = 0;
        for group in std::fs::read_dir(destination.join("folder")).into_iter().flatten() {
            for file in std::fs::read_dir(group.unwrap().path()).unwrap() {
                let file = file.unwrap().path();
                let number: usize = file.file_stem().unwrap().to_str().unwrap().parse().unwrap();
                assert!(std::fs::read_to_string(&file).unwrap() == contents(number), "round {round}: {} is not whole", file.display());
                whole += 1;
            }
        }
        assert!(is_merged || whole == 0 || whole == 400, "round {round}: {whole} of a folder that is committed as one");
        let others: Vec<_> = names_in(&destination).into_iter().filter(|name| name != "folder" && name != "other").collect();
        assert_eq!(others, [""; 0], "round {round}");
    }
    assert!(found_at_work.iter().all(|rounds| *rounds > 0), "or nothing was interrupted: {found_at_work:?}");
}

/// Once the system has let go of the locks of whoever is dead.
fn assert_the_next_app_removes(folder: &Folder, removed: Vec<JobWirePath>) {
    let finding = std::cell::RefCell::new(Vec::new());
    until("nobody holds the journal", || {
        *finding.borrow_mut() = findings(folder);
        *finding.borrow() != [JobSweepFinding::InUse { job: THE_JOB }]
    });
    assert_eq!(finding.into_inner(), [JobSweepFinding::Cleaned { job: THE_JOB, removed }]);
    assert_eq!(folder.journals(), [""; 0]);
}

#[cfg(target_os = "linux")]
fn is_running(program: &Path) -> bool {
    let processes = std::fs::read_dir("/proc").unwrap();
    processes.filter_map(|process| std::fs::read_link(process.ok()?.path().join("exe")).ok()).any(|running| running == program)
}

/// The startup-sweep hazard: on GNOME, KDE and Windows several apps can run at once, and
/// the second one starts while the first is at work.
#[test]
fn another_app_that_starts_leaves_the_jobs_of_a_running_one_alone() {
    let folder = Folder::new();
    let mut app = App::start(&folder, worker(), &corpus().join("zip/dup.zip"));
    app.says("Paused");

    let other = Command::new(example("host_process")).arg("sweep").arg(folder.join("state")).output().unwrap();
    assert_eq!(String::from_utf8(other.stdout).unwrap().trim(), format!("{:?}", JobSweepFinding::InUse { job: THE_JOB }));
    assert!(app.is_staging_whole());
    assert_eq!(folder.journals(), [JOURNAL]);
}

/// The app is dead and its worker is not, so the staging is still the worker's; and when
/// that is dead, too, it is whoever's who starts next.
#[test]
fn what_nobody_is_left_to_remove_is_swept_and_not_before() {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    folder.link(&unruly, "child");
    let worker = folder.link(&unruly, "does-not-stop");
    let mut app = App::start(&folder, &worker, &folder.join("locked"));
    app.says("faulty");
    app.die();

    assert_eq!(findings(&folder), [JobSweepFinding::InUse { job: THE_JOB }], "its worker has not noticed yet");
    assert!(app.is_staging_whole());

    end_every(&worker);
    assert_the_next_app_removes(&folder, vec![wire(&app.staging), wire(&part_of(&app.staging))]);
    assert!(app.is_staging_gone());
}

/// "Cancelling or the host's death takes its children too": with the worker's own code for it
/// (`crates/diogenes-job/src/children.rs`), and somebody else's worker, since no job of the
/// real one starts a program yet.
#[test]
fn what_a_worker_has_started_ends_with_it_when_its_app_was_killed() {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    folder.link(&unruly, "child");
    let worker = folder.link(&unruly, "hears-that-its-app-is-gone");
    let mut app = App::start(&folder, &worker, &folder.join("locked"));
    app.says("faulty");
    let is_free = || std::fs::File::open(folder.join("locked")).is_ok_and(|file| file.try_lock().is_ok());
    assert!(!is_free());

    app.die();
    until("the program that the worker started has ended", is_free);
}

/// By the program it runs, since its app, which knew its number, is dead.
fn end_every(program: &Path) {
    assert!(kill_every(program), "there was one");
}

/// Whether there was one.
fn kill_every(program: &Path) -> bool {
    // Not its app, which has it among its arguments: so from the start, and for whatever is
    // no letter that much and no more, since it is a pattern.
    #[cfg(unix)]
    let status = {
        let runs = program.to_str().unwrap().chars().map(|character| if character.is_ascii_alphanumeric() { character.to_string() } else { format!(".{{1,{}}}", character.len_utf8()) });
        Command::new("pkill").args(["-KILL", "-f"]).arg(format!("^{}", runs.collect::<String>())).status()
    };
    #[cfg(windows)]
    let status = Command::new("taskkill").args(["/F", "/IM"]).arg(program.file_name().unwrap()).status();
    status.unwrap().success()
}

/// The real worker holds on to the journal while it cleans up: one that is stuck takes a
/// while to give up.
#[cfg(unix)]
#[test]
fn a_worker_that_is_still_cleaning_up_is_not_disturbed() {
    let folder = Folder::new();
    let fifo = folder.join("fifo.zip");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let mut app = App::start(&folder, worker(), &fifo);
    // Told to by the app at once, and stuck in `open` all the same.
    app.says("Paused");

    app.die();
    assert_eq!(findings(&folder), [JobSweepFinding::InUse { job: THE_JOB }]);
    assert!(app.is_staging_whole());
    until("the worker has cleaned up", || app.is_staging_gone() && folder.journals().is_empty());
}
