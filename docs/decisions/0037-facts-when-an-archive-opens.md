# Decision 0037: A zip is listed from its directory and its own headers are compared afterwards; a session says whether it knows what is true of all entries

## Status

Decided 2026-12-26; litigated (motion `motions/22-facts-when-an-archive-opens.md`, briefs `briefs/22-for.md`, `briefs/22-against.md`). A synthesis: the *against* brief's
listing, the *for* brief's rule for shared data and its grouping of the findings, and the judge's additions (items 2.3, 3.3, 4.3, 5.4 and 6). It settles `0016` Deferred 1 and the row of `0032` "Referred"
about it. It amends `0007` D5 (`EntryCheck`), `0014` item 5, `0022` item 1, `0024` items 2 and 4 with amendments 27 and 34, and the table in `0034` item 3.

| The motion's question | Outcome | From |
|---|---|---|
| 1. Which facts where | one group, `ArchiveContentsFindings`, which a session either knows when it opens or says at the listing's end | both |
| 2. `data_offset` | leaves the check. `entry_offset`, the place the directory gives, replaces it | against |
| 3. Trust | nothing that protects rests on an earlier job. Each job works out the bound itself, and compares the own header of each entry it reads | both |
| 4. The bound on shared data | in `read_index`, by a rule from the directory that refuses exactly the entries refused today | for |
| 5. While something is not known | the list is complete and usable after the directory. The notice may come over rows, once | against |
| 6. `CarriesAppleDouble` | holds only for findings that are known and say so | against |
| 7. Now, and M6.A | all of it for zip now; a tar says its findings at the end | both |

## Decision

### 1. The types

```rust
// ---- diogenes-archive-model, session.rs ------------------------------------
pub struct ArchiveSessionFacts {
    pub format: ArchiveFormat,
    pub independence: EntryIndependence,
    pub modifiability: ArchiveModifiability,
    pub encryption: ArchiveReported<ArchiveEncryptionExtent>,
    pub reports: EntryMetadataSurface,
    pub compares_descriptions: bool,
    /// Found without going through the entries.
    pub anomalies: Vec<ArchiveAnomaly>,
    /// What is true of all entries, if this session knows it already.
    pub contents: ArchiveContentsFacts,
}
pub enum ArchiveContentsFacts {
    /// The index says it. So for every zip.
    Known(ArchiveContentsFindings),
    /// Only going through every entry tells, and `list` says it at its end. Not "none".
    AfterAllEntries,
}
pub struct ArchiveContentsFindings {
    pub methods: Vec<ArchiveMethodUse>,
    pub apple_double: ArchiveAppleDoublePresence,
    /// `DuplicateNames`, `EntriesShareData`, and what else a stream shows only at its end.
    pub anomalies: Vec<ArchiveAnomaly>,
}
// `ArchiveAnomaly` loses `OwnHeadersDisagree`. The other variants stay as they are.

/// How far entries' own headers were compared with the index, and what came of it.
pub enum ArchiveOwnHeaders {
    /// The format has no second description, or this backend compares none.
    NotCompared,
    Compared { entries: u64, disagree: EntryDisagreementCounts, end: OwnHeaderComparisonEnd },
}
#[derive(Default)]
pub struct EntryDisagreementCounts { pub name: u64, pub size: u64, pub method: u64, pub checksum: u64, pub absent: u64 }
pub enum OwnHeaderComparisonEnd {
    Underway,
    /// All that were to be compared: every entry of a listing, or those a job read.
    Finished,
    /// Together they claim to be longer than the file. They cannot all be true.
    LongerThanTheFile,
    /// Cancelled, unreadable, or the worker died. In words, for the log and for scripts.
    Stopped { because: String },
}

// ---- diogenes-archive-model, identity.rs -----------------------------------
pub struct EntryCheck {
    pub stored_name_hash: u64,
    pub size: ArchiveReported<u64>,
    pub checksum: ArchiveReported<EntryChecksum>,
    /// Where the archive's index says that this entry begins, any shift applied: for a zip its own header,
    /// whether or not one is there; for a tar the header in front of it.
    pub entry_offset: ArchiveReported<u64>,             // was `data_offset`
}
// `EntryRecord` loses `own_header_disagrees`. `EntryOwnHeaderDisagreement` gains `absent: bool`:
// there is no header where the index says. If it is set, the other four are not.

// ---- diogenes-archive, backend.rs ------------------------------------------
pub struct ArchiveListing { pub seal: ArchiveListingSeal, pub findings: ArchiveContentsFindings }

trait ArchiveSession {
    /// If the facts say `Known`, the findings are the same ones.
    fn list(&mut self, sink: .., cx: ..) -> Result<ArchiveListing, ArchiveError>;

    /// Compares what listing did not need, one call of `sink` for each entry, in the listing's order.
    /// Default: `NotCompared`, and no call.
    fn compare_own_headers(&mut self, sink: &mut dyn FnMut(u64, EntryOwnHeaderDisagreement) -> ControlFlow<()>, cx: &JobStageContext)
        -> Result<OwnHeaderComparison, ArchiveError>;
}
pub enum OwnHeaderComparison { NotCompared, Finished, LongerThanTheFile }

trait ArchiveIndexedReader / ArchiveSequentialReader {
    /// How many entries this handle has given the data of, and how their own headers compared. A clone starts at 0;
    /// the engine adds them up. Default: 0 and none.
    fn own_headers_met(&self) -> (u64, EntryDisagreementCounts);
}

// ---- diogenes-job-proto ----------------------------------------------------
enum JobEvent { /* … */
    /// From a `List` job, once, after the last `Entries`: everything there is, was sent.
    Listed(ArchiveListing),
    /// After `Listed`. `compared` is the total so far. At least every 500 ms while there is progress; at most 4096 remarks in one.
    OwnHeaders { compared: u64, differ: Vec<EntryOwnHeaderRemark> },
}
pub struct EntryOwnHeaderRemark { pub ordinal: u64, pub disagrees: EntryOwnHeaderDisagreement }
struct JobCommitReport { /* … */ pub own_headers: ArchiveOwnHeaders }   // `listing` goes: `Listed` carries the seal
```

### 2. `rust-zip`: what `read_index` reads

It is one function, for opening and for trying a reading, with no option between the two (`0031` item 1).

1. **The directory**, whole. For each entry it notes its *stretch*: from the header's place to 30 + packed size bytes later, cut at the end of the file.
2. **If no two stretches overlap**, no entry is beyond the bound of `0024` amendment 32, and no header is read but those of item 2.4. **If any two overlap**, every own header is
   read and today's code runs unchanged: `ZipUnsharedBytes`, `find_shared`, the refusal as `Malformed`, the count for `EntriesShareData`. Stretches in ascending order need no list and no sorting.
3. **`PrependedData`** is the place of the entry that lies first, if one read finds a header there; otherwise the shift, as today.
4. **Links.** A record says where a link points, so a symlink's own header and target are read, and both are counted by `ZipUnsharedBytes` as today.
5. `list` goes through the directory again, as now. It reads nothing else but the links.
6. **Times and owners that the directory lacks** are `NotReportedByBackend`: the own header may have them, and nobody has looked (`0007` D6).

### 3. The listing job

1. `Planned`, `Entries`…, then `Listed`, after the engine has compared the seal with what it sent (`0022` item 3).
2. Then, if `compares_descriptions`, the same job on the same session calls `compare_own_headers` and sends `OwnHeaders`. `Finished` comes when that ends, with the whole result in `own_headers`.
3. **After `Listed` nothing can make the listing fail.** The engine turns any error of the comparison except `Cancelled` into `Stopped`, and the job is `Completed`.
4. **Headers are read in the directory's order, by today's `ZipLocalHeaders`.** Their bytes are added up. When they exceed the file's length the comparison ends as `LongerThanTheFile`, and no more are read.
5. There is no head start: rows never wait for something that no row shows. In a small archive the comparison is over within milliseconds of `Listed`.

### 4. The store, and what is seen

1. `Listed` sets the seal and the findings. `StoreView::listing` is `Complete` **as soon as there is a seal**, however the job ends later, and `archive_state` is `Some`. Selecting,
   extracting a selection and rules by facts work from then on.
2. `contents_doubt` is also `DescribedInMoreThanOneWay` if `disagree.name > 0` or the end is `LongerThanTheFile`, from the first `OwnHeaders` that says so. Or if a later job pinned to the same seal reports `name > 0`.
   The notice of `0024` item 3 appears then, over rows, with the widgets that item names. It never goes away again for that listing.
3. **If the worker dies or the job is cancelled after `Listed`**, the listing stands, the end is `Stopped`, the archive is not listed again (`0007` D4.6 is about listings), the candidate is not `deadly`, and
   no failed job is shown. It is a diagnostic.
4. Closing the document cancels the comparison. So does listing it again. Quitting does not ask about it. After `Listed` no surface shows the job as a task, and nothing says "loading".
5. **Properties** (M3.C), for the line about own headers: "Compared 7,000 of 20,000 entries so far"; at the end the result; after `Stopped`, "Not known for all entries". Where the findings are
   `AfterAllEntries` and the listing has not ended: "Still reading…"; if it was stopped or failed, "Not known: the archive was not read to its end".
6. **Scripts** get `own_headers` as it is, with its end, and never a zero that stands for "not looked".
7. Which rows are in doubt (M3.A's `CollectionSnapshot::is_in_doubt`) comes from the remarks, by ordinal, and no longer from the record.

### 5. Jobs that read entries

1. **Pinned to a seal:** opens by item 2, compares fingerprint and `EntryCheck` as today, and trusts nothing else. `record` reads the directory's record only (and a link's target).
2. `open_entry` and `next_entry` read the entry's own header straight before its data, for its place, and compare it. `0024` item 4 stands: the directory's word is used, the checksum
   must hold, and only then does the entry fail, with both claims. No header where one should be is `Damaged`, for that entry, as today.
3. **"Extract Here" on a file nobody listed** opens in the same way and gathers from the directory. There is no first round over all headers any more.
4. `JobCommitReport::own_headers` counts what the job met. This replaces the anomaly in `Planned` (`0024` amendments 27 and 34). It goes to the log, and is no remark for a person, as before.
5. Files are extracted in the order of `entry_offset`.
6. These jobs have no sum over headers. A header is at most 128 KiB, and at most one is read for each entry that was asked for. With no overlap that is at most some 1700 times the file, which is of the
   order of the 1032 that its contents may unpack to.

### 6. The host's places (`0034` item 3)

A listing that has sent `Listed` counts as unfinished, and **not as at work**. Otherwise four archives being compared on a slow share would keep a fifth from opening. `JobActivity` gains `ComparingHeaders`, set when the host passes `Listed` on.

### 7. `CarriesAppleDouble`

It holds only for `Known(findings)` with `apple_double != None`. `choose_backend` is still given facts only when there is a seal. For a zip that is now right after the directory. After `Listed` the store's facts always say `Known`.

### 8. What is built now, and by whom

- **A new package before M3.A, M3.C, M3.L and M5.C, size M:** items 1 to 5 and 7 for zip, in `diogenes-archive-model`, `diogenes-archive` (with its testing backend), `rust-zip`, `diogenes-job-proto`, `diogenes-job-engine` and `diogenes-store`.
- **M3.L** takes item 6. **M3.C** takes item 4.5, **M3.A** item 4.7.
- **M6.A, tar:** `open` recognises the format and reads the first header. The facts say `AfterAllEntries`; rows stream; `list` ends with the findings; `NotCompared`. An extraction in one pass does not go through the archive before it.

Tests that must exist:

1. 1000 entries of 64 KiB: `open` and `list` together make fewer than 60 reads, and one `open_entry` one more for the header.
2. Beside `find_shared`: random small archives with overlapping, nested and lying headers. Where no stretches overlap, it marks no entry.
3. `cdlh.zip`: `Listed` first, then a remark with `name`, then the doubt. One header with an impossible length, no overlap: it is listed, the end is `LongerThanTheFile`, and there is a doubt.
4. A worker killed between `Listed` and `Finished`: the document is `Complete`, a selection extracts, and there is no second listing.
5. The fixtures of `0031` that pile entries on one header, and `a_header_is_not_looked_through_once_…`, are refused as before: their stretches overlap.
6. A session that says `AfterAllEntries`, in the testing backend, through the engine to the store.

## Why

**The first gesture is the one people make.** Under the proposition opening an archive stays as slow as it is, and only the second gesture gets quick. A listing that is under way cannot be acted on (`0007` amendment 52), so its early rows help reading and
nothing else. On the project's machine, out of the page cache, 20 000 large entries are sealed after 21 ms in place of 1.0 s. With one millisecond for each read, as a share might take, 0.08 s in place of 25 s. The time is spent on one fact, which `0024` found in none of 152 307 entries.
An app that belongs on its platform must not be the one in which a zip on a share takes half a minute to open: Ark lists from the directory.

**Identity never needed the header.** In an unchanged file the place of the data is a function of the place of the header. So `entry_offset` tells apart whatever `data_offset` did, and it costs nothing to know.

**The notice comes a little later, and nobody is less safe.** What is extracted is compared then and there. `Disputed`, `EndRecordWrong` and `OpenedLeniently`, where whole sets of files differ, are still known before the first row.

**The rule for shared data is a proof, not an estimate.** Data begins at least 30 bytes after its header, so what can be read of an entry is shorter than its stretch. Stretches that do not overlap add up to at most the file's length. So the entries
together unpack to at most 1032 times that, which is where today's rule begins to refuse. The *against* brief's own estimate would have refused other entries than today and allowed twice the bound.

**One group of findings, not a wrapper for each fact.** For every format in the plan, methods, companions and duplicates become known together: from an index, or at the end. Three separate wrappers can say things that never happen. Two structs
in two places withhold from a zip what it has already read.

**Lying lengths no longer refuse an archive that shares nothing.** `0022` item 1 bounds cost. The comparison stops at the same number, so the cost stays bounded, and what was found is said as what it is: two descriptions that disagree. The
*for* brief would have shown the rows and then failed the listing.

## What was checked

2026-12-26, Linux 6.18, ext4 on a virtual disk, release build, in a copy of the crates that has been deleted.

- **A prototype of item 2 in `rust-zip`**, with the header read when an entry is opened. 20 000 stored entries of 64 KiB, dropped from the page cache by `dd oflag=nocache`, two runs each:

| | today | item 2 |
|---|---|---|
| `open` | 0.98, 1.0 s | 7, 9 ms |
| `open` and `list`, to the seal | 0.99, 1.0 s | 21, 22 ms |
| reads until then | 20 072 | 62 |
| the contents of one entry after that | 0.3–0.4 ms | 0.4–0.6 ms |
| the comparison afterwards (opens anew) | – | 0.9, 1.0 s |
| **to the seal, with 1 ms added to each read** | 24, 25 s | 0.08 s |
| the contents of one entry, likewise | 14 ms | 19 ms |

  The last two rows imitate a share by sleeping. They are not a measurement of one.
- **The rule against `find_shared`**: 400 000 random archives of up to 8 entries with nested, overlapping and lying headers. In 196 349 no stretches overlapped, and today's code marked no entry in any of them. In 20 257 of those the real extents
  did overlap somewhere: `EntriesShareData` is no longer reported for them, harmlessly. Of the 203 651 that did overlap, 13 705 had a refused entry.
- **libzip has written the same rule independently**: `_zip_check_overlap_lower_bound` counts each entry "as only the fixed local header size plus its compressed size", from the directory alone
  (<https://github.com/nih-at/libzip/blob/main/lib/zip_open.c>). By its `NEWS.md` it is in 1.13, not yet released. It *refuses* such archives; we do not.
- **Ark** opens a zip for listing with `ZIP_RDONLY`, and only for testing with `ZIP_CHECKCONS` (<https://github.com/KDE/ark/blob/master/plugins/libzipplugin/libzipplugin.cpp>). libzip reads own headers at opening "only … when checking consistency" (the file above).
- **Go and Python** as the briefs say: `findBodyOffset` runs when data is asked for, and `_end_offset` is taken from the directory's offsets.
- **Code read:** `read_index`, `find_shared`, `read_local_header`, `gather`, the store's `job_event`, `job_ended`, `listing`, `archive_state` and `list_again_without`. `listing` is `Complete` only by the job's end today, hence items 4.1 and 4.3.

**Not checked:** a disk that seeks, a real share, Windows, macOS, any window, a tar, and items 3 to 6 in code.

**Statements corrected.**
- *For*: "Until the listing has ended no job can address its rows" is offered as a reason why a late notice is harmless. It is just as much the cost of its own design.
- *For*: that a job for named entries needs no sum is right, but its listing fails late on headers that lie. The brief says so; it is not needed.
- *Against*: the "200 s" for a disk that seeks is reckoned at a full seek for each header. Headers in file order pass under the head as fast as the file is read, about 9 s for 1.3 GB, as the *for* brief says. The share is the stronger case.
- *Against*: the fixtures of `0031` would have to be rebuilt. Not with the *for* brief's rule.
- *Against*: bounds from its claims are "better than 'not exact'". They hold the entries to twice the bound.

## What the losing side got right

*The proposition and the for brief.*
- **A listing with one end is simpler.** Here a document can be complete while its job still runs, and every reader of a job's end has to know that. If that breeds faults, make the comparison a job of its own that is pinned to the seal. The types stay.
- **The notice can come after somebody has acted on a selection.** Under the proposition it comes just when that becomes possible. If a real case of harm is found, disable nothing, but compare the *names* of the chosen entries before the job starts to write.
- **"Extract everything" said the disagreement before it wrote anything.** Now it is said afterwards.
- Its rule and its proof are the decision's item 2.2.

*The against brief, where it was not followed.*
- The head start of 100 ms puts the notice above the first row in small archives. If a banner that slides in over new rows looks bad in a window, it can be added in the engine alone.

## Consequences for other areas

| Record or package | What changes |
|---|---|
| `0007` D5 | `data_offset` is `entry_offset`. No listing is kept on disk, so nothing old has to be read |
| `0007` D4.4, M6.D | a hand-off compares `entry_offset`. What each second backend can say of it is to be found out there |
| `0014` item 5 | the seal travels in `Listed`, not in the commit report |
| `0022` item 1 | refuses only where stretches overlap, or links' headers and targets exceed the file. Elsewhere the comparison stops |
| `0024` items 2 and 4, amendments 27 and 34 | the flags are in remarks and the counts in `ArchiveOwnHeaders`. `others_may_show_different_files` is asked of the facts and of the own headers |
| `0031` item 1 | unchanged. Trying four readings of an archive without overlap costs four directories, which settles most of its "Deferred" 2 |
| `0034`, M3.L | item 6 |
| **M3.A, M3.C** | items 4.5 and 4.7 |
| **M4.B** | `own_headers` with its end; findings that are not known yet are said to be so |
| **M5.C** | a double click costs the directory, one header and the data |
| **M6.A** | item 8. The limit on unlisted folders (`0036`) already counts as it goes |
| **M6.B** | `compares_descriptions: false`, `NotCompared`; its findings are `Known` or `AfterAllEntries` by format |

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| Whether the comparison should give way to an extraction from the same archive, on a disk that seeks or a share | M7.E: extract one file and all files, with the comparison running and without | it does not give way; closing the document stops it |
| What opening and comparing cost on a real rotating disk and a real SMB share | M7.E, with the `scale` test | the 1 ms imitation above |
| Whether a banner that appears over rows a moment after opening disturbs | a look on GNOME and KDE at `cdlh.zip`, in the package of item 8 | no head start |
| Whether scripts may ask for a listing without the comparison | M4.B, if somebody lists many archives on a share | cancel the job after `Listed`; the listing stands |

## Revisit if

- Real archives are found whose own headers have other names, often enough that people act on a list before the notice comes.
- A real share or disk shows the directory taking about as long as all headers. Then the two steps buy nothing.
- An honest archive without overlap ends as `LongerThanTheFile`.
- An unchanged file is found in which two entries have one `entry_offset` and had two `data_offset`s.
- A fault is traced to a document that is complete while its job runs, for the second time.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: the roadmap's letters

1. **Item 8's new package** is roadmap package **M3.N**. "M3.L" in this record is "Host places", as in 0034, and has that letter in the roadmap.

### 2026-12-26: as built by M3.N (items 1 to 5 and 7)

All of it is built, with the six tests of item 8. Each of these fills a gap, alone and without advocates; none changes what was ruled.

2. **Item 1, where `ArchiveListing` is.** In `diogenes-archive-model` and not in `diogenes-archive`: `JobEvent::Listed` carries it, and `diogenes-job-proto` is below the traits.
3. **Item 4.4, "no surface shows the job as a task".** `StoreJobState::ending` is `Completed` from `Listed` on. So the realisers, which go by that, needed no change; whoever waits for the listing (a script's `open`) is answered then, and whoever asks for
   the same file later is answered at once. `StoreView::is_at_work(job)` says whether a host still has it, for the executor that passes commands on. **The app hears `StoreNotice::JobEnded` only when the worker has ended**, because that notice carries the `JobEnd`. No app does anything at the end of a listing yet; one
   that will (M5.B) goes by the document and not by that notice, or this needs a notice of its own.
4. **Item 4.2, "never goes away again".** Kept as a fact of its own beside the counts, until the document is listed anew. A later job brings it if it began when the same listing was complete; which it was is known by the listing's job.
5. **Item 1, `OwnHeaders`.** A remark waits 50 ms at most, as a batch of entries does, since a notice may have to come up for it; the count alone is said every 500 ms. There is always a last one with the total.
6. **Item 3.4.** The entry with whose header the sum exceeds the file is still compared and told; none after it is read.
7. **Item 5.4.** The end is always `Finished` for these jobs, "those a job read", however the job ends. An entry that is opened twice, because it is tried again, counts twice; a link is not counted, as nobody asks for its data. If the threads of a listing never come back, the end is `Stopped`.
   The store writes `StoreDiagnostic::OwnHeaders` where any header differs, or where a comparison did not get to its end and nobody had stopped it.
8. **Item 2.3** holds where stretches overlap, too. In the corpus nothing came out otherwise.
9. **Item 2.6** makes "not stored" into "not reported" for the times and the owner of nearly every entry that lacks them. No column tells the two apart.
10. **After `Listed` a worker is not believed about anything but own headers.** Entries, another `Listed` and another plan are dropped with a diagnostic, and a question is answered as dismissed, or the comparison would wait for ever.
11. **What it costs** (`docs/research/zip-reading.md`, "Opened from the directory"): reading an entry takes some 2 µs more, for its header, where making its file takes 34; opening takes 0.1 to 1.2 µs less for each entry of the archive.

**"Deferred", 3, the banner that comes late.** Looked at on GNOME and KDE, with a comparison of 23 s (a share imitated by sleeping) in which the last of 20 000 headers has another name. The list was scrolled, an entry was selected and extracted while the comparison ran, and a killed worker changed nothing that
was shown. When the notice comes, what is selected and how far the list is scrolled stay as they are, and all rows go down by its height, 42 px on GNOME and 40 on KDE, once. A click that is on its way in that moment meets the row above the one that was meant. In `cdlh.zip` the notice is there with the first picture of the window.

### 2026-12-26: by M3.C, item 4.5

12. **The words. This changes two that were ruled, and somebody else should confirm it.** "Entries" are "items": 0026 item 6.1 has it that a person knows of no entry, and "items" is what 0024 and 0033 call files and folders together. "Still reading…" is "Still being read", because a message ends in `.`, `!` or `?` (0015 D2). The label is "Contradictions".
13. **What is said besides.** Differences that were found while the comparison runs or after it stopped are told with it: "3 found. Compared 7,000 of 20,000 items so far". The counts are for each point on which two descriptions differ, so where more than one point is concerned it is "At least 3 found". For `LongerThanTheFile`: "Found. What is said of
    the items cannot all be true".
14. **What waits for the end of the listing** is said once, by a fact "Contents" that is there only until everything is known, and not in the place of each fact that is missing.

### 2026-12-26: by M3.A

15. **Item 4.7 is built** (0024 amendment 43). The remarks go to the derivation worker as they come, and the rows are marked in its cadence. One about an earlier listing marks nothing.
16. **"Deferred", 3, what the store can offer about the notice that moves the rows.** From the moment a backend has opened the archive, the store knows whether a notice can still come: `StoreView::own_headers` is `Compared { end: Underway, .. }` until it no longer can, and `contents_doubt` says when it has. A realiser can therefore keep its place from the
    start, or hold it back while a pointer is over the list, or say it somewhere that moves nothing. The marks on rows never move anything. Which of these, if any, is the realisers', and is not decided here.

### 2026-12-26: by 0047, the second reading of these

17. **Amendment 3:** an app has no moment in which it could look at the document. The first that wants to act on a listing adds `StoreNotice::DocumentListed`, given at `Listed` (0047 item 2).
18. **Amendment 16, and "Deferred", 3, are ruled:** if the pointer is over the list when the notice comes, the list is scrolled by as much as it loses at its top, so that the row under the pointer stays there. No room is kept, and the notice is not held back (0047 item 1). M3.G and M3.H.

### 2026-12-27: by M3.G

19. **Item 4.5, an archive with a single item.** "Compared 0 of 1 items so far" stood in Properties for a moment, on every platform. While the one item is compared it says "Still being compared", as an archive that is read says "Still being read"; once something was found in it, that is all there is to find, and it says that.

### 2026-12-27: by 0050

Built with roadmap M3.V.

20. **Amendment 16, "The marks on rows never move anything":** they move no row and no column. On GNOME a mark that arrives can cut the name *in its own row* shorter, if name and mark do not fit together.

### 2026-12-27: by 0052, as built by M4.K

21. **Items 3.2, 4.6 and 5.4:** `own_headers` is in `ArchiveJobReport`, beside the end and in the same message, and no longer in `JobCommitReport`. A script finds it in the last line, as `Finished.archive.own_headers`.
