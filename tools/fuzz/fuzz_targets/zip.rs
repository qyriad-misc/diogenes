//! `rust-zip` on any bytes: opened, listed and read in every way there is.
#![no_main]

use std::ops::ControlFlow;

use diogenes_archive::testing::{ToyArchiveSource, assert_a_dispute_is_answered_by_whoever_found_it};
use diogenes_archive::{ArchiveBackend as _, ArchiveError, ArchiveSecrets, BackendAttemptError, JobStageContext, OwnHeaderComparison};
use diogenes_archive_model::{ArchiveListing, ArchiveOpenOptions, ArchiveReadingChoice, ArchiveReported, EntryKind, EntryRecord, EntryRef};
use diogenes_backend_rust_zip::RustZipBackend;
use libfuzzer_sys::fuzz_target;

/// More than any of these inputs can hold, and little enough to read all of it.
const MOST_READ_OF_ONE: u64 = 1 << 20;

/// What came of an entry's data, and whether it was sound.
fn read(data: &mut dyn std::io::Read, listed: &EntryRecord, piece: usize) -> (Vec<u8>, Result<(), String>) {
    let ArchiveReported::Reported(size) = listed.metadata.size else { panic!("a zip gives every size") };
    let mut came = Vec::new();
    let mut buffer = vec![0; piece];
    loop {
        match data.read(&mut buffer) {
            Ok(0) => {
                assert_eq!(data.read(&mut buffer).unwrap(), 0, "an end stays one");
                assert!(came.len() as u64 == size || !matches!(listed.metadata.kind, ArchiveReported::Reported(EntryKind::File)), "{listed:?}");
                return (came, Ok(()));
            }
            Ok(count) => came.extend(&buffer[..count]),
            Err(error) => return (came, Err(format!("{:?}", ArchiveError::from_read_error(error)))),
        }
        assert!(came.len() as u64 <= size, "more came than was listed: {listed:?}");
        if came.len() as u64 > MOST_READ_OF_ONE {
            return (came, Err("enough".to_owned()));
        }
    }
}

fuzz_target!(|bytes: &[u8]| {
    let cx = JobStageContext::detached();
    let source = ToyArchiveSource::new(bytes.to_vec());
    let backend = RustZipBackend;
    // What is offered of a disputed archive opens, and nothing that is asked of one is refused
    // (0031 item 2).
    let dispute = assert_a_dispute_is_answered_by_whoever_found_it(&backend, bytes);
    let choices = match &dispute {
        None => vec![ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred],
        Some(dispute) => dispute.readings.iter().map(|reading| ArchiveReadingChoice::At(reading.directory)).collect(),
    };
    for reading in choices {
        let mut session = match backend.open(&source, &ArchiveOpenOptions { reading, ..Default::default() }, &cx) {
            Ok(session) => session,
            Err(BackendAttemptError::Refused(_)) if dispute.is_none() => continue,
            // Nothing here fails or is cancelled, and no dispute is found by one choice and
            // not by another.
            Err(other) => panic!("{reading:?}: {other:?}"),
        };
        let mut listed = Vec::new();
        let ArchiveListing { seal, findings } = session
            .list(
                &mut |record| {
                    listed.push(record);
                    ControlFlow::Continue(())
                },
                &cx,
            )
            .unwrap();
        assert_eq!(seal.entries, listed.len() as u64);
        assert_eq!(session.facts().contents.known(), Some(&findings));

        // What the headers say of each, up to the end or until they are longer than the file.
        let mut own_headers = Vec::new();
        let compared = session
            .compare_own_headers(
                &mut |ordinal, disagrees| {
                    assert_eq!(ordinal, own_headers.len() as u64);
                    own_headers.push(disagrees);
                    ControlFlow::Continue(())
                },
                &cx,
            )
            .unwrap();
        match compared {
            OwnHeaderComparison::Finished => assert_eq!(own_headers.len(), listed.len()),
            OwnHeaderComparison::LongerThanTheFile => assert!(!own_headers.is_empty() && own_headers.len() <= listed.len()),
            OwnHeaderComparison::NotCompared => panic!("it says that it compares"),
        }

        let mut clone = session.try_clone().unwrap();
        let indexed = clone.indexed().unwrap();
        let mut one_by_one = Vec::new();
        let mut unpacked = 0;
        for record in &listed {
            let entry = EntryRef { ordinal: record.ordinal, check: record.check.clone() };
            assert_eq!(&indexed.record(&entry).unwrap(), record);
            let met_before = indexed.own_headers_met();
            let came = match indexed.open_entry(&entry, &ArchiveSecrets::NotAsked) {
                Ok(mut data) => read(&mut *data, record, 700),
                Err(error) => (Vec::new(), Err(format!("{error:?}"))),
            };
            unpacked += came.0.len() as u64;
            // Whoever wants an entry hears of its header what the comparison said, or was not asked
            // for one.
            let met = indexed.own_headers_met();
            if met.0 > met_before.0 {
                let mut expected = met_before.1;
                if let Some(disagrees) = own_headers.get(record.ordinal as usize) {
                    expected.add(*disagrees);
                    assert_eq!(met, (met_before.0 + 1, expected), "{record:?}");
                }
            } else {
                assert_eq!(met, met_before);
            }
            one_by_one.push(came);
        }
        let met_one_by_one = indexed.own_headers_met();
        // What shares nothing, and what shares: each at most what deflate can make of the file.
        assert!(unpacked <= 2 * 1032 * bytes.len() as u64, "{unpacked} bytes of {}", bytes.len());

        let mut in_order = session.into_sequential().unwrap();
        for (record, came) in listed.iter().zip(&one_by_one) {
            let (found, data) = in_order.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap();
            assert_eq!(&found, record);
            // How much of damaged data comes before it is found damaged depends on the pieces.
            let (contents, ended) = read(data, record, 4096);
            assert_eq!(ended, came.1, "{record:?}");
            assert!(ended.is_err() || contents == came.0, "{record:?}");
        }
        assert!(in_order.next_entry(&ArchiveSecrets::NotAsked).unwrap().is_none());
        assert_eq!(in_order.own_headers_met(), met_one_by_one);
    }
});
