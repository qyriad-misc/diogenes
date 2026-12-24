# Motion 08 — brief FOR: threads and blocking I/O, owned by a job engine

**Summary.** The shared core should run jobs as explicit state machines on engine-owned threads doing blocking I/O, because on all four platforms the work *is* blocking, because the one hard case (a syscall stuck on a dead mount) is not solved by any runtime's cancellation, and because the core must not bring a fifth event loop to four toolkits that each already have one. Platform job facilities (NSProgress, KJob, taskbar progress, GNotification) are handles and displays, not executors, so making them *views* of one engine matches how they are designed and how the platforms' own archive tools use them. I sharpen the proposition in five places, chiefly by making the commit unit explicit and by saying exactly what "abandoning a worker" and "crash-safe" do and do not promise.

No ruling exists yet in `docs/decisions/0*.md`, so nothing binds or conflicts. The brief assumes only motion 03's "run this on the UI thread" waker.

## What I changed in the proposition, and why

1. **"No async runtime" describes the core's contract; it does not ban `async` at the edges.** An event-loop-shaped platform backend (KIO, a D-Bus service) is adapted behind a blocking stage. Why: the wording must not be readable as forbidding KIO.
2. **Two outbound channels.** Continuous progress is sampled and lossy by design; discrete events (state change, prompt, diagnostic, outcome) are never coalesced or dropped. Why: they mean different things, and coalescing a prompt is a bug.
3. **Abandonment is a named, reported outcome after a grace period.** Why: never swallow a failure into a fallback without recording it.
4. **The commit unit is chosen per job** (staged root, per file, or whole archive), and durability is a separate, overridable level. Why: rename-per-file is wrong for 500 000 files into a fresh folder and insufficient for replacing an archive.
5. **Conflict prompts gate the *commit* of an entry, not its extraction.** Why: once output is staged, "overwrite?" only asks "may I rename over that?"; the pipeline need not stop.

## Why threads: the argument from what the work is

**There is nothing asynchronous underneath.** Tokio's own tutorial lists "reading a lot of files" under *when not to use Tokio*: it "provides no advantage here compared to an ordinary threadpool" because "operating systems generally do not provide asynchronous file APIs" [T1]. `tokio::fs` (1.55.0) says it "will use ordinary blocking file operations behind the scenes" on the `spawn_blocking` pool, with io_uring only under `tokio_unstable` [T2]. On Windows, Microsoft documents that "any write operation to a file that extends its length will be synchronous" even on an overlapped handle [W1] — and extraction is almost nothing but file-extending writes. An async core is therefore a thread pool behind a scheduler we do not control.

**Drop-to-cancel does not reach the work.** "Tasks spawned using `spawn_blocking` cannot be aborted"; runtime shutdown "will wait indefinitely" for started ones unless `shutdown_timeout` is used, which "will still not cancel the tasks" [T3]. So async also needs cooperative tokens *and* abandonment; it adds a second cancellation model without removing the first.

**The core must not own a reactor.** Each realiser already has a main loop. With threads, the integration surface is one primitive every toolkit has ("post this closure to the UI thread"). With async, something must decide which executor polls core futures on each platform, and every bug at that seam is ×4.

**The ecosystem is synchronous.** The native-Rust floor is `Read`/`Write`/`Seek` crates. `zip` 9.10.1's `ZipArchive<R: Read + Seek>` has no async API; its own parallel path, `par_extract_with_reader_factory`, is threads with a reader per worker [Z1]: the shape proposed here.

**The platforms' own tools do this.** Nautilus runs extraction via `g_task_run_in_thread (task, extract_task_thread_func)` [N1]. Ark's `Kerfuffle::Job` is a `KJob` whose private half *is* a `QThread`; `doKill()` requests interruption, waits one second, and returns `true` regardless [A1]: cooperative cancel with abandonment, shipped in KDE's archive manager. rustup unpacks its roughly 20 000-file docs component through a thread pool because of "syscall latencies due to (nonexhaustive list) Network file systems, virus scanners, and operating system design", and records "Windows: Defender latency incurred on close calls" [R1].

**Intent.** A job in a named state (`Stalled`, `AwaitingDecision`) on a named thread (`job-7/write-2`) says what it is doing in a debugger, a log and an automation query. A future suspended at an anonymous `.await` does not.

## Shape

```rust
// crate diogenes-jobs: depends on no toolkit and no runtime.

pub trait UiWaker: Debug + Send + Sync {            // motion 03's one primitive
    fn post(&self, f: Box<dyn FnOnce() + Send>);
}

#[derive(Debug, Clone)]
pub struct JobEngineConfig {
    pub ui_waker: Arc<dyn UiWaker>,
    pub progress_cadence: Duration,   // default 100 ms; a realiser may choose otherwise
    pub stall_after: Duration,        // a worker silent in a syscall this long => Stalled
    pub cancel_grace: Duration,       // a cancelled worker silent this long => abandoned
}

#[derive(Debug, Clone)]
pub struct JobHandle { /* id + Arc<shared state> */ }
impl JobHandle {
    pub fn progress(&self) -> JobProgressSnapshot;        // pull: always the latest
    pub fn subscribe(&self, o: Arc<dyn JobObserver>);     // push: delivered on the UI thread
    pub fn pause(&self);  pub fn resume(&self);  pub fn cancel(&self);
    pub fn answer(&self, prompt: JobPromptId, answer: JobPromptAnswer);
    pub fn wait(&self) -> JobOutcome;                     // blocking: CLI, automation verbs, tests
}

pub trait JobObserver: Debug + Send + Sync {
    fn progress(&self, snap: &JobProgressSnapshot);   // coalesced: at most one per cadence tick
    fn event(&self, event: &JobEvent);                // discrete: never coalesced, never dropped
}

#[derive(Debug, Clone)]
pub struct JobProgressSnapshot {
    pub phase: JobPhase,                      // Planning | Transferring | Committing | CleaningUp
    pub bytes: JobAmount,   pub entries: JobAmount,
    pub current_entry: Option<EntryPath>,     // a sample, not a log
    pub bytes_per_second: Option<u64>,
}
#[derive(Debug, Clone, Copy)] pub struct JobAmount { pub done: u64, pub total: JobTotal }
#[derive(Debug, Clone, Copy)] pub enum JobTotal { Known(u64), AtLeast(u64), Unknown }

#[derive(Debug, Clone)]
pub enum JobState {
    Queued, Planning, Running,
    Paused { by: PauseOrigin },
    AwaitingDecision { prompts: Vec<JobPromptId> },
    Stalled { site: SyscallSite, since: Instant },   // e.g. write(2) on /mnt/nas
    Cancelling, Committing,
}

#[derive(Debug, Clone)]
pub enum JobEvent {
    StateChanged(JobState),
    PromptRaised(JobPrompt),  PromptWithdrawn(JobPromptId),
    Diagnostic(JobDiagnostic),            // fallbacks, degraded guarantees, skipped entries
    Finished(JobOutcome),
}

#[derive(Debug, Clone)]
pub enum JobOutcome {
    Completed { committed: CommitReport, diagnostics: Vec<JobDiagnostic> },
    Cancelled { committed: CommitReport, abandoned: Vec<AbandonedWorker>, debris: Vec<StagedPath> },
    Failed    { error: JobError, committed: CommitReport, abandoned: Vec<AbandonedWorker>, debris: Vec<StagedPath> },
}
```

The worker's side is one small object; it is the *only* way a stage talks to the engine, and stages share no locks with it:

```rust
impl StageContext {
    /// Between chunks (<= 1 MiB, or one small entry). Blocks while paused; Err once cancelled.
    pub fn checkpoint(&self) -> Result<(), Cancelled>;
    pub fn add_bytes(&self, n: u64);   pub fn add_entry(&self);   // atomics: no message, no allocation
    /// Mark a call that may never return, so the watchdog can say *where* a job is stuck.
    pub fn entering(&self, site: SyscallSite) -> SyscallGuard<'_>;
    pub fn ask(&self, q: JobPromptQuestion) -> Result<JobPromptAnswer, Cancelled>;
    pub fn note(&self, d: JobDiagnostic);
}
```

**The plan is data, with reasons** (the same stance motion 07 proposes for backend choice):

```rust
#[derive(Debug, Clone)]
pub struct ExecutionPlan {
    pub shape: PipelineShape,          // StreamPipeline { chunk, depth } | PerEntryFanOut { workers, closers }
    pub commit: CommitUnit,            // StagedRoot | PerFile | WholeArchive | InPlaceBestEffort
    pub durability: Durability,        // None | SyncOnCommit | SyncEveryFile
    pub conflicts: ConflictPolicy,     // Ask | Skip | Overwrite | KeepBoth | ...
    pub reasons: Vec<PlanReason>,      // "why 2 writers?" -> "destination reports a seek penalty"
}
pub trait ExecutionPlanner: Debug { fn plan(&self, facts: &PlanFacts) -> ExecutionPlan; }
// PlanFacts: format's EntryIndependence (Independent | SolidBlocks | Sequential), entry-size
// histogram, DeviceFacts for source and destination (seek penalty / remote / atomic rename:
// each Yes | No | Unknown). A JobSpec may carry an explicit override of any field.
```

## Many-small versus one-huge

| | one 50 GB entry | 500 000 tiny entries |
|---|---|---|
| shape | read → decode+CRC → write, joined by bounded channels of pooled 1 MiB chunks; memory is `depth × chunk`, flat | per-entry fan-out: each worker owns an archive handle (positional reads), decodes the entry in memory, creates, writes, closes |
| parallelism | one thread per stage (the stages overlap; the format rarely allows more) | independent entries (zip): N workers. Solid: one decoder feeding N writers |
| N from the device | — | seek penalty or remote: 1–2; otherwise up to core count, capped. Windows: a wider close pool, because that is where scanner latency lands [R1] |
| extras | preallocate, so ENOSPC is reported at second 1, not minute 40 | directory skeleton created once up front, sorted, by one thread |
| checkpoint | per chunk | per entry |

Device facts come from the OS where it will say (e.g. Windows' `IncursSeekPenalty` [W2]); `Unknown` plans conservatively and says so in `reasons`. Adding is the mirror image: N readers/compressors (zip entries compress independently), **one** archive writer.

## Crash safety: what is promised

1. **Name atomicity.** At every instant, crash included, a final name is absent, or the old thing, or the complete new thing. Partial bytes exist only under staging names.
2. **Debris is findable.** Staging paths are journalled before the first byte; the next launch (and an automation verb) can list and remove them. "Nothing half-written under a final name" is not "nothing left behind".
3. **Durability is a separate, stated level.** Default `None` for extraction (500 000 fsyncs is a different product); `SyncOnCommit` when replacing an archive, because that replaces user data. On macOS that means `F_FULLFSYNC`, since plain `fsync` may leave data in the drive's cache [M2].
4. **Degradation is loud.** Where the destination cannot rename atomically, or staging would cross volumes (`EXDEV` [L1]), the plan becomes `InPlaceBestEffort` with a `JobDiagnostic`. Never silently.

Commit primitives live in one core module rather than going through `std::fs::rename`, which has no no-replace form and whose platform behaviour is documented as subject to change [S1]: *no-replace* is `renameat2(RENAME_NOREPLACE)` [L1] / `renamex_np(RENAME_EXCL)` [M1] / `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`; *replace an archive* is `rename` on Unix and `ReplaceFileW` on Windows, which preserves the original's ACLs, creation time and named streams [W3].

## Worked example A — a 50 GB entry onto a NAS that dies at 31 GB

Plan: `StreamPipeline { 1 MiB, depth 8 }`, `CommitUnit::PerFile`. The writer is inside `write(2)` when the server vanishes. The NFS default is `hard`: "NFS requests are retried indefinitely" [L2], and since 2.6.25 such a sleep yields only to a fatal signal [L3], which in-process means killing the app.

- Back-pressure: the channel fills (8 MiB), the decoder blocks on send, the reader stops. Nothing grows.
- After `stall_after`, the watchdog sees the writer's `SyscallGuard` ageing: `StateChanged(Stalled { site: write on /mnt/nas, .. })`. No UI-thread code touched the mount.
- If the server returns, the write completes and the job resumes; inventing our own timeout would have thrown that away.
- If the user cancels: reader and decoder acknowledge within one chunk; the writer does not; after `cancel_grace` the job ends `Cancelled { abandoned: [job-7/write in write(2) …], debris: [disk.img.part] }`. `disk.img` never existed. A new job aimed at that device warns first.

What each realiser does with those same events:

- **macOS** — an `NSProgress` of kind file, published so other processes can observe it [P1]; its `cancellationHandler`/`pausingHandler` forward to `JobHandle`, as the docs assign responsibility ("You're responsible for canceling any work" [P2]). `Stalled` becomes its additional-description text.
- **Windows** — `ITaskbarList3::SetProgressValue` per snapshot; `Paused` → `TBPF_PAUSED`; whether `Stalled` is yellow or `TBPF_ERROR` red is the Windows realiser's idiom decision [W4]; the same page expects a more detailed progress bar in the window itself.
- **KDE** — a generic `KJob` in the shim, registered with `KUiServerV2JobTracker`: `setProcessedAmount(Bytes|Files)` from snapshots, `doKill`/`doSuspend`/`doResume` forwarding to the handle; `start()` returns at once, as KJob demands ("Never implement any synchronous workload in this method" [K1]). Progress appears where the KDE HIG puts it: Task Manager and notifications [K2]. Unlike Ark (`Killable` only [A1]) it can honestly declare `Suspendable`.
- **GNOME** — an inline progress bar with time remaining and pause/cancel, per HIG [G1]; a `GNotification` when the "long-running operation has finished" [G2]. The view is in-window; the engine is unchanged.

All four also hold a sleep inhibitor while `Running`, as Nautilus does [N1].

## Worked example B — 500 000 small entries into an existing folder, with conflicts

Plan on a local SSD: `PerEntryFanOut`, `CommitUnit::PerFile` (merging into an existing tree; a *fresh* destination gets `StagedRoot`: one hidden sibling directory, one no-replace rename at the end, cancel = delete it). On a seek-penalty disk the same job plans one or two writers; on Windows it widens the close pool.

- **Progress.** Workers bump two atomics. The sampler posts a snapshot only on a cadence tick and only if something changed. Verified by experiment (std only, 4 workers, 500 000 entries, 10 Hz): 4 snapshots reached the "UI" in a 0.31 s run instead of 500 000 messages; a 60 s run is bounded at 600. The platform asks for this too: NSProgress updates have "a nonzero cost", so "avoid using a unit count that is too granular" [P3].
- **Conflict.** Entry 211 304 is staged as `README.md.part`; the no-replace rename fails with "exists". There is no stat-then-write race, because the rename is the check. The worker raises `Conflict { existing, incoming }` and **moves on**; the staged file waits. Further conflicts queue behind the same prompt, so "apply to all" answers N at once. Only when staged-but-uncommitted data exceeds a bound does the job enter `AwaitingDecision`. Other jobs never notice. (A password is the contrasting case, because it gates decoding: zip defers the encrypted entries; a solid archive parks.)
- **The prompt as each platform asks it** (motion 02's "questions, not dialogs"): a sheet on the archive's window on macOS; a dialog over the window on Windows; the overwrite/rename dialog KDE users know from file copies; an `AdwAlertDialog` presented within the window on GNOME (libadwaita ≥ 1.5 [G3]).
- **Automation** (`extract … on conflict skip` via AppleScript, D-Bus or COM) supplies `ConflictPolicy` up front. With `Ask` and no interactive session, the entry is skipped with a diagnostic rather than hanging a script.

## Costs, and why they are worth paying

- **An abandoned worker is a real leak**: a thread, its stack, a handle, perhaps a staged file, until the syscall returns or the process exits (the experiment exits 0 with a thread still blocked in `open(2)`). It is capped per device and reported; the in-process alternative is a job the user cannot dismiss.
- **We write the pipeline ourselves**: bounded channels, a per-device budget, a sampler, a watchdog. It is small, shared by all four platforms, and it is where this project's stated performance concerns live.
- **No `select!`**, and event-loop-native backends cost a parked thread at their adapter. The only race the engine needs is "work or cancel", which `checkpoint()` and channel timeouts cover.
- **Staging costs** one rename per file in merge mode, and temporary double space when rewriting an archive. `StagedRoot` removes the former in the common case; the latter is the price of never destroying the user's archive.

## The strongest objections

**"Async gives uniform cancellation, composition and timeouts."** For sockets, yes. Here every leaf is a blocking call that `spawn_blocking` cannot abort [T3], so cancellation is still tokens plus abandonment. What remains is ergonomics, bought with a fifth event loop. A genuinely network-native backend may run a runtime *inside its adapter*; the engine contract does not change.

**"Use each platform's job system as the engine."** They are not engines. KJob forbids doing the work in `start()` [K1]; NSProgress leaves the cancelling to you [P2]; `g_task_run_in_thread` *is* a thread pool. Ark and Nautilus put threads behind them [A1][N1]. Four engines mean four sets of pause, back-pressure and crash-safety semantics, against "as much shared code as possible", to arrive where the proposition's last bullet already is.

**"Completion-based I/O wins the many-small-files case."** That is three unlike mechanisms. On Windows, file-extending writes complete synchronously anyway [W1], and rustup locates the latency in close, which threads parallelise [R1]. io_uring is Linux-only and switched off in hardened environments: Google disabled it in ChromeOS and on its production servers after 60% of a year's kCTF submissions exploited it [I1], and Docker's default seccomp profile dropped its syscalls between v24 and v25 [I2]. A thread fallback is mandatory, so threads are the floor regardless. A Linux-only batched writer stage behind the same `StageContext` remains an additive option if measurement earns it.

**"One process per job makes cancellation trivially robust."** The best objection, and for the dead mount it is true: a fatal signal is the one thing that works [L3]. But isolation is a *venue*, not a concurrency model: inside the helper it is still threads and blocking I/O, plus a progress/prompt protocol and a helper binary to package four ways. `JobHandle`/`JobEvent` are venue-agnostic, so an out-of-process venue can be added for hazardous destinations without disturbing anything above the engine (motion 07 already contemplates helpers). Start in-process, as Ark and Nautilus do; keep the escalation path.

## What I ask the judge to rule

1. **Execution:** engine-owned threads and blocking I/O; no runtime in the core's contract; one `UiWaker` per realiser.
2. **Contract:** coalesced snapshots (bytes *and* entries) plus undroppable discrete events; `checkpoint()` per chunk or entry; `Stalled` and abandonment as reported states; typed prompts that gate commit where possible and park only where necessary.
3. **Policy:** an inspectable, overridable `ExecutionPlan` from format independence × device facts.
4. **Guarantees:** name atomicity always; findable debris; durability as an explicit level; loud degradation.

## Sources (all fetched 2026-12-24)

- [T1] Tokio tutorial, "When not to use Tokio" — https://tokio.rs/tokio/tutorial
- [T2] `tokio::fs` module docs (1.55.0) — https://docs.rs/tokio/latest/tokio/fs/index.html
- [T3] `tokio::task::spawn_blocking` (1.55.0) — https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html
- [W1] "Asynchronous disk I/O appears as synchronous on Windows" — https://learn.microsoft.com/en-us/troubleshoot/windows/win32/asynchronous-disk-io-synchronous
- [W2] `DEVICE_SEEK_PENALTY_DESCRIPTOR` — https://learn.microsoft.com/windows/win32/api/winioctl/ns-winioctl-device_seek_penalty_descriptor
- [W3] `ReplaceFileW`, Remarks — https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-replacefilew
- [W4] `ITaskbarList3::SetProgressState` — https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-setprogressstate
- [Z1] `zip::read::ZipArchive` (zip 9.10.1) — https://docs.rs/zip/latest/zip/read/struct.ZipArchive.html
- [N1] Nautilus `src/nautilus-file-operations.c`, `main` (`g_task_run_in_thread (task, extract_task_thread_func)`, `inhibit_power_manager`) — https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c
- [A1] Ark `kerfuffle/jobs.cpp`, `master` (`class Job::Private : public QThread`, `setCapabilities(KJob::Killable)`, `Job::doKill`) — https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/jobs.cpp
- [R1] rustup `src/diskio/mod.rs` and `threaded.rs` header comments — https://github.com/rust-lang/rustup/blob/master/src/diskio/mod.rs , https://github.com/rust-lang/rustup/blob/master/src/diskio/threaded.rs
- [K1] KJob API (KF6) — https://api.kde.org/kjob.html
- [K2] KDE HIG, status changes (Task Manager progress and notifications for jobs) — https://develop.kde.org/hig/status_changes/
- [G1] GNOME HIG, progress bars — https://developer.gnome.org/hig/patterns/feedback/progress-bars.html
- [G2] GNOME HIG, notifications — https://developer.gnome.org/hig/patterns/feedback/notifications.html
- [G3] `AdwAlertDialog` — https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.AlertDialog.html
- [P1] `Progress.publish()` — https://developer.apple.com/documentation/foundation/progress/publish()
- [P2] `Progress.cancellationHandler` — https://developer.apple.com/documentation/foundation/progress/cancellationhandler
- [P3] `Progress` class overview — https://developer.apple.com/documentation/foundation/progress
- [L1] `rename(2)` / `renameat2` (atomic replace, `RENAME_NOREPLACE`, `EXDEV`) — https://man7.org/linux/man-pages/man2/rename.2.html
- [L2] `nfs(5)` (`hard`: retried indefinitely; `intr` ignored after 2.6.25) — https://man7.org/linux/man-pages/man5/nfs.5.html
- [L3] LWN, "TASK_KILLABLE" (merged in 2.6.25; "fatal signals will interrupt the sleep"; NFS client converted) — https://lwn.net/Articles/288056/
- [M1] macOS `rename(2)` (`renamex_np`, `RENAME_EXCL`, `RENAME_SWAP`), third-party mirror of the Xcode man pages — https://keith.github.io/xcode-man-pages/rename.2.html
- [M2] macOS `fsync(2)` (`F_FULLFSYNC`), same mirror — https://keith.github.io/xcode-man-pages/fsync.2.html
- [S1] `std::fs::rename`, platform-specific behaviour — https://doc.rust-lang.org/std/fs/fn.rename.html
- [I1] Google Security Blog, "Learnings from kCTF VRP's 42 Linux kernel exploits submissions" (2023-06-14) — https://security.googleblog.com/2023/06/learnings-from-kctf-vrps-42-linux.html
- [I2] moby `profiles/seccomp/default.json`: `io_uring_*` present at tag v24.0.0, absent at v25.0.0 (compared by fetching both) — https://github.com/moby/moby/blob/v25.0.0/profiles/seccomp/default.json

**Experiment.** `/tmp/claude-0/s/696068242576/scratchpad/litigation/m08/exp.rs` (throwaway, std only; rustc 1.97.0, Linux 6.18, 4 cores). It blocks a thread in `open(2)` on a FIFO with no writer, cancels, declares the worker abandoned after a 300 ms grace, then runs 4 workers over 500 000 simulated entries (two atomic increments each, plus one real one-byte file written per 25 entries) with a 10 Hz sampler. Observed: abandonment reported at 300 ms; 4 snapshots for 500 000 entries; process exit status 0 with the blocked thread never joined. To falsify: rerun it. It is a stand-in for a dead mount, not a test on one, and it was not run on macOS or Windows.
