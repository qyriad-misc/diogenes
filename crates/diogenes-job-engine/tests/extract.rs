//! `Extract` jobs as a host runs them: through `run_job_among`, into the destination that
//! ships. What the pipeline does in every odd case is tested beside it
//! (`src/pipeline/extract/tests/`), and what keeps it inside in `tests/escape.rs`.

mod disk;
#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod shared;
#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod support;
#[path = "../../../tests/corpus/generate/fixtures/zip.rs"]
#[allow(dead_code, reason = "the corpus uses all of it")]
mod zip;

use std::collections::BTreeMap;
use std::path::Path;

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend};
use diogenes_archive_model::EntrySelection;
use diogenes_job_engine::{run_job, run_job_among};
use diogenes_job_model::{JobCommand, JobConflictChoice, JobPrompt, JobPromptAnswer, JobPromptQuestion, JobPromptRoute, JobPromptScope, JobState};
use diogenes_job_proto::{JobCommitReport, JobCommitUnit, JobDiagnostic, JobEvent, JobExecutionPlan, JobKind, JobOutcome, JobSpec, JobStagingPlan};

use disk::Scratch;
use shared::{RecordingLink, backend, chain, corpus, list_spec, listed, wire};
use support::{linked, set};

const STAGING: &str = ".diogenes-staging-00000000000000000123456789abcdef";

/// An entry that fails is skipped, and shows in the outcome: a question that no test
/// expects would otherwise wait for its answer for ever.
fn extract(archive: &ToyArchive, scratch: &Path, mut reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> (JobOutcome, Vec<JobEvent>) {
    let (path, out) = (scratch.join("archive.toy"), scratch.join("out"));
    std::fs::write(&path, archive.to_bytes()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let spec = JobSpec {
        kind: JobKind::Extract { archive: wire(&path), fingerprint: None, selection: EntrySelection::All, destination: wire(&out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        prompts: JobPromptRoute::Interactive,
        ..list_spec(&path, chain([backend("toy")], vec![]))
    };
    let mut link = RecordingLink::replying(|event: &JobEvent| match event {
        JobEvent::PromptRaised(JobPrompt { id, question: JobPromptQuestion::EntryFailed { .. } }) => {
            vec![JobCommand::Answer { prompt: *id, answer: JobPromptAnswer::Dismissed }]
        }
        event => reply(event),
    });
    let outcome = run_job_among(spec, &mut link, &set([linked(ToyArchiveBackend::new("toy"))]));
    (outcome, link.events)
}

/// How many, of a job that left none out.
fn committed(outcome: &JobOutcome) -> u64 {
    let JobOutcome::Completed { committed: JobCommitReport { entries, entries_left_out, .. }, diagnostics } = outcome else { panic!("{outcome:?}") };
    assert_eq!(*entries_left_out, 0, "{diagnostics:?}");
    *entries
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
        assert_eq!(committed(&outcome), 200);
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
        assert_eq!(committed(&outcome), 200);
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

/// A file where the archive has a folder, and a folder where it has a file: neither is
/// replaced, whatever was decided about files, and that is an end and not a question.
#[test]
fn a_file_and_a_folder_are_not_replaced_by_each_other() {
    let scratch = Scratch::new();
    std::fs::create_dir_all(scratch.0.join("out/folder")).unwrap();
    std::fs::write(scratch.0.join("out/folder/kept"), "old").unwrap();
    std::fs::write(scratch.0.join("out/file"), "old").unwrap();
    let archive = ToyArchive::independent().file("folder", "new").file("file/in-it", "new").file("other", "1");
    let (outcome, events) = extract(&archive, &scratch.0, |event| match event {
        JobEvent::PromptRaised(prompt) => {
            let answer = JobPromptAnswer::Conflict { choice: JobConflictChoice::Overwrite, scope: JobPromptScope::AllOfThisKind };
            vec![JobCommand::Answer { prompt: prompt.id, answer }]
        }
        _ => vec![],
    });
    let JobOutcome::Completed { committed, .. } = &outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, committed.entries_left_out), (1, 2));
    let failures = events.iter().filter(|event| matches!(event, JobEvent::PromptRaised(JobPrompt { question: JobPromptQuestion::EntryFailed { .. }, .. })));
    assert_eq!(failures.count(), 0, "trying again would not help: {events:?}");
    let there = files_in(&scratch.0.join("out"));
    assert_eq!(there.into_iter().collect::<Vec<_>>(), [("file", "old"), ("folder/kept", "old"), ("other", "1")].map(|(name, contents)| (name.to_owned(), contents.to_owned())));
}

/// By the backend that ships, and `run_job` itself.
#[test]
fn a_real_zip_is_extracted() {
    let scratch = Scratch::new();
    let (archive, out) = (corpus().join("zip/plain.zip"), scratch.0.join("out"));
    let spec = JobSpec {
        kind: JobKind::Extract { archive: wire(&archive), fingerprint: None, selection: EntrySelection::All, destination: wire(&out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        ..list_spec(&archive, chain([backend("rust-zip")], vec![]))
    };
    let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
    assert!(committed(&run_job(spec, &mut link)) > 0);
    assert!(files_in(&out).values().any(|contents| !contents.is_empty()));
    assert!(!out.join(STAGING).exists());
}

/// 0024 item 4: "that entry fails, and the message has both claims". A person is told that the
/// entry is damaged; both claims are for whoever looks into it.
#[test]
fn what_is_wrong_with_a_damaged_entry_is_in_the_log() {
    let scratch = Scratch::new();
    let (archive, out) = (scratch.0.join("a.zip"), scratch.0.join("out"));
    let truth = zip::Entry::file("a.txt", "contents");
    let entry = zip::Entry { crc32: 0x0123_4567, local_numbers: Some([truth.crc32, 8, 8]), ..truth.clone() };
    std::fs::write(&archive, zip::Zip::of([entry]).bytes()).unwrap();
    let spec = JobSpec {
        kind: JobKind::Extract { archive: wire(&archive), fingerprint: None, selection: EntrySelection::All, destination: wire(&out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        ..list_spec(&archive, chain([backend("rust-zip")], vec![]))
    };
    let outcome = run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]));
    let JobOutcome::Completed { committed, diagnostics } = &outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, committed.entries_left_out), (0, 1));
    let failed = diagnostics.iter().find_map(|note| if let JobDiagnostic::EntryFailed { error, diagnosis, .. } = note { Some((error, diagnosis)) } else { None });
    let (error, diagnosis) = failed.unwrap();
    let (listed, own) = ("01234567".to_owned(), format!("{:08x}", truth.crc32));
    assert!([&listed, &own].iter().all(|claim| diagnosis.as_ref().unwrap().contains(*claim)), "{diagnosis:?}");
    assert!(!error.what.contains(&listed), "{error:?}");
}

/// What no rule for names can mend (0007 amendment 44). It is a remark and not a question: the
/// name is as long the next time. Everything else is extracted.
#[test]
fn an_entry_whose_name_no_disk_takes_is_left_out_without_a_question() {
    let scratch = Scratch::new();
    let too_long = "n".repeat(300);
    let archive = ToyArchive::independent().file(&too_long, "x").file(format!("{too_long}/in-it"), "x").file("fine", "1");
    let (outcome, events) = extract(&archive, &scratch.0, |_| vec![]);
    let JobOutcome::Completed { committed, diagnostics } = &outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, committed.entries_left_out), (1, 2));
    assert!(!events.iter().any(|event| matches!(event, JobEvent::PromptRaised(_))), "{events:?}");
    let said: Vec<&str> = diagnostics.iter().filter_map(|note| if let JobDiagnostic::EntryFailed { error, .. } = note { Some(&*error.what) } else { None }).collect();
    assert!(said.len() == 2 && said.iter().all(|what| what.contains("no file of this name")), "{said:?}");
}

/// What was listed is known by its size, its time and where its directory is. Another archive
/// that somebody has put there since can have the first two.
#[test]
fn an_archive_that_only_looks_like_the_one_that_was_listed_is_not_extracted() {
    let scratch = Scratch::new();
    let (archive, out) = (scratch.0.join("a.zip"), scratch.0.join("out"));
    let put = |data: usize, comment: usize| {
        let zip = zip::Zip { comment: vec![b'c'; comment], ..zip::Zip::of([zip::Entry::file("a.txt", "x".repeat(data))]) };
        std::fs::write(&archive, zip.bytes()).unwrap();
        let file = std::fs::File::options().write(true).open(&archive).unwrap();
        file.set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)).unwrap();
        file.metadata().unwrap().len()
    };
    let len = put(20, 0);
    let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
    let outcome = run_job(list_spec(&archive, chain([backend("rust-zip")], vec![])), &mut link);
    assert!(matches!(outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    let seal = listed(&link.events).unwrap().seal.clone();

    let extract_it = || {
        let spec = JobSpec {
            kind: JobKind::Extract { archive: wire(&archive), fingerprint: Some(seal.archive.clone()), selection: EntrySelection::All, destination: wire(&out) },
            staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
            ..list_spec(&archive, chain([backend("rust-zip")], vec![]))
        };
        run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]))
    };
    assert_eq!(put(10, 10), len);
    let outcome = extract_it();
    assert!(matches!(&outcome, JobOutcome::Failed { error: diogenes_job_proto::JobError::ArchiveChangedSinceListed { .. }, .. }), "{outcome:?}");
    assert!(!out.exists());
    put(20, 0);
    assert_eq!(committed(&extract_it()), 1);
}
