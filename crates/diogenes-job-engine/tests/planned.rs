//! What a job says before the first entry must fit a frame of 16 MiB whatever is wrong
//! with the archive (0008 §2; 0024 item 2, "M2.A").

#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod shared;

use diogenes_archive_model::{ArchiveOwnHeaders, EntryDisagreementCounts, OwnHeaderComparisonEnd};
use diogenes_job_engine::run_job;
use diogenes_job_model::JobOutcome;
use diogenes_job_proto::JobEvent;

use shared::{RecordingLink, TemporaryFile, backend, chain, list_spec};

const ENTRIES: u32 = 1_000_000;

/// Empty files whose own headers have another name, size, method and checksum than
/// the directory, every one of them. As many as a zip without zip64 can address, and
/// a count that has overflowed, as it does in many real ones.
fn every_header_disagrees() -> Vec<u8> {
    const HEADER: usize = 30 + 8;
    const RECORD: usize = 46 + 8;
    let mut archive = Vec::with_capacity(ENTRIES as usize * (HEADER + RECORD) + 22);
    for number in 0..ENTRIES {
        archive.extend(b"PK\x03\x04\x14\0\0\0\x08\0\0\0\0\0\x01\0\0\0\x01\0\0\0\x01\0\0\0\x08\0\0\0");
        archive.extend(format!("x{number:07}").as_bytes());
    }
    for number in 0..ENTRIES {
        archive.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x08\0\0\0\0\0\0\0\0\0\0\0\0\0");
        archive.extend((number * HEADER as u32).to_le_bytes());
        archive.extend(format!("y{number:07}").as_bytes());
    }
    let count = (ENTRIES as u16).to_le_bytes();
    archive.extend(b"PK\x05\x06\0\0\0\0");
    archive.extend([count, count].concat());
    archive.extend([ENTRIES * RECORD as u32, ENTRIES * HEADER as u32].map(u32::to_le_bytes).concat());
    archive.extend([0; 2]);
    archive
}

/// With one anomaly for each entry, this event was 56 MB for longer names than
/// these (0022 "Referred", 1). Since 0037 what is wrong with them is not in it at all, and
/// comes afterwards, a few thousand at a time.
#[test]
fn no_event_grows_with_what_is_wrong_with_the_entries() {
    let archive = TemporaryFile::holding(&every_header_disagrees());
    let (mut largest, mut remarks) = (0, 0);
    let mut link = RecordingLink::replying(|event: &JobEvent| {
        if let JobEvent::Planned { .. } | JobEvent::Listed(_) | JobEvent::OwnHeaders { .. } = event {
            largest = largest.max(postcard::to_stdvec(event).expect("it is data").len());
        }
        if let JobEvent::OwnHeaders { differ, .. } = event {
            remarks += differ.len();
        }
        vec![]
    });
    let outcome = run_job(list_spec(&archive.0, chain([backend("rust-zip")], vec![])), &mut link);

    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    let all = u64::from(ENTRIES);
    let disagree = EntryDisagreementCounts { name: all, size: all, method: all, checksum: all, absent: 0 };
    assert_eq!(outcome.archive.own_headers, ArchiveOwnHeaders::Compared { entries: all, disagree, end: OwnHeaderComparisonEnd::Finished });
    drop(link);
    println!("{largest} bytes");
    assert_eq!(remarks as u64, all);
    assert!(largest < 64 * 1024, "{largest} bytes");
}
