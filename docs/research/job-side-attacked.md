# The job side, attacked: what a changing disk, a killed process and a hostile zip did to it

As of 2026-12-26. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores, ext4 and tmpfs; other agents' builds ran all the while. Done by the second reader of M2.A to
M2.F; the rulings are 0032. Everything here was run, unless it says otherwise. What was wrong is mended, and each has the test that is named.

## What got through

- **A staging directory that is swapped for a link.** Between `mkdirat` and opening the result by its path there is time enough: another thread that renames the new directory away and puts a link
  there did it 3889 times in three seconds, and the job wrote where the link led. The other user needs the right to write to the destination, and that it is not "sticky" as `/tmp` is.
  Opened by its name in the held folder, never. (`a_staging_directory_that_is_swapped_for_a_link_is_not_written_to`; on the hosted runners with the fix: macOS 1122 swaps, Windows 211, nothing outside.)
- **A tree deeper than a process may hold open.** `std::fs::remove_dir_all` (1.97, Linux) holds a descriptor for each level it is in. An entry `d/d/…/f` with 1900 levels fits the 4096 bytes of a path;
  with `ulimit -n 1024`, which is what a Linux desktop's session gives a program by default, removing it ends with `EMFILE`. On macOS a path has 1024 bytes and a program 256 descriptors, so 300 levels do. To
  falsify: make such a tree and remove it under that limit. (`a_staged_tree_deeper_than_a_process_may_hold_open_is_swept_too`)
- **A first stage that fails.** With the toy format, read in order, and damaged after 30 of 40 entries: the job said `Failed` after 22 files, 8 more were made after that, and its writers were still there when the test ended.
  (`a_job_that_fails_ends_when_its_threads_have`)
- **A file that was to be replaced.** In place, and an entry that holds less than it says: neither the old file nor the new one was left. (`a_file_that_is_to_be_replaced_goes_when_there_is_something_in_its_place`)
- **Modes.** With `umask 0` everything came out as 0666 and 0777, whatever the archive said; with the usual 022, a file of 0600 as 0644. (`tests/private_files.rs`, which also watches the tree while the job is at work)
- **A pause that comes before the first step.** A link whose first answer takes 50 ms let the whole job go by. (`what_a_job_was_told_before_it_began_holds_from_its_first_step`)

## What did not

- **Killed at any moment.** 24 rounds: the app, the worker or both, 0 to 33 ms after the plan, for files merged into a folder and for a folder committed as one, 400 files, one of them large. Each file with its name was whole; the folder
  that is committed as one was there with all or not at all; no staging and no journal were left once whoever was left, or the next sweep, had done its part.
  (`whoever_is_killed_at_whatever_moment_leaves_whole_files_and_nothing_else`)
- **A folder of the destination that is swapped for a link** while files are made in it. Linux 12 504 swaps; macOS (hosted) 701; Windows (hosted, Server 2025, NTFS) 16 in a run of two seconds, where a run before M2.C's last commits
  took 20 minutes and had none. So the test shows something on Windows now, if less than elsewhere: a folder that is held cannot be renamed there at all.

## Fuzzing

`tools/fuzz`, whose README says how. `cargo fuzz` 0.13.2, no sanitizer, debug assertions and overflow checks on, one process each, inputs of up to 6000 bytes, seeds from both corpora.

| Target | Time | Inputs | Edges covered | Found |
|---|---|---|---|---|
| `wire` | 11 min | 50.1 million | 6581 | nothing |
| `zip` | 18 min | 5.3 million | 2374 | nothing. How much of damaged data comes before it is found damaged depends on how much is read at a time, which the target at first took for a fault |
| `extract`, whole jobs | 19 min | 269 000 | 5377 | nothing |

The last seven minutes of `zip` and `extract` were on the code as it stands after all that is told here. Short runs. M2.E's 20 minutes on two processes with a like target for zips are in `zip-reading.md`.

## What the tests did not notice

`cargo mutants` 27.1.0, one change at a time, with the quick tests of the engine and the host (not the escape corpus by whole jobs, the races, the 24 kills or `tests/scheduling.rs`). As root, so that what a missing permission does
was not tried here; the hosted runners are no root. A change that never ends counts as noticed.

| Where | Tried | Noticed | Not noticed |
|---|---|---|---|
| `destination_root.rs` | 86 | 72 | 14 |
| `commit/` (but `archive_place.rs`) | 124 | 69 | 55 |
| `pipeline/extract/`: conflicts, commits, questions; `stage.rs` | 141 | 126 | 15 |
| `diogenes-job-host`: `journal.rs`, `hosting.rs`, and part of `scheduling.rs` | 98 | 64 | 34 |

`destination_name/`, `frame.rs`, `control.rs` and `archive_place.rs` were not run, for want of time. Those that would have cost somebody a file, or its containment, have tests now: a rename that is refused for any reason was taken for "another
disk", for which the old file was removed first; a removal that failed could be taken for done, and the journal forgotten; a journal could be given up on after a minute; staging on another volume;
what a listed archive is known by; the access of a folder that a stream closes late; a name that is free again; a password for all. Known to survive:

- flags that are joined with `^` where they were with `|`, and other changes that change nothing;
- the fast way into a folder (`openat2`), without which the slow way does the same, and `O_NOFOLLOW` on a staged file that is copied, whose kind was looked at before;
- the answer that NFS loses (`rename_if_free`): nothing here can lose one;
- `fsync` of a folder: only a power cut would tell;
- what is said if staging stays behind after a job that ended well (`clean_up_after`), and if there can be no thread (`without_a_thread`);
- how often something is tried again, and how much is read at once.

## Folders by the hundred thousand

A zip of 1.5 MB, 200 empty files each 1900 folders deep, below 200 different names. Extracted by the target `extract` on tmpfs: 380 000 folders in 3.7 s, 72 MB of memory. On ext4 each takes 4 KiB (reckoned, not run: 1.5 GB). Outside
a zip's own compression, since names are not compressed in it. Nothing bounds this (0032 "Referred", 3).
Since 0036: a job that is cancelled takes all of them back, and holds 52 MB for them; before, 725 MB, and it left most of them (`commit-and-containment.md`, "Taking folders back"). And it is asked about, or refused, before the first is made (the same, "Asking before it is too much").
