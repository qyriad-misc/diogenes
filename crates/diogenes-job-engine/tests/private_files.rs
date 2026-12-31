//! What an archive keeps to its owner stays that way when it is extracted (0032 item 19).
//!
//! The times and the exact modes of entries are for appliers that nobody has written yet
//! (roadmap package M6.G). That a private file is not everybody's to read is not for later,
//! and not for afterwards either: between making a file and closing it to others they could
//! open it.
#![cfg(unix)]

mod disk;
#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod shared;
#[path = "../../../tests/corpus/generate/fixtures/zip.rs"]
#[allow(dead_code, reason = "the corpus uses all of it")]
mod zip;

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use diogenes_archive_model::EntrySelection;
use diogenes_job_engine::run_job;
use diogenes_job_model::{JobConflictPolicy, JobOutcome};
use diogenes_job_proto::{JobArchiveHold, JobCommitUnit, JobEvent, JobKind, JobPipelineShape, JobPlanOverrides, JobSpec, JobStagingPlan};

use disk::Scratch;
use shared::{RecordingLink, backend, chain, list_spec, wire};
use zip::{Entry, Zip};

const STAGING: &str = ".diogenes-staging-00000000000000000123456789abcdef";

const FILE: u32 = 0o100_000;
const FOLDER: u32 = 0o040_000;

fn modes_below(folder: &Path) -> BTreeMap<String, u32> {
    let mut found = BTreeMap::new();
    let mut to_do = vec![folder.to_owned()];
    while let Some(next) = to_do.pop() {
        for entry in std::fs::read_dir(next).into_iter().flatten() {
            // The job makes and removes things while this looks: what has gone
            // meanwhile is no longer there to be too open.
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            let Ok(metadata) = path.symlink_metadata() else { continue };
            found.insert(path.strip_prefix(folder).unwrap().to_string_lossy().into_owned(), metadata.permissions().mode() & 0o7777);
            if metadata.is_dir() {
                to_do.push(path);
            }
        }
    }
    found
}

fn extraction(archive: &Path, out: &Path, commit: Option<JobCommitUnit>, shape: Option<JobPipelineShape>) -> JobSpec {
    JobSpec {
        kind: JobKind::Extract { archive: wire(archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(out) },
        staging: JobStagingPlan { directories: vec![wire(&out.join(STAGING))] },
        plan_overrides: JobPlanOverrides { commit, shape, ..Default::default() },
        conflicts: JobConflictPolicy::KeepBoth,
        ..list_spec(archive, chain([backend("rust-zip")], vec![]))
    }
}

/// All of it in one test, because the mask is the whole process's.
#[test]
fn nothing_is_open_to_more_people_than_the_archive_says_not_even_for_a_moment() {
    // Whoever has a strict one is safe from this anyway.
    // SAFETY: it takes any number.
    unsafe { libc::umask(0) };

    let entries = vec![
        Entry::file("top/", "").unix(FOLDER | 0o755),
        Entry::file("top/secret", "s").unix(FILE | 0o600),
        Entry::file("top/shared", "s").unix(FILE | 0o644),
        Entry::file("top/group", "s").unix(FILE | 0o640),
        Entry::file("top/program", "s").unix(FILE | 0o755),
        Entry::file("top/setuid", "s").unix(FILE | 0o4755),
        Entry::file("top/read-only", "s").unix(FILE | 0o444),
        Entry::file("top/nobody", "s").unix(FILE),
        Entry::file("top/unsaid", "s"),
        // Its folder has an entry of its own, after it.
        Entry::file("top/private/open-in-private", "s").unix(FILE | 0o644),
        Entry::file("top/private/", "").unix(FOLDER | 0o700),
        // Twice, and the stricter counts.
        Entry::file("top/twice/", "").unix(FOLDER | 0o700),
        Entry::file("top/twice/", "").unix(FOLDER | 0o777),
        // A second of its name.
        Entry::file("top/secret", "t").unix(FILE | 0o600),
    ];
    let expected: BTreeMap<String, u32> = [
        ("top", 0o755),
        ("top/secret", 0o600),
        ("top/secret (2)", 0o600),
        ("top/shared", 0o644),
        ("top/group", 0o640),
        // What an owner may do with a file, and that it can be run, is the appliers'.
        ("top/program", 0o644),
        ("top/setuid", 0o644),
        ("top/read-only", 0o644),
        ("top/nobody", 0o600),
        ("top/unsaid", 0o666),
        ("top/private", 0o700),
        ("top/private/open-in-private", 0o644),
        ("top/twice", 0o700),
    ]
    .map(|(name, mode)| (name.to_owned(), mode))
    .into();

    let scratch = Scratch::new();
    let archive = scratch.0.join("a.zip");
    std::fs::write(&archive, Zip::of(entries).bytes()).unwrap();
    let in_order = JobPipelineShape::SequentialDecode { writers: 2 };
    let ways = [
        (JobCommitUnit::StagedRoot, None),
        (JobCommitUnit::PerFile, None),
        (JobCommitUnit::InPlaceBestEffort, None),
        (JobCommitUnit::PerFile, Some(in_order)),
    ];
    for (number, (commit, shape)) in ways.into_iter().enumerate() {
        let out = scratch.0.join(format!("out-{number}"));
        let is_over = AtomicBool::new(false);
        let (outcome, seen_open) = std::thread::scope(|scope| {
            // Looks at all that is there while the job is at it.
            let looking = scope.spawn(|| {
                let mut seen_open: BTreeSet<(String, u32)> = BTreeSet::new();
                while !is_over.load(Ordering::Relaxed) {
                    for (name, mode) in modes_below(&out) {
                        // What is in the staging nobody else can get to, whatever its mode.
                        let is_kept_private = match name.strip_prefix(STAGING) {
                            Some(below) => below.is_empty(),
                            None => ["secret", "secret (2)", "nobody", "private", "twice"].iter().any(|kept| Path::new(&name).ends_with(kept)),
                        };
                        if is_kept_private && mode & 0o077 != 0 {
                            seen_open.insert((name, mode));
                        }
                    }
                }
                seen_open
            });
            let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
            let outcome = run_job(extraction(&archive, &out, Some(commit), shape), &mut link);
            is_over.store(true, Ordering::Relaxed);
            (outcome, looking.join().unwrap())
        });
        assert!(matches!(&outcome.outcome, JobOutcome::Completed { committed, .. } if committed.entries_left_out == 0), "{outcome:?}");
        assert_eq!(modes_below(&out), expected, "{commit:?}, {shape:?}");
        assert_eq!(seen_open, BTreeSet::new(), "{commit:?}, {shape:?}");
    }

    // A folder that was there is the person's, and keeps the mode it has.
    let out = scratch.0.join("there");
    std::fs::create_dir_all(out.join("top/private")).unwrap();
    let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
    run_job(extraction(&archive, &out, None, None), &mut link);
    assert_eq!(modes_below(&out)["top/private"], 0o777);
}
