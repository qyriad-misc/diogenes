//! Archives made to cost far more than their size: in time, in reading, in
//! memory. Each is built here, because it is the number of its entries that does
//! it, and the corpus holds what is small enough to look at.
//!
//! What is counted is bytes and not seconds, wherever it can be, so that a slow
//! machine says the same as a fast one.

use std::io::{self, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use diogenes_archive::{ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSource, ArchiveSourceReader, BackendAttemptError, JobStageContext, OwnHeaderComparison};
use diogenes_archive_model::{ArchiveAnomaly, ArchiveOpenOptions, ArchiveReadingChoice, ArchiveReported, BackendRefusal, EntryKind, EntryRecord, EntryRef};
use diogenes_backend_rust_zip::RustZipBackend;
use diogenes_job_model::JobTimestamp;

/// Bytes, and how many of them were read, in how many reads.
#[derive(Debug, Clone)]
struct CountingSource {
    bytes: Arc<Vec<u8>>,
    read: Arc<AtomicU64>,
    reads: Arc<AtomicU64>,
}

#[derive(Debug)]
struct CountingReader {
    source: CountingSource,
    at: u64,
}

impl ArchiveSource for CountingSource {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(CountingReader { source: self.clone(), at: 0 }))
    }

    fn local_path(&self) -> Option<&Path> {
        None
    }

    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn modified(&self) -> Option<JobTimestamp> {
        None
    }
}

impl Read for CountingReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.source.bytes.get(self.at as usize..).unwrap_or_default().read(buffer)?;
        self.at += count as u64;
        self.source.read.fetch_add(count as u64, Ordering::Relaxed);
        self.source.reads.fetch_add(1, Ordering::Relaxed);
        Ok(count)
    }
}

impl Seek for CountingReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let SeekFrom::Start(at) = to else { unimplemented!("nothing here seeks from elsewhere") };
        self.at = at;
        Ok(at)
    }
}

impl ArchiveSourceReader for CountingReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        self.source.open_seekable()
    }
}

/// What it cost to open an archive and list it to its end.
#[derive(Debug)]
struct Cost {
    archive_len: u64,
    read: u64,
    reads: u64,
    /// Of the names, targets and comments that the listing handed out.
    text: u64,
    took: Duration,
    ended: Result<u64, BackendAttemptError>,
}

impl Cost {
    fn of(archive: Vec<u8>) -> Self {
        let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
        let cx = JobStageContext::detached();
        let mut text = 0;
        let before = Instant::now();
        let ended = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).and_then(|mut session| {
            let mut weigh = |record: diogenes_archive_model::EntryRecord| {
                text += record.metadata.path.decoded.len() as u64;
                if let ArchiveReported::Reported(EntryKind::Symlink { target }) = &record.metadata.kind {
                    text += target.decoded.len() as u64;
                }
                if let ArchiveReported::Reported(comment) = &record.metadata.comment {
                    text += comment.len() as u64;
                }
                ControlFlow::Continue(())
            };
            Ok(session.list(&mut weigh, &cx)?.seal.entries)
        });
        let cost = Self { archive_len: source.len(), read: source.read.load(Ordering::Relaxed), reads: source.reads.load(Ordering::Relaxed), text, took: before.elapsed(), ended };
        println!("{cost:?}");
        cost
    }

    #[track_caller]
    fn is_in_proportion(&self) {
        assert!(self.read <= 8 * self.archive_len + 1024 * 1024, "{self:?}");
        // One byte of CP437 is up to three of UTF-8.
        assert!(self.text <= 3 * self.archive_len, "{self:?}");
    }

    #[track_caller]
    fn is_refused_for_overlapping(&self) {
        assert!(
            matches!(&self.ended, Err(BackendAttemptError::Refused(BackendRefusal::Malformed { what, .. })) if what.contains("on top of each other")),
            "{self:?}"
        );
    }
}

/// The numbers of an entry that make trouble; the rest are zeros.
#[derive(Debug, Clone, Copy, Default)]
struct Numbers {
    method: u16,
    crc32: u32,
    size: u32,
    mode: u32,
}

fn local_header(name: &[u8], extra: &[u8]) -> Vec<u8> {
    [b"PK\x03\x04", &[0; 22][..], &(name.len() as u16).to_le_bytes(), &(extra.len() as u16).to_le_bytes(), name, extra].concat()
}

fn record(name: &[u8], header_at: usize, numbers: Numbers) -> Vec<u8> {
    let Numbers { method, crc32, size, mode } = numbers;
    [
        b"PK\x01\x02",
        // Made on Unix, or a mode says nothing.
        &[20, 3, 20, 0, 0, 0][..],
        &method.to_le_bytes(),
        &[0; 4],
        &crc32.to_le_bytes(),
        &size.to_le_bytes(),
        &size.to_le_bytes(),
        &(name.len() as u16).to_le_bytes(),
        &[0; 8],
        &(mode << 16).to_le_bytes(),
        &(header_at as u32).to_le_bytes(),
        name,
    ]
    .concat()
}

/// `data`, a directory of these records, and an end that tells the truth.
fn zip(data: Vec<u8>, records: impl Iterator<Item = Vec<u8>>) -> Vec<u8> {
    let mut archive = data;
    let directory_at = archive.len() as u32;
    let mut count = 0u16;
    for record in records {
        archive.extend(record);
        count = count.wrapping_add(1);
    }
    let directory_len = archive.len() as u32 - directory_at;
    archive.extend(b"PK\x05\x06\0\0\0\0");
    archive.extend([count, count].map(u16::to_le_bytes).concat());
    archive.extend([directory_len, directory_at].map(u32::to_le_bytes).concat());
    archive.extend([0; 2]);
    archive
}

/// One link's target, of 64 KiB, that every entry points to: 12 000 entries of
/// 47 bytes were 786 MB of targets.
#[test]
fn a_links_target_is_not_reported_once_for_every_entry_that_shares_it() {
    let target = vec![b'x'; 64 * 1024];
    let numbers = Numbers { crc32: crc32fast::hash(&target), size: target.len() as u32, mode: 0o120_777, ..Numbers::default() };
    let shared = [local_header(b"l", b""), target].concat();

    let cost = Cost::of(zip(shared.clone(), (0..12_000).map(|_| record(b"l", 0, numbers))));
    cost.is_in_proportion();
    cost.is_refused_for_overlapping();

    let alone = Cost::of(zip(shared, std::iter::once(record(b"l", 0, numbers))));
    assert_eq!((alone.ended.clone(), alone.text), (Ok(1), 1 + 64 * 1024), "{alone:?}");
}

/// The same with a header of 128 KiB, which has to be looked through for the
/// fields in it.
#[test]
fn a_header_is_not_looked_through_once_for_every_entry_that_shares_it() {
    let shared = local_header(&[b'n'; 0xffff], &[0; 0xfffc]);
    let cost = Cost::of(zip(shared, (0..12_000).map(|_| record(b"n", 0, Numbers::default()))));
    cost.is_in_proportion();
    cost.is_refused_for_overlapping();
}

/// What a tool that keeps one copy of equal files writes. Entries may share as
/// long as it is no trick.
#[test]
fn entries_that_share_a_short_header_are_listed() {
    let cost = Cost::of(zip(local_header(b"empty.txt", b""), (0..12_000).map(|_| record(b"empty.txt", 0, Numbers::default()))));
    assert_eq!(cost.ended, Ok(12_000));
    cost.is_in_proportion();
}

/// The same for the data of files, which a listing does not read. Only a link's
/// is looked at.
#[test]
fn entries_that_share_their_data_are_listed() {
    let data = vec![b'x'; 64 * 1024];
    let numbers = Numbers { crc32: crc32fast::hash(&data), size: data.len() as u32, mode: 0o100_644, ..Numbers::default() };
    let shared = [local_header(b"f", b""), data].concat();
    let cost = Cost::of(zip(shared, (0..12_000).map(|_| record(b"f", 0, numbers))));
    assert_eq!(cost.ended, Ok(12_000));
    cost.is_in_proportion();
}

/// Reading ahead, which the next test is the other side of: on a disk that seeks or
/// a network share each read is a wait.
#[test]
fn many_small_entries_take_few_reads() {
    let mut data = Vec::new();
    let mut headers = Vec::new();
    for _ in 0..12_000 {
        headers.push(data.len());
        data.extend(local_header(b"f", b""));
        data.extend([0; 40]);
    }
    let cost = Cost::of(zip(data, headers.into_iter().map(|at| record(b"f", at, Numbers::default()))));
    assert_eq!(cost.ended, Ok(12_000));
    assert!(cost.reads < 100, "{cost:?}");
}

/// 0037 item 8, test 1: what a listing costs where the entries are large, and each header would
/// be a read of its own, is the directory. And whoever wants one entry pays for that one.
#[test]
fn large_entries_are_listed_without_going_to_any_of_them() {
    const LEN: usize = 64 * 1024;
    let contents = vec![b'x'; LEN];
    let numbers = Numbers { crc32: crc32fast::hash(&contents), size: LEN as u32, mode: 0o100_644, ..Numbers::default() };
    let one = [local_header(b"f", b""), contents].concat();
    let archive = zip(one.repeat(1000), (0..1000).map(|index| record(b"f", index * one.len(), numbers)));
    let cost = Cost::of(archive.clone());
    assert_eq!(cost.ended, Ok(1000));
    assert!(cost.reads < 60, "{cost:?}");

    // Also if the directory has them in another order than the file: that is not on top of each other.
    let backwards = Cost::of(zip(one.repeat(1000), (0..1000).rev().map(|index| record(b"f", index * one.len(), numbers))));
    assert_eq!(backwards.ended, Ok(1000));
    assert!(backwards.reads < 60, "{backwards:?}");

    let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
    let cx = JobStageContext::detached();
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
    let mut last = None;
    let mut keep_last = |record: EntryRecord| {
        last = Some(EntryRef { ordinal: record.ordinal, check: record.check });
        ControlFlow::Continue(())
    };
    session.list(&mut keep_last, &cx).unwrap();
    let last = last.unwrap();
    let costs = |of: &mut dyn FnMut()| {
        let before = source.read.load(Ordering::Relaxed);
        of();
        source.read.load(Ordering::Relaxed) - before
    };
    // In bytes, because one piece of the file may take several calls. The record is the last thing
    // in the file but the end.
    let reader = session.indexed().unwrap();
    assert_eq!(costs(&mut || drop(reader.record(&last).unwrap())), 47 + 22);
    assert_eq!(costs(&mut || drop(reader.open_entry(&last, &ArchiveSecrets::NotAsked).unwrap())), 47 + 22 + 512, "and its own header");
}

/// Those of links are read to open an archive, and so are their targets. They pay for both, also
/// where nothing lies on anything: a header can claim what it does not have (0037 item 2.4).
#[test]
fn links_whose_headers_claim_what_is_not_theirs_are_not_followed_for_more_than_the_file_has() {
    let target = b"a/target/of/forty/bytes/or/so/not/less.txt";
    let link = Numbers { crc32: crc32fast::hash(target), size: target.len() as u32, mode: 0o120_777, ..Numbers::default() };
    let one = [local_header(b"l", b""), target.to_vec()].concat();
    let archive = |claimed: usize| {
        let mut data = one.repeat(2);
        data[28..30].copy_from_slice(&(claimed as u16).to_le_bytes());
        zip(data, [0, one.len()].into_iter().map(|at| record(b"l", at, link)))
    };
    assert_eq!(Cost::of(archive(0)).ended, Ok(2));
    let len = archive(0).len();
    // The headers alone, 31 bytes and what the first claims, are the whole file or a little less, and
    // it is with the targets that they are more.
    for claimed in [len - 62, len - 62 - target.len()] {
        Cost::of(archive(claimed)).is_refused_for_overlapping();
    }
    assert_eq!(Cost::of(archive(len - 62 - 2 * target.len())).ended, Ok(2));
}

/// 0037 item 8, test 3, the second half: headers that cannot all be true, in an archive that by
/// its directory shares nothing. It costs no more than it has, and is no reason to refuse it.
#[test]
fn headers_that_claim_more_than_the_file_has_are_not_looked_through() {
    // Each claims the 60 000 bytes after it, and they lie 40 apart.
    let one = [local_header(b"f", b""), vec![0; 9]].concat();
    let mut data = one.repeat(20_000);
    (0..20_000).for_each(|index| data[index * one.len() + 28..][..2].copy_from_slice(&60_000u16.to_le_bytes()));
    let archive = zip(data, (0..20_000).map(|index| record(b"f", index * one.len(), Numbers::default())));
    let cost = Cost::of(archive.clone());
    assert_eq!(cost.ended, Ok(20_000));
    cost.is_in_proportion();

    let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
    let cx = JobStageContext::detached();
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
    let before = source.read.load(Ordering::Relaxed);
    let mut compared = 0;
    let mut count = |_, _| {
        compared += 1;
        ControlFlow::Continue(())
    };
    assert_eq!(session.compare_own_headers(&mut count, &cx), Ok(OwnHeaderComparison::LongerThanTheFile));
    assert_eq!(compared, source.len() / 60_031 + 1, "the one with which it is too much is the last");
    let read = source.read.load(Ordering::Relaxed) - before;
    assert!(read <= 2 * source.len() + (2 << 20), "{read} bytes of {}", source.len());
}

/// The order of the directory decides where the next header is read. In this one
/// every second entry looks like the start of a run of small ones, for which it
/// is worth reading ahead.
#[test]
fn an_order_made_for_it_does_not_read_the_file_over_and_over() {
    let header = local_header(b"f", b"");
    let mut data = Vec::new();
    let mut starts = Vec::new();
    for _ in 0..4 {
        starts.push(data.len());
        data.extend(&header);
        data.resize(data.len() + 1000 - header.len(), 0);
        data.extend(&header);
        data.resize(data.len() + 300_000, 0);
    }
    let order = (0..12_000).map(|index| starts[index / 2 % 4] + index % 2 * 1000);
    let cost = Cost::of(zip(data, order.map(|at| record(b"f", at, Numbers::default()))));
    assert_eq!(cost.ended, Ok(12_000));
    // Beside the read-ahead, 512 bytes for each entry that is far from the last.
    assert!(cost.read <= 8 * cost.archive_len + 12_000 * 512, "{cost:?}");
}

/// Comparing each method with every other was two billion comparisons, in a
/// file of 3 MB, and no cancel was looked for meanwhile.
#[test]
fn every_compression_method_there_can_be_is_counted_in_no_time() {
    let numbered = |method| Numbers { method, ..Numbers::default() };
    let cost = Cost::of(zip(local_header(b"m", b""), (0..=u16::MAX).map(|method| record(b"m", 0, numbered(method)))));
    assert_eq!(cost.ended, Ok(65_536));
    assert!(cost.took < Duration::from_secs(20), "{cost:?}");
}

/// Every end record whose comment reaches exactly to the end is followed. Here are
/// 2900 of them, one in another's comment, and all give the place of one directory
/// of 12 000 entries. It is read to find where it ends, once and not for each, and
/// what they say about it that is false is one remark and not 2900.
#[test]
fn a_directory_that_many_ends_lead_to_is_read_once_more() {
    let sound = zip(local_header(b"f", b""), (0..12_000).map(|_| record(b"f", 0, Numbers::default())));
    let directory_at = sound[sound.len() - 6..sound.len() - 2].to_vec();
    let mut archive = sound[..sound.len() - 22].to_vec();
    const ENDS: u16 = 2900;
    for index in 0..ENDS {
        archive.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0\x07\0\0\0");
        archive.extend(&directory_at);
        archive.extend(((ENDS - 1 - index) * 22).to_le_bytes());
    }

    let cost = Cost::of(archive.clone());
    assert_eq!(cost.ended, Ok(12_000));
    cost.is_in_proportion();
    let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
    let session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let of_entries = &session.facts().contents.known().unwrap().anomalies;
    let anomalies: Vec<_> = session.facts().anomalies.iter().chain(of_entries).collect();
    let text = format!("{anomalies:?}");
    assert!(anomalies.len() == 3 && text.contains("and 2899 more like it") && text.len() < 1000, "a count, a length and the duplicates: {text}");
}

/// Eight places to begin, each a thousand records further into one directory. Four
/// are read, each up to where that directory ends, and no fifth.
#[test]
fn no_more_than_four_directories_are_read() {
    let sound = zip(local_header(b"f", b""), (0..12_000).map(|_| record(b"f", 0, Numbers::default())));
    let directory_end = sound.len() - 22;
    let mut archive = sound[..directory_end].to_vec();
    // One in another's comment, and each skips more records than the one before it.
    const ENDS: u16 = 8;
    let after = |index: u16| u32::from(ENDS - 1 - index) * 22;
    for index in 0..ENDS {
        let own_end = archive.len() as u32;
        let len = 47 * (12_000 - 1000 * u32::from(index)) + (own_end - directory_end as u32);
        archive.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
        archive.extend(len.to_le_bytes());
        archive.extend((own_end - len).to_le_bytes());
        archive.extend((after(index) as u16).to_le_bytes());
    }

    let cost = Cost::of(archive);
    let Err(BackendAttemptError::Disputed(dispute)) = &cost.ended else { panic!("{cost:?}") };
    assert!(dispute.what.contains("at least four places"), "{dispute:?}");
    // Only the first end in the file is where that directory ends.
    assert_eq!(dispute.readings.len(), 0);
    cost.is_in_proportion();
}

/// 0031 item 1.3. Trying a reading and opening it are one piece of work, done once: to open
/// one takes no more reading than to find out which there are.
#[test]
fn a_reading_that_was_tried_is_not_read_again_to_open_it() {
    let one = || zip(local_header(b"f", b""), (0..12_000).map(|_| record(b"f", 0, Numbers::default())));
    let mut archive = one();
    // In its comment, which holds at most 64 KiB.
    let short = zip(local_header(b"gg", b""), (0..1000).map(|_| record(b"gg", 0, Numbers::default())));
    let comment_at = archive.len() - 2;
    archive[comment_at..].copy_from_slice(&(short.len() as u16).to_le_bytes());
    archive.extend(&short);

    let reading = |archive: &[u8], reading| {
        let source = CountingSource { bytes: Arc::new(archive.to_vec()), read: Arc::default(), reads: Arc::default() };
        let opened = RustZipBackend.open(&source, &ArchiveOpenOptions { reading, ..Default::default() }, &JobStageContext::detached());
        (opened, source.read.load(Ordering::Relaxed))
    };
    let (Err(BackendAttemptError::Disputed(dispute)), to_find_out) = reading(&archive, ArchiveReadingChoice::Undisputed) else { panic!("it has two") };
    assert_eq!(dispute.readings.iter().map(|reading| reading.entries).collect::<Vec<_>>(), [1000, 12_000]);
    let choices = dispute.readings.iter().map(|reading| ArchiveReadingChoice::At(reading.directory)).chain([ArchiveReadingChoice::Preferred]);
    for choice in choices {
        let (opened, to_open) = reading(&archive, choice);
        assert!(opened.is_ok(), "{opened:?}");
        assert_eq!(to_open, to_find_out, "{choice:?}");
    }

    // Only a disputed archive pays for it.
    let (undisputed, once) = reading(&one(), ArchiveReadingChoice::Undisputed);
    assert!(undisputed.is_ok() && once < to_find_out, "{once} and {to_find_out}");
}

/// 16 000 end records, each of which leads to a directory that is none.
#[test]
fn a_comment_full_of_end_records_is_gone_through_once() {
    let end = b"PK\x05\x06".repeat(16_000);
    let cost = Cost::of([vec![0; 100_000], end].concat());
    assert!(matches!(cost.ended, Err(BackendAttemptError::Refused(_))), "{cost:?}");
    assert!(cost.read < 4 * 1024 * 1024, "{cost:?}");
}

// ---- reading --------------------------------------------------------------------------

/// `data` in raw deflate, as small as it gets.
fn deflated(data: &[u8]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(data.len() / 100 + 1024);
    let status = flate2::Compress::new(flate2::Compression::best(), false).compress_vec(data, &mut packed, flate2::FlushCompress::Finish);
    assert_eq!(status.unwrap(), flate2::Status::StreamEnd);
    packed
}

fn deflated_record(name: &[u8], header_at: usize, contents: &[u8], packed: usize, mode: u32) -> Vec<u8> {
    let mut record = record(name, header_at, Numbers { method: 8, crc32: crc32fast::hash(contents), size: contents.len() as u32, mode });
    record[20..24].copy_from_slice(&(packed as u32).to_le_bytes());
    record
}

/// What came of reading every entry.
#[derive(Debug)]
struct Unpacked {
    archive_len: u64,
    /// That the archive says there are.
    sharing: u64,
    bytes: u64,
    was_read: Vec<bool>,
}

impl Unpacked {
    fn of(archive: Vec<u8>) -> Self {
        let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
        let cx = JobStageContext::detached();
        let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
        let sharing = session.facts().contents.known().unwrap().anomalies.iter().find_map(|anomaly| if let ArchiveAnomaly::EntriesShareData { entries } = anomaly { Some(*entries) } else { None });
        let mut entries = Vec::new();
        let mut keep = |record: EntryRecord| {
            entries.push((EntryRef { ordinal: record.ordinal, check: record.check }, record.metadata.size));
            ControlFlow::Continue(())
        };
        session.list(&mut keep, &cx).unwrap();

        let (mut bytes, mut was_read) = (0, Vec::new());
        // Backwards, and with a clone: which of them can be read is not a matter of who
        // comes first.
        let mut clone = session.try_clone().unwrap();
        for (entry, size) in entries.iter().rev() {
            match clone.indexed().unwrap().open_entry(entry, &ArchiveSecrets::NotAsked) {
                Ok(mut data) => {
                    let count = io::copy(&mut data, &mut io::sink()).unwrap();
                    assert_eq!(ArchiveReported::Reported(count), *size);
                    bytes += count;
                    was_read.push(true);
                }
                Err(ArchiveError::Damaged { what }) => {
                    assert!(what.contains("also that of other entries"), "{what}");
                    was_read.push(false);
                }
                Err(other) => panic!("{other:?}"),
            }
        }
        was_read.reverse();
        for ((entry, _), was_read) in entries.iter().zip(&was_read) {
            assert_eq!(session.indexed().unwrap().open_entry(entry, &ArchiveSecrets::NotAsked).is_ok(), *was_read, "entry {}", entry.ordinal);
        }
        let mut reader = session.into_sequential().unwrap();
        for was_read in &was_read {
            let (record, data) = reader.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap();
            assert_eq!(data.read(&mut [0]).is_ok(), *was_read, "entry {}, in one pass", record.ordinal);
        }

        let unpacked = Self { archive_len: source.len(), sharing: sharing.unwrap_or(0), bytes, was_read };
        println!("{} entries of {} share data; {} were read, {} bytes of {}", unpacked.sharing, unpacked.was_read.len(), unpacked.was_read.iter().filter(|was| **was).count(), bytes, unpacked.archive_len);
        unpacked
    }

    /// The first so many, and no more than a file that shares nothing could hold.
    #[track_caller]
    fn is_bounded(&self) {
        assert!(self.bytes <= 1032 * self.archive_len, "{self:?}");
        assert!(self.was_read[0] && !self.was_read[self.was_read.len() - 1], "{self:?}");
        assert!(self.was_read.is_sorted_by(|a, b| a >= b), "in the directory's order: {self:?}");
    }
}

/// The plain form: 500 entries, 256 KiB each, all of them the same 300 bytes of the file.
/// 131 MB of 24 KB.
#[test]
fn many_entries_that_are_one_unpack_to_a_bounded_amount() {
    let contents = vec![0; 256 * 1024];
    let packed = deflated(&contents);
    let shared = [local_header(b"f", b""), packed.clone()].concat();
    let unpacked = Unpacked::of(zip(shared, (0..500).map(|_| deflated_record(b"f", 0, &contents, packed.len(), 0))));
    assert_eq!(unpacked.sharing, 500);
    unpacked.is_bounded();
    assert!(unpacked.bytes > 1031 * unpacked.archive_len - 256 * 1024, "and it is not less than that: {unpacked:?}");
}

/// The better one (<https://www.bamsoftware.com/hacks/zipbomb/>, "Overlapping files"): each
/// entry has a header of its own, and holds the next one's as text and then its data. No
/// two are the same, and all are sound.
#[test]
fn entries_that_hold_each_other_unpack_to_a_bounded_amount() {
    const ENTRIES: usize = 300;
    let mut contents = vec![0; 256 * 1024];
    let mut packed = deflated(&contents);
    // From the last to the first; what is known of each is where it begins, from the end.
    let mut records = Vec::new();
    for number in (0..ENTRIES).rev() {
        let name = format!("{number:03}");
        let header = local_header(name.as_bytes(), b"");
        records.push((name, crc32fast::hash(&contents), contents.len(), packed.len(), header.len() + packed.len()));
        if number > 0 {
            let len = header.len() as u16;
            packed = [&[0][..], &len.to_le_bytes(), &(!len).to_le_bytes(), &header, &packed].concat();
            contents.splice(0..0, header);
        } else {
            packed = [header, packed].concat();
        }
    }
    let end = packed.len();
    let records = records.into_iter().rev().map(|(name, crc32, size, packed, from_the_end)| {
        let mut record = record(name.as_bytes(), end - from_the_end, Numbers { method: 8, crc32, size: size as u32, mode: 0 });
        record[20..24].copy_from_slice(&(packed as u32).to_le_bytes());
        record
    });
    let unpacked = Unpacked::of(zip(packed, records));
    assert_eq!(unpacked.sharing, ENTRIES as u64);
    unpacked.is_bounded();
}

/// Only those that share: one that has its data for itself is read whatever others do, and
/// one that touches another shares nothing with it.
#[test]
fn an_entry_with_data_of_its_own_is_not_held_to_what_others_share() {
    let contents = vec![0; 256 * 1024];
    let packed = deflated(&contents);
    let one = [local_header(b"f", b""), packed.clone()].concat();
    let own_at = one.len();
    let entry = |at| deflated_record(b"f", at, &contents, packed.len(), 0);
    let archive = zip(one.repeat(2), (0..500).map(|_| entry(0)).chain([entry(own_at)]));
    let unpacked = Unpacked::of(archive);
    assert_eq!(unpacked.sharing, 500);
    assert_eq!(unpacked.was_read[498..], [false, false, true]);

    // Also where the directory has them in another order.
    let unpacked = Unpacked::of(zip(one.repeat(3), [entry(own_at), entry(2 * own_at), entry(0)].into_iter()));
    assert_eq!((unpacked.sharing, unpacked.was_read), (0, vec![true; 3]));
}

/// A size that cannot be true is not taken from the others.
#[test]
fn an_impossible_size_does_not_use_up_what_others_may_unpack_to() {
    let shared = [local_header(b"f", b""), b"data".to_vec()].concat();
    let sound = Numbers { crc32: crc32fast::hash(b"data"), size: 4, ..Numbers::default() };
    let mut liar = record(b"f", 0, sound);
    liar[24..28].copy_from_slice(&0xffff_0000u32.to_le_bytes());
    let archive = zip(shared, [liar, record(b"f", 0, sound)].into_iter());
    let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
    let session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let mut reader = session.into_sequential().unwrap();
    let mut read = || {
        let mut contents = Vec::new();
        let (_, data) = reader.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap();
        data.read_to_end(&mut contents).map(|_| contents).map_err(ArchiveError::from_read_error)
    };
    assert!(matches!(read(), Err(ArchiveError::Damaged { what }) if what.contains("its data ends after 4 bytes")));
    assert_eq!(read(), Ok(b"data".to_vec()));
}

/// The compressed data says itself where it ends, and what the archive counts to it beyond
/// that is not looked at, however much it is.
#[test]
fn what_comes_after_the_end_of_compressed_data_is_not_read() {
    let contents = b"what there is";
    let packed = [deflated(contents), vec![0xff; 10 << 20]].concat();
    let archive = zip([local_header(b"f", b""), packed.clone()].concat(), std::iter::once(deflated_record(b"f", 0, contents, packed.len(), 0)));
    let source = CountingSource { bytes: Arc::new(archive), read: Arc::default(), reads: Arc::default() };
    let session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let mut reader = session.into_sequential().unwrap();
    let mut read = Vec::new();
    reader.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap().1.read_to_end(&mut read).unwrap();
    assert_eq!(read, contents);
    assert!(source.read.load(Ordering::Relaxed) < 1 << 20, "{source:?}", source = source.read);
}

/// Links whose targets are compressed: 64 KiB of one letter are 80 bytes, and a listing
/// reports the target.
#[test]
fn a_links_compressed_target_is_reported_only_if_it_could_be_a_path() {
    let bomb = vec![b'x'; 64 * 1024];
    let path = b"../../a/fairly/long/path/as/paths/go/in/a/fairly/long/path/to/a/file.txt".repeat(3);
    let (mut data, mut records) = (Vec::new(), Vec::new());
    let (packed_bomb, packed_path) = (deflated(&bomb), deflated(&path));
    for (contents, packed) in std::iter::repeat_n((&bomb, &packed_bomb), 5000).chain([(&path, &packed_path)]) {
        records.push(deflated_record(b"l", data.len(), contents, packed.len(), 0o120_777));
        data.extend([local_header(b"l", b""), packed.clone()].concat());
    }
    let cost = Cost::of(zip(data, records.into_iter()));
    assert_eq!(cost.ended, Ok(5001));
    assert_eq!(cost.text, 5001 + path.len() as u64);
}
