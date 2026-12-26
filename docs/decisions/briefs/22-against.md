# Brief against motion 22: a zip is listed from its directory, and its other headers are compared afterwards

**Position.** The proposition makes the second gesture (one entry) cheap and leaves the first (opening the archive) as dear as today, because its listing still reads every own header, only so that `EntryCheck` can hold `data_offset`. I defend one alternative: **an entry is identified by the place its directory gives, so a zip's listing is complete and sealed after its directory (and its links); the own headers are compared after that, in the same job, and an entry that is extracted compares its own.** When a whole-archive fact is known is then said by the session in each fact's type, and not fixed for all formats by which of two structs a field stands in.

## What the proposition gets right

- A job pinned to a seal should read the headers of its own entries and no others. I keep this.
- The bounds can be worked out from the directory alone. I keep this, and show below that it is better than "not exact".
- A compressed tar must be able to say some facts at the end only. I keep that too.
- "The archive is the listed one" is what the fingerprint and the checks say, not a second reading.

## Where it goes wrong

### 1. The first double click still costs a read for each entry

Item 2: "`list` reads each header as it comes to the entry". I measured the two parts on this machine: a zip of 20 000 entries of 64 KiB, 1.3 GB, ext4, dropped from the page cache before each run, 512 bytes for each header as `rust-zip` reads those that lie far apart.

| | reads | three runs |
|---|---|---|
| end record and directory | 3 | 2.5, 3.0, 3.2 ms |
| the same, and every own header | 20 003 | 1.26, 1.42, 1.84 s |

So nearly all of the wait is for something no row shows. On a disk that seeks, by the motion's reckoning of 10 ms each, it is 200 s.

**The rows that come early cannot be used.** `0007` amendment 52: until the listing has ended "a selection is refused, and what acts on one is disabled"; `apps/archiver/core/src/application.rs` sets `ENTRIES_ARE_SELECTED` only if the listing is `Complete`.

> **Scenario A. Windows, a zip of 20 000 photos on a hard disk** (GNOME and KDE alike; a share is of the same kind). Under the proposition rows trickle in, about five for each 50 ms batch. For three minutes the list grows, and one photo cannot be selected and extracted. After that, extracting it is quick. In mine the listing is sealed after the directory, one stretch of 1.8 MB. The first gesture is as quick as the second.

This does not rest on the disk that seeks. Between 3 ms and 1.3 s lies the difference between "opened" and "loading", on solid state.

### 2. It withholds what it has already read

`open` of a zip reads the whole directory (item 1). That gives `methods`, `apple_double` and `DuplicateNames`, exactly, before the first row. The proposition moves all three to `ArchiveListingFindings`, because a *tar* cannot know them. `encryption` is about all entries just as much, and stays at opening. So the split follows neither the question nor the cost.

> **Scenario B. macOS, a large zip with `__MACOSX/` on a hard disk.** Somebody presses "Extract All" while the list is still filling, which amendment 52 allows. `0007` D4 sends such an archive to `macos-ditto` if `apple_double != None`. But `choose_backend` is given what is known only once there is a seal (`StoreView::archive_state`), and "if nothing is known, no condition holds" (`selection.rs`). So another backend is chosen, although the session has known the answer since the first second. Under the proposition that window is as long as the reading of all headers. In mine the seal follows the directory, and the rule holds from then on.

### 3. Two definitions of the bound, in one backend

Item 4 decides the bounds from the directory. Item 5 reads a disputed archive "in full for each reading". So the same directory can pass when it stands alone and fail when it is one of two readings. `0031` rests on "trying a reading and opening it are one piece of code"; item 5 keeps the promise only by making it a second, stricter piece. In mine `read_index` is one function, for every caller, and trying four readings costs four directories.

## The alternative

### Identity: the place the directory gives

```rust
pub struct EntryCheck {
    pub stored_name_hash: u64,
    pub size: ArchiveReported<u64>,
    pub checksum: ArchiveReported<EntryChecksum>,
    /// Where the archive's index says that this entry is, any shift applied. For a zip its own
    /// header, whether or not one is there; for a tar the header in front of it.
    pub entry_offset: ArchiveReported<u64>,      // was `data_offset`
}
```

Nothing is lost. In one unchanged file the data's place is a *function* of the header's place, so two entries with one `entry_offset` always had one `data_offset`, and the new check tells apart at least as many. It is as reproducible (`0007` D5), and gives the same extraction order for data that does not overlap.

Others work this way. Go's `File` keeps `headerOffset`, and `DataOffset()` reads the header only when called ([`reader.go`, 1.24](https://github.com/golang/go/blob/go1.24.0/src/archive/zip/reader.go)). Python's `open()` reads one entry's header, compares its name there and then, and finds "Overlapped entries (possible zip bomb)" with `_end_offset`, which it takes from the *directory's* header offsets ([`zipfile`, 3.13](https://github.com/python/cpython/blob/v3.13.0/Lib/zipfile/__init__.py)). It is evidence that this can be done; the reason to do it is Scenario A.

### Facts: each says whether it is known

```rust
pub enum ArchiveWholeFact<T> {
    Known(T),
    /// This session finds it out by going through all entries. The listing's end says it.
    AfterAllEntries,
}
pub struct ArchiveSessionFacts {
    pub format: ArchiveFormat,
    pub independence: EntryIndependence,
    pub modifiability: ArchiveModifiability,
    pub reports: EntryMetadataSurface,
    pub compares_descriptions: bool,
    /// What the end records and the index show. Complete at `open` for a zip.
    pub anomalies: Vec<ArchiveAnomaly>,
    pub encryption: ArchiveWholeFact<ArchiveReported<ArchiveEncryptionExtent>>,
    pub methods: ArchiveWholeFact<Vec<ArchiveMethodUse>>,
    pub apple_double: ArchiveWholeFact<ArchiveAppleDoublePresence>,
    pub duplicate_names: ArchiveWholeFact<u64>,          // was an anomaly
    pub own_headers: ArchiveOwnHeaders,                  // was an anomaly
}
pub enum ArchiveOwnHeaders {
    /// The format has no second description of an entry, or this backend compares none.
    NotCompared,
    Compared { entries: u64, disagree: EntryDisagreementCounts, stopped: Option<String> },
}
```

For zip every `ArchiveWholeFact` is `Known` at `open`. `rust-tar` answers `AfterAllEntries`, and nobody can mistake that for "none". `CarriesAppleDouble` holds only for `Known(p)` with `p != None`.

### The listing job, in two steps

```rust
JobEvent::Listed { seal: ArchiveListingSeal, facts: ArchiveSessionFacts }  // all rows are out; what was `AfterAllEntries` is known
JobEvent::OwnHeadersDiffer(Vec<EntryOwnHeaderRemark>)   // { ordinal, disagrees }; only those that do; at most 4096 in one
JobCommitReport { own_headers: ArchiveOwnHeaders, .. }  // of a List: all; of an Extract or Test: those it read
JobTuning { header_comparison_head_start: Duration, .. }  // 100 ms

trait ArchiveSession {
    /// Compares descriptions that listing did not need. Default: `NotCompared`.
    fn compare_own_headers(&mut self, sink: &mut dyn FnMut(EntryOwnHeaderRemark) -> ControlFlow<()>, cx: &JobStageContext)
        -> Result<ArchiveOwnHeaders, ArchiveError>;
}
```

1. **`read_index`** reads the directory, and for a symlink its header and target, since a record says where a link points. The 541 zips found on this machine have one link in 153 291 entries; an archive full of links costs what it does today.
2. **The head start.** Headers are compared first, for up to 100 ms, and then the rows go out. The 20 000 large entries take 36 ms in the page cache (`zip-reading.md`). So for small archives, and those in memory, the notice of `0024` stands over the *first* row, as today. The time decides only when a remark comes; never the rows, the seal or what is refused.
3. **`Listed`** makes the document `Complete` in the store. Selecting, extracting and searching are whole from here.
4. **The rest is compared**, in file order. Closing the document stops it. The properties say "compared 7 000 of 20 000" until it ends, so nothing is reported as absent that was not looked for.
5. **A job that reads entries** reads each one's header anyway, straight before its data. It compares it, treats it as `0024` item 4 rules, and reports it in `own_headers`; the store folds that into the document, so the notice appears then too.
6. **A disputed archive**: `read_index` for each reading, as `0031` item 1 is built.

A record no longer carries the four flags; the remarks do, for the few entries that have any. Times and owners that the directory lacks become `NotReportedByBackend`, which is true: they may be in the header, and it was not read (`0007` D6).

### The bounds, from the directory

Each entry with data *claims* `[header, header + 30 + name length + packed size)`. Entries whose claims overlap share; amendment 32's rule is applied to them, in the directory's order, at `open`. So every session refuses the same entries.

- **It keeps what the bound is for.** Claims that do not overlap have packed sizes that sum to no more than the file, so these entries make at most 1032 times its length. Those that overlap are held to the same again. Together that is twice the bound, which is also what today's fuzz target allows. An extra field that leads elsewhere can hide sharing and gain nothing by it.
- **Run** against the real extents: 541 zips here, none overlaps by either way. In the corpus both ways find the same entries in `overlap.zip` and `contents-not-as-listed.zip`. They differ on `directory-outside.zip`, where there is no header at the offsets that Python gives, so my script had no real extents to compare.

**`0022` item 1** keeps its bound for links' targets, inside `read_index`. For headers its reason goes: a listing no longer looks through them. The comparison counts their bytes in the same way, stops when they come to more than the file, and says so in `stopped`. A job that reads entries has the same allowance; beyond it, it reads the 30 fixed bytes that give the data's place and looks through no extra field. The cost stays bounded, and an archive is no longer refused for headers that nobody has to read.

### What the motion asks

| | Answer |
|---|---|
| 1, 2 | by type, above; `entry_offset` replaces `data_offset` |
| 3 | A pinned job trusts the seal, and its checks cost the directory. "Extract Here" on an unlisted file opens the same way and compares each entry as it extracts it |
| 4 | in `read_index`, from the directory |
| 5 | the head start; then the notice when found; scripts read `own_headers` |
| 6 | known at `open` for zip; for tar it does not hold until `Listed` |
| 7 | **Now:** zip, all of it, before M3.C. **M6.A:** tar's `open` reads enough to know the format, its rows stream, and `Listed` carries the completed facts. An extraction in one pass opens nothing twice |

## What it costs

- **The notice can come after `Listed`**, when somebody may already have extracted a selection. Under the proposition it comes just as selections become possible, and that is a real advantage. It is bought by making everybody wait for a disagreement that `0024` found in none of 152 307 entries (one of KIO's test files was found since, whose sizes and checksums differ, and not its names). Whoever acts early is not unprotected: the action compares exactly the entries it takes, and says so.
- **A wire change:** one renamed field, two events. No listing is kept on disk, so nothing old has to be read.
- **Tests and fixtures.** `a_header_is_not_looked_through_once_…` now expects a listing at bounded cost. The two fixtures of `0031` that break the bound do it by piled headers, and must do it by links' targets instead.
- **The disk stays busy after `Listed`** for as long as the proposition's listing would have. If that disturbs an extraction on a disk that seeks, the comparison should give way; I have not measured it.
- **An entry with no header** where the directory says is found by the comparison or on reading it, not in its record.

## What would show me wrong

- On a real hard disk and a real SMB share, reading the directory takes about as long as reading every header. Then Scenario A falls. I measured neither.
- A common reader shows *other files* because of an own header's name, often enough that rows must not be usable before all are compared.
- An unchanged file is found in which `entry_offset` confuses two entries that `data_offset` told apart. By the argument above there is none.

## What was run

2026-12-26, Linux 6.18, ext4 on a virtual disk, other work going on. Scratch in `/tmp/claude-0/s/696068242576/scratchpad/litigation/a22/` (will not persist): `t.c`, plain `pread`s after `POSIX_FADV_DONTNEED`, not `rust-zip`; `claims.py`, which compares claims with real extents by Python's `zipfile`, on 541 zips of the machine by size and name once each and the 57 of the corpus that Python opens. Read: `session.rs`, `sharing.rs`, `record.rs`, `entry.rs`, `list.rs`, `selection.rs`, `application.rs`, `job_preparation.rs`, and the Go and Python sources linked above. **Not built:** the alternative itself, in Rust. **Not checked:** Windows, macOS, a share, a disk that seeks.
