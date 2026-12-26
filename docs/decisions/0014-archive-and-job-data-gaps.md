# Decision 0014: Seven gaps in the archive and job data — a probe result per event, no name for a chosen backend but the resolution's, a chain that carries its rules until the format is known

## Status

Decided 2026-12-25; ruled by a single neutral judge **without advocates**. The items are
gaps found while implementing rulings 0007 and 0008 (roadmap M0.2b): places where a ruling
names a type without saying what it must hold, or where two of its sentences do not fit.
Both rulings were litigated, and nothing here reopens what they decided. Applied to the
three data crates in the same push.

| Item | What M0.2b had | Ruling |
|---|---|---|
| 1. Probe results | no way to travel | a tenth `JobEvent`, `BackendProbed`, one per candidate |
| 2. `backend: BackendId` in `Planned` and `WorkerDied` | a delegate's id written as a backend's | removed from `Planned`; `candidate: Option<BackendCandidate>` in `WorkerDied` |
| 3. `decode_entry_name` | evidence bundled in `EntryNameDeclaration` | confirmed; `stored` becomes `EntryNameUnits` |
| 4. A rule chosen before the format is known | chosen from a hint | the chain carries every rule that could govern; the worker picks |
| 5. The listing seal | `JobCommitReport.listing` | confirmed, with its meaning fixed |
| 6. `BackendRulePlatform` | a second platform enum | confirmed; one conversion, in the store |
| 7. Roadmap M1.H | did not cite 0007 D4 | row corrected |

## Decision

Everything is in `diogenes-archive-model` or `diogenes-job-proto`, `Debug + Clone +
Serialize + Deserialize` unless said otherwise.

### 1. A probe reports each candidate as an event, as soon as it is known

```rust
// ---- diogenes-archive-model, src/probe.rs ------------------------------------------
pub enum BackendProbe {
    Backend  { id: BackendId,         found: Result<BackendProbeFindings, BackendRefusal> },
    Delegate { id: ArchiveDelegateId, found: Result<ArchiveDelegatePresence, BackendRefusal> },
}
impl BackendProbe { pub fn candidate(&self) -> BackendCandidate; }
pub struct BackendProbeFindings    { pub presence: BackendPresence, pub self_test: BackendSelfTestReport }
pub struct BackendPresence         { pub build: BackendBuildIdentity, pub offers: Vec<BackendFormatOffer>, pub code: BackendCodeKind }
pub struct ArchiveDelegatePresence { pub build: BackendBuildIdentity, pub code: BackendCodeKind }
pub enum   BackendCodeKind         { Rust, Foreign }     // whose code runs in OUR process; a child process is `Rust`
pub struct BackendSelfTestReport   { pub formats: Vec<BackendFormatSelfTest> }
pub struct BackendFormatSelfTest   { pub format: ArchiveFormat, pub failure: Option<String> }    // None: passed

// ---- diogenes-job-proto: JobEvent gains one variant --------------------------------
BackendProbed(BackendProbe),
```

1. A `ProbeBackends` job emits `BackendProbed` once for every row of the
   `ArchiveCandidateSet`, `NotInThisBuild` rows included, each as soon as it is probed. It
   sends and flushes `BackendAttempting` before each, as D4.2 has it for opening, so a crash
   names its culprit. It emits no `Planned`.
2. `ArchiveBackend::presence`, `ArchiveBackend::self_test` and
   `ArchiveOperationDelegate::presence` (0007 D3) return these types. M0.3c does not declare
   its own.
3. An offered format that is missing from `BackendSelfTestReport.formats` was *not tested*.
4. `JobSpec.backend` of such a job is `Chain { rules: vec![], exclusions }`. The exclusions
   hold: an excluded candidate is reported as `Err(Excluded(..))` and not called. That is how
   the probe after a crash gets past the candidate that caused it.

### 2. Who was chosen is said once; who died is a candidate, or nobody

```rust
// diogenes-job-proto
JobEvent::Planned   { plan: JobExecutionPlan, resolution: BackendResolution },
JobEnd::WorkerDied  { exit: JobWorkerExit, candidate: Option<BackendCandidate>,
                      last_entry: Option<EntryPath>, stderr_tail: String },
```

`resolution.chosen` is the only statement of who was chosen. `candidate` is the one named by
the last `BackendAttempting` the host saw; `None` if there was none, which is nobody's strike.

### 3. Decoding takes a name's units, and evidence in one value

```rust
// diogenes-archive-model, src/entry_path.rs
pub enum EntryNameUnits<'a> { Bytes(&'a [u8]), Wide(&'a [u16]) }          // Debug + Clone + Copy; a view, never on the wire
impl EntryStoredName { pub fn units<'a>(&'a self, decoded: &'a str) -> EntryNameUnits<'a>; }
impl EntryPath       { pub fn stored_units(&self) -> Option<EntryNameUnits<'_>>; }

#[derive(Default)]
pub struct EntryNameDeclaration { pub mandated: Option<EntryNameEncoding>, pub unicode_path: Option<String>,
                                  pub utf8_flag: bool, pub archive_guess: Option<EntryNameEncodingGuess> }

pub fn decode_entry_name(stored: EntryNameUnits<'_>, declared: &EntryNameDeclaration,
                         override_encoding: Option<&EntryNameEncoding>) -> (String, EntryNameDecoding);
```

`EntryNameDeclaration` is confirmed as M0.2b shaped it. `EntryCheck::stored_name_hash` is
over the same units.

### 4. A chain carries every rule that could govern; the worker, having sniffed, picks one

```rust
// diogenes-archive-model, src/selection.rs
BackendChoice::Chain { rules: Vec<BackendRule>, exclusions: Vec<BackendExclusion> },     // was `rule: BackendRule`
pub struct BackendResolution { /* … */ pub governed_by: Option<BackendRule> /* … */ }     // was `BackendRule`
pub struct BackendChoiceRequest { pub platform: BackendRulePlatform, pub verb: ArchiveVerb, pub format: Option<ArchiveFormat> }

/// The first of `rules` that does not ask for another format.
pub fn governing_rule<'r>(rules: &'r [BackendRule], format: &ArchiveFormat) -> Option<&'r BackendRule>;
// choose_backend keeps its ruled signature.
```

1. `rules` is in D4.1's precedence: origin, then specificity, then file order. Platform,
   verb and facts have been judged by `choose_backend`; only the format is open. The worker
   sniffs, calls `governing_rule`, and records the result as `governed_by`. One rule still
   governs and orders are still never merged.
2. `BackendChoiceRequest.format` is the format to *create*. For an existing archive it is
   `None`: `choose_backend` takes the format from `known`, except for `List`, because a file
   is listed again when it may have become another file. A file extension is a hint for the
   worker's sniffing (D4.2) and never reaches `choose_backend`.
3. If the format is known, `rules` holds the governing rule alone, or nothing.
4. `BackendChoice::Delegate` is chosen only when the format is known. A delegate that stands
   in the order of a chain is reached there, by the worker, on D4.5's terms.
5. No governing rule means nothing is tried: `NoBackendAccepted` with an empty list.
6. `governed_by` is `None` when the listing's own backend serves a `Pinned` job: no rule put
   it there, the seal did. After a hand-off it is the `hand_off` rule.

### 5. The seal travels in the commit report of a completed `List` job

`JobCommitReport.listing: Option<ArchiveListingSeal>` stands. It is `Some` in
`JobOutcome::Completed` of a `List` job and `None` in every other outcome of every job.

1. `entries` and `digest` cover every record sent in `JobEvent::Entries`, in that order.
2. The store takes the seal in `update`, on `Message::JobEnded`, and keeps it as the
   document's small state beside `Planned.resolution.facts`. `BackendChoice::Pinned` is built
   from that and from nothing else.
3. A listing that was cancelled or failed has no seal. Its rows may be shown; no job can
   address them until the archive is listed to the end.

### 6. `BackendRulePlatform` stays, with one conversion

The type stays in `diogenes-archive-model`. `diogenes-store` gets the only conversion:

```rust
// crates/diogenes-store, module `backend`
pub fn backend_rule_platform(platform: Platform) -> BackendRulePlatform;   // an exhaustive match
```

### 7. Roadmap M1.H

The row cites 0007 D4 and this record, and is done only when `choose_backend` has table tests.

## Why

**1.** Probing exists as a job because loading a foreign library can kill the process that
does it (0008 "Consequences", Motion 07). Results that travel at the end, in the outcome or
the commit report, are lost in exactly that case, so they must leave one by one. Not as a
`JobDiagnostic`: those say where a job did something other than what was asked, and this is
what was asked, as `Entries` is of a `List`. "`JobEvent` keeps its nine variants" (0012 C5.2)
was said against splitting the stream in two; one stream with ten variants keeps the point.
Two variants of `BackendProbe`, because a delegate has no self-test and a shared struct would
need an `Option` that says so in a comment.

**2.** 0007 asked for `backend: BackendId` to "name the chosen candidate" while D1 lets the
candidate be a delegate and D2 gives delegates a type of their own, so that nobody asks one
to read an entry. Writing a delegate's id in a `BackendId` undoes that. In `Planned` the
field also repeats `resolution.chosen`, and two copies can disagree. In `WorkerDied` it feeds
the health ledger: a blamed backend that was never called is a false strike.

**3.** The evidence belongs together: it is one entry's worth of "what the archive says", and
0007's order has five kinds in it. Four parameters would say less. But the ruled `stored`
cannot work for the common case. `EntryStoredName::Utf8SameAsDecoded` means "look at
`decoded`", and `decoded` is this function's *result*. "Reopen names as Shift-JIS" on names
that happened to be valid UTF-8, which is a wrong guess a person would want to correct, would
reach the function with no bytes.

**4.** 0007 D4 says the choice is built without touching the archive, that one rule governs by
format, and that the format is found by magic in the worker. All three hold only if the last
step of the selection happens where the format is learnt. With a hint, a RAR called `x.zip`
runs under the zip rule and the app then explains, verbatim, a reason that is not true of
this file. The rules are data and few, so sending the ones still possible costs nothing, and
the pure function stays the only place where precedence is decided. `governed_by` was not
optional, but a pinned job has no rule to put there and would have had to invent one.

**5.** An event after the last batch would do as well and would add a variant whose rule
("only if the listing completed") the outcome already states. The report also puts the seal in
the same message as the end, so there is no turn in which a listing is finished and cannot be
used. The report already carries the other fact that outlives a job (0008 A7).

**6.** The reason M0.2b gave (0009 D4.4) is not quite it: that rule bans edges *from* the UI
*to* the engine. The binding text is 0012's edge list, by which archive-model depends on
job-model alone, and it is right: the worker's data crate should not compile the interface
vocabulary to name four platforms. Moving `Platform` below both would give the pure UI crates
an engine dependency, or need a crate for one enum. Two enums with an exhaustive `match`
between them cannot drift apart unnoticed.

## What was checked

Run 2026-12-25 with rustc 1.97.0 on Linux. Scratch files are in
`/tmp/claude-0/s/696068242576/scratchpad/judge14/` and will not persist.

- **`choose_backend` can be written against item 4** (`choose/`): a 30-line body with two
  tests. With the format unknown, the same `Chain` yields the zip rule, the RAR rule and the
  catch-all for a zip, a RAR and a CAB; a rule that needs facts and one for another platform
  are not in it. With a known zip that carries AppleDouble: `Delegate` with a `Pinned`
  `otherwise`; `ReadEntries` is `Pinned`; `List` is an open `Chain` again.
- **`BackendRefusal` as an error.** 240 bytes, all of it `BackendStrike`; clippy's
  `result_large_err` fires at 128. Boxed it is 120 and clippy is silent for `presence` as
  0007 D3 writes it.
- **`EntryRecord`** is 720 bytes and its text (`size/`, release build, 10⁶ synthetic records
  with 41-byte names): 782 MiB if all are held; 11 MiB if each batch of 4096 is dropped after
  use; 124 bytes each in postcard; 0.17 s to encode and 0.39 s to decode all. 0003 D5 turns
  batches into columns on a worker and 0008 streams them, so no ruling holds them all. The
  shape stands.
- **A selection of 10⁶ `EntryRef`s** is 28 MB in postcard. See Deferred 1.
- **The coverage test bites.** In a copy: a new type, a new variant, and a field left off the
  wire each fail it.
- **The three crates' tests on Windows' `OsString`**: built for `x86_64-pc-windows-gnullvm`
  and run under Wine 11.0, all pass, the ill-formed UTF-16 one among them. Evidence about our
  code and Rust's `std`, not about Windows (0005 D10).

Not checked: macOS, where the code is the Unix code; any real backend, probe or worker.

## Consequences for other areas

- **M0.3b (store).** Item 5.2, item 6's function. `WorkerDied.candidate` is what the store
  excludes when it lists again (0007 D4.6). `JobEvent` has ten variants.
- **M0.3c (traits, signatures).** Item 1.2's return types come from archive-model. A trait
  method that returns `BackendRefusal` needs no `Box` and no lint exception.
  `DestinationNameChange`, `DestinationApplied` and `DestinationApplierId` are in
  `diogenes-job-proto`, because diagnostics carry them.
- **M1.H.** `choose_backend`, by item 4 and its doc comment, with table tests.
- **M1.I.** Sniff, then `governing_rule`, then attempt. The seal goes in the report. Records
  are folded into the digest and sent on, never collected.
- **M2.G and the frontends.** `governed_by: None` reads "this backend made the listing".
- **M6.C.** Item 1 is its input.

## Deferred / open

1. **What does not fit in a 16 MiB frame** (0008 §2). A specification with more than about
   590 000 `EntryRef`s; a batch of 4096 entries whose names or comments are very long; an
   outcome that repeats every diagnostic of a job that renamed or skipped very many entries.
   *Settled by* M2.A, which first writes a frame. *Until then* only the in-process host
   exists, which has no frames, and M1.I also closes a batch by its size in bytes.
2. **What a crash during a probe does to the ledger.** A strike is counted against an archive
   (0007 D4.6), and a probe has none. *Settled by* M6.C. *Until then:* the candidate is
   excluded, with origin `HealthLedger`, until its build changes or the user clears it.
3. **A cancelled job's debris has no way to a person.** `JobEnd::failure` is rightly `None`,
   and `StoreJobEnding::Cancelled` (0013 C11) has no field for it, though 0008
   "Consequences" wants debris shown. *Settled by* M2.G. *Until then:* the store writes a
   diagnostic.
4. **The archive a failed replace leaves in staging.** `JobError::ReplaceLeftOriginal` and
   `ReplaceLeftNameVacant` tell the person to keep the staged file, which G2's sweep would
   delete at the next launch. *Settled by* M5.A: the journal must let go of that file, or the
   engine must move it out of staging. *Until then* nothing replaces an archive.
5. **Open options for an archive nobody listed.** "Extract Here" on a file with Shift-JIS
   names cannot say so: only `List` and a seal carry `ArchiveOpenOptions`. *Settled by* the
   first caller that needs it, M6.I at the latest, as a field of `JobKind::Extract` and
   `Test`. *Until then:* the default order of evidence.

## Revisit if

- A shipped rule needs to match a container whatever its filters: `governing_rule` compares
  whole `ArchiveFormat`s, and the rule files would have to list every combination.
- A rule's scope gains a condition the worker alone can judge, besides the format: then the
  worker should evaluate the scope and not one field of it.
- The self-test of one backend fails for writing and not for reading, and excluding both
  hurts: `BackendFormatSelfTest` wants the verb.
- A third crate converts between the two platform enums.
- Something other than a listing needs to say what it learnt at its end: `JobCommitReport`
  is becoming a drawer, and the result should be per kind of job.

## Amendments

### 2026-12-25: by 0016

Appended after 0016 (gaps in the archive traits) was decided. Nothing above this
heading was changed.

1. **Item 1.2, `ArchiveBackend::self_test`** covers reading; the engine adds the result for
   writing to the same report (0016 item 2).
2. **"Consequences", M0.3c, "a trait method that returns `BackendRefusal`".** Those that open or
   create return `BackendAttemptError`, which needs no `Box` either (0016 item 1).

### 2026-12-25: by 0017

Appended after 0017 (gaps in the store's contract) was decided.

- **Item 6, `backend_rule_platform`.** Its argument is `StoreView::platform` (0017 item 5).

### 2026-12-26: by M2.A

- **Deferred 1** is settled: a message that does not fit a frame goes on in the next one (0008 amendment 40).
- **Deferred 4**, in part: after `ReplaceLeftOriginal` and `ReplaceLeftNameVacant` neither the host nor the worker removes what is
  staged, and the journal is forgotten, so no sweep will. That this leaves nothing else behind is M5.A's.

### 2026-12-26: by M2.G

- **Deferred 3** is settled: `StoreJobEnding::Cancelled { left_behind: Option<String> }`, a sentence made by `JobEnd::left_behind` where a
  failure's are (0026 item 6.4). The diagnostic stays, with the paths. It fills the gap and changes nothing that was ruled.

### 2026-12-26: by 0036 and 0037

Appended after both were decided. Neither is built: roadmap M3.R and M3.N.

- **Item 5, the seal in `JobCommitReport.listing`.** It travels in the event `Listed`, after the last `Entries`, and `listing` goes. What the listing job does after that cannot make the listing fail (0037 items 1 and 3).
- **`JobEvent::Planned`** has a field `makes: Option<JobMakes>` (0036 section 1).

### 2026-12-26: by M3.N

- **Item 5** as 0037 has it is built. A listing that was told to stop as it sent `Listed` is complete, and its job may still end as cancelled.

### 2026-12-26: by M3.R

- **`JobEvent::Planned`** has `makes`, as said above.
