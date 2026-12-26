# Decision 0031: "Open Anyway" opens a reading of the backend that found the dispute, or nothing; no refusal follows a dispute

## Status

Decided 2026-12-26; litigated (motion 18; briefs `briefs/18-for.md`, `briefs/18-against.md`). A synthesis: the
proposition's rule, by the *against* brief's means, with four additions of the judge's (items 1.3, 1.4, 2.2 and 3.2).
It replaces `0024` amendment 9, settles amendment 24, `0026` "Referred" 2 and `0026` Deferred row 5, and
narrows `0007` amendment 49.

| Question of the motion | Outcome |
|---|---|
| 1. Does the chain go on after a way past fails? | No. There is no pin: a backend that has found a dispute never answers `Refused` |
| 2. What is a person told, and is there a second way past? | The button is offered only if a reading was found to open. If none does, the first page has no button. No new sentence |
| 3. What does `OpenedLeniently` mean? | A later candidate opened what an earlier one called malformed, with no dispute found. It has a sentence of its own |
| 4. What can a script do? | `preferred`, `At`, or a `JobOverride` rule that names another backend |
| 5. What is built now? | All of it, with a test backend in the second place |

## Decision

### 1. `readings` are those that open

`ArchiveDispute` keeps its shape, and its promise is made true:

```rust
// diogenes-archive-model, session.rs
pub struct ArchiveDispute {
    /// What leads where, with offsets, and why a reading that is whole cannot be opened.
    /// For the log and for scripts, not for a page.
    pub what: String,
    /// Those that can be opened, the preferred one first. Each has been tried: its directory is
    /// whole and it keeps the bound of 0022 item 1. At most 4. Empty: there is no way past.
    pub readings: Vec<ArchiveReading>,
}

// diogenes-backend-rust-zip, session.rs: today's loop in `ZipSession::open`, with `find_shared`,
// given a name, so that trying a reading and opening it are one piece of code.
pub(crate) fn read_index(reader: &mut dyn ArchiveSourceReader, archive_len: u64, directory: &ZipDirectoryPlace,
                         options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<ZipIndex, ZipProblem>;
```

1. With two or more starts, `find_directory` runs `read_index` on each whole reading, whatever `options.reading` is.
   One that fails leaves `readings`, and the reason goes into `what`.
2. **The preferred reading** is the first that *opens*, in the order of `0024` item 2.1, which said "the first complete
   one". `Preferred` with none, or `At` naming one that is not among `readings`, is `Disputed` again, as `0024` item 2.2 has it.
3. **The index of the chosen reading is kept** (`ZipFoundDirectory::index: Option<ZipIndex>`) and `ZipSession::open` uses it, so no
   reading is indexed twice in one open. The other indexes are dropped as soon as they were counted.
4. **What ends the job** while a reading is tried: `Cancelled`, `Io` and `PasswordRequired`, and nothing else. A
   `ZipProblem::Stopped` that holds another `ArchiveError` (`Damaged`, `FacilityFailed`, …) takes the reading out like any
   other problem. Passed on, it would become a `Refused`.
5. An archive that leads to two or more starts stays `Disputed` by default, also if only one reading opens.

### 2. After a dispute, no refusal

1. The contract of `ArchiveBackend::open` gains, under "An archive that says two things":

   > A backend that has found a dispute returns a session, `Disputed`, `Io`, `Cancelled` or `PasswordRequired`. It never
   > returns `Refused`, whatever `options.reading` says: a refusal invites the next candidate, and what was agreed to is a
   > reading of *yours*.

   The engine already stops at `Disputed` for all three choices. `resolve.rs`, `ArchiveOpenOptions`, the seal and `BackendChoice` do
   not change, and `BackendAttemptError` and `JobError` gain no variant.
2. **A worker that dies.** `StoreState::list_again_without` returns `None` if `lists.reading` is not `Undisputed`. The failure is told
   as any `WorkerDied` is. The candidate is then **not** added to the document's `deadly`: nothing is listed, and a later "extract
   everything" (`0007` amendment 52) must ask the careful backend again and stop at its dispute, not go around it.
3. A listing that is `Undisputed` is listed again without the dead candidate, as before.

### 3. What a person is told

1. **A dispute.** The words of `0024` item 3 stand, and so does `way_past` = "`readings` is not empty". The sentence with the numbers
   counts only what can be opened. If nothing can be, the page has no "Open Anyway" and says what it says today without its last sentence:

   > **Could Not Open Archive**
   > This archive describes its contents in more than one way, and other apps may show different files.
   > If it was downloaded or copied, get it again.

   So there is no second refusal after the button, except if the file changed or the worker died in between.
2. **The standing notice** has a sentence for each reason:

```rust
// diogenes-ui-model, scene.rs
/// Why the contents shown may not be what other programs show.
pub enum ContentsDoubt { DescribedInMoreThanOneWay, OpenedThoughDamaged }
pub struct ContentsInDoubtPart { pub id: PartId, pub described_in_more_than_one_way: MessageKey,
                                 pub opened_though_damaged: MessageKey, pub offered_on: PlatformSet }
impl ContentsInDoubtPart { pub const fn message(&self, doubt: ContentsDoubt) -> MessageKey; }

// diogenes-store, in place of `is_in_doubt(document) -> bool`
impl StoreView<'_> { pub fn contents_doubt(&self, document: DocumentId) -> Option<ContentsDoubt>; }
```

| Anomaly | Reason | Sentence |
|---|---|---|
| `Disputed`, `EndRecordWrong`, `OwnHeadersDisagree` with `name > 0` | `DescribedInMoreThanOneWay` | as today |
| `OpenedLeniently`, and none of the above | `OpenedThoughDamaged` | "This archive appears to be damaged. Some files may be missing, and other apps may show different ones." |

   `contents_doubt` is `Some` exactly when `is_in_doubt` was `true`; `ArchiveSessionFacts::others_may_show_different_files` keeps its
   meaning. The widgets are those of `0024` item 3's table, on all four platforms; the plans carry both texts and the realiser sets
   the one that applies. "Appears", because what `rust-zip` calls malformed is one parser's judgement.

### 4. `OpenedLeniently`, and scripts

- `OpenedLeniently` is recorded as now, for `Malformed` only. By item 2.1 it can no longer follow a dispute, so the engine needs no check.
- `reading: preferred` gives a reading, or `ArchiveDisputed` with the readings that open. For an archive that nobody disputes it changes
  nothing: a `Malformed` one still goes down the chain. `At` chooses another reading.
- To see what another *program* makes of the file is a different wish and is said differently: a rule with origin `JobOverride` (`0007` D4.9)
  whose order **begins with** that backend. One that puts it after `rust-zip` still stops at the dispute. The answer says so itself: `governed_by` has
  that origin, and the facts have `compares_descriptions: false`. A person's own rule file does the same.

### 5. Built now, with one backend

1. Items 1 to 3, in `rust-zip`, the contract's text, the store, `diogenes-ui-model`, the definition, both Linux idioms, plans and realisers.
2. Corpus fixtures: *the preferred directory breaks the bound, an earlier one is sound* (expect one reading, which `Preferred` opens) and
   *both break it* (expect `Disputed` with none, for `Undisputed` and `Preferred`). How to make them is under "What was checked".
3. In `diogenes-archive`, `testing/backend.rs`, for every backend with `compares_descriptions: true`, over every disputed fixture:

```rust
/// Opens `bytes` as `Undisputed`. If that is `Disputed`: each of `readings` opens by `At`; `Preferred` opens the
/// first; with none, `Preferred` is `Disputed` again. Never `Refused`.
pub fn assert_a_dispute_is_answered_by_whoever_found_it(backend: &dyn ArchiveBackend, bytes: &[u8]);
```

4. Engine tests with the real `rust-zip` first and a test backend second that opens anything and has `compares_descriptions: false`. For both
   fixtures and all choices the second is never attempted. A plain `Malformed` zip reaches it, also with `Preferred`, and is `OpenedLeniently`. A
   `JobOverride` rule that begins with it reaches it.
5. Store tests: a listing with `Preferred` or `At` whose worker dies is not started again and leaves `deadly` empty.

## Why

**Consent is to a reading.** Both briefs agree, and the experiment leaves no doubt: after a page that says "40 items, another has 1",
libarchive shows one item that is in neither. The careful backend's question cannot be answered by somebody who did not hear it.

**The defect is that the backend forgets.** `rust-zip` holds the dispute when the bound breaks and returns a bare `Malformed`. The engine
then does as told. A pin has the store remember on the backend's behalf what the backend knew all along; and it misses a script that asks
for `preferred` at its first open, as the *for* brief itself shows. That brief therefore adds a fifth error that stops the chain. Once that error exists, the pin's only
remaining work is the dead worker, which one condition in the store does. And the error itself says what `Disputed` already says.

**A button must be true.** The page says "you can open it anyway". Under the proposition, on every platform and with one backend already, that can lead
to a refusal although a sound reading was in the list. Refusing it would be a ceiling over something the app can do. Passing over a reading
that cannot be opened is not new: `0024` item 2.1 already passes over a directory that is not whole, though Go shows it.

**What it costs is paid by disputed archives only.** Each whole reading, at most four, costs about one ordinary open, at the refusal and at each later job on
that archive. On the project's machine 2 archives of about 560 are disputed, both of them Go's test files.

**A cost neither brief names.** Trying every reading at the first open means that a reading which *kills* the worker now does so before the dispute was
reported. The archive is then listed again as an undisputed one, by the next candidate (`0007` D4.6). That was already so for any crash
while a directory is walked; it now covers the headers too. A true button is worth more than protection against a crash
that nobody has seen, in memory-safe code; but see "Deferred" 1.

## What was checked

2026-12-26, Linux; scratch work deleted. The fixtures were the advocates': an honest zip whose end record's comment is the rest of the file, and in that
comment a second directory whose records all point at one header with a long extra field (4 records and 40 000 bytes; 40 and 8 000).

- **The hole, on the repository's code.** Both files: `Undisputed` is `Disputed` with two readings, `Preferred` is `Refused(Malformed)`. Confirmed.
- **libarchive 3.7.2**, through its C interface: `x0.txt` alone in one file, `x` alone in the other, and no error. `x` is in neither reading. Confirmed. `unzip`
  lists all four in the first. The *for* brief's 3.8.10 was not at hand. The cause, entries keyed on the header's offset alone, is
  reported upstream and open: <https://github.com/libarchive/libarchive/issues/3837> (opened 2026-11-10).
- **Items 1.1 to 1.3 and the condition of 2.2, as a prototype** in a copy. Preferred broken: `Disputed` with one reading, and `Preferred` opens it.
  Both broken: `Disputed` with none, for both choices. An ordinary dispute: two readings, unchanged. All tests of
  `diogenes-backend-rust-zip` that are not `#[ignore]`d, and all of `diogenes-store`, pass unchanged.
- **Code read.** `resolve.rs` stops at `Disputed` for all choices, and `tests/list.rs` holds it to that. `relisting.rs` starts again with the same `reading`, so the
  second road of the *for* brief is real. `From<ArchiveError> for BackendAttemptError` makes `Refused` of `Damaged` and `FacilityFailed`: hence item 1.4, which
  the *against* brief's "`Stopped` ends the job as ever" would have missed.

**Not checked:** items 2.2's `deadly`, 3.2 and 5.4 in code; any window; KIO and Apple's libarchive; what trying the readings costs on a slow disk.

**Statements corrected.** The motion: "until then … the question cannot arise". Half of it arises today, with one backend: the button that ends in "This archive is
damaged". The *for* brief does not mention that a sound second reading exists in its own example. The *against* brief's objection that the pin gets into
the seal holds against the strawman and not against the *for* brief, which had moved it to `BackendChoice`; and that "the click then reads one again" is avoidable (item 1.3).

## What the losing side got right

- **The second road**: a dead worker carries the consent to another backend. Both briefs found it; the pin closes it by construction, for every
  way in which a candidate can drop out, and here it is a condition that somebody must not remove.
- **A pin in the engine does not depend on a backend's author.** Here a contract and a test do that work. If a second careful backend gets it wrong, take the *for* brief's
  `BackendChoice::AnswersDispute { found_by, exclusions }`: it is worked out, and it is in the right place.
- **Whoever makes the file chooses which reading is preferred.** They can break the one that other programs show, so that this app offers the other. The notice says that other apps may differ, and nothing more
  exact. If that is felt to be too little, `way_past` can be left out when a whole reading was passed over: one condition.
- **One honest sentence about a broken description** says more than ours, which does not tell a person that one of the descriptions could not be opened. `what` does, in the log.

## Consequences for other areas

| Record or package | What changes |
|---|---|
| `0024` amendment 9 | replaced by items 1 and 2 |
| `0024` item 2.1 | "the first *complete* one" is "the first that opens" |
| `0024` item 3 | `ContentsInDoubtPart` has two messages; `is_in_doubt(document)` is `contents_doubt(document)`. A row's `is_in_doubt(entry)` stays |
| `0007` D4.6 and amendment 49 | only an `Undisputed` listing is started again |
| M4.B | `reading` as planned. Its description says that `preferred` may end in `ArchiveDisputed` |
| M6.B | sets `compares_descriptions: false`; puts `libarchive` where item 5.4's test backend is, and keeps the tests. Nothing in the engine is left for it to decide here |
| M6.C | a strike while a dispute was being answered must not lead a later open to a careless backend in silence ("Deferred" 1) |
| M6.D | a hand-off from a `Preferred` seal is allowed as `0007` D4.4 has it: each entry is proved by its `EntryCheck` |
| successors of M1.C and M1.D | the macOS and Windows notices take both sentences |
| whoever takes up `0016` Deferred 1 | if `open` stops reading every header, the readings of a disputed archive must still be tried before they are offered |

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| 1. What is said when a backend that does not compare opens an archive because the careful one *died* of it, in this listing or, with M6.C's ledger, an earlier one | M6.C, with a worker that is killed on a disputed file and a real second backend. The first candidate for an answer: a third `ContentsDoubt` | the exclusion is in `passed_over` and in the log; no notice. Cannot happen before M6.B |
| 2. What trying four readings costs on a disk that seeks | the `scale` test with a disputed archive of 20 000 large entries, not in the page cache | cancellable; only disputed archives pay |
| 3. Whether any `Malformed` zip of the corpus opens in `libarchive`, so that the second sentence is ever seen | M6.B, as `0024` Deferred 3 has it | the sentence exists |

## Revisit if

- A backend that compares descriptions is found to return `Refused` after a dispute in spite of item 5.3: then the pin.
- A worker is seen to die of a disputed archive, outside a test.
- An honest archive that is no test file has a preferred reading that breaks the bound: then a person should be told which description was passed over.
- Somebody was misled by the reading that "Open Anyway" showed after a broken one was passed over.
- The first page of a disputed archive is reported as slow.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: as built (section 5)

All of section 5 is built. Each of these fills a gap, alone and without advocates; none changes what was ruled.

1. **Item 1.4, trouble before a reading is tried.** The end records are still being gone through when a second place is found, and one more of them may be unreadable. The dispute stands then:
   counting stops there, and `what` says why. Only `Cancelled`, `Io` and `PasswordRequired` end the job there too. With fewer than two places nothing is disputed, and it is a refusal as before.
2. **Item 1.4, a directory that cannot be walked to its end** because of such trouble is one that is not whole, and `what` has the reason.
3. **Item 1.1, two places with one name.** Readings that differ in the shift alone have one `JobArchiveCentralDirectory`. Each is tried, and the name is the first's that opens.
4. **Item 5.3, the check** returns the dispute, so that a caller can count that there were some, and also asks for a place that is not among `readings`, which has to be `Disputed` again (item 1.2).
5. **Item 5.4, where the test backend lives:** `CarelessZipBackend`, in `diogenes-job-engine/tests/support/`. `diogenes-job-host` may not depend on `diogenes-archive` (0013), so the app can be shown no such
   backend. To see item 3.2's second notice in a window, `cargo xtask verify` starts the app with that crate's scripted worker, which lists with the real engine and adds the anomaly.
6. **Item 3.2, macOS and Windows.** Their plans have no node for the notice (0024 amendments 16–23), so nothing of theirs changed. The declared part has both messages for whoever adds one.
7. **"Deferred" 2, measured but for the disk that seeks** (`docs/research/zip-reading.md`, "What a disputed archive costs"). In memory each reading costs about one open: two 2.1 to 2.4 times, four 4 to 4.7 times. Out of the page
   cache, where the entries are large and the headers are what takes the time, four cost about the same as one, because the readings of one file mostly share their headers and the second finds them in memory. The factor of five that 0032 (2) names for a cold disk is so
   only if nothing of the file stays in the page cache, or on a share that is not cached. It stays open for a disk that seeks.

**Not ruled, and left as it was:** an encoding that `rust-zip` does not know (`ArchiveOpenOptions::name_encoding`) is refused before anything is read, whatever `reading` says. So a script that asks for `preferred` and such an encoding goes on to the
next candidate, on an archive that `rust-zip` would have disputed. Nothing sets that option yet. To be settled before M4.B gives it to scripts, or M6.B a second candidate.
