//! Many entries. The zips are written to a temporary directory as they are
//! generated, and nothing here holds one in memory.

use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use diogenes_archive::{ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSource, ArchiveSourceReader, JobStageContext};
use diogenes_archive_model::{ArchiveOpenOptions, ArchiveReported, EntryRef};
use diogenes_backend_rust_zip::RustZipBackend;
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobTimestamp, JobWireOsString, JobWirePath};

/// A zip of `count` files of 16 bytes, as a small stored file is written by
/// everyone. `zip64`: the count is in a zip64 end record; without one it is
/// written as 16 bits, whatever was lost.
fn write_zip(path: &Path, count: u32, zip64: bool) {
    let name = |number: u32| format!("folder-{:04}/a-file-of-no-great-size-{number:08}.txt", number / 1000);
    let data = |number: u32| format!("{number:016}");
    // As in the corpus' generator, a bit at a time, is too slow for this many.
    let crc = |number: u32| crc32fast::hash(data(number).as_bytes());
    let common = |number: u32| [[20u16, 0, 0, 0, 0x5d99].map(u16::to_le_bytes).concat(), [crc(number), 16, 16].map(u32::to_le_bytes).concat()].concat();
    let lengths = |number: u32| [name(number).len() as u16, 0].map(u16::to_le_bytes).concat();

    let mut file = BufWriter::new(File::create(path).unwrap());
    let mut at = 0u32;
    for number in 0..count {
        let entry = [b"PK\x03\x04", &common(number)[..], &lengths(number), name(number).as_bytes(), data(number).as_bytes()].concat();
        file.write_all(&entry).unwrap();
        at += entry.len() as u32;
    }

    let directory_at = at;
    let mut header_at = 0u32;
    for number in 0..count {
        let attributes = (0o100_644u32 << 16).to_le_bytes();
        let record = [
            b"PK\x01\x02\x1e\x03",
            &common(number)[..],
            &lengths(number),
            &[0; 6],
            &attributes,
            &header_at.to_le_bytes(),
            name(number).as_bytes(),
        ]
        .concat();
        file.write_all(&record).unwrap();
        at += record.len() as u32;
        header_at += 30 + (name(number).len() + data(number).len()) as u32;
    }

    let directory_len = at - directory_at;
    let mut short_count = count as u16;
    if zip64 {
        short_count = u16::MAX;
        let counts = [count, count, directory_len, directory_at].map(|number| u64::from(number).to_le_bytes()).concat();
        file.write_all(&[b"PK\x06\x06", &44u64.to_le_bytes()[..], &[45, 0, 45, 0], &[0; 8], &counts].concat()).unwrap();
        file.write_all(&[b"PK\x06\x07\0\0\0\0", &u64::from(at).to_le_bytes()[..], &[1, 0, 0, 0]].concat()).unwrap();
    }
    let end = [&b"PK\x05\x06\0\0\0\0"[..], &[short_count; 2].map(u16::to_le_bytes).concat(), &directory_len.to_le_bytes(), &directory_at.to_le_bytes(), &[0; 2]];
    file.write_all(&end.concat()).unwrap();
    file.flush().unwrap();
}

/// Deleted when dropped, also by a failing test.
#[derive(Debug)]
struct TemporaryZip(PathBuf);

impl TemporaryZip {
    fn of(count: u32, zip64: bool) -> Self {
        let zip = Self(std::env::temp_dir().join(format!("diogenes-{}-{count}-{zip64}.zip", std::process::id())));
        write_zip(&zip.0, count, zip64);
        zip
    }
}

impl Drop for TemporaryZip {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A file as the engine will hand it over: each error with its site.
#[derive(Debug)]
struct FileSource {
    path: PathBuf,
    len: u64,
    each_read: Arc<ReadsOfAFile>,
}

/// How often the file was read, and what each time costs beside what the disk takes: a share
/// imitated by sleeping, which is no measurement of one.
#[derive(Debug, Default)]
struct ReadsOfAFile {
    count: AtomicU64,
    delay: Duration,
}

impl FileSource {
    fn new(path: &Path) -> Self {
        Self::with_a_delay(path, Duration::ZERO)
    }

    fn with_a_delay(path: &Path, delay: Duration) -> Self {
        Self { path: path.to_owned(), len: std::fs::metadata(path).unwrap().len(), each_read: Arc::new(ReadsOfAFile { count: AtomicU64::new(0), delay }) }
    }

    // What measures runs on Linux alone, as `dd` with `oflag=nocache` does.
    #[cfg(target_os = "linux")]
    fn reads(&self) -> u64 {
        self.each_read.count.load(Ordering::Relaxed)
    }
}

#[derive(Debug)]
struct FileReader {
    file: File,
    path: PathBuf,
    each_read: Arc<ReadsOfAFile>,
}

fn located(path: &Path, call: JobSyscall) -> impl Fn(io::Error) -> io::Error {
    let path = JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None };
    move |error| ArchiveError::io(JobSyscallSite { call, path: path.clone() }, &error).into()
}

fn open_reader(path: &Path, each_read: &Arc<ReadsOfAFile>) -> io::Result<Box<dyn ArchiveSourceReader>> {
    let file = File::open(path).map_err(located(path, JobSyscall::Open))?;
    Ok(Box::new(FileReader { file, path: path.to_owned(), each_read: each_read.clone() }))
}

impl ArchiveSource for FileSource {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        open_reader(&self.path, &self.each_read)
    }

    fn local_path(&self) -> Option<&Path> {
        Some(&self.path)
    }

    fn len(&self) -> u64 {
        self.len
    }

    fn modified(&self) -> Option<JobTimestamp> {
        None
    }
}

impl Read for FileReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.each_read.count.fetch_add(1, Ordering::Relaxed);
        if !self.each_read.delay.is_zero() {
            std::thread::sleep(self.each_read.delay);
        }
        self.file.read(buffer).map_err(located(&self.path, JobSyscall::Read))
    }
}

impl Seek for FileReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.seek(to).map_err(located(&self.path, JobSyscall::Read))
    }
}

impl ArchiveSourceReader for FileReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        open_reader(&self.path, &self.each_read)
    }
}

/// Lists without keeping anything, and says how long each part took.
fn go_through(zip: &TemporaryZip, count: u32) {
    let source = FileSource::new(&zip.0);
    let cx = JobStageContext::detached();
    reset_peak_memory();
    let before = peak_memory_mib();

    let start = Instant::now();
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
    let opened = start.elapsed();
    assert_eq!(session.facts().anomalies, []);

    let start = Instant::now();
    let (mut seen, mut wanted) = (0, None);
    let mut look = |record: diogenes_archive_model::EntryRecord| {
        assert_eq!(record.ordinal, seen);
        assert!(matches!(record.check.entry_offset, ArchiveReported::Reported(_)));
        if seen == u64::from(count) / 2 {
            wanted = Some(record);
        }
        seen += 1;
        ControlFlow::Continue(())
    };
    let seal = session.list(&mut look, &cx).unwrap().seal;
    let listed = start.elapsed();
    assert_eq!((seen, seal.entries), (count.into(), count.into()));

    let wanted = wanted.unwrap();
    let start = Instant::now();
    let reference = EntryRef { ordinal: wanted.ordinal, check: wanted.check.clone() };
    assert_eq!(session.indexed().unwrap().record(&reference).unwrap(), wanted);
    let one = start.elapsed();

    let start = Instant::now();
    let mut contents = Vec::new();
    session.indexed().unwrap().open_entry(&reference, &ArchiveSecrets::NotAsked).unwrap().read_to_end(&mut contents).unwrap();
    let read = start.elapsed();
    assert_eq!(contents, format!("{:016}", count / 2).as_bytes());

    println!("{count} entries, {} MB: open {opened:.1?}, list {listed:.1?}, one record {one:.1?}, its contents {read:.1?}", source.len / 1_000_000);
    println!("  memory, in MiB: {before:?} before opening, at most {:?} until now", peak_memory_mib());
}

/// `VmHWM`; `None` where there is no `/proc`.
fn peak_memory_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    Some(line.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()? / 1024)
}

/// So that writing the zip does not count. proc_pid_clear_refs(5).
fn reset_peak_memory() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

/// More than 16 bits can count, with zip64 and as some writers do it without.
#[test]
fn seventy_thousand_entries_are_all_listed_whichever_way_they_are_counted() {
    for zip64 in [true, false] {
        go_through(&TemporaryZip::of(70_000, zip64), 70_000);
    }
}

/// For measuring, as `docs/research/zip-listing-scale.md` did:
///
/// ```text
/// cargo test --release -p diogenes-backend-rust-zip --test scale -- --ignored --nocapture
/// ```
#[test]
#[ignore = "writes 160 MB and measures; run it by name, in a release build"]
fn a_million_entries() {
    let zip = TemporaryZip::of(1_000_000, true);
    for _ in 0..3 {
        go_through(&zip, 1_000_000);
    }
}

/// What comes out of an entry in a second, decoded and checked, on one thread: large ones,
/// and many small ones, whose cost is in getting to each. Nothing is written anywhere.
///
/// ```text
/// cargo test --release -p diogenes-backend-rust-zip --test scale reading_speed -- --ignored --nocapture
/// ```
#[test]
#[ignore = "measures; run it by name, in a release build"]
fn reading_speed() {
    // Some of it packs well and some not at all, as in most files.
    let mut state = 1u64;
    let mut noise = || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        state >> 33
    };
    let mut text = Vec::new();
    while text.len() < 256 << 20 {
        text.extend(format!("{:x} of the lines in this file, and {} more\n", noise(), noise() % 1000).as_bytes());
    }

    for (what, method, len, count) in [
        ("large, stored", 0, 256 << 20, 1),
        ("large, deflated", 8, 256 << 20, 1),
        ("4 KiB, stored", 0, 4096, 100_000),
        ("4 KiB, deflated", 8, 4096, 100_000),
        ("100 bytes, deflated", 8, 100, 500_000),
    ] {
        let zip = TemporaryZip(std::env::temp_dir().join(format!("diogenes-{}-speed.zip", std::process::id())));
        write_zip_of(&zip.0, method, (0..count).map(|index| &text[index * 97 % (text.len() - len + 1)..][..len]));
        let source = FileSource::new(&zip.0);
        let cx = JobStageContext::detached();
        let start = Instant::now();
        let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
        let opened = start.elapsed();
        let mut entries = Vec::new();
        let mut keep = |record: diogenes_archive_model::EntryRecord| {
            entries.push(EntryRef { ordinal: record.ordinal, check: record.check });
            ControlFlow::Continue(())
        };
        session.list(&mut keep, &cx).unwrap();

        let mut buffer = vec![0; 1 << 20];
        let mut read_all = |data: &mut dyn Read| -> u64 {
            let mut bytes = 0;
            loop {
                match data.read(&mut buffer).unwrap() {
                    0 => return bytes,
                    count => bytes += count as u64,
                }
            }
        };
        let expected = (len * count) as u64;
        let start = Instant::now();
        let reader = session.indexed().unwrap();
        assert_eq!(entries.iter().map(|entry| read_all(&mut *reader.open_entry(entry, &ArchiveSecrets::NotAsked).unwrap())).sum::<u64>(), expected);
        let one_by_one = start.elapsed();

        let mut reader = session.into_sequential().unwrap();
        let mut bytes = 0;
        let start = Instant::now();
        while let Some((_, data)) = reader.next_entry(&ArchiveSecrets::NotAsked).unwrap() {
            bytes += read_all(data);
        }
        let in_one_pass = start.elapsed();
        assert_eq!(bytes, expected);

        let speed = |took: std::time::Duration| format!("{took:.2?}, {:.0} MB/s, {:.1?} each", expected as f64 / 1e6 / took.as_secs_f64(), took / count as u32);
        println!("{what}, {count} in {} MB, opened in {opened:.1?}: one by one {}; in one pass {}", source.len / 1_000_000, speed(one_by_one), speed(in_one_pass));
    }
}

/// How long somebody waits who opens an archive, which is until its listing has its seal, and how
/// long the disk is busy after that (0037). `TMPDIR` has to be on the disk that is meant.
///
/// ```text
/// cargo test --release -p diogenes-backend-rust-zip --test scale until_the_seal -- --ignored --nocapture
/// ```
#[test]
#[ignore = "writes 3.4 GB at a time and measures; run it by name, in a release build"]
#[cfg(target_os = "linux")]
fn until_the_seal_and_until_all_is_compared() {
    let zip = TemporaryZip(std::env::temp_dir().join(format!("diogenes-{}-seal.zip", std::process::id())));
    for (count, len) in [(100_000, 16), (1_000_000, 16), (20_000, 64 << 10), (100_000, 33 << 10)] {
        if len == 16 {
            write_zip(&zip.0, count, true);
        } else {
            write_zip_of(&zip.0, 0, (0..count).map(|_| &[b'x'; 64 << 10][..len]));
        }
        let ms = Duration::from_millis(1);
        for (what, is_dropped, delay) in [("in memory", false, None), ("in memory", false, None), ("not in memory", true, None), ("not in memory", true, None), ("1 ms for each read", true, Some(ms))] {
            if is_dropped {
                drop_from_the_page_cache(&zip.0);
            }
            let source = FileSource::with_a_delay(&zip.0, delay.unwrap_or_default());
            let cx = JobStageContext::detached();
            let start = Instant::now();
            let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
            let (opened, reads_to_open) = (start.elapsed(), source.reads());
            let mut last = None;
            let mut keep_last = |record: diogenes_archive_model::EntryRecord| {
                last = Some(EntryRef { ordinal: record.ordinal, check: record.check });
                ControlFlow::Continue(())
            };
            let seal = session.list(&mut keep_last, &cx).unwrap().seal;
            assert_eq!(seal.entries, u64::from(count));
            let (listed, reads_to_list) = (start.elapsed(), source.reads());

            let start = Instant::now();
            let read = io::copy(&mut *session.indexed().unwrap().open_entry(&last.unwrap(), &ArchiveSecrets::NotAsked).unwrap(), &mut io::sink()).unwrap();
            assert_eq!(read, len as u64);
            let (one, reads_of_one) = (start.elapsed(), source.reads());

            let start = Instant::now();
            let mut compared = 0;
            let mut count_them = |_, disagrees: diogenes_archive_model::EntryOwnHeaderDisagreement| {
                assert!(!disagrees.is_any());
                compared += 1;
                ControlFlow::Continue(())
            };
            session.compare_own_headers(&mut count_them, &cx).unwrap();
            assert_eq!(compared, count);
            println!(
                "{count} entries of {len} bytes, {} MB, {what}: open {opened:.1?} ({reads_to_open} reads), to the seal {listed:.1?} ({reads_to_list}), \
                 then one entry {one:.1?} ({}), then the comparison {:.1?} ({})",
                source.len / 1_000_000,
                reads_of_one - reads_to_list,
                start.elapsed(),
                source.reads() - reads_of_one,
            );
        }
    }
}

/// What it costs to open one entry of many that are not small, when nothing of the archive
/// is in memory: `open` reads each one's own header, and they are far apart. `TMPDIR` has
/// to be on the disk that is meant.
#[test]
#[ignore = "writes 1.3 GB and measures; run it by name, in a release build"]
#[cfg(target_os = "linux")]
fn one_entry_of_an_archive_that_is_not_in_memory() {
    let zip = TemporaryZip(std::env::temp_dir().join(format!("diogenes-{}-cold.zip", std::process::id())));
    let contents = vec![b'x'; 64 << 10];
    write_zip_of(&zip.0, 0, (0..20_000).map(|_| &contents[..]));
    for what in ["not in memory", "not in memory", "in memory"] {
        if what == "not in memory" {
            drop_from_the_page_cache(&zip.0);
        }
        let source = FileSource::new(&zip.0);
        let cx = JobStageContext::detached();
        let start = Instant::now();
        let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
        let opened = start.elapsed();
        let mut wanted = None;
        let mut find = |record: diogenes_archive_model::EntryRecord| {
            wanted = Some(EntryRef { ordinal: record.ordinal, check: record.check });
            ControlFlow::Continue(())
        };
        session.list(&mut find, &cx).unwrap();
        let start = Instant::now();
        let read = std::io::copy(&mut *session.indexed().unwrap().open_entry(&wanted.unwrap(), &ArchiveSecrets::NotAsked).unwrap(), &mut io::sink()).unwrap();
        assert_eq!(read, contents.len() as u64);
        println!("20000 entries of 64 KiB, {what}: open {opened:.1?}, the contents of one {:.1?}", start.elapsed());
    }
}

/// dd(1): "nocache: Request to drop cache", for the whole file if there is no count. It is a
/// request; whoever measures looks at whether it took longer.
#[cfg(target_os = "linux")]
fn drop_from_the_page_cache(path: &Path) {
    let of = format!("of={}", path.display());
    assert!(std::process::Command::new("dd").args([&of, "oflag=nocache", "conv=notrunc,fdatasync", "count=0", "status=none"]).status().unwrap().success());
}

/// What it costs that every reading of a disputed archive is tried before it is offered (0031
/// item 1; its "Deferred", 2): the same archive as it is, with two readings, and with four.
/// Each reading is nearly all of it. `TMPDIR` has to be on the disk that is meant.
///
/// ```text
/// cargo test --release -p diogenes-backend-rust-zip --test scale the_readings -- --ignored --nocapture
/// ```
#[test]
#[ignore = "writes 3.4 GB at a time and measures; run it by name, in a release build"]
#[cfg(target_os = "linux")]
fn the_readings_of_a_disputed_archive() {
    use diogenes_archive::BackendAttemptError;
    use diogenes_archive_model::ArchiveReadingChoice;

    let zip = TemporaryZip(std::env::temp_dir().join(format!("diogenes-{}-disputed.zip", std::process::id())));
    // The second have their headers too far apart for reading ahead to serve several.
    for (count, len) in [(100_000, 16), (20_000, 64 << 10), (100_000, 33 << 10)] {
        let contents = vec![b'x'; len];
        write_zip_of(&zip.0, 0, (0..count).map(|_| &contents[..]));
        for readings in [1, 2, 4] {
            if readings > 1 {
                lead_elsewhere_too(&zip.0, readings);
            }
            for is_in_memory in [false, false, true, true] {
                let mut took = Vec::new();
                for reading in [ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred] {
                    if !is_in_memory {
                        drop_from_the_page_cache(&zip.0);
                    }
                    let source = FileSource::new(&zip.0);
                    let start = Instant::now();
                    let opened = RustZipBackend.open(&source, &ArchiveOpenOptions { reading, ..Default::default() }, &JobStageContext::detached());
                    took.push(start.elapsed());
                    match opened {
                        Err(BackendAttemptError::Disputed(dispute)) => assert_eq!((reading, dispute.readings.len()), (ArchiveReadingChoice::Undisputed, readings)),
                        opened => assert!(opened.is_ok() && (readings == 1 || reading == ArchiveReadingChoice::Preferred)),
                    }
                }
                println!("{count} entries of {len} bytes, readings: {readings}, in memory: {is_in_memory}: open {:.3?}, as preferred {:.3?}", took[0], took[1]);
            }
        }
    }
}

/// Gives a zip of [`write_zip_of`] an end that leads to so many places in its directory, each at
/// one of its first records and each whole from there on. By length it is always the
/// earlier one, or what the two differ by would be taken for something in front of the archive.
#[cfg(target_os = "linux")]
fn lead_elsewhere_too(path: &Path, readings: usize) {
    let bytes = |number: usize| u32::try_from(number).unwrap().to_le_bytes();
    let mut file = File::options().read(true).write(true).open(path).unwrap();
    let (mut header, mut end) = ([0; 30], [0; 22]);
    file.read_exact(&mut header).unwrap();
    file.seek(SeekFrom::End(-22)).unwrap();
    file.read_exact(&mut end).unwrap();
    // All names are of one length, and so are the records.
    let record = 46 + usize::from(u16::from_le_bytes([header[26], header[27]]));
    let stated = u32::from_le_bytes(end[16..20].try_into().unwrap()) as usize;
    let end_at = file.metadata().unwrap().len() as usize - 22;
    // An archive that has been given two by this says the second record's place.
    let first = if readings == 4 { stated - record } else { stated };
    let len = end_at - first;
    let end = match readings {
        2 => [b"PK\x05\x06", &[0; 8][..], &bytes(len), &bytes(first + record), &[0; 2]].concat(),
        4 => {
            let wide = |number: usize| (number as u64).to_le_bytes();
            let zip64 = [b"PK\x06\x06", &44u64.to_le_bytes()[..], &[45, 0, 45, 0], &[0; 24], &wide(len), &wide(first + record)].concat();
            let locator = [b"PK\x06\x07\0\0\0\0", &wide(end_at)[..], &[1, 0, 0, 0]].concat();
            let old = [b"PK\x05\x06", &[0; 8][..], &bytes(len - 2 * record), &bytes(first + 3 * record), &[0; 2]].concat();
            [zip64, locator, old].concat()
        }
        other => panic!("{other} readings are not to be had"),
    };
    file.seek(SeekFrom::Start(end_at as u64)).unwrap();
    file.write_all(&end).unwrap();
}

fn write_zip_of<'a>(path: &Path, method: u16, contents: impl Iterator<Item = &'a [u8]>) {
    let mut file = BufWriter::new(File::create(path).unwrap());
    let (mut at, mut directory, mut count) = (0u32, Vec::new(), 0u32);
    for contents in contents {
        let packed = match method {
            0 => contents.to_vec(),
            _ => {
                let mut packed = Vec::with_capacity(contents.len() + 1024);
                flate2::Compress::new(flate2::Compression::new(6), false).compress_vec(contents, &mut packed, flate2::FlushCompress::Finish).unwrap();
                packed
            }
        };
        let name = format!("folder-{:04}/a-file-of-no-great-size-{count:08}.txt", count / 1000);
        let common = [
            [20, 0, method, 0, 0x5d99].map(u16::to_le_bytes).concat(),
            [crc32fast::hash(contents), packed.len() as u32, contents.len() as u32].map(u32::to_le_bytes).concat(),
            [name.len() as u16, 0].map(u16::to_le_bytes).concat(),
        ]
        .concat();
        file.write_all(&[b"PK\x03\x04", &common[..], name.as_bytes(), &packed].concat()).unwrap();
        directory.extend([b"PK\x01\x02\x1e\x03", &common[..], &[0; 6], &(0o100_644u32 << 16).to_le_bytes(), &at.to_le_bytes(), name.as_bytes()].concat());
        at += (30 + name.len() + packed.len()) as u32;
        count += 1;
    }
    file.write_all(&directory).unwrap();
    file.write_all(&[b"PK\x05\x06\0\0\0\0", &[count as u16; 2].map(u16::to_le_bytes).concat()[..], &(directory.len() as u32).to_le_bytes(), &at.to_le_bytes(), &[0; 2]].concat()).unwrap();
    file.flush().unwrap();
}
