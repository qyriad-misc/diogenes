//! How what a job made gets its name (0008 §5): each unit, on the disk this runs on, with
//! somebody watching the name all the while; and what is done where the kernel or the
//! file system does less than all of it.

mod disk;

use std::fs;
use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use diogenes_archive::JobStageContext;
use diogenes_job_engine::{
    DestinationError, JobArchiveCommit, JobArchiveCommitError, JobArchivePlace, JobDestination, JobDestinationEnding, JobDestinationFacts, JobDestinationReplaced, JobDestinationTree, JobDeviceAnswer,
};
use diogenes_job_proto::{JobDiagnostic, JobDurability, JobStagingPlan};

use disk::{Scratch, Told, link_to, links_climb, name, observed, wire};
use JobDestinationEnding::{Complete, Stopped};
use JobDestinationTree::{Destination, Staging};

const STAGING: &str = ".diogenes-staging-00000000000000000000000000000abc";

fn staging_in(folder: &Path) -> JobStagingPlan {
    JobStagingPlan { directories: vec![wire(&folder.join(STAGING))] }
}

fn destination(folder: &Path) -> JobDestination {
    JobDestination::new(&wire(folder), &staging_in(folder)).unwrap()
}

fn begun(folder: &Path, cx: &JobStageContext) -> JobDestination {
    let destination = destination(folder);
    destination.begin(cx).unwrap();
    destination
}

fn stage(destination: &JobDestination, path: &str, contents: &str, cx: &JobStageContext) {
    destination.create_file(Staging, &name(path), cx).unwrap().write_all(contents.as_bytes()).unwrap();
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

/// Runs `act` while another thread looks at `path` as often as it can, and returns all
/// that it saw there, each once.
fn watched<T>(path: &Path, act: impl FnOnce() -> T) -> (T, Vec<Option<String>>) {
    /// Also if `act` panics, or nobody would ever hear of it.
    #[derive(Debug)]
    struct Over<'a>(&'a AtomicBool);
    impl Drop for Over<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Release);
        }
    }
    let is_over = AtomicBool::new(false);
    thread::scope(|scope| {
        let watching = scope.spawn(|| {
            let mut seen: Vec<Option<String>> = Vec::new();
            loop {
                let last = is_over.load(Ordering::Acquire);
                let now = match fs::read(path) {
                    Ok(contents) => Some(String::from_utf8(contents).unwrap()),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                    // Windows, while it is being replaced: not a state of the name.
                    Err(_) => {
                        if last {
                            return seen;
                        }
                        continue;
                    }
                };
                if !seen.contains(&now) {
                    seen.push(now);
                }
                if last {
                    return seen;
                }
                if cfg!(windows) {
                    // Whoever has it open all the time keeps Windows from replacing it.
                    thread::sleep(std::time::Duration::from_micros(300));
                }
            }
        });
        let over = Over(&is_over);
        let done = act();
        drop(over);
        (done, watching.join().unwrap())
    })
}

// ---- StagedRoot ------------------------------------------------------------------------------

#[test]
fn a_new_folder_appears_whole_and_cancelling_leaves_nothing() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let job = begun(&scratch.0, &cx);
    assert_eq!(job.staging(), [wire(&scratch.0.join(STAGING))], "what is debris if this is killed");
    for number in 0..50 {
        stage(&job, &format!("photos/{}/{number}", number % 7), "whole", &cx);
    }
    job.create_folder(Staging, &name("photos/empty"), &cx).unwrap();
    assert_eq!(names_in(&scratch.0), [STAGING]);
    // The last file that was made is there from the first moment that the folder is.
    let last = scratch.0.join("photos/0/49");
    let ((), seen) = watched(&last, || job.commit(&name("photos"), Destination, &name("photos"), &cx).unwrap());
    assert!(seen.iter().all(|seen| seen.is_none() || seen.as_deref() == Some("whole")), "{seen:?}");
    assert_eq!(job.remove_what_is_not_kept(Complete, &cx), []);
    assert_eq!(names_in(&scratch.0), ["photos"]);
    assert_eq!(names_in(&scratch.0.join("photos")).len(), 8);

    // Somebody has the name, with something in it, or as an empty folder, or as a file.
    let job = begun(&scratch.0, &cx);
    fs::create_dir(scratch.0.join("empty")).unwrap();
    scratch.write("file", "the person's");
    stage(&job, "again/file", "new", &cx);
    for taken in ["photos", "empty", "file"] {
        let refused = job.commit(&name("again"), Destination, &name(taken), &cx);
        assert_eq!(refused, Err(DestinationError::Taken { path: wire(&scratch.0.join(taken)) }));
    }
    assert_eq!(read(&scratch.0.join("file")), "the person's");
    assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
    assert_eq!(names_in(&scratch.0), ["empty", "file", "photos"]);
}

// ---- PerFile ---------------------------------------------------------------------------------

#[test]
fn each_file_appears_whole_and_replaces_only_if_somebody_said_so() {
    let scratch = Scratch::new();
    let (cx, told) = Told::context();
    let job = begun(&scratch.0, &cx);
    let long = "x".repeat(300_000);
    let place = scratch.0.join("a/b/file");
    let (_, seen) = watched(&place, || {
        stage(&job, "a/b/file", &long, &cx);
        job.commit(&name("a/b/file"), Destination, &name("a/b/file"), &cx).unwrap();
    });
    assert!(seen.iter().flatten().all(|seen| *seen == long));

    stage(&job, "a/b/file", "second", &cx);
    let commit = || job.commit(&name("a/b/file"), Destination, &name("a/b/file"), &cx);
    assert_eq!(commit(), Err(DestinationError::Taken { path: wire(&place) }));
    assert_eq!(read(&place), long);
    let (replaced, seen) = watched(&place, || job.replace(&name("a/b/file"), Destination, &name("a/b/file"), &cx).unwrap());
    assert!(seen.iter().flatten().all(|seen| *seen == long || seen == "second"), "half of one was seen");
    assert_eq!(replaced, JobDestinationReplaced::SomethingNewer, "it was the job's own, and of a file nobody can see that");
    assert_eq!(read(&place), "second");

    // A link is replaced and not what it leads to, and a folder never is.
    scratch.write("outside/file", "the person's");
    link_to(&Path::new("..").join("outside").join("file"), &scratch.0.join("a/link"), false).unwrap();
    link_to(&Path::new("..").join("outside"), &scratch.0.join("a/folder-link"), true).unwrap();
    for to in ["a/link", "a/folder-link"] {
        stage(&job, "staged", "new", &cx);
        assert!(matches!(job.commit(&name("staged"), Destination, &name(to), &cx), Err(DestinationError::Taken { .. })), "{to}");
        job.replace(&name("staged"), Destination, &name(to), &cx).unwrap();
        assert!(scratch.0.join(to).symlink_metadata().unwrap().is_file(), "{to}");
    }
    assert_eq!(read(&scratch.0.join("outside/file")), "the person's");
    stage(&job, "staged", "new", &cx);
    assert!(matches!(job.replace(&name("staged"), Destination, &name("a/b"), &cx), Err(DestinationError::Taken { .. })));
    assert_eq!(read(&place), "second");

    assert_eq!(told.degraded(), Vec::<String>::new());
    // It ends well, so that folders that it made are left, empty or not.
    job.create_folder(Destination, &name("a/empty"), &cx).unwrap();
    assert_eq!(job.remove_what_is_not_kept(Complete, &cx), []);
    assert_eq!(names_in(&scratch.0), ["a", "outside"]);
    assert_eq!(names_in(&scratch.0.join("a")), ["b", "empty", "folder-link", "link"]);
}

#[test]
fn a_job_that_is_stopped_takes_its_empty_folders_along_and_nobody_elses() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    fs::create_dir(scratch.0.join("theirs")).unwrap();
    let job = begun(&scratch.0, &cx);
    for folder in ["made/deep/er", "theirs/made", "theirs", "kept"] {
        job.create_folder(Destination, &name(folder), &cx).unwrap();
    }
    stage(&job, "f", "committed", &cx);
    job.commit(&name("f"), Destination, &name("kept/on/the/way/f"), &cx).unwrap();
    stage(&job, "g", "not committed", &cx);
    assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
    assert_eq!(names_in(&scratch.0), ["kept", "theirs"]);
    assert_eq!(names_in(&scratch.0.join("theirs")), Vec::<String>::new());
    assert_eq!(read(&scratch.0.join("kept/on/the/way/f")), "committed");
}

/// As somebody who may write there puts it in a folder's place: on Windows also without any
/// right to make links.
fn folder_link(target: &Path, at: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    return disk::junction_to(target, at);
    #[cfg(not(windows))]
    link_to(target, at, true)
}

/// Between the making and the taking back somebody else was there, and what is theirs stays:
/// what they put into a folder, what they put in the place of one, and one that they moved.
#[test]
fn what_others_did_to_the_folders_of_a_job_is_left_alone_and_said() {
    let scratch = Scratch::new();
    let out = scratch.0.join("out");
    fs::create_dir_all(scratch.0.join("outside/inner")).unwrap();
    fs::create_dir_all(scratch.0.join("empty")).unwrap();
    fs::create_dir_all(out.join("theirs/empty")).unwrap();
    let (cx, told) = Told::context();
    let job = begun(&out, &cx);
    for folder in ["filled/a/b", "linked/inner", "leaf", "file/inner", "moved/inner", "gone/in/ner", "nobody/was/here", "theirs/made"] {
        job.create_folder(Destination, &name(folder), &cx).unwrap();
        job.keep_folder(Destination, &name(folder));
    }
    stage(&job, "f", "committed", &cx);
    job.commit(&name("f"), Destination, &name("ours/on/the/way/f"), &cx).unwrap();
    ["filled", "ours/on"].iter().for_each(|folder| job.keep_folder(Destination, &name(folder)));
    assert_eq!((job.folders_there(), job.entries_taken_back()), (21, 0));

    fs::write(out.join("filled/a/theirs.txt"), "theirs").unwrap();
    for folder in ["linked", "leaf", "file", "gone"] {
        fs::remove_dir_all(out.join(folder)).unwrap();
    }
    folder_link(&scratch.0.join("outside"), &out.join("linked")).unwrap();
    // To the system the link is an empty folder, or as good as one.
    folder_link(&scratch.0.join("empty"), &out.join("leaf")).unwrap();
    fs::write(out.join("file"), "theirs").unwrap();
    fs::rename(out.join("moved"), out.join("moved by them")).unwrap();

    assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
    assert_eq!(names_in(&out), ["file", "filled", "leaf", "linked", "moved by them", "ours", "theirs"]);
    assert_eq!(names_in(&out.join("filled/a")), ["theirs.txt"], "the empty one beside it was the job's");
    assert_eq!((read(&out.join("filled/a/theirs.txt")), read(&out.join("file"))), ("theirs".to_owned(), "theirs".to_owned()));
    assert_eq!((names_in(&out.join("theirs")), names_in(&out.join("moved by them"))), (vec!["empty".to_owned()], vec!["inner".to_owned()]));
    assert_eq!(names_in(&scratch.0.join("outside")), ["inner"], "nothing went through the link");
    for link in ["linked", "leaf"] {
        assert!(out.join(link).symlink_metadata().unwrap().is_symlink(), "{link}");
    }

    // `filled/a`, and the way to the file: also what was in a folder that is not there any more is gone.
    assert_eq!((job.folders_there(), job.entries_taken_back()), (6, 8));

    let [because] = &told.degraded()[..] else { panic!("{told:?}") };
    let filled = out.join("filled").join("a");
    assert!(because.contains(&format!("“{}”, which this job made, was left where it is, because something was put there", filled.display())), "{because}");
    assert!(because.contains("3 folders that this job made") && because.contains("because something else has the name now"), "{because}");
    assert!(!because.contains("ours"), "that a folder with a committed file stays needs no saying: {because}");
}

/// While the job goes through its folders somebody swaps the one they are all in for a link to a
/// tree that looks just like it.
#[test]
fn a_folder_that_is_swapped_for_a_link_while_it_is_taken_back_leads_nobody_out() {
    const INNER: usize = 60;
    let scratch = Scratch::new();
    let (out, outside, away) = (scratch.0.join("out"), scratch.0.join("outside"), scratch.0.join("away"));
    fs::create_dir(&out).unwrap();
    let inner = |number: usize| format!("{number}/deep/er");
    (0..INNER).for_each(|number| fs::create_dir_all(outside.join(inner(number))).unwrap());
    let (swapped_one, is_over) = (out.join("a"), AtomicBool::new(false));
    let (swapped, jobs) = thread::scope(|scope| {
        let swapping = scope.spawn(|| {
            let mut swapped = 0u32;
            while !is_over.load(Ordering::Relaxed) {
                if fs::rename(&swapped_one, &away).is_err() {
                    std::hint::spin_loop();
                    continue;
                }
                swapped += u32::from(folder_link(&outside, &swapped_one).is_ok());
                thread::sleep(std::time::Duration::from_micros(100));
                // Whichever of the two the system calls a link to a folder.
                let _ = fs::remove_file(&swapped_one).or_else(|_| fs::remove_dir(&swapped_one));
                if fs::rename(&away, &swapped_one).is_err() {
                    // The job has made it anew. Or nothing could be put aside ever again.
                    let _ = fs::remove_dir_all(&away);
                }
            }
            swapped
        });
        let cx = JobStageContext::detached();
        let mut jobs = 0;
        let began = std::time::Instant::now();
        while began.elapsed() < std::time::Duration::from_secs(3) {
            let job = destination(&out);
            for number in 0..INNER {
                // It is refused where there is a link just then.
                let _ = job.create_folder(Destination, &name(&format!("a/{}", inner(number))), &cx);
            }
            job.remove_what_is_not_kept(Stopped, &cx);
            jobs += 1;
        }
        is_over.store(true, Ordering::Relaxed);
        (swapping.join().unwrap(), jobs)
    });
    observed(&format!("while a folder was swapped for a link {swapped} times, {jobs} jobs took their folders back"));
    for number in 0..INNER {
        assert!(outside.join(inner(number)).is_dir(), "{number}");
    }
    assert!(jobs > 0 && (swapped > 0 || cfg!(windows)), "or this shows nothing");
}

/// One name of an archive can have two thousand folders made, and whoever cancels does not wait for
/// the last of them. Those that were made by then are the job's all the same.
#[test]
fn a_job_can_be_cancelled_on_its_way_down_and_takes_back_what_it_made_by_then() {
    let scratch = Scratch::new();
    let told = std::sync::Arc::new(Told::cancelling_after(50));
    let cx = JobStageContext::new(Default::default(), told);
    let job = destination(&scratch.0);
    let made = job.create_folder(Destination, &name(&format!("a{}", "/d".repeat(199))), &cx);
    assert_eq!(made, Err(DestinationError::Failed(diogenes_archive::ArchiveError::Cancelled)));
    let is_there = |deep: usize| scratch.0.join(name(&format!("a{}", "/d".repeat(deep - 1))).relative_path()).is_dir();
    assert!(is_there(30) && !is_there(80));
    assert_eq!(job.remove_what_is_not_kept(Stopped, &JobStageContext::detached()), []);
    assert_eq!(names_in(&scratch.0), Vec::<String>::new());
}

/// Of a job that is cleaning up it is known that it gets on because its calls come back. A tree
/// that is removed in one marked call looks, after a while, like a disk that has died (0036 §5, 3).
#[test]
fn each_thing_that_is_taken_back_is_told_by_itself() {
    let scratch = Scratch::new();
    let (counters, told) = (std::sync::Arc::<diogenes_archive::JobStageCounters>::default(), std::sync::Arc::<Told>::default());
    let cx = JobStageContext::new(counters.clone(), told.clone());
    let job = begun(&scratch.0, &cx);
    for number in 0..20 {
        stage(&job, &format!("deep/er/{}/{number}", number % 4), "x", &cx);
        job.create_folder(Destination, &name(&format!("deep/er/{number}")), &cx).unwrap();
    }
    told.marked();
    assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
    let marked = told.marked();
    assert_eq!(marked.in_each_other, 1, "none is a part of another");

    // Staged: itself, two folders, four in them, and twenty files. In the destination two and
    // twenty.
    assert_eq!(counters.removed.load(Ordering::Relaxed), 1 + 2 + 4 + 20 + 2 + 20);
    let removals: std::collections::HashSet<_> = marked.sites.iter().filter(|site| site.call == diogenes_job_model::JobSyscall::Remove).map(|site| site.path.os.clone()).collect();
    assert!(removals.len() >= 1 + 2 + 4 + 20 + 2 + 20, "each by its own name: {removals:?}");
    assert!(removals.contains(&wire(&scratch.0.join("deep").join("er").join("7")).os));
    assert_eq!(names_in(&scratch.0), Vec::<String>::new());
}

/// Three ways down that are much deeper than the 64 descriptors that the process may hold: most
/// folders are let go of on the way, and gone into again on the way back. Each thing that is
/// removed is counted.
#[cfg(unix)]
#[test]
fn a_way_down_that_is_deeper_than_a_process_may_hold_open_is_taken_back() {
    const AGAIN: &str = "DIOGENES_TEST_FEW_DESCRIPTORS";
    if std::env::var_os(AGAIN).is_none() {
        let this_test = thread::current().name().unwrap().to_owned();
        let again = std::process::Command::new("sh")
            .args(["-c", "ulimit -n 64 && exec \"$0\" --exact \"$1\" --nocapture"])
            .arg(std::env::current_exe().unwrap())
            .arg(this_test)
            .env(AGAIN, "1")
            .output()
            .unwrap();
        assert!(again.status.success(), "{again:?}");
        return;
    }

    let scratch = Scratch::new();
    let depth = 300;
    let (counters, told) = (std::sync::Arc::<diogenes_archive::JobStageCounters>::default(), std::sync::Arc::<Told>::default());
    let cx = JobStageContext::new(counters.clone(), told.clone());
    let job = destination(&scratch.0);
    let down = |top: &str| name(&format!("{top}{}", "/d".repeat(depth - 1)));
    for top in ["a", "b", "c"] {
        job.create_folder(Destination, &down(top), &cx).unwrap();
    }
    // A second way that leaves the first where it is not held any more, and one where nobody
    // put anything.
    let mut fork = down("b");
    fork.components.truncate(depth / 2);
    fork.components.push("fork".into());
    job.create_folder(Destination, &fork, &cx).unwrap();
    // And somebody's file as deep as that, in the third.
    let mut theirs = down("c");
    theirs.components.truncate(40);
    fs::write(scratch.0.join(theirs.relative_path()).join("theirs.txt"), "").unwrap();

    assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
    assert_eq!(names_in(&scratch.0), ["c"]);
    assert_eq!(names_in(&scratch.0.join(theirs.relative_path())), ["theirs.txt"]);
    assert_eq!(counters.removed.load(Ordering::Relaxed), 3 * depth as u64 + 1 - 40);
    let [because] = &told.degraded()[..] else { panic!("{told:?}") };
    assert!(because.starts_with("The folder “"), "of the forty that stay one holds what is not the job's: {because}");
}

#[test]
fn a_second_name_is_only_given_to_a_file() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let job = begun(&scratch.0, &cx);
    stage(&job, "a/file", "one", &cx);
    job.create_hard_link(Staging, &name("b/same"), Staging, &name("a/file"), &cx).unwrap();
    job.create_link(Staging, &name("b/link"), &Path::new("..").join("a").join("file"), &cx).unwrap();
    assert!(matches!(job.create_hard_link(Staging, &name("b/other"), Staging, &name("b/link"), &cx), Err(DestinationError::Escapes { .. })));
    assert!(job.create_hard_link(Staging, &name("b/other"), Staging, &name("a"), &cx).is_err());
    let staged = |path: &str| job.path(Staging, &name(path));
    assert_eq!(read(&staged("b/same")), "one");
    if links_climb() {
        assert_eq!(read(&staged("b").join("link")), "one");
    }

    // Two of one name, and a file where a folder has to be.
    assert!(matches!(job.create_file(Staging, &name("a/file"), &cx), Err(DestinationError::Taken { .. })));
    assert!(matches!(job.create_folder(Staging, &name("a/file"), &cx), Err(DestinationError::Taken { .. })));
    assert!(matches!(job.create_file(Staging, &name("a/file/deeper"), &cx), Err(DestinationError::Taken { path }) if path == wire(&staged("a/file"))));
    job.discard(Staging, &name("a/file"), &cx).unwrap();
    job.discard(Staging, &name("a/file"), &cx).unwrap();
    job.discard(Staging, &name("not/there"), &cx).unwrap();
    assert!(!staged("a/file").exists() && !staged("not").exists());
    job.remove_what_is_not_kept(Stopped, &cx);
}

/// On Windows a link says whether it leads to a folder, and does not work if that is wrong.
#[test]
fn a_link_to_a_folder_leads_there_wherever_it_was_staged() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let job = begun(&scratch.0, &cx);
    stage(&job, "f", "found", &cx);
    job.commit(&name("f"), Destination, &name("lib/f"), &cx).unwrap();
    let target = Path::new("..").join("lib");
    job.create_link(Staging, &name("app/lib"), &target, &cx).unwrap();
    job.commit(&name("app/lib"), Destination, &name("app/lib"), &cx).unwrap();
    if links_climb() {
        assert_eq!(read(&scratch.0.join("app").join("lib").join("f")), "found");
    }
    assert_eq!(fs::read_link(scratch.0.join("app/lib")).unwrap(), target);
    job.remove_what_is_not_kept(Complete, &cx);
}

/// An archive may have an entry that is called as a file system calls another file for the
/// sake of old programs. Only the disk knows.
#[cfg(windows)]
#[test]
fn a_short_name_is_taken_too() {
    use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let long = scratch.write("a rather long name.txt", "the person's");
    let units: Vec<u16> = long.as_os_str().encode_wide().chain([0]).collect();
    let mut short = [0u16; 400];
    // SAFETY: the path ends in a zero, and there is as much room as is said.
    let length = unsafe { windows_sys::Win32::Storage::FileSystem::GetShortPathNameW(units.as_ptr(), short.as_mut_ptr(), short.len() as u32) };
    let short = std::path::PathBuf::from(std::ffi::OsString::from_wide(&short[..length as usize]));
    let short = short.file_name().unwrap_or_default().to_str().unwrap().to_owned();
    observed(&format!("the short name of “a rather long name.txt”: {short:?}"));
    if short.contains('~') {
        let job = begun(&scratch.0, &cx);
        stage(&job, "staged", "new", &cx);
        assert!(matches!(job.commit(&name("staged"), Destination, &name(&short), &cx), Err(DestinationError::Taken { .. })));
        job.remove_what_is_not_kept(Stopped, &cx);
    }
    assert_eq!(read(&long), "the person's");
}

/// A share of this machine's own, which administrators have: as far as one machine can be a
/// network.
#[cfg(windows)]
#[test]
fn a_share_is_a_destination_too() {
    let scratch = Scratch::new();
    let local = scratch.0.to_str().unwrap().trim_start_matches(r"\\?\").to_owned();
    let share = std::path::PathBuf::from(format!(r"\\localhost\{}", local.replacen(':', "$", 1)));
    if !share.is_dir() {
        observed(&format!("{} is not there, so nothing is said of shares", share.display()));
        return;
    }
    scratch.write("taken", "the person's");
    let (cx, told) = Told::context();
    let job = destination(&share);
    observed(&format!("on a share: {:?}, {:?}", job.facts(&cx), diogenes_job_engine::device_report(&share, &cx)));
    job.begin(&cx).unwrap();
    stage(&job, "new/deep", "new", &cx);
    stage(&job, "f", "new", &cx);
    job.create_hard_link(Staging, &name("same"), Staging, &name("f"), &cx).unwrap();
    assert!(matches!(job.commit(&name("f"), Destination, &name("taken"), &cx), Err(DestinationError::Taken { .. })));
    for path in ["f", "new"] {
        job.commit(&name(path), Destination, &name(path), &cx).unwrap();
    }
    job.replace(&name("same"), Destination, &name("taken"), &cx).unwrap();
    assert_eq!(job.remove_what_is_not_kept(Complete, &cx), []);
    assert_eq!(names_in(&scratch.0), ["f", "new", "taken"]);
    assert_eq!([read(&scratch.0.join("taken")), read(&scratch.0.join("new").join("deep"))], ["new", "new"]);
    assert_eq!(told.degraded(), Vec::<String>::new());
}

// ---- the destination itself --------------------------------------------------------------------

#[test]
fn a_destination_is_found_out_about_without_leaving_a_trace() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let folder = scratch.0.join("not/there/yet");
    let job = destination(&folder);
    let facts = job.facts(&cx).unwrap();
    observed(&format!("{facts:?}"));
    assert_eq!((facts.can_stage, facts.device.atomic_no_replace), (true, JobDeviceAnswer::Yes));
    assert_eq!(names_in(&scratch.0), Vec::<String>::new());

    // It is made when there is something to put in it, and goes again with a job that stops.
    job.begin(&cx).unwrap();
    stage(&job, "f", "", &cx);
    assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
    assert_eq!(names_in(&scratch.0), Vec::<String>::new());
    job.begin(&cx).unwrap();
    stage(&job, "f", "", &cx);
    job.commit(&name("f"), Destination, &name("f"), &cx).unwrap();
    job.remove_what_is_not_kept(Complete, &cx);
    assert_eq!(names_in(&folder), ["f"]);

    // A file is no destination, and is not touched.
    let file = scratch.write("file", "the person's");
    assert!(destination(&file).facts(&cx).is_err());
    assert_eq!(read(&file), "the person's");
}

/// A caller may name another place for the staging. From another disk nothing gets its name in
/// one step, so that is no staging (0008 §5 G4), and nothing is left there either.
#[cfg(target_os = "linux")]
#[test]
fn a_staging_directory_on_another_disk_is_none() {
    use std::os::unix::fs::MetadataExt as _;
    let scratch = Scratch::new();
    let other = Path::new("/dev/shm");
    if !other.metadata().is_ok_and(|other| other.dev() != scratch.0.metadata().unwrap().dev()) {
        return observed("there is no second disk here to try this on");
    }
    let staging = other.join(format!("{STAGING}-{}", std::process::id()));
    let job = JobDestination::new(&wire(&scratch.0), &JobStagingPlan { directories: vec![wire(&staging)] }).unwrap();
    assert!(!job.facts(&JobStageContext::detached()).unwrap().can_stage);
    assert!(!staging.exists());
}

#[test]
fn a_caller_who_knows_better_is_believed() {
    let scratch = Scratch::new();
    let known = JobDestinationFacts { device: Default::default(), can_stage: false, naming: diogenes_job_engine::DestinationNamingRules::WINDOWS, free_bytes: None, free_files: Some(1) };
    assert_eq!(destination(&scratch.0.join("not there")).with_facts(known).facts(&JobStageContext::detached()), Ok(known));
}

/// The plan is made without it, and whoever wonders why finds the reason in the job's log.
#[test]
fn what_a_disk_would_not_say_is_told() {
    let scratch = Scratch::new();
    let (cx, told) = Told::context();
    let of = |path, not_read: Vec<String>| if not_read.is_empty() { vec![] } else { vec![JobDiagnostic::DeviceNotKnown { path: wire(path), not_read }] };
    // Whatever this machine's disk is. That of a hosted Windows machine answered once that it does not function, and else that it does not seek.
    let here = diogenes_job_engine::device_report(&scratch.0, &cx);
    assert_eq!(told.noted(), of(&scratch.0, here.not_read));

    let gone = scratch.0.join("gone");
    let (cx, told) = Told::context();
    let report = diogenes_job_engine::device_report(&gone, &cx);
    assert!(!report.not_read.is_empty() && report.free_bytes.is_none(), "{report:?}");
    assert_eq!(told.noted(), of(&gone, report.not_read));
}

/// For a disk that is at hand: `DIOGENES_TEST_FOLDER=/mnt/stick`.
#[test]
fn what_a_folder_that_was_named_says_of_itself() {
    let Some(folder) = std::env::var_os("DIOGENES_TEST_FOLDER") else { return };
    let cx = JobStageContext::detached();
    let folder = Path::new(&folder);
    observed(&format!("{:?}\n{:?}", destination(folder).facts(&cx), diogenes_job_engine::device_report(folder, &cx)));
}

// ---- WholeArchive --------------------------------------------------------------------------------

fn write_staged(staged: &diogenes_job_model::JobWirePath, contents: &str) {
    // As a backend does, by the path in its `ArchiveSink`: going back to fill something in.
    let mut file = fs::OpenOptions::new().read(true).write(true).truncate(true).open(staged.os.to_os_string().unwrap()).unwrap();
    file.write_all(contents.as_bytes()).unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut back = String::new();
    file.read_to_string(&mut back).unwrap();
    assert_eq!(back, contents);
}

#[test]
fn an_archive_takes_the_old_ones_place_whole() {
    let scratch = Scratch::new();
    let (cx, told) = Told::context();
    let (old, new) = ("old ".repeat(50_000), "new ".repeat(60_000));
    let archive = scratch.write("a.zip", &old);
    let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
    let (fingerprint, seen) = watched(&archive, || {
        let staged = job.begin(&cx).unwrap();
        write_staged(&staged, &new);
        job.commit(JobArchiveCommit::Replace, JobDurability::SyncOnCommit, &cx).unwrap()
    });
    assert!(seen.iter().flatten().all(|seen| *seen == old || *seen == new), "half of one was seen");
    assert!(cfg!(windows) || !seen.contains(&None), "for a moment there was none");
    assert_eq!((fingerprint.size, read(&archive)), (240_000, new.clone()));
    assert!(fingerprint.modified.is_some());
    assert_eq!(job.remove_what_is_not_kept(&cx), []);
    assert_eq!(names_in(&scratch.0), ["a.zip"]);
    assert_eq!(told.degraded(), Vec::<String>::new());

    // A new one has a name that is free, or none.
    let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
    write_staged(&job.begin(&cx).unwrap(), "another");
    let refused = job.commit(JobArchiveCommit::New, JobDurability::None, &cx);
    assert_eq!(refused, Err(JobArchiveCommitError::NotCommitted(DestinationError::Taken { path: wire(&archive) })));
    assert_eq!(job.remove_what_is_not_kept(&cx), []);
    assert_eq!((names_in(&scratch.0), read(&archive)), (vec!["a.zip".to_owned()], new));

    let job = JobArchivePlace::new(&wire(&scratch.0.join("b.zip")), &staging_in(&scratch.0)).unwrap();
    write_staged(&job.begin(&cx).unwrap(), "another");
    job.commit(JobArchiveCommit::New, JobDurability::None, &cx).unwrap();
    job.remove_what_is_not_kept(&cx);
    assert_eq!(names_in(&scratch.0), ["a.zip", "b.zip"]);
}

/// For a place that is at hand, and an archive that may be lost, such as one that a document
/// portal lets us have: `DIOGENES_TEST_ARCHIVE=/run/user/1000/doc/1a2b3c/a.zip`.
#[test]
fn an_archive_that_was_named_is_replaced() {
    let Some(archive) = std::env::var_os("DIOGENES_TEST_ARCHIVE") else { return };
    let (cx, told) = Told::context();
    let archive = Path::new(&archive);
    let folder = archive.parent().unwrap();
    let before = names_in(folder);
    let job = JobArchivePlace::new(&wire(archive), &staging_in(folder)).unwrap();
    let staged = job.begin(&cx).unwrap();
    write_staged(&staged, "new");
    observed(&format!("staged as {}; {:?}", staged.os.to_string_lossy(), told.degraded()));
    observed(&format!("{:?}", job.commit(JobArchiveCommit::Replace, JobDurability::SyncOnCommit, &cx)));
    assert_eq!(read(archive), "new");
    assert_eq!(job.remove_what_is_not_kept(&cx), []);
    assert_eq!(names_in(folder), before);
}

/// What the person sees of an archive that they reach by a link, or that others may not
/// read, must not change with what is in it.
#[cfg(unix)]
#[test]
fn an_archive_keeps_its_permissions_and_a_link_to_it_stays_one() {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let archive = scratch.write("real/a.zip", "old");
    fs::set_permissions(&archive, fs::Permissions::from_mode(0o640)).unwrap();
    let link = scratch.0.join("a.zip");
    link_to(Path::new("real/a.zip"), &link, false).unwrap();
    let job = JobArchivePlace::new(&wire(&link), &staging_in(&scratch.0)).unwrap();
    let staged = job.begin(&cx).unwrap();
    // Until it is known whose it may be, also where it is staged as a file among others.
    assert_eq!(fs::metadata(staged.os.to_os_string().unwrap()).unwrap().mode() & 0o7777, 0o600);
    write_staged(&staged, "new");
    job.commit(JobArchiveCommit::Replace, JobDurability::None, &cx).unwrap();
    job.remove_what_is_not_kept(&cx);
    assert!(link.symlink_metadata().unwrap().is_symlink());
    assert_eq!((read(&archive).as_str(), archive.metadata().unwrap().mode() & 0o7777), ("new", 0o640));
}

/// What is finished is not thrown away because it could not be put in its place.
#[test]
fn a_finished_archive_that_cannot_take_its_place_is_kept() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    // Where the archive was there is a folder now, which nothing replaces.
    let archive = scratch.0.join("a.zip");
    fs::create_dir(&archive).unwrap();
    scratch.write("a.zip/theirs", "the person's");
    let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
    let staged = job.begin(&cx).unwrap();
    write_staged(&staged, "new");
    let committed = job.commit(JobArchiveCommit::Replace, JobDurability::None, &cx);
    let Err(JobArchiveCommitError::LeftToThePerson(error)) = committed else { panic!("{committed:?}") };
    assert!(matches!(&*error, diogenes_job_proto::JobError::ReplaceLeftOriginal { staged: left, .. } if *left == staged), "{error:?}");
    assert_eq!(job.remove_what_is_not_kept(&cx), []);
    assert_eq!(read(Path::new(&staged.os.to_os_string().unwrap())), "new");
    assert_eq!(read(&archive.join("theirs")), "the person's");
}

// ---- where less can be done ------------------------------------------------------------------------

#[cfg(target_os = "linux")]
mod where_something_is_refused {
    use super::*;
    use diogenes_archive::ArchiveError;
    use disk::refusing::{Refused, while_every_folder_is_a_disk, while_refusing};

    fn refused(call: libc::c_long, with: i32) -> Refused {
        Refused { call, with }
    }

    /// A document portal: one file, a file beside it, and no folder (0008 A26).
    fn no_folders(with: i32) -> Vec<Refused> {
        vec![refused(libc::SYS_mkdirat, with), #[cfg(target_arch = "x86_64")] refused(libc::SYS_mkdir, with)]
    }

    #[test]
    fn an_archive_is_staged_as_a_file_where_no_folder_may_be_made() {
        for with in [libc::EPERM, libc::EACCES] {
            let scratch = Scratch::new();
            let archive = scratch.write("a.zip", "old");
            while_refusing(&no_folders(with), || {
                let (cx, told) = Told::context();
                let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
                let staged = job.begin(&cx).unwrap();
                assert_eq!(staged, wire(&scratch.0.join(format!("{STAGING}.part"))));
                assert!(job.staging().contains(&staged));
                let [because] = &told.degraded()[..] else { panic!("{told:?}") };
                assert!(because.contains("a.zip") && because.contains(".part"), "{because}");

                let ((), seen) = watched(&archive, || {
                    write_staged(&staged, "new");
                    job.commit(JobArchiveCommit::Replace, JobDurability::SyncOnCommit, &cx).unwrap();
                });
                assert!(seen.iter().all(|seen| matches!(seen.as_deref(), Some("old" | "new"))), "{seen:?}");
                assert_eq!(job.remove_what_is_not_kept(&cx), []);

                // And one that is given up on.
                let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
                job.begin(&cx).unwrap();
                assert_eq!(job.remove_what_is_not_kept(&cx), []);
            });
            assert_eq!((names_in(&scratch.0), read(&archive)), (vec!["a.zip".to_owned()], "new".to_owned()));
        }
    }

    /// Any other error is one: a full disk is not a portal.
    #[test]
    fn no_other_refusal_makes_it_a_file() {
        let scratch = Scratch::new();
        let archive = scratch.write("a.zip", "old");
        while_refusing(&no_folders(libc::ENOSPC), || {
            let (cx, told) = Told::context();
            let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
            assert!(matches!(job.begin(&cx), Err(DestinationError::Failed(ArchiveError::Io { .. }))));
            assert_eq!(told.degraded(), Vec::<String>::new());
            assert!(destination(&scratch.0).facts(&cx).is_err());
        });
        assert_eq!(names_in(&scratch.0), ["a.zip"]);
    }

    /// An extraction has no such way out, since it makes folders of its own: it can write in
    /// place, or not at all.
    #[test]
    fn a_destination_without_folders_cannot_stage() {
        let scratch = Scratch::new();
        while_refusing(&no_folders(libc::EACCES), || {
            let facts = destination(&scratch.0).facts(&JobStageContext::detached()).unwrap();
            assert!(!facts.can_stage);
        });
        while_refusing(&[no_folders(libc::EACCES), vec![refused(libc::SYS_openat, libc::EACCES)]].concat(), || {
            // Not even a file: then it is no destination.
            assert!(destination(&scratch.0).facts(&JobStageContext::detached()).is_err());
        });
        assert_eq!(names_in(&scratch.0), Vec::<String>::new());
    }

    /// NFS: no rename that refuses, but second names.
    #[test]
    fn a_second_name_will_do_where_no_rename_refuses() {
        let scratch = Scratch::new();
        scratch.write("taken", "the person's");
        while_refusing(&[refused(libc::SYS_renameat2, libc::EINVAL)], || {
            let (cx, told) = Told::context();
            let job = destination(&scratch.0);
            assert_eq!(job.facts(&cx).unwrap().device.atomic_no_replace, JobDeviceAnswer::Yes);
            job.begin(&cx).unwrap();
            stage(&job, "f", "new", &cx);
            job.create_link(Staging, &name("link"), Path::new("f"), &cx).unwrap();
            for (staged, to) in [("f", "taken"), ("link", "taken")] {
                assert!(matches!(job.commit(&name(staged), Destination, &name(to), &cx), Err(DestinationError::Taken { .. })));
            }
            for path in ["f", "link"] {
                job.commit(&name(path), Destination, &name(path), &cx).unwrap();
            }
            assert_eq!(told.degraded(), Vec::<String>::new());
            assert_eq!(names_in(&scratch.0.join(STAGING)), Vec::<String>::new());
            job.remove_what_is_not_kept(Complete, &cx);
        });
        assert_eq!(names_in(&scratch.0), ["f", "link", "taken"]);
        assert_eq!(read(&scratch.0.join("taken")), "the person's");
        use std::os::unix::fs::MetadataExt as _;
        assert_eq!(scratch.0.join("f").metadata().unwrap().nlink(), 1);
    }

    /// Neither: somebody looks first, a name that is taken is still left alone, and it is
    /// said once what may happen in between.
    #[test]
    fn looking_first_is_the_last_resort_and_is_said() {
        let scratch = Scratch::new();
        scratch.write("taken", "the person's");
        scratch.write("folder/file", "the person's");
        while_refusing(&[refused(libc::SYS_renameat2, libc::EINVAL), refused(libc::SYS_linkat, libc::EPERM)], || {
            let (cx, told) = Told::context();
            let job = begun(&scratch.0, &cx);
            for path in ["f", "g", "new/deep"] {
                stage(&job, path, "new", &cx);
            }
            for to in ["taken", "folder"] {
                assert!(matches!(job.commit(&name("f"), Destination, &name(to), &cx), Err(DestinationError::Taken { .. })));
                assert!(matches!(job.commit(&name("new"), Destination, &name(to), &cx), Err(DestinationError::Taken { .. })));
            }
            for path in ["f", "g", "new"] {
                job.commit(&name(path), Destination, &name(path), &cx).unwrap();
            }
            let [because] = &told.degraded()[..] else { panic!("{told:?}") };
            assert!(because.contains("can be lost"), "{because}");
            job.remove_what_is_not_kept(Complete, &cx);

            // Whoever asked knows, and says it in the plan.
            let (cx, told) = Told::context();
            let job = destination(&scratch.0);
            assert_eq!(job.facts(&cx).unwrap().device.atomic_no_replace, JobDeviceAnswer::No);
            job.begin(&cx).unwrap();
            stage(&job, "h", "new", &cx);
            job.commit(&name("h"), Destination, &name("h"), &cx).unwrap();
            assert_eq!(told.degraded(), Vec::<String>::new());
            job.remove_what_is_not_kept(Complete, &cx);
        });
        assert_eq!(names_in(&scratch.0), ["f", "folder", "g", "h", "new", "taken"]);
        assert_eq!(read(&scratch.0.join("taken")), "the person's");
        assert_eq!(read(&scratch.0.join("folder/file")), "the person's");
    }

    /// What cannot be removed is said, or the journal would be forgotten and nobody would ever
    /// look for it again (0008 §5 G2).
    #[test]
    fn staging_that_cannot_be_removed_is_not_taken_for_gone() {
        let scratch = Scratch::new();
        let staging = scratch.0.join(STAGING);
        while_refusing(&[refused(libc::SYS_unlinkat, libc::EBUSY)], || {
            let (cx, told) = Told::context();
            let job = begun(&scratch.0, &cx);
            stage(&job, "folder/f", "x", &cx);
            assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), [wire(&staging)]);
            says_what_is_left_and_why(&told, &staging);
            assert!(diogenes_job_engine::remove_staged(&staging).is_err());
        });
        assert!(staging.join("folder/f").exists());
        assert!(diogenes_job_engine::remove_staged(&staging).unwrap());
        assert!(!staging.exists());
        assert!(!diogenes_job_engine::remove_staged(&staging).unwrap(), "there is nothing any more");
        assert!(!diogenes_job_engine::remove_staged(&scratch.0.join("no such folder").join(STAGING)).unwrap());
    }

    fn says_what_is_left_and_why(told: &Told, staging: &Path) {
        let [because] = &told.degraded()[..] else { panic!("{told:?}") };
        assert!(because.contains(&*staging.to_string_lossy()) && because.contains("os error 16"), "{because}");
    }

    #[test]
    fn a_staged_archive_that_cannot_be_removed_is_said_too() {
        let scratch = Scratch::new();
        let archive = scratch.0.join("a.zip");
        while_refusing(&[refused(libc::SYS_unlinkat, libc::EBUSY)], || {
            let (cx, told) = Told::context();
            let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
            job.begin(&cx).unwrap();
            assert_eq!(job.remove_what_is_not_kept(&cx), [wire(&scratch.0.join(STAGING))]);
            says_what_is_left_and_why(&told, &scratch.0.join(STAGING));
        });
    }

    /// The staging directory is made twice: first to find out what the disk can do. What is left of
    /// that is said, and is not somebody else's when the job begins.
    #[test]
    fn staging_that_is_left_from_finding_out_is_said_and_is_the_job_s_own() {
        let scratch = Scratch::new();
        let staging = scratch.0.join(STAGING);
        let (cx, told) = Told::context();
        let job = destination(&scratch.0);
        while_refusing(&[refused(libc::SYS_unlinkat, libc::EBUSY)], || job.facts(&cx).unwrap());
        assert!(staging.exists());
        says_what_is_left_and_why(&told, &staging);

        job.begin(&cx).unwrap();
        assert_eq!(names_in(&staging), [""; 0]);
        assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);

        // Nor if the job never begins to stage.
        let job = destination(&scratch.0);
        while_refusing(&[refused(libc::SYS_unlinkat, libc::EBUSY)], || job.facts(&cx).unwrap());
        assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
        assert_eq!(names_in(&scratch.0), [""; 0]);
    }

    /// The folders are not staging, so nobody looks for them later: it is said, and why.
    #[test]
    fn a_folder_that_the_system_does_not_let_go_is_said() {
        let scratch = Scratch::new();
        while_refusing(&[refused(libc::SYS_unlinkat, libc::EACCES)], || {
            let (cx, told) = Told::context();
            let job = destination(&scratch.0);
            job.create_folder(Destination, &name("a/b"), &cx).unwrap();
            job.create_folder(Destination, &name("a/c"), &cx).unwrap();
            assert_eq!(job.remove_what_is_not_kept(Stopped, &cx), []);
            let [because] = &told.degraded()[..] else { panic!("{told:?}") };
            assert!(because.contains("2 folders that this job made") && because.contains("does not let") && because.contains("Permission denied"), "{because}");
        });
        assert_eq!(names_in(&scratch.0.join("a")), ["b", "c"]);
    }

    /// Whatever goes wrong with putting a new file in the place of an old one, the old one is
    /// there. A rename that is refused is no other disk, and a copy that does not fit is no copy.
    #[test]
    fn a_file_that_cannot_be_replaced_is_still_there() {
        let scratch = Scratch::new();
        scratch.write("taken", "the person's");
        let replace = |is_another_disk: bool| {
            let (cx, _told) = Told::context();
            let job = begun(&scratch.0, &cx);
            stage(&job, "f", "new", &cx);
            if is_another_disk {
                // Nobody may read it, so it cannot be copied.
                fs::remove_file(job.path(Staging, &name("f"))).unwrap();
                assert!(std::process::Command::new("mkfifo").arg(job.path(Staging, &name("f"))).status().unwrap().success());
            }
            let replaced = job.replace(&name("f"), Destination, &name("taken"), &cx);
            job.remove_what_is_not_kept(Complete, &cx);
            replaced
        };
        let renames = [libc::SYS_renameat2, libc::SYS_renameat].map(|call| refused(call, libc::EACCES));
        assert!(matches!(while_refusing(&renames, || replace(false)), Err(DestinationError::Failed(_))));
        assert_eq!((names_in(&scratch.0), read(&scratch.0.join("taken"))), (vec!["taken".to_owned()], "the person's".to_owned()));
        assert!(matches!(while_every_folder_is_a_disk(|| replace(true)), Err(DestinationError::Failed(_))));
        assert_eq!((names_in(&scratch.0), read(&scratch.0.join("taken"))), (vec!["taken".to_owned()], "the person's".to_owned()));
    }

    /// Another disk is mounted in a folder of the destination.
    #[test]
    fn a_file_is_copied_to_another_disk_and_it_is_said() {
        use std::os::unix::fs::PermissionsExt as _;
        let scratch = Scratch::new();
        scratch.write("taken", "the person's");
        while_every_folder_is_a_disk(|| {
            let (cx, told) = Told::context();
            let job = begun(&scratch.0, &cx);
            let long = "x".repeat(3_000_000);
            stage(&job, "f", &long, &cx);
            fs::set_permissions(job.path(Staging, &name("f")), fs::Permissions::from_mode(0o750)).unwrap();
            assert!(matches!(job.commit(&name("f"), Destination, &name("taken"), &cx), Err(DestinationError::Taken { .. })));
            job.commit(&name("f"), Destination, &name("f"), &cx).unwrap();
            assert_eq!(fs::metadata(scratch.0.join("f")).unwrap().permissions().mode() & 0o777, 0o750);
            assert_eq!(read(&scratch.0.join("f")), long);
            job.create_link(Staging, &name("link"), Path::new("f"), &cx).unwrap();
            job.commit(&name("link"), Destination, &name("link"), &cx).unwrap();
            stage(&job, "g", "replaced", &cx);
            job.replace(&name("g"), Destination, &name("taken"), &cx).unwrap();
            assert_eq!(names_in(&scratch.0.join(STAGING)), Vec::<String>::new());
            let [because] = &told.degraded()[..] else { panic!("{told:?}") };
            assert!(because.contains("another disk"), "{because}");
            job.remove_what_is_not_kept(Complete, &cx);

            // An archive is not copied over the old one, which may be all there is of it.
            let archive = scratch.write("a.zip", "old");
            let job = JobArchivePlace::new(&wire(&archive), &staging_in(&scratch.0)).unwrap();
            write_staged(&job.begin(&cx).unwrap(), "new");
            assert!(matches!(job.commit(JobArchiveCommit::Replace, JobDurability::None, &cx), Err(JobArchiveCommitError::LeftToThePerson(_))));
            assert_eq!(read(&archive), "old");
        });
        assert_eq!(read(&scratch.0.join("taken")), "replaced");
        assert!(scratch.0.join("link").symlink_metadata().unwrap().is_symlink());
    }
}
