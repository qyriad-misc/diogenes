# Brief 18, AGAINST: the dispute stops the chain, not a pin; and nobody is offered a way past that leads nowhere

**Position.** The proposition is right that consent must not travel down the chain. But it stores that consent as a backend id in the options, set by the store from an earlier error; a script that asks for `Preferred` at once has no earlier error, so the hole stays open there, and a person is still offered a button that can only fail. My alternative adds no field: a backend that has found a dispute ends in `Disputed` or in a session and never in a refusal, and it lists as openable only the readings that *do* open, so the chain's existing stop (`0024` item 2.5) does all the work and the second refusal goes away.

## What I concede

- The person agreed to a reading, not to "whatever opens". `0024` amendment 9 must go.
- `OpenedLeniently` should mean one thing, "with no dispute in play". I get there too.
- A script may name another backend outright, by a `JobOverride` rule (`0007` D4.9).
- The harm is real; I ran it. In `first-breaks.zip` (40 KB, "What I ran") the last directory has four records that share one 40 KB header, and an earlier directory has one honest file.

| Asked | Answer |
|---|---|
| `rust-zip`, `Undisputed` | `Disputed`, readings of 4 entries and of 1 |
| `rust-zip`, `Preferred` | `Refused(Malformed)`: "its entries lie on top of each other…" |
| `rust-zip`, `At` the second | opens: `readme.txt` |
| Python's `zipfile`, `unzip` | `x0.txt` to `x3.txt` |
| libarchive 3.7.2 | **`x0.txt` alone, and no error** |

  So with M6.B a page that says "4 items, another has 1" would lead to a list of one item that is *neither* reading. libarchive keys its tree of entries on the header's offset alone ([`cmp_node`, 3.7.2](https://github.com/libarchive/libarchive/blob/v3.7.2/libarchive/archive_read_support_format_zip.c#L3654)); its own [issue 3837](https://github.com/libarchive/libarchive/issues/3837) says that the others "silently disappear".

## Where the defect is

Two places, and neither is the chain.

1. **The promise.** `ArchiveDispute::readings` is documented as "Those that can be opened". Amendment 9 weakened that to "whose directory is whole". The page makes "you can open it anyway" out of it (`failure.rs`, `of_dispute`).
2. **The type of the answer.** `ZipSession::open` holds `found.dispute` when the bound breaks, and returns a bare `Malformed`. It *knows* the archive is disputed and does not say so. The engine then does what it is told.

The proposition repairs neither. It lets the backend forget the dispute, and has the store remember it on the backend's behalf.

**This is not only M6.B's problem.** The motion says that the question cannot arise with one backend. Half of it arises now, on every platform, and will always on Windows, where `rust-zip` is the whole chain for zip (`0007` D4). The person is told "you can open it anyway", presses the button, and by `of_refusals` reads "This archive is damaged, or was cut short." There is no button now, though a reading that opens was in the list.

## The alternative

### 1. `readings` are those that open

```rust
// diogenes-archive-model, session.rs. The type is unchanged; its promise is kept.
pub struct ArchiveDispute {
    /// What leads where, with offsets, and why a reading that is whole cannot be opened.
    pub what: String,
    /// Those that can be opened, the preferred one first. Each has been tried: its directory
    /// is whole AND it keeps the bound of 0022 item 1. Empty: there is no way past.
    pub readings: Vec<ArchiveReading>,
}

// diogenes-backend-rust-zip, session.rs: the loop of `ZipSession::open`, given a name,
// so that finding out and opening cannot come to differ.
fn read_index(reader: &mut dyn ArchiveSourceReader, archive_len: u64, directory: &ZipDirectoryPlace,
              options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<ZipIndex, ZipProblem>;
```

If there are two or more starts, `find_directory` runs `read_index` on each whole reading. `Stopped` (I/O, cancel) ends the job as ever. Any other problem takes the reading out of `readings` and puts the reason into `what`. `Preferred` is then the first *that opens*, in `0024` item 2.1's order.

### 2. After a dispute, no refusal

One sentence in the contract of `ArchiveBackend::open`:

> A backend that has found a dispute returns a session or `Disputed` (or `Io`, `Cancelled`, `PasswordRequired`). It never returns `Refused`: a refusal invites the next candidate, and what was agreed to was a reading of yours.

The engine already stops at `Disputed`, *also when asked with `Preferred` or `At`*: `a_disputed_archive_stops_the_chain_before_anyone_more_lenient_is_asked` tests all three. **`resolve.rs`, the options, the seal and `BackendChoice` do not change.**

Every backend with `compares_descriptions: true` is held to the contract by a check that can be written today:

```rust
// diogenes-archive, testing/backend.rs
/// Opens `bytes` as `Undisputed`. If that is `Disputed`: every one of `readings` opens by `At`,
/// `Preferred` opens the first, and with none `Preferred` is `Disputed` again. Never `Refused`.
pub fn assert_a_dispute_is_answered_by_whoever_found_it(backend: &dyn ArchiveBackend, bytes: &[u8]);
```

### 3. A worker that dies while answering

The store lists again without the dead candidate and **keeps `reading`** (`relisting.rs`: `JobWorkKind::List { reading: lists.reading }`). After M6.B, a crash of `rust-zip` under "Open Anyway" would therefore end in libarchive's listing, with no `Malformed` and so no notice. `list_again_without` gets one condition: a listing with a reading other than `Undisputed` is not started again; its failure is told. The proposition's pin would cover this case too, and I credit it with that. It needs saying in either design.

### 4. What a person is told, and what `OpenedLeniently` means

- With no reading that opens, the *first* page has no button, as `0024` item 3 already provides. Its words stay true: the archive does describe itself in more than one way. No new sentence and no `Unsafe` variant.
- `OpenedLeniently` cannot meet a dispute, since a dispute never yields `Malformed`. It then has its own notice, which settles `0026` Deferred row 5:

```rust
// diogenes-store, in place of `is_in_doubt -> bool`
pub enum ContentsDoubt { DescribedInMoreThanOneWay, OpenedThoughDamaged }
impl StoreView<'_> { pub fn contents_doubt(&self, document: DocumentId) -> Option<ContentsDoubt>; }
// diogenes-ui-model: ContentsInDoubtPart has a message for each
```

> "This archive is damaged. What is listed may be incomplete, and other apps may show different files."

### 5. Scripts

`reading: preferred` gives a reading or `ArchiveDisputed`, typed, with the readings. Whoever knows better about the *reading* uses `At`. Whoever wants another *program's* view names it with a `JobOverride` rule; `BackendResolution::governed_by` then has origin `JobOverride`, and the facts have `compares_descriptions: false`. That is a different wish, spelled differently.

### 6. Built now

`read_index`; two fixtures (one directory breaks the bound; both do); the check above; the condition in `relisting.rs`; and a chain test with a careless test backend behind the careful one. M6.B then adds a row to the candidate list and cannot get this wrong in the engine, because there is nothing there to set.

## Where the proposition goes wrong

**A. A script on KDE or GNOME that asks for `preferred` the first time.** M4.B gives the open operation `reading: undisputed | preferred`. A D-Bus caller, or `diogenes-job --spec-json`, sends `preferred` with its *first* open. There is no `Disputed` error for the store to answer, so `only` has nothing to be set from. `rust-zip` says `Malformed`, the chain goes on, and libarchive lists `x0.txt`. `0024` ("Why") says what is bad about that: "a script has no banner to read".

Pinning every `Preferred` to the first candidate is no repair. A script that passes `preferred` for a folder of mixed archives would then lose the ordinary fallback for those that are merely `Malformed` or `Unsupported`, where nobody disputes anything. Only the backend knows whether there *is* a dispute, so only it can decide this. In my design the first archive gives `readme.txt`, and the undisputed ones fall back as they always did.

**B. "Open Anyway" on Windows, or anywhere.** The `InfoBar` says that one description has 4 items and another has 1, and that you can open it anyway. The click gives "This archive cannot be opened safely", with "no further way past for a person". But the one-item reading is sound, and `At` opens it. For a person that is a ceiling over something the app can do, against "a good default is a default, not a ceiling". It also trains people that the button lies. Mine opens `readme.txt` under the standing notice. If neither reading opens, there was never a button.

The new sentence also claims too much. The *same* defect in an archive with one directory is `Malformed`, and by `0007` D4.2 goes on to libarchive. One flaw would be "cannot be opened safely" or "opened with a remark", depending on a second directory that has nothing to do with it.

**C. The pin gets into the seal, and into the hand-off (GNOME, KDE, macOS).** `ArchiveOpenOptions` is part of `ArchiveListingSeal`, which already has `backend: BackendId`. With `only` there are two fields for one fact, and they can disagree. The same bytes, reading and backend would give *different seals* when opened from the page (pinned) and by a script (not). Worse, a pinned job opens with its seal's options (`0024` item 2.4), and `0007` D4.4 lets such a job hand single entries to the next candidate if the sealing backend answers `Unsupported(method)`. Take a disputed archive with a bzip2 entry, which `rust-zip` lists and cannot decode: the hand-off's candidate is libarchive and the options say `only: rust-zip`. The one sanctioned mix, verified by `EntryCheck`, is then forbidden by a field meant for something else, or needs an exception. `0024` rejected a lenient second `rust-zip` because "a policy would be spelled as a backend"; a backend id in the options is the same mistake.

## Objections

- **"It opens a reading that most programs do not show."** Yes, in `first-breaks.zip`. That is settled practice: in `two-directories.zip` Go shows `first.txt`, that reading is not whole, and `Preferred` opens the other. The notice says that other apps may differ. Neither design shows a person the four-entry directory, so nothing is hidden that the proposition would show. If the judge prefers that a broken first reading leave no button, that is one condition where `way_past` is set, and the rest stands.
- **"The refusal gets slower."** It does: each whole reading (four at most) costs about one ordinary open. That was 226–293 ms for a million entries on tmpfs; on a disk that seeks it is reckoned in minutes for 20 000 large ones (`zip-reading.md`), and the click then reads one again. But an undisputed archive pays the same to open, the job can be cancelled between records, and a reading that breaks the bound is given up as soon as it does. Only disputed archives pay: 2 of 496 on this machine, both Go's test files.
- **"A pin in the engine protects against a careless author; a contract does not."** The pin is set from the backend's own `Disputed`, so it trusts the backend just as much. The check in item 2 tests the contract itself.
- **"Between the page and the click the file may change."** Then the new bytes are judged afresh, by the whole chain if they are undisputed. A pin taken from the old file would hold a different file to one backend. The page itself advises getting the archive again.

## Conflicts with rulings

- `0024` amendment 9 is replaced; it was referred for that. Item 2.1's "first *complete* one" becomes "first that opens". The table of item 1, item 2.5 and the seal stand.
- `0024` item 2.5 lets a careless backend that comes *first*, by a recorded rule or exclusion, ignore `Preferred`. I leave that as ruled; item 3 above only keeps a crash in the middle of an answer from bringing it about.

## What I ran

2026-12-26, Linux, under `/tmp/claude-0/s/696068242576/scratchpad/litigation/18-against/` (will not persist).

- `mk.py` makes the two fixtures: an honest zip whose end record's comment spans the rest of the file, then a second directory with four records on one header that has a 40 000-byte extra field; and one in which both directories do that.
- The table above, with the repository's `rust-zip` unchanged, through a test in a scratch copy; Python's `zipfile`, `unzip` 6.00, and the system's libarchive 3.7.2 through its C interface with default options (`mac-ext` is off by default on Linux).
- **A prototype of items 1 and 2** in that copy, `end.rs` and `session.rs` only. The first fixture: `Disputed` with *one* reading, and `Preferred` opens `readme.txt`. The second: `Disputed` with none, for `Undisputed` and `Preferred` alike. All existing tests of `diogenes-backend-rust-zip` passed unchanged (35 corpus, 16 hostile, 8 stopping, the others; three `scale` tests are `#[ignore]`).
- **Not run:** the proposition, which has no code; the chain with a real second backend, which does not exist; items 3 and 4; any window. What pages say is read from `failure.rs`.
