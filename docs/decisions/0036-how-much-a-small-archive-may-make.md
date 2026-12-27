# Decision 0036: A job asks before it makes folders in bulk that nobody listed, or more than the disk has room for; and whatever stops it, it takes back what it made

## Status

Decided 2026-12-26; litigated (motion `motions/23-how-much-a-small-archive-may-make.md`, briefs `briefs/23-for.md`, `briefs/23-against.md`). A synthesis. It settles
`0032` "Referred" 3 and amends `0008` §3 (rungs 3 and 4, `Stalled`) and §4 ("Directories").

| The motion's question | Outcome | From |
|---|---|---|
| 1, 2. What is bounded, and by how much | folders that no entry stands for: `max(10,000, 4 × entries)` | for |
| 3. Refuse, ask or say | a person is asked, a script is refused; the whole job, before anything is written | both |
| 4. Said beforehand, and compared with the free space | yes, both; in bytes *and* in number of files | against |
| 5. The store's listing | the same limit on rows for unlisted folders. No entry loses its row | for |
| 6. An ordinary file at deflate's best | no bound of its own; it is weighed against the free space like everything else | both |
| Not asked, and worst | a cancelled job leaves its folders behind, on archives that no limit here stops. That is mended | against |

## Decision

### 1. What a job makes is counted, and said

```rust
// diogenes-job-proto/src/event.rs
JobEvent::Planned { plan, resolution, makes: Option<JobMakes> }     // Some: an `Extract` of an archive with an index

/// What a job makes if nothing of it is there yet. Without what is staged on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobMakes {
    /// Entries the job is about, folders' entries among them.
    pub entries: u64,
    /// Files and links.
    pub files: u64,
    /// Every folder, listed or only on the way to something.
    pub folders: u64,
    /// Of those, the ones that no entry stands for.
    pub unlisted_folders: u64,
    /// Listed sizes. `None`: of some it is not known.
    pub bytes: Option<u64>,
}
JobProgressSnapshot { /* … */ pub folders: JobAmount, pub removed: u64 }   // `removed`: things taken back while `CleaningUp`
JobCommitReport     { /* … */ pub folders: u64 }                           // made by this job and still there
```

- Only what the *selection* makes is counted. One file out of the motion's archive makes 1901 folders and is not asked about. `Test` and `List` make nothing.
- `folders` needs no second table. `GatheredEntries::folders` is sorted, so it is the sum, over neighbours, of the components that the next does not share with the one before
  (`distinct_folders` in `23-against.md`). `unlisted_folders` is that less the distinct folders with an entry.
- The numbers go into the log with `Planned`. The job's row says "Making folders: 12,000 of 380,000" while no entry is done and folders are being made (a label in each row's plan).
  Without an index the total is `Unknown`.

### 2. The limit on unlisted folders

```rust
// diogenes-job-model, because the engine and the store both use it
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobUnlistedFolderLimit {
    /// Whichever is more. The default: 10_000 and 4.
    AtMost { always: u64, for_each_entry: u64 },
    Unlimited,
}
impl JobUnlistedFolderLimit { pub const fn allows(self, unlisted_folders: u64, entries: u64) -> bool; }   // saturating

// diogenes-job-proto/src/spec.rs, in `JobTuning`
pub unlisted_folders: JobUnlistedFolderLimit,
```

1. It is the engine's, and the same for every backend.
2. **With an index** it is looked at once, after `Planned` and before anything is written.
3. **Without one**, before the folders for an entry are made, with the entries that have gone by. A folder that was made on the way and is listed later stops counting. The question comes at the limit, and says "more than".
4. **A delegate** that writes by itself is not started until one of our own backends has counted. Where none can read the format, the bound does not hold, and a `GuaranteeDegraded` says so.

### 3. Room

```rust
// diogenes-job-engine/src/device/mod.rs, beside `free_bytes`
/// Files and folders that this person may still make. `None`: no such limit, or it is not said.
pub free_files: Option<u64>,          // Unix: `f_favail`, but `None` where `f_files` is 0 (btrfs). Windows: `None`

// diogenes-job-proto/src/spec.rs, in `JobTuning`
pub room: JobRoomPolicy,
pub enum JobRoomPolicy {
    #[default] MustFit,
    /// The caller knows better: a disk that compresses, a quota.
    TakeWhatThereIs,
}
```

1. It does not fit if `bytes > free_bytes` or `files + folders > free_files`. What is unknown is not compared. No reserve is kept and no cost of a folder is estimated: **nobody is stopped by a guess.**
2. **Only where all of it is new.** The intake keeps the distinct first components of the names, up to 1000. If one of them is in the destination already, or there were more, part of the job may be there, and an extraction that is
   repeated with "Skip" needs no room. Then a diagnostic says the numbers and the job goes on.
3. Without an index nothing is compared. A disk that fills up while a job runs is handled where it happens, as today.

### 4. The question, and the refusal

```rust
// diogenes-job-model/src/prompt.rs
JobPromptQuestion::GoAhead { doubt: JobDoubt }
JobPromptAnswer::GoAhead                       // stopping stays `JobControl::Cancel` (0028 item 2)
pub enum JobDoubt {
    /// `is_all: false`: counted so far, in an archive without an index.
    ManyUnlistedFolders { entries: u64, folders: u64, is_all: bool },
    NotEnoughRoom { files: u64, folders: u64, bytes: Option<u64>, free_files: Option<u64>, free_bytes: Option<u64> },
}
// diogenes-job-proto/src/error.rs
JobError::MakesTooManyFolders { archive: JobWirePath, entries: u64, folders: u64, is_all: bool }
JobError::NotEnoughRoom { destination: JobWirePath, makes: JobMakes, free_files: Option<u64>, free_bytes: Option<u64> }
```

- **Interactive:** the question. If both doubts hold, folders are asked about first, then room. Each is asked once in a job. There is no "apply to all".
- **Unattended:** the error, and nothing was written, except where there is no index. `Dismissed` ends the job with the same error, since there is no entry that it could skip.
- It is the job that waits or is refused, never the entries beyond the limit: which of them fit would depend on their order.

One dialog in each plan, with two texts:

| | Many folders | Not enough room |
|---|---|---|
| Heading | "Make 380,000 Folders?" (or "Make More Than 10,000 Folders?") | "Extract Without Enough Space?" |
| Body | "“photos.zip” has 200 items, but extracting them makes 380,000 folders that it does not list. Removing so many can take a long time." | "“photos.zip” unpacks to 1.6 GB, and “Backup” has 900 MB free." or "“photos.zip” makes 380,200 files and folders, and “Backup” has room for 262,000 more." |
| Buttons | "Cancel", "Extract Anyway" | the same |

| | Widget | Escape |
|---|---|---|
| **GNOME** | `AdwAlertDialog`; no default response, focus on "Cancel" | "Cancel": stops the job |
| **KDE** | the message dialog of the other questions, type warning, "Cancel" as default (`Dangerous` does that), `PlainText` since a name is in it | the same |
| **macOS** | `NSAlert`, a sheet if there is a window; "Cancel" has Escape | the same |
| **Windows** | the prompt frame; "Cancel" is default and `is_cancel` | the same |

A script's sentence: "This archive makes 380,000 folders that it does not list, for 200 items. Nothing was extracted. If you trust it, allow it to make many folders." For room: "… Nothing was extracted. Free some space, or choose another disk." Where there is
no index, "Nothing was extracted" becomes "It was stopped there."

**Scripts** (M4.B) get two booleans on the extracting operations, `allow_many_folders` and `allow_full_disk`, both false by default. They set `Unlimited` and `TakeWhatThereIs`. The numbers are on the wire only.

### 5. What a job made, it takes back

This amends `0008`. It holds for every job, also below every limit.

1. **`cancel_grace` measures silence while `CleaningUp`.** Every removal that returns starts it anew. A device that does not answer is given up on after 3 s, as today; one that is busy removing is let finish. There is no other upper bound.
2. **The host** (rung 4) counts `cancel_grace + kill_after` from the last thing it heard while the job was `CleaningUp`, and not from the cancel. The worker sends a snapshot when `removed` has moved, at the usual cadence.
3. **`Stalled`** follows the same count. `remove_tree` therefore reports each thing it removes, and is not one marked call for a whole tree.
4. **After `Completed` too**, if entries were left out: the folders that no entry stands for, that this job made and that are empty, go. Listed ones stay.
5. **`JobDestination::made`** holds each folder as its parent's number and its own name, and not as a whole path. Removing goes from the deepest up with the parent folder held. No folder's path is resolved from the destination down.

### 6. The store's listing

`EntryListing` asks `JobUnlistedFolderLimit::default().allows(unlisted, entries so far)` before it makes a row for a folder that nobody listed. `StoreTuning::unlisted_folder_rows` overrides it. From the first "no" on, and until the next listing:

- no more rows are made for unlisted folders;
- an entry whose folder has no row is put under the deepest folder that has one, **with the rest of its path as its name** (`d/d/d/f`). A listed folder likewise. Nothing listed disappears, or stands where it is not;
- one `StoreDiagnostic` says so. No notice is shown.

`TableFull` stays as it is.

### 7. Who builds it

A new package, **"Bounded making"**, size M, needing only M2. The roadmap gives it a letter (`0033` and `0034` both took M3.L).

| Part | Before | Owns |
|---|---|---|
| a. Sections 1 to 5, with the question on GNOME and KDE and its plan on all four | M6.A | the engine's `pipeline/`, `cancel/`, `commit/job_destination.rs`, `device/`; the host's `worker_process.rs`; the types; the question in the plans, idiom crates and two realisers |
| b. Section 6 | M3.C, which turns the folder tree on | `diogenes-store/src/collection/listing.rs` |

If part a must be split, section 5 goes first: it is a fault today.

Tests:

1. The motion's zip, unattended: `MakesTooManyFolders { entries: 200, folders: 380_000, is_all: true }`, and the destination is untouched. With `Unlimited` it runs. One of its files alone: extracted, not asked.
2. 30,000 files in 9,000 unlisted folders: not asked. 10,000 unlisted for one entry: allowed; 10,001: not.
3. 98,852 unlisted folders with `Unlimited`, cancelled halfway: no folder is left, no debris, nothing abandoned, no `Stalled`. Under both hosts, `cancel_grace` 3 s.
4. A removal that does not return: given up on after `cancel_grace`.
5. Fewer `free_files` than needed (`JobDestination::with_facts` or a fake report): `NotEnoughRoom`; the same if a first component is there already: a diagnostic, and the job runs.
6. The worker's peak memory for test 1 with `Unlimited` stays under 150 MB (725 MB today).
7. A listing of 20,000 names of 1900 folders each has at most 10,000 rows for folders and 20,000 for entries, and each entry's path can be read off its row and those above it.

## Why

**Two harms, and each brief saw one.** One is running out of room. That is the disk's affair, listed or not, and the opposing brief is right that only the disk's own numbers judge it: "unlisted" depends on who packed the
archive. The other is a small file that does what nobody could expect of it. Room does not catch that. On a disk without a limit on files (btrfs, APFS and NTFS say none), the 408 KB `.tar.gz` with 38 million folders fits, and at the rate measured here would be at work for the better part of an hour. On NTFS what it did to the
file table is not undone by removing it.

**Why unlisted folders may be judged although listed ones are not.** Not because the listed are seen: with "Extract Here" nobody sees them, and the opposing brief is right there. The reason is amplification. Every listed thing costs the archive a
header; in a `.tar.gz` a listed folder took 4.7 bytes, and an unlisted one 0.01. An entry can name 2000 folders and be packed to almost nothing. With the limit a job makes at most five things for each entry, and 10,000 more. That is the same
sort of bound as deflate's own 1032 and `0024`'s for shared data: it removes the unbounded factor, and does not promise that small files do small things.

**Why a proportion.** The strawman's 100,000 lets 400 MB of ext4 through for 52 files, and stops an honest tree of 200,000 folders with 800,000 files. Counted here, no honest archive or tree of size has one unlisted folder for each entry. Four leaves room.

**Why a question and not only words.** The row shows the number, but the job starts without a pause and its end looks like any success. Asking is right where it is rare, and in 981 archives it would not have been asked once.
The strongest objection was a fourth question on four platforms. Room needs that question anyway: Ark and Files refuse, and a refusal without a way past is a ceiling. So it is one dialog with two texts.

**Why no reserve.** 256 MiB kept free would ask about every small archive on a small stick.

**Why cleaning up may take as long as it takes.** The grace is there for threads that are stuck. Here it cuts off one that works, and `0008` §4 then promises what does not happen. Tens of thousands of folders among somebody's files are worse than a row that says "Cleaning up" for a minute.

## What was checked

2026-12-26, Linux 6.18, 4 cores. The worker was built in release mode from the tree of that day and run unattended on fresh ext4 volumes in a file. The motion's zip is the opposing brief's rebuild (1,536,422 bytes).

| Run | Seen |
|---|---|
| the motion's zip, 1.5 million inodes | 380,000 folders, 1.49 GB; 33 s to make, then 17 s of cleaning up, in which the job said `Stalled` though it was removing. Entries 200, left out 0. **Peak memory of the worker 725 MB** |
| the same, cancelled after 12 s | gave up 3 s later. **210,021 folders left** (the count includes the staging) |
| the same, 262,144 inodes, cancelled after 4 s | the same; 67,861 left. Some 15,000 were removed in 3 s; `rm -r` then took 1.1 s for the rest |
| the same volume, to the end | `Completed`, 200 left out, one inode free, 2.8 GB free. The folders stayed |
| 98,852 unlisted folders, to the end | 194,969 inodes in use at the peak: twice, as the opposing brief says |
| the same, cancelled after 1 s | 9,260 folders left |

- **So the opposing brief's claim holds in a release build**, also for an archive below the strawman's limit that was cancelled with 22,600 inodes in use. The memory is new: `made` holds a whole path for each folder.
- **Honest archives**, counted anew: 981 on this machine, 490 with unlisted folders, at most 680 of them (`windows-0.101.0.crate`, 695 entries). None is over the limit. Five have more unlisted folders than entries; all are test files, with at most 29.
  Of 73 trees with 1000 folders or more, the highest ratio is 0.93 for each file (nixpkgs' `python-modules`, 9636 for 10,353). Both briefs' numbers hold. It is one developer's machine.
- **Compressed tars**, made anew: 20,000 names of 1901 folders, 407,883 bytes, 38,020,000 folders. 380,000 listed folders, 1,785,678 bytes.
- **.NET** writes a folder's entry only `if (ArchivingUtils.IsDirEmpty(fullPath))`: [ZipFile.Create.cs](https://raw.githubusercontent.com/dotnet/runtime/main/src/libraries/System.IO.Compression.ZipFile/src/System/IO/Compression/ZipFile.Create.cs).
- **Ark** refuses if the listed sizes exceed `bytesAvailable()`, with 1% added in one of two places: [jobs.cpp](https://raw.githubusercontent.com/KDE/ark/master/kerfuffle/jobs.cpp). **Files** says "Not Enough Free Space to Extract" and
  aborts: [nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file-operations.c). Neither compares a number of files.
- **NTFS:** entries of deleted files "may be reused", and "the size of the MFT does not decrease": [Microsoft](https://learn.microsoft.com/en-us/windows/win32/fileio/master-file-table). So the space is lost to everything but later files.
- **`f_favail`** is what an ordinary user may still make: [POSIX](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/sys_statvfs.h.html). btrfs' `statfs` sets neither `f_files` nor `f_ffree`: [super.c](https://raw.githubusercontent.com/torvalds/linux/master/fs/btrfs/super.c).
- **`KMessageBox`'s `Dangerous`** makes Cancel the default, `PlainText` is for untrusted text: [kmessagebox.h](https://raw.githubusercontent.com/KDE/kwidgetsaddons/master/src/kmessagebox.h).
- **Code read:** the intake, `extract`, `make_folders`, `JobDestination`, `give_up`, `FolderIndex`, `ingest`. Without an index `extract` does plan before it knows the entries, as the opposing brief says.

**Misstatements.** The motion and the proposing brief say that a cancel removes the empty folders the job made; it does not, beyond what 3 s allow. The opposing brief's eight million rows "about 1.1 GB" leave out the folder index, some 233 bytes for each folder by the other brief's toy.

**Not checked:** NTFS and APFS by running, a disk that seeks, the dialogs, a stream (there is no tar backend), the store's memory with a folder tree.

## What the losing side got right

*Against the limit on unlisted folders.*
- It is walked around by listing: 1.8 MB of `.tar.gz` makes 380,000 listed folders unasked, wherever they fit. **If that is met in life, the question should go by `files + folders`** and the archive's length; `JobMakes` has the numbers.
- The same tree is judged by which program packed it. That is harmless only while honest trees stay far below four.
- A caller that unpacks what strangers send wants a ceiling on *everything*, which a proportion does not give.

*For the strawman's side, where it lost.*
- "Bound what is announced, not the disk": the comparison with free space can be wrong on a disk that compresses. If "Extract Anyway" there mostly succeeds, the comparison should only be logged, as that brief wanted.

## Consequences for other areas

| Record or package | What changes |
|---|---|
| `0008` §3, rungs 3 and 4, `Stalled`; §4 "Directories" | section 5 |
| `0008` §3, `Dismissed` | to `GoAhead` it ends the job |
| `0014` (`Planned`) | the field `makes` |
| `0028` item 1's table | a column for this question: Escape presses "Cancel" on all four |
| `0032` "Referred" 3 | settled. Its "Deferred", first row, stays: a worker that is *killed* leaves its empty folders |
| `0033` | nothing new for the account. Folders that were taken back are not told |
| **M3.C** | does not turn the tree on before part b |
| **M4.B** | the two booleans; both errors in the descriptions |
| **M5.A** | adding and deleting may use `NotEnoughRoom` for the staged archive; not ruled here |
| **M6.A** | counts as it goes; test 1 with the 408 KB file: asked at the sixth entry, and a cancel leaves nothing |
| **M6.L, M6.M** | section 2 item 4 |
| **M8** | the dialog on macOS and Windows |

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| A limit on all rows of a listing. A compressed tar can list tens of millions of things in some 50 MB | M6.A: the app's memory for 10 million listed entries, with the tree on | `TableFull`, at 2³² |
| A ceiling on everything a job makes, for callers that unpack strangers' archives | the first such caller, or M4.B if a script's author asks | the two booleans |
| `PerFile` makes the folders twice, in staging and in place, which costs time and inodes and is not in the comparison | M7.E: files staged side by side under numbers, against the mirrored tree, on the 98,852 folders | mirrored, as `0008` §5 has it |
| What a folder costs on NTFS and APFS, and how long removing 100,000 takes | a run on the hosted runners, with part a | nothing depends on it |

## Revisit if

- An honest archive is asked about for its folders. The factor is then wrong, or "unlisted" is.
- Somebody meets an archive that fills a disk with *listed* things and was not warned.
- "Extract Anyway" after "Not enough space" usually succeeds.
- People report a cancel that seems to hang because it removes for minutes. Then the row needs words, or the person a way to leave the rest.

## Amendments

### 2026-12-26: by the building of section 5

Section 5 was built before the rest, as section 7 allows. Each fills a gap; none changes what was ruled.

1. **§5.2, when a snapshot is sent.** Also if calls came back and nothing was removed. In a tree in which other people have put something into every folder `removed` stands still while the worker is at work, and the host would end it.
   While the job cleans up, one is sent at least every `cancel_grace / 2`, whatever `progress_cadence` says.
2. **§5.1, a job that is told to stop when it has long been silent** has `cancel_grace` from then. What is counted is a call that is begun, too, and not only a removal that returns: most of the calls of a removal open, list or rename.
3. **§5.4, a job that commits one new folder as a whole** (`StagedRoot`) has made its folders in staging. Those that no entry stands for are removed there, before the commit, so that they never appear. A cancel in between is heeded.
4. **§5.4, the destination itself,** if the job had to make it, stays after `Completed` even if nothing is in it. The person named it.
5. **§5.5, how a way is held** that is deeper than a process may hold open (a path can name 2000 folders, and macOS gives a program 256 descriptors): the last 32 folders, and above them every 32nd. One that was let go of is
   gone into again, from the next one above it that is held, one name at a time and through no link.
6. **What others did to the folder meanwhile.** One with something in it stays; so does whatever has the name of one and is no folder, a link among it; and one that was moved is where they want it. The first two are said, in one `GuaranteeDegraded` with the
   first of them and the number, unless what is in it is the job's own committed file. The same if the system refuses. **What cannot be told is an empty folder that somebody made in the very place of one that they had removed: it goes.** A folder has nothing to
   know it by: its number is given to the next one at once (ext4), or changes while it is there (FAT).
7. **`JobStageCounters::removed`** and `JobStageContext::add_removed` carry the count from whoever removes to the snapshot. What is removed from staging is counted with the rest.
8. **What had to be mended for it.** A job asks on its way down, for each folder, whether to go on: one name can have two thousand made, which took six seconds on NTFS, so the threads of a cancelled job had not stopped within the grace.
   And on Windows an empty folder's removal took a junction to be one; it is refused now.
9. **"Deferred", 4, is answered:** taking back 99,939 folders took 18.8 s on the hosted macOS runner, and 7,708 took 8.7 s on the Windows one, so 100,000 would be some two minutes there (reckoned). Debug builds.
10. **Not built:** `JobProgressSnapshot::folders`, `JobCommitReport::folders`, `JobMakes`, and all of sections 2 to 4 and 6. Test 6 (memory) runs without `Unlimited`, since there is no limit yet, and with a quarter of the folders; the whole of it was run by hand (`docs/research/commit-and-containment.md`, "Taking folders back").

### 2026-12-26: the roadmap's letters

11. **Section 7, "Bounded making".** Part b, the limit on the store's listing, is roadmap package **M3.O**, and brings the type `JobUnlistedFolderLimit`, which both parts use. What is left of part a is **M3.R**. It is in M3 and not just before M6.A, because it
    writes in the four plans and in both realisers, where M3.D to M3.H work.

### 2026-12-26: as built by M3.O (section 6, and the type of section 2)

Each fills a gap; none changes what was ruled. Numbers: `docs/research/store-collections-at-scale.md`, "Folders that nobody listed".

12. **Who is counted when `allows` is asked.** The folder that is about to be made is among `unlisted_folders`, and the entry that needs it among `entries`. `allows` says yes at the limit itself. So there are at most 10,000 rows, and not 10,001. Whoever counts as it
    goes (section 2 item 3) asks in the same way.
13. **A folder that is listed after all stops counting**, as in section 2 item 3, until the first "no". That one is final: a folder listed later makes no room any more.
14. **"The deepest folder that has one"** need not have a row above it for each part of its path. A listed folder past the limit has a row called `d/d`, and what comes after it in `d/d` is under that row, by its last name alone; also if `d` is listed later.
15. **A folder that is listed past the limit does not gather what came before it.** `d/x` has its row above it by then, and rows do not move. It stands beside `d`, under its whole path. So who selects `d` there and extracts it does not get `d/x`. The archive has to have passed the limit and to list its folders
    after what is in them.
16. **The name is the rest of the path as the archive has it**, with a `//` or `./` that may be in it.
17. **How it is said.** The worker posts `Message::UnlistedFoldersWithoutRows` once in a listing, and it becomes a `StoreDiagnostic` of that name. `DerivationFailed` would have said that rows are missing.

### 2026-12-26: by M3.A, what the derivations make of amendment 15

18. `d/x`, whose row came before the late `d/`, is still found by whatever finds `d`, since a filter looks at paths, and then stands beside it: Select All in a filtered list has both. Sorted by name `d/x` comes right after `d`. By any other column, and with folders first, the two are far apart and nothing shows that they belong together. The
    projection of a selection changes nothing about it. So the derivations make it no worse, and only a filter makes it better; whoever selects `d` alone still leaves `d/x` out. The question stands.

### 2026-12-26: as built by M3.R (sections 1 to 4)

19 to 26 fill gaps. **27 and 28 change words that were ruled.** What was seen is in `docs/milestones/m3/gnome.md` and `kde.md`; what the count costs is in `docs/research/commit-and-containment.md`, "Asking before it is too much".

19. **§1, by which names.** By those that the files will have, and as the destination tells names apart: `Docs/a` and `docs/b` are in one folder where they are one for the disk. For such a destination the names are folded and sorted once more, which takes
    0.19 s for a million folders; elsewhere the sum over neighbours does, as ruled.
20. **§1, `files`.** Of several entries of one name one counts, unless `KeepBoth` was said beforehand; and that is the first, which is written whatever is decided about the second. A hard link is none: it takes no room of its own.
    **`entries`** has those that were refused by their names as well, as the row's total has.
21. **§1, `JobCommitReport::folders`** is 0 of a job whose threads were given up on: nobody knows then.
22. **§2.3, "says more than".** `is_all: false` means that there are *more than* `folders`, and that is the last number that was allowed: "More Than 10,000". `entries` are those that have gone by, the one that is come to among them. Once somebody has agreed
    nothing is counted any more.
23. **§3, free of something that is not counted.** Not only `f_files`: a file system can say that it has no blocks at all, and none free. A tmpfs without a limit does (run), and one that a program serves and that does not say. That is not known, and not full. macOS is
    asked by `statfs`, since `statvfs` has the number of files in 32 bits there.
24. **§3.2, "one of them is in the destination".** Looked for only if it does not fit. A name that nobody can look at may be there. The diagnostic is a variant of its own, `JobDiagnostic::MayNotFit`, and is written under `TakeWhatThereIs` too.
25. **§4, which of the two numbers a sentence is about** is said by `JobRoomLacking::of`, which the engine decides by as well. If both do not fit it is about bytes.
26. **§4, conformance.** C12 wants the numbers in each of the four texts, "Cancel" under Escape, and never `SetsAside`: nothing of the job goes on meanwhile. C4 does not want "Extract Anyway" under Return; and on Windows "Cancel" may be the default here, as
    ruled, though it stops the job, because there is nothing yet that this would cost. Each plan's row has a second line, for when nobody knows how many it will be; KDE says both where it says that a job waits.
27. **§4, the texts, are about what is extracted and not about the archive.** "“photos.zip” has 200 items" and "“photos.zip” unpacks to 1.6 GB" are false of a selection, and the question is asked about one too (§1). So: "Extracting 200 items from “photos.zip” makes 380,000
    folders that it does not list. …", "Extracting from “photos.zip” takes 1.6 GB, and “Backup” has 900 MB free", "Extracting from “photos.zip” makes 380,200 files and folders, and “Backup” has room for 262,000 more"; and in the errors "Extracting this takes …". A third text says
    what is known without an index: "The first 6 items of “photos.tar.gz” alone make more than 10,000 folders that it does not list. …"
28. **§4, the headings on macOS and Windows** are written as sentences are, as every other of theirs: "Make 380,000 folders?"
29. **§2.4, a delegate,** has nothing built for it: none can be chosen yet (M6.L, M6.M). When one can, it is not to be started before `asks_whether_to_go_ahead` has returned.

### 2026-12-26: by 0047, the second reading of these

30. **Amendment 15 is overturned, and 18 answered.** The rows stay where they are. But a selected folder stands for every entry of the snapshot whose path leads through it, wherever its row is, for an extraction and for what is told of a selection. So `d` alone brings `d/x`, and also what is in a folder further down that has a row of its own (amendment 14). Not built: M3.P (0047 item 5).

### 2026-12-27: by M3.P, as built

31. **Amendment 30 is built** (`EntryTable::is_led_through`). *Through* a folder is what is further down than it: a second entry for the same folder, or a file of its name, is not in it. The archive's own root (`./`) goes on containing nothing. A folder that the archive lists twice has everything in it whichever of the two is selected, past the limit; before it, that is so of the first alone.
    It holds as well for a folder that a filter hides and a script asks about (`everything_in`).

### 2026-12-27: what a stopped job says it committed

Mended after `folders_that_come_by_are_counted_as_they_come` failed on the hosted macOS runner. It fills a gap; nothing that was ruled changes.

32. **§5, `JobCommitReport::entries`.** An entry that stands for a folder was counted when the folder was made, and stayed counted when the stopped job took it back. Which it was depended on whether a file came into the folder before the stop. It is counted
    now when it is known that the folder stays: at once if the job ran to its end, and otherwise after the removal, less the entries of what is gone. An archive that lists a folder twice has two entries for it, and both go. A folder that was there before the job stays, and so does its entry.
33. **An entry for the destination itself (`./`)** goes likewise if the job had to make the destination and takes it back.
34. **A job whose threads were given up on** before the folders were settled counts no entry that stands for a folder, as it says 0 for `folders` (amendment 21): in the app's own process such a thread can come back after the report, and goes on removing. So the number can be too small there, and never too large.
35. **`JobCommitReport::folders`** was too large if somebody else had removed, moved or replaced a folder with others of the job's in it: only the topmost was looked for, or none. What was in it counts as gone with it.
36. **What does not change.** `JobProgressSnapshot::entries` are those whose processing has ended and `folders` those that were made; neither says what is there, neither shrinks, and `removed` stands beside them. `bytes` are of files, which no stop takes back. Only `Completed` has an account (0033 section 1), and no listed folder is taken back then.
37. **The invariant of 0047** (`entries + entries_left_out` is `JobMakes::entries`) is one of a job that ran to its end. Of a stopped one the sum is at most that, since there are entries that it never came to; the engine's tests hold that now as well (`extract/tests/support.rs`).

### 2026-12-27: by M3.D, section 4 on GNOME

38. **"Extracting 1 items".** The texts of the question have a second body for where the number that they count by is 1: `{entries}`, or `{needed}` of files. In it that number is a word, and C12 asks for it. GNOME's realiser shows the old text until M3.G takes the new one; the other three plans have none yet (M3.E, M3.F).

### 2026-12-27: by M3.E, on KDE

39. **Item 38 on KDE:** the plan has the second texts, and C12 asks for them. ~~The realiser shows the old ones until M3.H takes them.~~ (It has: amendment 47.)
40. **Section 1, the bar on KDE.** `KJob` measures bytes unless it is told otherwise, so the bar stood at 0% beside "Making folders: 300 of 380,000". The plan says that it measures folders meanwhile (`KJob::setProgressUnit`), as GNOME's bar does, ~~and bytes from then on~~ (amendment 48).

### 2026-12-27: by M3.F, on macOS and Windows

41. **Item 38 is done for these two:** the plans have the second texts, and C12 asks for them. Neither has a realiser that could show the old ones.

### 2026-12-27: by M3.G, on GNOME

42. **Item 38 is built:** each of the texts that counts by 1 has its other form in the dialog.

### 2026-12-27: by 0051

Built with roadmap M3.W.

43. **Section 4, the table of words,** and with it amendments 26, 27, 28 and 38, is read with the words of 0051 section 2. The headings about room are "Not Enough Space" and "Too Many Files for the Disk"; no text says what the operation is called, and above each stands which job it is, "Extracting “photos.zip”", as a paragraph of its own.
44. **The button that goes on** is called what the job's operation declares (`OperationJobDoubts::MayAsk { go_on }`), whole, with its access key; "Extract Anyway" is the archiver's. On KDE its icon is `arrow-right` and no longer that of extracting.
45. **C12** asks for `{destination}`, `{needed}` and `{free}` in the texts about room, and no longer for `{archive}`. It asks which job it is in the line above, and that the button is the operation's.
46. **Who may ask.** A job whose operation does not declare it is not asked about: the store answers `Dismissed` and writes `JobDoubtNotDeclared`. The errors that a script gets are as they were.

### 2026-12-27: by the second reading of M3

47. **Amendment 39 is built.** KDE's realiser shows the second texts since M3.H (`words_of_go_ahead` in `crates/diogenes-realise-kde/src/prompt/job.rs`, with a test). Amendment 42 says so for GNOME, and nothing said it for KDE.
48. **Amendment 40, after the folders:** the bar measures bytes if their total is known and not 0, and *items* otherwise, since a thousand empty files are nothing by their bytes (`set_progress` in `crates/diogenes-kde-toolkit/src/job.rs`). The code is right, and the sentence was short of it.
