//! Which jobs may begin and which wait (0034).
//!
//! **A limit is asked when a job begins, and never when it goes on.** So nothing here holds a
//! command back or looks at one: this module hears what the jobs that have begun are doing
//! ([`JobPlace`]), and counts. What it hears late makes a count wrong for a moment, and all that
//! depends on a count is when another job begins.
//!
//! `JobHost::start` puts the job into a channel and returns; it is this module's one
//! thread that decides, and each job that is admitted gets a thread. So what a gesture that
//! starts hundreds of jobs costs the UI thread is hundreds of sends, and what it costs the
//! machine is what [`JobHostConfig`] allows at once.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use diogenes_job_engine::JobDeviceAnswer;
use diogenes_job_model::{JobId, JobQueueReason, JobStartError, JobState, JobWireOsString, JobWirePath};
use diogenes_job_proto::{ArchiveJobEnd, JobEvent, JobKind, JobObserver, JobSpec};

use crate::{JobClassLimits, JobHandle, JobHostConfig};
use crate::device::{ANSWERS_WITHIN, DestinationDevice, KnownDevice, destination_of};
use crate::handle::JobLine;
use crate::hosting::{HostedJob, JobHosting, cancelled_before_it_began};

/// How often it is looked whether a waiting job was cancelled, and whether one that asked
/// has waited too long for its answer to count. Nobody wakes the scheduler for either.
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
    job.end(ArchiveJobEnd::not_started(error));
}

/// The thread that hosts a job, from which its observer is called.
fn thread_name(job: JobId) -> String {
    format!("job-{:032x}/control", job.0)
}

#[derive(Debug)]
enum SchedulerMessage {
    Arrived(Box<HostedJob>),
    DeviceFound { arrival: u64, device: KnownDevice },
    Activity { arrival: u64, activity: JobActivity },
    Ended { arrival: u64 },
}

/// Which limits a job counts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobClass {
    /// Somebody is waiting to see an archive.
    Listing,
    Other,
}

impl JobClass {
    fn of(kind: &JobKind) -> Self {
        match kind {
            JobKind::List { .. } => Self::Listing,
            JobKind::Extract { .. } | JobKind::Add { .. } | JobKind::Delete { .. } | JobKind::Test { .. } | JobKind::ProbeBackends => Self::Other,
        }
    }

    fn limits(self, config: &JobHostConfig) -> JobClassLimits {
        match self {
            Self::Listing => config.listings,
            Self::Other => config.other_jobs,
        }
    }
}

/// What a job that has begun is doing, as far as it matters to others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobActivity {
    AtWork,
    Paused,
    AwaitingDecision { since: Instant },
    Stalled,
    /// A listing that has sent everything, of which nobody waits for the rest (0037 item 6).
    ComparingHeaders,
}

impl JobActivity {
    /// As of now.
    fn of(state: &JobState) -> Self {
        match state {
            JobState::Paused { .. } => Self::Paused,
            JobState::AwaitingDecision { .. } => Self::AwaitingDecision { since: Instant::now() },
            JobState::Stalled { .. } => Self::Stalled,
            // One that is told to stop is still busy with it.
            JobState::Queued { .. } | JobState::Planning | JobState::Running | JobState::Cancelling | JobState::Committing | JobState::CleaningUp => Self::AtWork,
        }
    }
}

/// A job that has begun and not ended.
#[derive(Debug)]
struct BegunJob {
    class: JobClass,
    /// Where it writes, if it does.
    device: Option<DestinationDevice>,
    activity: JobActivity,
}

impl BegunJob {
    /// `patience` is [`JobHostConfig::answer_expected_within`].
    fn counts_as_at_work(&self, patience: Duration) -> bool {
        match self.activity {
            JobActivity::AtWork => true,
            JobActivity::Paused | JobActivity::Stalled | JobActivity::ComparingHeaders => false,
            JobActivity::AwaitingDecision { since } => since.elapsed() < patience,
        }
    }

    /// As above, but a silent device is no better for a second writer.
    fn counts_on_its_device(&self, patience: Duration) -> bool {
        self.activity == JobActivity::Stalled || self.counts_as_at_work(patience)
    }
}

/// What a job has while it is hosted: it tells here what it is doing, and when this is dropped it
/// has ended, however it did.
#[derive(Debug)]
pub(crate) struct JobPlace {
    scheduler: Sender<SchedulerMessage>,
    arrival: u64,
    has_listed_everything: bool,
}

impl JobPlace {
    /// Everything that the job says goes by here. Neither it nor what it is told is changed.
    pub(crate) fn hear(&mut self, event: &JobEvent) {
        let activity = match event {
            // Whatever state it says that it is in afterwards: it stalls, too, and goes on.
            _ if self.has_listed_everything => return,
            JobEvent::Listed(_) => {
                self.has_listed_everything = true;
                JobActivity::ComparingHeaders
            }
            JobEvent::StateChanged(state) => JobActivity::of(state),
            _ => return,
        };
        let _ = self.scheduler.send(SchedulerMessage::Activity { arrival: self.arrival, activity });
    }
}

impl Drop for JobPlace {
    fn drop(&mut self) {
        let _ = self.scheduler.send(SchedulerMessage::Ended { arrival: self.arrival });
    }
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
    /// By arrival. All that is counted is counted here, when it is asked.
    begun: BTreeMap<u64, BegunJob>,
}

/// Whether a job that waits may begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MayBegin {
    Yes,
    /// Its device is about to be asked, which takes no time that anybody would notice.
    NotKnown,
    No(JobQueueReason),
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
                begun: BTreeMap::new(),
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
            SchedulerMessage::Activity { arrival, activity } => {
                if let Some(begun) = self.begun.get_mut(&arrival) {
                    begun.activity = activity;
                }
            }
            SchedulerMessage::Ended { arrival } => drop(self.begun.remove(&arrival)),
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
            if self.may_begin(&self.waiting[index]) == MayBegin::Yes {
                let waiting = self.waiting.remove(index);
                self.begin(waiting);
            } else {
                index += 1;
            }
        }
    }

    /// The one place where a limit is asked. If several are in the way, the first is the one that is told
    /// (0034 item 2).
    fn may_begin(&self, waiting: &WaitingJob) -> MayBegin {
        let config = self.hosting.config();
        let class = JobClass::of(&waiting.job.spec().kind);
        let limits = class.limits(config);
        let of_its_class = || self.begun.values().filter(|begun| begun.class == class);
        if is_reached(limits.at_work, of_its_class().filter(|begun| begun.counts_as_at_work(config.answer_expected_within))) {
            return MayBegin::No(JobQueueReason::JobsAtOnce { limit: limits.at_work.get() });
        }
        if is_reached(limits.unfinished, of_its_class()) {
            return MayBegin::No(JobQueueReason::JobsUnfinished { limit: limits.unfinished.get() });
        }
        match &waiting.writes_to {
            WritesTo::Nothing => MayBegin::Yes,
            WritesTo::Unknown { .. } => MayBegin::NotKnown,
            WritesTo::Device(device) if self.is_free(device) => MayBegin::Yes,
            WritesTo::Device(_) => MayBegin::No(JobQueueReason::JobsOnDestinationDevice { limit: config.jobs_on_a_slow_device.get() }),
        }
    }

    fn is_free(&self, KnownDevice { device, seeks }: &KnownDevice) -> bool {
        let config = self.hosting.config();
        if *seeks == JobDeviceAnswer::No && config.believe_fast_devices {
            return true;
        }
        let writes_there = |begun: &&BegunJob| begun.device.as_ref() == Some(device) && begun.counts_on_its_device(config.answer_expected_within);
        !is_reached(config.jobs_on_a_slow_device, self.begun.values().filter(writes_there))
    }

    fn begin(&mut self, WaitingJob { arrival, job, writes_to, .. }: WaitingJob) {
        let device = if let WritesTo::Device(KnownDevice { device, .. }) = writes_to { Some(device) } else { None };
        self.begun.insert(arrival, BegunJob { class: JobClass::of(&job.spec().kind), device, activity: JobActivity::AtWork });
        let place = JobPlace { scheduler: self.own.clone(), arrival, has_listed_everything: false };

        // The job comes back out of here if there is no thread to give it to.
        let job = Arc::new(std::sync::Mutex::new(Some(job)));
        let id = lock(&job).as_ref().expect("just put in").id();
        let spawned = std::thread::Builder::new().name(thread_name(id)).spawn({
            let (job, hosting) = (job.clone(), self.hosting.clone());
            // Whatever goes wrong in there, or if there is no thread at all, `place` is dropped with it: the
            // others are still waiting.
            move || {
                let job = lock(&job).take().expect("nobody else takes it");
                job.host(&hosting, place);
            }
        });
        if let Err(error) = spawned {
            let job = lock(&job).take().expect("its thread never was");
            without_a_thread(job, &error.to_string());
        }
    }

    /// Lets go of those that were cancelled meanwhile, and says to the others what they
    /// wait for, once for each reason.
    fn tell_those_who_wait(&mut self) {
        for mut waiting in std::mem::take(&mut self.waiting) {
            if waiting.job.is_cancelled() {
                waiting.job.tell_while_it_waits(&self.hosting, None);
                waiting.job.end(cancelled_before_it_began());
                continue;
            }
            if let MayBegin::No(reason) = self.may_begin(&waiting)
                && waiting.told != Some(reason)
            {
                waiting.job.tell_while_it_waits(&self.hosting, Some(reason));
                waiting.told = Some(reason);
            }
            self.waiting.push(waiting);
        }
    }
}

fn is_reached<'j>(limit: NonZeroU32, jobs: impl Iterator<Item = &'j BegunJob>) -> bool {
    jobs.count() >= limit.get() as usize
}

fn lock<T>(shared: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use diogenes_archive_model::{BackendChoice, EntrySelection};
    use diogenes_job_model::{JobConflictPolicy, JobEnd, JobProgressSnapshot, JobPromptRoute};
    use diogenes_job_proto::{ArchiveJobEnding, ArchiveJobOutcome, JobEvent, JobKind, JobOnSupervisorLoss, JobPlanOverrides, JobStagingPlan, JobTuning};

    use super::*;

    #[derive(Debug)]
    struct Nobody;

    impl JobObserver for Nobody {
        fn progress(&self, _: &JobProgressSnapshot) {}
        fn event(&self, _: &JobEvent) {}
        fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
    }

    /// How many of three extractions to one device are let go at once, by what it says of
    /// itself. What the machine's own disk says does not come into it.
    fn admitted(seeks: JobDeviceAnswer, change: impl FnOnce(&mut JobHostConfig)) -> u32 {
        // Without a state directory a job ends before it writes anything. Its end arrives as a
        // message, which nobody here takes.
        let mut config = JobHostConfig { state_directory: None, ..JobHostConfig::default() };
        change(&mut config);
        let run = |_: JobSpec, _: &mut dyn diogenes_job_engine::JobLink| -> ArchiveJobOutcome { unreachable!("it has no journal") };
        let (own, _messages) = channel();
        let hosting = Arc::new(JobHosting::new(config, Arc::new(run), false));
        let mut scheduler = JobScheduler { hosting, own, waiting: Vec::new(), arrivals: 0, begun: BTreeMap::new() };
        for id in 0..3 {
            let path = |name: &str| JobWirePath { os: JobWireOsString::from_os_str(Path::new(name).as_os_str()), access_grant: None };
            let spec = JobSpec {
                id: JobId(id),
                kind: JobKind::Extract { archive: path("a.zip"), fingerprint: None, held_to: diogenes_job_proto::JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: path("out") },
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
        scheduler.begun.len() as u32
    }

    /// 0008 §3: "at most 1 per destination device whose seek penalty is `Yes` or `Unknown`".
    #[test]
    fn only_a_device_that_says_it_is_fast_is_written_to_by_several_jobs() {
        use JobDeviceAnswer::{No, Unknown, Yes};
        assert_eq!([Yes, Unknown, No].map(|seeks| admitted(seeks, |_| ())), [1, 1, 3]);
        assert_eq!(admitted(No, |config| config.believe_fast_devices = false), 1);
        assert_eq!(admitted(No, |config| config.other_jobs.at_work = 2.try_into().unwrap()), 2, "and no more than are at work at all");
    }

    const PATIENCE: Duration = Duration::from_secs(30);

    /// 0034 item 3, the table: as at work, and on its device.
    #[test]
    fn what_stands_still_is_not_at_work_and_a_silent_device_is_taken_all_the_same() {
        let now = Instant::now();
        let long_ago = now.checked_sub(PATIENCE).expect("this machine has run for longer");
        for (activity, counts) in [
            (JobActivity::AtWork, (true, true)),
            (JobActivity::Paused, (false, false)),
            (JobActivity::AwaitingDecision { since: now }, (true, true)),
            (JobActivity::AwaitingDecision { since: long_ago }, (false, false)),
            (JobActivity::Stalled, (false, true)),
            (JobActivity::ComparingHeaders, (false, false)),
        ] {
            let job = BegunJob { class: JobClass::Other, device: None, activity };
            assert_eq!((job.counts_as_at_work(PATIENCE), job.counts_on_its_device(PATIENCE)), counts, "{activity:?}");
        }
    }
}
