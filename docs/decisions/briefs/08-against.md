# Motion 08 — brief AGAINST: the unit of a job is a process, not a thread

**Summary.** The proposition's pipeline (blocking I/O, bounded stages, coalesced
progress, cooperative tokens, temp-then-rename) is right and I keep all of it;
what is wrong is the *container*: a thread cannot be killed, cannot crash
alone, and cannot clean up after — or be cleaned up after by — the thing that
started it, and the motion's promises of cancellation, "other jobs continue"
and crash-safe output are exactly those properties.
I champion **one supervised worker process per job, with the proposition's
thread pipeline running inside it**, and a job contract that is a serialisable
message protocol from day one. The boundary is cut where traffic is thinnest —
a job's spec, a few progress samples per second, the occasional prompt — so no
payload byte ever crosses it.

All web sources were fetched on 2026-12-24. No rulings exist yet in
`docs/decisions/0*.md`; interactions with unruled Motions 03 and 07 are noted
where they matter.

## 1. What the proposition gets right

- **No async runtime.** File I/O has no readiness model; Tokio's own docs say
  it "will use ordinary blocking file operations behind the scenes … using the
  `spawn_blocking` threadpool"
  ([tokio::fs](https://docs.rs/tokio/latest/tokio/fs/index.html)).
  Drop-cancellation does not cancel a blocked `write`. I do not defend that
  alternative.
- Bounded pipeline with back-pressure; parallelism from format × device;
  progress in bytes *and* entries coalesced before it leaves the engine;
  cooperative tokens at chunk granularity as the *first* cancel mechanism;
  park-on-prompt; temp names + rename; platform job facilities as views.
- On **Windows**, a stuck synchronous call can be cancelled per thread:
  `CancelSynchronousIo` "marks pending synchronous I/O operations that are
  issued by the specified thread as canceled"
  ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelsynchronousio)).
  "Abandon the worker" is weaker than Windows requires; the proposition should
  use this whatever the ruling.

## 2. Where the proposition is wrong

**(a) "Abandoning the worker" is a leak with a nicer name.** Rust has no thread
kill. On Linux there is no per-thread equivalent of `CancelSynchronousIo` for
filesystem waits: an NFS mount is `hard` by default ("NFS requests are retried
indefinitely", [nfs(5)](https://man7.org/linux/man-pages/man5/nfs.5.html)) and
since 2.6.25 "only SIGKILL can interrupt a pending NFS operation"
([nfs(5), older text](https://linux.die.net/man/5/nfs);
[LWN on TASK_KILLABLE](https://lwn.net/Articles/288056/)). SIGKILL is
process-wide. So the only thing that releases a thread stuck on a dead NFS
server is killing its process — and the proposition has put the UI in that
process. The abandoned thread keeps its descriptors, its buffers, and its temp
file; if the server returns it wakes up *after its job has ended*, running
cleanup with no job to report errors to. That is precisely "swallowing an error
into a fallback".

**(b) "Crash-safe" is promised but the crash takes the janitor with it.**
Temp-then-rename guarantees no half-file under a final name. It does not say who
deletes the temps. In-process, a crash kills every job in every window, and
nothing is alive to tidy; the proposition silently needs a journal and
next-launch recovery, and never mentions them.

**(c) "Native Rust" does not mean "cannot take the process down".**
[GHSA-q7v9-x93c-xqv3](https://github.com/advisories/GHSA-q7v9-x93c-xqv3)
(the `zip` crate, ≥ 1.3.0 < 9.0.0, published 2026): "A 112-byte archive
terminates the extracting process with `SIGABRT` through this infallible
allocation"; it "is not caught by `catch_unwind()`", and "wrapping `extract()`
in `catch_unwind` inside a spawned thread with `panic = "unwind"` produces the
identical outcome." Stack overflow behaves the same. I reproduced both (§7).
That is the *floor* backend. The platform backends Motion 07 wants are C/C++:
Windows' bundled libarchive alone had CVE-2024-20696 and CVE-2024-20697, the
latter a heap out-of-bounds reached by "enticing a target user into extracting
a crafted RAR archive"
([ZDI](https://www.zerodayinitiative.com/blog/2024/4/17/cve-2024-20697-windows-libarchive-remote-code-execution-vulnerability)).
An archive manager's whole job is feeding attacker-shaped bytes to parsers.
Chromium's Rule of 2 — "pick no more than 2 of" untrustworthy inputs, unsafe
implementation language, high privilege — names a sandboxed utility process
(its example is the Safe Browsing ZIP analyser) as the remedy
([rule-of-2.md](https://chromium.googlesource.com/chromium/src/+/main/docs/security/rule-of-2.md)).

**(d) It forces a second engine.** Motion 07's own proposition has platform
backends "isolated so that a crash or hang in one cannot take down the app"
(helper process). Combine that with Motion 08's in-process engine and either
50 GB of decompressed payload is piped from helper to app to disk, or the
helper writes the files itself — at which point it *is* a job worker, with its
own progress relay, cancel path and prompt path, and the project has two job
contracts. One boundary, at the job, serves both motions.

## 3. The alternative

```
crates/
  diogenes-job-proto/    JobSpec, JobCommand, JobEvent, JobEnd — serde only, no I/O
  diogenes-job-engine/   run_job(): the proposition's pipeline, unchanged
  diogenes-job-host/     JobHost, WorkerProcessJobHost, InProcessJobHost, StagingJournal
  diogenes-job/          bin: the worker; no UI toolkit linked
```

```rust
// ---- diogenes-job-proto: the contract is data, because three consumers need it as data:
// ---- the worker pipe, the automation surface (D-Bus / AppleScript / COM job objects),
// ---- and golden-transcript tests.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSpec {
    pub id: JobId,
    pub kind: JobKind,                  // Extract | Add | Delete | Test | List
    pub backend: BackendChoice,         // Motion 07 planner output, with its recorded reason
    pub staging: StagingPlan,           // chosen and journaled by the supervisor BEFORE spawn
    pub conflicts: ConflictPolicy,      // Ask | Overwrite | Skip | KeepBoth
    pub pipeline: PipelineHints,        // parallelism caps, fsync policy: overridable defaults
    pub on_supervisor_loss: OnSupervisorLoss,   // AbortAndClean (default) | FinishHeadless
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobCommand { Pause, Resume, Cancel, Answer { prompt: PromptId, answer: PromptAnswer } }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobEvent {
    Started { backend: BackendId, plan: PipelinePlan },   // why this parallelism: inspectable
    Progress(ProgressSample),                             // bytes + entries, coalesced in-worker
    Prompt { id: PromptId, question: PromptQuestion },    // job parks; others continue
    Diagnostic(JobDiagnostic),                            // skipped entry, fallback taken, …
    Entries(EntryBatch),                                  // List jobs
    Finished(JobOutcome),                                 // Completed | Cancelled | Failed(JobError)
}

/// What the *supervisor* concludes. A superset of what any worker can say about itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobEnd {
    Reported(JobOutcome),
    WorkerDied { exit: WorkerExit, backend: BackendId, last_entry: Option<EntryPath> },
    Killed { waited: Duration, why: KillReason, staging_left: Option<StagingDebt> },
}

// ---- diogenes-job-engine: one engine, transport-agnostic.
pub trait JobLink: Debug {
    fn emit(&mut self, event: JobEvent);
    fn poll(&mut self) -> Option<JobCommand>;                       // checked at chunk granularity
    fn park(&mut self, prompt: PromptId) -> Result<PromptAnswer, Cancelled>;
}
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink) -> JobOutcome;

// ---- diogenes-job-host: lives in the app; feeds Motion 03's "messages" via the realiser's waker.
pub trait JobHost: Debug {
    fn start(&self, spec: JobSpec, events: JobEventSink) -> Result<JobHandle, JobStartError>;
}
#[derive(Debug)] pub struct WorkerProcessJobHost { worker_exe: PathBuf, cancel_grace: Duration, journal: StagingJournal }
#[derive(Debug)] pub struct InProcessJobHost;   // run_job on a thread: tests, debugging, explicit override
#[derive(Debug, Clone, Copy)] pub enum JobIsolation { WorkerProcess /* default */, InProcess }
```

The worker's `main` is: read one `JobSpec` frame from stdin, call `run_job`
with a `StdioJobLink`, exit. Transport is length-prefixed frames over the
child's stdin/stdout — `std::process` only, identical on all four platforms.
There is no protocol versioning: the worker ships in the same bundle
(`Contents/Helpers/` on macOS, beside the `.exe` on Windows, `libexecdir` on
Linux) and a build-id handshake refuses anything else.

`InProcessJobHost` is not a second engine; it is the same `run_job` behind a
channel-backed `JobLink`. It exists because "a good default is a default, not
a ceiling": a caller may choose `JobIsolation::InProcess`, and that choice is
recorded on the job.

**Cancellation ladder.** `Cancel` → cooperative token (the proposition's
mechanism, normally sufficient) → after `cancel_grace` (default 3 s,
overridable) the host kills the worker → the host removes the staging
directory itself, or, if the volume is unreachable, records a `StagingDebt`
and tells the user which path remains. Pause stays cooperative; suspending a
process that holds file handles is not a pause.

## 4. Failure scenarios

**A. GNOME and macOS — one bad archive kills an unrelated 40-minute job.** The
app is one process with three windows: on GNOME because `GApplication` forwards
later launches to the "primary instance"
([GIO docs](https://docs.gtk.org/gio/class.Application.html)), on macOS because
one process owns every document window. Window 1
is 40 minutes into adding 50 GB to an archive. In window 3 the user opens a
downloaded 112-byte ZIP that hits GHSA-q7v9-x93c-xqv3 (or any parser bug of
that class in any backend). *Proposition:* `SIGABRT`; all three windows vanish;
window 1's job is gone and its temp output remains until some future launch
notices. *Alternative:* the worker for window 3 dies; the host reports
`WorkerDied { exit: Signal(SIGABRT), backend: rust-zip, last_entry }`, deletes
that job's staging, feeds the crash into Motion 07's backend health ("working"
becomes observable instead of assumed), and offers the next backend. Window 1
never notices. (KDE is exposed to the same failure whenever two windows share a
process; whether they do is for the KDE frontend motion.)

**B. KDE Plasma (any Linux) — extract to an NFS home, server goes away, user
presses Cancel.** *Proposition:* the writer thread is in a killable-only wait; the
token is never checked; the engine "abandons" it. The job shows as cancelled
while a thread still owns an open temp file. Each retry adds another. Nothing
short of quitting the app — and every other job — frees them. *Alternative:*
after the grace period the host sends SIGKILL, which is the one signal the NFS
client honours; the kernel closes the descriptors; the job ends as
`Killed { why: CancelGraceExpired, staging_left: Some(..) }` and the debt is
retried when the mount returns.

**C. Windows 11 — a platform backend that must be isolated anyway.** The
planner picks a platform facility for RAR. Per Motion 07 it runs in a helper.
*Proposition:* 50 GB crosses a pipe into the app's writer threads, or a second,
helper-side job path is built. *Alternative:* the job worker loads the platform
backend directly; isolation is already there; bytes go archive → worker → disk.

**D. macOS — the app itself dies mid-job** (a realiser bug, a force-quit).
*Proposition:* temps orphaned. *Alternative:* the worker's control pipe reaches
EOF; per `on_supervisor_loss` it aborts and deletes its staging (verified on
Linux only, §7) or finishes headless. Apple's own guidance on separating
crash-prone functionality into another process is that "if it crashes, the rest
of the application is not affected"
([Creating XPC Services](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html)).

## 5. What the judge is asked to decide — my answers

- **Execution model.** One worker process per job; inside it, threads and
  blocking I/O exactly as the proposition describes. Never one process per
  entry.
- **Contract.** `JobSpec` / `JobCommand` / `JobEvent` / `JobEnd` above:
  serialisable, closure-free. Predicates ("only `*.txt`") must be data — which
  the automation surface in VISION.md needs regardless. Cancel has a bounded
  latency and an honest outcome (`Cancelled` vs `Killed`).
- **Many-small vs one-huge.** The proposition's policy, inside the worker.
  Boundary traffic is independent of entry count: coalesced progress, prompts,
  batched diagnostics.
- **Crash-safety promised.** (1) Never a partial file under a final name.
  (2) Staging is known to the supervisor before the worker exists, so there is
  always a survivor who knows what to delete: worker dies → host cleans now;
  host dies → worker cleans; both die → next-launch sweep of the journal.
  (3) Not promised: power-loss durability of completed output beyond the
  job's stated `fsync` policy.

A corollary worth having: `diogenes-job` is also the headless entry point that
file-manager context menus, Shortcuts actions and CI transcript tests need,
with no window and no toolkit loaded.

## 6. Costs, and evidence against my own side

- **KDE went the other way for local files.** KIO moved its `file` worker
  in-process (Frameworks 5.95), and its per-command socket serialisation was
  later called pure overhead; KIO 6.28 took 1616 ms to copy 5000 × 4 KB files
  against `cp`'s 81 ms
  ([KDE blog, 2026-07-28](https://blogs.kde.org/2026/07/28/making-kio-copy-many-files-fast/)).
  That cost came from a boundary crossed *per file*; the fix that reached 88 ms
  was a *batch* command — one crossing for many files, which is the granularity
  I propose. The same post says other protocols "stay out-of-process for
  robustness", and in the design discussion a KIO developer objected that
  in-process "means we no longer have process isolation"
  ([T12214](https://phabricator.kde.org/T12214)). KIO's local-file peer is a
  trusted kernel; an archive parser's peer is the archive.
- **Kill is not magic.** A Linux thread in an uninterruptible local-disk wait
  ignores SIGKILL until the I/O returns, and on Windows "the terminated process
  cannot exit until all pending I/O has been completed or canceled"
  ([TerminateProcess](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess)).
  Scenario B is specifically killable waits (NFS). What the process model
  guarantees everywhere is that the stuck thing is *not the app*.
- **Bytes that must reach the UI process** (Windows drag-out served as a
  stream, Quick Look or thumbnail previews) pay one pipe copy.
- **Spawn cost** is measured only on Linux (§7). Windows process creation is
  slower and unmeasured here; if single-entry previews feel it, the remedy is
  a warm worker per open archive — a policy change, not a contract change.
- **macOS App Sandbox.** A child "always inherits its sandbox from the parent"
  and an embedded helper must carry only `app-sandbox` + `inherit`
  ([Apple DTS](https://developer.apple.com/forums/thread/706390)). I did
  **not** verify whether access granted by an open panel *after* a child was
  spawned reaches that child; per-job spawning happens after the grant, but
  this needs an experiment and a `docs/research/` entry before it is relied on.
- A wire schema to maintain, a helper to sign, two processes to debug.
  `InProcessJobHost` exists partly for the last.

The costs are real but they are one-time and mechanical. Retrofitting a process
boundary later is not: it fails the moment a job spec holds a closure or a job
shares an `Arc<Mutex<_>>` with the UI. The contract's shape is what this
motion rules on, and it is the part that cannot be changed cheaply afterwards.

## 7. Evidence produced for this brief

Throwaway experiment, `rustc 1.97.0 -O`, Linux 6.18, no dependencies:
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m08/exp.rs` (session
scratch; may not persist). What was run and seen:

| Probe | Result |
|---|---|
| Job thread inside `catch_unwind` does a 2⁴⁶-byte `Vec::with_capacity` (under `ulimit -v 4000000`) | Whole process exits with SIGABRT: "memory allocation of 70368744177664 bytes failed"; code after `join()` never runs |
| Job thread inside `catch_unwind` overflows its stack | Whole process SIGABRT: "has overflowed its stack" |
| Same two faults in a child process | Parent observes the signal and continues |
| Spawn + exit + wait of a worker, 200 runs | median 1.7 ms, p95 2.2 ms |
| Worker streams 500 000 length-prefixed 100-byte entry records to parent over a pipe | 49 MiB in 24 ms (1 000 000: 56 ms) |
| Worker blocked forever; parent kills it, then removes its staging directory | 0.9 ms, staging gone |
| Parent `abort()`s; worker sees stdin EOF | worker removed its own staging and exited |

Not verified by experiment: anything on Windows or macOS (sources only), and
NFS kill behaviour (man pages and LWN only).

Corroboration, not argument: 7-Zip's file manager builds `CompressCall.cpp`,
whose `Call7zGui` creates a `7zG.exe` process for add/extract/test
([makefile](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/FileManager/makefile),
[CompressCall.cpp](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/Common/CompressCall.cpp)).
