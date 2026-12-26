//! For tests that run a `List` job, under either host: specifications and
//! transcripts.
//!
//! `diogenes-job-host`'s tests include this file by its path, so it names nothing
//! of `diogenes-archive`, which that crate may not depend on (0013).

mod transcript;

use std::collections::VecDeque;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use diogenes_archive_model::{
    ArchiveListing, ArchiveOpenOptions, BackendCandidate, BackendChoice, BackendExclusion, BackendId, BackendRule, BackendRuleId, BackendRuleOrigin, BackendRuleScope,
};
use diogenes_job_engine::JobLink;
use diogenes_job_model::{JobCommand, JobConflictPolicy, JobId, JobPromptRoute, JobWireOsString, JobWirePath};
use diogenes_job_proto::{JobDiagnostic, JobEvent, JobKind, JobOnSupervisorLoss, JobSpec, JobStagingPlan, JobTuning};

pub use transcript::{check_transcript, comparable};

pub fn backend(id: &str) -> BackendCandidate {
    BackendCandidate::Backend(BackendId(id.to_owned()))
}

/// One rule for every format.
pub fn chain(order: impl IntoIterator<Item = BackendCandidate>, exclusions: Vec<BackendExclusion>) -> BackendChoice {
    let rule = BackendRule {
        id: BackendRuleId("test.any.list".to_owned()),
        when: BackendRuleScope::default(),
        order: order.into_iter().collect(),
        because: "the test says so".to_owned(),
        origin: BackendRuleOrigin::ShippedDefault,
    };
    BackendChoice::Chain { rules: vec![rule], exclusions }
}

pub fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

/// Nobody to ask, and no patience: a cancel is given up on after 200 ms.
pub fn list_spec(archive: &Path, backend: BackendChoice) -> JobSpec {
    JobSpec {
        id: JobId(0x0123_4567_89ab_cdef),
        kind: JobKind::List { archive: wire(archive), options: ArchiveOpenOptions::default() },
        backend,
        plan_overrides: Default::default(),
        staging: JobStagingPlan { directories: vec![] },
        conflicts: JobConflictPolicy::Ask,
        prompts: JobPromptRoute::Unattended,
        isolation: None,
        on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
        tuning: JobTuning { cancel_grace: Duration::from_millis(200), ..JobTuning::default() },
    }
}

pub fn corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus")
}

/// A name of its own in the temporary directory. What is there is deleted when
/// this is dropped, also by a failing test.
#[derive(Debug)]
pub struct TemporaryFile(pub PathBuf);

impl TemporaryFile {
    pub fn named(ending: &str) -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        Self(std::env::temp_dir().join(format!("diogenes-job-{}-{count}-{ending}", std::process::id())))
    }

    pub fn holding(bytes: &[u8]) -> Self {
        let file = Self::named("archive.toy");
        std::fs::write(&file.0, bytes).unwrap();
        file
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Keeps every event, and gives the commands that `reply` answers an event with.
pub struct RecordingLink<F> {
    pub events: Vec<JobEvent>,
    commands: VecDeque<JobCommand>,
    reply: F,
}

impl<F: FnMut(&JobEvent) -> Vec<JobCommand>> RecordingLink<F> {
    pub fn replying(reply: F) -> Self {
        Self { events: Vec::new(), commands: VecDeque::new(), reply }
    }
}

impl<F> fmt::Debug for RecordingLink<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordingLink").field("events", &self.events).field("commands", &self.commands).finish_non_exhaustive()
    }
}

impl<F: FnMut(&JobEvent) -> Vec<JobCommand>> JobLink for RecordingLink<F> {
    fn emit(&mut self, event: JobEvent) {
        self.commands.extend((self.reply)(&event));
        self.events.push(event);
    }

    fn poll(&mut self) -> Option<JobCommand> {
        self.commands.pop_front()
    }
}

/// What a listing had when it had sent every entry. `None`: it did not get there.
pub fn listed(events: &[JobEvent]) -> Option<&ArchiveListing> {
    events.iter().find_map(|event| if let JobEvent::Listed(listing) = event { Some(listing) } else { None })
}

/// Whose code was called, in order.
pub fn attempted(events: &[JobEvent]) -> Vec<BackendCandidate> {
    let attempted = events.iter().filter_map(|event| match event {
        JobEvent::Diagnostic(JobDiagnostic::BackendAttempting { candidate }) => Some(candidate.clone()),
        _ => None,
    });
    attempted.collect()
}
