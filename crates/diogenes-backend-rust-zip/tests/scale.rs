//! Many entries. The zips are written to a temporary directory as they are
//! generated, and nothing here holds one in memory.

use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::Instant;

use diogenes_archive::{ArchiveBackend, ArchiveError, ArchiveSource, ArchiveSourceReader, JobStageContext};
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
}

impl FileSource {
    fn new(path: &Path) -> Self {
        Self { path: path.to_owned(), len: std::fs::metadata(path).unwrap().len() }
    }
}

#[derive(Debug)]
struct FileReader {
    file: File,
    path: PathBuf,
}

fn located(path: &Path, call: JobSyscall) -> impl Fn(io::Error) -> io::Error {
    let path = JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None };
    move |error| ArchiveError::io(JobSyscallSite { call, path: path.clone() }, &error).into()
}

fn open_reader(path: &Path) -> io::Result<Box<dyn ArchiveSourceReader>> {
    let file = File::open(path).map_err(located(path, JobSyscall::Open))?;
    Ok(Box::new(FileReader { file, path: path.to_owned() }))
}

impl ArchiveSource for FileSource {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        open_reader(&self.path)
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
        open_reader(&self.path)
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
        assert!(matches!(record.check.data_offset, ArchiveReported::Reported(_)));
        if seen == u64::from(count) / 2 {
            wanted = Some(record);
        }
        seen += 1;
        ControlFlow::Continue(())
    };
    let seal = session.list(&mut look, &cx).unwrap();
    let listed = start.elapsed();
    assert_eq!((seen, seal.entries), (count.into(), count.into()));

    let wanted = wanted.unwrap();
    let start = Instant::now();
    let reference = EntryRef { ordinal: wanted.ordinal, check: wanted.check.clone() };
    assert_eq!(session.indexed().unwrap().record(&reference).unwrap(), wanted);
    let one = start.elapsed();

    println!("{count} entries, {} MB: open {opened:.1?}, list {listed:.1?}, one record {one:.1?}", source.len / 1_000_000);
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
