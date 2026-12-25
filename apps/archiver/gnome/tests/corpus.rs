//! The app opens every zip of the corpus, the hostile and the broken ones too, and goes on
//! living. A name in an archive is data: nothing in it may end the process.
//!
//! Needs a display and a session bus with no other instance on it, so:
//!
//! ```sh
//! tools/headless-run --desktop gnome -- cargo test -p archiver-gnome
//! ```
//!
//! It fails without a display, and does not pass by doing nothing.

#![cfg(target_os = "linux")]

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const APPLICATION: &str = "me.qyriad.Diogenes";
const OBJECT: &str = "/me/qyriad/Diogenes";

/// Together, because one process with a window for each is also what a person would have; and
/// if that dies, one by one, to say which it was.
#[test]
fn every_zip_of_the_corpus_is_opened_and_the_app_survives_it() {
    let corpus = corpus();
    assert!(corpus.len() > 30, "found only {corpus:?}");
    let together = open_and_quit(&corpus);
    if together.is_ok() {
        return;
    }
    let alone = corpus.iter().filter_map(|zip| Some(format!("{}: {}", zip.display(), open_and_quit([zip]).err()?)));
    panic!("opened together: {together:?}\nopened alone:\n{}", alone.collect::<Vec<_>>().join("\n"));
}

fn corpus() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip");
    let files = std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
    let mut zips: Vec<_> = files.map(|file| file.expect("a readable folder").path()).filter(|path| path.extension() == Some(OsStr::new("zip"))).collect();
    zips.sort();
    zips
}

/// `Err`: how it ended, if not by being asked to, or that it did not end.
fn open_and_quit(zips: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<(), String> {
    let mut app = Command::new(env!("CARGO_BIN_EXE_archiver-gnome"))
        .args(zips)
        // What GLib calls a critical is a mistake of ours, and ends the run.
        .env("G_DEBUG", "fatal-criticals")
        .stdin(Stdio::null())
        .spawn()
        .expect("the binary under test was built by Cargo for this test");

    let ended = until_idle(&mut app).or_else(|| {
        let asked = Command::new("gdbus")
            .args(["call", "--session", "--dest", APPLICATION, "--object-path", OBJECT])
            .args(["--method", "org.gtk.Actions.Activate", "quit", "[]", "{}"])
            .output()
            .expect("gdbus, which comes with GLib");
        if !asked.status.success() {
            eprintln!("asked to quit: {}", String::from_utf8_lossy(&asked.stderr));
        }
        wait(&mut app, Duration::from_secs(20))
    });
    match ended {
        Some(status) if status.success() => Ok(()),
        Some(status) => Err(format!("it ended with {status}")),
        None => {
            app.kill().expect("it is our own child");
            app.wait().expect("it is our own child");
            Err("it did not quit within 20 s of being asked".to_owned())
        }
    }
}

/// Waits until it has used no processor for a second and a half: then every listing is over and
/// every row is drawn. `Some` if it ended before that.
fn until_idle(app: &mut Child) -> Option<ExitStatus> {
    let give_up = Instant::now() + Duration::from_secs(90);
    let (mut used, mut since) = (None, Instant::now());
    while Instant::now() < give_up {
        if let Some(status) = app.try_wait().expect("it is our own child") {
            return Some(status);
        }
        let now = processor_time(app.id());
        if now != used {
            (used, since) = (now, Instant::now());
        } else if since.elapsed() > Duration::from_millis(1500) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

/// In clock ticks: `utime` and `stime` of proc_pid_stat(5). The name before them may hold spaces.
fn processor_time(process: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    let mut fields = stat.rsplit_once(')')?.1.split_ascii_whitespace().skip(11);
    Some(fields.next()?.parse::<u64>().ok()? + fields.next()?.parse::<u64>().ok()?)
}

fn wait(app: &mut Child, no_longer_than: Duration) -> Option<ExitStatus> {
    let give_up = Instant::now() + no_longer_than;
    while Instant::now() < give_up {
        if let Some(status) = app.try_wait().expect("it is our own child") {
            return Some(status);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}
