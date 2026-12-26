//! Where a job runs, why there, and why it might not have started.

use serde::{Deserialize, Serialize};

use crate::{JobId, JobSyscallSite, JobWirePath};

/// Where `run_job` runs (0008 §1.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobIsolation {
    /// A supervised process of its own: a crash or a hang there is not one in
    /// the app. The default on all four platforms. Not a *security* boundary:
    /// it runs with the user's full privilege (0008 §5).
    WorkerProcess,
    /// A thread in the app. It cannot be killed, so a thread stuck in the
    /// kernel leaks until its call returns (0008 §3).
    InProcess,
}

/// Why a job runs where it does (0008 §1.5). Isolation is a recorded choice
/// and not a constant; this is the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobIsolationReason {
    DefaultPolicy,
    CallerOverride,
    /// The worker could not be started and the host's policy was to run the
    /// job in the app rather than refuse it. Never silent: a diagnostic says
    /// so as well.
    WorkerUnavailable { error: JobStartError },
    /// A platform forbids the default, by a rule with a name, such as
    /// "macos-app-sandbox-no-grant-handoff".
    PlatformRule { rule: String },
}

/// Why a job, or the worker for one, did not start.
///
/// Starting does no I/O on the caller's thread, so none of these is returned
/// from `JobHost::start`; they arrive as `JobEnd::NotStarted` (0008 §3), or
/// inside [`JobIsolationReason::WorkerUnavailable`] when the job ran anyway.
///
/// 0008 §2 names `BuildMismatch`. No ruling fixes its fields, or the other
/// variants, which are the failures §1.5, §3 and §5 describe. An `error` is
/// the operating system's own text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStartError {
    /// The two ends said hello with different build ids. They could not be
    /// trusted to understand each other, and are not made to try: there is no
    /// protocol versioning, since the worker ships with the app (0008 §2).
    BuildMismatch { host: String, worker: String },
    /// The operating system would not start the worker program.
    WorkerNotSpawned { program: JobWirePath, error: String },
    /// It started, and went away or said something else before its hello.
    WorkerSaidNoHello { program: JobWirePath, error: String },
    /// The record that makes a job's debris findable could not be written, so
    /// no worker was started that might leave some (0008 §5 G2).
    JournalNotWritten { journal: JobWirePath, error: String },
    /// Too many threads are already stuck on the destination's device for the
    /// app to risk another in-process (0008 §3: four). Names one job that is
    /// stuck there, and in what.
    DestinationDeviceStuck { stuck: JobId, site: JobSyscallSite },
    /// The app that wanted it could not make its specification, so no host was ever asked. It is
    /// nobody's strike: no backend had anything to do with it (0032 item 23).
    NotPrepared { error: String },
}
