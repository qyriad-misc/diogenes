# Decision 0012: Consolidation resolutions C1–C5, C7, C8 — job vocabulary split by reader into one crate below the archive data, one typed event stream kept, the candidate set owned by the engine, attendance carried as data

## Status

Decided 2026-12-25; litigated (briefs `briefs/12-for.md`, `briefs/12-against.md`).
A synthesis. C2, C4 and C8 were not in dispute between the briefs. On C1 and C5 the
opposition's line is adopted and its mechanism is not. On C3 and C7 the opposition's
resolution is adopted with the proposition's sharpening. Motion 11 (C6) is litigated
separately; nothing here depends on its outcome except where marked.

This record amends 0002, 0003, 0004, 0006, 0007, 0008 and 0009 in the places listed under
"Consequences". It reargues none of them: each amendment is a place where two of those
rulings could not both hold.

## Decision

### The crates

Two crates are added. Arrows read "depends on"; each crate declares every edge whose items
it names (rule E1 below), so the list is complete.

```
diogenes-job-model           serde + std; no workspace dependency                      NEW (layer: engine)
diogenes-archive-model       → job-model
diogenes-job-proto           → job-model, archive-model
diogenes-archive             → job-model, archive-model, job-proto
diogenes-backend-<id>        → archive (and the data crates it names)
diogenes-archive-candidates  → archive, every backend-<id> of the target               NEW (layer: engine)
diogenes-job-engine          → archive, archive-candidates, job-proto, the data crates
diogenes-job-host            → job-proto, job-model; job-engine only for InProcessJobHost
diogenes-job (bin)           → job-engine, job-proto, archive-candidates (only to forward its one feature)
diogenes-store               → ui-model; allow-listed: job-model, job-proto, archive-model
diogenes-realise-<p>         → store; no edge to any engine-layer crate
diogenes-kde-gallery         → store and its KDE crates; allow-listed: job-model, job-proto
```

**`diogenes-job-model` is the job vocabulary a supervisor, a view and a commander read.**
It holds a type if and only if (a) a realiser reads it through the store, or a platform
facility sends it, or the archive data crate must name it, and (b) it names no type of
`diogenes-archive-model`. Cargo proves (b). Everything else that crosses the worker
boundary stays in `diogenes-job-proto`, which keeps 0008 §2's description ("every type
that crosses the boundary") for the specification, the event stream and the outcome.

| Crate | Types (M0) |
|---|---|
| `diogenes-job-model` | `JobId`, `JobPromptId`; `JobWirePath`, `JobWireOsString`, `JobAccessGrant`; `JobCommand`, `JobControl`; `JobState` with `JobQueueReason`, `JobPauseOrigin`, `JobSyscallSite`; `JobProgressSnapshot`, `JobAmount`, `JobTotal`, `JobItemLabel`; `JobIsolation`, `JobIsolationReason`, `JobStartError`; `JobPrompt`, `JobPromptQuestion`, `JobPromptAnswer` and its scope type, `JobFileFacts`, `JobTimestamp`, `JobFailure`; `JobConflictPolicy`, `JobPromptRoute` |
| `diogenes-archive-model` | as the roadmap lists, plus `JobArchiveFingerprint` and `EntryIndependence` (archive facts under their ruled names) |
| `diogenes-job-proto` | `JobSpec`, `JobKind`, `JobPlanOverrides`, `JobStagingPlan`, `JobOnSupervisorLoss`, `JobTuning`; `JobEvent`; `JobOutcome`, `JobEnd` and their parts (`JobCommitReport`, `JobAbandonedWorker`, `JobWorkerExit`, `JobKillReason`, `JobStagingDebt`); `JobError`, `JobDiagnostic`; `JobExecutionPlan` and its parts; `JobEntryBatch`; `JobHello`; the trait `JobObserver` |
| `diogenes-archive` | 0007 D3's traits; `JobStageContext`, `JobStageControl`, `JobStageCounters`, `JobCancelled`, `JobSyscallGuard`, `JobSyscallToken`, `JobChildGuard`, `JobChildToken`; `ArchiveCandidateSet`, `ArchiveCandidateRow`, `ArchiveCandidateLinkage`, `ArchiveCandidateSetProblem` |
| `diogenes-archive-candidates` | `linked_archive_candidates()` |
| `diogenes-job-engine` | `JobLink`, `run_job`, `run_job_among`, `JobExecutionPlanner`, `destination_name` |
| `diogenes-job-host` | `JobHost`, `JobHandle`, both hosts |
| `diogenes-store` | `Intent::JobControlRequested`; `RequestOrigin`, `RequestAttendance`; `StoreJobState`, `StoreJobEnding`; the module `job` |

A later type not in this table goes in `diogenes-job-model` only if it meets (a) and (b);
otherwise in `diogenes-job-proto`.

**Enforcement** (`cargo xtask layout --check`; each with a test that adds the violation):

- **E1. No re-exports in the engine layer.** No `pub use` of another workspace crate's
  item in `diogenes-job-model`, `-archive-model`, `-job-proto`, `-archive`,
  `-archive-candidates`, `-job-engine` or `-job-host`. A crate that names a type depends on
  the crate that declares it. (A re-export lets a crate use what `cargo metadata` shows no
  edge to; see "What was checked".)
- **E2.** `diogenes-job-model` has no workspace dependency.
- **E3. The allow-list** has five edges, each with its reason written beside it:
  `store → job-model` (the job vocabulary views read); `store → job-proto` (`Message`
  carries `JobEvent` and `JobEnd`; the store provides the `JobObserver`: 0003 D3, D4.5);
  `store → archive-model` (`EntryRef`, `EntryRecord`, `ArchiveSessionFacts`, the seal,
  `BackendResolution`: 0003 A14; 0007 D2, D5, D6); `gallery → job-model` and
  `gallery → job-proto` (it has no engine and plays the job host itself).
- **E4.** The store's only `pub use` of engine-layer items is the file
  `crates/diogenes-store/src/job.rs`, every line of which is
  `pub use diogenes_job_model::…;`. Realisers name job types as `diogenes_store::job::…`.
- **E5.** `crates/diogenes-store/src/job_view.rs`, which declares `StoreJobState` and
  `StoreJobEnding`, and the declaration of `PromptQuestion`, contain neither
  `diogenes_job_proto` nor `diogenes_archive_model`. What a realiser is handed about a job
  is therefore made of job-model, ui-model and store types only.

### C1. The path types live below the archive data; nothing is re-exported

`JobWirePath`, `JobWireOsString` and `JobAccessGrant` are declared in
`diogenes-job-model`. `JobArchiveFingerprint` and `EntryIndependence` are declared in
`diogenes-archive-model`. `diogenes-archive-model` depends on `diogenes-job-model`;
`diogenes-job-proto` depends on both. The cycle is broken by direction, every name is
declared once in a crate whose name agrees with it, and E1 applies.

### C2. `JobStageContext` is declared in `diogenes-archive` and constructed by the engine

```rust
// ---- diogenes-archive ----------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct JobCancelled;
#[derive(Debug, Default)] pub struct JobStageCounters { pub bytes: AtomicU64, pub entries: AtomicU64 }

/// The slow paths. Implemented by the engine, and by the detached double.
pub trait JobStageControl: Debug + Send + Sync {
    fn checkpoint(&self) -> Result<(), JobCancelled>;
    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken;
    fn left(&self, token: JobSyscallToken);
    fn ask(&self, question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled>;
    fn note(&self, diagnostic: JobDiagnostic);
    fn child_started(&self, pid: u32) -> JobChildToken;      // 0008 A3
    fn child_reaped(&self, token: JobChildToken);
}

#[derive(Debug, Clone)]
pub struct JobStageContext { counters: Arc<JobStageCounters>, control: Arc<dyn JobStageControl> }
impl JobStageContext {
    pub fn new(counters: Arc<JobStageCounters>, control: Arc<dyn JobStageControl>) -> Self;
    /// Never cancels, never stalls, answers every question as dismissed, drops notes.
    /// For a backend's own tests, which must not need the engine.
    pub fn detached() -> Self;
    pub fn checkpoint(&self) -> Result<(), JobCancelled>;
    pub fn add_bytes(&self, n: u64);  pub fn add_entry(&self);            // atomics; no dyn call
    pub fn entering(&self, site: JobSyscallSite) -> JobSyscallGuard<'_>;
    pub fn ask(&self, question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled>;
    pub fn note(&self, diagnostic: JobDiagnostic);
    /// The guard deregisters on drop, so a cancel after the child was reaped cannot signal a reused pid.
    pub fn register_child(&self, pid: u32) -> JobChildGuard<'_>;
}
```

The engine is the only non-test caller of `new`. The inherent methods are 0008 §3's,
unchanged; `register_child` is 0008 A3's requirement given a shape.

### C3. The candidate set is one value per build, owned by the engine; `run_job` keeps its ruled signature

```rust
// ---- diogenes-archive ----------------------------------------------------------
#[derive(Debug, Clone)]
pub enum ArchiveCandidateLinkage {
    Backend(Arc<dyn ArchiveBackend>),
    Delegate(Arc<dyn ArchiveOperationDelegate>),
    /// The candidate has a name on this platform and this build does not carry it.
    NotInThisBuild { because: &'static str },          // "feature kde-kio-archive is off"
}
#[derive(Debug, Clone)]
pub struct ArchiveCandidateRow { pub candidate: BackendCandidate, pub linkage: ArchiveCandidateLinkage }

/// Ids to code, for the process `run_job` runs in. Immutable once built.
#[derive(Debug, Clone)]
pub struct ArchiveCandidateSet { /* rows: Vec<ArchiveCandidateRow>, appliers: Vec<Arc<dyn DestinationApplier>> */ }
impl ArchiveCandidateSet {
    /// Refuses a duplicate candidate, a duplicate applier id, and a row whose object reports another id.
    pub fn new(rows: Vec<ArchiveCandidateRow>, appliers: Vec<Arc<dyn DestinationApplier>>)
        -> Result<Self, ArchiveCandidateSetProblem>;
    pub fn backend(&self, id: &BackendId) -> Result<&dyn ArchiveBackend, BackendRefusal>;
    pub fn delegate(&self, id: &ArchiveDelegateId) -> Result<&dyn ArchiveOperationDelegate, BackendRefusal>;
    pub fn rows(&self) -> &[ArchiveCandidateRow];                    // what ProbeBackends walks (0007 D4.7)
    pub fn appliers(&self) -> &[Arc<dyn DestinationApplier>];        // in 0007 D6's fixed order
}

// ---- diogenes-archive-model: BackendRefusal gains one variant ---------------------
NotInThisBuild { because: String },

// ---- diogenes-archive-candidates ------------------------------------------------
/// The only list of what this build carries. Built once per process.
pub fn linked_archive_candidates() -> &'static ArchiveCandidateSet;

// ---- diogenes-job-engine ---------------------------------------------------------
/// 0008 §3's signature. Runs among `linked_archive_candidates()`.
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink) -> JobOutcome;
/// The real choice: tests, and a caller who knows better.
pub fn run_job_among(spec: JobSpec, link: &mut dyn JobLink, candidates: &ArchiveCandidateSet) -> JobOutcome;
```

- A lookup for an id with a `NotInThisBuild` row, or with no row, returns
  `Err(BackendRefusal::NotInThisBuild { because })`; with no row the text is "this build
  has no candidate of that name". `Absent` keeps its meaning: the facility was looked for
  on this machine and not found.
- `diogenes-archive-candidates` holds 0009 D4.3's `cfg` rows and the Cargo feature
  `kde-kio-archive`. `diogenes-job` keeps exactly one feature of that name, which forwards
  to it; `archiver-kde` depends on the crate and enables it directly. Every candidate 0007 D1 names for a platform
  has a row on that platform, built or `NotInThisBuild`.
- Both hosts call `run_job`. A composition root registers nothing. `InProcessJobHost`
  therefore knows every candidate the worker knows, which is what 0007 D4.8's
  `NeedsWorkerIsolation` and 0008 §1.3's host-equivalence presuppose.
- Only ids cross the wire (`JobSpec.backend`), as before.

### C4. `JobObserver` is declared in `diogenes-job-proto`; no re-export

The trait is 0008 §3's, three methods, unchanged. `diogenes-job-host` names it as
`diogenes_job_proto::JobObserver` in `JobHost::start`. The rule that admits it: a trait
may be declared in `diogenes-job-model` or `diogenes-job-proto` only if every type in its
signatures is data declared in the two data crates or in proto, no method has a body, and
no type of those crates holds a `dyn` of it. M0.2b's "no `Instant`, closure or `Arc`"
applies to all three data crates.

### C5. Split the vocabulary now; keep one typed event stream; three honest edges

1. The crate split above is made in M0, before any code names these types.
2. **What a view reads is presentation-shaped at the source.** Amending 0008 §3:

   ```rust
   // ---- diogenes-job-model --------------------------------------------------------
   /// For showing. Never parsed, never fed back to a backend. For an archive entry: `EntryPath.decoded`.
   pub struct JobItemLabel(pub String);
   pub struct JobProgressSnapshot { pub bytes: JobAmount, pub entries: JobAmount,
                                    pub current_entry: Option<JobItemLabel>,      // was Option<EntryPath>
                                    pub bytes_per_second: Option<u64> }
   pub enum JobPromptQuestion {
       Conflict    { existing: JobFileFacts, incoming: JobFileFacts },
       Password    { for_entry: Option<JobItemLabel>, attempt: u32 },
       EntryFailed { entry: JobItemLabel, error: JobFailure },
   }
   /// A file as it is on disk. `incoming` is the staged file (0008 §3: a conflict gates the
   /// commit, so it exists), after the appliers ran: its size and time are what the
   /// destination will hold. No archive timestamp, zone or precision reaches a realiser.
   pub struct JobFileFacts { pub label: JobItemLabel, pub path: Option<JobWirePath>,
                             pub size: Option<u64>, pub modified: Option<JobTimestamp> }
   pub struct JobTimestamp { pub seconds: i64, pub nanos: u32 }       // an instant: since the Unix epoch, UTC
   /// What happened, to what, what the user can do. Composed once, in shared code.
   pub struct JobFailure { pub what: String, pub to: Option<JobItemLabel>, pub remedy: Option<String> }

   // ---- diogenes-job-proto --------------------------------------------------------
   impl JobEnd { /// None for an end that is not a failure. The one place a typed end becomes words.
                 pub fn failure(&self) -> Option<JobFailure>; }
   ```

   `JobEvent` keeps 0008 §3's nine variants and its one FIFO; `JobEnd::WorkerDied` keeps
   `backend: BackendId` and `last_entry: Option<EntryPath>`. `update` reads those; no
   realiser does (E5). The shapes of `JobFileFacts`, `JobTimestamp` and `JobFailure` are
   minimal shapes under G3; that they are job-model types is the ruling.
3. **`PromptQuestion::Job` stays "0008's question, verbatim"** (0002 D7), which is now a
   job-model type.
4. **The store's archive edges are named, not hidden** (E3). This record does not make the
   store archive-free and does not pretend to: 0003 A14 rules otherwise.
5. **The gallery is the standing test, with a wire that trips at compile time.**
   `diogenes-kde-gallery` drives its job view through every `JobState`, a progress
   snapshot with `current_entry: Some(..)`, pause, resume and cancel, one prompt of each
   of the three kinds, and an end of each of `Completed`, `Cancelled` and failed
   (`JobEnd::NotStarted` serves), by posting `Message`s it builds itself. It has no edge
   to `diogenes-archive-model`. The day that test needs such an edge, or needs
   `Default::default()` in a field of an archive-model type to compile, the remedy is
   under "Deferred" 1 and is not to add the edge.

### C7. Two intents, one path; whether a person is there is data on the request

```rust
// ---- diogenes-store --------------------------------------------------------------
/// Where a request that is not one of our own windows' actions came from.
/// (0006 D1.3's `OpenOrigin`, renamed: it now rides on both intents. Variants unchanged.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestOrigin { FileManager, OpenPanel, Recents, Restoration, Automation, DragAndDrop }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestAttendance { Attended, Unattended }
impl RequestOrigin      { pub const fn attendance(self) -> RequestAttendance; }   // Automation => Unattended; every other => Attended
impl RequestAttendance  { pub const fn prompt_route(self) -> JobPromptRoute; }    // Attended => Interactive

pub enum Intent { // …
    OpenRequested      { location: DocumentLocation, origin: RequestOrigin },
    OperationRequested { operation: OperationId, document: Option<DocumentId>,
                         arguments: Vec<(ParamId, ParamValue)>, origin: RequestOrigin },
}
```

1. **Which intent** is decided by the entry point, never by a realiser's judgement.
   A protocol the platform defined, carrying locations and none of our parameters, is
   `OpenRequested`: `org.freedesktop.Application.Open` / `GApplication::open`,
   `KDBusService::openRequested`, the `open documents` Apple event and the rest of
   0006 D4 row 1, Windows file activation and a bare path on the command line, recents,
   restoration, a drop. A verb we designed is `OperationRequested`: the D-Bus interface,
   `IDispatch`, sdef verbs, App Intents, a command-line subcommand.
2. **Which origin** is also the entry point's to state. Designed-verb endpoints send
   `Automation`. A command line sends `Automation` unless it says otherwise. A verb the
   plan places in the platform's file manager says `FileManager`, however it is delivered.
3. **Attendance is `origin.attendance()` and nothing else.** Not which variant arrived,
   and not whether the input was `StoreInput::Remote`. It alone decides the
   `JobPromptRoute` of any job the request starts and whether `OpenDisposition::Ask` may
   ask. Unattended with `Ask` resolves to `Browse` and records that it did.
4. **One function.** The store library has one function that admits an open,
   `(location, origin, asked: Option<OpenDisposition>)`, and it is the only caller of the
   disposition policy (0006 D1.3). `OpenRequested` reaches it directly with `asked: None`.
   `OperationRequested` for the app's open operation reaches it from that operation's arm
   of the app's handler, with the origin it arrived with. Test, in `archiver-core`: for
   every `RequestOrigin`, the two intents with the same location and no disposition yield
   equal effects and equal prompts.
5. **0002 D7.5 stands for every origin:** `OperationRequested` raises neither `Gather` nor
   `Consequence`; a missing `Required` parameter is an error naming it. Both prompts are
   keyed by `ActionId` and composed per action by the plans. So a file-manager verb may be
   bound to `OperationRequested` only if its operation is `Benign` and the verb supplies
   every `Required` parameter; one that must ask or confirm is an action and arrives as
   `Intent::ActionInvoked`.

### C8. A platform job facility is a view of store state; its controls dispatch an intent

```rust
// ---- diogenes-job-model ----------------------------------------------------------
/// All a tracker entry, a taskbar button or a notification can ask for. It cannot spell an answer to a prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobControl { Pause, Resume, Cancel }
impl From<JobControl> for JobCommand { /* … */ }

// ---- diogenes-store ----------------------------------------------------------------
Intent::JobControlRequested { job: JobId, control: JobControl }

// src/job_view.rs (E5)
#[derive(Debug, Clone)]
pub struct StoreJobState {
    pub operation: OperationId,               // its `activity` phrase titles the facility (0002 D6.3)
    pub document: Option<DocumentId>,
    pub destination: Option<JobWirePath>,     // 0008 A6
    pub state: JobState,
    pub progress: Option<JobProgressSnapshot>,
    pub control_pending: Option<JobControl>,
    pub ending: Option<StoreJobEnding>,
}
#[derive(Debug, Clone)]
pub enum StoreJobEnding { Completed, Cancelled, Failed(JobFailure) }
```

In `update`, `JobControlRequested`: an unknown job or one with `ending` set yields no
effect and no error (the click was in flight); a pending `Cancel` absorbs every later
control; a control equal to the pending one yields nothing; otherwise set
`control_pending` and return `Effect::CommandJob { job, command: control.into() }`.
`control_pending` clears on the `JobState` that confirms it, or on the end. Every facility
of the job shows the pending control in the same turn. A facility whose callback is on the
UI thread uses `StoreHandle::dispatch`; one whose callback may arrive elsewhere
(`NSProgress.cancellationHandler`) uses `StoreInbox::request` and drops the
`PendingOutcome`. No realiser holds a `JobHandle`. `ending` is built in `update` from
`JobEnd::failure()`. Fields other than `control_pending` are minimal shapes under G3.

0008 §6's sentence is replaced by: the facilities "are views of the job's state in the
store, and forward their cancel, pause and resume affordances as
`Intent::JobControlRequested`".

## Why

**C5 could be decided by reading, so waiting for M3 bought nothing.** The provisional test
was "if the gallery must fabricate archive values, split". 0008 §3 gives
`current_entry: Option<EntryPath>`; 0007 D6 gives `EntryPath` five fields. A gallery that
shows a current-item line builds one; a gallery that passes `None` has not exercised the
feature, and 0004 D7 says what that means. The proposition's own brief expected the wire to
trip at the conflict prompt and proposed a presentation-shaped value as the remedy. Both
sides therefore agree a realiser must be handed presentation, not archive vocabulary. The
remaining question was where that is guaranteed, and M0.2b writes these types next.

**A crate boundary is the only guarantee that holds.** The proposition's guard was that a
realiser can spell only what the store re-exports. That bounds names, not use: a crate
whose single edge is the store reads `current_entry.decoded` and `hazards.len()` of an
archive type it cannot name (reproduced; "What was checked"). Only a type that *contains*
no archive type stops that, and only a crate that cannot depend on the archive data proves
it. One crate is the whole cost while there is no code.

**The line is principled, not guessed.** State, progress, prompts, control and how a job
ended are what any job shows a person; what was asked and which backend answered are what
this domain's requester reads. VISION lists "long-running jobs" among the nouns of the
central definition. The conflict prompt confirms the line from 0008's own semantics: a
conflict is raised after the entry is staged, so both operands are files on disk, and
their facts are filesystem facts. The archive's two-second, zone-less DOS time never has
to reach a toolkit; the engine has already turned it into the staged file's time, once.

**But the opposition's mechanism costs more than it buys.** It splits `JobEvent` in two,
adds a second FIFO that must stay ordered with the first, a wire union, and carries the
archive half through the store as `Box<dyn Any>` with a run-time downcast, all to keep
`diogenes-store` off archive types, while conceding in the same brief that the store keeps
its edge to `diogenes-archive-model` (0003 A14). The erasure collapses a typed channel for
no dependency it removes, and puts a type that is neither `Clone` nor `Serialize` in a
crate whose rule is that every type is both. Realisers never see events: they read store
state. So the event stream stays as 0008 ruled it, and what must be archive-free is what
the store hands a realiser (E4, E5), which the bottom crate makes provable.

**C1 then needs no relocation and no alias.** With a crate below the archive data, 0008's
path types sit under a `job` name, 0007's data types use them as written, and the two
archive facts stay with the archive. The provisional resolution declared `Job…` types in a
crate called archive-model and re-exported them; the owner's rule is that tools show the
declaration.

**C3: the briefs converged on the substance.** Both want one list per build that both
hosts share; the provisional text ("built by whoever hosts it", and the roadmap's "the
composition root registers `rust-zip`") is what neither defends. Given that, owning the
list below the engine makes host-equivalence a property of the build instead of a
convention two callers must keep, keeps `run_job(spec, link)` as 0008 §1.2 wrote it, and
offers `run_job_among` as the real choice with the ruled function as the additive default.
From the proposition: the set holds objects, so a test injects a fake with state through
the front door. From the opposition: a candidate this build does not carry is a row with a
reason, and its refusal is not `Absent`, which would tell a user that an installed
libarchive is missing. The crate is not named `diogenes-backend-set` because 0009 D4.3
makes `diogenes-backend-<id>` mean "the backend whose id is `<id>`".

**C7: the proposition drew its line on the wrong axis.** "Who defined the protocol" is
a correct rule for *which intent* an entry point sends, and its table is adopted for that.
It is not a rule for whether anyone can be asked. 0005 D8.2 delivers file-manager verbs
through the command line; 0002 D2 makes a subcommand the operation id; 0008 runs "automation,
CLI" unattended, where a conflict resolves as `Skip`. A person at Explorer would get files
silently not extracted, on the operations the owner's brief singles out (smart extract,
compress in place). Whether a person is there is meaning, and inferring it from which
variant arrived collapses it. It becomes one field. Point 5 follows from 0002 as written:
`Gather` and `Consequence` carry an `ActionId`, so a request with no action cannot raise
them, and the honest consequence is that a verb which must ask is an action.

**C2, C4, C8** were conceded by the opposition in substance. The shapes are the
proposition's, with a guard on `register_child` against signalling a reused pid, no
re-export in C4 (E1), and `JobControl` so that a taskbar button cannot spell
`JobCommand::Answer`.

## What was checked

Run under `/tmp/claude-0/s/696068242576/scratchpad/litigation/m12-judge/` (cargo 1.97.0,
Linux; the files will not persist). Web sources read 2026-12-25.

- **The literal layout is a cycle.** Adding the reverse edge between two data crates:
  "error: cyclic package dependency: package `amodel v0.0.0` … depends on itself".
- **A re-export or a public field hides use from `cargo metadata`.** In a five-crate
  sketch (`ws/`), a crate whose only dependency is `store` compiles a function returning
  `(p.decoded.clone(), p.hazards.len())` for an archive type two crates away; `cargo
  metadata` shows `realiser -> ['store']`. The opposition's experiment is confirmed; the
  proposition's "the width of the edge is already one file" is true of names only.
- **The bottom crate proves archive-freeness.** Naming an archive type in it:
  E0433, "cannot find module or crate `amodel`".
- **A backend can still test through the engine under C3.** Sketch `dev/`: `backend`
  dev-depends on `engine`, which depends on `backend`. `cargo test -p backend` passes, in an
  integration test and in a unit test that passes the backend as a trait object. I had
  expected this to be an argument for keeping the engine free of backends; it is not one.
- **`KJob::kill`** (kcoreaddons `master`, `src/lib/jobs/kjob.cpp`, lines 123–141): if
  `doKill()` returns true and the job is not finished, `setError(KilledJobError);
  finishJob(verbosity != Quietly); return true`. Both briefs are right: the `KJob` can be
  finished seconds before 0008's cancel ladder ends.
  <https://invent.kde.org/frameworks/kcoreaddons/-/blob/master/src/lib/jobs/kjob.cpp>
- **Plasma's cancel** (kjobwidgets `master`, `src/kuiserverv2jobtracker.cpp`, lines
  178–182): `cancelRequested` → `job->kill(KJob::EmitResult)`; `suspendRequested` →
  `&KJob::suspend`; `resumeRequested` → `&KJob::resume`.
  <https://invent.kde.org/frameworks/kjobwidgets/-/blob/master/src/kuiserverv2jobtracker.cpp>
- **`KIO::RenameDialog`** takes `src`, `dest`, then `sizeSrc`, `sizeDest`, `ctimeSrc`,
  `ctimeDest`, `mtimeSrc`, `mtimeDest`, the last six defaulted.
  <https://invent.kde.org/frameworks/kio/-/blob/master/src/widgets/renamedialog.h>
  **Ark passes only the two URLs** (`kerfuffle/queries.cpp`, `OverwriteQuery::execute`,
  line 88), having built the source as an archive-KIO URL "so we get a proper file
  preview". So on KDE a realiser given `JobFileFacts.path` for a staged file needs no
  size or time at all; the other three platforms have no such dialog and show the facts.
  <https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/queries.cpp>
- **File-manager extraction is attended on KDE.** Ark's Dolphin plugin
  (`app/extractfileitemaction.cpp`, lines 115–132) starts a `BatchExtract`, calls
  `showExtractDialog()` for "Extract to…", and reports `errorString()`.
  <https://invent.kde.org/utilities/ark/-/blob/master/app/extractfileitemaction.cpp>
- **`org.freedesktop.Application`** has `Activate`, `Open(as uris, a{sv})` and
  `ActivateAction(s, av, a{sv})`; "The `Open` method is called when the application is
  started with files"; `ActivateAction` "when Desktop Actions are activated".
  <https://specifications.freedesktop.org/desktop-entry/latest/dbus.html>
  `KDBusService` has the sibling signals `activateRequested`, `openRequested`,
  `activateActionRequested` (kdbusaddons `master`, `src/kdbusservice.h`, lines 280–307).
- **`GNotification` buttons**: "That action must be an application-wide action (starting
  with “app.”)"; a target becomes the action's parameter.
  <https://docs.gtk.org/gio/method.Notification.add_button.html>
- **`NSProgress.cancellationHandler`**: "You can invoke the cancellation handler on any
  queue. If you must do work on a specific queue, dispatch to that queue from within the
  cancellation handler block."
  <https://developer.apple.com/documentation/foundation/progress/cancellationhandler>
- **Passages of the rulings** each brief leans on were read in place and are as quoted:
  0002 D2, D2.3, D6.3, D7.2, D7.5; 0003 D3, D4.5, D8.2, A14; 0004 D5.4, D7; 0005 D8.2;
  0006 D1.3; 0007 D2–D6; 0008 §1–§3, §6, Deferred 1, A2–A7; 0009 D4.3, D4.4,
  "Consequences"; roadmap M0, M2.M, M3.I and its C3 row.

Not checked: anything on a real toolkit; `ditto`'s behaviour (the opposition's scenario B
rests on 0007's rule, which is as quoted, not on a run).

**Corrections to the briefs.**

- *For*: that confining the store's re-exports to one module bounds what a realiser can
  do with archive types. It bounds what a realiser can name.
- *For*: its sketch records `BackendRefusal::Absent` for a candidate the registry lacks.
  0007 D4 gives `Absent` the fields `looked_for` and `error`: a search of the machine.
- *Against*: `KIO::RenameDialog` "wants URLs, sizes and times". The sizes and times are
  optional, and Ark, the cited caller, passes neither.
- *Against*: its `JobDomainReport(Box<dyn JobDomainValue>)` sits in a crate it heads
  "serde + std and nothing else", under 0008 §3's rule that every contract type is
  `Clone + Serialize + Deserialize`. It can be neither.

## What the losing side got right

**The proposition, where it lost (deferring the split; a registry argument; the
"who defined the protocol" axis).**

- A split does not free the *store*. 0003 A14 and 0007 D2, D5 and D6 put `EntryRef`,
  `EntryRecord`, `ArchiveSessionFacts`, the seal and `BackendResolution` in it by ruling.
  This record adds a crate and three allow-listed edges where there was one; if the store
  never sheds those edges, the bottom crate bought protection for realisers only.
- A line drawn before a second real client exists can be wrong. The table above is a
  reading, not a measurement; a type may have to move between `job-model` and `job-proto`.
- An argument states intent in a signature, and a default owned by the engine is one more
  thing a reader must know is there. `run_job_among` exists so that this stays a
  convenience and not a hidden input.
- The engine now compiles every backend of its target, and the floor backends are in the
  closure of every engine test.
- The table of entry points, and the observation that the platform's open protocol exists
  with no automation in the picture at all, are adopted whole.

**The opposition, where it lost (splitting the event stream; erasing the domain half;
no proto above the archive data).**

- With one `JobEvent`, library code in the store that tracks a job's state matches on an
  enum that also has archive variants, and a second app whose jobs are not archive jobs
  cannot use the store's job plumbing without `diogenes-job-proto` in its closure. The
  gallery is allowed that edge here; a real second domain would not want it.
- `store → job-proto` still carries archive vocabulary by name. E5 is a source scan, not a
  proof: it guards two declarations, and a third type handed to realisers later is
  guarded only if someone puts it in that file.
- The gallery's failed job uses `JobEnd::NotStarted` because `JobError` is archive-typed.
  That is a small dodge of the kind the opposition warned about.
- `JobFailure` composed as English strings on the engine side is the opposition's shape,
  adopted; its own alternative keeps that property and is cleaner about where typed errors
  go (`ArchiveJobReport::Failed`).

## Consequences for other areas

**Amendments this forces** (for the consolidation pass to append to each record):

- **0002 D7.5; 0003 A1.** `Intent::OperationRequested` gains `origin: RequestOrigin`.
  "Raises neither `Gather` nor `Consequence`" stands for every origin.
- **0003 D3.** `Intent` gains `JobControlRequested { job, control }` (twelve variants
  with 0002's and 0006's). **D8.2:** a job started by a remote request takes its
  `JobPromptRoute` from the intent's origin, not from having arrived as
  `StoreInput::Remote`. **A15:** the allow-list has three store edges.
- **0004 D5.4.** `doKill`, `doSuspend` and `doResume` dispatch
  `Intent::JobControlRequested`; they forward no `JobCommand`. **D7:** the gallery's edges
  and its job-view test are as C5.5.
- **0006 D1.3.** `OpenOrigin` is `RequestOrigin`; variants unchanged.
- **0007 D2.** The data crate is serde + std + `diogenes-job-model`. **D4:**
  `BackendRefusal::NotInThisBuild { because }`. **D4.7:** "every registered candidate" is
  every row of the `ArchiveCandidateSet`. **D6:** progress samples carry a `JobItemLabel`
  taken from `EntryPath.decoded`; `WorkerDied.last_entry` is still an `EntryPath`.
- **0008 §2.** Rows for `diogenes-job-model` and `diogenes-archive-candidates`; proto
  depends on the two data crates; the engine's "archive backends" is `diogenes-archive`
  and `diogenes-archive-candidates`. **§3:** placements as the table; `current_entry`'s
  type; the prompt operands; `JobControl`; `JobEnd::failure`; `JobStageContext` and
  `JobObserver` move as C2 and C4; `run_job_among` is added. **§6:** the replaced sentence.
- **0009 D4.** Two crates. **D4.3:** the `cfg` rows and the feature live in
  `diogenes-archive-candidates`; `diogenes-job`'s one feature forwards. **D4.4:** E1–E5.

**For M0.**

- **M0.1.** The workspace skeleton is in the tree as of this ruling (every crate with a
  near-empty `lib.rs`; no file yet names a type this record places). Add
  `diogenes-job-model` and `diogenes-archive-candidates` to it with their metadata;
  `layout --check` gains E1–E5 with a test each.
- **M0.2b** owns three crates; its round-trip and "no `Instant`, closure or `Arc`" tests
  cover all three. The archive-model row "placed here by C1" keeps only
  `JobArchiveFingerprint` and `EntryIndependence`.
- **M0.3b** lands `RequestOrigin`, `RequestAttendance`, `Intent::JobControlRequested`,
  `StoreJobState`, `StoreJobEnding`, `src/job.rs`, and a test of the three control rules.
- **M0.3c** lands C2's and C3's listings; "a fake backend in tests" goes in through
  `run_job_among`; `run_job` has its ruled signature.
- **M1.** No composition root registers a backend (the roadmap's C3 row is superseded).
  `linked_archive_candidates()` has `rust-zip` and a `NotInThisBuild` row for every other
  candidate 0007 D1 names, until each lands.

**For other areas.**

- **Realisers (all four).** Job types are named as `diogenes_store::job::…` only. A
  conflict is shown from two `JobFileFacts`; no realiser converts a time zone. A realiser
  whose toolkit dialog can stat a path itself (KDE) passes the path.
- **The engine.** It fills `JobFileFacts` from the staged file and the existing file, and
  `current_entry` from `EntryPath.decoded`. `JobEnd::failure` is the only place failure
  words are composed; the headless CLI and automation use it too.
- **Idiom crates and M4.C's emitters.** A shell verb bound to `OperationRequested` must
  be `Benign` with every `Required` parameter supplied, and states
  `RequestOrigin::FileManager`; any other shell verb is bound to an action.
- **G3.** `ActionContext` needs a way to carry locations handed over by the platform's
  shell, for the actions of C7.5.
- **G6 (the command line).** Whatever is ruled must let a command line state its origin
  and must have a spelling that invokes an action. A bare path is `OpenRequested`.
- **Motion 11.** Whatever the app's handler becomes, it is where `OperationRequested` for
  the open operation calls the store's open-admitting function, and where typed `JobEvent`
  variants the library does not consume are delivered. If Motion 11 moves archive state
  out of the library store, `store → archive-model` is the first allow-listed edge to try
  to delete, then `store → job-proto`.
- **The macOS shell (0008 A7).** The new archive's modification time reaches the realiser
  as document state in the store, not by reading `JobEnd`.

## Deferred / open

1. **Splitting the event stream.** Not done. *Settled by* C5.5's gallery test and by any
   second domain: if either needs an archive-model value to drive a job view, move
   0008 §3's generic variants (`Hosted`, `StateChanged`, `Progress`, `PromptRaised`,
   `PromptWithdrawn`, `Finished`) and a generic outcome into `diogenes-job-model`, and
   make the archive variants a second typed enum in `diogenes-job-proto` (the opposition's
   `ArchiveJobReport`, typed, not erased). *Until then:* one `JobEvent`.
2. **Who composes failure words.** `JobFailure` is English strings from shared engine-side
   code. *Settled by* the translation design (0002 Deferred 3). *Until then:* as ruled.
3. **What KDE's `doKill` returns.** Returning true removes Plasma's entry at once while
   the store still shows `Cancelling`; returning false keeps the entry but reports the kill
   as refused. *Settled by* M2.M's test double of the job-view server, both ways, with what
   Plasma would show written to `docs/research/kde.md`. *Until then:* return true; the
   in-window surface carries `Cancelling` to the end. Either answer is correct at the store.
4. **`register_child` on Windows.** A pid is enough to signal on Unix; on Windows a handle
   or a job object may be needed. *Settled by* the first subprocess delegate
   (`windows-tar-exe`). *Until then:* `pid: u32`.
5. **More origins.** A launcher task or Jump List entry is a person and not a file
   manager. *Settled by* the first plan that places one. *Until then:* six variants.
6. **Whether E5's source scan is enough.** *Settled by* the first review that finds an
   archive type handed to a realiser outside `job_view.rs`. The stronger form is a
   `diogenes-store` split whose realiser-facing half cannot depend on the archive data;
   that is Motion 11's ground, not this record's.

## Revisit if

- The gallery's job-view test cannot be written without an edge to
  `diogenes-archive-model`: do Deferred 1.
- A realiser is found reading a type declared in `diogenes-job-proto` or
  `diogenes-archive-model`, by any route: E4 and E5 are not holding; move the type's
  view-facing part down or strengthen the check.
- More than two types have had to move between `diogenes-job-model` and
  `diogenes-job-proto` after M2: the line was drawn in the wrong place; re-read it with
  the code that exists.
- The two hosts diverge in the equivalence suite on which candidates they know: the set
  has acquired a second builder somewhere; find it and delete it.
- A test or a caller needs a candidate set that `run_job_among` cannot express (per-job
  state in a backend object, for one): the set's shape is wrong, not the signature.
- A person-started request is found running `Unattended`, or a script is found facing a
  dialog: an entry point is stating the wrong origin, or something is inferring attendance
  from the intent's variant again.
- The equality test of C7.4 has to special-case an origin: the two intents are no longer
  one path, and the motion's question ("can the two be one?") should be reopened with
  that case in hand.
- Motion 11 rules a store that is generic over the app's domain: C5's three edges, E5 and
  Deferred 1 should all be re-read against it.

## Amendments

### 2026-12-25: by 0013

Appended after 0013 (the seam reconciliation) was decided. Nothing above this
heading was changed.

1. **"The crates", the edges.** `diogenes-archive-candidates` also depends on
   `diogenes-archive-model`. The list is not complete: any engine-layer crate, and
   `diogenes-job`, may depend on the data crates whose types it names (E1), in the data
   crates' own order. E2 and E3 are unchanged (0013, "The engine's crate edges").
2. **C7.4, the one function** takes an `OperationOrigin`, so the app passes on the origin it
   was given (0013 C10). The policy it calls is ruled: 0013, "The `OpenDisposition` policy".
3. **C7.3, the prompt route** is also inherited by a job started when an unattended job ends
   (0013 C9.3).
4. **C8, `StoreJobEnding::Completed`** is `Completed { entries_left_out: u64 }`, from
   `JobCommitReport::entries_left_out()` (0013 C11). E5's file also declares
   `OperationCompletion`.
5. **C8, `StoreJobState.operation`** is stated by `JobWork.operation` and must be an `AsJob`
   operation (0013 C12.3).
6. **"For other areas", Motion 11: unconsumed `JobEvent` variants "are delivered" to the
   app's handler.** They are not (0013 C13).

### 2026-12-25: by 0014

Appended after 0014 (gaps in the archive and job data) was decided. Numbering continues.

7. **C5.2, "`JobEvent` keeps 0008 §3's nine variants".** It has ten: `BackendProbed`. It is
   still one stream and one FIFO, which is what C5 rules (0014 item 1).
8. **C5.2, "`JobEnd::WorkerDied` keeps `backend: BackendId`".** It has
   `candidate: Option<BackendCandidate>` (0014 item 2).

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

9. **C7, `RequestOrigin`** gains `Clipboard`, which is `Attended`. It is separate from
   `DragAndDrop` because a paste may come long after the copy, and a diagnostic should say
   which it was (0010 D5.4, "Consequences").
10. **C7.1, which intent.** Files dragged or pasted out of a GNOME window are an
    `OperationRequested` for the operation `drag_out` names, with origin `DragAndDrop` or
    `Clipboard`. A drop *into* a window is `OpenRequested`, as ruled here (0010 D5.4).

### 2026-12-25: by 0016

Appended after 0016 (gaps in the archive traits) was decided. Numbering continues.

11. **"The crates", `diogenes-archive`** also declares `BackendAttemptError`;
    **`diogenes-job-engine`** also `DestinationRoot`, `DestinationSlot`, `DestinationError`,
    `DestinationNameClaims` and `destination_link_target` (0016 items 1, 3).
12. **"For M0", M0.3c, "a fake backend in tests goes in through `run_job_among`".** That a job
    runs on one is shown by M1.I (0016 item 8).

### 2026-12-26: by 0027

Appended after 0027 (jobs that outlive their windows) was decided. Nothing above was changed.

13. **C7.** `Intent::QuitRequested` joins the intents that say whether anybody is there: it gains `attendance: RequestAttendance` (0027 item 5).

### 2026-12-26: by 0032

Appended after 0032 (gaps of the job side) was decided. Nothing above was changed.

14. **C5.2 and "For other areas", `incoming`** is what the archive says of the entry, and not what the staged file has: its `modified` is the entry's, or `None`. `path` is the staged file as before
    (0032 item 27). No realiser converts a time zone, as ruled: the engine does, as the list does.

### 2026-12-26: by M2.M

Appended by the package that built KDE's job surface and dialogs. It settles a deferred item.

15. **Deferred 3: `doKill` returns `true`.** Not for looks: with `false`, KDE's own window crashes the app when it is closed by its title bar. Both ways are in `docs/research/kde.md`, "Cancel".

### 2026-12-26: by 0028

Appended after 0028 (answers to a job's question) was decided.

16. **C5.2, `Conflict`** gains `refused: Option<JobRefusedName>`: the name typed last time, and a `JobFailure` that says why there can be no such file. `JobPromptAnswer` gains `KeepBothAs`, with a `JobTypedName`, which is not a
    `JobItemLabel`: a label is for showing and is never fed back, and this is (0028 item 6).

### 2026-12-26: by 0040

17. **C8, "a pending `Cancel` absorbs every later control",** holds until the job's end, also when the job has confirmed the cancel and nothing is pending any more (0040 item 4).

### 2026-12-27: by 0044, as built by M4.J

18. **C7, `Intent::OperationRequested`** has `subject: OperationSubject` in place of `document`: the app, something open, or files. **C7.5, `ActionContext::locations`** are what an action is done to if its operation can be done to files.

### 2026-12-27: by M3.I, the gallery

19. **C5.5 is built, with no edge to `diogenes-archive-model`,** ~~so Deferred 1 was not needed.~~ **Wrong: amendment 21.** How near it was: a job that completes carries a `JobCommitReport`, of whose fields two have archive types. The gallery states `entries_left_out` and leaves the rest to the report's own `Default`; no field of an archive type is written.
20. **What the job view does not test.** The store has no kind of job but `List`, whose `reading` is an `ArchiveReadingChoice`, and `Extract`; and it makes rows of `EntryRecord`s alone. An app without archives can neither state a listing nor give the store a row. The gallery lends by an `Extract` and takes its records from `diogenes_store::testing`. **For litigation:** whether that is to stay so until a second app is wanted ("Revisit if", the last line).

### 2026-12-27: by 0052, and the second reading of M3

Built on the same day by M4.K (0052 "Amendments").

21. **Amendment 19 is corrected: C5.5's wire has tripped.** C5.5 asks whether the test "needs `Default::default()` in a field of an archive-model type to compile". The gallery writes `..JobCommitReport::default()`, which fills `archive` and `own_headers`, and both have types of `diogenes-archive-model`.
    That no field of an archive type is *written* is true, and not what C5.5 asks. `own_headers` came only after this record, with `6829fb1` on 2026-12-26, which is the case the wire is there for. (Reader A; `crates/diogenes-kde-gallery/src/played_job.rs`, `crates/diogenes-job-proto/src/outcome.rs`.)
22. **What replaces it (0052 sections 1, 2 and 4).** The half of Deferred 1 that is about the outcome is done: `JobEnd`, `JobOutcome` and a `JobCommitReport` of four numbers move to `diogenes-job-model`, and what an archive's job learnt stands beside the end in an `ArchiveJobReport`. The event stream, the other half, waits for an app without archives that is to ship.
    C5.5's last sentence then reads: "The day that test needs an edge to `diogenes-archive-model`, or a third name of `diogenes-job-proto`, or has to fill a field whose type is an archive's, by whatever spelling, the remedy is what is left of 'Deferred' 1."
23. **Amendment 20's question is answered: not now.** The store takes no rows and no work of an app's own until a collection is wanted whose rows are no archive's entries (0052 section 3, Deferred 2).

### 2026-12-27: by 0060 (not built: roadmap M8.Both-f and M8.Both-g)

24. **Deferred 2, who composes failure words,** is settled but for the catalogue, which is 0002 Deferred 3: whoever knows what happened writes the sentence, and it crosses as a text with typed values. **C5.2,** composed once, stands but for the values, which whoever shows it puts into words. The old text stands as history.
