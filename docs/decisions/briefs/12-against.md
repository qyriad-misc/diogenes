# Brief 12, against: split the job vocabulary by reader, now

**Summary.** Four of the seven provisional resolutions (C1, C3, C5, C7) remove a
contradiction by relocating a type, re-exporting it or adding an argument, which makes
the contradiction stop being *visible* to the compiler and to `layout --check` without
making it stop being *true*. I champion one alternative with one rule, "a type lives
with whoever must read it": job *supervision* vocabulary is generic and stays in
`diogenes-job-proto`, archive *work* vocabulary moves to a layer above it, the candidate
set is a static table the engine resolves ids against, and every request from outside a
window carries its origin. I concede C2, C4's placement and C8's shape, and ask for the
rest now because M0.2b is the package that writes these types and the roadmap already
prices a later change ("cheap to change in the first week and expensive by M2").

External facts below are as of 2026-12-25; KDE sources are `master` on invent.kde.org.

## Conceded

- **C2.** `JobStageContext` is declared in `diogenes-archive` and constructed by the
  engine. A backend must name it without linking the engine; nothing better exists. One
  request: it needs a public constructor for a detached context, or every backend
  crate's own tests dev-depend on the engine.
- **C4, the placement.** `JobObserver` belongs in `diogenes-job-proto`. I contest only
  the reason given ("it names only proto data"), which is true by name and false by
  content while proto's data is archive data, and the re-export, which serves nobody.
- **C8, the shape.** A platform job facility as a view of store state is right, and KDE
  shows it is the *only* reading that works: `KJob::kill()` finishes the job at once
  when `doKill()` returns `true`
  ([kjob.cpp](https://invent.kde.org/frameworks/kcoreaddons/-/blob/master/src/lib/jobs/kjob.cpp),
  `KJob::kill`), while 0008's cancel ladder may take `cancel_grace` and then clean
  staging. The tracker entry has to follow the store, not the callback's return value.
- The cycles are real, both must be broken in M0, and "the job boundary is data" is
  the right rule to break them by.

## The alternative

The consolidation rejects a split because "0008's job kinds are archive verbs". The
kinds are in `JobSpec`, which nothing in the UI closure reads. The line is not through
the kinds; it is between what a **supervisor, a view and a commander** read (state,
progress, prompts, control, how it ended) and what a **requester and a consumer** read
(the spec, the listing, the backend resolution).

```
diogenes-job-proto      serde + std                    generic: supervision, prompts, control, wire paths
diogenes-archive-model  → job-proto                    archive data (it uses JobWirePath, as 0007 D2/D5 wrote it)
diogenes-archive-job    → job-proto, archive-model     NEW: what an archive job is asked and reports; the worker's wire
diogenes-archive        → archive-job                  traits, chain resolution, JobStageContext, ArchiveCandidateSet
diogenes-backend-<id>   → archive
diogenes-backend-set    → archive, each backend-<id>   NEW: one static table; holds 0009 D4.3's cfg rows and its one feature
diogenes-job-engine     → archive, backend-set
diogenes-job-host       → archive-job; engine only for InProcessJobHost
diogenes-store          → job-proto                    allow-listed, and now true to the reason written beside it
```

No type is re-exported anywhere. Each ruled type that names another sits above it.

```rust
// ── diogenes-job-proto ── serde + std and nothing else: 0008 §2's column, as written ──
pub struct JobWirePath { .. }  pub enum JobWireOsString { .. }  pub struct JobAccessGrant(..);  // where 0008 §3 lists them
pub enum   JobControl { Pause, Resume, Cancel }             // all a tracker entry or taskbar button can ask
pub struct JobItemLabel(pub String);                        // for showing; never parsed, never fed back
pub struct JobProgressSnapshot { pub bytes: JobAmount, pub entries: JobAmount,
                                 pub current_item: Option<JobItemLabel>, pub bytes_per_second: Option<u64> }
pub enum   JobEvent { Hosted { .. }, StateChanged(JobState), Progress(JobProgressSnapshot),
                      PromptRaised(JobPrompt), PromptWithdrawn(JobPromptId),
                      Diagnostic(JobDiagnostic), Finished(JobOutcome) }
pub enum   JobPromptQuestion { Conflict { existing: JobFileFacts, incoming: JobFileFacts },
                               Password { for_item: Option<JobItemLabel>, attempt: u32 },
                               EntryFailed { item: JobItemLabel, error: JobFailure } }
pub struct JobFileFacts { pub label: JobItemLabel, pub path: Option<JobWirePath>,
                          pub size: Option<u64>, pub modified_utc: Option<JobTimestamp> }
pub struct JobFailure { pub what: String, pub to: Option<JobItemLabel>, pub remedy: Option<String> }

/// What a job reports that only its own domain can read. Library code moves it and prints it.
pub struct JobDomainReport(Box<dyn JobDomainValue>);        // downcast_ref::<T>() at the app's typed edge
pub trait  JobDomainValue: Any + Debug + Send {}

pub trait JobObserver: Debug + Send + Sync {
    fn progress(&self, snap: &JobProgressSnapshot);         // latest-wins
    fn event(&self, event: &JobEvent);                      // FIFO
    fn report(&self, report: JobDomainReport);              // FIFO, in one order with `event`
    fn ended(&self, end: &JobEnd);                          // once, last
}

// ── diogenes-archive-job ── serde + std; every type that crosses the WORKER boundary ──
pub struct JobSpec { .. }  pub enum JobKind { .. }  pub struct JobExecutionPlan { .. }   // as ruled, moved whole
pub enum ArchiveJobReport {
    Planned { backend: BackendId, resolution: BackendResolution, plan: JobExecutionPlan },
    Entries(JobEntryBatch),
    Diagnostic(ArchiveJobDiagnostic),             // the six variants of 0008 A2(4)
    Committed { archive: JobArchiveFingerprint }, // 0008 A7
    Failed(JobError),                             // typed; the generic JobOutcome::Failed follows it
}
pub enum JobFrame { Job(JobEvent), Archive(ArchiveJobReport) }   // the worker's stdout frame; JobLink::emit takes it

// ── diogenes-archive / diogenes-backend-set / diogenes-job-engine ── (C3) ──
pub struct ArchiveCandidateRow { pub candidate: ArchiveCandidateName, pub linkage: ArchiveCandidateLinkage }
pub enum   ArchiveCandidateLinkage { Backend(fn() -> Box<dyn ArchiveBackend>),
                                     Delegate(fn() -> Box<dyn ArchiveOperationDelegate>),
                                     NotInThisBuild { because: &'static str } }   // "feature kde-kio-archive is off"
pub struct ArchiveCandidateSet(pub &'static [ArchiveCandidateRow]);
pub static LINKED_ARCHIVE_CANDIDATES: ArchiveCandidateSet = ..;                   // diogenes-backend-set
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink) -> JobOutcome;              // 0008 §3's signature, kept
pub fn run_job_among(spec: JobSpec, link: &mut dyn JobLink, candidates: &ArchiveCandidateSet) -> JobOutcome;

// ── diogenes-store ── (C7, C8) ──
pub enum Intent { ..,
    OpenRequested       { location: DocumentLocation, origin: RequestOrigin },
    OperationRequested  { operation: OperationId, document: Option<DocumentId>,
                          arguments: Vec<(ParamId, ParamValue)>, origin: RequestOrigin },
    JobControlRequested { job: JobId, control: JobControl },
}
pub enum Message { .., JobReported { job: JobId, report: JobDomainReport } }      // `update` never opens it
```

Carrying the app's domain erased through library code and matching it at the app's
typed edge is not a new idea here: it is 0001 D2.2's rule for ids, applied to job
reports. 0003 D3 already says `update` "does not look inside" a listing batch.

## Rulings asked, item by item

| | Ruling | Types, and where |
|---|---|---|
| **C1** | Break the cycle by direction, not relocation. `archive-model → job-proto`. | `JobWirePath`, `JobWireOsString`, `JobAccessGrant` in `diogenes-job-proto` (where 0008 §3 put them). `JobArchiveFingerprint`, `EntryIndependence` in `diogenes-archive-model` (conceded: they are archive facts). No re-exports. |
| **C2** | Conceded. | `JobStageContext` in `diogenes-archive`. |
| **C3** | The candidate set is a static table of ids; the engine resolves against it; `run_job` keeps its ruled signature. | `ArchiveCandidateSet`, `ArchiveCandidateRow`, `ArchiveCandidateLinkage` in `diogenes-archive`; `LINKED_ARCHIVE_CANDIDATES` in `diogenes-backend-set`; `run_job`, `run_job_among` in the engine; `BackendRefusal::NotLinked { because }` added. |
| **C4** | Conceded as to crate; no re-export; one method added. | `JobObserver`, `JobDomainReport` in `diogenes-job-proto`. |
| **C5** | Split now. The allow-list keeps `store → job-proto`, and gains, *said out loud*, `store → archive-model` for `EntryTable`'s `EntryRef` and `Ingest` (0003 A14), with the gallery's one collection as that edge's test. | `JobSpec`, `JobKind`, `JobExecutionPlan`, `JobPlanOverrides`, `JobError`, `ArchiveJobReport`, `ArchiveJobDiagnostic`, `JobFrame` in `diogenes-archive-job`. |
| **C7** | Both variants stay; they become one path. `OpenRequested` is defined as `OperationRequested` for the definition's open operation (the one the `StandardActionRole::Open` action performs) with `[location]`; one library function admits both. Whether anyone may be asked is a function of `origin`, never of which variant arrived. | `RequestOrigin` (0006 D1.3's `OpenOrigin` list, renamed because it is no longer only about open) in `diogenes-store`. |
| **C8** | Conceded as to shape; narrow the payload. | `Intent::JobControlRequested { job, control: JobControl }`; `JobControl` in `diogenes-job-proto`, `From<JobControl> for JobCommand`. |

## Why the provisional resolutions cost more later

**1. C5's test can be run today, and it fails.** The criterion is "if [the gallery]
must fabricate archive values, split proto". 0008 §3 gives
`JobProgressSnapshot::current_entry: Option<EntryPath>`, and 0007 D6 gives `EntryPath`
five fields (`stored`, `alternates`, `decoded`, `decoding`, `hazards`). A gallery job
view that shows a current-item line must construct one; a gallery that passes `None`
has not exercised the feature, and 0004 D7 says what that means. The same reading finds
four more places (`Planned`, `Entries`, the six diagnostics of 0008 A2(4),
`WorkerDied { backend, last_entry }`), and a fifth by inference: `JobError`, which 0007
D4.4 makes carry "both views". 0009 named the test; it did not say the test had to be
waited for. The roadmap runs it in M3.I, one milestone *after* M2.M writes the KDE job
view and prompts against the fused types.

**2. Re-export is how C1 and C5 pass the check without satisfying it.**
`layout --check` reads `cargo metadata` (0009 D4.4). Verified by experiment
(`/tmp/claude-0/s/696068242576/scratchpad/litigation/m12-against/reexport`, cargo
1.97.0): a crate whose only edge is to `proto` reads and mutates
`current_entry.decoded` of the model crate's `EntryPath`, and `cargo metadata` reports
the single edge `store → proto`. Worse, the store must *name* `EntryRef` and
`EntryRecord` (0003 A14), which needs either a second edge the proposition's allow-list
does not have, or proto re-exporting the data crate, which the check cannot see. And
under C1 the declaration of a `Job…` type sits in `diogenes-archive-model`: CLAUDE.md's
"compilers and editors display the declaration, not the alias" cuts against the
proposition here.

**3. C3 makes the registry the one input to a job that is not data, and lets hosts
build it differently.** 0008 §1.3 promises "same `JobSpec` and fixture ⇒ same
discrete-event sequence" in both hosts. Under C3 the sequence also depends on an object
graph "built by whoever hosts it", with "which crate builds each platform's registry"
left open and the roadmap's M1 answer being that a composition root registers
`rust-zip`. 0007 D4.8 already assumes otherwise: a foreign candidate hosted in-process
"refuses with `NeedsWorkerIsolation`", which it can only do if the in-process engine
knows the candidate. A third parameter also changes a signature 0008 §1.2 fixed and
roadmap M0.3c promises "ruled". 0008 §2 lets the engine depend on "archive backends";
my reading uses that sentence instead of working round it.

**4. C7 draws its line on the wrong axis.** "A location the platform hands over" versus
"a designed verb" is about whose name the verb has. What the store needs to know is
whether a person is there. The freedesktop activation interface carries `Open` and
`ActivateAction` side by side
([Desktop Entry spec, D-Bus Activation](https://specifications.freedesktop.org/desktop-entry/latest/dbus.html)),
and `KDBusService` delivers them as sibling signals `openRequested` and
`activateActionRequested`
([kdbusservice.h](https://invent.kde.org/frameworks/kdbusaddons/-/blob/master/src/kdbusservice.h)):
one is the proposition's "location", the other its "designed verb", and both are
started by a person. Meanwhile `OperationRequested` has no origin, and 0008 routes
"automation, CLI" as `Unattended`.

## Failure scenarios

**A. KDE and GNOME, "Extract To…", a name conflict (C1, C5).** KDE's stock dialog is
`KIO::RenameDialog(parent, title, src, dest, options, sizeSrc, sizeDest, ctimeSrc,
ctimeDest, mtimeSrc, mtimeDest)`
([renamedialog.h](https://invent.kde.org/frameworks/kio/-/blob/master/src/widgets/renamedialog.h));
Ark calls it from `OverwriteQuery::execute`
([queries.cpp](https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/queries.cpp)).
It wants URLs, sizes and times. 0008 names the operands of `Conflict { existing,
incoming }` and does not shape them; with proto on top of the data crate the shape
nearest to hand is archive metadata, and nothing forbids it. Then
`diogenes-realise-kde` receives `ArchiveReported<EntryTimestamp>` whose zone may be
`LocalUnspecified` ("DOS time: 2 s, no zone", 0007 D6) and must decide what `mtimeSrc`
is. So must three other realisers, and nothing makes four of them agree: if one reads
the zone-less time as UTC and one as local, the same zip's conflict dialog says
"incoming is newer" on GNOME and "older" on KDE. No rule stops a realiser from
deciding this, because it is not an *idiom* decision (0001 D4.4); it is archive
semantics in toolkit crates. In the alternative
the engine computes `JobFileFacts::modified_utc` once and no realiser can name
`EntryTimestamp`.

**B. Sandboxed macOS, a Finder-made zip; Linux, a `.rar` (C3).** A sandboxed macOS
build runs every job `InProcess` (0008 Deferred 1). 0007's shipped rule sends
*Extract all* of a zip with AppleDouble entries to `macos-ditto`, because `ditto`
restores what `__MACOSX` holds ("PKZip extraction will automatically find these
resources", `ditto(1)` as mirrored at <https://ss64.com/mac/ditto.html>), and keeps
that rule until `MacosAppleDoubleMerge` is proven on a real Mac. Under C3 the
in-process registry is whatever `archiver-macos` assembled; if that is the floor, the
rule falls to `otherwise`, the unproven path it exists to avoid, on exactly the build
where in-process is the normal case. On KDE or GNOME, a worker that cannot start falls
back in-process by default (0008 §1.5); a `.rar`'s chain is `[libarchive]`; a
floor-only registry has no such candidate and no ruled refusal says so. The nearest
existing one, `Absent { looked_for, error }`, would tell the user libarchive is
missing when it is installed. In the alternative both hosts resolve
against one table: the delegate runs on macOS, and Linux reports `NeedsWorkerIsolation`
beside the worker's start error, which is true and actionable.

**C. Windows 11, unpackaged, Explorer's "Extract Here" (C7).** Without identity the
verbs are "static registry verbs that invoke the CLI" (0005 D8.2), and a CLI subcommand
is the operation id (0002 D2). Under the proposition that is a designed verb, so
`OperationRequested`, so nothing is asked and the job is `Unattended`: a conflict
"resolves as `Skip` with a `JobDiagnostic`" (0008 §3). A person standing at Explorer
gets files silently not extracted, though 0002 D6.3 plainly expects "an extract started
from the file manager" to be shown somewhere. The association's `open` verb has the
same split: spelled `diogenes.exe "%1"` it is `OpenRequested` and
`OpenDisposition::Ask` can ask; spelled `diogenes.exe open "%1"` it cannot. In the
alternative the generated verb passes `RequestOrigin::FileManager`, and attendance
follows.

## Costs, and conflicts this forces

- Two more crates. One downcast in `archiver-core`, checked at run time; a binary hosts
  one domain, so it fails only if the composition root is wrong, with a message.
- A label and a rich path now both exist (`JobItemLabel` in progress, `EntryPath` in
  reports). That is a parallel family, deliberately.
- It amends listings, not behaviour: **0008 §3** (`JobEvent` loses `Planned`/`Entries`
  to `ArchiveJobReport`; `current_entry` and `WorkerDied`'s two fields become labels;
  `JobObserver` gains `report`; `JobLink::emit` takes `JobFrame`); **0003 D3** (one
  `Message` variant); **0009 D4** (two crates; D4.3's cfg rows move into
  `diogenes-backend-set`, and `diogenes-job` forwards its one feature); **0002 D7.5**
  (`origin` added); **0006 D1.3** (`OpenOrigin` renamed); **0007 D4**
  (`BackendRefusal::NotLinked`). The proposition amends 0008 §1.2 and adds an intent;
  neither side leaves the rulings untouched.
- It does **not** make the store archive-free: `EntryTable` and `Ingest` still name
  `EntryRef` and `EntryRecord`. I ask only that this edge be listed under its own
  reason instead of hiding inside the proto edge.

If the judge takes one thing: rule C5 by reading 0008 §3 against 0004 D7 today, rather
than scheduling the reading for M3.
