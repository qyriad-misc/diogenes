# Making a file inside a folder and nowhere else, and giving it its name in one step

As of 2026-12-26. What `diogenes-job-engine`'s `commit/` and `destination_root.rs` rest on (0008 §5;
0016 item 3). "Read" is a page or source file read that day; "run" says what was run. Hosted runners
are described in `hosted-runners.md`.

## Staying inside

The attack is that a name is checked and, by the time it is used, a folder on the way is a link. So no
path is given to the system at all: a folder is held, and one name in it is opened, made or renamed.

| System | How | Evidence |
|---|---|---|
| Linux 5.6 and later | `openat2` with `RESOLVE_BENEATH`, `RESOLVE_NO_SYMLINKS` for all folders on the way in one call. The second alone would do, since `..` is refused before | read: <https://man7.org/linux/man-pages/man2/openat2.2.html> |
| Any Linux; whenever `openat2` says no | `openat` with `O_PATH`, `O_DIRECTORY`, `O_NOFOLLOW`, folder by folder. An older kernel, or a sandbox whose filter forbids the call, is no different from a link in the way: this finds out which | run: the corpus with `openat2` refused by seccomp, as `ENOSYS` and as `EPERM` |
| macOS | the same with `O_RDONLY` for `O_PATH`, which it lacks. `O_NOFOLLOW_ANY` and `O_RESOLVE_BENEATH` exist and are not used: they would save calls and not make anything safer | read: xnu `main`, `bsd/man/man2/open.2` |
| Windows | `NtCreateFile` with the folder's handle as `RootDirectory` and `FILE_OPEN_REPARSE_POINT`; what was opened is then asked whether it is a link. No Win32 function takes a folder's handle and a name. Go's `os.Root` does it so too | read: Go `master`, `src/internal/syscall/windows/at_windows.go`; run: hosted runner, Wine 11.0 |

- **What a link is on Windows:** a reparse point whose tag has bit 0x20000000, "represents another named entity"
  (read: <https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-point-tags>): symbolic links and junctions, and
  so also a disk that is mounted in a folder. `IO_REPARSE_TAG_CLOUD…` (OneDrive), dedup and others have not. `OBJ_DONT_REPARSE`
  would refuse links all the way by itself, and presumably those too; hence not used. Not tried on a OneDrive folder.
- **`O_EXCL`** makes nothing where a link is, dangling or not (POSIX, `open`). `FILE_CREATE` with `FILE_OPEN_REPARSE_POINT` likewise.
- **`linkat` without `AT_SYMLINK_FOLLOW`** gives a *link* a second name and not what it points to. The engine asks for a file first all the same.
- **What is held is used.** After a folder was renamed, a file made in it goes along. (Run, below.)
- **Names on Windows.** To `NtCreateFile` a name is what it is: no device names, no dots that vanish, no 260 characters. So
  `\\?\` is never needed, and nothing reports `LongPathPrefixed`. A `:` still separates a stream. A name that ends in a dot or a space can be made and
  not be reached by any function that takes a path, so it is refused.
- **Deeper than a path can say** (4096 bytes on Linux, 1024 on macOS, 32,767 units on Windows) a file could be made, name by name, and
  no program could open it. The engine refuses. Without that limit a zip with 64 KiB names makes a tree that `std::fs::remove_dir_all` cannot
  remove for want of descriptors.

### Which check each archive needs

Run on Linux, and what is said of Windows under Wine 11.0: one check taken out at a time, and which archives of `tests/corpus/escape/` then changed something
outside, when their names were given to `DestinationRoot` as they are.

| Taken out | Got out | Also red |
|---|---|---|
| The check of components in `enter` | `absolute`, `absolute-link`, `chain`, `hard-link-outside`, `hard-link-through-a-link`, `link-then-through`, `own-links`, `parent`, `through-then-link` | its own test |
| `RESOLVE_NO_SYMLINKS` and `RESOLVE_BENEATH` of `openat2` | `absolute-link`, `chain`, `hard-link-through-a-link`, `link-then-through`, `own-links`, `through-then-link` | whole jobs; the tree that is changed meanwhile |
| `RESOLVE_NO_SYMLINKS` alone | none: `BENEATH` holds | the test that links which stay inside are refused too |
| `O_NOFOLLOW` of the step | those six, and `case` | as above; the kernel without `openat2` |
| `O_EXCL` and `O_NOFOLLOW` where a file is made | `name-is-a-link`, `own-links` | |
| "Only if it is free" in the rename | `own-links`: the person's own links were replaced | whole jobs; each commit unit |
| That a hard link is asked for a file, and `linkat` told to follow | `hard-link-to-a-link` | |
| Either of these two alone | none: the other holds | the first: `a_second_name_is_only_given_to_a_file`. The second: nothing |
| Windows: the refusal of `:` | `stream`: the text went into a stream of the person's file | its own test |
| Windows: the refusal of `\` | `backslash`, through the person's own link: to `NtCreateFile` a `\` in a name separates | its own test |
| Windows: the look for name surrogates; `FILE_OPEN_REPARSE_POINT` | red, but stopped at the first archive, so which others is not known | whole jobs; the vetting of a tree; second names |

`drive`, `server`, `vanishing` and, on Linux, `case` and `link-with-a-mode` need no check of the engine's that was found by this: a handle and one name lead to no drive and no server, and there is no applier yet
that could follow a link. They stand there for backends, delegates and appliers that write by path.

What the rules for names refuse before (`destination_name`) is a second line in front of this one: with them alone in place, only
the archives with links get out.

### What it costs

30 000 files of 4 KiB, four folders deep, each made in staging and given its name, one thread, release build, ext4 on this machine (run, two runs each): 20 and 21 µs for a file, and 17 for `std::fs` with paths that
it trusts and folders that are there. Removing the empty staging tree: 6 and 14 ms.

## Taking folders back

As of 2026-12-26 (0036 §5). The zip is 0036's: 200 empty files, each 1900 folders deep, 1,536,422 bytes, 380,000 folders. The worker alone, release build, a fresh ext4 volume in a file with 1.5 million inodes, Linux 6.18, 4 cores with other builds on them. "Before" is commit 80b2003.
To falsify: `diogenes-job --spec-json` with that zip, `SIGINT` after so many seconds, and `find` afterwards.

| Run | Before | After |
|---|---|---|
| cancelled after 12 s | gave up 3.0 s later, 229,796 folders left | 364,564 things taken back in 7.2 s, none left |
| cancelled after 8 s | 3.0 s, 173,412 left | 238,009 in 3.9 s, none left |
| 98,852 folders for 52 entries, cancelled after 1 s | 3.0 s, 4,825 and 6,869 left | 0.7 s, none left |
| to the end | peak memory 725 MB; `Stalled` while it cleaned up | 52 MB; never `Stalled` |
| 98,852 folders, to the end | 195 MB | 22 MB (debug build) |

- **How long it takes elsewhere** (hosted runners, debug build, run 51935584163, a worker cancelled when nearly all were made): macOS 26, APFS, 380 deep, 99,939 folders in 18.8 s, 0.19 ms each. Windows Server 2025, NTFS, 1901 deep, 7,708 folders in 8.7 s, 1.1 ms each;
  making them took 3.3 ms each. Linux, tmpfs: 100,754 in 1.5 s.
- **A disk can be far slower at removing than at making.** On the root disk of the machine this was written on (ext4, `discard`, over 90% full) `mkdir` of 1000 folders took 0.03 s and `rmdir` of them 3.5 s, for `rm -r` and Python as well. Why was not looked into. Within the old three seconds that is 900 folders.
- **Holding the way down.** One descriptor for each level is more than macOS lets a program have (256) at the 500 levels that its paths allow. With the last 32 and every 32nd above them, 64 descriptors do for a way of 300 folders (`a_way_down_that_is_deeper_than_a_process_may_hold_open_is_taken_back`).
- **Windows removes no folder that is held** by whoever removes it (error 32), so it is let go of first. Linux and macOS do not mind, so only the Windows runner shows that mistake.
- **An empty folder and a junction are removed by the same call on Windows**, `FileDispositionInfoEx` on a handle that was opened with `FILE_DIRECTORY_FILE` and `FILE_OPEN_REPARSE_POINT`; `rmdir` elsewhere refuses a link. (Links are removed in just that way by `remove_file`; the runner's test, with a junction in a folder's place, was not run without the look.) The engine looks at what it has opened.
- **A folder cannot be known again by its number.** `mkdir`, `rmdir`, `mkdir` of one name gave the same number 49 times of 50 on ext4, and never on tmpfs (run). FAT gives a folder a new one each time that it is read in (read: Linux `master`, `fs/fat/inode.c`, `iunique` in `fat_build_inode`).
  So an empty folder that somebody made in the place of one of the job's is taken for that.

## Asking before it is too much

As of 2026-12-26 (0036 §1 to 4). `diogenes-job --spec-json`, release build, Linux 6.18, 4 cores with another build on them, archives and destination in `/dev/shm`. Time from the start of the program until `Planned` is read, and the most memory (`VmHWM`) until then. "Counting" is
`what_it_makes` alone, timed inside; "folded" is the same by macOS' rules for names, on the same archive. To falsify: make the zips with Python's `zipfile`, and read the program's events.

| Archive | Until `Planned` | Memory | Counting | Folded |
|---|---|---|---|---|
| 200 files, 380,000 folders not listed (1.5 MB) | 0.16 s | 42 MB | 1.6 ms | 6 ms |
| a million files in 1000 folders (172 MB) | 1.5 s | 227 MB | 0.08 ms | 0.14 ms |
| a million folders, listed (106 MB) | 1.7 s | 593 MB | 65 ms | 189 ms, 9 MB more |
| a million files, each in a folder of its own that is not listed (116 MB) | 2.3 s | 481 MB | 38 ms | 168 ms |

- **The count costs next to nothing**, and nothing in memory where names count as they are. What a million entries cost is that they are sorted before any is extracted, as before.
- **The 380,000 folders, allowed:** 8.3 s to the end, at most 60 MB; 63 MB in a debug build, and 26 s with a refusal and one of its files alone before it (`a_small_archive_makes_many_folders_only_if_it_may_and_not_from_memory`).
- **A million listed folders are not asked about for their number.** They are if the disk has fewer files left. On btrfs, which says nothing of files, nothing stops them.

## Giving a name only if it is free

| System | Call | Where it is missing |
|---|---|---|
| Linux | `renameat2(RENAME_NOREPLACE)`: ext4 since 3.15, btrfs, tmpfs and cifs 3.17, xfs 4.0, vfat and others 4.9 (read: <https://man7.org/linux/man-pages/man2/rename.2.html>) | `EINVAL`: NFS, for any flag (read: `fs/nfs/dir.c`, `nfs_rename`); FUSE, if the program behind it does not know `FUSE_RENAME2` (read: `fs/fuse/dir.c`) |
| macOS | `renameatx_np(RENAME_EXCL)`, on volumes with `VOL_CAP_INT_RENAME_EXCL` (read: xnu, `bsd/man/man2/rename.2`) | `ENOTSUP`. Which file systems of macOS lack it is not known |
| Windows | `FileRenameInformation` with `ReplaceIfExists` false: "the rename operation will fail" if the target exists (read: <https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information>) | nowhere known |

1. **Without it, a second name:** `link` fails if the name is taken, and `unlink` takes the first away. As good: the name is given in
   one step. On NFS an answer can be lost and the call repeated, which then finds its own work; so a name that is taken by the very same file counts as done.
2. **Folders have no second names.** Looking first and then `rename` is all there is. What can be lost in between is an *empty* folder: `rename` replaces no other.
3. **Files where links are refused too** (FAT through an old kernel, some FUSE): the same, and there a file can be lost. The job
   says so once (`GuaranteeDegraded`), or the plan does, if it was found out before.

Whether it works is found out by doing it in the staging directory, which is removed again, and not from a table. Run on ext4, tmpfs and overlayfs (kernel 6.18): yes on each.
NFS, FUSE and FAT were not at hand: what happens there was run with the calls refused by seccomp.

**8.3 names.** An entry called like the short name of another file is a taken name to the commit. Run under Wine and on the Windows runner, see below.

## Replacing

- Of one file, because somebody decided so: `rename`; on Windows `FileRenameInformationEx` with POSIX semantics, which also replaces a file that others have open, and else `ReplaceIfExists`.
  A link is replaced and not what it leads to. On Windows one that leads to a folder has to be removed first, so its name is free for a moment.
- **Of an archive on Unix** `rename` gives the name to another file, so mode and owner are copied before. *Extended attributes and access control lists are not.*
- **Of an archive on Windows** `ReplaceFileW` keeps creation time, access lists and streams (read: <https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew>).
  With a backup name its error 1176 leaves everything as it was, and without one "the replaced file no longer exists". So the engine gives one, in the staging directory. Under Wine 11.0 it also "replaces" a
  *folder*, by moving it to the backup's name, where it would then have been removed; the engine looks first. Not tried on Windows.

### Whose file is replaced

A job that says how many files it put there (0070) has to know whether the file that it replaces is its own. Run on 2027-01-01 on ext4 (Linux 6.18), in `crates/diogenes-job-engine/src/pipeline/extract/tests/`.

- **A file's number does not say it.** ext4 gave the number of a file that had been removed to the next one that was made, so a stranger's file had the number of one of the job's. FAT and some network disks make the numbers up, and may give a file another one later (known, not run here). To ask each new file for its number is also one call more for each.
- **The time of the last change says whether it is older than the job.** `st_ctime` (and `ChangeTime` on Windows) is set by the disk itself, and `touch` cannot set it back. It is compared with that of the first thing that the job made on the same disk, so the clock of a server is compared with itself.
- **That clock has ticks of some milliseconds.** A file that was made right before the job can have the same time as the job's first folder. Two tests of the host's met that: their files were 0 to 4 ms old. They wait 50 ms now.
- **Names:** the job remembers its own as 64-bit hashes, after folding them as the destination was found to. A million of them took 0.3 s and 19 MB (`a_million_places`, a release build).
- **Not tried:** a folder that folds case by itself (this machine's kernel would not mount an ext4 made with `-O casefold`), a FAT disk, a network disk, 8.3 names on Windows. In each of them the time decides, and where that does not the job says "some".

## A document portal

Run: `xdg-document-portal` 1.22.1 on this machine, as root and not in a Flatpak, with one file given to it through `Documents.Add`; then
`DIOGENES_TEST_ARCHIVE=<its path> cargo test -p diogenes-job-engine --test commit_units that_was_named`.

- `mkdir` beside the document: `EPERM`. So the archive is staged as `.diogenes-staging-<id>.part`, and renamed over the document. On the host the file has the new contents and nothing is beside it.
- While it is unfinished it is called `.xdp-.diogenes-staging-<id>.part-XXXXXX` on the host. If the portal ends then (a logout), it stays there under that name. After the portal was started again the document's folder was not there, although it was
  added as persistent; why was not looked into.

## Another program has it open

On Windows a rename or removal fails while a virus scanner has the new file open. The engine tries again for 1.3 s. That this happens is common knowledge
(cargo and rustup do the same) and was not measured here.

## Removing the staging on Windows

As of 2026-12-27. Why a test once found a staging directory left over there (`an_entry_that_is_not_the_one_that_was_chosen_ends_the_job`, `debris` 1 and not 0, run 52041162707, commit 3d26dff), and what of it a
person can meet. "Runner": Windows Server 2025, NTFS, run 52046347199.

**Nothing refused the removal, as far as can be told: it took too long, and the job gave up on itself.**

- What was removed was an empty directory. The job chose an entry that the archive has not, so nothing was staged, no thread had a file, and the others had ended (`end_the_others`). That excludes a handle of the job's own, and a child whose removal is pending.
- Only the archive that is read in order makes a staging directory at all in that test; the other fails before.
- The tests gave a job `cancel_grace` of 300 ms. One of which nothing is heard for so long while it cleans up is given up on (0036 §5), and whatever is staged then is reported as debris, though the removal ends a moment later. The test showed neither the
  abandoned thread nor an error, and there was none to show.
- The runner stands still for longer than that. Of 192,000 staging directories, made and removed by eight threads a few milliseconds later, by `std` or by the engine, empty or with a file called `a.exe`, **none was refused**; and the slowest removal took 541, 1009, 474 and
  518 ms in the four ways, 20 to 31 s each. In the run that failed no test ended in the 494 ms before that one did, the longest such gap around it.
- With a removal that takes 400 ms the test fails in the same way on Linux: `debris` 1, one abandoned thread, no error. With a longer grace it passes.
- Confidence: high that this can happen and does what was seen; the run itself did not say what it was, so that it was this is an inference. To falsify: the assertion now prints the outcome with the abandoned threads, and the error if there is one.
  A failure with an error in it, or without an abandoned thread, is something else.
- Real-time scanning is off in GitHub's images (read: `actions/runner-images`, `images/windows/scripts/build/Configure-WindowsDefender.ps1`), so **"nobody holds a new directory" is true of the runner and says nothing of a person's machine.**
  To ask one: `cargo test -p diogenes-job-engine --test removal_on_windows -- --ignored --nocapture`, which names the programs that have the directory open.

**What a person can meet.** The grace is 3 s there, and each call is counted by itself. If one call takes longer, the job says that its staging is left. A worker's host then removes it; in the app's own process the thread that was given up on goes on, and what it leaves
is in the journal for the next launch.

**A fault found on the way.** To remove a folder is asked for 1.3 s if somebody has it open in a way that forbids it, but to look into it first was asked for 31 ms only. Run under Wine 11.0, with the staging directory held for 200 ms: it stayed (error 32) if whoever held it shared nothing, or had
opened it to remove it; likewise a folder in it that was opened to be removed. It is asked for a second now, and `what_another_has_open_for_a_moment_is_removed_all_the_same` holds twelve ways, under Wine and on the runner. That the old code failed on real Windows was not run.

What is documented, and what others do:

- "The RemoveDirectory function marks a directory for deletion on close. Therefore, the directory is not removed until the last handle to the directory is closed", and "the use of POSIX delete causes the directory to be deleted while handles remain open"
  (read: <https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-removedirectoryw>; `DeleteFileW` says the same of files). So a child that others have open keeps its parent from being removed only without POSIX semantics.
- With `FILE_DISPOSITION_POSIX_SEMANTICS` "the link is removed from the visible namespace as soon as the POSIX delete handle has been closed"; `STATUS_CANNOT_DELETE` is for a file that is read-only or mapped
  (read: <https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/ns-ntddk-_file_disposition_information_ex>). The engine asks for these semantics first. They help only once the thing could be opened for deleting: a handle that does not share that is refused (32) before.
- Where they are missing (FAT and exFAT, presumably; not tried) a removed file is in the listing until its last handle closes. The engine lists again until nothing is there, and waits for each such name.
- Rust 1.97's `remove_dir_all` asks for the same semantics, tries a file again on error 32 and a directory on "not empty", 50 times without waiting; a *directory* that is held (32) it does not try again
  (read: `library/std/src/sys/fs/windows/remove_dir_all.rs` and `windows.rs` at tag 1.97.0). So it is less patient than the engine.
- rustup tries `remove_dir_all` ten times more with growing waits, on "not empty", "denied" and "busy" (read: `src/utils/raw.rs`, `master`). Cargo does not try again (read: `crates/cargo-util/src/paths.rs`, `master`). Go's tests try for up to two seconds, since they too found
  directories "being used by another process" (read: `src/testing/testing.go`, `master`; <https://go.dev/issue/51442>). None of them names who it was.
- Virus scanners in real time "check every file as it is created" (read: <https://devblogs.microsoft.com/oldnewthing/20120907-00/?p=6663>).

## What the runners said

Read on 2026-12-26 from runs 51885585070 (commit dcf4ee3) and, for Windows again, 51892095490 (4ee13b3): the whole corpus, in every way the test has, and by whole jobs. Nothing outside changed on either.

| | Windows Server 2025 | macOS 26 | Wine 11.0 |
|---|---|---|---|
| Rename only if the name is free | yes | yes | yes |
| Renaming a folder that is held | refused, error 32 | done; the file goes along | refused, error 32 |
| Renaming the folder that one is in | refused, error 5 | done; the file goes along | done; the file goes along |
| Swapping a folder for a link while files are made in it | 63 times, nothing got out | 765 times, nothing got out | 179 times, nothing got out |
| The short name of `a rather long name.txt` | `ARATHE~1.TXT`; an entry called so is a conflict | - | `A_RA~DVQ.TXT`; likewise |
| A share of its own (`\\localhost\C$`), NTFS behind it | everything as on the disk itself | - | not there |

So on NTFS nobody can swap a folder while it is held, only between two files, and on the others it does not matter when. The share shows that an SMB client takes a name in a held folder for a rename and for a hard link, or that the full path does;
which of the two was used was not looked at. Wine 11.0 finds nothing behind some relative links that begin with `..`, so there the links of the archives' own lead nowhere, and the full ones of the person's and the junction
are what is tried.

In the first of these runs the swapping took twenty minutes on Windows and never came about, because a program that asks to rename a folder all the time and one that holds it without `FILE_SHARE_DELETE` keep each other waiting. The engine asks for a folder again for 31 ms and then gives the entry up.

## Not known

- OneDrive's folders. A document portal from inside a Flatpak.
- Whether every SMB client takes a folder's handle in a rename. The protocol does not ("MUST always be zero", [MS-FSCC] 2.4.42.2); on `STATUS_INVALID_PARAMETER` the engine gives
  the full path, asked of the handle.
- A disk mounted in a folder of the destination: on Unix a commit copies there (run with `EXDEV` by seccomp); on Windows that folder is a link, and refused.
