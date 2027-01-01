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
use std::time::Duration;

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend};
use diogenes_archive_model::{ArchiveOwnHeaders, BackendChoice, EntryPredicate, EntryRef, EntrySelection, JobArchiveFingerprint, OwnHeaderComparisonEnd};
use diogenes_job_engine::{resolved_place, run_job, run_job_among};
use diogenes_job_model::{
    JobCommand, JobCommitReport, JobConflictChoice, JobEnd, JobInPlace, JobOutcome, JobPrompt, JobPromptAnswer, JobPromptQuestion, JobPromptRoute, JobPromptScope,
    JobState, JobWireOsString,
};
use diogenes_job_proto::{ArchiveJobOutcome, JobArchiveHold, JobCommitUnit, JobDiagnostic, JobError, JobEvent, JobExecutionPlan, JobKind, JobPipelineShape, JobSpec, JobStagingPlan};

use disk::Scratch;
use shared::{RecordingLink, backend, chain, corpus, list_spec, listed, wire};
use support::{linked, set};

const STAGING: &str = ".diogenes-staging-00000000000000000123456789abcdef";

/// An entry that fails is skipped, and shows in the outcome: a question that no test
/// expects would otherwise wait for its answer for ever.
fn extract(archive: &ToyArchive, scratch: &Path, mut reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> (ArchiveJobOutcome, Vec<JobEvent>) {
    let (path, out) = (scratch.join("archive.toy"), scratch.join("out"));
    std::fs::write(&path, archive.to_bytes()).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let mut spec = JobSpec {
        kind: JobKind::Extract { archive: wire(&path), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(&out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        prompts: JobPromptRoute::Interactive,
        ..list_spec(&path, chain([backend("toy")], vec![]))
    };
    // Nothing here never comes back, and a hosted runner's disk can take half a second for one call.
    spec.tuning.cancel_grace = Duration::from_secs(60);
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
fn committed(outcome: &ArchiveJobOutcome) -> u64 {
    let JobOutcome::Completed { committed: JobCommitReport { entries, entries_left_out, .. }, .. } = &outcome.outcome else { panic!("{outcome:?}") };
    assert_eq!(*entries_left_out, 0, "{:?}", outcome.archive.diagnostics);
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
    let JobOutcome::Cancelled { committed, abandoned, debris } = &outcome.outcome else { panic!("{outcome:?}") };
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
    let JobOutcome::Completed { committed, .. } = &outcome.outcome else { panic!("{outcome:?}") };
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
        kind: JobKind::Extract { archive: wire(&archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(&out) },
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
        kind: JobKind::Extract { archive: wire(&archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(&out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        ..list_spec(&archive, chain([backend("rust-zip")], vec![]))
    };
    let outcome = run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]));
    let JobOutcome::Completed { committed, .. } = &outcome.outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, committed.entries_left_out), (0, 1));
    let failed = outcome.archive.diagnostics.iter().find_map(|note| if let JobDiagnostic::EntryFailed { error, diagnosis, .. } = note { Some((error, diagnosis)) } else { None });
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
    let JobOutcome::Completed { committed, .. } = &outcome.outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, committed.entries_left_out), (1, 2));
    assert!(!events.iter().any(|event| matches!(event, JobEvent::PromptRaised(_))), "{events:?}");
    let said: Vec<&str> = outcome.archive.diagnostics.iter().filter_map(|note| if let JobDiagnostic::EntryFailed { error, .. } = note { Some(&*error.what) } else { None }).collect();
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
    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    let seal = listed(&link.events).unwrap().seal.clone();

    let extract_it = || {
        let spec = JobSpec {
            kind: JobKind::Extract { archive: wire(&archive), fingerprint: Some(seal.archive.clone()), held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(&out) },
            staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
            ..list_spec(&archive, chain([backend("rust-zip")], vec![]))
        };
        run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]))
    };
    assert_eq!(put(10, 10), len);
    let outcome = extract_it();
    assert!(matches!(outcome.archive.error, Some(JobError::ArchiveChangedSinceListed { .. })), "{outcome:?}");
    assert!(!out.exists());
    put(20, 0);
    assert_eq!(committed(&extract_it()), 1);
}

/// 0068 section 5. The window shows one archive, and by the time the job begins the name that it was asked for by leads to another.
/// Without a seal nothing else would notice; with one, the archive would be said to have been changed, which it has not been.
#[test]
fn a_job_whose_archive_leads_elsewhere_by_now_reads_nothing_of_it() {
    let scratch = Scratch::new();
    let (shown, other, latest, out) = (scratch.0.join("old.zip"), scratch.0.join("new.zip"), scratch.0.join("latest.zip"), scratch.0.join("out"));
    std::fs::write(&shown, zip::Zip::of([zip::Entry::file("a", "shown")]).bytes()).unwrap();
    std::fs::write(&other, zip::Zip::of([zip::Entry::file("a", "not what was shown")]).bytes()).unwrap();
    let point_to = |file: &Path| {
        let _ = std::fs::remove_file(&latest);
        link(file, &latest)
    };
    if !point_to(&shown) {
        return;
    }

    let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
    run_job(list_spec(&latest, chain([backend("rust-zip")], vec![])), &mut link);
    let seal = listed(&link.events).unwrap().seal.clone();
    let place = JobArchiveHold::To(JobWireOsString::from_os_str(resolved_place(&latest).unwrap().as_os_str()));

    let extract_it = |archive: &Path, fingerprint: Option<JobArchiveFingerprint>, held_to: JobArchiveHold| {
        let _ = std::fs::remove_dir_all(&out);
        let spec = JobSpec {
            kind: JobKind::Extract { archive: wire(archive), fingerprint, held_to, selection: EntrySelection::All, destination: wire(&out) },
            staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
            ..list_spec(archive, chain([backend("rust-zip")], vec![]))
        };
        run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]))
    };
    let degraded = |outcome: &ArchiveJobOutcome| -> Vec<String> {
        let said = outcome.archive.diagnostics.iter();
        said.filter_map(|said| if let JobDiagnostic::GuaranteeDegraded { because } = said { Some(because.clone()) } else { None }).filter(|because| because.contains("still the one")).collect()
    };

    // It has not moved: by either name, the archive that is shown.
    for archive in [&latest, &shown] {
        let outcome = extract_it(archive, Some(seal.archive.clone()), place.clone());
        assert_eq!((committed(&outcome), &files_in(&out)["a"][..], degraded(&outcome)), (1, "shown", vec![]));
    }

    point_to(&other);
    for fingerprint in [None, Some(seal.archive.clone())] {
        let outcome = extract_it(&latest, fingerprint, place.clone());
        let Some(JobError::ArchiveLeadsElsewhere { archive, held_to, found }) = &outcome.archive.error else { panic!("{outcome:?}") };
        assert_eq!((archive, JobArchiveHold::To(held_to.clone())), (&wire(&latest), place.clone()));
        assert_eq!(*found, JobWireOsString::from_os_str(resolved_place(&other).unwrap().as_os_str()));
        assert!(!out.exists(), "nothing is in the destination, nor is that made");
        assert_eq!(JobEnd::Reported(outcome.outcome.clone()).in_place(), Some(JobInPlace::default()), "and nothing is said of what might be there");
    }

    // Of a job that belongs to no document, the link is followed, and nobody is told of a promise that was not made.
    let outcome = extract_it(&latest, None, JobArchiveHold::NoDocument);
    assert_eq!((committed(&outcome), &files_in(&out)["a"][..], degraded(&outcome)), (1, "not what was shown", vec![]));

    // It belongs to one, and where that is could not be found out: it goes on, and says so once.
    let outcome = extract_it(&latest, None, JobArchiveHold::PlaceNotFound { because: "the disk did not say in time".to_owned() });
    assert_eq!(committed(&outcome), 1);
    assert_eq!(degraded(&outcome), ["whether the archive is still the one that is open could not be found out: the disk did not say in time"]);
    // What was listed is the guard then.
    let outcome = extract_it(&latest, Some(seal.archive.clone()), JobArchiveHold::PlaceNotFound { because: "as above".to_owned() });
    assert!(matches!(outcome.archive.error, Some(JobError::ArchiveChangedSinceListed { .. })), "{outcome:?}");

    // Another file at the same place is the archive, changed.
    point_to(&shown);
    std::fs::rename(&other, &shown).unwrap();
    let outcome = extract_it(&latest, Some(seal.archive.clone()), place.clone());
    assert!(matches!(outcome.archive.error, Some(JobError::ArchiveChangedSinceListed { .. })), "{outcome:?}");
    assert!(!out.exists());

    // And one that is gone is what it was before anybody was held to anything.
    std::fs::remove_file(&latest).unwrap();
    let outcome = extract_it(&latest, None, place);
    assert!(matches!(outcome.archive.error, Some(JobError::ArchiveNotOpened { .. })), "{outcome:?}");
}

/// `false`: this Windows lets nobody but an administrator make one.
fn link(to: &Path, at: &Path) -> bool {
    match disk::link_to(to, at, false) {
        Err(error) if cfg!(windows) && error.raw_os_error() == Some(1314) => {
            disk::observed(&format!("no link could be made here, so no job was held to where one led: {error}"));
            false
        }
        made => {
            made.unwrap();
            true
        }
    }
}

/// 0037 "Identity never needed the header": each way to change an archive that keeps its size and
/// its time, between its listing and an extraction from it. What the job is told of the archive, and
/// what of each entry, catches all that the place of the data caught.
#[test]
fn an_archive_that_was_changed_behind_its_size_and_time_gives_nothing_that_was_not_listed() {
    let scratch = Scratch::new();
    let (archive, out) = (scratch.0.join("a.zip"), scratch.0.join("out"));
    let put = |bytes: &[u8]| {
        std::fs::write(&archive, bytes).unwrap();
        let file = std::fs::File::options().write(true).open(&archive).unwrap();
        file.set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)).unwrap();
    };
    // Of one length each, so that everything stays where it is.
    let three = |order: [&str; 3]| zip::Zip::of(order.map(|name| zip::Entry::file(name, format!("the text of {name}"))));
    let as_listed = three(["a.txt", "b.txt", "c.txt"]).bytes();
    put(&as_listed);
    let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
    run_job(list_spec(&archive, chain([backend("rust-zip")], vec![])), &mut link);
    let seal = listed(&link.events).unwrap().seal.clone();
    let records = link.events.iter().filter_map(|event| if let JobEvent::Entries(batch) = event { Some(batch) } else { None }).flatten();
    let wanted: Vec<EntryRef> = records.map(|record| EntryRef { ordinal: record.ordinal, check: record.check.clone() }).take(2).collect();

    let extract_them = |bytes: &[u8]| {
        put(bytes);
        let _ = std::fs::remove_dir_all(&out);
        let spec = JobSpec {
            kind: JobKind::Extract { archive: wire(&archive), fingerprint: Some(seal.archive.clone()), held_to: JobArchiveHold::NoDocument, selection: EntrySelection::Refs(wanted.clone()), destination: wire(&out) },
            staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
            ..list_spec(&archive, BackendChoice::Pinned { seal: seal.clone(), hand_off: None, exclusions: vec![] })
        };
        let outcome = run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]));
        (outcome, if out.exists() { files_in(&out) } else { BTreeMap::new() })
    };
    let text = |name: &str| (name.to_owned(), format!("the text of {name}"));
    let (outcome, files) = extract_them(&as_listed);
    assert_eq!((committed(&outcome), files), (2, [text("a.txt"), text("b.txt")].into()));

    let changed = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = as_listed.clone();
        change(&mut bytes);
        assert_eq!(bytes.len(), as_listed.len());
        bytes
    };
    let second = |signature: &[u8]| as_listed.windows(4).enumerate().filter(|(_, four)| *four == signature).nth(1).unwrap().0;
    let (second_header, second_record) = (second(b"PK\x03\x04"), second(b"PK\x01\x02"));

    // In the directory, or by where that says that an entry is. The job ends before it makes anything.
    let mut in_other_places = three(["a.txt", "c.txt", "b.txt"]);
    in_other_places.directory = vec![0, 2, 1];
    for (what, bytes) in [
        ("two entries have changed places, and the directory follows them", in_other_places.bytes()),
        ("the directory leads to another entry's header", changed(&|bytes| bytes[second_record + 42] ^= 1)),
        ("another name", changed(&|bytes| bytes[second_record + 46] = b'x')),
        ("another size", changed(&|bytes| bytes[second_record + 24] ^= 1)),
        ("another checksum", changed(&|bytes| bytes[second_record + 16] ^= 1)),
        ("another order", three(["b.txt", "a.txt", "c.txt"]).bytes()),
    ] {
        let (outcome, files) = extract_them(&bytes);
        assert!(matches!(outcome.archive.error, Some(JobError::ListingNoLongerMatches { .. })), "{what}: {outcome:?}");
        assert_eq!(files, BTreeMap::new(), "{what}");
    }

    // The last entry is shorter, and so the directory is elsewhere. Those that are wanted are the
    // same; whoever wants everything is told (`an_archive_that_only_looks_like_the_one_…`).
    let mut shorter = three(["a.txt", "b.txt", "c.txt"]);
    shorter.entries[2] = zip::Entry::file("c.txt", "the text of c.");
    shorter.comment = b"123".to_vec();
    let (outcome, files) = extract_them(&shorter.bytes());
    assert_eq!((committed(&outcome), files), (2, [text("a.txt"), text("b.txt")].into()));

    // Only the entry's own header, or its data. The directory says what it said, so the entry is the
    // one that was wanted; what comes of it is what was listed, or nothing.
    for (what, change) in [
        ("the data lies one byte further on", (&|bytes: &mut Vec<u8>| bytes[second_header + 26] += 1) as &dyn Fn(&mut Vec<u8>)),
        ("and further on by an extra field", &|bytes| bytes[second_header + 28] += 4),
        ("there is no header", &|bytes| bytes[second_header] = 0),
        ("other data", &|bytes| bytes[second_header + 30 + 5] ^= 1),
    ] {
        let (outcome, files) = extract_them(&changed(change));
        let JobOutcome::Completed { committed, .. } = &outcome.outcome else { panic!("{what}: {outcome:?}") };
        assert_eq!((committed.entries, committed.entries_left_out), (1, 1), "{what}");
        assert_eq!(files, [text("a.txt")].into(), "{what}");
    }
}

/// 0037 item 5: what a job says of the own headers is of those whose data it read, however many
/// threads read them; and it says so whether or not anybody has listed the archive, or compared
/// them before.
#[test]
fn a_job_compares_the_own_headers_of_what_it_reads() {
    let scratch = Scratch::new();
    let (archive, out) = (scratch.0.join("a.zip"), scratch.0.join("out"));
    // Every third has another name in front of its data. One is a folder, which has none.
    let entries: Vec<_> = (0..60)
        .map(|number| {
            let name = format!("{number:02}.txt");
            let local_name = (number % 3 == 0).then(|| format!("{number:02}.exe").into_bytes());
            zip::Entry { local_name, ..zip::Entry::file(name.as_str(), "x".repeat(number)) }
        })
        .chain([zip::Entry { local_name: Some(b"bolder/".to_vec()), ..zip::Entry::file("folder/", "") }])
        .collect();
    std::fs::write(&archive, zip::Zip::of(entries).bytes()).unwrap();
    for shape in [JobPipelineShape::PerEntryFanOut { workers: 4, closers: 0 }, JobPipelineShape::SequentialDecode { writers: 2 }] {
        for (selection, name) in [(EntrySelection::All, 20), (EntrySelection::Predicate(EntryPredicate { globs: vec!["0*".to_owned()] }), 4)] {
            let _ = std::fs::remove_dir_all(&out);
            let mut spec = JobSpec {
                kind: JobKind::Extract { archive: wire(&archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: selection.clone(), destination: wire(&out) },
                staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
                ..list_spec(&archive, chain([backend("rust-zip")], vec![]))
            };
            spec.plan_overrides.shape = Some(shape);
            let outcome = run_job(spec, &mut RecordingLink::replying(|_: &JobEvent| vec![]));
            let JobOutcome::Completed { committed, .. } = &outcome.outcome else { panic!("{outcome:?}") };
            let ArchiveOwnHeaders::Compared { entries, disagree, end: OwnHeaderComparisonEnd::Finished } = &outcome.archive.own_headers else { panic!("{outcome:?}") };
            // In one pass every entry comes by, wanted or not, up to the last that is.
            let read = if selection == EntrySelection::All { 60 } else { 10 };
            assert_eq!((*entries, disagree.name), (read, name), "{shape:?}, {selection:?}");
            assert_eq!(committed.entries_left_out, 0, "an own header's word is not taken");
        }
    }
}
