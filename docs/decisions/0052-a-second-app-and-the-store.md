# Decision 0052: How a job ended is generic, and what an archive's job learnt goes beside it; the store gets no second door yet

## Status

Decided 2026-12-27; litigated (motion 40; briefs `40-for.md`, `40-against.md`). The brief against wins on the end of a job, with changes of the judge's, and on the store's doors. Taken from the brief for: the check on names. Built on 2026-12-27 by M4.K, see "Amendments".
Does the outcome half of `0012` Deferred 1. Amends `0012` ("The crates", C4, C5.2, C5.5, amendment 19), `0008` §3 and A7, and `0037` items 3.2, 4.6 and 5.4 (where `own_headers` stands).

| Point of the motion | Ruling |
|---|---|
| 1. Has the wire tripped? | yes. Amendment 19 is corrected |
| 2. `archive`, `own_headers` | in `ArchiveJobReport`, in the same message as the end. A script reads one line |
| 3. Deferred 1 | the outcome: now. The event stream: when an app without archives is to ship |
| 4. `Failed`, `WorkerDied` | generic. Their typed causes stand beside them |
| 5. An app's own work and rows | not now |
| 6. The gallery's rows | it may use `testing::entry_record`, and says that this stands in for something |
| 7. The check | Cargo for the end; `xtask layout --check` for what the gallery names |
| 8. Leftovers | section 5 |
| 9. When | one package, before M5.A |

## Decision

### 1. The generic end, in `diogenes-job-model`

`JobCommitReport`, `JobOutcome`, `JobEnd`, `JobAbandonedWorker`, `JobWorkerExit`, `JobKillReason` and `JobStagingDebt` move there. They are not re-exported (`0012` E1). Those not shown are unchanged.

```rust
pub struct JobCommitReport { pub entries: u64, pub bytes: u64, pub folders: u64, pub entries_left_out: u64 }

pub enum JobOutcome {
    Completed { committed: JobCommitReport, account: JobAccount },
    Cancelled { committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
    /// `failure` is about the cause alone. What was left behind is added by `JobEnd::failure`.
    Failed { failure: JobFailure, committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
}
pub enum JobEnd {
    Reported(JobOutcome),
    NotStarted { error: JobStartError },
    /// `failure`: what a person is told, from whoever knows what the worker was doing.
    WorkerDied { failure: JobFailure, exit: JobWorkerExit, stderr_tail: String },
    Killed { waited: Duration, why: JobKillReason, staging_left: Option<JobStagingDebt> },
}
impl JobEnd {
    pub fn failure(&self) -> Option<JobFailure>;      // as today, `debris` included
    pub fn left_behind(&self) -> Option<String>;      // as today
}
```

- **`JobEnd::failure` adds the sentence about `debris` when it is asked, and the engine does not put it into `failure`.** The host replaces `debris` after the engine has finished (`clean_up_after` in `hosting.rs`), so a sentence made earlier could be false.
- The words of a `JobStartError` move with `JobEnd`. The few helpers that both crates need (`closed`, `without_its_number`, `label_of_path`) become a public module `words` of `diogenes-job-model`.
- No sentence that a person reads changes.

### 2. The archive's side, in `diogenes-job-proto`

```rust
/// What the engine says: `JobEvent::Finished(ArchiveJobOutcome)`, and what `run_job` returns.
pub struct ArchiveJobOutcome { pub outcome: JobOutcome, pub archive: ArchiveJobReport }

/// No `Default`: whoever ends a job says each.
pub struct ArchiveJobReport {
    /// The archive as this job left it, if it changed or created it (0008 A7). M5.A writes it.
    pub changed: Option<JobArchiveFingerprint>,
    pub own_headers: ArchiveOwnHeaders,               // 0037
    /// The typed cause. `Some` exactly if the outcome is `Failed`.
    pub error: Option<JobError>,
    pub diagnostics: Vec<JobDiagnostic>,              // as `Completed` had them; else empty
}

/// What is known of the archive when a host ends the job.
pub enum ArchiveJobEnding {
    Reported(ArchiveJobReport),
    WorkerDied { candidate: Option<BackendCandidate>, last_entry: Option<EntryPath> },
}

/// Both sides of an end. A host makes it and hands it on whole.
pub struct ArchiveJobEnd { pub end: JobEnd, pub archive: Option<ArchiveJobEnding> }

impl JobError { pub fn failure(&self) -> JobFailure }
impl ArchiveJobEnd {
    pub fn worker_died(exit: JobWorkerExit, candidate: Option<BackendCandidate>, last_entry: Option<EntryPath>, stderr_tail: String) -> Self;
}
/// For the log (0024 item 3). Replaces `JobEnd::diagnosis`.
pub fn diagnosis_of_end(end: &JobEnd, archive: Option<&ArchiveJobEnding>) -> Option<String>;

pub trait JobObserver: Debug + Send + Sync {          // still three methods
    fn progress(&self, snap: &JobProgressSnapshot);
    fn event(&self, event: &JobEvent);
    /// Exactly once, last. `archive` is `None` if nothing was heard of an archive.
    fn ended(&self, end: &JobEnd, archive: Option<&ArchiveJobEnding>);
}
```

- **An outcome is made by one of three constructors:** `ArchiveJobOutcome::completed`, `cancelled` and `failed`. Each takes the archive's findings as an argument. `failed` takes the `JobError` and makes `failure` from it, so words and cause cannot disagree. A test in the crate holds that `error` is `Some` exactly for `Failed`.
- **`archive: None` is not a pretence of the gallery's.** An archive's own job says it too, whenever no worker spoke: `NotStarted`, `Killed`, and a job that was cancelled before it began. An archive fact that is added later goes into `ArchiveJobReport`, and the gallery does not hear of it.
- `is_told_to_be_kept` reads `ArchiveJobReport::error`. `JobHandle::wait` returns `ArchiveJobEnd`.

### 3. The store

`Message::JobEnded` and `StoreDiagnostic::JobFailed` gain `archive: Option<Box<ArchiveJobEnding>>`; `StoreNotice::JobEnded` gains `archive: Option<&ArchiveJobEnding>`. `StoreJobObserver` makes the message from `ended`.

- `hear_of_own_headers` reads `ArchiveJobReport::own_headers`, and the candidate that a listing died of comes from `ArchiveJobEnding::WorkerDied`. Nothing is kept from an earlier message for later.
- Behaviour stays as it is. No `JobWorkKind::OfTheApp`, no `IngestRows`, no `EntryFact::AsGiven`.
- A realiser still reads `StoreJobEnding` and never `JobEnd` (`0012` E5).

### 4. The gallery, and the checks

- The gallery ends its jobs with `diogenes-job-model`'s types and passes `None`. At least one of its jobs now ends as `Failed` and one as `WorkerDied`; `NotStarted` is no longer a way round.
- It keeps its edge to `diogenes-job-proto`, for **`JobEvent` and `JobObserver` and nothing else**. `xtask layout --check` holds its sources to those two names, with a test that adds a third.
- **C5.5's last sentence** reads from now on: "The day that test needs an edge to `diogenes-archive-model`, or a third name of `diogenes-job-proto`, or has to fill a field whose type is an archive's, by whatever spelling, the remedy is what is left of 'Deferred' 1."
- **What the gallery proves:** that the realiser is generic (`0004` D7), and that a job can be shown and ended in every way without a word about archives. It does not prove that the store is generic.
- `testing::entry_record` and `JobWorkKind::Extract` stay in it, each with a comment that says what it stands in for and names Deferred 2.
- `ARCHITECTURE.md` calls the store what it is: the library's, for an app whose collection is the listing of an archive. Known unknown 14 is answered: the cut was right for state, progress and questions, and wrong for the end.

**`0012`'s rule for what goes into `diogenes-job-model`** gains a case, since no realiser reads `JobEnd`: (a) also holds for what any app, archives or not, must be able to say to have a job shown. (b) stays: it names no archive's type.

### 5. The three leftovers of `0051`

- **`archive:/…` on KDE.** Only for documents that are archives. `DocumentKindDeclaration` gains `contents: DocumentContents { AnArchive, ItsOwn }`, an argument of `new`, without a default. `KdeNameTakenPlan` gains `source: KdeNameTakenSource { InTheArchive, UnderTheDocument }`; the resolver gives `InTheArchive` if every kind of the app is `AnArchive`.
  `InTheArchive` is as `0041` item 1 has it. `UnderTheDocument` is a `file:` address, the document's path with the item's label after it. It is **not** the document's address alone: KDE would look that file up and show its date and preview as those of the incoming one.
- **`diogenes:` on stderr.** The prefix is `AppDefinition::component`, in all three places of the KDE realiser, which sets it once when it starts. `archiver-core`'s `wall_clock.rs` uses its own component too. GNOME's log domain stays the library's.
- **`SemanticIcon`:** `0002` D9 stands. A member is added when an app needs one.

### 6. The package

One package and one commit for the wire: model, proto, engine, host, `diogenes-job`, store, `archiver-core`, gallery, fuzz target. Before M5.A; M4.A rebases on it. Section 5 may be a commit of its own.
Done when:

1. every end round-trips through JSON and `postcard`, and the assertions about own headers in `scale.rs` and `many_folders.rs` still stand;
2. `diogenes-job --events json-lines` has `own_headers`, with its end, in the last line;
3. `layout --check` passes, with its new test;
4. the gallery's program passes under `headless-run --desktop kde`, with the two new endings and a taken name whose source has no "archive" in it, looked at;
5. the archiver's `verify` passes on GNOME and KDE, with no change in the words.

## Why

**A variant costs whoever says it; a field costs everybody.** Five variants of `JobEvent` are an archive's, and none ever troubled the gallery, which does not send them. The end did, because each job has one and has to fill in all of it. So the fault is in the end, and that is where to cut. The principle is the brief against's.

**The proposition's guard covers one struct, and the next fact need not go there.** With the report moved, `JobOutcome` would still stand beside archive types. If M5.A writes `replaced: Option<JobArchiveFingerprint>` into `Completed`, the gallery writes `replaced: None`. That asks for no `Default` and names no fifth type, so both of the proposition's checks pass and the wire is cut again.
The first wire tripped a day after it was laid, so this is the likely case. In `diogenes-job-model` the field does not compile.

**It is what was ruled.** C5.5 names its remedy. Doing the half that the finding is about keeps to it; doing neither would have had to be argued as a change of that ruling.

**One message, because the reader decides from both.** The store judges own headers by what was found *and* by how the job ended. A script does the same with the last line. Told apart, the first has to be kept until the second comes.

**One method and not two.** The brief against gives the observer a second method for an end, "exactly one of these two". That is a rule in a comment, and each of fifteen observers would have one that is never called.

**Why no doors.** The brief for showed that rows of an app's own can work, and it built them. It also shows what they lack: the listing is `JobId(0)`, nothing can say that the rows are complete, no job can be given such a row, and the archiver gets an `unreachable!`. These are questions that an app answers by existing.
The gallery's stand-ins harm nobody and are named. Two public types with one user would look like a design. The abstraction that `VISION.md` calls the experiment is the definition and its realisers, and `0012` C5.4 has said from the start that the store is not free of archives.

**What this costs** is more files than the proposition: about 90, most of them for an import. It is cheapest before M5.A brings more tests that name an end.

## What was checked

2026-12-27, on a clone of `a88fc50`.

**By experiment.** The end types, the engine, both hosts, `diogenes-job`, the store, `archiver-core` and the gallery were changed as in sections 1 to 3. The patch is `/tmp/claude-0/s/696068242576/scratchpad/litigation/40judge-prototype.patch`; it is a sketch, not to be applied, and has no documentation.

- All of them compile; the gallery and the KDE realiser with `DIOGENES_KDE_DECLARATIONS_ONLY=1`. Outside `tests/` 42 files change and two are new. `layout --check` passes. `archiver-core` needs an edge to `diogenes-job-model`.
- **The store:** its unit tests and 30 of its 33 test programs pass. `accounts`, `job_ends_at_scale` and `turns` were not brought up to date. Three tests failed at first, because my rewriting had dropped the archive's side of a worker's death; then a listing is not begun again with another backend, and nothing says so. Hence `ArchiveJobEnd`, which keeps the two together.
- **`diogenes-job`:** all eight tests of its program pass, once the transcript of a listing has the new shape.
- **Differences from the ruling:** there `ArchiveJobEnd` is a private type of the host's, `worker_died` is a function that returns a pair, and `JobHandle::wait` returns `JobEnd`.

**In the code and the briefs' patches** (read):

| Claim | Found |
|---|---|
| The wire has tripped | yes: `played_job.rs` fills `archive` and `own_headers` by `..JobCommitReport::default()` |
| For: an event saves what a worker that dies had met "of an extraction" | only between the two messages. Its prototype sends the event directly before `Finished`; a worker that dies in the middle of its work loses the same as today |
| For: four names in the gallery are enough of a check | no, see "Why" |
| Against: a shell's size would be lost | of the motion's sketch, yes. The brief for found it as well and mended it, with `AsGiven` and a mark on the row |
| Against: the words of a failure are made from the cause, once | not said: the host changes `debris` afterwards, and reads the typed error to know what to keep. Both are provided for above |
| Fifteen observers; 68, 33 and 57 files | right |
| `0012`, "Revisit if": more than two types have moved to `diogenes-job-model` | seven do now. Neither brief says so. The line, by who reads, holds; the end was on the wrong side of it because of what was inside |

**Sources:**

- `KJob` has the error, its text and `result`, and leaves numbers from `UserDefinedError` on to subclasses ([kjob.h](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.h#L310)). `copying` and `linking` are in KIO's class ([copyjob.h](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/copyjob.h#L160)).
- The rename dialog shows `src` as an address ([renamedialog.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp#L435)). Ark falls back to `ark` ([queries.cpp](https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/queries.cpp)).
- GLib recommends the application's or library's name for a log domain ([gmessages.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/glib/gmessages.c)).
- `NSDocument` uses `fileModificationDate` to warn of changes by others ([Apple](https://developer.apple.com/documentation/appkit/nsdocument/filemodificationdate)).

**Not checked:** the tests of proto, engine, host and `archiver-core`; the gallery and the archiver as running programs; section 5, of which nothing was built; whether anybody outside the repository reads the JSON lines, whose `Finished` changes shape; the brief for's sources on `NSProgress` and Windows' progress dialogs, on which nothing here turns.

## What the losing side got right

- **What was said in an event is kept.** If M5.A has replaced the archive and the worker then dies while it cleans up, the new fingerprint is lost with the end. This is the first thing to go back to (Deferred 3).
- **The gallery says two things that are not so,** and goes on saying them. A reader of its code sees an app without archives start an extraction.
- **The store has never held anything but an archive.** The brief for met two faults only by building: a size column that is read from the archive's `EntryCheck`, and rows that are not counted without an archive's address. More like these may be waiting, and more will be built on the store before anyone looks.
- Its change is a third of the size, was built, and passed nearly everything.
- A check on the names that the gallery uses is cheap and says what is meant. It is taken over.

## Consequences for other areas

- **M5.A** writes `ArchiveJobReport::changed`, and the store passes it on as document state (`0008` amendment 17). A new archive fact goes into `ArchiveJobReport` and never into `diogenes-job-model`. An archive's fact dressed as a plain number would compile there; a reader has to mind that.
- **`JobWorkKind`** stays an enum without a way round it, so each kind that M5.A adds must say in `record_job` what it does to the seal and the rows.
- **M4.A, M4.B:** a script finds the typed error in `archive.error` and the words in `outcome`.
- **M8:** nothing for the realisers. macOS gets the new modification time from the store.
- **Every definition** states `contents` for its kinds of document.
- **`0051` section 1, `0033`:** untouched; the account stays in `Completed`.

## Deferred / open

1. **The event stream in two enums,** which is the rest of `0012` Deferred 1. *Settled by* an app without archives that is to ship and does not want `diogenes-job-proto`. *Until then:* one `JobEvent`.
2. **An app's own rows and work.** *Settled by* the first collection, in an app that is to ship or in this one, whose rows are no archive's entries. It has to say what addresses a row, who says that all are there, and whether an id lasts from one listing to the next. *Until then:* the gallery's stand-ins. Begin with `40-for.md`, "The types" and "Found by building".
3. **A replaced archive whose worker dies before its end.** *Settled by* a test in M5.A that kills the worker between the replacement and `Finished`. If the store then takes the new archive for a stranger's change, the engine sends an event of its own at the moment of the replacement, and `changed` stays in the report too. *Until then:* the end alone.
4. **An app with archives and other kinds of document.** *Settled by* the first. *Until then:* `UnderTheDocument` for all of it.

## Revisit if

- A type in `diogenes-job-model` gets a field that only an archive's job fills, whatever its type.
- The gallery needs a third name of `diogenes-job-proto`.
- An end reaches the store without its archive's side although a worker had spoken or had died: then the two should be one type all the way.
- `StoreNotice::JobEnded` or a script is found comparing the words of `failure` in place of reading `error`.
- A second program begins to use `diogenes_store::testing` for its rows: then Deferred 2 has its answer.

## Amendments

### 2026-12-27: by M4.K, which built it

All of it is built. 1 to 6 fill gaps or say how something is written; none departs from a ruling.

1. **Section 2, the findings that each constructor takes** are a type, `ArchiveJobFindings { changed, own_headers }`: the part of an `ArchiveJobReport` that all three endings have. It has no `Default` either. It crosses by itself nowhere, and can be encoded because all data of that crate can.
2. **Section 2, `ArchiveJobEnd` has two more constructors,** `reported(ArchiveJobOutcome)` and `not_started(JobStartError)`, beside `worker_died`. The host's own type, which the prototype had, is gone.
3. **Section 1, `words`** has the three helpers that are named there. How a worker's exit is worded ("signal 11") stays private to `diogenes-job-proto`: who says that a worker died words it, and the gallery's worker is carried off by the tide.
4. **Section 4, the check** is the rule `gallery-names-two-of-job-proto`. It reads every file in the gallery's `src/`, also names in braces over several lines, a path in the middle of code, `*`, `self`, and the crate under another name. It does not see a name that a macro writes, nor a crate that Cargo.toml renames. The gallery's tests are not read; they name nothing of that crate now.
5. **Section 4, how the gallery ends its jobs.** "Lend to Nobody" fails, and a new "Lend at High Tide" has its worker die. In its tests a job also ends as `NotStarted` and as `Killed`, so all of `JobEnd` is told without an archive.
6. **Section 5, `source`:** the resolver looks at the kinds of document that are offered on KDE, as elsewhere. Before an app has been started, which only a test does, the realiser's lines begin with the library's own name.
7. **Section 5, what a `file:` address costs, found by looking.** KDE takes the size of a local source from the disk and not from us (`docs/research/kde.md`). So under `UnderTheDocument` the dialog no longer has the incoming file's size, which it had under `archive:`, and to an empty file that has the name it says "The files are different" without having seen both. Built as ruled; the archiver never gets there. *For litigation*, with the first app of this kind that is to ship: a scheme that no worker has, and that is no word for an archive, would keep the size.

### 2026-12-31: by 0070 (built on 2027-01-01: roadmap M3.AN)

8. **Section 1, `JobCommitReport`** gets one field more, `in_place: JobInPlace`: what the job put under its final name and what is there still. `entries`, `bytes` and `folders` keep their meaning. `JobEnd::in_place` hands it on, of a job that reported and was cancelled or failed.
9. **Section 1, `JobEnd::failure`:** it adds the sentence about `in_place` too, when it is asked, after the remedy and before the one about `debris`.
