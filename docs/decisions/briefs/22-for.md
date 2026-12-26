# Brief FOR motion 22: opening finds out what is needed to read; a listing finds out what is true of all

**Summary.** `open` should read a zip's end records and directory, and own headers only where the directory itself shows entries lying on top of each other or leads to two places; what is true of *all* entries is found by whoever goes through all of them, and is said by them.
The strawman's worst weakness, an inexact bound on shared data, is not needed: I give a rule from the directory alone that refuses **exactly the same entries as today**, with a short proof and a prototype that compared both on 400 000 hostile archives.
On the project's machine the prototype opens the uncached 20 000-entry archive in 7–9 ms instead of 1.3–1.5 s, changes no record, seal or readable entry, and leaves one real cost: a certain kind of lying archive is refused during its listing and not before it.

## What I changed in the strawman, and why

| Strawman | Here | Why |
|---|---|---|
| Item 4: both bounds from the directory, "not exact" | the shared-data bound is exact (next section). The header bound is counted where headers are read | `0024` amendment 32 wants one answer for every session; `0022` item 1 wants a bounded cost |
| "`open` reads no own header" | none, *unless* the directory shows overlap or a dispute; then all, by today's code | only suspicious archives pay, the principle `0031` accepted |
| One `ArchiveAnomaly` in two places | two enums | a value that cannot be known at opening should not be expressible there |
| The notice comes after the last row | with the first row it is about | each record already carries `own_header_disagrees` |
| Findings only in `JobCommitReport` | also in `Planned`, where a job goes through everything before it writes | "Extract Here" keeps the diagnostic of `0024` amendment 34 |

Unchanged: `EntryCheck`, `data_offset` included; the digest and the seal; the fingerprint; the line between opened and `Disputed`; the limit of four readings.

## The rule that makes it exact

Call an entry's *stretch* the bytes from its header's place (directory field plus shift) to 30 + packed size later, cut at the end of the file. 30 bytes is the fixed part of every own header. All of this is in the directory.

> **If no two stretches overlap, today's bound refuses no entry.**
> An entry's data begins at least 30 bytes after its header, so what can be read of it is no longer than its stretch. Stretches that do not overlap come to at most the file's length *L*. Data unpacks to at most 1032 times itself, so all entries together come to at most 1032 × *L*, wherever their headers claim the data is. Today's rule (`sharing.rs`) marks an entry only when the sharing ones exceed 1032 × *L*.

If stretches do overlap, `open` reads every own header and runs today's `find_shared`, unchanged. Both branches depend on the archive's bytes alone, so every session, thread and later job refuses the same entries. No session has to trust what an earlier one found.

An honest archive cannot be flagged by mistake: its real extents contain these stretches. One that deliberately keeps one copy of equal files does overlap, and pays what it pays today.

CPython decides overlap from the directory in a similar way: it sorts entries by header place, takes the next one as each entry's limit, and raises "Overlapped entries … (possible zip bomb)" when that entry is opened ([`zipfile/__init__.py`, 3.13](https://github.com/python/cpython/blob/3.13/Lib/zipfile/__init__.py), `_end_offset`). Go also finds an entry's data only when it is asked for (`findBodyOffset`, "does the minimum work", in [`archive/zip/reader.go`, 1.27.5](https://github.com/golang/go/blob/go1.27.5/src/archive/zip/reader.go)). These show that it works; the reason to do it is the proof.

**The header bound** (`0022` item 1) protects whoever reads all headers. So it is counted there: `list` adds up headers and link targets and stops when they exceed *L*. Work stays bounded by the same number. A job for named entries reads one header for each and needs no sum.

## Types

```rust
// diogenes-archive-model, session.rs
/// Known when `open` returns, for every format, without going through the entries.
pub struct ArchiveSessionFacts {
    pub format, pub independence, pub modifiability, pub encryption, pub reports, pub compares_descriptions, // as today
    pub anomalies: Vec<ArchiveOpeningAnomaly>,
}
pub enum ArchiveOpeningAnomaly { Disputed(ArchiveDispute), EndRecordWrong { .. }, OpenedLeniently { .. }, TrailingData { .. } }

/// What only somebody who has gone through every entry can say. There is no partial value:
/// whoever has none knows nothing, and must say so.
pub struct ArchiveListingFindings {
    pub methods: Vec<ArchiveMethodUse>,
    pub apple_double: ArchiveAppleDoublePresence,
    pub anomalies: Vec<ArchiveContentsAnomaly>,
}
pub enum ArchiveContentsAnomaly { DuplicateNames { .. }, PrependedData { .. }, OwnHeadersDisagree { .. }, EntriesShareData { .. } }

// diogenes-archive
pub struct ArchiveListing { pub seal: ArchiveListingSeal, pub findings: ArchiveListingFindings }
fn list(&mut self, sink, cx) -> Result<ArchiveListing, ArchiveError>;          // ArchiveSession

// diogenes-job-proto
JobCommitReport { /* … */ pub listing: Option<ArchiveListing> }                // a `List` job
JobEvent::Planned { /* … */ pub findings: Option<ArchiveListingFindings> }     // a job that went through all before writing
JobDiagnostic::OwnHeadersDisagree { name: u64, size: u64, method: u64, checksum: u64 }  // of the entries THIS job took

// diogenes-backend-rust-zip: still ONE function for trying a reading and opening it (0031)
enum ZipHeadersToRead { WhereEntriesOverlap, Every }                            // `Every` for each reading of a disputed archive
fn read_index(.., headers: ZipHeadersToRead) -> Result<ZipIndex, ZipProblem>;
```

An encrypted *entry* is a flag in a zip's directory, so `encryption` stays with opening. Where a format cannot know it yet, it already has `NotReportedByBackend`.

## Worked example 1: one file out of a large archive (M5.C's double click)

20 000 entries of 64 KiB, listed earlier, no longer cached. The job has `Pinned { seal }` and one `EntryRef`.

1. Size and time are compared with the fingerprint, then the directory's place.
2. `open` reads the end and 1.8 MB of directory. The stretches are in order: no header is read, nothing is sorted.
3. `record(&ref)` reads one record and **one** own header, and compares the whole `EntryCheck`, `data_offset` too.
4. The data is read.

| Platform | Difference |
|---|---|
| all four | the same backend by the shipped rules, so the same saving: 1.3–1.5 s becomes 7–9 ms before the data (Linux, measured below) |
| GNOME, KDE | an archive on a mounted share: each scattered header is a request of its own, now one |
| macOS | the same for a network volume. The rule `CarriesAppleDouble` is about extracting *everything*, and is not asked here |
| Windows | the same for a UNC path. `rust-zip` is alone in the chain for zip there, so there is no other backend to be faster |

This is for *each* double click: every job opens the archive anew.

## Worked example 2: `cdlh.zip`, whose own header has another name

`List`: the end records are sound, so nothing is said at opening. The entry's row arrives with `own_header_disagrees.name = true`. The worker that takes in batches already looks at each record; its result says that one of them had the flag, and `contents_doubt` becomes `DescribedInMoreThanOneWay` in that same update. The count follows with the seal.

| Platform | The notice (`0024` item 3) over rows that are being read |
|---|---|
| GNOME | `AdwBanner`: hidden by default and shown by its `revealed` property ([libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.Banner.html)). The HIG wants banners for persistent states ([HIG](https://developer.gnome.org/hig/patterns/feedback/banners.html)), and this is one: once shown it stays |
| KDE | `KMessageWidget::animatedShow()` ([API](https://api.kde.org/kmessagewidget.html)) |
| Windows | `InfoBar`, `IsOpen = true`: for "a changed application state"; it takes up layout space and covers nothing. Microsoft warns of bars that come and go rapidly ([InfoBar](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/infobar)); this one comes once |
| macOS | the notice over the list, when M1.D's successor adds the node |

**"Extract Here" on the same file, never listed.** `gather` already runs `list` over everything, and `Planned` is sent after it and before the first file is made (`extract/mod.rs`). So `Planned.findings` says it before anything is written, as today. Reading all headers first remains a first round of seeks there. I claim no gain for "extract everything", and no loss.

## The seven questions

1. **Which facts where:** the types above.
2. **`data_offset` stays.** The listing reads each header as it comes to it; a later job reads its entries' headers anyway, to find the data. No identity, digest or wire sample of a check changes.
3. **Trust:** a later job trusts the listing for nothing that protects. It recomputes the bound and checks the entry. A job without a listing goes through all entries itself.
4. **The bound:** in `read_index`, by the rule above.
5. **While a finding is not known:** a property reads "Still reading…"; after a cancelled or failed listing, "Not known: the archive was not read to its end". A script gets no value and that reason, never zero. The notice may appear over rows.
6. **`CarriesAppleDouble` before the end: does not hold**, and nothing changes. `choose_backend` reads `known`, which exists only with a seal (`archive_state`), and the predicate's documentation already says "If nothing is known, no condition holds".
7. **Now:** all of this for zip, before M3.C shows anomalies. **M6.A:** `open` recognises the format and reads the first header; `list` decodes once and ends with the findings. Today's contract makes a `.tar.gz` decode everything before its first row and again to list it: 61 ms and 61 ms for 200 MB, "the cheap case" (`0016`).

## Objections

**"The notice comes after somebody has acted."** On what? Until the listing has ended no job can address its rows (`0014` item 5), and the actions on a selection are disabled (`0025` amendment 10). What can be started is "extract everything", which finds the same out for itself before it writes. And the notice no longer waits for the end. `Disputed`, `EndRecordWrong` and `OpenedLeniently` are still known before the first row.

**"What was offered does not open" returns.** It does not: disputed archives use `Every`, in the same function, and the chosen index is kept. They pay what `0031` accepted.

**"Whoever makes the file chooses the cheap branch."** They may. The proof does not assume honest own headers, only that a header has 30 bytes and deflate its limit.

**"Minutes on a disk that seeks is a guess."** It is, and probably too high for headers that lie in order: reading all 1.3 GB straight through at 150 MB/s would take about 9 s. My case does not rest on it. It rests on the measured second for each job, on the count of reads, and on tar. What would falsify it: an uncached run in which opening by the directory is not clearly faster.

## What it costs

1. **A lying archive can be refused late.** Its stretches do not overlap, but its own headers claim lengths that together exceed the file. Today `open` says `Malformed`. Here `list` fails with `Damaged`, perhaps after rows were shown, and the chain does not go on to `libarchive`. A single damaged length field in a small archive does this too: the corpus test that damages files found one. It has no seal, so its rows can never be used. None of 630 real files did it.
2. **A pinned job no longer repeats the archive's findings** in its `Planned`. It says what holds for the entries it took, which is what its reader asked about.
3. **A cancelled listing leaves findings unknown**, and M3.C needs words for that.
4. **Listing is not faster in total.** Its first row is.
5. **A wire change and two enums**, now, while no release and no second backend depend on them.
6. **Overlapping archives read their directory once or twice more.**

They are worth paying because the present contract makes the most frequent small gesture cost in proportion to everything it does not touch, and makes a tar's first row wait for its last byte. It also claims to know at opening what for a stream nobody can know.

## What I ran

2026-12-26, Linux, ext4 on a virtual disk and tmpfs, load 3 to 5, in a copy of the repository under `/tmp/claude-0/s/696068242576/scratchpad/litigation/22-for/` (will not persist). The prototype changes `session.rs` only: the rule, headers read by `list` and `record`, the header budget in `list`. It does **not** gather the findings in `list`, nor use `Every` for disputes.

| `tests/scale.rs`, same build, both ways | headers at `open` | prototype |
|---|---|---|
| 20 000 × 64 KiB, dropped from the page cache: `open` | 1.3, 1.5 s | 6.9, 9.4 ms |
| the same, cached | 37 ms | 2.9 ms |
| 10⁶ × 16 bytes, tmpfs: `open` | 215–230 ms | 155–167 ms |
| the same: `list` | 470–532 ms | 533–538 ms |
| reads to open 1000 × 64 KiB | 1036 | 26 |

- **Real files:** 630 archives by extension on this machine (the project's corpus and other agents' fixtures among them), 610 list, 155 601 entries. Records and seals are **identical** both ways, and the same 20 fail.
- **Hostile files:** 400 000 random small archives with overlapping, nested and lying headers. 378 279 list, with identical records and seals, and the outcome of opening every entry is identical, error texts included. 21 721 fail both ways, 1840 of them at `list` where today it is `open` (cost 1). With today's code run beside the rule, no entry was ever marked where stretches do not overlap.
- **Existing tests:** `hostile`, `stopping`, `scale` and the unit tests pass. In `corpus`, 30 pass and 6 fail: five look for `OwnHeadersDisagree` in the facts at opening, which is what moves, and one meets cost 1.

**Not checked:** a rotating disk, a real share, any window, Windows and macOS, a tar.
