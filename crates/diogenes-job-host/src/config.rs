//! What a caller can choose about how jobs are hosted.

use std::ffi::OsString;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::time::Duration;

use diogenes_job_model::{JobIsolation, JobIsolationReason};

/// The limits and policies of a host (0008 §1.5; 0034; 0016 item 6).
///
/// **The limits decide whether a job may begin.** One that has begun is never made to wait for a
/// place again: "Resume" and an answer take effect at once, even if that makes one too many for
/// a while. While a job stands still it is not at work, so it keeps nobody else from beginning by
/// that:
///
/// | The job | is at work | keeps its device | is unfinished |
/// |---|---|---|---|
/// | is paused | no | no | yes |
/// | waits for an answer | for [`answer_expected_within`](Self::answer_expected_within) | as long | yes |
/// | is stalled | no | yes: a silent device is no better for a second writer | yes |
/// | is a listing that has everything and compares headers | no | it writes to none | yes |
/// | does anything else | yes | yes | yes |
///
/// Every field is a default with its reason, and none is a ceiling. A caller changes
/// the ones it knows better about:
///
/// ```
/// use std::num::NonZeroU32;
/// use diogenes_job_host::{JobClassLimits, JobHostConfig, WorkerProcessJobHost};
///
/// let other_jobs = JobClassLimits { at_work: NonZeroU32::new(8).unwrap(), unfinished: NonZeroU32::new(16).unwrap() };
/// let host = WorkerProcessJobHost::with(JobHostConfig { other_jobs, ..JobHostConfig::default() });
/// ```
#[derive(Debug, Clone)]
pub struct JobHostConfig {
    /// Where jobs run whose specification does not say.
    pub isolation: JobIsolationPolicy,

    /// What to do when a job should have a process and there can be none.
    pub on_worker_unavailable: JobWorkerUnavailablePolicy,

    /// Where the worker program is.
    pub worker: JobWorkerLocation,

    /// How many jobs may list an archive. No job of another kind counts here, so to open an archive
    /// never waits for an extraction. 4 at work, for the reason of `other_jobs`, and 32 unfinished: one that
    /// stands still is a small process on a share that does not answer, and whoever opens many such
    /// archives still wants to see the one on their own disk.
    pub listings: JobClassLimits,

    /// How many jobs of every other kind there may be: they extract, add, delete, test or probe. The others wait
    /// in the order they came, and say so.
    ///
    /// 4 at work (0008 §3). A job uses several threads of its own, so a few already keep a disk
    /// and a processor busy, and each further one is a process, its memory and a share
    /// of everybody's speed. One gesture can ask for hundreds. 8 unfinished: what stands still may go on
    /// all at once, so that is also the most that can ever be at work, and the most questions that one
    /// gesture can put.
    pub other_jobs: JobClassLimits,

    /// Jobs that write to one device at the same time, if it seeks slowly or does not
    /// say. 1 (0008 §3): two that write to one spinning disk take longer than one after
    /// the other. It is asked when a job begins; two that somebody told to go on both do.
    ///
    /// Which devices say so, on which systems, is in `docs/research/device-facts.md`. A
    /// network share does not, and few virtual disks do.
    pub jobs_on_a_slow_device: NonZeroU32,

    /// Whether [`jobs_on_a_slow_device`](Self::jobs_on_a_slow_device) is only for those that
    /// are slow or do not say. For whoever knows better than a device that calls itself
    /// fast: a disk behind a controller that hides what it is. Then `false`, and it is for
    /// every one.
    pub believe_fast_devices: bool,

    /// How long a job that waits for an answer still counts as at work, from its last question. 30 s: somebody
    /// may be reading, and the next question is milliseconds behind. If it is too long, another
    /// job begins a little later. If it is too short, one begins under somebody who is comparing two
    /// files, and both then write to one disk until one is done.
    pub answer_expected_within: Duration,

    /// Threads of jobs in this process that may be stuck in a system call before another
    /// job is refused that would go where nothing answers. 4 (0008 §3): each is a thread
    /// and its stack until the device comes back, which may be never. A worker takes its
    /// stuck threads with it, so this is about jobs in this process only.
    pub stuck_threads_in_process: u32,

    /// How long after a cancelled job should have given up on its own threads
    /// (`JobTuning::cancel_grace`) its process is ended. 2 s (0008 §3, rung 4). While it is
    /// cleaning up both are counted from the last thing that was heard of it (0036 §5).
    pub kill_after: Duration,

    /// How long a worker may take to say who it is. 10 s, where 2 ms are usual: the first
    /// start of a program can wait for a virus scanner to read it, or for a disk to spin up,
    /// and giving up means running the job where a crash is the app's.
    pub hello_within: Duration,

    /// How long to wait for a dead job's staging to be removed before its end is told
    /// without that. 30 s: a few hundred thousand files take some seconds on a local disk,
    /// and a device that does not answer in this time may never. What is left then is in
    /// `JobEnd`, and in the journal.
    pub clean_within: Duration,

    /// Where the journals of jobs that write are kept, in `jobs/`. By default this
    /// app's own place for what it must remember and nobody reads:
    ///
    /// - Linux: `$XDG_STATE_HOME/diogenes`, or `~/.local/state/diogenes` (XDG Base
    ///   Directory Specification 0.8). A Flatpak sets the variable.
    /// - macOS: `~/Library/Application Support/Diogenes`.
    /// - Windows: `%LOCALAPPDATA%\Diogenes`. Local, since what a journal names is on
    ///   this machine.
    ///
    /// `None` if the system does not say where a home is. Then no job that writes is
    /// started, since nothing could clean up after it.
    pub state_directory: Option<PathBuf>,

    /// What this app says it is when it greets a worker. The default is right for every
    /// app; a test says otherwise to be refused.
    pub build_id: String,
}

/// How many jobs of one class there may be before no further one begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobClassLimits {
    /// Those at work. What it bounds is everybody's speed.
    pub at_work: NonZeroU32,
    /// Those that have begun and not ended, standing still or not. What it bounds is processes,
    /// open files and what is staged.
    pub unfinished: NonZeroU32,
}

impl Default for JobHostConfig {
    fn default() -> Self {
        Self {
            isolation: JobIsolationPolicy::here(),
            on_worker_unavailable: JobWorkerUnavailablePolicy::default(),
            worker: JobWorkerLocation::default(),
            listings: const { JobClassLimits { at_work: NonZeroU32::new(4).unwrap(), unfinished: NonZeroU32::new(32).unwrap() } },
            other_jobs: const { JobClassLimits { at_work: NonZeroU32::new(4).unwrap(), unfinished: NonZeroU32::new(8).unwrap() } },
            jobs_on_a_slow_device: NonZeroU32::MIN,
            believe_fast_devices: true,
            answer_expected_within: Duration::from_secs(30),
            stuck_threads_in_process: 4,
            kill_after: Duration::from_secs(2),
            hello_within: Duration::from_secs(10),
            clean_within: Duration::from_secs(30),
            state_directory: default_state_directory(),
            build_id: crate::shared::BUILD_ID.to_owned(),
        }
    }
}

/// Where a job runs if its specification leaves it open (0008 §1.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobIsolationPolicy {
    /// The default on all four platforms.
    WorkerProcess,
    /// `rule`: the name of what forbids the worker here, if something does.
    InProcess { rule: Option<String> },
}

impl JobIsolationPolicy {
    /// `WorkerProcess`, except in a sandboxed macOS app: a child has the app's static
    /// rights alone and none of those that a file dialog gave it, and handing them over is
    /// not tried yet (0008 Deferred 1, which gives the rule its name).
    pub fn here() -> Self {
        // macOS sets it in an app that has a container. It is documented nowhere, and a child
        // may lack it or have its parent's, so a build that is made for the sandbox should say
        // so in `JobHostConfig::isolation` and not leave it to this.
        if cfg!(target_os = "macos") && std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some() {
            Self::InProcess { rule: Some("macos-app-sandbox-no-grant-handoff".to_owned()) }
        } else {
            Self::WorkerProcess
        }
    }

    pub(crate) fn decide(&self, asked_for: Option<JobIsolation>) -> (JobIsolation, JobIsolationReason) {
        match (asked_for, self) {
            (Some(isolation), _) => (isolation, JobIsolationReason::CallerOverride),
            (None, Self::WorkerProcess) => (JobIsolation::WorkerProcess, JobIsolationReason::DefaultPolicy),
            (None, Self::InProcess { rule: None }) => (JobIsolation::InProcess, JobIsolationReason::DefaultPolicy),
            (None, Self::InProcess { rule: Some(rule) }) => (JobIsolation::InProcess, JobIsolationReason::PlatformRule { rule: rule.clone() }),
        }
    }
}

/// What to do with a job whose worker cannot be started, or is of another build
/// (0008 §1.5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum JobWorkerUnavailablePolicy {
    /// Run it in this process, where a crash in a backend is the app's, and say so. The
    /// default: a person whose worker is missing, or was replaced by an update while the
    /// app ran, still gets their files.
    #[default]
    InProcessWithDiagnostic,
    /// End it as `JobEnd::NotStarted`: for whom a crash is worse than a refusal.
    Refuse,
}

/// How the worker program is found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum JobWorkerLocation {
    /// `DIOGENES_JOB_WORKER` if it is set, for development. Otherwise where the build
    /// says that it is installed, relative to the running program (0009 D7.6).
    #[default]
    BesideThisProgram,
    At(PathBuf),
}

/// From the directory of the app to that of the worker, as `cargo xtask stage` lays
/// them out. A bare `cargo build` says nothing, and leaves them side by side.
const FROM_APP_TO_WORKER: Option<&str> = option_env!("DIOGENES_FROM_APP_TO_WORKER");

impl JobWorkerLocation {
    /// Looks at the environment and asks where this program is; whether there is a worker
    /// is found out by starting it.
    pub(crate) fn find(&self) -> Result<PathBuf, String> {
        match self {
            Self::At(path) => Ok(path.clone()),
            Self::BesideThisProgram => {
                let program = std::env::current_exe().map_err(|error| format!("this program cannot find out where it is: {error}"))?;
                find_beside(program, std::env::var_os("DIOGENES_JOB_WORKER"), FROM_APP_TO_WORKER.unwrap_or(""))
            }
        }
    }
}

fn find_beside(program: PathBuf, instead: Option<OsString>, from_app_to_worker: &str) -> Result<PathBuf, String> {
    // Set to nothing is not set.
    if let Some(instead) = instead.filter(|instead| !instead.is_empty()) {
        return Ok(PathBuf::from(instead));
    }
    // macOS gives the path the program was started by, which may be a link from
    // somewhere else. Linux gives the file's own. Windows would give a form of it in which
    // `..` is not understood.
    let program = if cfg!(target_os = "macos") { program.canonicalize().unwrap_or(program) } else { program };
    let beside = program.parent().ok_or_else(|| format!("“{}” is in no directory", program.display()))?;
    Ok(beside.join(from_app_to_worker).join(format!("diogenes-job{}", std::env::consts::EXE_SUFFIX)))
}

fn default_state_directory() -> Option<PathBuf> {
    let absolute = |variable| std::env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute());
    if cfg!(windows) {
        absolute("LOCALAPPDATA").map(|local| local.join("Diogenes"))
    } else if cfg!(target_os = "macos") {
        home().map(|home| home.join("Library/Application Support/Diogenes"))
    } else {
        // "If an implementation encounters a relative path in any of these variables it
        // should consider the path invalid and ignore it."
        absolute("XDG_STATE_HOME").or_else(|| home().map(|home| home.join(".local/state"))).map(|state| state.join("diogenes"))
    }
}

fn home() -> Option<PathBuf> {
    std::env::home_dir().filter(|home| home.is_absolute())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn found(program: &str, instead: Option<&str>, from_app_to_worker: &str) -> PathBuf {
        find_beside(program.into(), instead.map(OsString::from), from_app_to_worker).unwrap()
    }

    #[test]
    fn the_worker_is_where_the_build_installs_it_and_a_developer_may_say_otherwise() {
        let worker = format!("diogenes-job{}", std::env::consts::EXE_SUFFIX);
        assert_eq!(found("/opt/target/debug/archiver-gnome", None, ""), Path::new("/opt/target/debug").join(&worker));
        assert_eq!(found("/usr/bin/diogenes", None, "../libexec"), Path::new("/usr/bin/../libexec").join(&worker));
        // As Linux says it of a program that an update has replaced.
        assert_eq!(found("/usr/bin/diogenes (deleted)", None, "../lib/libexec"), Path::new("/usr/bin/../lib/libexec").join(&worker));
        assert_eq!(found("/usr/bin/diogenes", Some("/tmp/worker"), "../libexec"), Path::new("/tmp/worker"));
        assert_eq!(found("/usr/bin/diogenes", Some(""), ""), Path::new("/usr/bin").join(&worker));
    }

    #[test]
    fn a_job_says_where_it_runs_before_the_policy_does_and_a_rule_is_named() {
        let sandboxed = JobIsolationPolicy::InProcess { rule: Some("a-rule".to_owned()) };
        assert_eq!(sandboxed.decide(None), (JobIsolation::InProcess, JobIsolationReason::PlatformRule { rule: "a-rule".to_owned() }));
        assert_eq!(sandboxed.decide(Some(JobIsolation::WorkerProcess)), (JobIsolation::WorkerProcess, JobIsolationReason::CallerOverride));
        assert_eq!(JobIsolationPolicy::WorkerProcess.decide(None), (JobIsolation::WorkerProcess, JobIsolationReason::DefaultPolicy));
    }

    #[test]
    fn the_numbers_are_the_ruling_s() {
        let config = JobHostConfig::default();
        let limits = |limits: JobClassLimits| (limits.at_work.get(), limits.unfinished.get());
        assert_eq!((limits(config.listings), limits(config.other_jobs)), ((4, 32), (4, 8)));
        assert_eq!((config.jobs_on_a_slow_device.get(), config.stuck_threads_in_process), (1, 4));
        assert_eq!(config.answer_expected_within, Duration::from_secs(30));
        assert_eq!(config.kill_after, Duration::from_secs(2));
        assert_eq!(config.on_worker_unavailable, JobWorkerUnavailablePolicy::InProcessWithDiagnostic);
        assert!(config.state_directory.is_some_and(|directory| directory.is_absolute()), "this machine has a home");
    }
}
