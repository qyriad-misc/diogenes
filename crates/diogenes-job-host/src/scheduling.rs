//! Which jobs run now and which wait (0008 §3 "Host scheduling").
//!
//! `JobHost::start` puts the job into a channel and returns; it is this module's one
//! thread that decides, and each job that is admitted gets a thread. So what a gesture that
//! starts hundreds of jobs costs the UI thread is hundreds of sends, and what it costs the
//! machine is what [`JobHostConfig`] allows at once.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use diogenes_job_engine::JobDeviceAnswer;
use diogenes_job_model::{JobId, JobQueueReason, JobStartError, JobWireOsString, JobWirePath};
use diogenes_job_proto::{JobEnd, JobObserver, JobSpec};

use crate::JobHandle;
use crate::device::{ANSWERS_WITHIN, DestinationDevice, KnownDevice, destination_of};
use crate::handle::JobLine;
use crate::hosting::{HostedJob, JobHosting, cancelled_before_it_began};

/// How often it is looked whether a waiting job was cancelled. Nobody wakes the
/// scheduler for that.
const TICK: Duration = Duration::from_millis(20);

/// A host's queue, and the thread that serves it.
#[derive(Debug)]
pub(crate) struct JobQueue {
    hosting: Arc<JobHosting>,
    /// Made with the first job. The text is why it could not be.
    scheduler: OnceLock<Result<Sender<SchedulerMessage>, String>>,
}

impl JobQueue {
    pub(crate) fn new(hosting: JobHosting) -> Self {
        Self { hosting: Arc::new(hosting), scheduler: OnceLock::new() }
    }

    /// `JobHost::start`, for both hosts.
    pub(crate) fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        let line = Arc::new(JobLine::new());
        let handle = JobHandle::new(spec.id, line.clone());
        let job = HostedJob::new(spec, observer, line);
        match self.scheduler.get_or_init(|| JobScheduler::start(self.hosting.clone())) {
            Ok(scheduler) => {
                if let Err(refused) = scheduler.send(SchedulerMessage::Arrived(Box::new(job)))
                    && let SchedulerMessage::Arrived(job) = refused.0
                {
                    // Only a bug in it could have ended it.
                    without_a_thread(*job, "the app's job scheduler has ended");
                }
            }
            // Told on this thread, since it is another that cannot be had.
            Err(error) => without_a_thread(job, error),
        }
        handle
    }
}

fn without_a_thread(job: HostedJob, error: &str) {
    // The nearest there is: it was made for a process.
    let program = JobWirePath { os: JobWireOsString::from_os_str(thread_name(job.id()).as_ref()), access_grant: None };
    let error = JobStartError::WorkerNotSpawned { program, error: format!("no thread for it in the app: {error}") };
    job.end(JobEnd::NotStarted { error });
}

/// The thread that hosts a job, from which its observer is called.
fn thread_name(job: JobId) -> String {
    format!("job-{:032x}/control", job.0)
}

#[derive(Debug)]
enum SchedulerMessage {
    Arrived(Box<HostedJob>),
    DeviceFound { arrival: u64, device: KnownDevice },
    Ended { device: Option<DestinationDevice> },
}

/// What is known about where a waiting job will write.
#[derive(Debug)]
enum WritesTo {
    /// Nowhere, so it waits for no device.
    Nothing,
    /// `since` it came. `is_asked` is not yet, if too many others are being waited for.
    Unknown { folder: PathBuf, since: Instant, is_asked: bool },
    Device(KnownDevice),
}

#[derive(Debug)]
struct WaitingJob {
    /// Counts up.
    arrival: u64,
    job: HostedJob,
    writes_to: WritesTo,
    told: Option<JobQueueReason>,
}

#[derive(Debug)]
struct JobScheduler {
    hosting: Arc<JobHosting>,
    /// For the threads it starts.
    own: Sender<SchedulerMessage>,
    /// Oldest first.
    waiting: Vec<WaitingJob>,
    arrivals: u64,
    running: u32,
    /// How many of those that run write to each.
    written_to: BTreeMap<DestinationDevice, u32>,
}

impl JobScheduler {
    fn start(hosting: Arc<JobHosting>) -> Result<Sender<SchedulerMessage>, String> {
        let (sender, messages) = channel();
        let own = sender.clone();
        let scheduler = move || {
            let scheduler = Self {
                hosting,
                own,
                waiting: Vec::new(),
                arrivals: 0,
                running: 0,
                written_to: BTreeMap::new(),
            };
            scheduler.run(&messages);
        };
        std::thread::Builder::new().name("job-scheduler".to_owned()).spawn(scheduler).map_err(|error| error.to_string())?;
        Ok(sender)
    }

    /// As long as the process: `own` keeps the channel open, and one parked thread for each
    /// host is less than a way to end it that a job started at the last moment falls through.
    fn run(mut self, messages: &Receiver<SchedulerMessage>) {
        loop {
            let message = if self.waiting.is_empty() {
                messages.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                messages.recv_timeout(TICK)
            };
            match message {
                Ok(message) => self.take(message),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            // Those that came together are looked at together.
            while let Ok(message) = messages.try_recv() {
                self.take(message);
            }

            self.look_for_devices();
            self.admit();
            self.tell_those_who_wait();
        }
    }

    fn take(&mut self, message: SchedulerMessage) {
        match message {
            SchedulerMessage::Arrived(job) => {
                let writes_to = destination_of(job.spec()).map_or(WritesTo::Nothing, |folder| WritesTo::Unknown { folder, since: Instant::now(), is_asked: false });
                self.waiting.push(WaitingJob { arrival: self.arrivals, job: *job, writes_to, told: None });
                self.arrivals += 1;
            }
            SchedulerMessage::DeviceFound { arrival, device } => {
                // One that came too late finds the job gone, or its device settled.
                if let Some(waiting) = self.waiting.iter_mut().find(|waiting| waiting.arrival == arrival)
                    && matches!(waiting.writes_to, WritesTo::Unknown { .. })
                {
                    waiting.writes_to = WritesTo::Device(device);
                }
            }
            SchedulerMessage::Ended { device } => {
                self.running -= 1;
                if let Some(device) = device
                    && let Some(jobs) = self.written_to.get_mut(&device)
                {
                    *jobs -= 1;
                    if *jobs == 0 {
                        self.written_to.remove(&device);
                    }
                }
            }
        }
    }

    fn look_for_devices(&mut self) {
        for waiting in &mut self.waiting {
            let WritesTo::Unknown { folder, since, is_asked } = &mut waiting.writes_to else { continue };
            let silent = KnownDevice::silent(folder.clone());
            if since.elapsed() >= ANSWERS_WITHIN {
                // The job goes there all the same: its worker can be ended.
                waiting.writes_to = WritesTo::Device(silent);
            } else if !*is_asked {
                let (own, arrival) = (self.own.clone(), waiting.arrival);
                *is_asked = self.hosting.questions.ask(folder.clone(), move |device| {
                    let _ = own.send(SchedulerMessage::DeviceFound { arrival, device: device.unwrap_or(silent) });
                });
            }
        }
    }

    /// Starts every job that may start, oldest first. One that waits for its device holds
    /// up nobody who does not want the same one.
    fn admit(&mut self) {
        let mut index = 0;
        while index < self.waiting.len() {
            let waiting = &self.waiting[index];
            let may_start = self.running < self.hosting.config().jobs_at_once.get()
                && match &waiting.writes_to {
                    WritesTo::Nothing => true,
                    WritesTo::Unknown { .. } => false,
                    WritesTo::Device(device) => self.is_free(device),
                };
            if may_start {
                let WaitingJob { job, writes_to, .. } = self.waiting.remove(index);
                self.run_job(job, if let WritesTo::Device(KnownDevice { device, .. }) = writes_to { Some(device) } else { None });
            } else {
                index += 1;
            }
        }
    }

    fn is_free(&self, KnownDevice { device, seeks }: &KnownDevice) -> bool {
        if *seeks == JobDeviceAnswer::No && self.hosting.config().believe_fast_devices {
            return true;
        }
        self.written_to.get(device).is_none_or(|jobs| *jobs < self.hosting.config().jobs_on_a_slow_device.get())
    }

    fn run_job(&mut self, job: HostedJob, device: Option<DestinationDevice>) {
        self.running += 1;
        if let Some(device) = &device {
            *self.written_to.entry(device.clone()).or_default() += 1;
        }

        // The job comes back out of here if there is no thread to give it to.
        let job = Arc::new(std::sync::Mutex::new(Some(job)));
        let id = lock(&job).as_ref().expect("just put in").id();
        let spawned = std::thread::Builder::new().name(thread_name(id)).spawn({
            let (job, hosting, own, device) = (job.clone(), self.hosting.clone(), self.own.clone(), device.clone());
            move || {
                // Also if a bug below panics: the others are still waiting.
                let _place = PlaceAmongTheRunning { own, device };
                let job = lock(&job).take().expect("nobody else takes it");
                job.host(&hosting);
            }
        });
        if let Err(error) = spawned {
            let job = lock(&job).take().expect("its thread never was");
            without_a_thread(job, &error.to_string());
            self.take(SchedulerMessage::Ended { device });
        }
    }

    /// Lets go of those that were cancelled meanwhile, and says to the others what they
    /// wait for, once for each reason.
    fn tell_those_who_wait(&mut self) {
        let limit = self.hosting.config().jobs_at_once.get();
        let is_full = self.running >= limit;
        for mut waiting in std::mem::take(&mut self.waiting) {
            if waiting.job.is_cancelled() {
                waiting.job.tell_while_it_waits(&self.hosting, None);
                waiting.job.end(cancelled_before_it_began());
                continue;
            }
            let reason = match &waiting.writes_to {
                _ if is_full => Some(JobQueueReason::JobsAtOnce { limit }),
                WritesTo::Device(_) => Some(JobQueueReason::JobsOnDestinationDevice { limit: self.hosting.config().jobs_on_a_slow_device.get() }),
                // It is about to be asked, which takes no time that anybody would notice.
                WritesTo::Nothing | WritesTo::Unknown { .. } => None,
            };
            if let Some(reason) = reason
                && waiting.told != Some(reason)
            {
                waiting.job.tell_while_it_waits(&self.hosting, Some(reason));
                waiting.told = Some(reason);
            }
            self.waiting.push(waiting);
        }
    }
}

fn lock<T>(shared: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Given back when a job has ended, however it did.
#[derive(Debug)]
struct PlaceAmongTheRunning {
    own: Sender<SchedulerMessage>,
    device: Option<DestinationDevice>,
}

impl Drop for PlaceAmongTheRunning {
    fn drop(&mut self) {
        let _ = self.own.send(SchedulerMessage::Ended { device: self.device.take() });
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use diogenes_archive_model::{BackendChoice, EntrySelection};
    use diogenes_job_model::{JobConflictPolicy, JobProgressSnapshot, JobPromptRoute};
    use diogenes_job_proto::{JobEvent, JobKind, JobOnSupervisorLoss, JobOutcome, JobPlanOverrides, JobStagingPlan, JobTuning};

    use super::*;
    use crate::JobHostConfig;

    #[derive(Debug)]
    struct Nobody;

    impl JobObserver for Nobody {
        fn progress(&self, _: &JobProgressSnapshot) {}
        fn event(&self, _: &JobEvent) {}
        fn ended(&self, _: &JobEnd) {}
    }

    /// How many of three extractions to one device are let go at once, by what it says of
    /// itself. What the machine's own disk says does not come into it.
    fn admitted(seeks: JobDeviceAnswer, change: impl FnOnce(&mut JobHostConfig)) -> u32 {
        // Without a state directory a job ends before it writes anything. Its end arrives as a
        // message, which nobody here takes.
        let mut config = JobHostConfig { state_directory: None, ..JobHostConfig::default() };
        change(&mut config);
        let run = |_: JobSpec, _: &mut dyn diogenes_job_engine::JobLink| -> JobOutcome { unreachable!("it has no journal") };
        let (own, _messages) = channel();
        let hosting = Arc::new(JobHosting::new(config, Arc::new(run), false));
        let mut scheduler = JobScheduler { hosting, own, waiting: Vec::new(), arrivals: 0, running: 0, written_to: BTreeMap::new() };
        for id in 0..3 {
            let path = |name: &str| JobWirePath { os: JobWireOsString::from_os_str(Path::new(name).as_os_str()), access_grant: None };
            let spec = JobSpec {
                id: JobId(id),
                kind: JobKind::Extract { archive: path("a.zip"), fingerprint: None, selection: EntrySelection::All, destination: path("out") },
                backend: BackendChoice::Chain { rules: Vec::new(), exclusions: Vec::new() },
                plan_overrides: JobPlanOverrides::default(),
                staging: JobStagingPlan { directories: Vec::new() },
                conflicts: JobConflictPolicy::Ask,
                prompts: JobPromptRoute::Unattended,
                isolation: None,
                on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
                tuning: JobTuning::default(),
            };
            let job = HostedJob::new(spec, Arc::new(Nobody), Arc::new(JobLine::new()));
            scheduler.take(SchedulerMessage::Arrived(Box::new(job)));
            let device = KnownDevice { device: DestinationDevice::Silent("the disk".into()), seeks };
            scheduler.take(SchedulerMessage::DeviceFound { arrival: id as u64, device });
        }
        scheduler.admit();
        scheduler.running
    }

    /// 0008 §3: "at most 1 per destination device whose seek penalty is `Yes` or `Unknown`".
    #[test]
    fn only_a_device_that_says_it_is_fast_is_written_to_by_several_jobs() {
        use JobDeviceAnswer::{No, Unknown, Yes};
        assert_eq!([Yes, Unknown, No].map(|seeks| admitted(seeks, |_| ())), [1, 1, 3]);
        assert_eq!(admitted(No, |config| config.believe_fast_devices = false), 1);
        assert_eq!(admitted(No, |config| config.jobs_at_once = 2.try_into().unwrap()), 2, "and no more than run at all");
    }
}
