//! What the shipped backends cannot be brought to do yet, done by a script under both
//! hosts: ask for a password, die, and open what another called damaged.
//!
//! No backend that a worker links reads what is encrypted (roadmap package M6.B brings one),
//! and a backend made for tests cannot be linked into one here: `diogenes-job-host` may not depend
//! on `diogenes-archive` (0013), its tests included. How the engine asks and what it does with
//! the answer is tested beside it, with such a backend
//! (`diogenes-job-engine/src/pipeline/extract/tests/asking.rs`). What is left for this is
//! that the question and the answer pass through either host unchanged.
//!
//! The third is there to be seen in the app, which `cargo xtask verify` starts with this
//! worker for it: until M6.B only one backend opens anything, so nothing that one calls malformed
//! is ever opened (0031 "Deferred", 3). There the real engine lists the archive, and
//! what is told of it is that somebody had called it damaged.
//!
//! Included by `tests/equivalence.rs`, which runs it in its own process, and by
//! `tests/scripted/worker.rs`, which runs it with the real worker's code.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use diogenes_archive_model::{ArchiveAnomaly, ArchiveOwnHeaders, BackendCandidate, BackendId};
use diogenes_job_model::{
    JobAccount, JobAccountCause, JobAccountFate, JobAccountItem, JobAccountPart, JobCommand, JobCommitReport, JobFailure, JobItemLabel, JobPassword,
    JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobState, JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath,
};
use diogenes_job_proto::{ArchiveJobFindings, ArchiveJobOutcome, JobDiagnostic, JobEvent, JobKind, JobSpec};

use super::{JobLink, the_real_engine};

/// With what an encoding is likeliest to lose.
pub const PASSWORD: &str = "sésame\0 öffne \u{1f980}\r\n";

/// The script is the archive's name.
pub const ASKS: &str = "asks for a password";
pub const DIES: &str = "dies";
pub const OPENS_LENIENTLY: &str = "opened-leniently.zip";
/// The real engine lists it, stalls after `Listed`, goes on, and compares headers until it is told to resume or
/// to stop, as on a share that is slow.
pub const COMPARES_SLOWLY: &str = "compares-slowly.zip";

pub fn run(spec: JobSpec, link: &mut dyn JobLink) -> ArchiveJobOutcome {
    let JobKind::List { archive, .. } = &spec.kind else { panic!("{spec:?}") };
    let archive = archive.os.to_string_lossy();
    let script = Path::new(&archive).file_name().unwrap().to_str().unwrap();
    if script == OPENS_LENIENTLY {
        return the_real_engine::run_job(spec.clone(), &mut LenientLink(link));
    }
    if script == COMPARES_SLOWLY {
        return the_real_engine::run_job(spec.clone(), &mut SlowLink(link));
    }

    link.emit(JobEvent::Diagnostic(JobDiagnostic::BackendAttempting { candidate: BackendCandidate::Backend(BackendId(script.to_owned())) }));
    link.emit(JobEvent::StateChanged(JobState::Running));
    let outcome = match script {
        ASKS => ask(link),
        DIES => panic!("one entry too many"),
        other => panic!("there is no script called {other}"),
    };
    link.emit(JobEvent::Finished(outcome.clone()));
    outcome
}

fn found_nothing() -> ArchiveJobFindings {
    ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared }
}

fn ask(link: &mut dyn JobLink) -> ArchiveJobOutcome {
    for attempt in 1.. {
        let prompt = JobPromptId(attempt.into());
        let question = JobPromptQuestion::Password { for_entry: Some(JobItemLabel("folder/låst".to_owned())), attempt };
        link.emit(JobEvent::PromptRaised(JobPrompt { id: prompt, question }));
        link.emit(JobEvent::StateChanged(JobState::AwaitingDecision { prompts: vec![prompt] }));

        let answer = loop {
            match link.poll() {
                Some(JobCommand::Answer { prompt: answered, answer }) if answered == prompt => break answer,
                Some(JobCommand::Cancel) => {
                    link.emit(JobEvent::PromptWithdrawn(prompt));
                    return ArchiveJobOutcome::cancelled(JobCommitReport::default(), vec![], vec![], found_nothing());
                }
                _ => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        link.emit(JobEvent::StateChanged(JobState::Running));
        match answer {
            JobPromptAnswer::Password { password: JobPassword(password), .. } if password == PASSWORD => {
                return ArchiveJobOutcome::completed(JobCommitReport { entries: 1, ..Default::default() }, Default::default(), vec![], found_nothing());
            }
            JobPromptAnswer::Password { .. } => {}
            _ => {
                let failed = JobDiagnostic::MoreEntriesNotNamed { count: 1 };
                link.emit(JobEvent::Diagnostic(failed.clone()));
                return ArchiveJobOutcome::completed(JobCommitReport { entries_left_out: 1, ..Default::default() }, of_every_kind(), vec![failed], found_nothing());
            }
        }
    }
    unreachable!("somebody answers")
}

/// The locked entry, and beside it what no shipped backend meets on every system: a thing that is there,
/// under a name that no text is.
fn of_every_kind() -> JobAccount {
    let because = JobFailure { what: "It is locked.".to_owned(), to: None, remedy: Some("Give its password.".to_owned()), way_past: None };
    let part = |cause, count, fate| JobAccountPart { cause, count, named: vec![JobAccountItem { item: JobItemLabel("a\u{fffd}\0".to_owned()), fate }] };
    JobAccount::of(vec![
        part(JobAccountCause::RenamedByRule, u64::MAX, JobAccountFate::NowAt(JobWireOsString::Windows(vec![0xd800]))),
        part(JobAccountCause::FoldersMerged, 1, JobAccountFate::NowAt(JobWireOsString::Unix(vec![0xff]))),
        part(JobAccountCause::NeedsPassword, 1, JobAccountFate::NotThere(because)),
    ])
}

/// Passes everything on, and stands still when everything is listed.
struct SlowLink<'l>(&'l mut dyn JobLink);

impl fmt::Debug for SlowLink<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlowLink")
    }
}

impl JobLink for SlowLink<'_> {
    fn emit(&mut self, event: JobEvent) {
        let has_everything = matches!(event, JobEvent::Listed(_));
        self.0.emit(event);
        if has_everything {
            let site = JobSyscallSite { call: JobSyscall::Read, path: JobWirePath { os: JobWireOsString::from_os_str("the share".as_ref()), access_grant: None } };
            self.0.emit(JobEvent::StateChanged(JobState::Stalled { site, stalled_for: Duration::from_secs(5) }));
            self.0.emit(JobEvent::StateChanged(JobState::Running));
            while !matches!(self.0.poll(), Some(JobCommand::Resume | JobCommand::Cancel)) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    fn poll(&mut self) -> Option<JobCommand> {
        self.0.poll()
    }
}

/// Passes everything on, and says besides that an earlier candidate had called the archive
/// malformed, as the engine does when one has.
struct LenientLink<'l>(&'l mut dyn JobLink);

impl fmt::Debug for LenientLink<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LenientLink")
    }
}

impl JobLink for LenientLink<'_> {
    fn emit(&mut self, mut event: JobEvent) {
        if let JobEvent::Planned { resolution, .. } = &mut event {
            let refused_by = BackendCandidate::Backend(BackendId("stricter".to_owned()));
            let text = "its directory is cut off".to_owned();
            resolution.facts.as_mut().expect("it lists").anomalies.push(ArchiveAnomaly::OpenedLeniently { refused_by, text });
        }
        self.0.emit(event);
    }

    fn poll(&mut self) -> Option<JobCommand> {
        self.0.poll()
    }
}
