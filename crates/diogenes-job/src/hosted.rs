//! A job for a host at the other end of two pipes (0008 §2).

use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, TryRecvError, channel, sync_channel};
use std::time::Duration;

use diogenes_job_engine::{JobLink, run_job};
use diogenes_job_model::{JobCommand, JobIsolation};
use diogenes_job_proto::{ArchiveJobReport, JobEvent, JobHello, JobOnSupervisorLoss, JobSpec, JobStagingPlan};

use crate::children::Children;
use crate::complain;
use crate::shared::BUILD_ID;
use crate::shared::frame::{LONGEST_HELLO, LONGEST_MESSAGE, encoded, read_message};
use crate::shared::staging::{is_told_to_be_kept, remove_staged, staged_places};
use crate::standard_streams::{HostPipes, take_from_the_host};

/// Whoever is at the other end is not the app this worker came with.
const EXIT_NOT_OUR_HOST: u8 = 3;

/// How long a worker without a host tries to clean up. A device that has not answered by then
/// is left to the next launch of the app, which finds the journal.
const CLEANS_FOR: Duration = Duration::from_secs(60);

/// Serves one job, and ends.
pub(crate) fn serve_a_host(journal: Option<PathBuf>) -> ExitCode {
    // From the first moment to the last: a sweep of the app's next launch must not take what a
    // worker is still cleaning up for nobody's (0008 §5 G2).
    let journal = journal.map(HeldJournal::hold);

    let children = Children::end_together().unwrap_or_else(|error| {
        // The job can be done all the same.
        complain(&format!("diogenes-job: a program that this job starts may outlive it: {error}"));
        Children::on_their_own()
    });
    let HostPipes { commands, mut events } = match take_from_the_host() {
        Ok(pipes) => pipes,
        Err(error) => {
            complain(&format!("diogenes-job: the pipes to the app cannot be used: {error}"));
            return ExitCode::FAILURE;
        }
    };

    // Said before it is known who asks: the host is to learn whose worker this is.
    let hello = encoded(&JobHello { build_id: BUILD_ID.to_owned() }).expect("it is a string");
    if events.write_all(&hello).is_err() {
        return ExitCode::SUCCESS;
    }
    let mut commands = BufReader::new(commands);
    match read_message::<JobHello>(&mut commands, LONGEST_HELLO) {
        Ok(Some(theirs)) if theirs.build_id == BUILD_ID => {}
        Ok(Some(theirs)) => {
            complain(&format!("diogenes-job: this is build {BUILD_ID}, and the app that started it is build {}. Quit the app and open it again.", theirs.build_id));
            return ExitCode::from(EXIT_NOT_OUR_HOST);
        }
        Ok(None) => return ExitCode::SUCCESS,
        Err(trouble) => {
            complain(&format!("diogenes-job: whoever started this program is not Diogenes: {trouble}. See diogenes-job --help."));
            return ExitCode::from(EXIT_NOT_OUR_HOST);
        }
    }

    // And what the job has been told while it waited to be started.
    let (spec, told_already) = match read_message::<(JobSpec, VecDeque<JobCommand>)>(&mut commands, LONGEST_MESSAGE) {
        Ok(Some(job)) => job,
        // It thought better of it, or refused us.
        Ok(None) => return ExitCode::SUCCESS,
        Err(trouble) => {
            complain(&format!("diogenes-job: the job was not understood: {trouble}"));
            return ExitCode::from(EXIT_NOT_OUR_HOST);
        }
    };
    let staging = spec.staging.clone();
    // The other value is declared and not written; the host has said so.
    let (JobOnSupervisorLoss::AbortAndClean | JobOnSupervisorLoss::FinishHeadless) = spec.on_supervisor_loss;

    let mut link = HostLink { events, told_already, commands: listen(commands), host: Host::Listens };
    // A panic goes through, and ends the process with 101 and its message on standard error,
    // where the host finds it.
    let outcome = run_job(JobSpec { isolation: Some(JobIsolation::WorkerProcess), ..spec }, &mut link);

    if link.has_lost_its_host() {
        clean_up_for_the_host(&staging, &outcome.archive, journal);
        children.end_with_this_process();
    }
    // Without waiting for a thread that was given up on (0008 §3, rung 3).
    std::process::exit(0)
}

/// What the host sends after the specification, on a thread that ends with the host or with
/// this process. The channel closes when the host is gone.
fn listen(mut commands: BufReader<File>) -> Receiver<JobCommand> {
    let (heard, listening) = channel();
    let listener = move || {
        loop {
            match read_message(&mut commands, LONGEST_MESSAGE) {
                Ok(Some(command)) => {
                    if heard.send(command).is_err() {
                        return;
                    }
                }
                Ok(None) => return,
                // As good as gone: nothing it says can be understood any more.
                Err(trouble) => return complain(&format!("diogenes-job: the app cannot be understood any more: {trouble}")),
            }
        }
    };
    if let Err(error) = std::thread::Builder::new().name("job-commands".to_owned()).spawn(listener) {
        // The channel is closed, so the job is stopped at once: one that cannot be
        // cancelled must not run.
        complain(&format!("diogenes-job: there can be no thread to listen to the app: {error}"));
    }
    listening
}

/// The engine's link to a host in another process.
#[derive(Debug)]
struct HostLink {
    events: File,
    told_already: VecDeque<JobCommand>,
    commands: Receiver<JobCommand>,
    host: Host,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Host {
    Listens,
    /// Its end of a pipe has closed.
    IsGone,
    /// And the job has been told to stop because of it.
    IsGoneAndTheJobKnows,
}

impl HostLink {
    /// Looks, too: a job that has just ended may not have noticed.
    fn has_lost_its_host(&mut self) -> bool {
        while self.host == Host::Listens {
            match self.commands.try_recv() {
                Ok(_too_late) => {}
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => self.host = Host::IsGone,
            }
        }
        true
    }
}

impl JobLink for HostLink {
    /// Written in one call, and not kept back: it is in the pipe when this returns, where the
    /// host finds it whatever becomes of this process.
    fn emit(&mut self, event: JobEvent) {
        if self.host != Host::Listens {
            return;
        }
        let bytes = encoded(&event).expect("an event is data");
        if self.events.write_all(&bytes).is_err() {
            self.host = Host::IsGone;
        }
    }

    fn poll(&mut self) -> Option<JobCommand> {
        if let Some(command) = self.told_already.pop_front() {
            return Some(command);
        }
        if self.host == Host::Listens {
            match self.commands.try_recv() {
                Ok(command) => return Some(command),
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => self.host = Host::IsGone,
            }
        }
        // Once: whoever asks asks until there is no more.
        (std::mem::replace(&mut self.host, Host::IsGoneAndTheJobKnows) == Host::IsGone).then_some(JobCommand::Cancel)
    }
}

/// The journal of this job, with a lock that says that its worker lives.
#[derive(Debug)]
struct HeldJournal {
    path: PathBuf,
    /// `None` if it could not be opened or locked. Its host has a lock, too, so that matters
    /// only if this worker outlives it.
    _lock: Option<File>,
}

impl HeldJournal {
    fn hold(path: PathBuf) -> Self {
        let lock = File::open(&path).and_then(|file| file.lock_shared().map(|()| file));
        if let Err(error) = &lock {
            complain(&format!("diogenes-job: “{}” cannot be locked, so another instance of the app may clean up while this job does: {error}", path.display()));
        }
        Self { path, _lock: lock.ok() }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

/// What the host does when a worker dies, done by the worker when the host has (0008 §5 G2).
/// The engine has removed what it knew of; this is for whatever it did not.
fn clean_up_for_the_host(staging: &JobStagingPlan, archive: &ArchiveJobReport, journal: Option<HeldJournal>) {
    let places = if is_told_to_be_kept(archive) { Vec::new() } else { staged_places(staging) };
    let (done, is_done) = sync_channel(1);
    let cleaning = std::thread::Builder::new().name("job-clean".to_owned()).spawn(move || {
        if remove_staged(places).left.is_empty()
            && let Some(journal) = &journal
        {
            let _ = std::fs::remove_file(journal.path());
        }
        let _ = done.send(());
    });
    if cleaning.is_ok() {
        let _ = is_done.recv_timeout(CLEANS_FOR);
    }
}
