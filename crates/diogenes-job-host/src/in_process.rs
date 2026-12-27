//! A job on a thread of this process.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, PoisonError};

use diogenes_job_engine::{JobLink, run_job};
use diogenes_job_model::{JobCommand, JobId, JobIsolation, JobOutcome, JobStartError, JobSyscallSite};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobOutcome, JobEvent, JobObserver, JobSpec};

use crate::device::{ANSWERS_WITHIN, DeviceQuestions, paths_of};
use crate::hosting::{EXIT_AFTER_A_PANIC, JobHosting, JobRan, JobTelling, panic_message};
use crate::scheduling::JobQueue;
use crate::{JobHandle, JobHost, JobHostConfig};

/// Runs each job on threads of the calling process (0008 §1.3): for tests, for
/// a platform rule that forbids the worker, and when the worker cannot be
/// started.
///
/// # What it can promise, and what it cannot
///
/// - **A stuck disk** stops neither `start` nor a command nor the observer. But a
///   thread cannot be killed: one that is stuck in the kernel when its job is
///   cancelled is reported in the outcome (`JobAbandonedWorker`) and leaks until
///   its call returns (0008 §3, rung 3). After
///   [`JobHostConfig::stuck_threads_in_process`] of them, a job that would go where
///   nothing answers is refused, and the refusal names the job that is stuck.
/// - **A backend that panics** ends its job as [`JobEnd::WorkerDied`], as it does
///   in a worker, with the candidate named and the panic's message as
///   `stderr_tail`. The app goes on.
/// - **Any other crash** is the app's: a stack overflow, memory that cannot be
///   allocated, a fault in foreign code, a panic in a build that aborts on one
///   (0008 "Why"). Nothing here can catch those. It is why the worker process is
///   the default, and why foreign code is refused here (0007 D4.8).
pub struct InProcessJobHost {
    queue: JobQueue,
}

impl InProcessJobHost {
    /// Runs jobs with [`run_job`], among the candidates this build carries.
    pub fn new() -> Self {
        Self::with(JobHostConfig::default())
    }

    /// `config` says how many at once and where journals are. What it says about
    /// workers is not looked at.
    pub fn with(config: JobHostConfig) -> Self {
        Self::running_with(run_job, config)
    }

    /// Runs them with `run` instead: `run_job_among` with a caller's own
    /// candidates, which is the real choice that function is (0012 C3).
    pub fn running(run: impl Fn(JobSpec, &mut dyn JobLink) -> ArchiveJobOutcome + Send + Sync + 'static) -> Self {
        Self::running_with(run, JobHostConfig::default())
    }

    pub fn running_with(run: impl Fn(JobSpec, &mut dyn JobLink) -> ArchiveJobOutcome + Send + Sync + 'static, config: JobHostConfig) -> Self {
        Self { queue: JobQueue::new(JobHosting::new(config, Arc::new(run), false)) }
    }
}

impl Default for InProcessJobHost {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for InProcessJobHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InProcessJobHost").field("queue", &self.queue).finish()
    }
}

impl JobHost for InProcessJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        self.queue.start(spec, observer)
    }
}

/// The transport of a job in this process, which is none: the engine is called.
pub(crate) fn run_in_process(spec: &JobSpec, hosting: &JobHosting, told: &mut JobTelling) -> JobRan {
    if let Err(error) = refuse_where_threads_are_stuck(spec, hosting) {
        return JobRan { end: ArchiveJobEnd::not_started(error), may_still_write: false };
    }

    let id = spec.id;
    let spec = JobSpec { isolation: Some(JobIsolation::InProcess), ..spec.clone() };
    // `told` is looked at after a panic, and none of its fields is ever half
    // changed.
    let ran = catch_unwind(AssertUnwindSafe(|| (hosting.run)(spec, &mut InProcessJobLink { told })));
    match ran {
        Ok(outcome) => {
            let abandoned = match &outcome.outcome {
                JobOutcome::Completed { .. } => &[][..],
                JobOutcome::Cancelled { abandoned, .. } | JobOutcome::Failed { abandoned, .. } => abandoned,
            };
            let sites = abandoned.iter().map(|worker| (id, worker.site.clone()));
            hosting.stuck.lock().unwrap_or_else(PoisonError::into_inner).0.extend(sites);
            let may_still_write = !abandoned.is_empty();
            JobRan { end: ArchiveJobEnd::reported(outcome), may_still_write }
        }
        Err(panic) => JobRan { end: told.died(EXIT_AFTER_A_PANIC, panic_message(&*panic)), may_still_write: false },
    }
}

/// The engine's link to a handle and an observer in the same process. Everything
/// is delivered before `emit` returns.
#[derive(Debug)]
struct InProcessJobLink<'j> {
    told: &'j mut JobTelling,
}

impl JobLink for InProcessJobLink<'_> {
    fn emit(&mut self, event: JobEvent) {
        self.told.tell(&event);
    }

    fn poll(&mut self) -> Option<JobCommand> {
        self.told.line.take_command()
    }
}

/// Threads of this process that jobs have given up on: whose, and in what.
///
/// Nobody can tell when one comes back. So they are only counted, and what a new job is
/// about is asked instead (0008 §3, on rung 4, counts them by device; but a path on a device
/// that does not answer cannot be asked which device that is).
#[derive(Debug, Default)]
pub(crate) struct StuckThreads(Vec<(JobId, JobSyscallSite)>);

fn refuse_where_threads_are_stuck(spec: &JobSpec, hosting: &JobHosting) -> Result<(), JobStartError> {
    let limit = hosting.config().stuck_threads_in_process as usize;
    let stuck = hosting.stuck.lock().unwrap_or_else(PoisonError::into_inner).0.clone();
    if stuck.len() < limit {
        return Ok(());
    }

    for path in paths_of(spec) {
        if !answers(&hosting.questions, path.clone())
            && let Some((stuck, site)) = nearest(&path, stuck.clone())
        {
            return Err(JobStartError::DestinationDeviceStuck { stuck, site });
        }
    }
    Ok(())
}

fn answers(questions: &DeviceQuestions, path: PathBuf) -> bool {
    let (answered, answer) = sync_channel::<io::Result<_>>(1);
    let is_asked = questions.ask(path, move |device| {
        let _ = answered.send(device);
    });
    // An error is an answer. That nobody more is to be asked means that several have not
    // answered.
    is_asked && answer.recv_timeout(ANSWERS_WITHIN).is_ok()
}

/// The one that is stuck at the path most like this one.
fn nearest(path: &Path, stuck: Vec<(JobId, JobSyscallSite)>) -> Option<(JobId, JobSyscallSite)> {
    let shared = |site: &JobSyscallSite| {
        let other = site.path.os.to_os_string().map(PathBuf::from).unwrap_or_default();
        path.components().zip(other.components()).take_while(|(one, other)| one == other).count()
    };
    stuck.into_iter().max_by_key(|(_, site)| shared(site))
}

#[cfg(test)]
mod tests {
    use diogenes_archive_model::{ArchiveOpenOptions, BackendChoice};
    use diogenes_job_model::{JobConflictPolicy, JobPromptRoute, JobSyscall, JobWireOsString, JobWirePath};
    use diogenes_job_proto::{JobKind, JobOnSupervisorLoss, JobPlanOverrides, JobStagingPlan, JobTuning};

    use super::*;

    fn stuck(job: u128, path: &str) -> (JobId, JobSyscallSite) {
        let path = JobWirePath { os: JobWireOsString::from_os_str(path.as_ref()), access_grant: None };
        (JobId(job), JobSyscallSite { call: JobSyscall::Read, path })
    }

    /// 0008 §3, on rung 4. The device that does not answer is played by there being nobody
    /// left to ask.
    #[test]
    fn a_job_is_refused_where_nothing_answers_once_enough_threads_are_stuck() {
        let spec = JobSpec {
            id: JobId(9),
            kind: JobKind::List { archive: stuck(0, "/mnt/nas/other.zip").1.path, options: ArchiveOpenOptions::default() },
            backend: BackendChoice::Chain { rules: Vec::new(), exclusions: Vec::new() },
            plan_overrides: JobPlanOverrides::default(),
            staging: JobStagingPlan { directories: Vec::new() },
            conflicts: JobConflictPolicy::Ask,
            prompts: JobPromptRoute::Unattended,
            isolation: None,
            on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
            tuning: JobTuning::default(),
        };
        let hosting = JobHosting::new(JobHostConfig::default(), Arc::new(run_job), false);
        let stick = |more| hosting.stuck.lock().unwrap().0.extend(more);

        stick(vec![stuck(1, "/mnt/usb/b.zip"), stuck(2, "/mnt/nas/a.zip"), stuck(3, "/mnt/usb/c.zip")]);
        hosting.questions.nobody_is_left_to_ask();
        assert_eq!(refuse_where_threads_are_stuck(&spec, &hosting), Ok(()), "three are not four");

        stick(vec![stuck(4, "/mnt/usb/d.zip")]);
        let refused = refuse_where_threads_are_stuck(&spec, &hosting);
        assert_eq!(refused, Err(JobStartError::DestinationDeviceStuck { stuck: JobId(2), site: stuck(2, "/mnt/nas/a.zip").1 }), "the one on the same share");

        let answering = JobHosting::new(JobHostConfig::default(), Arc::new(run_job), false);
        answering.stuck.lock().unwrap().0.extend(hosting.stuck.lock().unwrap().0.clone());
        assert_eq!(refuse_where_threads_are_stuck(&spec, &answering), Ok(()), "this device answers, if only that there is no such file");
    }
}
