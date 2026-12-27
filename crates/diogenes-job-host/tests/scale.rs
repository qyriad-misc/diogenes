//! A long listing through the whole of it: file, `rust-zip`, engine, host,
//! observer.

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use diogenes_archive_model::{ArchiveOwnHeaders, OwnHeaderComparisonEnd};
use diogenes_job_host::{InProcessJobHost, JobHost, WorkerProcessJobHost};
use diogenes_job_model::{JobEnd, JobOutcome, JobProgressSnapshot};
use diogenes_job_proto::{ArchiveJobEnding, JobEvent, JobObserver};

use processes::{Folder, worker};
use shared::{TemporaryFile, backend, chain, list_spec};

/// A zip of `count` empty files with names of 48, counted by zip64.
fn write_zip(path: &Path, count: u32) {
    let name = |number: u32| format!("folder-{:04}/a-file-of-no-great-size-{number:08}.txt", number / 1000);
    // Version, flags, method, time, date, CRC, two sizes, two lengths.
    let common = |number: u32| [[20u16, 0, 0, 0, 0x5d99].map(u16::to_le_bytes).concat(), vec![0; 12], (name(number).len() as u32).to_le_bytes().to_vec()].concat();

    let mut file = BufWriter::new(File::create(path).unwrap());
    let mut header_places = 0u32;
    for number in 0..count {
        let header = [b"PK\x03\x04", &common(number)[..], name(number).as_bytes()].concat();
        file.write_all(&header).unwrap();
        header_places += header.len() as u32;
    }
    let directory_at = header_places;

    let (mut directory_len, mut header_at) = (0u32, 0u32);
    for number in 0..count {
        let record = [b"PK\x01\x02\x1e\x03", &common(number)[..], &[0; 10], &header_at.to_le_bytes(), name(number).as_bytes()].concat();
        file.write_all(&record).unwrap();
        directory_len += record.len() as u32;
        header_at += 30 + name(number).len() as u32;
    }

    let end_at = u64::from(directory_at) + u64::from(directory_len);
    let counts = [count, count, directory_len, directory_at].map(|number| u64::from(number).to_le_bytes()).concat();
    file.write_all(&[b"PK\x06\x06", &44u64.to_le_bytes()[..], &[45, 0, 45, 0], &[0; 8], &counts].concat()).unwrap();
    file.write_all(&[b"PK\x06\x07\0\0\0\0", &end_at.to_le_bytes()[..], &[1, 0, 0, 0]].concat()).unwrap();
    file.write_all(&[b"PK\x05\x06\0\0\0\0\xff\xff\xff\xff", &directory_len.to_le_bytes()[..], &directory_at.to_le_bytes(), &[0; 2]].concat()).unwrap();
    file.flush().unwrap();
}

/// Looks at each batch and keeps none, as the store's inbox hands them on.
#[derive(Debug)]
struct CountingObserver {
    started: Instant,
    entries: AtomicU64,
    batches: AtomicU64,
    snapshots: AtomicU64,
    first_batch_after_micros: AtomicU64,
    listed_after_micros: AtomicU64,
}

impl JobObserver for CountingObserver {
    fn progress(&self, _: &JobProgressSnapshot) {
        self.snapshots.fetch_add(1, Ordering::Relaxed);
    }

    fn event(&self, event: &JobEvent) {
        if let JobEvent::Entries(batch) = event {
            assert!(batch.len() <= 4096);
            assert_eq!(batch[0].ordinal, self.entries.fetch_add(batch.len() as u64, Ordering::Relaxed), "in order, none missing");
            if self.batches.fetch_add(1, Ordering::Relaxed) == 0 {
                self.first_batch_after_micros.store(self.started.elapsed().as_micros() as u64, Ordering::Relaxed);
            }
        }
        if let JobEvent::Listed(listing) = event {
            assert_eq!(listing.seal.entries, self.entries.load(Ordering::Relaxed));
            self.listed_after_micros.store(self.started.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
    }

    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
}

fn go_through(host: &dyn JobHost, zip: &TemporaryFile, count: u32) {
    reset_peak_memory();
    let before = peak_memory_mib();
    let started = Instant::now();
    let observer = Arc::new(CountingObserver {
        started,
        entries: AtomicU64::new(0),
        batches: AtomicU64::new(0),
        snapshots: AtomicU64::new(0),
        first_batch_after_micros: AtomicU64::new(0),
        listed_after_micros: AtomicU64::new(0),
    });

    let handle = host.start(list_spec(&zip.0, chain([backend("rust-zip")], vec![])), observer.clone());
    let start_took = started.elapsed();
    let end = handle.wait();
    let took = started.elapsed();
    let peak = peak_memory_mib();

    let (JobEnd::Reported(JobOutcome::Completed { .. }), Some(ArchiveJobEnding::Reported(archive))) = (&end.end, &end.archive) else { panic!("{end:?}") };
    let [entries, batches, snapshots, first_batch, listed] =
        [&observer.entries, &observer.batches, &observer.snapshots, &observer.first_batch_after_micros, &observer.listed_after_micros].map(|count| count.load(Ordering::Relaxed));
    let compared = ArchiveOwnHeaders::Compared { entries: count.into(), disagree: Default::default(), end: OwnHeaderComparisonEnd::Finished };
    assert_eq!((entries, &archive.own_headers), (count.into(), &compared));
    println!("{count} entries in {took:.1?}; `start` took {start_took:.1?}, the first batch came after {:.1?}, and `Listed` after {:.1?}", Duration::from_micros(first_batch), Duration::from_micros(listed));
    println!("  {batches} batches, {snapshots} snapshots; peak memory {peak:?} MiB, {before:?} before");
    if let (Some(peak), Some(before)) = (peak, before) {
        // Held, a million records would be most of a gigabyte (0014).
        assert!(peak - before < 128, "{before} MiB before, {peak} at most");
    }
}

fn with_workers(folder: &Folder) -> WorkerProcessJobHost {
    WorkerProcessJobHost::with(folder.config(worker()))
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

#[test]
fn a_long_listing_arrives_whole_and_is_not_held() {
    let zip = TemporaryFile::named("many.zip");
    write_zip(&zip.0, 70_000);
    go_through(&InProcessJobHost::new(), &zip, 70_000);
    go_through(&with_workers(&Folder::new()), &zip, 70_000);
}

/// For measuring, as `docs/research/listing-job-scale.md` did:
///
/// ```text
/// cargo test --release -p diogenes-job-host --test scale -- --ignored --nocapture
/// ```
#[test]
#[ignore = "writes 170 MB and measures; run it by name, in a release build"]
fn a_million_entries() {
    let zip = TemporaryFile::named("million.zip");
    write_zip(&zip.0, 1_000_000);
    let host = InProcessJobHost::new();
    for _ in 0..6 {
        go_through(&host, &zip, 1_000_000);
    }
    println!("and with a worker, whose own memory is not in these numbers:");
    let folder = Folder::new();
    let host = with_workers(&folder);
    for _ in 0..6 {
        go_through(&host, &zip, 1_000_000);
    }
}
