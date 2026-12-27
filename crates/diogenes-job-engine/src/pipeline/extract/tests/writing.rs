//! That everything arrives, by the threads the plan says.

use std::collections::BTreeSet;
use std::sync::Barrier;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use diogenes_archive::testing::ToyArchive;
use diogenes_archive_model::{ArchiveReported, EntryIndependence, EntryKind, EntryOrdinalRange, EntryPredicate};
use diogenes_job_model::{JobAmount, JobTotal};
use diogenes_job_proto::JobOutcome;

use super::super::*;
use super::support::*;

fn many(archive: ToyArchive, count: usize) -> ToyArchive {
    (0..count).fold(archive, |archive, number| archive.file(format!("f{number}"), format!("contents of {number}")))
}

fn assert_all_there(ran: &Ran, count: usize) {
    let tree = ran.tree();
    assert_eq!(tree.len(), count);
    for number in 0..count {
        assert_eq!(tree[&format!("f{number}")], format!("contents of {number}"));
    }
    assert_eq!(ran.counts(), (count as u64, 0));
}

/// Four files are being made at the same moment, which only four threads can do.
#[test]
fn entries_that_do_not_depend_on_each_other_are_extracted_by_several_threads_at_once() {
    let together = Barrier::new(4);
    let met = AtomicU32::new(0);
    let setting = Setting::new(&many(ToyArchive::independent(), 200)).places(|places| {
        places.interfering(move |what, _, _, _| {
            if what == "create" && met.fetch_add(1, Ordering::Relaxed) < 4 {
                together.wait();
            }
            None
        })
    });
    let ran = setting.run();

    assert_all_there(&ran, 200);
    assert_eq!(ran.plan().shape, JobPipelineShape::PerEntryFanOut { workers: 4, closers: 0 });
    assert!(ran.plan().reasons.iter().any(|reason| reason.0.contains("4 cores")), "{:?}", ran.plan().reasons);
    let threads: BTreeSet<String> = ran.places.made_by.lock().unwrap().values().cloned().collect();
    assert_eq!(threads, ["write-1", "write-2", "write-3", "write-4"].map(str::to_owned).into());
}

/// What reads it can only go from start to end, so nobody else reads.
#[test]
fn an_archive_read_in_order_has_one_decoder_and_several_writers() {
    let ran = Setting::new(&many(ToyArchive::sequential(), 200)).run();
    assert_all_there(&ran, 200);
    assert_eq!(ran.plan().shape, JobPipelineShape::SequentialDecode { writers: 4 });
    assert!(ran.plan().reasons.iter().any(|reason| reason.0.contains("one decoder")), "{:?}", ran.plan().reasons);
    // Nobody knew how many there would be, and in the end somebody does.
    let last = ran.last_progress();
    assert_eq!(last.entries, JobAmount { done: 200, total: JobTotal::Known(200) });
}

/// A solid 7z: it has an index, and reading by it would decode everything again for each
/// entry.
#[test]
fn an_archive_that_is_solid_is_read_in_order_though_it_has_an_index() {
    let archive = many(ToyArchive::independent(), 50).link("l", "f1").file("f1", "again").folder("d");
    let backend = AlteredBackend { independence: Some(EntryIndependence::SolidBlocks), ..AlteredBackend::new() };
    let mut setting = Setting::new(&archive).through(backend).unattended();
    setting.request.conflicts = JobConflictPolicy::KeepBoth;
    let ran = setting.run();
    assert_eq!(ran.plan().shape, JobPipelineShape::SequentialDecode { writers: 4 });
    let tree = ran.tree();
    assert_eq!((tree["f1"].as_str(), tree["f1 (2)"].as_str(), tree["l"].as_str(), tree.len()), ("contents of 1", "again", "-> f1", 53));
    assert_eq!(ran.counts(), (53, 0));
}

#[test]
fn a_caller_who_knows_better_gets_the_threads_they_ask_for() {
    let mut setting = Setting::new(&many(ToyArchive::independent(), 100));
    setting.request.plan_overrides.shape = Some(JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 });
    let ran = setting.run();
    assert_all_there(&ran, 100);
    assert!(ran.places.made_by.lock().unwrap().values().all(|thread| thread == "write-1"));
}

/// Large entries go one after another, by a decoder and a writer of their own, and not
/// among the small ones.
#[test]
fn large_entries_take_the_stream_lane() {
    let large = "0123456789".repeat(100_000);
    for workers in [1, 4] {
        let archive = many(ToyArchive::independent(), 20).file("large1", &large).file("large2", &large).file("exact", &large[..500_000]);
        let mut setting = Setting::new(&archive);
        setting.request.plan_overrides = JobPlanOverrides {
            stream_threshold: Some(500_000),
            chunk: Some(1000),
            depth: Some(3),
            shape: Some(JobPipelineShape::PerEntryFanOut { workers, closers: 0 }),
            ..Default::default()
        };
        let ran = setting.run();
        assert_eq!(ran.counts(), (23, 0));
        assert_eq!((&ran.tree()["large1"], &ran.tree()["large2"]), (&large, &large));
        let lane = format!("write-{}", workers + 1);
        assert_eq!([ran.made_by("large1"), ran.made_by("large2"), ran.made_by("exact")], [lane.clone(), lane.clone(), lane.clone()]);
        assert_ne!(ran.made_by("f3"), lane);
    }
}

#[test]
fn a_lane_of_one_chunk_does_not_wait_for_itself() {
    for archive in [ToyArchive::independent(), ToyArchive::sequential()] {
        let mut setting = Setting::new(&archive.file("a", "0123456789".repeat(50)).file("b", "").file("c", "end"));
        setting.request.plan_overrides = JobPlanOverrides { stream_threshold: Some(0), chunk: Some(7), depth: Some(1), ..Default::default() };
        let ran = setting.run();
        assert_eq!(ran.tree(), files([("a", &"0123456789".repeat(50)), ("b", ""), ("c", "end")]));
    }
}

/// On Windows closing is where a scanner's time goes (0008 §4, "Close pool").
#[test]
fn where_closing_is_slow_others_close() {
    let mut setting = Setting::new(&many(ToyArchive::independent(), 300)).places(|places| {
        places.interfering(|what, _, path, _| {
            let thread = std::thread::current();
            // The rename follows the close, on the same thread.
            assert_eq!(what == "commit", thread.name().unwrap().contains("/close-"), "{what} {path:?} on {thread:?}");
            None
        })
    });
    setting.request.machine.closing_is_slow = true;
    let ran = setting.run();
    assert_all_there(&ran, 300);
    assert_eq!(ran.plan().shape, JobPipelineShape::PerEntryFanOut { workers: 4, closers: 8 });
}

// ---- staging ---------------------------------------------------------------------

#[test]
fn one_new_folder_appears_all_at_once() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    let archive = ToyArchive::independent().file("top/a", "1").folder("top/empty").file("top/deep/b", "2").link("top/l", "deep/b").file("top/a", "again");
    let seen_early = Arc::new(AtomicBool::new(false));
    let mut setting = Setting::new(&archive);
    let (top, seen) = (setting.out().join("top"), seen_early.clone());
    setting = setting.places(|places| {
        places.interfering(move |what, _, _, _| {
            // By the time that the job cleans up it has its name.
            seen.fetch_or(what != "remove" && top.exists(), Ordering::Relaxed);
            None
        })
    });
    setting.request.conflicts = JobConflictPolicy::KeepBoth;
    let ran = setting.run();

    assert_eq!(ran.plan().commit, JobCommitUnit::StagedRoot);
    assert!(!seen_early.load(Ordering::Relaxed));
    assert_eq!(ran.tree(), files([("top/a", "1"), ("top/a (2)", "again"), ("top/deep/b", "2"), ("top/empty/", ""), ("top/l", "-> deep/b")]));
    assert_eq!(ran.counts(), (5, 0));
    assert_eq!(ran.states(), [&JobState::Planning, &JobState::Running, &JobState::Committing, &JobState::CleaningUp]);
}

#[test]
fn into_what_is_there_each_file_goes_by_itself() {
    let cases = [
        // The folder is there.
        Setting::new(&ToyArchive::independent().file("top/a", "1")).put("top/other", "x"),
        // It lies beside something.
        Setting::new(&ToyArchive::independent().file("top/a", "1").file("b", "2")),
        // It is a file and not a folder.
        Setting::new(&ToyArchive::independent().file("a", "1")),
    ];
    for setting in cases {
        let ran = setting.run();
        assert_eq!(ran.plan().commit, JobCommitUnit::PerFile);
        assert_eq!(ran.counts().1, 0);
        assert!(!ran.tree().keys().any(|name| name.contains("diogenes")), "{:?}", ran.tree());
    }
}

/// Somebody makes the folder while the job runs. Nothing of theirs is touched, and
/// nothing of the job's is thrown away.
#[test]
fn a_folder_whose_name_was_taken_meanwhile_gets_another() {
    let mut setting = Setting::new(&ToyArchive::independent().file("top/a", "1")).unattended();
    let top = setting.out().join("top");
    setting = setting.places(|places| {
        places.interfering(move |what, _, _, _| {
            if what == "create" {
                std::fs::create_dir(&top).unwrap();
                std::fs::write(top.join("theirs"), "x").unwrap();
            }
            None
        })
    });
    let ran = setting.run();
    assert_eq!(ran.tree(), files([("top/theirs", "x"), ("top (2)/a", "1")]));
    assert!(ran.diagnostics().iter().any(|note| matches!(note, JobDiagnostic::DestinationNameChanged { name, .. } if name.to_string_lossy() == "top (2)")));
}

/// 0008 §5 G4. An archive read in order has no second chance at an entry, so there the
/// question waits before it is read.
#[test]
fn where_nothing_can_be_staged_files_are_written_in_place_and_that_is_said() {
    use diogenes_job_model::{JobPromptAnswer, JobPromptScope::ThisOne};
    let fill = |archive: ToyArchive| archive.file("a", "new").file("b", "new").file("c", "new").file("d", "4").link("e", "a").link("f", "a");
    for archive in [fill(ToyArchive::independent()), fill(ToyArchive::sequential())] {
        let mut setting = Setting::new(&archive).put("a", "old").put("b", "old").put("c", "old").put("f", "old");
        setting = setting.places(|mut places| {
            places.facts.can_stage = false;
            places
        });
        let ran = setting.run_replying(|event| {
            let JobEvent::PromptRaised(prompt) = event else { return vec![] };
            let diogenes_job_model::JobPromptQuestion::Conflict { incoming, .. } = &prompt.question else { panic!("{prompt:?}") };
            assert_eq!(incoming.path, None, "it is nowhere yet");
            let choice = match incoming.label.0.as_str() {
                "a" => JobConflictChoice::Skip,
                "b" => JobConflictChoice::Overwrite,
                _ => JobConflictChoice::KeepBoth,
            };
            vec![answered(prompt.id, JobPromptAnswer::Conflict { choice, scope: ThisOne })]
        });
        assert_eq!(ran.plan().commit, JobCommitUnit::InPlaceBestEffort);
        assert_eq!(ran.tree(), files([("a", "old"), ("b", "new"), ("c", "old"), ("c (2)", "new"), ("d", "4"), ("e", "-> a"), ("f", "old"), ("f (2)", "-> a")]));
        assert_eq!(ran.counts(), (5, 1));
        assert!(ran.diagnostics().iter().any(|note| matches!(note, JobDiagnostic::GuaranteeDegraded { .. })));
    }
}

// ---- which entries ---------------------------------------------------------------

fn record_of(archive: &ToyArchive) -> Vec<EntryRecord> {
    use diogenes_archive::testing::{ToyArchiveBackend, ToyArchiveSource};
    use diogenes_archive::{ArchiveBackend as _, JobStageContext};
    let cx = JobStageContext::detached();
    let mut session = ToyArchiveBackend::new("toy").open(&ToyArchiveSource::new(archive.to_bytes()), &Default::default(), &cx).unwrap();
    let mut records = Vec::new();
    let mut keep = |record| {
        records.push(record);
        ControlFlow::Continue(())
    };
    session.list(&mut keep, &cx).unwrap();
    records
}

fn reference(record: &EntryRecord) -> EntryRef {
    EntryRef { ordinal: record.ordinal, check: record.check.clone() }
}

#[test]
fn only_the_entries_that_were_chosen_are_extracted() {
    let fill = |archive: ToyArchive| archive.file("a/1", "1").file("a/2", "2").file("b/3", "3").file("b/c/4", "4").locked_file("z", "z", "secret");
    for archive in [fill(ToyArchive::independent()), fill(ToyArchive::sequential())] {
        let records = record_of(&archive);
        let refs = |numbers: &[usize]| EntrySelection::Refs(numbers.iter().map(|number| reference(&records[*number])).collect());
        let range = |first: usize, last: usize| EntryOrdinalRange { first: reference(&records[first]), last: reference(&records[last]) };
        let cases: [(EntrySelection, &[&str]); 5] = [
            (refs(&[3, 0, 3]), &["a/1", "b/c/4"]),
            (EntrySelection::OrdinalRanges(vec![range(1, 2), range(2, 3)]), &["a/2", "b/3", "b/c/4"]),
            (EntrySelection::Predicate(EntryPredicate { globs: vec!["b/*".to_owned(), "a/2".to_owned()] }), &["a/2", "b/3"]),
            (EntrySelection::Predicate(EntryPredicate { globs: vec!["b/**".to_owned()] }), &["b/3", "b/c/4"]),
            (refs(&[]), &[]),
        ];
        for (selection, expected) in cases {
            let mut setting = Setting::new(&archive);
            setting.request.selection = selection.clone();
            let ran = setting.run();
            assert_eq!(ran.tree().into_keys().collect::<Vec<_>>(), expected, "{selection:?}");
            // Nobody is asked for a password for an entry nobody wants.
            assert_eq!(ran.prompts().len(), 0);
        }
    }
}

#[test]
fn an_entry_that_is_not_the_one_that_was_chosen_ends_the_job() {
    let archive = |kind: fn() -> ToyArchive| kind().file("a", "1").file("b", "2");
    let other = record_of(&ToyArchive::independent().file("a", "1").file("b", "other").file("c", "3"));
    for kind in [ToyArchive::independent as fn() -> ToyArchive, ToyArchive::sequential] {
        for (number, is_there) in [(1, true), (2, false)] {
            let mut setting = Setting::new(&archive(kind));
            setting.request.selection = EntrySelection::Refs(vec![reference(&other[number])]);
            let ran = setting.run();
            let JobOutcome::Failed { error: JobError::ListingNoLongerMatches { wanted, found, .. }, debris, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
            assert_eq!((wanted.ordinal, found.is_some(), debris.len()), (number as u64, is_there, 0), "{:?}, {:?}", ran.outcome, ran.diagnostics());
            assert_eq!(ran.tree(), files([]));
        }
    }
}

#[test]
fn an_archive_that_has_changed_since_it_was_listed_is_let_be() {
    let mut setting = Setting::new(&ToyArchive::independent().file("a", "1"));
    setting.request.fingerprint = Some(JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None });
    let ran = setting.run();
    assert!(matches!(&ran.outcome, JobOutcome::Failed { error: JobError::ArchiveChangedSinceListed { .. }, .. }), "{:?}", ran.outcome);
}

// ---- links -----------------------------------------------------------------------------

/// The toy format has no hard links, so a link to `=x` is one to the entry `x`.
pub(super) fn with_hard_links() -> AlteredBackend {
    AlteredBackend::altering(|record| {
        if let ArchiveReported::Reported(EntryKind::Symlink { target }) = &mut record.metadata.kind
            && let Some(entry) = target.decoded.strip_prefix('=')
        {
            target.decoded = entry.to_owned();
            record.metadata.kind = ArchiveReported::Reported(EntryKind::Hardlink { target: target.clone() });
        }
    })
}

#[test]
fn a_hard_link_is_to_the_file_this_job_made_and_to_no_other() {
    use diogenes_job_model::{JobPromptAnswer, JobPromptScope::ThisOne};
    let fill = |archive: ToyArchive| archive.file("a", "new").link("d/to-a", "=a").link("to-kept", "=kept").file("kept", "new").link("to-none", "=none");
    for archive in [fill(ToyArchive::independent()), fill(ToyArchive::sequential())] {
        // `a` is kept beside the person's; `kept` is skipped; `none` is theirs and not in
        // the archive.
        let setting = Setting::new(&archive).put("a", "theirs").put("kept", "theirs").put("none", "theirs").through(with_hard_links());
        let ran = setting.run_replying(|event| {
            let JobEvent::PromptRaised(prompt) = event else { return vec![] };
            let is_a = matches!(&prompt.question, diogenes_job_model::JobPromptQuestion::Conflict { incoming, .. } if incoming.label.0 == "a");
            let choice = if is_a { JobConflictChoice::KeepBoth } else { JobConflictChoice::Skip };
            vec![answered(prompt.id, JobPromptAnswer::Conflict { choice, scope: ThisOne })]
        });
        assert_eq!(ran.tree(), files([("a", "theirs"), ("a (2)", "new"), ("d/to-a", "new"), ("kept", "theirs"), ("none", "theirs")]));
        assert_eq!(ran.failures().into_keys().collect::<Vec<_>>(), ["to-kept", "to-none"]);
        std::fs::write(ran.scratch.0.join("out/d/to-a"), "changed").unwrap();
        assert_eq!(ran.tree()["a (2)"], "changed", "one file of two names");
    }
}

// ---- progress --------------------------------------------------------------------------

#[test]
fn progress_comes_at_its_cadence_with_known_totals_and_a_last_one() {
    let mut setting = Setting::new(&many(ToyArchive::independent(), 60)).places(|places| {
        places.interfering(|what, _, _, _| {
            if what == "create" {
                std::thread::sleep(Duration::from_millis(40));
            }
            None
        })
    });
    setting.tuning.progress_cadence = Duration::from_millis(50);
    let bytes: u64 = (0..60).map(|number| format!("contents of {number}").len() as u64).sum();
    let ran = setting.run();

    let progress: Vec<(Instant, &diogenes_job_model::JobProgressSnapshot)> =
        ran.events.iter().filter_map(|(at, event)| if let JobEvent::Progress(progress) = event { Some((*at, progress)) } else { None }).collect();
    // 600 ms of sleeping, at least, and at least 50 ms between two; and that some came at
    // all shows that they are not all lost.
    assert!(progress.len() >= 3, "{progress:?}");
    let steps = progress.windows(2).take(progress.len() - 2);
    for step in steps {
        assert!(step[1].0 - step[0].0 >= Duration::from_millis(49), "{step:?}");
        assert!(step[1].1 != step[0].1);
    }
    for (_, snapshot) in progress.iter().filter(|(_, snapshot)| snapshot.entries.done > 0) {
        assert_eq!((snapshot.entries.total, snapshot.bytes.total), (JobTotal::Known(60), JobTotal::Known(bytes)));
        assert!(snapshot.current_entry.is_some());
    }
    let (last, end) = (&ran.events[ran.events.len() - 2].1, &ran.events[ran.events.len() - 1].1);
    assert!(matches!(last, JobEvent::Progress(last) if last.entries.done == 60 && last.bytes.done == bytes), "{last:?}");
    assert!(matches!(end, JobEvent::Finished(_)));
}

#[test]
fn a_test_reads_everything_and_writes_nothing() {
    let fill = |archive: ToyArchive| archive.file("a", "12345").folder("d").link("l", "a").file("../b", "678").file("a", "90");
    for archive in [fill(ToyArchive::independent()), fill(ToyArchive::sequential())] {
        let mut bytes = archive.to_bytes();
        let sound = Setting::new(&archive).test(|_| vec![]);
        assert_eq!((sound.counts(), sound.tree()), ((0, 0), files([])));
        let last = sound.last_progress();
        assert_eq!((last.entries.done, last.bytes.done), (5, 10));

        let at = bytes.windows(5).position(|five| five == b"12345").unwrap();
        bytes[at] = b'x';
        let damaged = Setting::new(&archive);
        std::fs::write(damaged.scratch.0.join("archive.toy"), &bytes).unwrap();
        let damaged = damaged.test(|_| vec![]);
        assert_eq!(damaged.counts(), (0, 1));
        assert_eq!(damaged.failures().into_keys().collect::<Vec<_>>(), ["a"]);
    }
}

/// Read in order, a folder can be made for a file in it before the archive has said whose it
/// is. It is closed then, and one that was the person's is not touched.
#[cfg(unix)]
#[test]
fn a_folder_is_closed_when_the_archive_says_so_later() {
    use diogenes_archive_model::{ArchiveReported, EntryUnixAttributes};
    use std::os::unix::fs::PermissionsExt as _;

    // More between them than is ever on its way at once, so that the folder is there by then.
    let begun = ToyArchive::sequential().file("private/f", "x").file("theirs/f", "x");
    let archive = (0..60).fold(begun, |archive, number| archive.file(format!("between/{number}/f"), "x")).folder("private").folder("theirs");
    let owners = |record: &mut EntryRecord| {
        if !record.metadata.path.decoded.ends_with("/f") {
            record.metadata.unix = ArchiveReported::Reported(EntryUnixAttributes { mode: Some(0o040_700), ..Default::default() });
        }
    };
    let setting = Setting::new(&archive).through(AlteredBackend::altering(owners)).put("theirs/before", "old");
    let mode = |folder: &str, out: &std::path::Path| out.join(folder).metadata().unwrap().permissions().mode() & 0o777;
    let theirs = mode("theirs", &setting.out());
    let ran = setting.run_for_real();
    assert_eq!(ran.counts(), (64, 0));
    let out = ran.scratch.0.join("out");
    assert_eq!((mode("private", &out), mode("theirs", &out)), (0o700, theirs));
    assert_ne!(theirs, 0o700, "or this shows nothing");
}

/// Somebody said that the old file may go, for the new one. Where nothing can be staged the old
/// one was removed first, and then the archive turned out to be damaged.
#[test]
fn a_file_that_is_to_be_replaced_goes_when_there_is_something_in_its_place() {
    for for_real in [false, true] {
        // Two entries that hold less than they say, and one that is sound.
        let lies = |record: &mut EntryRecord| {
            if record.metadata.path.decoded.starts_with("damaged") {
                record.metadata.size = diogenes_archive_model::ArchiveReported::Reported(99);
            }
        };
        let archive = ToyArchive::independent().file("d/sound", "new").file("damaged", "new");
        let mut setting = Setting::new(&archive).through(AlteredBackend::altering(lies)).put("d/sound", "old").put("damaged", "old");
        setting.request.conflicts = JobConflictPolicy::Overwrite;
        setting.request.plan_overrides.commit = Some(JobCommitUnit::InPlaceBestEffort);
        let ran = if for_real { setting.run_for_real() } else { setting.run() };
        assert_eq!(ran.tree(), files([("d/sound", "new"), ("damaged", "old")]), "{for_real}");
        assert_eq!(ran.counts(), (1, 1));
    }
}

/// The same for a link, on a disk that has none.
#[cfg(target_os = "linux")]
#[test]
fn a_file_is_not_removed_for_a_link_that_cannot_be_made() {
    for (is_possible, expected, counts) in [(false, "old", (0, 1)), (true, "-> there", (1, 0))] {
        let archive = ToyArchive::independent().link("a", "there");
        // A target that no system takes, for a disk that takes no links.
        let too_long = "x".repeat(5000);
        let archive = if is_possible { archive } else { ToyArchive::independent().link("a", &too_long) };
        let mut setting = Setting::new(&archive).put("a", "old");
        setting.request.conflicts = JobConflictPolicy::Overwrite;
        setting.request.plan_overrides.commit = Some(JobCommitUnit::InPlaceBestEffort);
        let ran = setting.run_for_real();
        assert_eq!((ran.tree(), ran.counts()), (files([("a", expected)]), counts));
    }
}
