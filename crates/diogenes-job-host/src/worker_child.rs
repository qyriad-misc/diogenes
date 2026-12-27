//! The worker as a process: starting it, hearing it, and making sure that it is gone.

use std::collections::VecDeque;
use std::ffi::OsStr;
use std::io::{self, BufRead as _, BufReader, Read, Write as _};
use std::path::Path;
use std::process::{Child, ChildStderr, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use diogenes_job_model::JobWorkerExit;
use diogenes_job_proto::{JobEvent, JobHello};
use serde::Serialize;

use crate::shared::frame::{LONGEST_HELLO, LONGEST_MESSAGE, encoded, read_message};

/// How often a process is looked at that is about to end. Nothing portable waits for one
/// for a limited time.
const LOOK_EVERY: Duration = Duration::from_millis(2);

/// Events on their way from the worker. As many as the engine has on their way itself.
const EVENTS_IN_FLIGHT: usize = 2;

/// 0008 §2.
const LINES_KEPT_OF_STDERR: usize = 64;
/// Of a line that has no end, a piece this long counts as one.
const LONGEST_LINE: u64 = 1024;

/// What came out of a worker, in order.
#[derive(Debug)]
pub(crate) enum WorkerSaid {
    Hello(JobHello),
    Event(Box<JobEvent>),
    /// Always last. With what was wrong, if the stream did not just end.
    NothingMore(Option<String>),
}

/// A `diogenes-job` process, and the threads that serve its three pipes. None of them is
/// waited for: each ends when its pipe does.
///
/// Dropping this ends the process, whatever it is doing.
#[derive(Debug)]
pub(crate) struct RunningWorker {
    /// `None` once it has been waited for, or left to a thread that does.
    child: Option<Child>,
    pub(crate) said: Receiver<WorkerSaid>,
    /// Its end is the worker's sign that the host is gone, so it is kept as long as the
    /// worker.
    to_worker: Sender<Vec<u8>>,
    stderr: Arc<Mutex<VecDeque<String>>>,
    stderr_has_ended: Receiver<()>,
}

impl RunningWorker {
    pub(crate) fn spawn(program: &Path, journal: Option<&Path>) -> io::Result<Self> {
        let mut command = Command::new(program);
        if let Some(journal) = journal {
            command.args([OsStr::new("--journal"), journal.as_os_str()]);
        }
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        // It leads a group of its own, so that whatever it starts can be ended with it (0016
        // "Consequences"). It also keeps a Ctrl+C in the app's terminal from reaching the
        // worker, which hears of the app's end by its pipe and cleans up.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        // Or each job of an app without a console would open one (0008 "Consequences"). What
        // the worker starts is held together by a job object of its own.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);

        let mut child = {
            // Where a pipe cannot be made private to this process in the same call (macOS), a
            // worker started at that moment by another thread would inherit it, and this one
            // would not hear of the host's end while the other lives.
            static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
            let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
            command.spawn()?
        };
        let stdin = child.stdin.take().expect("it was asked for");
        let stdout = child.stdout.take().expect("it was asked for");
        let stderr = child.stderr.take().expect("it was asked for");

        let (to_worker, messages) = channel();
        let (saying, said) = sync_channel(EVENTS_IN_FLIGHT);
        let (stderr_ends, stderr_has_ended) = sync_channel(0);
        let kept = Arc::new(Mutex::new(VecDeque::new()));
        // From here on a failure ends the process again, by `drop`.
        let worker = Self { child: Some(child), said, to_worker, stderr: kept.clone(), stderr_has_ended };

        let id = worker.child.as_ref().map_or(0, Child::id);
        let thread = |what: &str| std::thread::Builder::new().name(format!("job-worker-{id}/{what}"));
        thread("write")
            .spawn(move || write_messages(stdin, &messages))
            .and_then(|_| thread("read").spawn(move || read_events(BufReader::with_capacity(PIPE, stdout), &saying)))
            .and_then(|_| thread("stderr").spawn(move || keep_the_last_lines(stderr, &kept, stderr_ends)))?;
        Ok(worker)
    }

    /// Puts `message` in line for the worker, which may be slow to read it or gone.
    pub(crate) fn send(&self, message: &impl Serialize) {
        let bytes = encoded(message).expect("what crosses the boundary is data");
        // Nobody writes any more if a write failed, and the worker's end says so soon.
        let _ = self.to_worker.send(bytes);
    }

    /// Ends it, and all that it has started. It may take a moment, or, for a process that is
    /// stuck in the kernel, much longer.
    pub(crate) fn kill(&mut self) {
        let Some(child) = &mut self.child else { return };
        #[cfg(unix)]
        end_group(child);
        #[cfg(windows)]
        // Its job object closes with it and ends what it started.
        let _ = child.kill();
    }

    /// Whether it ends within that time.
    pub(crate) fn ends_within(&mut self, patience: Duration) -> bool {
        let Some(child) = &mut self.child else { return true };
        let since = Instant::now();
        loop {
            if has_ended(child) {
                return true;
            }
            if since.elapsed() >= patience {
                return false;
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// Ends what it left running, and says how it went. Waits for it if it has not ended.
    pub(crate) fn bury(&mut self) -> Option<JobWorkerExit> {
        let mut child = self.child.take()?;
        // Before it is waited for: until then nobody else can have its number, nor its
        // group's.
        #[cfg(unix)]
        end_group(&child);
        child.wait().ok().map(exit_of)
    }

    /// The last lines of its standard error, once it has ended.
    pub(crate) fn last_words(&self) -> String {
        // Something it started and let go may still have the pipe.
        let _ = self.stderr_has_ended.recv_timeout(Duration::from_millis(500));
        Vec::from(self.stderr.lock().unwrap_or_else(PoisonError::into_inner).clone()).join("\n")
    }
}

impl Drop for RunningWorker {
    fn drop(&mut self) {
        if self.child.is_none() {
            return;
        }
        self.kill();
        if self.ends_within(Duration::from_secs(1)) {
            self.bury();
        } else if let Some(mut child) = self.child.take() {
            // Or its entry in the process table would stay as long as the app.
            let _ = std::thread::Builder::new().name("job-worker-stuck".to_owned()).spawn(move || child.wait());
        }
    }
}

/// Without waiting for it, as `Child::try_wait` does: the number has to stay its own until
/// its group has been ended.
#[cfg(unix)]
fn has_ended(child: &mut Child) -> bool {
    use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
    let status = waitid(WaitId::Pid(Pid::from_child(child)), WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT);
    // An error: somebody else waits for all children of this process, and it is gone.
    !matches!(status, Ok(None))
}

#[cfg(windows)]
fn has_ended(child: &mut Child) -> bool {
    !matches!(child.try_wait(), Ok(None))
}

#[cfg(unix)]
fn end_group(child: &Child) {
    // An error: there is nobody left in it.
    let _ = rustix::process::kill_process_group(rustix::process::Pid::from_child(child), rustix::process::Signal::KILL);
}

fn exit_of(status: ExitStatus) -> JobWorkerExit {
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
        return JobWorkerExit::Signal(signal);
    }
    JobWorkerExit::Code(status.code().unwrap_or(-1))
}

/// What a pipe holds on Linux: a batch of entries is several.
const PIPE: usize = 64 * 1024;

fn write_messages(mut stdin: impl io::Write, messages: &Receiver<Vec<u8>>) {
    for message in messages {
        if stdin.write_all(&message).and_then(|()| stdin.flush()).is_err() {
            return;
        }
    }
}

fn read_events(mut stdout: impl Read, saying: &SyncSender<WorkerSaid>) {
    let hello = match read_message(&mut stdout, LONGEST_HELLO) {
        Ok(Some(hello)) => WorkerSaid::Hello(hello),
        Ok(None) => WorkerSaid::NothingMore(None),
        Err(trouble) => WorkerSaid::NothingMore(Some(trouble.to_string())),
    };
    let is_worker = matches!(hello, WorkerSaid::Hello(_));
    if saying.send(hello).is_err() || !is_worker {
        return;
    }
    loop {
        let (said, is_last) = match read_message(&mut stdout, LONGEST_MESSAGE) {
            Ok(Some(event)) => (WorkerSaid::Event(event), false),
            Ok(None) => (WorkerSaid::NothingMore(None), true),
            Err(trouble) => (WorkerSaid::NothingMore(Some(trouble.to_string())), true),
        };
        if saying.send(said).is_err() || is_last {
            return;
        }
    }
}

/// Keeps the last lines, for the case that it dies, and passes everything on: what a backend
/// says there in a job that ends well would otherwise be lost, and in this process it is not.
fn keep_the_last_lines(stderr: ChildStderr, kept: &Mutex<VecDeque<String>>, _ends: SyncSender<()>) {
    let mut stderr = BufReader::new(stderr);
    let mut line = Vec::new();
    while matches!((&mut stderr).take(LONGEST_LINE).read_until(b'\n', &mut line), Ok(1..)) {
        // An app may have no standard error.
        let _ = io::stderr().write_all(&line);
        let text = String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).to_owned();
        line.clear();
        let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.len() == LINES_KEPT_OF_STDERR {
            kept.pop_front();
        }
        kept.push_back(text);
    }
}

/// For the first message, whose sender may be no worker at all.
pub(crate) fn wait_for_word(worker: &RunningWorker, patience: Duration, is_unwanted: impl Fn() -> bool) -> Option<WorkerSaid> {
    let since = Instant::now();
    while since.elapsed() < patience && !is_unwanted() {
        match worker.said.recv_timeout(Duration::from_millis(20)) {
            Ok(said) => return Some(said),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Some(WorkerSaid::NothingMore(None)),
        }
    }
    None
}
