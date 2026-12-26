//! What a stage of a job is handed, and the only way it talks to the engine
//! (0008 §3; 0012 C2).

use std::fmt;
use std::fmt::Debug;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diogenes_job_model::{JobPromptAnswer, JobPromptQuestion, JobSyscallSite};
use diogenes_job_proto::JobDiagnostic;

/// The job was cancelled, so stop: return at once, and leave what was staged
/// to the engine (0012 C2). Not a failure; there is nothing to report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobCancelled;

impl fmt::Display for JobCancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the job was cancelled")
    }
}

impl std::error::Error for JobCancelled {}

/// How much a job's stages have done, all of them together (0012 C2). The
/// engine's sampler reads these to make a progress snapshot. They only grow.
#[derive(Debug, Default)]
pub struct JobStageCounters {
    /// Uncompressed payload: written on extract, consumed on add.
    pub bytes: AtomicU64,
    /// Entries whose processing has ended: committed, skipped or failed.
    pub entries: AtomicU64,
    /// Folders made where they are to stay, or where they are committed from with all that is in
    /// them (0036 §1).
    pub folders: AtomicU64,
    /// Files, links and folders of the job's own that it has taken back (0036 §5).
    pub removed: AtomicU64,
}

/// Which [`JobStageControl::entering`] a [`JobStageControl::left`] ends. The
/// control chooses the number and nobody else reads it. No ruling fixes this
/// shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobSyscallToken(pub u64);

/// Which [`JobStageControl::child_started`] a
/// [`JobStageControl::child_reaped`] ends. Not the pid, which the system may
/// reuse. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobChildToken(pub u64);

/// The slow paths of a [`JobStageContext`], implemented by the engine and by
/// the detached double (0012 C2). A backend calls the context and never this.
///
/// Called from any of the job's threads, concurrently, and by the thread the
/// call is about: `entering` and `left` on the thread that makes the system
/// call, which is how the engine knows which thread is stuck.
pub trait JobStageControl: Debug + Send + Sync {
    /// See [`JobStageContext::checkpoint`].
    fn checkpoint(&self) -> Result<(), JobCancelled>;
    /// The calling thread is about to make a call that may never return.
    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken;
    /// It returned. Called once for each token, also while unwinding, so it
    /// must not panic.
    fn left(&self, token: JobSyscallToken);
    /// See [`JobStageContext::ask`].
    fn ask(&self, question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled>;
    /// See [`JobStageContext::note`].
    fn note(&self, diagnostic: JobDiagnostic);
    /// A process that must die when the job is cancelled or its worker dies
    /// (0008 A3). If the job is cancelled already, end it now: the cancel may have
    /// come between the spawning and this.
    fn child_started(&self, pid: u32) -> JobChildToken;
    /// That process was waited for, and its pid may now be anybody's. Called
    /// once for each token, also while unwinding, so it must not panic.
    fn child_reaped(&self, token: JobChildToken);
}

/// The only way a stage talks to the engine; stages share no locks with it
/// (0008 §3). A backend is handed one with every call that can take long.
///
/// Cloning is cheap and gives the same context: an object that works on after
/// the call that made it returned (a session, a writer) keeps a clone.
#[derive(Debug, Clone)]
pub struct JobStageContext {
    counters: Arc<JobStageCounters>,
    control: Arc<dyn JobStageControl>,
}

impl JobStageContext {
    /// The engine is the only caller that is not a test (0012 C2).
    pub fn new(counters: Arc<JobStageCounters>, control: Arc<dyn JobStageControl>) -> Self {
        Self { counters, control }
    }

    /// Never cancels, never stalls, answers every question as dismissed, drops
    /// notes. For a backend's own tests, which must not need the engine (0012
    /// C2). What it is told is lost, so a job must never run on one.
    pub fn detached() -> Self {
        Self::new(Arc::default(), Arc::new(DetachedStageControl))
    }

    /// Asks whether to go on. Call it between chunks (of at most 1 MiB) and
    /// between entries. Blocks while the job is paused, so hold no lock across
    /// it. `Err`: the job is cancelled; return at once (0008 §3).
    pub fn checkpoint(&self) -> Result<(), JobCancelled> {
        self.control.checkpoint()
    }

    /// `n` more bytes of uncompressed payload are done. One atomic addition:
    /// no message, no allocation, so it may be called for every chunk (0008
    /// §3).
    ///
    /// The engine counts, in both directions: what it writes on extract, and on
    /// add what a writer takes from the reader the engine gave it. A backend
    /// never does. A delegate does if its terms say it reports bytes, because the
    /// engine sees none of them (0016 item 9).
    pub fn add_bytes(&self, n: u64) {
        self.counters.bytes.fetch_add(n, Ordering::Relaxed);
    }

    /// One more entry's processing has ended: committed, skipped or failed
    /// (0008 §3). A backend cannot know that, so this is the engine's to call;
    /// a delegate calls it if its terms say it reports entries.
    pub fn add_entry(&self) {
        self.counters.entries.fetch_add(1, Ordering::Relaxed);
    }

    /// One more folder is made where it is to stay (0036 §1). The engine's to call, as it makes them.
    pub fn add_folder(&self) {
        self.counters.folders.fetch_add(1, Ordering::Relaxed);
    }

    /// One more file, link or folder that the job made is gone again, because nothing came
    /// of it or it was only staged (0036 §5). The engine's to call: nobody else removes what
    /// a job made.
    pub fn add_removed(&self) {
        self.counters.removed.fetch_add(1, Ordering::Relaxed);
    }

    /// Marks a call that may never return, for as long as the guard lives
    /// (0008 §3). It is what a stalled job shows the person, and on Windows
    /// what lets the engine interrupt the call.
    ///
    /// Make the call on this thread, and drop the guard on it, as soon as the
    /// call returns: a guard held over computation reports a stall that is not
    /// one.
    pub fn entering(&self, site: JobSyscallSite) -> JobSyscallGuard<'_> {
        JobSyscallGuard { control: &*self.control, token: self.control.entering(site) }
    }

    /// Asks the person, and blocks until there is an answer. `Dismissed` means
    /// nobody chose, and is also what an unattended job gets; do the least
    /// destructive thing (0008 §3).
    ///
    /// Hold no lock and no [`JobSyscallGuard`] across it: a person takes as
    /// long as they take.
    pub fn ask(&self, question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        self.control.ask(question)
    }

    /// Says something the job's caller should know and need not act on: a
    /// fallback, a degraded guarantee (0008 §3). In order, never dropped; so
    /// not once per entry.
    pub fn note(&self, diagnostic: JobDiagnostic) {
        self.control.note(diagnostic);
    }

    /// Names a child process that must die with the job (0008 A3). Call it
    /// straight after spawning; wait for the child, then drop the guard. The
    /// guard deregisters on drop, so a cancel after the child was reaped cannot
    /// signal a reused pid (0012 C2).
    ///
    /// The engine ends the child when the job is cancelled, so waiting for it is
    /// all there is to do; then [`checkpoint`](Self::checkpoint) tells a child
    /// that was ended from one that failed.
    pub fn register_child(&self, pid: u32) -> JobChildGuard<'_> {
        JobChildGuard { control: &*self.control, token: self.control.child_started(pid) }
    }
}

/// This thread is inside a system call that may never return (0008 §3). From
/// [`JobStageContext::entering`]; dropping it says the call returned.
#[derive(Debug)]
#[must_use = "dropping the guard says that the call has returned"]
pub struct JobSyscallGuard<'a> {
    control: &'a dyn JobStageControl,
    token: JobSyscallToken,
}

impl Drop for JobSyscallGuard<'_> {
    fn drop(&mut self) {
        self.control.left(self.token);
    }
}

/// A child process that dies with the job (0012 C2). From
/// [`JobStageContext::register_child`]; drop it after waiting for the child,
/// never before.
#[derive(Debug)]
#[must_use = "dropping the guard says that the child has been waited for"]
pub struct JobChildGuard<'a> {
    control: &'a dyn JobStageControl,
    token: JobChildToken,
}

impl Drop for JobChildGuard<'_> {
    fn drop(&mut self) {
        self.control.child_reaped(self.token);
    }
}

/// The control behind [`JobStageContext::detached`].
#[derive(Debug)]
struct DetachedStageControl;

impl JobStageControl for DetachedStageControl {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        Ok(())
    }

    fn entering(&self, _site: JobSyscallSite) -> JobSyscallToken {
        JobSyscallToken(0)
    }

    fn left(&self, _token: JobSyscallToken) {}

    fn ask(&self, _question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        Ok(JobPromptAnswer::Dismissed)
    }

    fn note(&self, _diagnostic: JobDiagnostic) {}

    fn child_started(&self, _pid: u32) -> JobChildToken {
        JobChildToken(0)
    }

    fn child_reaped(&self, _token: JobChildToken) {}
}
