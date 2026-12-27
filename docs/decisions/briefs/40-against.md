# Motion 40, brief against: cut the end of a job in two, and open no doors

**Position.** The proposition tears a job's end into two messages to get two archive facts out of it, guards the result with a scan for one spelling of the mistake, and then adds two public doors to the store that only the gallery will use, one of which loses the gallery's own sizes when built as sketched. I champion **the outcome half of `0012` Deferred 1, and only that half**: `JobEnd`, `JobOutcome` and `JobCommitReport` move to `diogenes-job-model`, which cannot name an archive's type, and an archive job's end *wraps* them, so it stays one message. The event stream stays as it is, and the store gets no new door until some app has rows that no archive has.

## What the proposition gets right

- **The wire has tripped**, and amendment 19's "so Deferred 1 was not needed" is wrong. Option (e) would change a check because it found something.
- **It must be mended before M5.A**, which is the first to write `archive`.
- **`JobCommitReport` should be four numbers.** Mine is the same four.
- **(d) is too much**, and so is splitting the whole stream now.
- **A finding sent before the end survives a worker that dies between the two.** Mine is lost with the end, as today. That is a real merit of (a).
- **The gallery's `Extract` is untrue**, and under my alternative it stays untrue. I say below why that is the smaller harm.
- The three leftovers of `0051`: I agree with all three.

## The principle

A variant of an enum costs only whoever says it. A field of a struct is demanded of everybody who makes one.

So the five archive variants of `JobEvent` never troubled the gallery: it does not send `Listed`. The *end* did, because each job must have one, and to make one is to fill in all of it. The stream is not where the fault is, and the end is. This gives a cut between (a) and (b), and it is half of the ruled remedy, whose text asks for "a generic outcome into `diogenes-job-model`".

KDE cuts there too. `KJob`, in KCoreAddons, has the end itself: `error()`, `errorText()` and the signal `result` ([kjob.h, 6.33.0](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.h#L325)), with error numbers from `UserDefinedError` on left to subclasses. What only a copy has to say, such as `copying` and `linking`, is in KIO's own class ([copyjob.h, 6.33.0](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/copyjob.h#L160)).

## The alternative

```rust
// ---- diogenes-job-model: no workspace dependency, so no archive type can be written here
pub struct JobCommitReport { pub entries: u64, pub bytes: u64, pub folders: u64, pub entries_left_out: u64 }
pub enum JobOutcome {
    Completed { committed: JobCommitReport, account: JobAccount },
    Cancelled { committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
    Failed    { failure: JobFailure, committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
}
pub enum JobEnd {
    Reported(JobOutcome),
    NotStarted { error: JobStartError },
    WorkerDied { exit: JobWorkerExit, last_item: Option<JobItemLabel>, stderr_tail: String },
    Killed     { waited: Duration, why: JobKillReason, staging_left: Option<JobStagingDebt> },
}

// ---- diogenes-job-proto: what an archive's job says besides, in the same message
pub struct ArchiveJobOutcome { pub outcome: JobOutcome, pub archive: ArchiveJobFindings }  // JobEvent::Finished carries this
pub struct ArchiveJobEnd     { pub end: JobEnd, pub archive: ArchiveJobFindings,           // what a host concludes
                               pub died_with: Option<BackendCandidate> }
pub struct ArchiveJobFindings {   // no `Default`: whoever ends a job says each
    pub changed: Option<JobArchiveFingerprint>,   // M5.A
    pub own_headers: ArchiveOwnHeaders,           // 0037
    pub error: Option<JobError>,                  // the typed cause, for the log; `Failed::failure` is its words
    pub diagnostics: Vec<JobDiagnostic>,
}
impl ArchiveJobOutcome {   // the only way to a failure: the words are made from the cause, once (0012 C5.2)
    pub fn failed(error: JobError, committed: JobCommitReport, …) -> Self;
}
pub trait JobObserver {
    fn progress(&self, snap: &JobProgressSnapshot);
    fn event(&self, event: &JobEvent);
    /// Exactly one of these two, once, last.
    fn ended(&self, end: &JobEnd);
    fn archive_job_ended(&self, end: &ArchiveJobEnd);
}

// ---- diogenes-store
Message::JobEnded { job: JobId, end: JobEnd, archive: Option<Box<ArchiveJobFindings>>, died_with: Option<BackendCandidate> }
// `StoreJobObserver` makes it from either call: from `ended`, with two `None`s.
```

The motion's trap is avoided: the archive half is not in `JobOutcome` but around it, and the gallery calls `ended`, whose whole parameter is a job-model type.

**What was run.** The end types, in reduced form, in three scratch crates against our own data crates: `/tmp/claude-0/s/696068242576/scratchpad/litigation/40against/ending/`.

- A crate with an edge to the model and **none to the proto crate** makes `Completed`, `Cancelled`, `Failed`, `NotStarted` and `WorkerDied`.
- `ArchiveJobOutcome` goes through JSON and `postcard` and comes back equal. (The scratch type derives `Default`, for the test's sake.)
- `Option<diogenes_archive_model::JobArchiveFingerprint>` in the model's `JobCommitReport` does not compile: E0433, "cannot find module or crate `diogenes_archive_model`".

The observer, the store's side and the engine were not built.

## Where the proposition goes wrong

### 1. A script reads the last line, and it no longer says how the comparison ended (any platform; say a nightly job on Windows)

`diogenes-job` prints one JSON object a line, `Finished` last (`crates/diogenes-job/src/headless.rs`). Somebody lists each delivered zip and reads `own_headers` from that line. `0037` put it in the end "for the log and for scripts", "with its end, and never a zero that stands for 'not looked'".

Under (a) the field is gone from there, and in many scripting languages a missing key reads as nothing found. If the script looks for the new event and finds none, that has several meanings: nothing was compared, the job failed before it opened the archive, or an engine path forgot to send it. Several paths make an outcome without a stage's report (`failed()` in `pipeline/control.rs`, `cancelled_before_it_began()` in the host), and "at most once" makes none of them wrong.

With the wrap, the last line is `{"Finished":{"outcome":…,"archive":{"own_headers":…}}}`. An engine path that forgets does not compile without saying what the findings are.

The store has the same trouble. `hear_of_own_headers` (`job_flow/listed.rs:120`) decides from the finding *and* the end together: whether it completed, was cancelled or died, and whether somebody had stopped it. Under (a) the finding comes first and has to be put into the job's record until the end arrives. That is state whose only purpose is to join what was cut.

### 2. The next archive fact walks past the check (M5.A, every platform)

The proposition's guard is "that the gallery's sources ask for no `Default` of a type that contains an archive's". That is a scan for one spelling. `JobOutcome` and `JobEnd` stay in the proto crate, beside archive types. Say M5.A adds to `Completed`:

```rust
replaced: JobReplacedArchive,       // a proto type, with an archive fingerprint in one variant
```

The gallery stops compiling, its author writes `replaced: JobReplacedArchive::NotReplaced`, and the scan passes, because nobody wrote `Default`. The gallery again states a fact about an archive.

This has happened already: `diogenes_store::testing::entry_record` gives the gallery's *program* a whole `EntryRecord`, with a made-up CRC-32, and a scan for `Default` does not see it.

With the end in `diogenes-job-model` there is nothing to scan for. The field cannot be written, and the edge that would allow it is refused today by `xtask layout --check` (`xtask/src/layout/rules.rs:518`: `diogenes-job-model` may depend on no crate of ours). `0012` gave the reason: "A crate boundary is the only guarantee that holds." **That also answers what stops the next fact: a compiler.** What it does not stop is an archive's fact dressed as a plain number. That still takes a reader, under either design.

### 3. The new door for rows loses the sizes it was made for (KDE)

(c) is to give the gallery "a shell [that] has the size that it has", through rows with `archived: None`, which the motion says "is allowed already". It is allowed for one thing: a folder that only a path implies. I pushed a *file* that way into a copy of our `EntryTable`, with a size cell of `ByteCount(1400)`:

```
size=Absent  totals={ rows: 1, directories: 0, bytes: 0 }  listed={ entries: 0, … }  is_listed=false
```

(`row-of-the-apps-own.patch` in the same scratch folder.) The table keeps no size cell: `ColumnPlace::Size` reads the size out of the entry's *check*, so as not to keep it twice (`collection/table.rs`). Shell Cabinet's Size column would be empty, and so would the sum that its panel makes from it.

There are two ways out. One is to make up an `EntryCheck` for each row, which is the pretence that (c) was to end, now inside the store. The other is to change how the table keeps sizes, in the code every archive's rows go through, on behalf of a program that nobody uses.

Nor does the door open onto a complete room:

- `IngestRows` still asks for `listing: JobId`. The gallery has no such job and passes `JobId(0)`, a made-up one (`NO_LISTING`), and would go on doing so.
- `StoreView::has_every_row` is `true` only if there is a *seal*, so an app of this kind could never learn that its rows are all there.

A row type drawn from fifteen invented rows has thus been wrong twice before it was written.

### 4. `OfTheApp` is a way round the store's questions (M5.A, all four platforms)

`JobWorkKind` is matched without a wildcard in `record_job`. When M5.A adds `Add`, that match stops compiling, and its author must say what an addition does to the seal and to rows that are shown. `OfTheApp { writes_to }` can carry an addition at once, compiles, and asks nothing. The rows would then keep addresses into an archive that has been rewritten.

`EntryCheck` would catch it later (`ListingNoLongerMatches`), so no wrong file comes out, but the user gets a refusal in place of a list that is up to date. I do not say that M5.A *will* do this. I say that the variant takes away the thing that prevents it, and gives the archiver an arm in `effects.rs` and `job_preparation.rs` that means nothing there.

## What the gallery then proves

- **That the realiser is generic**, which is what `0004` D7 asks of it.
- **That a job, from its first state to any end, is made without an archive's type**, which is what C5.5 asks, now with `Failed` and `WorkerDied` as well. Today the second cannot be played honestly: its words are "It had not begun to read an archive" (`job-proto/src/failure.rs`). The model's own words would be "The part of the app that does this stopped unexpectedly", and the archive's sentence comes from the wrapping type.
- **Not that the store is generic.** It is not: `0012` C5.4 says that it "does not make the store archive-free and does not pretend to". `ARCHITECTURE.md` should say the same: the store is the library's, for an app whose collection is an archive's listing.

The gallery keeps `testing::entry_record` and `Extract`, each with a comment that says it stands in for something. That is a visible gap with a name. (c) would hide it behind two public types that look like a design.

**When the doors are opened:** when an app that is to ship, or this app, has a collection whose rows are no archive's entries. It will then be known what a row has for an address, who says that the listing is complete, and whether an id holds from one listing to the next.

## Costs, and the strongest objections to mine

- **It touches many files.** `JobOutcome::` or `JobEnd::` is written in 68 Rust files, of which 48 are tests, test support or examples. Most change an import or gain `.end`, but 15 observers get a fourth method. That is more than (a), whose report is named in 33. It buys the end in one piece and a guard that cannot be talked round, and it is cheapest now: every kind of job that M5.A adds brings more tests that name an end.
- **A pair can disagree**: `Completed` with an `error` beside it. A constructor for each outcome keeps this to one file. It is weaker than an enum that cannot say it.
- **The gallery keeps its edge to `diogenes-job-proto`**, for `JobEvent` and `JobObserver`. `0012` allows it.
- **It is not all of Deferred 1.** The rest, the stream, is a matter of names, as the proposition says. By the principle above it does no harm until an app wants no proto crate at all.

## What to rule

1. C5.5's wire has tripped. Amendment 19 is corrected to say so, and that the remedy was Deferred 1's outcome half.
2. `archive` and `own_headers` go into `ArchiveJobFindings`, in the same message as the end. A script reads one line.
3. Deferred 1: the outcome is done. The stream waits for an app that ships without archives.
4. `Failed` and `WorkerDied` become generic, with their typed causes beside them. `NotStarted` is no longer a way round.
5. No `OfTheApp` and no `IngestRows`.
6. The gallery may use `testing::entry_record`, and says why. Known unknown 14 is answered: the cut was right for state, progress and questions, and wrong for the end.
7. The crate edge is the check. C5.5's words on `Default` stay, and a reader minds them.
8. `archive:/…` only for documents that are archives, said by KDE's plan. `diogenes:` becomes the app's `component`. `SemanticIcon` stays with `0002` D9.
9. One package, before M5.A, and in one commit across proto, engine, host and store, because the wire changes with it.

**Not checked:** the full change was not built, so the number of files is an upper bound by `git grep` at `f8a9045` and not a measured diff. macOS' and Windows' own progress interfaces were not looked up.
