//! What the shipped backends cannot be brought to do yet, done by a script under both
//! hosts: ask for a password, and die.
//!
//! No backend that a worker links reads what is encrypted (roadmap package M6.B brings one),
//! and a backend made for tests cannot be linked into one here: `diogenes-job-host` may not depend
//! on `diogenes-archive` (0013), its tests included. How the engine asks and what it does with
//! the answer is tested beside it, with such a backend
//! (`diogenes-job-engine/src/pipeline/extract/tests/asking.rs`). What is left for this is
//! that the question and the answer pass through either host unchanged.
//!
//! Included by `tests/equivalence.rs`, which runs it in its own process, and by
//! `tests/scripted/worker.rs`, which runs it with the real worker's code.

use std::path::Path;
use std::time::Duration;

use diogenes_archive_model::{BackendCandidate, BackendId};
use diogenes_job_model::{JobCommand, JobItemLabel, JobPassword, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobState};
use diogenes_job_proto::{JobCommitReport, JobDiagnostic, JobEvent, JobKind, JobOutcome, JobSpec};

use super::JobLink;

/// With what an encoding is likeliest to lose.
pub const PASSWORD: &str = "sésame\0 öffne \u{1f980}\r\n";

/// The script is the archive's name.
pub const ASKS: &str = "asks for a password";
pub const DIES: &str = "dies";

pub fn run(spec: JobSpec, link: &mut dyn JobLink) -> JobOutcome {
    let JobKind::List { archive, .. } = &spec.kind else { panic!("{spec:?}") };
    let archive = archive.os.to_string_lossy();
    let script = Path::new(&archive).file_name().unwrap().to_str().unwrap();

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

fn ask(link: &mut dyn JobLink) -> JobOutcome {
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
                    return JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: vec![], debris: vec![] };
                }
                _ => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        link.emit(JobEvent::StateChanged(JobState::Running));
        match answer {
            JobPromptAnswer::Password { password: JobPassword(password), .. } if password == PASSWORD => {
                return JobOutcome::Completed { committed: JobCommitReport { entries: 1, ..Default::default() }, diagnostics: vec![] };
            }
            JobPromptAnswer::Password { .. } => {}
            _ => {
                let failed = JobDiagnostic::MoreEntriesNotNamed { count: 1 };
                link.emit(JobEvent::Diagnostic(failed.clone()));
                return JobOutcome::Completed { committed: JobCommitReport { entries_left_out: 1, ..Default::default() }, diagnostics: vec![failed] };
            }
        }
    }
    unreachable!("somebody answers")
}
