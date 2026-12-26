# Motion 18, brief FOR: consent is to a reading, and it does not travel down the chain

**Position.** "Open Anyway" is an answer to one backend's report of what an archive contains, so only that backend can carry the answer out, and if it cannot, the open ends in a refusal of its own. I keep the proposition's rule and move it: the pin belongs in `BackendChoice` and not in `ArchiveOpenOptions`, and it needs a companion, an attempt error that says "the reading I was told to open is no good", because a pin alone misses scripts and that error alone misses crashes. The pin is a default: a rule with origin `JobOverride`, or a person's own rule file, still gets another backend, and says so.

As of 2026-12-26. "Run" marks what I ran; the sketches were not compiled.

## The hole is real

I made a zip of 10 346 bytes that leads to two directories: an earlier one with `invoice.txt`, and a last one with 40 records, `n000.txt` to `n039.txt`, that all point at one header of 8 KB. **Run**, with the crate `rust-zip` as it is in the tree, `libarchive` through its C API, `unzip`, and Python 3.13:

| Asked | Answer |
|---|---|
| `rust-zip`, `Undisputed` | `Disputed`; readings of 40 entries (preferred) and 1 |
| `rust-zip`, `Preferred` | `Refused(Malformed { "its entries lie on top of each other…" })` |
| `libarchive` 3.7.2 and 3.8.10, format `zip` or `zip_seekable` | opens, no error, **one entry, called `x`** |
| `unzip`, Python `zipfile` | 40 entries |

`x` is in neither reading. It is the name in the shared local header, which no directory record uses. `libarchive` orders a zip's entries by local header offset alone (`cmp_node` in [`archive_read_support_format_zip.c`, v3.8.10](https://github.com/libarchive/libarchive/blob/v3.8.10/libarchive/archive_read_support_format_zip.c)), which fits 40 records becoming one.

So under today's rule the page says "One description has 40 items, another has 1", the person presses Open Anyway, and gets a third list that nobody described. `resolve.rs` would record it as `OpenedLeniently`, and the notice over it would be about something else. M6.B makes this reachable.

## A second road to the same place

The motion names one way for the open to go on: the bound. The code has another. If the worker *dies* during the listing that "Open Anyway" started, the store lists again without the candidate that died (`0007` D4.6). `list_again_without` (`crates/diogenes-store/src/job_flow/relisting.rs`) starts the new job with `reading: lists.reading`, which is `Preferred`, and with the careful backend excluded. The next candidate does not compare descriptions, so by `0024` item 2.5 it ignores `Preferred` and opens the file.

That is the worst case of all: the file has just killed the careful reader, and the consent given to that reader is spent on another. No change to what `Malformed` means would catch it. (Found by reading; with one backend it cannot be run.)

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| `ArchiveOpenOptions::only: Option<BackendId>` | `BackendChoice::AnswersDispute` | The options are in every seal, and the seal already names its backend. "Whom to ask" is what `BackendChoice` is for; the options say how to read |
| "`Unsafe`, or `Malformed` with a reason" | `BackendAttemptError::ReadingRefused { dispute, refusal }` | It must stop the chain, so it cannot be a `BackendRefusal`, all of which let the chain go on (`0007` D4.2) |
| the pin does everything | pin **and** error | see the table below |
| "cannot be opened *safely*" | says what is wrong | We did not measure safety, and must not imply that what we do open is safe |
| `OpenedLeniently` "with no dispute in play" | unchanged, and now true by construction | a disputed reading that fails is no longer a `Malformed` |

Why both parts:

| Case | Pin alone | Error alone | Both |
|---|---|---|---|
| Person, preferred reading breaks the bound | stops | stops | stops |
| Person, worker dies on the preferred reading | stops | **goes on** | stops |
| Script says `reading = preferred` at its first open; no dispute has been reported, so nothing to pin to | **goes on** | stops | stops |

One case neither covers: a script's first open with `preferred`, in which the worker dies before it could report anything. Nobody has been told of a dispute then, and the archive is re-listed as an `Undisputed` one would be. That is `0007` D4.6 as ruled, and I do not reopen it.

There is precedent for the error. `0024` item 2.2 already rules that `Preferred` with no complete reading "is `Disputed` again", which stops the chain. A reading that is complete and breaks the bound differs only in when the backend finds out. Amendment 9, made by one implementer, separated the two.

## The types

```rust
// ---- diogenes-archive, error.rs: a fifth thing that stops the chain ---------
pub enum BackendAttemptError { /* … */
    /// The archive leads to several directories, the options say which to open, and
    /// that one cannot be opened. Another candidate would not be opening *it*.
    ReadingRefused { dispute: Box<ArchiveDispute>, refusal: BackendRefusal },
}

// ---- diogenes-job-proto, error.rs ------------------------------------------
JobError::ArchiveReadingRefused { archive: JobWirePath, by: BackendCandidate, asked: ArchiveReadingChoice,
                                  dispute: Box<ArchiveDispute>, refusal: Box<BackendRefusal> }

// ---- diogenes-archive-model, selection.rs ----------------------------------
pub enum BackendChoice { /* Chain, Pinned, Delegate */
    /// Somebody was told by `found_by` that the archive has several readings, and chose.
    /// One candidate; there is no next. An exclusion still holds, and is the refusal.
    AnswersDispute { found_by: BackendCandidate, exclusions: Vec<BackendExclusion> },
}
pub struct BackendChoiceRequest { /* … */ pub answers_dispute_of: Option<BackendCandidate> }

// ---- diogenes-store, beside `deadly_backends` --------------------------------
impl StoreView<'_> {
    /// Who reported the dispute that the document's current listing answers.
    pub fn answers_dispute_of(&self, document: DocumentId) -> Option<BackendCandidate>;
}
```

- **`rust-zip`.** Once `find_directory` has returned a place *with* a dispute, any refusal by the rest of `ZipSession::open` is wrapped as `ReadingRefused`. One place in the code.
- **Engine.** `attempts()` gets one arm (one candidate, `rule: None`; `governed_by` is `None`, as for `Pinned` in `0014` item 4.6: no rule put it there). `open_archive` gets one arm. Both matches are exhaustive, so M6.B cannot forget them.
- **Store.** On `ArchiveDisputed { by, .. }` it keeps `by` with the document. The next listing with `Preferred` or `At` carries it, and so does its re-listing after a crash. An `Undisputed` listing drops it. The application says what it says today, `reading: Preferred`, and need not know there is a pin. Nothing outlives the document, so `0024` item 3's "nothing remembers it" holds.
- **`choose_backend`** gives `AnswersDispute` if the request has the field, **unless an applicable rule has origin `JobOverride`**; then the usual `Chain`.

## What a person is told

The same page, by `failure.rs`:

> **Could Not Open Archive**
> This archive describes its contents in more than one way, and the description this app would open is itself broken. Nothing was opened.
> If it was downloaded or copied, get it again.

There is no second "Open Anyway". The first asked "do you accept that other apps may show different files?", which a person can answer from knowing the sender. A second would ask whether to let something else guess, and the only honest description of the result is "we cannot say which files these are".

Today's words for this case are "This archive is damaged, or was cut short", which drops what the person was told a second before.

`OpenedLeniently` gets its own sentence (`0026` Deferred row 5). `StoreView::is_in_doubt` returns a reason instead of a `bool`, and `ContentsInDoubtPart` has a message for each:

> This app found this archive damaged, and opened it in a more forgiving way. Files may be missing, and other apps may show different ones.

## Worked example 1: the file above, opened by double click

By the shipped orders of `0007` D4. For the platforms' own later candidates I ran only `libarchive`, on Linux; not Apple's copy of it, nor KIO.

| | Candidates after `rust-zip` | Under today's rule, after M6.B | Under the proposition |
|---|---|---|---|
| GNOME | `libarchive` | lists `x`, with a banner about something else | the status page again, new sentence, no "Open Anyway" |
| KDE | `libarchive`, `kde-kio-archive` | the same; if `libarchive` is absent, whatever KIO makes of it | the `KMessageWidget` (`Error`), new sentence; its button is "Open…" again |
| macOS | `libarchive`; excluded in an App Store build | `x` in one build and a refusal in the other | the alert, without the second button |
| Windows | none | refused, as "damaged, or was cut short" | the `InfoBar`, without the `ActionButton` |

Under today's rule, one file and one gesture would give two outcomes, by platform and even by how the app was shipped. `0024` stopped the chain at a dispute for this very reason: otherwise "'refused' is true on Windows alone". The proposition gives one outcome and four native places to say it.

## Worked example 2: the careful reader dies

An archive with two directories; `rust-zip` hits a bug on the preferred one and the worker dies.

1. The store hears `WorkerDied { candidate: rust-zip }` and lists again, as `0007` D4.6 has it, still answering `rust-zip`'s dispute.
2. `AnswersDispute { found_by: rust-zip, exclusions: [rust-zip: HealthLedger] }` has one candidate, and it is excluded.
3. The job ends in `NoBackendAccepted`, whose existing sentence is right: "The part of this app that could do this is not used for this archive: it stopped unexpectedly while it read this archive."

This is the same on all four platforms. Without the pin, step 2 on GNOME, KDE and macOS is `libarchive` opening a file that has just crashed the careful parser. An archive that crashes a worker with **no** dispute reported is re-listed down the chain as before.

## Worked example 3: what stays as it was

A zip that `rust-zip` calls `Malformed`, with one directory or none, still goes down the chain and may open as `OpenedLeniently`, now under a true sentence. If anything, the proposition protects this feature: it stops one label from covering two events.

## Scripts

- `reading = preferred` alone: the first candidate that sees a dispute has the last word. The script gets `ArchiveReadingRefused` with every reading, so it can ask for another by `At`.
- `reading = preferred` with the per-job backend parameter of `0007` D4.9 naming `libarchive`: a `JobOverride` rule, so no pin. `libarchive` lists `x`, and the resolution says who opened it, by which rule, and that `compares_descriptions` is `false`.

The surface is each platform's own (Apple event, COM, D-Bus) and the meaning is one, because it is decided in `choose_backend`.

## Build now, with one backend

1. The types, both `match` arms, the two sentences.
2. The archive above as a corpus fixture.
3. A test backend that opens anything and sets `compares_descriptions: false`, placed second. The tests: `Undisputed` stops; `Preferred` over the bound stops, with and without a pin; a dead worker under a pin does not reach it; a plain `Malformed` does, as `OpenedLeniently`; a `JobOverride` rule reaches it.

M6.B then replaces the test backend by the real one and the tests stand.

## What it costs

- **Someone is refused an archive that something could have listed.** On an honest file with two directories *and* an overlapping preferred one, we give nothing. Of 563 real files on the project's machine, 2 were `Disputed`, both of them Go's own test files (`zip-listing-scale.md`); in a later run over 496, none came near the bound for entries that share *data*, a neighbouring bound (`zip-reading.md`). That is one machine, and evidence of rarity, not proof.
- **A variant in two wire enums**, a field on the request, a field in the store, and a changed return type for `is_in_doubt`.
- **No button for "try another backend".** A person who wants that writes a rule.

They are worth paying because the other side of the scale is a wrong list presented as the answer to a question the person did not ask.

## Objections

**"A good default is a default, not a ceiling."** Agreed, so there are two ways through. A `JobOverride` rule lifts the pin. A person's own rule file (`0007` D4.9) that puts `libarchive` first means that no dispute is ever reported. What the owner's rule asks is that a caller who *knows better* can override, and whoever names a backend shows that they know. "Open Anyway" does not: its page is forbidden to mention backends, so nobody pressing it can have chosen one.

**"They said 'anyway'. They want the files."** They said it under a sentence with a number in it: "One description has 40 items". Giving them one item from elsewhere does not honour that more generously. It answers a different question.

**"Go on, and write a truthful notice."** The best alternative, and it fails on what can be known. The later backend does not look for contradictions, so it cannot say which reading it followed, or that it followed none. The notice could only say "these may not be the files we told you about". `0024` "Why" answers this too: a list "looks like an answer, entries can be dragged from it, and a script has no banner to read".

**"The bound guards *our* memory; `libarchive` manages."** It does manage, by dropping 39 entries without an error. That is a reason not to present its list as the one that was agreed to.

**"Two mechanisms for a rare file."** Each closes a road the other leaves open, and both are arms of matches that exist. A rare file is also the kind that is made on purpose: whoever builds a zip to be read in two ways controls whether the preferred reading breaks the bound. Under today's rule they can therefore choose to have the careful reader step aside *after* consent. A safeguard that the file can switch off is not one.

## Conflicts with rulings

It replaces `0024` amendment 9's second half (referred here by amendment 24), adds a fifth thing to `0007` D4.2's list of what stops the chain, and narrows D4.6's re-listing for a listing that answers a dispute. `0024` items 1 and 2.5, `0022` item 1 and the hand-off of `0007` D4.4, which proves its entries one by one, stand untouched.

## How to check the run

The generator, the `libarchive` caller and the `rust-zip` probe are in `/tmp/claude-0/s/696068242576/scratchpad/litigation/m18for/` (`py/make.py`, `py/la.py`, `probe/`), and will not persist. By hand: write `invoice.txt` as a one-entry zip whose end record's comment is all the rest of the file; in that comment put one stored entry `x` with an extra field of 8004 bytes, 40 directory records pointing at it, and an end record with true offsets.
