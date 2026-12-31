//! Nothing in this crate makes, moves, links or removes a file but `commit/` and
//! `destination_root.rs` (0016 item 3.1). Read from the source, since a function that is
//! never called in a test would be found by nobody.
//!
//! What another module may take from a crate that can do such things is listed, and not
//! what it may not: a way that nobody has thought of is then refused as well.

use std::fs;
use std::path::{Path, PathBuf};

/// Whose work it is.
const MAY: [&str; 2] = ["commit", "destination_root.rs"];

/// What may follow `fs::`, `std::fs::` and `rustix::fs::` elsewhere: it looks, reads, or
/// changes a file that is open already.
const LOOKS: [&str; 13] = [
    "File", "FileExt", "Metadata", "MetadataExt", "symlink_metadata", "metadata", "read_link", "read_to_string", "read_dir", "canonicalize", "fallocate", "FallocateFlags", "statvfs",
];
/// And of `rustix::fs`, in a `use` with braces.
const LOOKS_BY_RUSTIX: [&str; 8] = ["AtFlags", "CWD", "StatxFlags", "major", "minor", "statx", "statfs", "FileTypeExt"];

/// What makes a file whoever offers it, as a word of its own.
const MAKES: [&str; 31] = [
    "OpenOptions", "OpenOptionsExt", "ReplaceFileW", "SetFileInformationByHandle", "DirBuilder", "create_new", "create_dir", "create_dir_all", "hard_link", "soft_link", "symlink", "symlink_file", "symlink_dir", "remove_file", "remove_dir",
    "remove_dir_all", "rename", "set_permissions", "openat", "openat2", "mkdirat", "linkat", "symlinkat", "unlinkat", "renameat", "renameat_with", "CreateFileW", "MoveFileExW",
    "NtCreateFile", "CopyFileExW", "asm",
];

/// Opens a volume and no file, for no access at all: to ask which disk it is on. And on macOS a file for reading, without waiting
/// for whoever would write to it: to ask what it is called.
const ASKS: [(&str, &str); 6] = [
    ("device/linux.rs", "use rustix::fs::{AtFlags, CWD, StatVfs, StatxFlags, major, minor};"),
    ("device/windows.rs", "use std::os::windows::fs::OpenOptionsExt as _;"),
    ("device/windows.rs", "std::fs::OpenOptions::new().access_mode(0).share_mode("),
    ("resolved_place.rs", "use std::os::unix::fs::OpenOptionsExt as _;"),
    ("resolved_place.rs", "File::options().read(true).custom_flags(libc::O_NONBLOCK).open(path)?;"),
    ("resolved_place.rs", "rustix::fs::getpath(&file)?;"),
];

/// `File::` and what may follow it.
const FILE_MAY: [&str; 2] = ["open", "from"];

/// Every line of a file that is compiled into the crate and does what only `MAY` may.
fn offences(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in source.lines() {
        // The tests that a file ends with.
        if line == "#[cfg(test)]" || line.starts_with("#[cfg(all(test") {
            break;
        }
        let code = line.split("//").next().unwrap();
        let words: Vec<&str> = code.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|word| !word.is_empty()).collect();
        let after = |what: &str| {
            let rest: Vec<&str> = code.match_indices(what).filter(|(at, _)| !code[..*at].ends_with(|c: char| c.is_alphanumeric() || c == '_')).map(|(at, _)| &code[at + what.len()..]).collect();
            rest
        };
        let next_word = |rest: &str| rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap().to_owned();
        let in_braces = |rest: &str| rest.strip_prefix('{').map(|rest| rest.split(['}', ';']).next().unwrap().split(',').map(|word| word.trim().to_owned()).collect::<Vec<_>>());

        let looks = |word: &String| LOOKS.contains(&word.as_str()) || LOOKS_BY_RUSTIX.contains(&word.as_str());
        let fs_is_used_for_more = after("fs::").iter().any(|rest| match in_braces(rest) {
            Some(names) => !names.iter().all(looks),
            None => !looks(&next_word(rest)),
        });
        let file_is_made = after("File::").iter().any(|rest| !FILE_MAY.contains(&next_word(rest).as_str()));
        if fs_is_used_for_more || file_is_made || words.iter().any(|word| MAKES.contains(word)) {
            found.push(line.trim().to_owned());
        }
    }
    found
}

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// Whether the module is compiled for tests alone: whoever declares it says so.
fn is_only_for_tests(source: &Path, root: &Path) -> bool {
    source.ancestors().take_while(|path| *path != root).any(|path| {
        if path.file_stem().is_none_or(|name| name != "tests") {
            return false;
        }
        let folder = path.parent().unwrap();
        let declared_in = [folder.join("mod.rs"), folder.join("lib.rs"), folder.with_extension("rs")];
        let parent = declared_in.iter().find_map(|file| fs::read_to_string(file).ok()).unwrap_or_default();
        assert!(parent.contains("#[cfg(test)]\nmod tests;"), "{} is not declared for tests alone", path.display());
        true
    })
}

#[test]
fn no_other_module_of_the_engine_makes_a_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = Vec::new();
    sources(&root, &mut all);
    let mut looked_at = 0;
    let mut offending = Vec::new();
    for path in all {
        let below = path.strip_prefix(&root).unwrap();
        if MAY.iter().any(|may| below.starts_with(may)) || is_only_for_tests(&path, &root) {
            continue;
        }
        looked_at += 1;
        let asks = |line: &String| ASKS.iter().any(|(file, what)| below == Path::new(file) && line.contains(what));
        offending.extend(offences(&fs::read_to_string(&path).unwrap()).into_iter().filter(|line| !asks(line)).map(|line| format!("{}: {line}", below.display())));
    }
    assert!(looked_at > 20, "only {looked_at} files were looked at");
    assert!(offending.is_empty(), "only commit/ and destination_root.rs may make, move or remove a file (0016 item 3.1):\n{}", offending.join("\n"));
}

/// Or the test above would pass whatever it was shown.
#[test]
fn it_would_be_noticed() {
    for bad in [
        "let file = File::create(path)?;",
        "std::fs::File::create_new(path)",
        "    fs::write(&path, bytes)?;",
        "std::fs::copy(a, b)",
        "use std::fs::{File, rename};",
        "use std::fs::{self, File};",
        "use std::fs::*;",
        "std::fs::OpenOptions::new().write(true)",
        "File::options().create(true)",
        "std::os::unix::fs::symlink(a, b)",
        "std::os::windows::fs::symlink_file(a, b)",
        "rustix::fs::renameat(a, b, c, d)",
        "use rustix::fs::{AtFlags, mkdirat};",
        "path.hard_link(other)",
        "libc::linkat(1, a, 2, b, 0)",
        "file.set_permissions(mode)",
    ] {
        assert_eq!(offences(bad).len(), 1, "{bad}");
    }
    for good in ["let file = File::open(path)?;", "use std::fs::File;", "std::fs::symlink_metadata(&path)", "/// as `fs::rename` does", "rustix::fs::fallocate(file)", "#[cfg(test)]\nfs::write(a, b)"] {
        assert!(offences(good).is_empty(), "{good}");
    }
}
