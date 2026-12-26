# Motion 23, brief FOR: what an archive does not show, it must not do in bulk

**Position.** A job counts the folders that no entry stands for, and does not make them by the ten thousand unless somebody has said so. The limit should not be the strawman's flat 100,000 but a proportion, `max(10,000, 4 × entries)`: a flat number refuses honest large trees and lets a 408 KB file through to 100,000. Ordinary data at deflate's best is another question, because its size is in the list, in the progress and comparable with the free space, whereas today the 380,000 folders are in no number at all.

Everything marked *run* was run on 2026-12-26 on this machine (Linux 6.18, ext4, 4 cores, other builds going on). Remote sources were read that day on their main branches. No dialog was built or shown.

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| `max_unlisted_folders: 100_000` | `max(10_000, 4 × entries)` | Real trees exceed 100,000 honestly; none I found exceeds one folder for each file at scale (below) |
| The job "does not begin" and an attended job is offered a way past, "as `0024`" | One question of the job's own, before it writes anything. Unattended: the typed error | `0024`'s way past belongs to a document that did not open. This one did. `0030`'s alert has only a button that tells the store nothing |
| Silent about formats without an index | Counted as they go by; the same question, at the limit | A `.tar.gz` cannot be counted beforehand without reading it twice |
| The listing "stops making rows … and says so" | It stops making *folder* rows; every entry keeps its row, with the rest of its path as its name | Nothing listed may disappear from a list |
| `Planned` says how many things will be made | Kept, by kind; and listed bytes are compared with the free space, for the log | Question 4 |

## The evidence

**1. In a compressed tar this is not a nuisance but a way to end the app.** *Run:* Python's `tarfile`, GNU format, 20,000 empty files, each 1901 folders deep under a name of its own.

| | File | Folders nobody listed |
|---|---|---|
| the motion's zip, as I rebuilt it | 1,538,422 bytes | 380,200 |
| the same as `.tar.gz` | 4,273 bytes | 380,200 |
| 20,000 names, `.tar.gz` | **407,886 bytes** | **38,020,000** |

The numbers are arithmetic from the names; I extracted only a tenth of the first. At 4 KiB each, the last is 156 GB on ext4, and one inode each. This disk has 16,777,216 inodes (`df -i`), so it could not hold them at any size.

The app pays at *opening*. I copied the shape of the store's `FolderIndex` (a map per folder, `Box<str>` names) into a toy and put 380,200 folders in: 88,656 KB, or 233 bytes each, before the table's own rows. For 38 million that is about 8.9 GB, in the UI's process. `0008` keeps archive bytes out of that process so that a bad archive cannot take the windows with it. An unbounded folder tree gives that away from M3.C on.

**2. Honest archives are nowhere near a proportion, and are over the flat number.** *Run:* every zip-like and tar-like file on this machine, by name and size once, and every directory tree on it, counted as if zipped with no entry for any folder.

| | Result |
|---|---|
| 603 zip-likes | 169 have unlisted folders. The most: 386, for 819 entries (`microsoft.windowsappsdk.winui.2.6.4.nupkg`) |
| 455 tar-likes | 391 have some. The most: 680, for 695 entries (`windows-0.101.0.crate`) |
| more unlisted folders than entries | 5 archives of 1058: one of our own escape corpus, four of Go's `tar` test files. The largest has 29 folders |
| 73 trees with at least 1000 folders | **highest ratio 0.93** folders for each file (nixpkgs' `python-modules`: 9636 for 10,353) |
| `/nix/store` as one tree | 208,246 folders, 791,709 files, 0.26 |

The last row defeats the strawman's number: zipped without folder entries, it would be refused, with not one odd path in it. The motion's archive has 1900 for each file. A factor of 4 is over four times the worst large honest tree I have, and about 475 times under the hostile one.

This is no accident. An unlisted folder exists only because an entry lies below it. To have many of them for each entry takes long chains that hold one thing, and people do not make those by the ten thousand.

Archives without folder entries are ordinary. .NET's `ZipFile.CreateFromDirectory` writes one only for a directory that is empty ([ZipFile.Create.cs](https://raw.githubusercontent.com/dotnet/runtime/main/src/libraries/System.IO.Compression.ZipFile/src/System/IO/Compression/ZipFile.Create.cs), `IsDirEmpty`), and Info-ZIP's `zip` has `-D`. So the count must never be refused by itself.

**3. The usual tools do not look.** *Run* on a tenth of the motion's archive (20 files): Info-ZIP `unzip` 6.00 and `bsdtar` 3.8.10 each made 38,020 folders, returned 0 and said nothing. CERT's rule for extracting zips asks programs to refuse beyond a limit, and its example counts bytes and *entries* ([IDS04-J](https://cmu-sei.github.io/secure-coding-standards/sei-cert-oracle-coding-standard-for-java/rules/input-validation-and-data-sanitization-ids/ids04-j)). An archive of 200 empty entries passes both. I did not try 7-Zip, Ark or Explorer.

## The design

```rust
// diogenes-job-proto/src/spec.rs, in JobTuning
pub unlisted_folders: JobUnlistedFolderLimit,

/// How many folders a job may make that no entry of the archive stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobUnlistedFolderLimit {
    /// Whichever is more. Default: 10_000 and 4.
    AtMost { always: u64, for_each_entry: u64 },
    Unlimited,
}
impl JobUnlistedFolderLimit { pub const fn allows(self, folders: u64, entries: u64) -> bool; }

// JobEvent::Planned gains `makes`. `None`: the archive has no index.
pub struct JobMakes { pub entries: u64, pub unlisted_folders: u64, pub bytes: Option<u64> }

// JobError
MakesTooManyFolders { archive: JobWirePath, folders: JobTotal, entries: u64 },

// diogenes-job-model/src/prompt.rs
JobPromptQuestion::ManyUnlistedFolders { folders: u64, is_all: bool, entries: u64 }
JobPromptAnswer::MakeTheFolders          // stopping stays JobControl::Cancel, by 0028 item 2
```

1. **Whose bound.** The engine's. It is a property of names, so it is the same for every backend. The store uses the same `allows`, with the same defaults. A delegate that writes by itself is not started for an archive over the limit until somebody agreed.
2. **What is counted.** Distinct folders among the names that the *selection* would give, less those with an entry. A single file from the hostile archive makes 1901 and is never asked about. A `Test` makes none.
3. **With an index**, after `gather` and before `Planned`. `GatheredEntries::folders` is a sorted map already, so the distinct ancestors are, for each key, the components it does not share with the key before it. No set is needed. *Run* as a toy: 380,200 folders in 18 µs, 255,051 in 29 ms, the second checked against a hash set.
4. **Without one**, folders are counted as they are first made. The index of them stops growing at the limit, so it is bounded too.
5. **Attended:** the question. **Unattended:** `MakesTooManyFolders`, which never asks (`0008` §3, `0012` C8). A person who agreed is not asked again in that job.
6. **What is refused is the job, not the entries beyond the limit.** Which 5 of 200 files fit would depend on their order, and half a tree helps nobody.
7. **A script** raises the number, or passes `Unlimited`, in the specification. As a verb it is one boolean, "may make many folders", since a script's author knows whether the archive is theirs and not how many folders it has.
8. **Free space.** The engine compares listed bytes with `free_bytes` and writes a diagnostic if they exceed it. It does not refuse: a file system that compresses can hold more than it says is free.

## Worked through

**A. A stranger's `photos.zip`, the motion's file; "Extract Here".** The worker reads the index, counts, and asks with nothing written:

> **Make 380,000 Folders?**
> "photos.zip" has 200 files, but extracting them would make 380,000 folders that it does not list. That can fill a disk and take long to remove.

| | The question, in the forms that `0028` and `0030` already use | What is spared |
|---|---|---|
| **GNOME** | `AdwAlertDialog`: "Cancel" (Escape), "Extract Anyway" | 1.556 GB of ext4, 98 s, and over two minutes of `rm -r` (the motion's measurements) |
| **KDE** | `KMessageBox`, warning, "Extract Anyway" and "Cancel" | the same on ext4; on btrfs not measured |
| **macOS** | `NSAlert`, as a sheet if there is a window | this very file makes nothing there, since each path is over 1024 bytes. One made for the Mac has some 500 folders for each entry and is asked about. What a folder costs on APFS I did not measure |
| **Windows** | a prompt frame, "Extract anyway", "Cancel" | each folder is at least one 1 KB record of the master file table, and "the size of the MFT does not decrease" when they are deleted ([Microsoft](https://learn.microsoft.com/windows/win32/fileio/master-file-table), [record size](https://learn.microsoft.com/troubleshoot/windows-server/backup-and-storage/disk-space-problems-on-ntfs-volumes)). **There, removing them does not undo it** |

A script gets, on all four: "This archive would make 380,000 folders for 200 files, and lists none of them. Nothing was extracted. If the archive is one you trust, allow it to make many folders." If the document is open in a window, the list shows the first 10,000 folder rows and then each remaining file under its remaining path.

**B. A colleague's project, 791,709 files in 208,246 folders, zipped by a .NET tool on Windows.** The limit is 3,166,836. Nobody is asked on any platform; the log has both numbers. Under the strawman all four would have stopped it with a sentence about filling disks, and its reader would learn to click past that sentence.

**C. The 408 KB `.tar.gz`, once M6.A reads tars.** Opening it costs the app 10,000 folder rows and 20,000 entries, about what a middling archive costs, and not 9 GB. Extracting asks when the count passes 10,000, which is at the sixth entry, and says "more than". "Cancel" then removes the empty folders the job made (`0008` §4).

## Why an ordinary bomb is another question

1.5 MB of zeros claims 1.57 GB, about the same disk. But the list says 1.57 GB, the job says "of 1.57 GB", an entry is held to that size (`0008` amendment 48), and other software compares it: Ark refuses if the listed sizes exceed what is available ([jobs.cpp](https://raw.githubusercontent.com/KDE/ark/master/kerfuffle/jobs.cpp)), and GNOME Files says "Not Enough Free Space to Extract" ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file-operations.c)). Both sums are of bytes in files, and for the motion's archive that sum is **0**. Honest logs and disk images pack a thousandfold; nothing honest in my counts has 1900 folders for a file.

`0024` ruled the same way: it bounds data that entries *share*, because their sizes together are false, and leaves plain deflate alone. The line is what the person was shown.

## Objections

**"It can be cancelled and removed."** Only by someone who knows. The job says "bytes 0 of 0" and ends as a full success. For whoever looks away for 98 seconds there is no moment to cancel. In the app's listing there is no cancel that gives back memory already taken, and on NTFS removal does not give the space back.

**"Bound the disk instead; that is the harm."** What a folder takes is the file system's affair: 4 KiB here, 1 KB or more in NTFS, inodes elsewhere. An estimate would be wrong on most disks, and different for one archive on two machines. A count is the same everywhere and can be said in one sentence.

**"Bound everything a job makes."** Then the archive with a million *listed* files is refused, which `VISION.md` wants scrolled and extracted. Those are shown and counted.

**"By the file's length, like deflate's 1032."** The motion's own table answers this: for zip and `.tar.gz` such a bound differs some 150-fold. Entries are the measure that no compression changes.

**"An attacker adds folder entries, or more files."** Then the archive *shows* them, which is the aim. This is not a promise that a small file does small things. It bounds what is unannounced to four times what is announced.

**"A fourth question on four platforms for something nobody has met."** This is the best objection. The answer is that the machinery (questions without a window, set aside, withdrawn) exists, and that this one needs no scope, no "apply to all" and no text field. The cheaper form is to refuse attended jobs too. That is a ceiling, which CLAUDE.md rules out.

## What it costs

- One question, one error, one setting in the wire format, and a boolean that scripts will rely on for good.
- **Two numbers chosen from one machine.** It is a developer's, with much of Nix in it. The nearest honest thing I can imagine is a store that keeps each object below more than four folders of its own, some 2000 times over, in an archive without folder entries. It would be asked about once, wrongly, and unattended it would fail with a sentence that says what to do.
- **A tar without an index is caught late**, with up to the limit made, and by the entries seen so far. One that lists its folders *after* their contents could be asked about although it lists them all.
- Folders that are already at the destination are counted as if they were made. So the question says "would make" of a number that can be too high.
- A person who presses "Extract Anyway" gets 380,000 folders. That is their right; they were told the number.
- A listing past the limit shows long names in place of a tree. That is ugly, and loses nothing.

It is best built in two parts: the engine's count, error and `Planned` before M6.A, and the store's limit with M3.C, since that is the package that turns the folder tree on.

## How to repeat the counts

Unlisted folders of an archive: the set of all proper ancestors of all names, and all names that are folders, less the names that are folders' entries; `""` and `.` left out. Trees: `os.scandir` without following links, counting a folder only if a file lies somewhere below it, since an empty one would need its own entry. The hostile files: names `f"{i:06x}/" + "d/" * 1900 + "f"`, by `zipfile` and by `tarfile` (`w:gz`, `GNU_FORMAT`).
