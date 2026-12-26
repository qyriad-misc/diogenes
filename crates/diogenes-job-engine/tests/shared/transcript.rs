//! What a job said, written down (0008 §1.3: "same `JobSpec` and fixture ⇒ same
//! discrete-event sequence").
//!
//! A transcript is kept in `crates/diogenes-job-engine/tests/transcripts/`, and
//! both hosts are held to it: the in-process one today, the worker's with roadmap
//! package M2.A.

use std::fmt::Write as _;
use std::path::PathBuf;

use diogenes_archive_model::ArchiveListing;
use diogenes_job_model::{JobState, JobWirePath};
use diogenes_job_proto::JobEvent;

/// The events that must be the same whenever and wherever a job runs. What
/// depends on the clock or the disk is taken out:
///
/// - `Hosted`, which says which host it was;
/// - `Progress`, the lossy one, and `Stalled`;
/// - where one batch ends and the next begins, so batches in a row are joined, and so is
///   what is said of the entries' own headers;
/// - the archive's time in the seal, after a look that there is one.
pub fn comparable(events: &[JobEvent]) -> Vec<JobEvent> {
    let mut kept: Vec<JobEvent> = Vec::new();
    for event in events {
        match (event, kept.last_mut()) {
            (JobEvent::Hosted { .. } | JobEvent::Progress(_) | JobEvent::StateChanged(JobState::Stalled { .. }), _) => {}
            (JobEvent::Entries(more), Some(JobEvent::Entries(batch))) => batch.extend(more.iter().cloned()),
            (JobEvent::OwnHeaders { compared: total, differ: more }, Some(JobEvent::OwnHeaders { compared, differ })) => {
                *compared = *total;
                differ.extend(more);
            }
            (event, _) => kept.push(event.clone()),
        }
    }

    for event in &mut kept {
        if let JobEvent::Listed(ArchiveListing { seal, .. }) = event {
            assert!(seal.archive.modified.take().is_some(), "the engine gives a backend the archive's time");
        }
    }
    kept
}

/// Compares `events` with the transcript `name`.
///
/// After a deliberate change, run with `DIOGENES_WRITE_EXPECTED=1` to write it
/// anew; the diff is what to review.
pub fn check_transcript(name: &str, archive: &JobWirePath, events: &[JobEvent]) {
    let mut found = String::new();
    for event in comparable(events) {
        match event {
            JobEvent::Entries(records) => {
                writeln!(found, "Entries, {} in all:", records.len()).unwrap();
                records.iter().for_each(|record| writeln!(found, "    {record:?}").unwrap());
            }
            event => writeln!(found, "{event:#?}").unwrap(),
        }
    }
    let found = found.replace(&format!("{:?}", archive.os), "<the archive>");

    // From the engine's directory also when the host's tests run this.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../diogenes-job-engine/tests/transcripts").join(name);
    if std::env::var_os("DIOGENES_WRITE_EXPECTED").is_some() {
        std::fs::write(&path, &found).unwrap();
    }
    // Git may have given it Windows' line ends.
    let expected = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    for (number, (found, expected)) in found.lines().zip(expected.lines()).enumerate() {
        assert_eq!(found, expected, "line {} of {}; if it should differ, DIOGENES_WRITE_EXPECTED=1 writes it anew", number + 1, path.display());
    }
    assert_eq!(found.lines().count(), expected.lines().count(), "{} is longer or shorter", path.display());
}
