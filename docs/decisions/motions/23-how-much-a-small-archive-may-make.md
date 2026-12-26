# Motion 23 — How much may a small archive make?

(Referred by `0032` "Referred to litigation" row 3, from
`docs/research/job-side-attacked.md`, "Folders by the hundred thousand". The
roadmap has it block nothing. It is best settled before M6.A, for the reason
given under "tar" below, and before M3.C, which turns on the folder tree.)

## Question
*An archive of a megabyte and a half, with 200 empty files in it, makes 380,000
folders. Should anything stop that, or ask, or say it beforehand? What is it that
should be bounded: data, disk, things, time?*

Run again for this motion, on ext4: a zip of 1,536,422 bytes, 200 empty files,
each 1900 folders deep.

| | Seen |
|---|---|
| on the disk | 380,000 folders, 1.556 GB. `0032` had reckoned 1.5 GB; it is so |
| time | 98 s, on a machine that others were using (tmpfs, in the research file: 3.7 s) |
| what the job said | "bytes 0 of 0", entries counting to 200, `Completed { entries: 200, entries_left_out: 0 }`. No number anywhere has the folders in it |
| removing it afterwards, with `rm -r` | over two minutes |

**What bounds a job today**, by the code:

| Bound | On |
|---|---|
| an entry is held to its listed size (`0008` amendment 48) | data, against what the person was shown |
| 1032 times the file's length, for entries that share data (`0024` amendment 32) | data, only where it is shared |
| headers and link targets no longer than the file (`0022` item 1) | what a listing costs |
| the longest path the system opens: 4096 bytes on Linux, 1024 on macOS, 32,767 units on Windows (`LONGEST_PATH`) | depth: some 2000, 500 and 16,000 folders for one entry |
| 1000 diagnostics, or 4 MiB of names | what is said |
| — | **the number of files; the number of folders; the disk they take** |

Three things that the reports do not say:

1. **It is no worse than deflate, in bytes.** 1,528,888 bytes of zip that hold
   zeros claim 1.57 GB of data, honestly listed and unbounded today. A folder
   costs two bytes of name, twice (directory and own header), and 4 KiB of ext4:
   1024 to 1, where deflate has 1032. What differs is that the zeros are *shown*,
   as a size, and the folders are not; and that it is 380,000 things to remove.
2. **The engine does not know the number.** What it gathers has the folder each
   file lies in, 200 here. Those above are made on the way to it.
3. **In a tar that is compressed, names compress too.** The same 200 names in a
   `.tar.gz` are 4,973 bytes (Python's `tarfile`), for the same 380,000 folders. A
   bound for each byte of the *file* and one for each byte of *names* come to much
   the same for a zip, and are some 150-fold apart there.

The app pays before anybody extracts: a hierarchical listing has a row for each
folder that no entry names (`FolderIndex` in the store's `listing.rs`), in the
app's own process, from M3.C on.

Fixed and not to be reargued: the bounds in the table; an unattended job is never
asked (`0008` §3, `0012` C8); a refusal says what a person can do; heuristics can
be overridden by a caller who knows better (CLAUDE.md); a job can be cancelled.

## Proposition (a strawman, written to be attacked)
**What an archive does not show, it must not do in bulk.**

```rust
/// In `JobTuning`. Folders that no entry stands for, which a job makes unasked.
pub max_unlisted_folders: u64,      // 100_000
// JobError
MakesTooManyFolders { archive: JobWirePath, folders: u64, entries: u64 },
```

1. The intake counts distinct folders, those on the way included, and `Planned`
   says how many things will be made.
2. A job that would make more *unlisted* folders than the limit does not begin.
   It says: "This archive would make 380,000 folders for 200 files. That is how a
   small file is made to fill a disk."
3. An attended job offers a way past, as `0024` has for a disputed archive. A
   script passes a number.
4. The listing stops making rows for unlisted folders at the same limit, and says so.
5. Listed files and folders are not bounded: they are shown, and counted.

## What a ruling must decide
1. What is bounded, if anything: unlisted folders, all things made, disk used, or
   the ratio to the archive's length, and of which bytes.
2. The number, with a reason, and what honest archive comes nearest to it.
3. Refuse, ask, or only say; for a person and for a script; and whether what is
   refused is the archive or the entries beyond the limit.
4. Whether a job says before it begins how much it will make, whatever the limit,
   and whether it compares that with the free space. The device probe finds
   `free_bytes`, and nothing outside it reads them.
5. Whether the store's listing has a limit of its own.
6. Whether an ordinary file at deflate's best is the same question, and if it is
   not, why.

## Things the advocates should weigh
- Honest archives with many folders exist (`node_modules`, maildirs, mirrors).
  How many have folders *without an entry*? Count, on real ones: many tools write
  an entry for each folder and many do not.
- A question that is seldom asked is read. One asked of every large archive is not.
- "It can be cancelled and removed" is true, and for `PerFile` a cancel removes
  the folders it made that are empty (`0008` §4). Nobody timed it with 380,000.
- What `unzip`, 7-Zip, Ark and Explorer do with such a file was not looked up.
- The bound is a property of names and so the same for every backend; the shared
  data's is `rust-zip`'s own. Whose is this one: the engine's, or each backend's?
