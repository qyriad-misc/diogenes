// Which build this is. Included by the build scripts of `diogenes-job-host` and
// `diogenes-job`, so that the two work out the same.
//
// The app and its worker are never compiled by one invocation of Cargo (0009 D7.2),
// so a number made up at build time would always differ, and the version never
// would. What decides whether the two understand each other, and mean the same by it,
// is the source they were made of: this is a digest of the sources of every crate
// a job runs through. A stale worker in `target/` is found out by it too.

use std::path::{Path, PathBuf};

/// Crates beside this one whose names begin so.
const A_JOB_RUNS_THROUGH: &[&str] = &["diogenes-job", "diogenes-archive", "diogenes-backend-"];

pub fn tell_cargo_the_build_id() {
    let this_crate = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo says where the crate is"));
    let crates = this_crate.parent().expect("a crate is in `crates/`");

    let mut files = Vec::new();
    for directory in entries_of(crates) {
        let name = directory.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if A_JOB_RUNS_THROUGH.iter().any(|prefix| name.starts_with(prefix)) {
            let sources = directory.join("src");
            println!("cargo:rerun-if-changed={}", sources.display());
            files_under(&sources, &mut files);
        }
    }

    // FNV-1a 64: std has no digest that it promises to keep, and this one need
    // only tell builds apart that nobody made to look alike.
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |bytes: &[u8]| {
        for byte in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
            digest = (digest ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for file in files {
        // Relative, and with one kind of separator: two checkouts are one build.
        let name = file.strip_prefix(crates).expect("it was found there").to_string_lossy().replace('\\', "/");
        add(name.as_bytes());
        add(&std::fs::read(&file).unwrap_or_else(|error| panic!("{} cannot be read: {error}", file.display())));
    }
    println!("cargo:rustc-env=DIOGENES_JOB_BUILD_ID={}+{digest:016x}", std::env::var("CARGO_PKG_VERSION").expect("Cargo says the version"));
}

fn entries_of(directory: &Path) -> Vec<PathBuf> {
    let listing = std::fs::read_dir(directory).unwrap_or_else(|error| panic!("{} cannot be listed: {error}", directory.display()));
    let mut entries: Vec<PathBuf> = listing.map(|entry| entry.expect("listed").path()).collect();
    entries.sort();
    entries
}

fn files_under(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in entries_of(directory) {
        if entry.is_dir() {
            files_under(&entry, files);
        } else if entry.extension().is_some_and(|extension| extension == "rs") {
            files.push(entry);
        }
    }
}
