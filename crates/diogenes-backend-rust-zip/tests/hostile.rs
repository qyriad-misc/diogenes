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

use diogenes_archive::{ArchiveBackend, ArchiveSource, ArchiveSourceReader, BackendAttemptError, JobStageContext};
use diogenes_archive_model::{ArchiveOpenOptions, ArchiveReported, BackendRefusal, EntryKind};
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
            Ok(session.list(&mut weigh, &cx)?.entries)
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
    let anomalies = &session.facts().anomalies;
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

/// 16 000 end records, each of which leads to a directory that is none.
#[test]
fn a_comment_full_of_end_records_is_gone_through_once() {
    let end = b"PK\x05\x06".repeat(16_000);
    let cost = Cost::of([vec![0; 100_000], end].concat());
    assert!(matches!(cost.ended, Err(BackendAttemptError::Refused(_))), "{cost:?}");
    assert!(cost.read < 4 * 1024 * 1024, "{cost:?}");
}
