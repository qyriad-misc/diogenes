//! How fast it is, and what it takes in memory. What came of it on which machine is in
//! `docs/research/extraction-throughput.md`:
//!
//! ```text
//! TMPDIR=<on the disk to measure> cargo test --release -p diogenes-job-engine --lib \
//!     throughput -- --ignored --nocapture --test-threads=1
//! ```

use diogenes_archive::testing::ToyArchive;
use diogenes_job_proto::JobStagedLimit;

use super::super::*;
use super::support::*;

const FAN_OUT: fn(u32) -> JobPipelineShape = |workers| JobPipelineShape::PerEntryFanOut { workers, closers: 0 };

/// The median of three, of the whole job: opening, gathering, extracting, committing,
/// removing the staging directory.
fn measure(what: &str, bytes: &[u8], shape: JobPipelineShape, overrides: JobPlanOverrides) {
    let mut took: Vec<f64> = (0..3)
        .map(|_| {
            let mut setting = Setting::new(&ToyArchive::independent());
            std::fs::write(setting.scratch.0.join("archive.toy"), bytes).unwrap();
            std::fs::File::open(setting.scratch.0.join("archive.toy")).unwrap().sync_all().unwrap();
            setting.request.plan_overrides = JobPlanOverrides { shape: Some(shape), ..overrides.clone() };
            let ran = setting.run();
            assert_eq!(ran.report().entries_left_out, 0);
            ran.took.as_secs_f64()
        })
        .collect();
    took.sort_by(f64::total_cmp);
    println!("{what:<34} {shape:<52?} {:>7.2} s  ({:.2}–{:.2})", took[1], took[0], took[2], shape = format!("{shape:?}"));
}

#[test]
#[ignore = "minutes, and gigabytes of disk"]
fn throughput_of_many_small_files() {
    const FILES: usize = 100_000;
    let contents = vec![b'x'; 4096];
    let fill = |archive| (0..FILES).fold(archive, |archive: ToyArchive, number| archive.file(format!("d{}/f{number}", number / 1000), &contents)).to_bytes();
    let independent = fill(ToyArchive::independent());
    for workers in [1, 2, 4, 8] {
        measure("100 000 files of 4 KiB", &independent, FAN_OUT(workers), Default::default());
    }
    drop(independent);
    let sequential = fill(ToyArchive::sequential());
    for writers in [1, 4] {
        measure("the same, read in order", &sequential, JobPipelineShape::SequentialDecode { writers }, Default::default());
    }
}

/// The same files made, filled, closed and renamed by threads that do nothing else: what
/// the file system leaves for an engine to be slower than.
#[test]
#[ignore = "minutes, and gigabytes of disk"]
fn throughput_of_the_file_system_alone() {
    use std::io::Write as _;
    for threads in [1, 2, 4, 8] {
        let mut took: Vec<f64> = (0..3)
            .map(|_| {
                let scratch = Scratch::new();
                let (staged, there) = (scratch.0.join("staged"), scratch.0.join("there"));
                for folder in 0..100 {
                    std::fs::create_dir_all(staged.join(format!("d{folder}"))).unwrap();
                    std::fs::create_dir_all(there.join(format!("d{folder}"))).unwrap();
                }
                let next = std::sync::atomic::AtomicUsize::new(0);
                let started = std::time::Instant::now();
                std::thread::scope(|scope| {
                    for _ in 0..threads {
                        scope.spawn(|| loop {
                            let number = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            if number >= 100_000 {
                                break;
                            }
                            let name = format!("d{}/f{number}", number / 1000);
                            std::fs::File::create_new(staged.join(&name)).unwrap().write_all(&[b'x'; 4096]).unwrap();
                            std::fs::rename(staged.join(&name), there.join(&name)).unwrap();
                        });
                    }
                });
                started.elapsed().as_secs_f64()
            })
            .collect();
        took.sort_by(f64::total_cmp);
        println!("no engine, 100 000 files of 4 KiB, {threads} threads {:>7.2} s  ({:.2}–{:.2})", took[1], took[0], took[2]);
    }
}

#[test]
#[ignore = "minutes, and gigabytes of disk"]
fn throughput_of_a_few_large_files() {
    let contents = vec![b'x'; 256 << 20];
    let archive = (0..4).fold(ToyArchive::independent(), |archive, number| archive.file(format!("f{number}"), &contents)).to_bytes();
    drop(contents);
    let not_in_the_lane = || JobPlanOverrides { stream_threshold: Some(u64::MAX), ..Default::default() };
    measure("4 of 256 MiB, lane", &archive, FAN_OUT(1), Default::default());
    measure("the same, not in the lane", &archive, FAN_OUT(1), not_in_the_lane());
    measure("the same, not in the lane", &archive, FAN_OUT(2), not_in_the_lane());
    measure("the same, not in the lane", &archive, FAN_OUT(4), not_in_the_lane());
}

/// Peak memory, of a job alone: `cargo test … memory` runs one at a time. The toy backend
/// holds about 200 bytes for each entry itself.
#[test]
#[ignore = "a million files"]
#[cfg(target_os = "linux")]
fn memory_with_a_million_entries() {
    let peak = || {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        status.lines().find_map(|line| line.strip_prefix("VmHWM:")).unwrap().trim().to_owned()
    };
    let setting = {
        let archive = (0..1_000_000).fold(ToyArchive::independent(), |archive, number| archive.file(format!("folder/{number:07}"), ""));
        Setting::new(&archive)
    };
    // Forget the peak that making the archive reached.
    std::fs::write("/proc/self/clear_refs", "5").unwrap();
    println!("before: {}", peak());
    // Nothing is written, so that it is over soon; what is remembered is the same but for
    // the names, which the next has.
    let ran = setting.test(|_| vec![]);
    println!("a test of 1 000 000 entries: {} in {:?}", peak(), ran.took);

    let archive = (0..1_000_000).fold(ToyArchive::independent(), |archive, number| archive.file(format!("folder/{number:07}"), ""));
    let mut setting = Setting::new(&archive).put("folder/x", "").unattended();
    drop(archive);
    setting.tuning.max_staged_uncommitted = JobStagedLimit { bytes: u64::MAX, entries: u64::MAX };
    std::fs::write("/proc/self/clear_refs", "5").unwrap();
    println!("before: {}", peak());
    let ran = setting.run();
    println!("an extraction of 1 000 000 entries: {} in {:?}", peak(), ran.took);
    assert_eq!(ran.counts(), (1_000_000, 0));
}
