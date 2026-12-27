//! Removing what was staged while somebody else has it open, which only Windows minds.
//!
//! What is known of it, and what the ignored test found on a hosted runner:
//! `docs/research/commit-and-containment.md`, "Removing the staging on Windows".
#![cfg(windows)]

mod disk;

use std::collections::BTreeMap;
use std::ffi::{OsString, c_void};
use std::fs::{self, File};
use std::io;
use std::os::windows::ffi::OsStringExt as _;
use std::os::windows::fs::OpenOptionsExt as _;
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use diogenes_job_engine::remove_staged;
use windows_sys::Wdk::Storage::FileSystem::{FileProcessIdsUsingFileInformation, NtQueryInformationFile};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};

use disk::{Scratch, observed};

const WITH_ANYBODY: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;

/// Longer than the 31 ms for which a folder is asked for on the way down, and shorter than the
/// second and a quarter for which something is asked for that is to be removed.
const HELD_FOR: Duration = Duration::from_millis(200);

fn open(path: &Path, access: u32, share: u32) -> io::Result<File> {
    File::options().access_mode(access).share_mode(share).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(path)
}

/// A staging directory with a file in a folder.
fn staged(scratch: &Scratch) -> PathBuf {
    scratch.write("staging/folder/file", "x");
    scratch.0.join("staging")
}

/// A scanner, an indexer, a backup: whoever it is, however it opens a thing, and whichever of
/// them it opens, it lets go of it soon.
#[test]
fn what_another_has_open_for_a_moment_is_removed_all_the_same() {
    let ways = [
        ("to list it, and lets nobody remove it", FILE_LIST_DIRECTORY, FILE_SHARE_READ | FILE_SHARE_WRITE),
        ("to list it, and lets nobody do anything", FILE_LIST_DIRECTORY, 0),
        ("to remove it, and lets anybody do anything", DELETE, WITH_ANYBODY),
        ("to list it, and lets anybody do anything", FILE_LIST_DIRECTORY, WITH_ANYBODY),
    ];
    let mut left = Vec::new();
    for (how, access, share) in ways {
        for what in ["", "folder", "folder/file"] {
            let scratch = Scratch::new();
            let staging = staged(&scratch);
            let held = open(&staging.join(what), access, share).unwrap();
            let removed = thread::scope(|scope| {
                scope.spawn(|| {
                    thread::sleep(HELD_FOR);
                    drop(held);
                });
                remove_staged(&staging)
            });
            if !matches!(removed, Ok(true)) || staging.exists() {
                left.push(format!("“{what}” is held by somebody who opened it {how}: {removed:?}"));
            }
        }
    }
    assert_eq!(left, [""; 0]);
}

/// Who has `path` open, as far as the system says: names of programs. Asking needs no sharing.
fn who_has(path: &Path) -> io::Result<Vec<String>> {
    let file = open(path, FILE_READ_ATTRIBUTES, WITH_ANYBODY)?;
    let mut said = IO_STATUS_BLOCK::default();
    // How many there are, and then the numbers of the processes, each as wide as a pointer.
    let mut answer = [0usize; 256];
    // SAFETY: there is room for as many bytes as is said, and the handle is open.
    let status = unsafe {
        NtQueryInformationFile(file.as_raw_handle(), &mut said, answer.as_mut_ptr().cast::<c_void>(), size_of_val(&answer) as u32, FileProcessIdsUsingFileInformation)
    };
    if status < 0 {
        return Err(io::Error::other(format!("NTSTATUS {status:#x}")));
    }
    let count = answer[0] as u32 as usize;
    Ok(answer[1..].iter().take(count).map(|process| format!("{process} {}", program(*process as u32))).collect())
}

fn program(process: u32) -> String {
    if process == std::process::id() {
        return "this test".to_owned();
    }
    let (mut name, mut length) = ([0u16; 1024], 1024);
    // SAFETY: the handle is closed once and only if there is one, and the name has the room
    // that is said.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return format!("({})", io::Error::last_os_error());
        }
        let handle = OwnedHandle::from_raw_handle(handle);
        if QueryFullProcessImageNameW(handle.as_raw_handle(), 0, name.as_mut_ptr(), &mut length) == 0 {
            return format!("({})", io::Error::last_os_error());
        }
    }
    OsString::from_wide(&name[..length as usize]).to_string_lossy().into_owned()
}

/// How often a staging directory that nobody but the job knows of cannot be removed at once,
/// with what error, for how long, and who has it. As a job does it that ends as soon as it has
/// begun: made, and removed a moment later, by several at a time.
#[test]
#[ignore = "a minute or two, and it asks what this machine does and not whether the engine is right"]
fn how_often_a_new_staging_directory_is_held_by_somebody_else() {
    const AT_ONCE: usize = 8;
    const EACH: usize = 6000;

    type Remove = fn(&Path) -> io::Result<()>;
    let ways: [(&str, bool, Remove); 4] = [
        ("std, empty", false, |path| fs::remove_dir_all(path)),
        ("std, with a file", true, |path| fs::remove_dir_all(path)),
        ("the engine, empty", false, |path| remove_staged(path).map(drop)),
        ("the engine, with a file", true, |path| remove_staged(path).map(drop)),
    ];
    for (way, has_a_file, remove) in ways {
        let scratch = Scratch::new();
        let (found, slowest) = (Mutex::new(BTreeMap::<String, usize>::new()), Mutex::new(Duration::ZERO));
        let begun = Instant::now();
        thread::scope(|scope| {
            for thread in 0..AT_ONCE {
                let (scratch, found, slowest) = (&scratch, &found, &slowest);
                scope.spawn(move || {
                    for number in 0..EACH {
                        let out = scratch.0.join(format!("{thread}-{number}"));
                        let staging = out.join(".diogenes-staging-test");
                        fs::create_dir(&out).unwrap();
                        fs::create_dir(&staging).unwrap();
                        if has_a_file {
                            fs::write(staging.join("a.exe"), "MZ").unwrap();
                        }
                        thread::sleep(Duration::from_millis(number as u64 % 4));
                        let asked = Instant::now();
                        let removed = remove(&staging);
                        let took = asked.elapsed();
                        if let Err(error) = removed {
                            let who = who_has(&staging);
                            let inside: Vec<_> = fs::read_dir(&staging).into_iter().flatten().flatten().map(|entry| entry.file_name()).collect();
                            while staging.exists() && asked.elapsed() < Duration::from_secs(5) {
                                let _ = fs::remove_dir_all(&staging);
                            }
                            observed(&format!("{way}: {error:?} after {took:?}; held by {who:?}; in it {inside:?}; gone after {:?}: {}", asked.elapsed(), !staging.exists()));
                            *found.lock().unwrap().entry(format!("{:?}", error.raw_os_error())).or_default() += 1;
                        }
                        let mut slowest = slowest.lock().unwrap();
                        *slowest = took.max(*slowest);
                    }
                });
            }
        });
        observed(&format!("{way}: of {} removals these failed, by error: {:?}; the slowest took {:?}; {:?} in all", AT_ONCE * EACH, found.lock().unwrap(), slowest.lock().unwrap(), begun.elapsed()));
    }
}
