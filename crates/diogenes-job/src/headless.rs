//! A job without a host, for people, scripts and machines that nobody here can see
//! (0008 §2): its specification comes from a file and its events go to standard output, both
//! as JSON.

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use diogenes_job_engine::{JobLink, run_job};
use diogenes_job_model::{JobCommand, JobIsolation, JobIsolationReason, JobOutcome, JobPromptRoute};
use diogenes_job_proto::{ArchiveJobReport, JobEvent, JobSpec, JobStagingPlan};

use crate::shared::staging::{is_told_to_be_kept, name_staging, remove_staged, staged_places};
use crate::{EXIT_NOT_UNDERSTOOD, complain};

const EXIT_FAILED: u8 = 1;
const EXIT_ENTRIES_LEFT_OUT: u8 = 3;
const EXIT_STOPPED: u8 = 4;

pub(crate) fn run(spec: &Path) -> ExitCode {
    let spec = match read_spec(spec) {
        Ok(spec) => spec,
        Err(problem) => {
            complain(&format!("diogenes-job: {problem}"));
            return ExitCode::from(EXIT_NOT_UNDERSTOOD);
        }
    };
    stop_when_asked_to();

    let staging = spec.staging.clone();
    let mut link = StandardOutputLink { is_read: true, is_stopped: false };
    let reason = match spec.isolation {
        Some(JobIsolation::WorkerProcess) => JobIsolationReason::CallerOverride,
        // A process of its own is what this is, whatever was asked for.
        Some(JobIsolation::InProcess) | None => JobIsolationReason::DefaultPolicy,
    };
    link.emit(JobEvent::Hosted { isolation: JobIsolation::WorkerProcess, reason });
    let outcome = run_job(JobSpec { isolation: Some(JobIsolation::WorkerProcess), ..spec }, &mut link);
    let code = match &outcome.outcome {
        JobOutcome::Completed { committed, .. } if committed.entries_left_out() > 0 => ExitCode::from(EXIT_ENTRIES_LEFT_OUT),
        JobOutcome::Completed { .. } => ExitCode::SUCCESS,
        JobOutcome::Cancelled { .. } => ExitCode::from(EXIT_STOPPED),
        JobOutcome::Failed { .. } => ExitCode::from(EXIT_FAILED),
    };
    look_after(&staging, &outcome.archive);
    code
}

fn read_spec(path: &Path) -> Result<JobSpec, String> {
    let text = if path == Path::new("-") {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map(|_| text)
    } else {
        std::fs::read_to_string(path)
    };
    let text = text.map_err(|error| format!("the job “{}” cannot be read: {error}", path.display()))?;
    let mut spec: JobSpec = serde_json::from_str(&text).map_err(|error| format!("“{}” is not a job this program understands: {error}", path.display()))?;
    name_staging(&mut spec)?;
    if spec.prompts == JobPromptRoute::Interactive {
        complain("diogenes-job: the job wants to ask questions, and there is nobody here to answer: it runs as an unattended one");
        spec.prompts = JobPromptRoute::Unattended;
    }
    Ok(spec)
}

/// There is no journal, since there is no app that would sweep it. So what is left is said,
/// and removed where nobody has to keep it.
fn look_after(staging: &JobStagingPlan, archive: &ArchiveJobReport) {
    if is_told_to_be_kept(archive) {
        return;
    }
    for left in remove_staged(staged_places(staging)).left {
        complain(&format!("diogenes-job: “{}” is left over and could not be removed: {}", left.place.os.to_string_lossy(), left.error));
    }
}

/// Set from a signal handler.
static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
fn stop_when_asked_to() {
    extern "C" fn stop(_signal: libc::c_int) {
        STOP.store(true, Ordering::Relaxed);
    }
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: zeroed is a valid `sigaction` with an empty mask; the handler only stores to
        // an atomic. `SA_RESETHAND`: asked twice, it ends at once.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = stop as extern "C" fn(libc::c_int) as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART | libc::SA_RESETHAND;
            libc::sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}

#[cfg(windows)]
fn stop_when_asked_to() {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

    unsafe extern "system" fn stop(_event: u32) -> windows_sys::core::BOOL {
        // The first time it is taken care of; the second goes to whoever ends the process.
        i32::from(!STOP.swap(true, Ordering::Relaxed))
    }
    // SAFETY: the handler only swaps an atomic, on the thread Windows makes for it.
    unsafe { SetConsoleCtrlHandler(Some(stop), 1) };
}

#[derive(Debug)]
struct StandardOutputLink {
    is_read: bool,
    is_stopped: bool,
}

impl JobLink for StandardOutputLink {
    fn emit(&mut self, event: JobEvent) {
        if !self.is_read {
            return;
        }
        let mut line = serde_json::to_vec(&event).expect("an event is data");
        line.push(b'\n');
        let mut output = std::io::stdout().lock();
        self.is_read = output.write_all(&line).and_then(|()| output.flush()).is_ok();
    }

    /// Whoever closes the output has seen enough, as with any program in a pipe.
    fn poll(&mut self) -> Option<JobCommand> {
        let is_to_stop = !self.is_read || STOP.load(Ordering::Relaxed);
        (is_to_stop && !std::mem::replace(&mut self.is_stopped, true)).then_some(JobCommand::Cancel)
    }
}
