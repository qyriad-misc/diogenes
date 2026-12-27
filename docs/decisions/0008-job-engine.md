# Decision 0008: Job engine — blocking thread pipelines, hosted in a supervised worker process per job, behind a data-only contract

## Status

Decided 2026-12-24; litigated (briefs: `briefs/08-for.md`, `briefs/08-against.md`).
Outcome: **synthesis**. The proposition's execution model is adopted (neither
side defended an async runtime); the opposition's container and contract shape
are adopted; the proposition's brief supplies most of the contract's content.

No earlier ruling existed, so nothing is contradicted. Motions 03, 07 and 09
are unruled; what this decision requires of them is under "Consequences".

## Decision

### 1. Execution model

1. **Threads and blocking I/O. No async runtime in the core's contract.** A job
   is an explicit state machine driving named OS threads
   (`job-<id>/control`, `/sampler`, `/read`, `/decode`, `/write-<n>`,
   `/close-<n>`). An event-loop-shaped backend (KIO, GIO, a D-Bus service) is
   adapted *behind a blocking stage* and owns its loop on its own thread; that
   is an edge, not the contract.
2. **The engine is one function**, `run_job(spec, link) -> JobOutcome`, which
   knows nothing about where it runs.
3. **The default venue is one supervised worker process per job**
   (`diogenes-job`, no GUI toolkit linked). The same `run_job` also runs on a
   thread in the app (`InProcessJobHost`). Both hosts are built in the first
   milestone and both are run against the same transcripts in CI
   ("host-equivalence": same `JobSpec` and fixture ⇒ same discrete-event
   sequence).
4. **Everything that reads archive bytes or touches a destination is a job**:
   `List`, `Extract`, `Add`, `Delete`, `Test`. Preview and open-in-place are
   `Extract` jobs to a temporary destination. The UI process parses no archive
   bytes by default.
5. **Isolation is a recorded, overridable choice**, not a constant:

   ```rust
   pub enum JobIsolation { WorkerProcess, InProcess }
   pub enum JobIsolationReason {
       DefaultPolicy, CallerOverride,
       WorkerUnavailable { error: JobStartError },      // loud fallback, see below
       PlatformRule { rule: String },                   // e.g. "macos-app-sandbox-no-grant-handoff"
   }
   ```

   Default `WorkerProcess` on all four platforms. `JobSpec.isolation:
   Option<JobIsolation>` overrides per job; `JobHostConfig.isolation_policy`
   overrides per app. If the worker cannot be started, the host's
   `on_worker_unavailable` policy applies: default `InProcessWithDiagnostic`
   (the job runs in-process and a `JobDiagnostic` says so and why);
   alternative `Refuse`. The chosen isolation and reason are always the first
   discrete event (`JobEvent::Hosted`).

### 2. Crates and dependency rules

Names are provisional on motion 09; the dependency rules are not.

| Crate | Contains | May depend on |
|---|---|---|
| `diogenes-job-proto` | every type that crosses the boundary | `serde`, std. No I/O, no threads. |
| `diogenes-job-engine` | `run_job`, pipeline, planner, commit primitives, `JobStageContext` | proto, archive backends. No toolkit, no host. |
| `diogenes-job-host` | `JobHost`, `WorkerProcessJobHost`, `InProcessJobHost`, `JobStagingJournal` | proto; engine only for `InProcessJobHost`. No toolkit. |
| `diogenes-job` (bin) | worker `main`; also the headless/CI entry point | proto, engine. No GUI toolkit. |

Wire: child stdin (commands) / stdout (events), frames of `u32` LE length +
`postcard` (1.2.0) body, 16 MiB frame cap, first frame each way a
`JobHello { build_id }`; mismatched build ⇒ `JobStartError::BuildMismatch`.
There is no protocol versioning: the worker ships with the app. The worker's
stderr is captured; its last 64 lines travel in `JobEnd::WorkerDied`. For
headless use the same binary accepts `--spec-json <file> --events json-lines`
(serde gives both encodings; the JSON form is for people, scripts and remote
verification on machines the agents cannot see).

### 3. The contract (all `Debug + Clone + Serialize + Deserialize`; no closures, no `Arc`, no `Instant`)

```rust
// ---- diogenes-job-proto ---------------------------------------------------
pub struct JobId(pub u128);                 // random; unique across app instances
pub struct JobPromptId(pub u64);

/// Lossless on every platform; never a lossy String.
pub struct JobWirePath { pub os: JobWireOsString, pub access_grant: Option<JobAccessGrant> }
pub enum   JobWireOsString { Unix(Vec<u8>), Windows(Vec<u16>) }
pub struct JobAccessGrant(pub Vec<u8>);     // opaque platform token (macOS bookmark data); None elsewhere

pub struct JobSpec {
    pub id: JobId,
    pub kind: JobKind,                       // List | Extract | Add | Delete | Test, each with its payload:
                                             //   archive: JobWirePath, fingerprint: JobArchiveFingerprint,
                                             //   selection as DATA (entry ids / glob set), destination
    pub backend: BackendChoice,              // motion 07's planner output, with its reasons
    pub plan_overrides: JobPlanOverrides,    // every JobExecutionPlan field as Option<_>
    pub staging: JobStagingPlan,             // staging directory path(s); named and journalled by the host BEFORE start
    pub conflicts: JobConflictPolicy,        // Ask | Skip | Overwrite | KeepBoth
    pub prompts: JobPromptRoute,             // Interactive | Unattended
    pub isolation: Option<JobIsolation>,
    pub on_supervisor_loss: JobOnSupervisorLoss,   // AbortAndClean (v1: the only implemented value) | FinishHeadless
    pub tuning: JobTuning,                   // progress_cadence 100 ms, stall_after 5 s, cancel_grace 3 s,
                                             // max_staged_uncommitted { bytes: 256 MiB, entries: 10_000 }
}
/// size + mtime + (for zip) central-directory offset/len. A worker that finds a different
/// archive than the one listed fails with JobError::ArchiveChangedSinceListed, never guesses.
pub struct JobArchiveFingerprint { /* … */ }

pub enum JobCommand { Pause, Resume, Cancel, Answer { prompt: JobPromptId, answer: JobPromptAnswer } }

pub enum JobEvent {
    Hosted { isolation: JobIsolation, reason: JobIsolationReason },       // from the host
    Planned { backend: BackendId, plan: JobExecutionPlan },               // why this shape: inspectable
    StateChanged(JobState),
    Progress(JobProgressSnapshot),                                        // the ONLY lossy variant
    PromptRaised(JobPrompt), PromptWithdrawn(JobPromptId),
    Diagnostic(JobDiagnostic),                                            // fallbacks, degraded guarantees, skipped entries
    Entries(JobEntryBatch),                                               // List: <= 4096 entries or 50 ms per batch
    Finished(JobOutcome),
}

pub enum JobState {
    Queued { reason: JobQueueReason }, Planning, Running,
    Paused { by: JobPauseOrigin },
    AwaitingDecision { prompts: Vec<JobPromptId> },
    Stalled { site: JobSyscallSite, stalled_for: Duration },   // e.g. Write on /mnt/nas/…
    Cancelling, Committing, CleaningUp,
}

pub struct JobProgressSnapshot {
    pub bytes: JobAmount,                    // uncompressed payload bytes (written on extract, consumed on add)
    pub entries: JobAmount,                  // entries whose processing has ended (committed, skipped or failed)
    pub current_entry: Option<EntryPath>,    // a sample, not a log
    pub bytes_per_second: Option<u64>,       // engine-smoothed; time-remaining is the realiser's idiom
}
pub struct JobAmount { pub done: u64, pub total: JobTotal }
pub enum   JobTotal  { Known(u64), AtLeast(u64), Unknown }

/// What the engine says about itself.
pub enum JobOutcome {
    Completed { committed: JobCommitReport, diagnostics: Vec<JobDiagnostic> },
    Cancelled { committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
    Failed    { error: JobError, committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
}
/// What the host concludes: a superset of what any worker can say.
pub enum JobEnd {
    Reported(JobOutcome),
    NotStarted { error: JobStartError },
    WorkerDied { exit: JobWorkerExit, backend: BackendId, last_entry: Option<EntryPath>, stderr_tail: String },
    Killed { waited: Duration, why: JobKillReason, staging_left: Option<JobStagingDebt> },
}

// ---- diogenes-job-engine --------------------------------------------------
pub trait JobLink: Debug {                   // the engine's only view of its venue
    fn emit(&mut self, event: JobEvent);
    fn poll(&mut self) -> Option<JobCommand>;
}
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink) -> JobOutcome;

impl JobStageContext {                       // the only way a stage talks to the engine; stages share no locks with it
    pub fn checkpoint(&self) -> Result<(), JobCancelled>;   // between chunks (<= 1 MiB) or entries; blocks while paused
    pub fn add_bytes(&self, n: u64);  pub fn add_entry(&self);          // atomics; no message, no allocation
    pub fn entering(&self, site: JobSyscallSite) -> JobSyscallGuard<'_>; // marks a call that may never return
    pub fn ask(&self, q: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled>;
    pub fn note(&self, d: JobDiagnostic);
}

// ---- diogenes-job-host ----------------------------------------------------
pub trait JobHost: Debug + Send + Sync {
    /// Performs NO I/O on the calling thread (the journal may live on a slow home). Failures arrive as JobEnd::NotStarted.
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle;
}
pub trait JobObserver: Debug + Send + Sync {         // called via the realiser's UiWaker (motion 03)
    fn progress(&self, snap: &JobProgressSnapshot);  // latest-wins: at most one wake pending, never a queue
    fn event(&self, event: &JobEvent);               // FIFO, never coalesced, never dropped
    fn ended(&self, end: &JobEnd);                   // exactly once, last
}
impl JobHandle {
    pub fn id(&self) -> JobId;
    pub fn progress(&self) -> JobProgressSnapshot;   // pull: always the latest
    pub fn pause(&self);  pub fn resume(&self);  pub fn cancel(&self);
    pub fn answer(&self, prompt: JobPromptId, answer: JobPromptAnswer);
    pub fn wait(&self) -> JobEnd;                    // blocking: CLI, automation verbs, tests. Never on the UI thread.
}
```

**Progress.** Workers bump atomics. The engine's sampler emits a snapshot at
most once per `progress_cadence` and only if something changed; one final
snapshot always precedes `Finished`. Bytes *and* entries, always both.

**Pause** is cooperative only (`checkpoint` blocks). The host never suspends a
process that holds file handles.

**Cancel ladder** (each rung is recorded in the outcome):
1. Token: `checkpoint()` returns `Err` — normally sufficient, within one chunk
   or entry.
2. Windows only, at `cancel_grace / 2`: the engine's watchdog calls
   `CancelSynchronousIo` on each thread still inside a `JobSyscallGuard`.
3. At `cancel_grace`: remaining threads are listed as `JobAbandonedWorker
   { thread, site, for_ }`; the engine reports `Cancelled { abandoned, .. }`.
   In a worker process it then exits without joining them.
4. Host: if the worker process is still alive 2 s after rung 3 was due, kill
   it (`SIGKILL` / `TerminateProcess`) ⇒ `JobEnd::Killed`.
5. Host removes the job's staging directory on a host thread (never the UI
   thread; the volume may be the thing that is dead). If that does not finish,
   `staging_left: Some(JobStagingDebt)` names the path; the journal keeps it.

In `InProcess` isolation rung 4 does not exist: abandoned threads leak until
their syscall returns, are capped at 4 per device (a further job to that
device is refused with a message naming the stuck one), and are reported.

**Stall.** A job in which no worker has progressed for `stall_after` and at
least one is inside a `JobSyscallGuard` enters `Stalled { site, .. }`. The
engine invents no timeout of its own: if the device comes back, the job
resumes.

**Prompts** are typed questions (`Conflict { existing, incoming }`,
`Password { for_entry, attempt }`, `EntryFailed { error }`), answered with a
choice and a scope (`ThisOne | AllOfThisKind`). The password type has a
redacting hand-written `Debug`.
- A conflict gates the *commit* of an entry, not its extraction: the entry is
  staged, the no-replace commit fails with "exists", the worker raises the
  prompt and moves on. Later conflicts queue behind the same prompt.
- Only when staged-but-uncommitted data exceeds `max_staged_uncommitted` does
  the job park (`AwaitingDecision`). Other jobs never notice.
- A password gates decoding: independent-entry formats defer the affected
  entries; sequential formats park.
- `JobPromptRoute::Unattended` (automation, CLI): `Ask` resolves as `Skip`
  with a `JobDiagnostic`; a needed password fails those entries with
  `PasswordRequired`. A script never hangs on a dialog nobody can see.
- A dismissed prompt is the least destructive answer: skip.

**Host scheduling.** At most 4 jobs run at once; at most 1 per destination
device whose seek penalty is `Yes` or `Unknown`; the rest are
`Queued { reason }`. Both numbers live in `JobHostConfig`.

### 4. Many-small versus one-huge

The plan is data with reasons, computed by the engine in `Planning` (device
probes are blocking I/O and so do not belong in the UI process), reported in
`JobEvent::Planned`, every field overridable through `JobPlanOverrides`:

```rust
pub struct JobExecutionPlan {
    pub shape: JobPipelineShape,     // PerEntryFanOut { workers, closers } | SequentialDecode { writers }
    pub stream_threshold: u64,       // entries at least this large use the stream lane; default 64 MiB
    pub chunk: u32, pub depth: u32,  // 1 MiB x 8: memory per stream lane is flat at 8 MiB
    pub commit: JobCommitUnit,       // StagedRoot | PerFile | WholeArchive | InPlaceBestEffort
    pub durability: JobDurability,   // None | SyncOnCommit | SyncEveryFile
    pub reasons: Vec<JobPlanReason>, // "2 writers: destination seek penalty unknown"
}
pub trait JobExecutionPlanner: Debug { fn plan(&self, facts: &JobPlanFacts) -> JobExecutionPlan; }
// JobPlanFacts: format EntryIndependence (Independent | SolidBlocks | Sequential), entry-size
// histogram, JobDeviceFacts for source and destination (seek_penalty / remote / atomic_no_replace:
// each Yes | No | Unknown).
```

| | Rule (initial defaults; to be measured, see Deferred) |
|---|---|
| Independent entries (zip), extract | `PerEntryFanOut`: each worker owns its own archive handle and takes an entry end to end (decode, write staged, close, commit). |
| Workers `W` from the destination | seek penalty `Yes` → 1, in archive-offset order; remote → 4; `Unknown` → 2; local without seek penalty → `min(cores, 8)`. |
| Close pool | Windows: `2 × W` threads that only close handles (that is where scanner latency lands); elsewhere close inline. |
| Entry ≥ `stream_threshold` | Stream lane: read → decode+CRC → write on three threads joined by bounded channels of pooled chunks; one lane at a time per job; space reserved up front where the OS can do it without zero-filling, so `ENOSPC` arrives in second 1. `checkpoint` per chunk. |
| Solid / sequential formats | `SequentialDecode`: one decoder in archive order → bounded channel → `min(W, 4)` writers. |
| Directories | Skeleton created once, up front, sorted, by one thread, directly under final names. On cancel the engine removes those it created that are still empty. |
| Add | `min(cores, 8)` reader/compressor threads (capped by the *source* device rule above) → **one** archive writer, entries written in spec order through a bounded reorder window so output is deterministic. Always `WholeArchive`. |

### 5. Crash safety: what is promised

Staging has one shape. For each job and each destination directory the host
names **one staging directory**, a sibling on the same volume:
`<destination>/.diogenes-staging-<job-id-hex>` (plus `FILE_ATTRIBUTE_HIDDEN`
on Windows). Every partial byte the job writes lives inside it, mirroring
relative paths. The commit unit decides how content leaves it:

| `JobCommitUnit` | When | Commit |
|---|---|---|
| `StagedRoot` | job creates one new top-level folder | one no-replace rename of the staged root; cancel = delete the staging directory |
| `PerFile` | merging into an existing tree | one no-replace rename per file out of staging |
| `WholeArchive` | add / delete / update | replace-rename of the staged archive over the original |
| `InPlaceBestEffort` | staging impossible (see G4) | write under final names; **G1 does not hold**; says so |

- **G1 Name atomicity.** At every instant, including a crash of the worker,
  the app or the machine, a final name is absent, or the old thing, or the
  complete new thing.
- **G2 Debris is findable and has an owner.** Before a worker exists the host
  writes `<state-dir>/jobs/<job-id>.journal` (staging paths, worker pid,
  build id) and holds an OS advisory lock on it while it lives. Worker dies ⇒
  host cleans now. Host dies ⇒ worker sees EOF on its control pipe, cancels,
  removes its staging, exits. Both die ⇒ at next launch any instance sweeps
  journals whose lock is free, off the UI thread, and *reports* what it
  removed or could not. An automation verb lists and clears debris.
- **G3 Durability is a separate, stated level.** Default `None` for
  extraction. `SyncOnCommit` whenever an existing archive is replaced: flush
  the staged file (`F_FULLFSYNC` on macOS, `FlushFileBuffers` on Windows,
  `fsync` elsewhere), rename, then sync the directory on Unix.
- **G4 Degradation is loud.** If the destination cannot do an atomic
  no-replace rename, or staging would cross volumes, the plan says so in
  `reasons` and a `JobDiagnostic`; never silently.
- **Not promised:** power-loss durability beyond the stated level; removal of
  debris on a volume that is unreachable (it becomes a `JobStagingDebt`); and
  that the worker is a *security* boundary (it runs with the user's full
  privilege; it contains crashes and hangs, not exploits).

Commit primitives live in one engine module, not in `std::fs::rename`:
- *no-replace:* Linux `renameat2(RENAME_NOREPLACE)`; on `EINVAL` (the
  filesystem lacks the flag — NFS is not among those listed as supporting it)
  fall back to `link` + `unlink`; if that is also refused, degrade per G4.
  macOS `renamex_np(RENAME_EXCL)`. Windows `MoveFileExW` without
  `MOVEFILE_REPLACE_EXISTING`.
- *replace an archive:* `rename` on Unix. Windows `ReplaceFileW` (keeps the
  original's creation time, DACLs, named streams); on failure, the documented
  `ERROR_UNABLE_TO_MOVE_REPLACEMENT*` states are mapped to distinct
  `JobError`s that say which name now holds which file.

### 6. Platform job facilities are views

`NSProgress`, a shim `KJob` registered with `KUiServerV2JobTracker`,
`ITaskbarList3`, the GNOME in-window progress bar and `GNotification` are
attached by the realisers to a `JobHandle` and forward their cancel/pause
affordances to it. None of them executes anything. Each realiser holds a
sleep inhibitor while any job is `Running`.

## Why

**Both briefs agree on the execution model, and they are right.** Archive work
bottoms out in blocking calls; the format crates are `Read + Seek`; a runtime
adds a second cancellation model without removing the first; and the core
must not bring a fifth event loop to four toolkits. That part of the motion
was effectively uncontested.

**The live dispute was the container, and the deciding fact is which choice
is cheap to reverse.** With a data-only contract and both hosts built, the
default venue is one line of policy per platform. A contract that has grown a
closure, an `Arc<Mutex<_>>` shared with the UI, or a staging scheme only the
engine knows, cannot be given a process boundary later without rewriting its
callers. So the contract is ruled in the opposition's shape now. The
proposition's own brief concedes the point of principle ("isolation is a
venue, not a concurrency model"; "`JobHandle`/`JobEvent` are
venue-agnostic") but its sketch was not yet venue-agnostic: observers as
trait objects were the only delivery path, `JobState` carried an `Instant`,
and the plan was computed by a trait object the caller holds.

**Why the default is the worker process and not merely "possible later":**

- *The dead mount.* On Linux the only thing that releases a thread in a hard
  NFS wait is a fatal signal, which is process-wide. In-process, "cancel"
  means "leak, and say so". In a worker, it means the job is actually gone.
- *The parser.* An infallible allocation or a stack overflow in a job thread
  takes the whole process down through `catch_unwind` (reproduced), and one
  process owns every window on GNOME and macOS. The specific `zip` advisory is
  fixed in what we would ship, but the class is not, and motion 07
  contemplates C/C++ platform backends.
- *One boundary instead of two.* If motion 07 isolates platform backends, a
  per-backend helper either pipes 50 GB of payload to the app or becomes a
  second job engine with its own progress, cancel and prompt paths. Cutting
  at the job means no payload byte ever crosses.
- *There is always a survivor who knows what to delete,* because the staging
  name is fixed before the worker exists.
- *It helps the part of this project that is hardest to verify.* A
  toolkit-free binary that speaks a framed protocol can be driven on macOS
  and Windows in CI and its transcript compared with Linux's, by agents who
  cannot see those desktops.

**Why this does not weaken the experiment.** The engine is shared either way;
the process boundary uses only `std::process` and pipes. The costs fall on
packaging (motion 09) and are mechanical. Where a platform makes the worker
unworkable, the fallback is the same engine in-process, recorded — the
owner's "a default is not a ceiling" applied to the venue.

**What is taken from the proposition's brief,** because it is better than
what the opposition offered: two outbound channels with different loss
semantics; `Stalled` with a named syscall site; abandonment as a reported
outcome rather than a euphemism; the commit unit chosen per job; durability
as its own level; conflict prompts that gate commit rather than extraction;
the plan as inspectable data with reasons; dedicated commit primitives.

## What was checked

Experiments (Linux 6.18, rustc 1.97.0, std only; scratch files under
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m08-judge/`, which will
not persist):

- Rebuilt and reran the opposition's experiment. In-process: a
  `Vec::with_capacity(1 << 46)` under `ulimit -v`, and a stack overflow, each
  inside `catch_unwind` on a spawned thread, end the whole process with
  SIGABRT. The same faults in a child leave the parent running. Spawn + exit +
  wait: median 1.6 ms, p95 1.9 ms. 500 000 length-prefixed 100-byte records
  over a pipe: 32 ms. Kill of a hung worker plus staging removal: 1.0 ms. A
  worker whose parent `abort()`ed saw stdin EOF and removed its own staging.
  All as the brief reports.
- The proposition's experiment file no longer exists: both briefs cite
  `…/litigation/m08/exp.rs`, and the file there is the opposition's. I wrote
  an independent reproduction (`judge_exp.rs`): a thread blocked in `open(2)`
  on a reader-less FIFO was declared abandoned at 300 ms; 4 workers over
  500 000 simulated entries with a 10 Hz sampler delivered 15 snapshots in
  1.43 s; the process exited 0 with the blocked thread never joined. The
  mechanism holds; the brief's exact figure (4 snapshots in 0.31 s) could not
  be rechecked.

Sources read on 2026-12-24:

- `zip` advisory GHSA-q7v9-x93c-xqv3: real; affects `>= 1.3.0, < 9.0.0`,
  patched in 9.0.0; "A 112-byte archive terminates the extracting process
  with `SIGABRT`"; not caught by `catch_unwind`.
  <https://github.com/advisories/GHSA-q7v9-x93c-xqv3>. Current `zip` is
  9.10.1 (crates.io API), so the shipped floor is not affected by this one.
- `zip` 9.10.1 has `par_extract_with_reader_factory` (rayon feature; a reader
  per worker) and no async API.
  <https://docs.rs/zip/latest/zip/read/struct.ZipArchive.html>
- tokio 1.55.0: "tasks spawned using `spawn_blocking` cannot be aborted";
  shutdown "will wait indefinitely" for started ones.
  <https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html>. Tutorial,
  "When not to use Tokio": "Reading a lot of files … no advantage here
  compared to an ordinary threadpool." <https://tokio.rs/tokio/tutorial>
- Windows: "any write operation to a file that extends its length will be
  synchronous" (also NTFS compression and encryption).
  <https://learn.microsoft.com/en-us/troubleshoot/windows/win32/asynchronous-disk-io-synchronous>
- `CancelSynchronousIo`: per-thread, needs `THREAD_TERMINATE`; "Most types of
  operations can be canceled immediately; other operations can continue
  toward completion"; the call may complete normally, with
  `ERROR_OPERATION_ABORTED`, or with another error.
  <https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelsynchronousio>
- `TerminateProcess`: "requests cancellation of all pending I/O. The
  terminated process cannot exit until all pending I/O has been completed or
  canceled"; asynchronous.
  <https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess>
- `ReplaceFileW`: preserves creation time, short name, object identifier,
  DACLs, encryption, compression, named streams; all three files must be on
  one volume; `REPLACEFILE_WRITE_THROUGH` "is not supported"; three distinct
  partial-failure codes.
  <https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew>
- NFS: `hard` is the default, "NFS requests are retried indefinitely"; `intr`
  "is ignored after kernel 2.6.25" <https://man7.org/linux/man-pages/man5/nfs.5.html>;
  older text "Only SIGKILL can interrupt a pending NFS operation on these
  kernels" <https://linux.die.net/man/5/nfs>; TASK_KILLABLE "fatal signals
  will interrupt the sleep", merged in 2.6.25 <https://lwn.net/Articles/288056/>.
  Not tested on a real dead mount.
- `renameat2`: "`RENAME_NOREPLACE` requires support from the underlying
  filesystem"; `EINVAL` otherwise; the list of supporting filesystems does not
  include NFS; `EXDEV` across mounts.
  <https://man7.org/linux/man-pages/man2/rename.2.html>
- Ark `kerfuffle/jobs.cpp` (master): `class Job::Private : public QThread`;
  `setCapabilities(KJob::Killable)`; `doKill()` requests interruption, waits
  1000 ms, ignores the result and returns `true`.
  <https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/jobs.cpp>
- Nautilus `src/nautilus-file-operations.c` (main; fetched from the GitHub
  mirror, 8112 lines): `g_task_run_in_thread (task, extract_task_thread_func)`
  at line 7706, `compress_task_thread_func` at 8111, `inhibit_power_manager`
  before each, `autoar_extractor_new` / `autoar_compressor_new` inside.
  <https://github.com/GNOME/nautilus/blob/main/src/nautilus-file-operations.c>
- 7-Zip `CompressCall.cpp`: `#define k7zGui "7zG.exe"`; `Call7zGui` creates
  that process for add, extract, test, hash and benchmark.
  <https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/Common/CompressCall.cpp>
- KIO: 5000 × 4 KB files, `cp -r` 81 ms, KIO 6.28.0 1616 ms, 6.29-dev 396 ms
  (in-memory transport replacing the socketpair for in-process workers),
  + batch-copy 88 ms (under review, not released). `file` worker in-process
  since Frameworks 5.95; "other protocols stay out-of-process for robustness".
  <https://blogs.kde.org/2026/07/28/making-kio-copy-many-files-fast/>
- Chromium Rule of 2: "Pick no more than 2 of" untrustworthy inputs, unsafe
  implementation language, high privilege; lists Rust as memory-safe; names a
  *sandboxed* utility process (Safe Browsing's ZIP analyzer) as the remedy.
  <https://chromium.googlesource.com/chromium/src/+/main/docs/security/rule-of-2.md>
- **macOS App Sandbox.** A child "always inherits its sandbox from the
  parent"; the helper needs exactly `app-sandbox` + `inherit`
  <https://developer.apple.com/forums/thread/706390>. Apple's entitlement
  reference: inheritance gives the child "*only* the static rights defined in
  the main app's entitlements file, *not* any rights added to your sandbox
  after launch (such as PowerBox access to files) … you must either pass the
  data to the helper or pass a bookmark to the child process"
  <https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html>,
  quoted by Apple DTS as the explanation for a helper that could not open a
  dropped file <https://developer.apple.com/forums/thread/111125>. Archived
  documentation; not tested on a current macOS.
- macOS bundle layout: "help app, helper tool" → `Contents/MacOS/` or
  `Contents/Helpers/`.
  <https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle>
- `postcard` 1.2.0, updated 2026-12-13 (crates.io API). `bincode` is
  unmaintained (RUSTSEC-2025-0141), which is why it was not chosen.

Corrections to the briefs:

1. *Against*, on the macOS sandbox, hoped that "per-job spawning happens
   after the grant" would carry an open-panel grant into the child, and
   flagged it as unverified. Apple's documentation says it does not: the
   child gets static rights only. This is the largest fact against the
   opposition's own side and is why `JobWirePath` carries an access grant and
   why sandboxed macOS starts in-process (see Deferred).
2. *Against* invokes the Rule of 2 against the native-Rust floor. By that
   rule's own terms Rust is the memory-safe leg, so the floor already passes;
   and the remedy the rule names is a *sandboxed* process, which the proposed
   worker is not. The rule supports isolating C/C++ platform backends and
   supports a later sandbox; what the worker buys today is availability.
3. *Against* describes the 88 ms KIO result as "the fix"; it is a change under
   review. The released improvement (1616 → 396 ms) came from removing
   serialisation over a socket for an in-process worker, which is evidence
   about per-item boundary cost that the brief reports fairly but should be
   read as such.
4. *For* says the stuck-syscall case "is not solved by any runtime's
   cancellation" and offers abandonment on all platforms. On Windows the OS
   provides per-thread cancellation (`CancelSynchronousIo`); the opposition
   caught this. It is rung 2 of the ladder.
5. *For*'s experiment cannot be rerun from the path cited (overwritten by the
   other advocate's file). Reproduced independently, above.
6. *For* cites man7 `nfs(5)` for what interrupts a hard mount; that page says
   only that `intr` is ignored. The claim itself is right, on the LWN and
   older man-page text.

## What the losing side got right

The proposition did not lose its model; it lost the default venue and the
shape of the handle. Its strongest points, to be revisited first if this
goes badly:

- **"Isolation is a venue, not a concurrency model."** True, and this ruling
  depends on it: if the two hosts ever stop being interchangeable, the
  in-process one is the one that matches Ark and Nautilus, which both ship
  threads behind their platform job objects.
- **A helper binary is a cost paid four times,** twice on platforms the
  agents cannot see: nested signing on macOS, sandbox entitlements, MSIX
  layout, console-window suppression on Windows. The proposition would have
  had none of it on day one.
- **Kill is not magic.** A local-disk uninterruptible wait ignores SIGKILL
  until the I/O returns, and a terminated Windows process "cannot exit until
  all pending I/O has been completed or canceled". For those waits the
  process model's only gain is that the stuck thing is not the app.
- **Every job re-opens and re-parses its archive.** In-process, an open
  document could keep its index warm; here a double-click on one entry in a
  500 000-entry archive pays spawn plus a central-directory parse.
- **Debuggability and intent.** One process, named threads, a state you can
  read in a debugger. Two processes is harder, and
  `InProcessJobHost` exists partly because of that.
- **KDE moved its local-file worker in-process for speed.** A boundary crossed
  per item is ruinous; this design survives only as long as traffic stays
  independent of entry count.

The opposition's point that did not carry: that the proposition "never
mentions" a journal. The motion did not; the proposition's brief did.

## Consequences for other areas

- **Motion 03 (state and data flow).** The realiser's single "run this on the
  UI thread" waker is the only thing the job host needs from a toolkit. Job
  progress is pushed small state with latest-wins delivery; discrete job
  events are messages. An archive's listing reaches the store as
  `JobEntryBatch`es from a `List` job, so the store builds its row snapshot
  from data it is handed, off the UI thread. `JobHandle::wait` is forbidden
  on the UI thread.
- **Motion 07 (backends).** Backend traits are blocking. Backends execute
  inside `run_job`, therefore inside the worker by default: isolation of
  platform backends is provided **at job granularity by the job host**, and
  motion 07 must not add a second, per-backend helper protocol that carries
  payload. Entry metadata, entry identity, entry selection (including
  predicates) and `BackendChoice` must be `serde` data, and entry identity
  must survive re-opening an unchanged archive. `JobEnd::WorkerDied
  { backend, .. }` is an input to backend health. Self-tests that load
  non-Rust code run under the job host, not in the UI process.
- **Motion 09 (build and layout).** One more binary per platform closure,
  with no GUI toolkit linked (non-GUI platform libraries such as QtCore/KIO
  core, GLib/GIO, Foundation are allowed). Placement: macOS
  `Contents/Helpers/diogenes-job`, signed inside-out before the app; Windows
  beside the `.exe` (inside the package if packaged); Linux
  `libexecdir`. The host resolves it relative to the running executable, with
  `DIOGENES_JOB_WORKER` as a development override. The Windows host spawns
  with `CREATE_NO_WINDOW`. `xtask` test targets must run the host-equivalence
  suite on every platform it can reach, including under Wine.
- **Motions 04 / 05 / 06 and the GNOME realiser.** Platform job facilities are
  views (§6). What happens when the user quits with jobs running is a
  per-platform idiom decision made there; the engine's answer to supervisor
  loss is abort-and-clean. How `Stalled`, `WorkerDied` and debris reports are
  shown is idiom too, but they must be shown.
- **Motion 02 (vocabulary).** "Job" and "prompt" are nouns of the central
  definition; prompts are questions, not dialogs. Automation surfaces expose
  jobs as objects backed by this contract and supply `JobConflictPolicy` and
  `JobPromptRoute::Unattended` up front.
- **macOS distribution.** If the app is sandboxed, every path in a `JobSpec`
  must carry bookmark data in `access_grant`, and the worker must resolve it
  through Foundation before touching the path.

## Deferred / open

1. **macOS App Sandbox hand-off.** Settled by: on a real Mac, a sandboxed
   build whose worker (`app-sandbox` + `inherit`) receives a bookmark in
   `access_grant`, resolves it, and extracts into a folder chosen in an open
   panel; result recorded in `docs/research/macos.md`. Until then: a
   sandboxed macOS build uses `InProcess` with
   `PlatformRule { rule: "macos-app-sandbox-no-grant-handoff" }`; an
   unsandboxed build uses the worker.
2. **Windows behaviour of the ladder.** Settled by a run on real Windows 11:
   spawn latency (p50/p95, Defender on), `CancelSynchronousIo` against a
   paused SMB share, `TerminateProcess` against the same. Until then the
   defaults stand and Wine results are labelled as Wine.
3. **Warm per-document worker.** Settled by measuring single-entry extract
   (double-click to file on disk) from the 500 000-entry fixture on each
   platform. If p50 exceeds 150 ms anywhere, add a long-lived read-only
   worker per open archive that accepts further specs. This is host policy;
   the contract does not change. Until then: one cold process per job.
4. **Parallelism numbers.** Settled by the two fixtures (500 000 tiny, one
   50 GB) on SSD, spinning disk and a network mount per platform; results in
   `docs/research/`. Until then the §4 table is the default and every plan
   states its reasons.
5. **Unix in-process interruption** (a no-`SA_RESTART` signal aimed at the
   stuck thread, as an analogue of rung 2 for interruptible waits such as
   FUSE). Needs the engine's own syscall wrappers, since std retries `EINTR`
   in places. Not in v1.
6. **Sandboxing the worker** (seccomp/Landlock, AppContainer,
   `sandbox_init`) so that it becomes the security boundary the Rule of 2
   asks for. Not promised; revisit when a C/C++ backend lands.
7. **`FinishHeadless`** and orphan control (Windows job objects,
   `PR_SET_PDEATHSIG`): the field exists; v1 implements `AbortAndClean` via
   control-pipe EOF only.
8. **Completion-based I/O** (io_uring batched writer) remains an additive
   stage behind `JobStageContext` if measurement earns it.
9. **TCC attribution on unsandboxed macOS** (that a child's access to
   Documents, Downloads, network and removable volumes prompts as the app):
   believed, not checked. Check alongside item 1.

## Revisit if

- The worker cannot be shipped or started on a platform's real packaging
  (MSIX, Flatpak, notarised `.app`) after one honest attempt: flip that
  platform's default to `InProcess`, record it here, keep the contract.
- Item 1's experiment fails (bookmarks do not give an inheriting child
  access): macOS needs an XPC service or stays in-process; reopen with the
  macOS frontend decision.
- The `InProcessWithDiagnostic` fallback fires in normal use on any platform.
- Per-job overhead is felt: item 3's threshold is crossed and a warm worker
  does not fix it.
- Motion 07 rules out C/C++ platform backends in-process with the engine, or
  isolates them by a different mechanism (for example a D-Bus service): the
  "one boundary" argument weakens and the default should be re-argued.
- The contract starts wanting something that is not data (a callback, a
  shared handle, a borrowed archive index). That is the signal the boundary
  is in the wrong place, not a reason to smuggle the thing across.
- Boundary traffic stops being independent of entry count (per-entry events
  appear on the wire): KIO's 1616 ms is what that looks like.
- The two hosts diverge in the equivalence suite more than once: one of them
  is carrying behaviour the engine should own.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. Each item says what changed and names the ruling
and section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **§2, names.** `diogenes-job-proto`, `diogenes-job-engine`, `diogenes-job-host` and
   `diogenes-job` are final (0009 D4).
2. **§3, four additive refinements (0007 "Consequences", 0008).**
   (1) `JobKind` gains `ProbeBackends` (0007 D4.7).
   (2) `JobEvent::Planned` gains `resolution: BackendResolution`; `backend: BackendId`
   stays and names the chosen candidate.
   (3) `JobPlanFacts.independence` is taken from `ArchiveSessionFacts`, per archive.
   (4) `JobDiagnostic` gains `BackendAttempting`, `BackendPassedOver`, `BackendHandedOff`,
   `DelegateTerms`, `DestinationNameChanged` and `ApplierResult`.
3. **§3–§5, also required of the engine by 0007 "Consequences".** An apply stage between
   staged write and commit (0007 D6). Vetting of every staged tree, delegates' included,
   for traversal and symlink escape before commit. `JobStageContext` lets a stage register
   a child process so that cancel and worker death kill it; this pulls part of Deferred 7
   forward for subprocess delegates. An optional pre-compression hook on `ArchiveWriter`
   for §4's Add row (0007 Deferred 4).
4. **§3, the types this record left to Motion 07.** `BackendChoice` is 0007 D4;
   `BackendId` is 0007 D2; `EntryPath` is 0007 D6; `JobEntryBatch` is `Vec<EntryRecord>`
   (0007 D5); "selection as DATA (entry ids / glob set)" is `EntrySelection` (0007 D5);
   `JobArchiveFingerprint` is a field of `ArchiveListingSeal` (0007 D5).
5. **§3, the observer and the waker.** "The realiser's UiWaker (motion 03)" is
   `UiThreadWaker` (0003 "Status", D4). The app's one `JobObserver` is provided by the
   store and only forwards to `StoreInbox` (0003 D4.5). A `JobSpec` is built off the UI
   thread from a `JobRequest` before `JobHost::start` (0003 D1.3).
6. **§6, the sleep inhibitor on KDE.** "Each realiser holds a sleep inhibitor while any
   job is `Running`" is refined for KDE: the job view is a generated-ABI `KJob` registered
   with `KIO::getJobTracker()`, which brings `KUiServerV2JobTracker`, KDE's fallback
   window and sleep inhibition, and the realiser takes **no second** inhibitor unless
   0004 Deferred 2 shows that tracker does not inhibit (0004 D5.4). A job's destination
   must be available to the realiser as a URL when the job is attached
   (0004 "Consequences", 0008).
7. **§3, `JobEnd` of a committing job** must carry the new archive's modification time,
   as part of `JobArchiveFingerprint`, so that the macOS shell needs no `stat`
   (0006 D2.4, "Consequences", 0008). What the core does when a file is moved while a
   mutating job runs on it is 0006 Deferred 6.
8. **"Consequences", Motion 09: placement and checks (0009 D7.4, D7.6,
   "Consequences", 0008).** One worker per target. Its path relative to the executable is
   an input of the build (`InstallLayout`): `LIBDIR/libexec` for KDE, `libexec` for GNOME,
   `../Helpers` on macOS, the same directory on Windows; a bare `cargo build` uses "beside
   the executable"; `DIOGENES_JOB_WORKER` overrides as ruled here. "No GUI toolkit linked"
   is checked on the artefact by reading its linked closure. The host-equivalence suite
   runs under `cargo xtask verify` wherever a target can be launched, including Wine.
9. **§2, the worker's features.** `diogenes-job` has exactly one Cargo feature,
   `kde-kio-archive`; backends are crates (0009 D4.3).
10. **Deferred 6 and 0007.** Foreign parsers now run in the worker (0007 D7); the
    condition this record set for revisiting the sandbox question ("when a C/C++ backend
    lands") is met when `libarchive` lands.

### Provisional, pending a ruling

- **C1.** `JobWirePath`, `JobWireOsString`, `JobAccessGrant`, `JobArchiveFingerprint` and
  `EntryIndependence` are named inside 0007's data-crate types, and this crate depends on
  that one (0009). They are treated as declared in `diogenes-archive-model` under these
  names and re-exported from `diogenes-job-proto`.
- **C2.** `JobStageContext` appears in 0007 D3's trait signatures, in the crate the
  engine depends on. It is treated as declared in `diogenes-archive` and constructed by
  the engine.
- **C3.** `run_job(spec, link)` has no way to receive the registered backends, and §2
  ("engine: proto, archive backends") and 0009 D4.3 ("`diogenes-job` takes the …
  backends") name different crates as the one that links them. A third parameter
  carrying the registered candidates is added provisionally.
- **C4.** `JobObserver` is listed here under `diogenes-job-host`; 0003 D4.5 has
  `diogenes-store` implement it; 0009 D4.4 lets the store depend only on
  `diogenes-job-proto`. The trait declaration is treated as living in
  `diogenes-job-proto`, re-exported by `diogenes-job-host`.
- **C5.** `diogenes-job-proto` names archive vocabulary, and the store and every realiser
  depend on it (0009 "Consequences", 0003). Kept until the KDE gallery's job view tests it.
- **C8.** §6 has realisers attach platform facilities "to a `JobHandle`". Under 0003 D1.3
  commands are `Effect::CommandJob`, and under 0009 D4.4 a realiser may not depend on
  `diogenes-job-host`. A platform job facility is treated as a view of job state held by
  the store, whose cancel and pause dispatch an intent.
- **§1.3, "both hosts are built in the first milestone".** `docs/roadmap.md` lists a zip
  through `InProcessJobHost` alone in its M1 and builds the worker host, the wire and the
  host-equivalence suite in its M2. "The first milestone" is read as the first milestone
  of the job engine.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

11. **§2, the crate table.** Two rows are added, `diogenes-job-model` and
    `diogenes-archive-candidates`. Proto depends on the two data crates. The engine's
    "archive backends" is `diogenes-archive` and `diogenes-archive-candidates`. "Every type
    that crosses the boundary" now describes proto for the specification, the event stream
    and the outcome only (0012 "The crates").
12. **§3, where each type lives.** 0012's table replaces the listing's crate headings: ids,
    wire paths, `JobCommand`, `JobState`, progress, isolation, prompts, `JobConflictPolicy`
    and `JobPromptRoute` are in `diogenes-job-model`; `JobStageContext` is in
    `diogenes-archive`; `JobObserver` is in `diogenes-job-proto`. Nothing is re-exported
    (0012 C1, C2, C4, E1). This settles **C1**, **C2** and **C4**.
13. **§3, `JobProgressSnapshot.current_entry`** is `Option<JobItemLabel>`, not
    `Option<EntryPath>`. The prompt operands are `JobFileFacts`, `JobItemLabel` and
    `JobFailure`. `JobEvent` keeps its nine variants (0012 C5.2). This settles **C5**.
14. **§3, additions.** `JobControl` (0012 C8); `JobEnd::failure`, the one place a typed end
    becomes words (0012 C5.2); `run_job_among`. `run_job(spec, link)` keeps the signature
    written here and runs among `linked_archive_candidates()` (0012 C3). This settles **C3**.
15. **§6, "attached … to a `JobHandle`"** is replaced: the facilities "are views of the
    job's state in the store, and forward their cancel, pause and resume affordances as
    `Intent::JobControlRequested`" (0012 C8). This settles **C8**.
16. **§3, "`JobPromptRoute::Unattended` (automation, CLI)".** The route follows from the
    request's `RequestOrigin`; a command line is `Automation` unless it says otherwise
    (0012 C7.2–C7.3).
17. **Item 7, the new archive's modification time** reaches the macOS realiser as document
    state in the store, not by reading `JobEnd` (0012 "For other areas").
18. **§3, "unique across app instances".** A `JobId` is the store's `StoreInstanceNonce` in
    the high 64 bits and a counter in the low; the store assigns it (0011 D1, D5).
19. **Item 9, the worker's one feature** forwards to `diogenes-archive-candidates`
    (0012 C3).

### 2026-12-25: by 0013

Appended after 0013 (the seam reconciliation) was decided. Numbering continues.

20. **§3, `JobCommitReport`** answers `entries_left_out() -> u64`: entries the job was asked
    to handle and did not. An unattended `Skip` is thereby visible to the caller (0013 C11).
    `JobEnd` and its parts derive `PartialEq` (0013 C11.4).

### 2026-12-25: by 0014

Appended after 0014 (gaps in the archive and job data) was decided. Numbering continues.

21. **§3, `JobEvent`** has ten variants: `BackendProbed(BackendProbe)` is added (0014 item 1).
22. **§3, `JobEvent::Planned`** is `{ plan, resolution }`. Item 2 (2)'s `backend: BackendId`
    is gone; a delegate has none (0014 item 2).
23. **§3, `JobEnd::WorkerDied`** has `candidate: Option<BackendCandidate>` in place of
    `backend: BackendId`: `None` if the worker died before trying any (0014 item 2).
24. **§3, `JobCommitReport`** carries the listing's seal from a completed `List` job
    (0014 item 5).
25. **§2, the 16 MiB frame** does not hold every legal value. M2.A settles what then
    (0014 Deferred 1).

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

26. **§5, "one staging directory".** `WholeArchive` may stage as a **sibling file** where a
    sibling directory is refused, as the document portal refuses one beside a single granted
    file. The host journals both names before start: `.diogenes-staging-<job-id-hex>` as a
    directory, and the same name with `.part` as a file. The worker tries the directory; on
    `EPERM` or `EACCES`, and only for `WholeArchive`, it uses the file and emits a
    `JobDiagnostic`. G1 then holds, and `InPlaceBestEffort` is not to be used where this
    works (0010 "Consequences"). Not verified on a real portal (0010 Deferred 4).
27. **"Consequences", quitting with jobs running, "a per-platform idiom decision".** What
    happens on GNOME when the last window closes while jobs run is not ruled. 0010
    Deferred 5 says what to do until it is.

### 2026-12-25: by 0016

Appended after 0016 (gaps in the archive traits) was decided. Numbering continues.

28. **§4, `JobPlanFacts`** also has whether the session has an index, what the output is and
    whether it can be staged, the number of cores, and whether closing files is slow (0016
    item 4).
29. **§5, vetting (item 3 above)** is `DestinationRoot::vet`; every file the engine makes goes
    through `DestinationRoot::enter`; the escape corpus is required (0016 item 3).
30. **§3, `add_bytes`.** The engine counts, in both directions; a backend never does (0016
    item 9).
31. **§3, a registered child and worker death.** The worker leads a process group, so that
    ending it ends its children (0016 "Consequences").
32. **§1.5, `JobHostConfig`** is M2.A's, in `diogenes-job-host` (0016 item 6).

### 2026-12-26: by 0027

Appended after 0027 (jobs that outlive their windows) was decided. Numbering continues.

33. **Item 27 and "Consequences", quitting with jobs running,** are settled: Quit asks on macOS alone. On the other three a job that
    serves the person goes on without a window, always with a visible place, and the process ends with it (0027 items 3, 5). "Quit asks
    first" no longer holds on GNOME.

### 2026-12-26: by M2.A

Appended by the package that wrote the worker and its host. Numbering continues. (gap): the text left it open.
(change): the text said otherwise, and somebody else should confirm it.

34. **§5 G2, whose a journal is** (change). The app and the worker each hold a *shared* lock on the journal, the worker
    from before its hello. A sweep needs the *exclusive* one. With the app's lock alone, as written, a second app
    would take the staging of a worker that is still cleaning up after a dead one. The worker's pid is not in the
    journal: there is none "before a worker exists", and a number can be somebody else's by the time it is read.
35. **§5 G2, which jobs have one** (gap). Those that may stage. A listing has none, so that opening an archive does not
    depend on whether the home folder can be written to.
36. **§5 G2, what a sweep may remove** (gap). Only what is called `.diogenes-staging-<the journal's own job>`, or that with
    `.part`, whatever else the journal names. A caller may therefore choose where a job stages and not the name. A journal
    whose folders are away is kept for 60 days, and its end is reported.
37. **§1.5, `Hosted` "always the first discrete event"** (gap). It is, also for a job that has to wait: `Hosted`, then
    `Queued`. If there is no worker once its turn has come, a second `Hosted` follows and holds.
38. **§1.5, "if the worker cannot be started"** (gap). A worker of another build counts, so by default the job runs in the
    app with a diagnostic: that is what an update of the installed app under a running one looks like. A journal that cannot be written
    does not count: the job would leave the same files in the app.
39. **§2, the first message after the hello** (gap) is the specification *and* the commands given to the job while it
    waited. A job that was paused in the queue otherwise races its own pause, in a worker and not in the app.
40. **§2, what does not fit a frame** (gap; 0014 Deferred 1). A frame that is exactly full is continued by the next. A message
    ends with the first that is not full, which may be empty. The reader gives up beyond 1 GiB.
41. **§2, the build id** (gap) is the version and a digest of the sources of every crate a job runs through. App and worker
    come from different invocations of Cargo (0009 D7.2), so nothing made up at build time could be equal.
42. **§3, "capped at 4 per device"** (change). Stuck threads in the app are counted over all devices. At four, a job is refused if a
    path of its own does not answer within 2 s, and the refusal names the stuck job nearest to that path. Which device a path is
    on cannot be asked of a device that does not answer.
43. **§3, "at most 1 per destination device"** (gap). The host finds out *which* device, on a thread that nobody waits for
    longer than 2 s. *Whether it seeks* is M2.C's to find out, so until the host can use that, every device counts as `Unknown`.
44. **Deferred 7, Windows job objects** (gap; item 31). The worker puts itself into one that ends its members when it closes. The app has
    none around the worker: it would end the worker with the app, and nobody would clean up.
45. **§3, `FinishHeadless`** (gap). A specification that asks for it is told by a diagnostic that it gets `AbortAndClean`.

### 2026-12-26: by M2.B

Appended by the package that wrote the pipeline. Numbering continues. (gap) and (change) as above. What was measured is in
`docs/research/extraction-throughput.md`.

46. **§4, the stream lane's three threads** (change) are two, `/decode` and `/write-<W+1>`. `ArchiveIndexedReader::open_entry` gives
    decoded data, so reading and decoding are one stage inside the backend, and the system reads ahead by itself. With one worker the
    lane comes after the small entries, and otherwise beside them.
47. **§4, space "reserved up front"** (gap). On Linux, for entries of 16 MiB or more, and only if the packed data could come to that much
    by deflate (1032 to 1): a size is what an archive says of itself. Not yet on macOS and Windows.
48. **§4, an entry's size is held to** (gap). One that unpacks to more than it is listed with is stopped there, one that unpacks to less is
    not kept, and both fail as damaged. That bounds what a job writes by what the person was shown.
49. **§4, workers** (gap). A destination that is known not to seek and does not say whether it is remote gets 2, as an unknown one does. Never
    more workers than small entries. A job without a destination goes by its source.
50. **§4, an archive with no index** (gap) is planned without knowing its entries, which would take reading it twice. So its totals are
    `AtLeast` until the end, and it is always committed file by file.
51. **§4, order** (gap). Folders, files, files whose names an earlier entry has, hard links, links. The result then does not depend
    on which thread was faster, no link exists before what the archive has behind it, and a hard link is only ever to a file this job made.
52. **§3, a conflict whose answer is known to be "skip"** (gap) is looked for before extracting, and not only at the commit, which still has the last word.
53. **§3, a dismissed password** (change) stands for all locked entries, not for one. There is no answer that says "I do not know it" for
    all, and an archive may lock a million.
54. **§3, `EntryFailed`** (gap) is asked only if trying again could help: the system refused something, and the entry can be read again. Damage, and
    anything in an archive that is read in order, is reported and not asked about. At most 1000 such entries wait; then the job parks.
55. **§3, one question of a kind** (gap) is open at a time, so that a name, a password and a full disk can be asked about at once. A thread asks for each
    kind, `/ask-name`, `/ask-password` and `/ask-failure`, and no worker waits for a person.
56. **§3, `AwaitingDecision`** (gap): a question is open and for 40 ms no thread has been at work.
57. **§3, the ladder** (gap) is climbed by a job that *fails*, too, while others of its threads are at work: it ends as `Failed`, with those that did not come
    back in `abandoned`. Only threads that are stuck are named, and none that waits for one of them.
58. **§3, rung 2** (gap) interrupts only calls that began before the cancel, so that it does not interrupt the cleaning up. It cannot reach
    `ReplaceFileW`, which Microsoft lists as not cancellable, and whether it reaches the rename of item 64 is not known: a commit that is stuck may go to rung 3.
59. **§5, `StagedRoot`, if the folder's name is taken meanwhile** (gap). The folder gets the next free name, `x (2)`, whatever the policy, and that is said. A folder is never
    replaced, and what is finished is not thrown away.
60. **§3, `KeepBoth`** (gap) puts the number before the last ending: `report (2).txt`. A file never replaces a folder, nor the other way round, whatever was
    answered: that entry fails.
61. **§5, `InPlaceBestEffort` and conflicts** (gap). There is no staging to wait in, so the question comes before the file is written, and an archive that is read
    in order waits with it.
62. **"Revisit if", traffic that follows the number of entries** (gap). Of diagnostics about single entries a job sends 1000, or 4 MiB of names, and then one
    `MoreEntriesNotNamed` with the number of the others.
63. **§5 G3, `SyncOnCommit` for an extraction** (gap) is the same as `SyncEveryFile`: each file has a commit of its own.

### 2026-12-26: by M2.C

Appended by the package that wrote `commit/`, `device/` and `destination_root.rs`. "(gap)" fills one; "(change)" departs from the text above. What
the systems promise, and what was run, is in `docs/research/commit-and-containment.md` and `device-facts.md`.

64. **§5, "Windows `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`"** (change) is `NtSetInformationFile` with `FileRenameInformation` and `ReplaceIfExists` false. The
    first takes paths, which are resolved anew each time; the second takes the folder that is held (0016 item 3.1). It is the same operation of the file system.
65. **§5, the no-replace fallback** (gap). A folder can have no second name, so where the rename is missing somebody looks first, for a folder always and for a file if `link` is refused too. For a
    folder nothing can be lost by that but an empty one. It is said once for a job, by the plan or by the commit.
66. **§5 G4, "staging would cross volumes"** (gap), found at a commit: another disk is mounted in a folder of the destination. The file is copied there under its final name, so G1 does not hold for it,
    and a diagnostic says so. An archive is never copied over the old one. On Windows such a folder is a link, and refused (0016 item 3.2).
67. **§4, `can_stage` and `atomic_no_replace`** (gap) are found out by trying, in the staging directory, which is then removed again; so are the rules for names (0007 D6, "refined by the device probe"). `EPERM` and `EACCES` mean that nothing can be
    staged, if a *file* can be made there. If not, or for any other error, the job fails before it begins.
68. **§3, a destination that is not there** (gap) is made, with the folders on the way, and removed again with a job that stops, if it is empty.
69. **§5, `WholeArchive` on Unix** (gap): a rename gives the name to another file, so the old one's mode and owner are copied first. Extended attributes and access lists are not. If the archive is
    a link, what it leads to is replaced and the link stays; if that is on another disk than the staging, the job fails with `ReplaceLeftOriginal`.
70. **§5, `ReplaceFileW`** (gap) is given a name to put the old archive aside under, in the staging directory. Then its error 1176 leaves both files as they were. With a sibling file for staging there is no such place, and 1176 is
    `ReplaceLeftNameVacant`. Whatever has the archive's name and is no file is not replaced: the function would move a folder aside too.
71. **§5, the staging directory** (gap) can be entered by its owner alone, on Unix. What is in it has the modes it will have.
72. **§4, "seek penalty"** (gap): a virtual disk that says it is slow to seek is `Unknown`. That is what one says that was not told otherwise.

### 2026-12-26: by M2.F

Appended by the package that holds the two hosts to being the same (`crates/diogenes-job-host/tests/equivalence.rs`). "(gap)" fills one.

73. **§1.3, "same `JobSpec` and fixture ⇒ same discrete-event sequence"** (gap), what is not promised. `Hosted` says which host it was, and progress keeps only its last
    amounts. Where one batch of entries ends is a matter of 50 ms. A job with several threads says what it has to say about single entries in the order in which they
    are done, and how much a job says before it notices that it was paused from the start is a race: both differ between two runs under one host, too. A job of one
    thread says everything in one order. All else is the same, `Queued` and every state among it, and so are the files that are left, with their modes.

### 2026-12-26: by 0032

Appended after 0032 (gaps of the job side) was decided. Numbering continues.

74. **Items 34, 42, 46, 53 and 64** are confirmed. **Item 43** has ended: the host asks the engine's probe what a disk is like, and several jobs write at once to one that
    does not seek, as §3 has it.
75. **§2, `diogenes-job-host`: "engine only for `InProcessJobHost`"** is widened by two functions, `device_facts` and `remove_staged` (0032 items 6, 20).
76. **§4, modes.** Nothing is made that is open to more people than its entry says, from the moment it is there (0032 item 19). Everything else about modes is M6.G's.
77. **§3 and §5, "Overwrite" where one rename out of staging cannot do it** (items 61 and 66): the new file is written beside the old one, as `.diogenes-replacing-<number>`, and then renamed over it (0032 item 28).
78. **§5, "Not promised"** also has what a document portal calls an unfinished file on the host (0032 item 14).
79. **Item 39, commands given to a job while it waited,** hold from its first step (0032 item 24). With item 73: how much a job says before it notices that it was paused from the start is no race any more.
80. **A job that fails** ends when its threads have, or `cancel_grace` after, as one that is cancelled does; also if it was the first stage that failed (item 57).
81. **§3, "at most 4 jobs run at once",** and what a listing and a paused job have to do with it: referred to litigation (0032 "Referred", 1).

### 2026-12-26: by 0028

Appended after 0028 (answers to a job's question) was decided and its engine half built. Items 82 to 84 say what was ruled, the others how it was built.

82. **§3, the last point on prompts,** now reads: "`Dismissed` is said where nobody can answer, or by a button that means "I do not know it". It skips: one entry, or for a password all locked
    ones. Least destructive means that nothing is written over **and** no finished work is thrown away."
83. **§3, `Conflict { existing, incoming }`** has `refused` too, and can be answered with a name (`KeepBothAs`). It is used exactly as it was typed, or refused with a reason and asked about again (0028 item 6).
84. **§5, "what is done stays done"** holds for `PerFile` alone, where each file goes to its place by itself; so also, as built, where files are written in place (`InPlaceBestEffort`). A cancelled `StagedRoot` job keeps nothing,
    and no text may promise otherwise (0028 item 7).
85. **What a question is about** is a name of its own, beside the archive's, once somebody has typed one: `StagedEntry` and `ExtractionWork` hold both. The archive's is what hard links ask by.
86. **Hard links, where nothing is staged,** now find an entry that was kept beside another as `x (2)`. 0032 had put that off until M6.A; both names being remembered settled it.
    A hard link to a link whose own name is being asked about waits for that answer.
87. **A name with which the entry is not called what the archive calls it** is said by one `DestinationNameChanged`, whoever chose it, when the entry has the name and not before.
88. **Where nothing is staged, what was decided about one file holds** when all others are skipped afterwards. It did not: an entry that went back to be read again was then skipped with them.

### 2026-12-26: by 0036

Appended after 0036 (how much a small archive may make) was decided and its section 5 built. Items 89 to 92 say what was ruled. How it was built, and what filled a gap, is in 0036's own amendments.

89. **§3, rung 3.** `cancel_grace` is counted from the cancel until the job's threads have stopped. From then on, while the job is `CleaningUp`, it is how long nothing may be heard of it: every call that is begun or
    comes back starts it anew. There is no other upper bound. With item 80: of a job that failed likewise. The same count decides `Stalled`.
90. **§3, rung 4.** The host counts `cancel_grace + kill_after` from the last thing it heard of the job while that was `CleaningUp`, and else from the cancel. `JobEnd::Killed::waited` is still the time since the cancel.
91. **§3, states.** A job that was cancelled says `Cancelling` until its threads have stopped, and then `CleaningUp`, which it never said before. Neither a pause nor an open question hides `CleaningUp`.
92. **§4, "Directories",** gains: "After a job that ran to its end and left entries out, the empty folders that it made and that no entry stands for go too." `JobProgressSnapshot::removed` counts whatever is taken back.

### 2026-12-26: by 0034

Appended after 0034 (listings, and jobs that stand still) was decided, with the text that it gives. Not built: roadmap M3.L.

93. **§3, "Host scheduling",** now reads: "At most 4 listings and 4 other jobs are at work at once, and at most 1 that writes to a device whose seek penalty is `Yes` or `Unknown`; at most 32 and 8 have begun and not ended. This is asked when a job begins and
    never again. A paused job is not at work, nor one that stalls, nor one that has waited 30 s for an answer. The rest are `Queued { reason }`." A job that has stalled still counts on its device (0034 item 3). By 0037 item 6 a listing that has
    sent `Listed` counts as unfinished and not as at work.
94. **Amendment 81** is settled by it.

### 2026-12-26: by 0036, sections 1 to 4

What amendments 89 to 92 did not have, because it is not built: roadmap M3.R.

95. **§3, `Dismissed`,** in answer to `GoAhead` ends the job with the error that an unattended one gets, since there is no entry that it could skip (0036 section 4). Amendment 82 holds for every other question.
96. **§3, the events and the report.** `Planned` has `makes`, a snapshot has `folders`, `JobCommitReport` has `folders` (0036 section 1).

### 2026-12-26: by M3.L

97. **Amendment 93 is built,** as 0034's amendments 3 to 9 say.

### 2026-12-26: by 0033, as built by M3.M

98. **§3, `JobOutcome::Completed`** has an `account`, and `JobCommitReport::entries_left_out` is what that comes to (0033 section 1). **`JobDiagnostic::IncompleteFileLeft`** is new, and such a file is no `GuaranteeDegraded` any more.

### 2026-12-26: by 0036, as built by M3.R

99. **Amendments 95 and 96 are built.** `JobTuning` has `unlisted_folders` and `room`, by which a caller who knows better lifts the two limits; for a script they are `allow_many_folders` and `allow_full_disk` (M4.B).

### 2026-12-27: by 0052, as built by M4.K

100. **§3, the end of a job,** is in two parts, in one message. `JobEnd`, `JobOutcome` and `JobCommitReport`, now four numbers, are in `diogenes-job-model` and name no archive; `Failed` and `WorkerDied` have the words for a person in place of the typed cause. That, the diagnostics, and what 101 is about stand beside them in an `ArchiveJobReport`: `Finished(ArchiveJobOutcome)`, and `JobObserver::ended` with a second argument.
101. **A7, the archive as a job left it,** is `ArchiveJobReport::changed`. `JobCommitReport::archive`, which nobody ever wrote, is gone.

### 2026-12-27: by M3.AC

102. **Amendment 60 holds, and nobody is offered otherwise any more** (`0028` amendment 28). It is for a folder in the place of a file. A folder that comes to a file of its name is asked about by nobody, as before, and what is in it is left out.
103. **§4, what a device does not say** (gap). A disk that has nothing to say of itself is unknown, and that is all. If the system *refuses* to say something, the job tells it: `JobDiagnostic::DeviceNotKnown`, with each error. A question about room that was not asked is found in the log then.
104. **§5 G2, the journal** (gap). What it cannot be relied on for is in the job's log before the job runs: that it could not be locked, or that it may not be on the disk. A sweep that got no thread, and an unfinished journal that could not be removed, are findings of the sweep (`JobSweepFinding::NotUnderstood`).
