//! What a job says before the first entry must fit a frame of 16 MiB whatever is wrong
//! with the archive (0008 §2; 0024 item 2, "M2.A").

#[allow(dead_code, unused_imports, reason = "a part of it is used here")]
mod shared;

use diogenes_archive_model::ArchiveAnomaly;
use diogenes_job_engine::run_job;
use diogenes_job_model::JobCommand;
use diogenes_job_proto::{JobEvent, JobOutcome};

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
/// these (0022 "Referred", 1).
#[test]
fn planned_does_not_grow_with_what_is_wrong_with_the_entries() {
    let archive = TemporaryFile::holding(&every_header_disagrees());
    let mut link = RecordingLink::replying(|event: &JobEvent| match event {
        JobEvent::Planned { .. } => vec![JobCommand::Cancel],
        _ => vec![],
    });
    let outcome = run_job(list_spec(&archive.0, chain([backend("rust-zip")], vec![])), &mut link);
    assert!(matches!(outcome, JobOutcome::Cancelled { .. }), "{outcome:?}");

    let planned = link.events.iter().find(|event| matches!(event, JobEvent::Planned { .. })).expect("it opened");
    let JobEvent::Planned { resolution, .. } = planned else { unreachable!() };
    let all = u64::from(ENTRIES);
    assert_eq!(resolution.facts.as_ref().unwrap().anomalies, [ArchiveAnomaly::OwnHeadersDisagree { name: all, size: all, method: all, checksum: all }]);
    let bytes = postcard::to_stdvec(planned).expect("it is data").len();
    println!("{bytes} bytes");
    assert!(bytes < 1024, "{bytes} bytes");
}
