//! A job in a process of its own.

use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use diogenes_job_engine::run_job;
use diogenes_job_model::{JobEnd, JobIsolation, JobKillReason, JobStartError, JobWireOsString, JobWirePath, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, JobEvent, JobHello, JobObserver, JobSpec};

use crate::hosting::{CancelClock, JobHosting, JobRan, JobTelling, cancelled_before_it_began};
use crate::journal::JobJournal;
use crate::scheduling::JobQueue;
use crate::worker_child::{RunningWorker, WorkerSaid, wait_for_word};
use crate::{JobHandle, JobHost, JobHostConfig};

/// Runs each job in a `diogenes-job` process of its own, and supervises it
/// (0008 §1.3): the default. A crash or a hang there ends the job and not the
/// app, and there is always a survivor who knows what to clean up.
///
/// The worker is found relative to the running executable;
/// `DIOGENES_JOB_WORKER` overrides that for development (0008 "Consequences",
/// Motion 09; 0009 D7.6). See [`JobHostConfig::worker`].
///
/// # How a job ends
///
/// - Its worker says how: [`JobEnd::Reported`].
/// - Its worker goes away without a word: [`JobEnd::WorkerDied`], with its last lines on
///   standard error, and this host removes what it staged.
/// - Its worker was told to stop and did not in time: this host ends it, and all that it
///   started ([`JobEnd::Killed`]; 0008 §3, rung 4). One that says that it is cleaning up has
///   the time it takes, as long as it is heard of (0036 §5).
/// - There is no worker, or it is of another build. By default the job then runs in this
///   process and says so; see [`JobHostConfig::on_worker_unavailable`].
///
/// If this process ends, by whatever death, each worker finds its input closed, stops its
/// job, removes what it staged and ends (0008 §5 G2). Dropping the host stops nothing.
#[derive(Debug)]
pub struct WorkerProcessJobHost {
    queue: JobQueue,
}

impl WorkerProcessJobHost {
    pub fn new() -> Self {
        Self::with(JobHostConfig::default())
    }

    pub fn with(config: JobHostConfig) -> Self {
        Self { queue: JobQueue::new(JobHosting::new(config, Arc::new(run_job), true)) }
    }
}

impl Default for WorkerProcessJobHost {
    fn default() -> Self {
        Self::new()
    }
}

impl JobHost for WorkerProcessJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        self.queue.start(spec, observer)
    }
}

/// How often it is looked for commands. As often as the engine does.
const TICK: Duration = Duration::from_millis(20);

/// The transport of a job in a worker. `is_hosted` is called when there is a worker, before
/// anything it says is told.
///
/// An error: there is no worker, or none that understands us, and nothing of the job has been
/// done.
pub(crate) fn run_in_worker(
    spec: &JobSpec,
    config: &JobHostConfig,
    journal: Option<&JobJournal>,
    told: &mut JobTelling,
    is_hosted: impl FnOnce(&mut JobTelling),
) -> Result<JobRan, JobStartError> {
    let named = |program: &std::path::Path| JobWirePath { os: JobWireOsString::from_os_str(program.as_os_str()), access_grant: None };
    let program = match config.worker.find() {
        Ok(program) => program,
        Err(error) => return Err(JobStartError::WorkerNotSpawned { program: named("diogenes-job".as_ref()), error }),
    };
    let mut worker = match RunningWorker::spawn(&program, journal.map(JobJournal::path)) {
        Ok(worker) => worker,
        Err(error) => return Err(JobStartError::WorkerNotSpawned { program: named(&program), error: error.to_string() }),
    };

    worker.send(&JobHello { build_id: config.build_id.clone() });
    // Commands are not taken yet: if there is no worker, they are for whoever does the job.
    let line = told.line.clone();
    match wait_for_word(&worker, config.hello_within, || line.is_cancelled()) {
        Some(WorkerSaid::Hello(hello)) if hello.build_id == config.build_id => {}
        Some(WorkerSaid::Hello(hello)) => {
            return Err(JobStartError::BuildMismatch { host: config.build_id.clone(), worker: hello.build_id });
        }
        None if line.is_cancelled() => {
            is_hosted(told);
            return Ok(JobRan { end: cancelled_before_it_began(), may_still_write: false });
        }
        silence => {
            let error = match silence {
                Some(WorkerSaid::NothingMore(Some(trouble))) => trouble,
                None => format!("it said nothing for {} seconds", config.hello_within.as_secs_f32()),
                Some(_) => how_it_went(&mut worker),
            };
            return Err(JobStartError::WorkerSaidNoHello { program: named(&program), error });
        }
    }

    is_hosted(told);
    // Where the job is, whatever was asked for: the engine goes by it (0007 D4.8).
    let spec = JobSpec { isolation: Some(JobIsolation::WorkerProcess), ..spec.clone() };
    // With what has been said to it already, so that a job that was paused while it waited
    // begins as one, as it does in this process.
    let mut cancelled = CancelClock::default();
    let mut commands = Vec::new();
    while let Some(command) = told.line.take_command() {
        cancelled.note(&command);
        commands.push(command);
    }
    worker.send(&(&spec, commands));
    Ok(supervise(worker, spec.tuning.cancel_grace, cancelled, config, told))
}

/// Of a program that ended before it had said who it is.
fn how_it_went(worker: &mut RunningWorker) -> String {
    if !worker.ends_within(Duration::from_secs(1)) {
        return "it closed its output and did not end".to_owned();
    }
    let how = match worker.bury() {
        Some(JobWorkerExit::Code(code)) => format!("it ended at once, with exit code {code}"),
        Some(JobWorkerExit::Signal(signal)) => format!("it was ended at once, by signal {signal}"),
        None => "it ended at once".to_owned(),
    };
    match worker.last_words().lines().last() {
        Some(words) => format!("{how}, saying: {words}"),
        None => how,
    }
}

/// Relays between a worker and whoever holds the job, until the worker is gone or cannot be
/// made to go.
fn supervise(mut worker: RunningWorker, cancel_grace: Duration, mut cancelled: CancelClock, config: &JobHostConfig, told: &mut JobTelling) -> JobRan {
    let mut killed: Option<(Instant, Duration)> = None;
    let mut outcome = None;
    let mut trouble = None;
    loop {
        while let Some(command) = told.line.take_command() {
            cancelled.note(&command);
            worker.send(&command);
        }

        match (cancelled.silent_for(), killed) {
            // Rung 4: rung 3 was due at `cancel_grace`.
            (Some(silent_for), None) if silent_for >= cancel_grace + config.kill_after => {
                worker.kill();
                killed = Some((Instant::now(), cancelled.running_for().unwrap_or(silent_for)));
            }
            // Stuck in the kernel, where no signal reaches it.
            (_, Some((at, _))) if at.elapsed() >= config.kill_after => break,
            _ => {}
        }

        match worker.said.recv_timeout(TICK) {
            Ok(WorkerSaid::Event(event)) => {
                told.tell(&event);
                cancelled.heard(&event);
                if let JobEvent::Finished(finished) = *event {
                    outcome = Some(finished);
                    break;
                }
            }
            Ok(WorkerSaid::NothingMore(what)) => {
                trouble = what;
                break;
            }
            Ok(WorkerSaid::Hello(_)) => unreachable!("it is read once, before this"),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // It has said all it had to, and is ending; or what it says makes no sense.
    let is_gone = (trouble.is_none() && worker.ends_within(config.kill_after)) || {
        worker.kill();
        worker.ends_within(config.kill_after)
    };
    let exit = if is_gone { worker.bury() } else { None };

    let end = if let Some(outcome) = outcome {
        ArchiveJobEnd::reported(outcome)
    } else if let Some((_, waited)) = killed {
        ArchiveJobEnd { end: JobEnd::Killed { waited, why: JobKillReason::CancelNotHonoured, staging_left: None }, archive: None }
    } else {
        let words = [Some(worker.last_words()).filter(|words| !words.is_empty()), trouble.map(|trouble| format!("the app stopped it: {trouble}"))];
        // Without an exit it was ended and has not gone yet.
        let exit = exit.unwrap_or(if cfg!(unix) { JobWorkerExit::Signal(9) } else { JobWorkerExit::Code(1) });
        told.died(exit, words.into_iter().flatten().collect::<Vec<_>>().join("\n"))
    };
    JobRan { end, may_still_write: !is_gone }
}
