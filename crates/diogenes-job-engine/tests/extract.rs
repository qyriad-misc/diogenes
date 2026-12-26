//! `Extract` jobs as a host runs them: through `run_job_among`, into the destination that
//! ships. What the pipeline does in every odd case is tested beside it
//! (`src/pipeline/extract/tests/`), and what keeps it inside in `tests/escape.rs`.

mod disk;
#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod shared;
#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod support;

use std::collections::BTreeMap;
use std::path::Path;

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend};
use diogenes_archive_model::EntrySelection;
use diogenes_job_engine::run_job_among;
use diogenes_job_model::{JobCommand, JobConflictChoice, JobPromptAnswer, JobPromptRoute, JobPromptScope, JobState};
use diogenes_job_proto::{JobCommitReport, JobCommitUnit, JobEvent, JobExecutionPlan, JobKind, JobOutcome, JobSpec, JobStagingPlan};

use disk::Scratch;
use shared::{RecordingLink, backend, chain, list_spec, wire};
use support::{linked, set};

const STAGING: &str = ".diogenes-staging-00000000000000000123456789abcdef";

fn extract(archive: &ToyArchive, scratch: &Path, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> (JobOutcome, Vec<JobEvent>) {
    let (path, out) = (scratch.join("archive.toy"), scratch.join("out"));
    std::fs::write(&path, archive.to_bytes()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let spec = JobSpec {
        kind: JobKind::Extract { archive: wire(&path), fingerprint: None, selection: EntrySelection::All, destination: wire(&out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        prompts: JobPromptRoute::Interactive,
        ..list_spec(&path, chain([backend("toy")], vec![]))
    };
    let mut link = RecordingLink::replying(reply);
    let outcome = run_job_among(spec, &mut link, &set([linked(ToyArchiveBackend::new("toy"))]));
    (outcome, link.events)
}

fn committed(outcome: &JobOutcome) -> (u64, u64) {
    let JobOutcome::Completed { committed: JobCommitReport { entries, entries_left_out, .. }, .. } = outcome else { panic!("{outcome:?}") };
    (*entries, *entries_left_out)
}

fn plan(events: &[JobEvent]) -> &JobExecutionPlan {
    events.iter().find_map(|event| if let JobEvent::Planned { plan, .. } = event { Some(plan) } else { None }).unwrap()
}

/// Every file below `folder`, by its path with `/`, and its contents.
fn files_in(folder: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        for entry in std::fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(folder).unwrap().to_string_lossy().replace('\\', "/");
                found.insert(name, std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    found
}

#[test]
fn a_folder_is_extracted_whole_and_again_beside_itself() {
    // One that is read in order is not looked through first, so nobody knows that all of it
    // lies in one folder.
    for (fill, unit) in [(ToyArchive::independent as fn() -> ToyArchive, JobCommitUnit::StagedRoot), (ToyArchive::sequential, JobCommitUnit::PerFile)] {
        let scratch = Scratch::new();
        let archive = (0..200).fold(fill(), |archive, number| archive.file(format!("photos/{}/{number}.txt", number % 7), number.to_string()));
        let (outcome, events) = extract(&archive, &scratch.0, |_| vec![]);
        assert_eq!(committed(&outcome), (200, 0));
        assert_eq!(plan(&events).commit, unit);
        let there = files_in(&scratch.0.join("out"));
        assert_eq!((there.len(), there["photos/3/3.txt"].as_str()), (200, "3"));

        // The same once more: each file is in the way of itself.
        let (outcome, events) = extract(&archive, &scratch.0, |event| match event {
            JobEvent::PromptRaised(prompt) => {
                let answer = JobPromptAnswer::Conflict { choice: JobConflictChoice::KeepBoth, scope: JobPromptScope::AllOfThisKind };
                vec![JobCommand::Answer { prompt: prompt.id, answer }]
            }
            _ => vec![],
        });
        assert_eq!(committed(&outcome), (200, 0));
        assert_eq!(plan(&events).commit, JobCommitUnit::PerFile);
        assert_eq!(events.iter().filter(|event| matches!(event, JobEvent::PromptRaised(_))).count(), 1);
        let there = files_in(&scratch.0.join("out"));
        assert_eq!((there.len(), there["photos/3/3 (2).txt"].as_str()), (400, "3"));
        assert!(!scratch.0.join("out").join(STAGING).exists());
    }
}

/// With a question open, so that everything there is to be left behind is there: files with
/// their final names, a file in staging, and folders.
#[test]
fn a_cancelled_extraction_leaves_what_it_said_it_committed() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.0.join("out")).unwrap();
    std::fs::write(scratch.0.join("out/taken"), "old").unwrap();
    let archive = (0..50).fold(ToyArchive::independent().file("taken", "new"), |archive, number| archive.file(format!("d/{number}"), "x"));
    let (outcome, _) = extract(&archive, &scratch.0, |event| match event {
        JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => vec![JobCommand::Cancel],
        _ => vec![],
    });
    let JobOutcome::Cancelled { committed, abandoned, debris } = &outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, abandoned.len(), debris.len()), (50, 0, 0));
    let there = files_in(&scratch.0.join("out"));
    assert_eq!((there.len(), there["taken"].as_str()), (51, "old"));
    assert!(!scratch.0.join("out").join(STAGING).exists());
}
