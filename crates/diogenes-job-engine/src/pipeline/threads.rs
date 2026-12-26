//! Who works on a job, and what each thread is doing right now.
//!
//! Three questions are asked of this, all by the control thread: is anything moving
//! (a stall), is anybody at work or do all wait for an answer (whether the job is
//! parked), and who has not come back (who is given up on).

use std::cell::RefCell;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use diogenes_archive::JobSyscallToken;
use diogenes_job_model::JobSyscallSite;
use diogenes_job_proto::JobAbandonedWorker;

use crate::cancel::SyscallInterrupter;

/// All threads of one job but the control thread.
///
/// Marking a system call happens several times for each of a million files, on
/// every thread at once. So each thread has a lock of its own, which nobody but the
/// control thread ever wants as well, fifty times a second.
#[derive(Debug)]
pub(crate) struct JobThreads {
    /// Tells the jobs of one process apart, for a thread that remembers which
    /// record is its own.
    job: u64,
    threads: Mutex<Vec<Arc<JobThread>>>,
    /// The calls of threads that have ended.
    past_calls: AtomicU64,
}

/// One thread, as the others see it.
#[derive(Debug)]
struct JobThread {
    name: String,
    /// Started by the engine for this job, so that the job is at work while this one
    /// is. A thread that a backend started for itself is known only by the calls it
    /// marks.
    is_a_stage: bool,
    interrupter: SyscallInterrupter,
    state: Mutex<JobThreadState>,
}

#[derive(Debug, Default)]
struct JobThreadState {
    /// Innermost last.
    inside: Vec<(JobSyscallToken, InsideSyscall)>,
    /// Entered or left.
    calls: u64,
    /// Waiting for another thread, or for a person. More than one if one wait is
    /// inside another.
    waiting: u32,
    last_site: Option<JobSyscallSite>,
}

/// A thread inside a call that may never return.
#[derive(Debug, Clone)]
pub(crate) struct InsideSyscall {
    pub(crate) site: JobSyscallSite,
    since: Instant,
}

impl InsideSyscall {
    pub(crate) fn elapsed(&self) -> Duration {
        self.since.elapsed()
    }
}

thread_local! {
    /// Which record is this thread's, of the last job it worked on.
    static THIS_THREAD: RefCell<Option<(u64, Arc<JobThread>)>> = const { RefCell::new(None) };
}

impl JobThreads {
    pub(crate) fn new() -> Self {
        static JOBS: AtomicU64 = AtomicU64::new(0);
        Self { job: JOBS.fetch_add(1, Ordering::Relaxed), threads: Mutex::default(), past_calls: AtomicU64::new(0) }
    }

    /// The calling thread works on this job until the guard is dropped.
    pub(crate) fn at_work(&self) -> JobThreadAtWork<'_> {
        JobThreadAtWork { threads: self, thread: self.enrol(true) }
    }

    pub(crate) fn entering(&self, site: JobSyscallSite) -> JobSyscallToken {
        let thread = self.this_thread();
        let mut state = thread.state();
        state.calls += 1;
        let token = JobSyscallToken(state.calls);
        state.inside.push((token, InsideSyscall { site, since: Instant::now() }));
        token
    }

    /// On the thread that entered, as `JobStageControl` has it.
    pub(crate) fn left(&self, token: JobSyscallToken) {
        let thread = self.this_thread();
        let mut state = thread.state();
        state.calls += 1;
        if let Some(index) = state.inside.iter().rposition(|(inside, _)| *inside == token) {
            let (_, call) = state.inside.remove(index);
            state.last_site = Some(call.site);
        }
    }

    /// The calling thread can do nothing until another does something, or a person.
    pub(crate) fn waiting(&self) -> JobThreadWaiting {
        let thread = self.this_thread();
        thread.state().waiting += 1;
        JobThreadWaiting { thread }
    }

    /// Differs from the last time if a system call was entered or left since.
    pub(crate) fn calls(&self) -> u64 {
        // The list first: a thread that ends in between is then counted twice, which
        // is a difference and true. The other way round it could go missing.
        let present: u64 = self.list().iter().map(|thread| thread.state().calls).sum();
        present + self.past_calls.load(Ordering::Relaxed)
    }

    /// Every thread inside a system call, longest first.
    pub(crate) fn inside(&self) -> Vec<InsideSyscall> {
        let mut inside: Vec<InsideSyscall> =
            self.list().iter().filter_map(|thread| thread.state().inside.last().map(|(_, call)| call.clone())).collect();
        inside.sort_by_key(|call| call.since);
        inside
    }

    /// Whether there is one that waits for nobody.
    pub(crate) fn any_busy(&self) -> bool {
        self.list().iter().any(|thread| {
            let state = thread.state();
            !state.inside.is_empty() || (thread.is_a_stage && state.waiting == 0)
        })
    }

    pub(crate) fn how_many_stages(&self) -> usize {
        self.list().iter().filter(|thread| thread.is_a_stage).count()
    }

    /// Rung 2: whoever has been in one call for at least that long.
    pub(crate) fn interrupt_calls_older_than(&self, age: Duration) {
        for thread in self.list().iter() {
            // Under its lock, so that it is still in that call as far as anybody can
            // know. If the call returns meanwhile, the next one is ended, of a job
            // that is being cancelled.
            let state = thread.state();
            if state.inside.last().is_some_and(|(_, call)| call.elapsed() >= age) {
                thread.interrupter.interrupt();
            }
        }
    }

    /// Rung 3: who has not come back, longest first. Those that only wait for one of
    /// them are not named: they are not where the trouble is, and end with it.
    ///
    /// `elsewhere`: what to name for a thread that never marked any call, and since
    /// when to say it has been away.
    pub(crate) fn abandoned(&self, elsewhere: &JobSyscallSite, for_: Duration) -> Vec<JobAbandonedWorker> {
        let mut abandoned: Vec<JobAbandonedWorker> = Vec::new();
        for thread in self.list().iter() {
            let state = thread.state();
            let (site, for_) = match state.inside.last() {
                Some((_, call)) => (call.site.clone(), call.elapsed()),
                None if thread.is_a_stage && state.waiting == 0 => (state.last_site.clone().unwrap_or_else(|| elsewhere.clone()), for_),
                None => continue,
            };
            abandoned.push(JobAbandonedWorker { thread: thread.name.clone(), site, for_ });
        }
        abandoned.sort_by_key(|worker| std::cmp::Reverse(worker.for_));
        abandoned
    }

    fn list(&self) -> MutexGuard<'_, Vec<Arc<JobThread>>> {
        self.threads.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn enrol(&self, is_a_stage: bool) -> Arc<JobThread> {
        let thread = Arc::new(JobThread {
            name: std::thread::current().name().unwrap_or("a thread without a name").to_owned(),
            is_a_stage,
            interrupter: SyscallInterrupter::of_this_thread(),
            state: Mutex::default(),
        });
        self.list().push(thread.clone());
        THIS_THREAD.set(Some((self.job, thread.clone())));
        thread
    }

    fn this_thread(&self) -> Arc<JobThread> {
        let known = THIS_THREAD.with_borrow(|known| known.as_ref().filter(|(job, _)| *job == self.job).map(|(_, thread)| thread.clone()));
        known.unwrap_or_else(|| self.enrol(false))
    }
}

impl JobThread {
    /// A panic elsewhere does not spoil what is in here: no method leaves it half
    /// changed. And `left` must not panic.
    fn state(&self) -> MutexGuard<'_, JobThreadState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// From [`JobThreads::at_work`].
#[must_use = "dropping it says that the thread has ended"]
pub(crate) struct JobThreadAtWork<'t> {
    threads: &'t JobThreads,
    thread: Arc<JobThread>,
}

impl fmt::Debug for JobThreadAtWork<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobThreadAtWork").field("thread", &self.thread.name).finish_non_exhaustive()
    }
}

impl Drop for JobThreadAtWork<'_> {
    fn drop(&mut self) {
        let mut threads = self.threads.list();
        threads.retain(|thread| !Arc::ptr_eq(thread, &self.thread));
        self.threads.past_calls.fetch_add(self.thread.state().calls, Ordering::Relaxed);
    }
}

/// From [`JobThreads::waiting`].
#[derive(Debug)]
#[must_use = "dropping it says that the wait is over"]
pub(crate) struct JobThreadWaiting {
    thread: Arc<JobThread>,
}

impl Drop for JobThreadWaiting {
    fn drop(&mut self) {
        self.thread.state().waiting -= 1;
    }
}
