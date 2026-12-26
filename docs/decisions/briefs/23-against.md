# Brief against motion 23: bound what the disk has room for, not what the archive forgot to list

**Position.** The proposition bounds *unlisted* folders, and whether a folder is listed depends on the tool that wrote the archive and not on what the archive does: the same 380,000 folders, listed, fit in a `.tar.gz` of 1.8 MB, and rule 5 lets them through.
I propose that every job count all it will make (folders included, listed or not), compare that with the room the destination has in **bytes and in number of files**, and ask or refuse only if it does not fit; if it fits, the job says the number and goes on.
What protects a person after that is that stopping takes back what was made, which today it does not: I cancelled jobs, one of them on an archive the proposition permits, and tens of thousands of folders stayed.

## What the proposition gets right

- "No number anywhere has the folders in it" is a fault. Counting them, and saying so in `Planned`, is adopted.
- A job should refuse *before* the first folder, with a way past for a person and a parameter for a script. Adopted.
- It is the engine's bound and not a backend's: folders follow from names. Adopted.
- 100,000 would seldom hit an honest archive. In 946 archives on this machine (`.crate`, `.jar`, `.zip`, `.whl`, `.nupkg`, `.tar.*`), the most unlisted folders in one was **680** (`windows-0.101.0.crate`). My objection is less that it cries wolf than that it guards the wrong door.

## Four things wrong with it

**1. "Unlisted" measures the writer.** Of those 946 archives, 486 have at least one unlisted folder. All 384 crates, 13 wheels and 4 NuGet packages list none of theirs; the 11 `.tar.xz` list every one. On Windows, .NET's `ZipFile.CreateFromDirectory` writes an entry for a folder only if it is empty
(`if (ArchivingUtils.IsDirEmpty(fullPath))`, [ZipFile.Create.cs](https://raw.githubusercontent.com/dotnet/runtime/main/src/libraries/System.IO.Compression.ZipFile/src/System/IO/Compression/ZipFile.Create.cs)). So one honest tree is refused or not by which program packed it.

**2. It is walked around for free, in the format it is meant for.** Made with Python's `tarfile`, not extracted:

| Archive | Size | Under the proposition |
|---|---|---|
| 380,000 **listed** folders, `.tar.gz` | 1,785,688 bytes | permitted (rule 5) |
| the same, `.tar.xz` | 478,768 bytes | permitted |
| 380,000 listed empty *files*, `.tar.gz` | 2,356,163 bytes | permitted |
| 98,852 unlisted folders, `.zip` | 399,590 bytes | permitted (below the limit) |

"They are shown, and counted" is no defence for "Extract Here", where nobody has looked at a list.

**3. For a compressed tar it cannot be done as written.** `extract` in `pipeline/extract/mod.rs` gathers entries before planning only `if facts.indexed`; otherwise "the plan is made without knowing them", since reading twice would mean decompressing twice. So `Planned` cannot say the number and the job cannot "not begin".
The motion calls tar the reason to settle this now.

**4. It accuses.** "That is how a small file is made to fill a disk" would be said to someone with 400 GB free, and not said of 1.5 MB of zeros that unpack to 1.57 GB. It is also a claim about ext4: how much a folder takes is the file system's affair.

Rule 4 has a fault of its own. A file whose folder gets no row has nowhere to be shown but in the wrong place, or nowhere. That is worse than a long list.

## What I ran

A fresh 4 GB ext4 volume (`mkfs.ext4` defaults: 262,144 inodes), `target/debug/diogenes-job`, unattended. "The motion's zip" is a rebuild of the same shape, 1,536,422 bytes. Times are a debug build's.

| Run | Seen |
|---|---|
| The motion's zip, to the end | after 14 s `Completed`, 0 entries committed, 200 left out, "No space left on device". One inode was free, and **2.8 GB**. The folders stayed |
| The motion's zip, cancelled after 12 s | the engine gave up on its own cleaning 3 s later. **205,632 folders left** under the destination (the second of two runs; the first ended the same way, with some 220,000 inodes in use) |
| The 98,852-folder zip, which the proposition permits, cancelled after 3.5 s | the same, **52,890 folders left** |
| That zip, to the end | 197,670 inodes in use at the peak: twice its folders, since under `PerFile` the tree is made in staging *and* in the destination |

Three facts follow, none of them in the motion:

- **Folders run out of inodes before they run out of bytes.** ext4 gives one inode to 16 KiB by default (`inode_ratio`, `/etc/mke2fs.conf`), and a folder takes 4 KiB. A check of free *bytes* passes here.
- **The cost is double while the job runs.** At its peak the motion's archive needs 760,000 folders, not 380,000.
- **"It can be cancelled and removed" is false at this size.** `cancel_grace` (3 s, 0008 §3 rung 3) is meant for threads that are stuck, and here it cuts off one that is busy removing. `rm -r` of the 205,632 took 3.1 s by itself, so a release build would not reliably make it either. The journal cannot help: it does not name folders in the destination (0032 "Deferred", first row).

## The alternative

**A job says what it will make, and does not begin what does not fit. Whatever stops it, it takes back.**

```rust
// ---- diogenes-job-proto, plan.rs --------------------------------------------
/// What a job will have made at its fullest moment: staging counts as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobFootprint {
    pub files: u64,
    /// Every folder, listed or only on the way to something.
    pub folders: u64,
    /// Of those, the ones that no entry stands for. Said, never judged.
    pub folders_unlisted: u64,
    /// At the least: listed sizes, and what an empty folder was seen to take here.
    pub bytes_at_least: u64,
}
JobEvent::Planned { plan, resolution, footprint: Option<JobFootprint> }  // None: a stream

// ---- diogenes-job-engine, device/mod.rs, beside `free_bytes` ----------------
/// Files and folders that can still be made. `None`: the file system has no such
/// limit, or does not say.
pub free_things: Option<u64>,

// ---- diogenes-job-proto, spec.rs, in `JobTuning` ----------------------------
pub room: JobRoomPolicy,
pub enum JobRoomPolicy {
    /// Ask if attended, refuse if not. The default.
    MustFit { keep_free_bytes: u64, keep_free_things: u64 },
    /// The caller knows better: a disk that compresses, a quota we cannot see.
    TakeWhatThereIs,
}
/// For a caller that unpacks what strangers send. `None`, the default: no ceiling.
/// Holds for ALL that is made, listed or not.
pub at_most: Option<JobCeiling>,
pub struct JobCeiling { pub things: u64, pub bytes: u64 }

// ---- diogenes-job-proto, error.rs -------------------------------------------
NotEnoughRoom { destination: JobWirePath, needs: JobFootprint, free_bytes: Option<u64>, free_things: Option<u64> },
OverCeiling   { archive: JobWirePath, needs: JobFootprint, ceiling: JobCeiling },

// ---- progress and report ----------------------------------------------------
JobProgressSnapshot { /* … */ pub folders: JobAmount }
JobCommitReport     { /* … */ pub folders: u64 }
```

1. **Counting costs no second table.** `GatheredEntries::folders` is a `BTreeMap` of paths, already sorted. The number of distinct folders is the sum, over neighbours, of the components that the next does not share with the one before:

   ```rust
   fn distinct_folders<'a>(sorted: impl Iterator<Item = &'a Vec<OsString>>) -> u64 {
       let (mut before, mut count): (&[OsString], u64) = (&[], 0);
       for folder in sorted {
           let shared = before.iter().zip(folder).take_while(|(a, b)| a == b).count();
           count += (folder.len() - shared) as u64;
           before = folder;
       }
       count
   }
   ```
   It counts what *this job* makes, so extracting one file of the 200 needs 1,900 folders and passes.

2. **Fitting** is `files + folders`, twice the folders under `PerFile`, against `free_things`; and `bytes_at_least` against `free_bytes`; each less what is to be kept free. What a folder takes is asked of the empty staging directory that the probe tries names in (`st_blocks`: 8 × 512 on ext4, run). Where nobody says, it counts as nothing: **never refuse on a guess.**
   On Unix `free_things` is `f_favail`. btrfs's `statfs` does not fill in the file counts ([super.c](https://raw.githubusercontent.com/torvalds/linux/master/fs/btrfs/super.c)), so a total of zero means `None`, not "none left". Windows has no such number in `GetDiskFreeSpaceExW`: `None`.

3. **A stream** has `footprint: None`. The job counts as it goes and asks the disk again at most once a second; when only what is to be kept free is left, it stops before the disk is full, with the same question or error. The ceiling works the same way. This is the one form of a bound a `.tar.gz` can have without being read twice.

4. **What a person reads**, only if it does not fit: *"This archive makes 380,000 folders and 200 files. “Backup” has room for 262,000 more."* [Cancel] [Extract Anyway]. It is true, and says what to do: another disk, or fewer items. If it fits there is no question; the job's row says "12,000 of 380,000 folders" where it now says "0 of 200".

5. **Taking back.** `cancel_grace` measures *silence*: while `CleaningUp`, each removal that returns starts it anew, and the host's rung 4 waits as long as it is told of progress. A device that does not answer is given up on after 3 s as today. A folder made only on the way to an entry that was then left out goes too, also after `Completed`. This amends 0008 §3 rungs 3 and 4 and §4 "Directories"; the promise in §4 cannot be kept without it.

6. **The store's listing** is a question of memory, so the limit is on **rows of any kind**: eight million, about 1.1 GB at the 140 bytes a row takes by `store-collections-at-scale.md` (112 + 28). `TableFull` exists, keeps what it has, and says so; today it comes at `u32::MAX` rows, some 600 GB, which is never.

### The six questions

| | Answer |
|---|---|
| 1. What is bounded | room at the destination, in bytes and things. Not the ratio, not "unlisted" |
| 2. The number | the disk's own. `keep_free`: 256 MiB and 10,000 things, to be measured. No honest archive is near it unless it truly does not fit |
| 3. Refuse, ask, say | does not fit: ask a person, refuse a script. Fits: say. The whole job, since half of what does not fit is of no use |
| 4. Said beforehand | yes, always where there is an index |
| 5. The listing | its own limit, on all rows, for memory |
| 6. An ordinary file at deflate's best | the same question and the same answer: 1.57 GB of zeros is weighed against the same disk |

The last row is the test of the design. The motion shows that folders at 1024 to 1 are no worse than deflate at 1032. A rule for one of two equal things needs a reason, and "the size was shown" is not one for a job that starts without a list.

## Where it goes wrong, and where mine does not

**GNOME and KDE, ext4, a small volume.** Once `rust-tar` exists, someone chooses "Extract Here" on the 1.8 MB `.tar.gz` of listed folders. *Proposition:* rule 5 passes it; the volume runs out of inodes with gigabytes free, as in my first row, and other programs on it can make no file. *Mine:* `free_things` nears what is to be kept, and the job stops, says so and removes what it made. With the motion's zip it does not begin.
Ark already refuses beforehand if the extracted size plus 1% exceeds `bytesAvailable()` ([jobs.cpp](https://raw.githubusercontent.com/KDE/ark/master/kerfuffle/jobs.cpp)); a KDE app that does not is behind Ark. That check alone would miss this case, being about bytes.

**Any platform, cancelling (run on Linux).** Someone sees that the 400 KB zip is not what they wanted and presses Cancel. *Proposition:* 98,852 is below the limit, so nothing is said; 52,890 folders remain among their files, and the job says `Cancelled`. *Mine:* the removal is let finish, and is shown.

**Windows, an honest archive.** A build server packs a tree of 120,000 folders with .NET. *Proposition:* refused, with a sentence about filling disks, on a drive with 400 GB free; the same tree packed by a tool that lists its folders passes. An unattended script fails until someone finds the parameter. *Mine:* it fits, it runs. (Constructed: I found no real archive of that size.)

## What can be said against mine

- **On a large disk, the motion's zip runs**, and leaves 380,000 folders if nobody stops it. Yes, as 1.5 GB of zeros does. They lie where the person asked, the row shows the number growing, and stopping works. A caller that wants a ceiling sets `at_most`, and it cannot be walked around by listing.
- **If a question by size is wanted all the same,** it should be asked of `files + folders`, never of `folders_unlisted`; the types above carry it with one more number.
- **Free space changes while a job runs,** and a disk that compresses holds more than it says. So it is a question with a way past, and a full disk is still handled where it happens.
- **It is more work than one counter.** Most of it is owed anyway: 0008 §4 promises the removal, and `free_bytes` is probed and read by nobody.

## Not checked

NTFS and APFS, on which I have no figure for a folder's cost; a real spinning disk; the app's own host (I ran the worker by itself); a release build; tar extraction, which does not exist yet. The scripts are in `/tmp/claude-0/s/696068242576/scratchpad/litigation/m23against/` (`count.py`, `evade.py`, `run.py`) and will not persist.
