# Motion 12 — brief FOR: adopt the consolidation's resolutions C1–C5, C7, C8, sharpened in six places

**Summary.** Each of the seven provisional resolutions is the smallest change that makes two rulings true at once, and each puts a type in the lowest crate that every one of its users may already see; none adds a crate or a type parameter. I sharpen six of them so that M0 can copy them without asking: a concrete shape for `JobStageContext`, one builder for the candidate registry, a rule for what a trait in the proto crate may be, a mechanical tripwire for C5 in place of "revisit if", a stated dividing line for the two "open" intents, and a narrower type on C8's intent. The alternative the motion invites, splitting `diogenes-job-proto` now, tidies C1 and leaves C5's edge exactly where it is, because the store implements `JobObserver` over `JobEvent` and by ruling already holds archive types of its own.

## What binds, and what this motion amends

I reargue nothing. Five placements written in rulings cannot all hold, and adopting the proposition amends them; the judge should say so in each record:

- 0008 §1.2 and §3 fix `run_job(spec, link)`; C3 adds a parameter.
- 0008 §2 lets the engine depend on "proto, archive backends"; under C3 it depends on the trait crate and links no backend crate, as 0009 D4.3 already assumed.
- 0008 §3 lists `JobStageContext` under the engine and `JobObserver` under the host; C2 and C4 move the declarations down and keep the names.
- 0008 §6 has facilities "attached … to a `JobHandle`"; C8 replaces that sentence.
- 0003 D3's `Intent` gains one variant (C8).

Nothing here depends on Motion 11, except that C7's "one app function" lives wherever that motion puts the app's handler.

## What I changed, and why

1. **C2.** `JobStageContext` is a concrete struct with a public constructor over shared counters and a `JobStageControl` trait object. *Why:* 0007 D3 writes `cx: &JobStageContext` and 0008 §3 writes `impl JobStageContext`, so it is a type with inherent methods; and a backend's corpus test (0007 D8) needs one without the engine.
2. **C3.** The registry holds objects keyed by the ids the wire already carries, and is built by **one** function per platform, called by the worker's `main` and by the composition root for `InProcessJobHost`. *Why:* it answers what `ARCHITECTURE.md` leaves open ("Which crate builds each platform's registry").
3. **C4.** Proto may declare a trait only if every signature names proto data alone and no method has a body. *Why:* the exception becomes a rule M0.2b can check.
4. **C5.** "Revisit if the gallery has to fabricate" becomes a check that fails.
5. **C7.** The line between the two intents is *who defined the protocol the request arrived by*, fixed as a table of entry points, with one equality test.
6. **C8.** The intent is `Intent::JobControlRequested { job, control: JobControl }`. *Why:* `JobCommand` also has `Answer`, and a taskbar button must not be able to spell an answer to a prompt; prompts are store state answered by their own intent (0002 D7).

C1 is adopted as written.

## The seam

```rust
// ---- diogenes-archive-model (serde + std) ---------------------------------- C1: DECLARED here
pub struct JobWirePath { pub os: JobWireOsString, pub access_grant: Option<JobAccessGrant> }
pub enum   JobWireOsString { Unix(Vec<u8>), Windows(Vec<u16>) }
pub struct JobAccessGrant(pub Vec<u8>);
pub struct JobArchiveFingerprint { /* 0008 §3 */ }
pub enum   EntryIndependence { Independent, SolidBlocks, Sequential }

// ---- diogenes-job-proto ----------------------------------------------------
pub use diogenes_archive_model::{JobWirePath, JobWireOsString, JobAccessGrant,
                                 JobArchiveFingerprint, EntryIndependence};      // C1: same names, no alias

/// C8. What a platform job facility may ask for. `JobCommand` (0008 §3) is unchanged on the wire.
pub enum JobControl { Pause, Resume, Cancel }
impl From<JobControl> for JobCommand { /* … */ }

/// C4. The delivery half of the protocol: three channels with three loss rules.
pub trait JobObserver: Debug + Send + Sync {
    fn progress(&self, snap: &JobProgressSnapshot);  // latest-wins
    fn event(&self, event: &JobEvent);               // FIFO, never dropped
    fn ended(&self, end: &JobEnd);                   // exactly once, last
}

// ---- diogenes-archive ------------------------------------------------------ C2, C3
pub struct JobCancelled;
pub struct JobStageCounters { pub bytes: AtomicU64, pub entries: AtomicU64 }
/// The slow paths. Implemented by the engine, and by a test double.
pub trait JobStageControl: Debug + Send + Sync {
    fn checkpoint(&self) -> Result<(), JobCancelled>;
    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken;
    fn left(&self, token: JobSyscallToken);
    fn ask(&self, q: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled>;
    fn note(&self, d: JobDiagnostic);
    fn register_child(&self, pid: u32);                                   // 0008 A3
}
#[derive(Debug, Clone)]
pub struct JobStageContext { counters: Arc<JobStageCounters>, control: Arc<dyn JobStageControl> }
impl JobStageContext {
    pub fn new(counters: Arc<JobStageCounters>, control: Arc<dyn JobStageControl>) -> Self;
    pub fn detached() -> Self;                       // never cancels, records nothing: backend tests
    pub fn add_bytes(&self, n: u64);  pub fn add_entry(&self);            // still atomics; no dyn call
    pub fn checkpoint(&self) -> Result<(), JobCancelled>;
    pub fn entering(&self, site: JobSyscallSite) -> JobSyscallGuard<'_>;
    pub fn ask(&self, q: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled>;
    pub fn note(&self, d: JobDiagnostic);
}

/// Ids to code, for the process `run_job` runs in. Three lists: 0007 D1's three roles.
#[derive(Debug, Default)]
pub struct ArchiveCandidateRegistry { /* backends, delegates, appliers: Vec<Arc<dyn …>> */ }
impl ArchiveCandidateRegistry {
    pub fn register_backend(&mut self, b: Arc<dyn ArchiveBackend>) -> Result<(), ArchiveCandidateAlreadyRegistered>;
    pub fn register_delegate(&mut self, d: Arc<dyn ArchiveOperationDelegate>) -> Result<(), ArchiveCandidateAlreadyRegistered>;
    pub fn register_applier(&mut self, a: Arc<dyn DestinationApplier>) -> Result<(), ArchiveCandidateAlreadyRegistered>;
    pub fn backend(&self, id: &BackendId) -> Option<&dyn ArchiveBackend>;
    pub fn delegate(&self, id: &ArchiveDelegateId) -> Option<&dyn ArchiveOperationDelegate>;
    pub fn candidates(&self) -> impl Iterator<Item = BackendCandidate> + '_;    // what ProbeBackends walks
    pub fn appliers(&self) -> impl Iterator<Item = &dyn DestinationApplier> + '_;
}

// ---- diogenes-job-engine ---------------------------------------------------
pub fn run_job(spec: JobSpec, link: &mut dyn JobLink, candidates: &ArchiveCandidateRegistry) -> JobOutcome;

// ---- diogenes-job (gains a library target beside `main`) -------------------
/// The only list of what a platform's build carries. Worker `main` and `archiver-<p>` both call it.
pub fn platform_candidates() -> ArchiveCandidateRegistry;

// ---- diogenes-job-host -----------------------------------------------------
pub use diogenes_job_proto::JobObserver;             // C4: 0008 §3's listing still resolves

// ---- diogenes-store --------------------------------------------------------
pub enum Intent {
    // …
    OpenRequested       { location: DocumentLocation, origin: OpenOrigin },                 // 0006 D1.3
    OperationRequested  { operation: OperationId, document: Option<DocumentId>,
                          arguments: Vec<(ParamId, ParamValue)> },                          // 0002 D7.5
    JobControlRequested { job: JobId, control: JobControl },                                // C8
}
/// C8. What a platform job facility is a view OF. (Shape is G3's to finish.)
pub struct StoreJobState { pub state: JobState, pub progress: Option<JobProgressSnapshot>,
                           pub control_pending: Option<JobControl>, pub ended: Option<JobEnd>, /* … */ }
```

## Item by item

**C1.** Cargo refuses the literal reading ("cyclic package dependency", reproduced below), so a declaration must move. The data crate is the bottom of the engine layer under the same purity rule as proto (serde + std): no rule distinguishes the two homes, only acyclicity. Two of the five are archive facts by content (a fingerprint *of an archive*; independence "stated per ARCHIVE", 0007 D2); the other three are the path type archive vocabulary itself must name (`BackendBuildIdentity.loaded_from`, `ArchiveWholeVerb`, `DestinationApplier::prepare`). Declaration and re-export are spelled the same, so "names that survive tooling" holds trivially.

**C2.** A backend must name the context without linking the pipeline, the planner and the commit primitives. Proto cannot hold it: it has atomics and a blocking `checkpoint`, and proto is wire data. The trait crate is the only crate both the engine and every backend see. The split inside the struct keeps 0008's promise: `add_bytes` is an atomic increment with no message and no allocation; only the rare paths go through the trait object.

**C3.** Should the registry be "data (ids resolved by the worker)"? It already is, where data belongs: `JobSpec.backend` carries `BackendCandidate` ids and nothing else crosses the wire. But an id must become a `&dyn ArchiveBackend` in some process, and `run_job` "knows nothing about where it runs" (0008 §1.2). The choices are a hidden global filled at link time, the engine linking every backend crate (KIO core and the one Cargo feature in the engine, where 0009 D4.3 gives both to `diogenes-job`), or an argument. The argument states intent in the signature, lets M0.3c's "fake backend in tests" in by the front door, and is the owner's "a default is not a ceiling". One builder matters because host-equivalence (0008 §1.3: same spec, same events) presupposes the same candidates, and because 0007 D4.8's refusal, `NeedsWorkerIsolation` "unless a `JobOverride` rule names it", is only sayable about a foreign candidate that *is* registered in-process.

**C4.** The trait's comments are protocol: latest-wins, FIFO, exactly-once (0008 §3, taken from the proposition's brief as "two outbound channels with different loss semantics"). It names only proto data. The alternatives are a second allow-listed edge that puts the host crate, and through `InProcessJobHost` the engine, in every realiser's closure; or an adapter in each app, which contradicts 0003 D4.5's "the store crate provides the one `JobObserver`".

**C5.** Three facts decide it.

*The store's dependence on archive vocabulary is ruled, not incidental.* 0003 A14 (a ruling's consequence, not a provisional item): "`EntryTable` maps `EntryId → EntryRef` … The store keeps `ArchiveSessionFacts`, the listing seal and the last `BackendResolution` per document". Remove proto from the picture and the store still names the data crate.

*A split would not move the edge.* Of `JobEvent`'s nine variants at least four carry archive types (`Planned`: `BackendId`, `BackendResolution`; `Progress`: `current_entry: Option<EntryPath>`; `Diagnostic`: the `Backend*` variants of 0008 A2; `Entries`: `Vec<EntryRecord>`), and `JobEnd::WorkerDied` names `BackendId` and `EntryPath`. A "generic job protocol" therefore holds ids, states, amounts, commands and paths, but not `JobEvent`, `JobEnd` or `JobObserver`, which are what the store uses. To free the store one must make `JobEvent<D>` generic and thread `D` through `JobObserver`, `Message`, the store, `StoreTurn`, `ChangeSink` and four realisers; or erase the payload to bytes; or have each app translate job events into a store-owned shape. The first is Motion 11's generic-store alternative by another door; the second collapses a typed channel; the third contradicts 0003 D4.5 (the store's own observer forwards `JobEvent` as it is) and still leaves A14.

*The width of the edge is already one file.* Rule 5 forbids a realiser a direct edge to an engine crate (proto is one by 0009; the data crate by G8's provisional label), and Cargo does not let a crate name a dependency's dependency (E0432 in my sketch until the edge was added). So the only job and archive names a realiser can spell are those `diogenes-store` re-exports. **Sharpened C5:** keep the one allow-listed edge; extend the ban on direct edges to `diogenes-kde-gallery`; require every such `pub use` to sit in one module of the store. The tripwire: the gallery must construct a value of a type declared in `diogenes-archive-model`. My sketch's gallery drives a job view from `Running` through progress and cancel to `Cancelled` with exactly one archive-typed slot in sight, `current_entry: None`. I expect the wire to trip first at the conflict prompt (the gallery owes "one prompt of each stock kind", and a stock overwrite dialog wants names, sizes and dates). If it does, the remedy is a presentation-shaped value in the *store* for that prompt, not a crate split, which is the best evidence that splitting proto now would cut at a guessed line.

**C7** and **C8** are the worked examples.

## Worked example 1: cancelling an extraction from the platform's own job surface (C8, C4)

A 50 GB extract is `Running`. The user cancels it somewhere other than our window.

| | How the affordance arrives | What the realiser does |
|---|---|---|
| **KDE** | `KdeJobView` is a generated-ABI `KJob` in KIO's tracker (0004 D5.4). A cancel from Plasma's job view reaches `job->kill(KJob::EmitResult)` [10], and so the `doKill` override: `bool (*)(KJob*)`, "No user data" (0004 "Read by me"). | Looks up `*mut KJob → JobId` (a table it needs in any design) and `dispatch`es. If `doKill` answers true, `kill()` "kills and deletes the job" [6]: the view can be gone seconds before 0008's cancel ladder ends. |
| **GNOME** | In-window bar: a button. `GNotification`: the button's action "must be an application-wide action (starting with “app.”)", and "will be activated with that target as its parameter" [5]. | The `app.` action's handler receives a job id as its target and `dispatch`es. There may be no window. |
| **macOS** | `NSProgress.cancellationHandler`. Apple: "You can invoke the cancellation handler on any queue. If you must do work on a specific queue, dispatch to that queue from within the cancellation handler block." [4] (I read the first sentence as "it may be invoked on any queue".) | Cannot touch `StoreHandle` (`Rc` inside, 0003 D4); posts the intent through `StoreInbox::request`. |
| **Windows** | `ITaskbarList3` progress is display only. If the plan places a thumbnail-toolbar Cancel (an idiom question, not argued here), "the window … is sent a WM_COMMAND message with the HIWORD of its wParam parameter set to THBN_CLICKED and the LOWORD to the button ID" [7]. | The window procedure maps the id to the window's job and `dispatch`es. |

On all four, what the platform delivers is *a job's identity and a verb*: sometimes off the UI thread, sometimes with no window, sometimes from an object whose lifetime the platform owns, and possibly after the job has ended. That is an intent. In `update`:

```rust
Intent::JobControlRequested { job, control } => {
    let Some(j) = state.jobs.get_mut(&job) else { return vec![] };   // ended while the click was in flight
    if j.ended.is_some() { return vec![] }
    j.control_pending = Some(control);                               // every facility says "cancelling" this turn
    vec![Effect::CommandJob { job, command: control.into() }]
}
```

What "holds a `JobHandle`" would cost instead: every realiser depends on `diogenes-job-host` (forbidden, and it drags the engine in); a type with a blocking `wait()` sits on the UI thread; the store learns of a cancel only when the worker's `StateChanged` returns, so a job's several facilities disagree in between; and the gallery, which has no job host, could not exercise the feature, failing 0004 D7's own test ("A realiser feature the gallery cannot exercise with invented data is not app-independent"). With C8 the gesture is tested once, at the store, for four platforms.

## Worked example 2: "open `photos.zip`", from the file manager and from a script (C7)

| | The platform's open protocol → `OpenRequested` | Our designed verb → `OperationRequested` |
|---|---|---|
| **macOS** | The `open documents` Apple event: "the user may have selected document files in the Finder and double-clicked", and "These events can also be sent by other applications and by users executing scripts"; a document-based app receives `openDocumentWithContentsOfURL:display:error:` either way [3]. Also Open Recent, Resume, a drop (0006 D4 row 1). | sdef verbs and App Intents (0006 A7). |
| **GNOME** | `org.freedesktop.Application.Open(as uris, a{sv} platform_data)`: "called when the application is started with files" [1]; surfaced as `GApplication::open` [2]. A drop. | Methods of the designed D-Bus interface. |
| **KDE** | `KDBusService::openRequested`: "Signals that one or more files should be opened in the application" [8]. Recent files, a drop. | The designed interface on the `QDBusVirtualObject` (0004 D5.5). |
| **Windows** | `File` activation, "when a file of the type is opened via ShellExecute, Launcher.LaunchFileAsync, or the command line" [9]. A drop, the Jump List. | `IDispatch` methods (0005 D9). |

The left column is one kind of thing on every platform: a protocol the *platform* defined, carrying locations and platform data and no parameter of ours, through which the file manager and a script are the same caller. What "open" means there is a decision (`OpenDisposition`, from settings and origin), and it may ask: a double-clicked encrypted archive must be able to prompt. The right column is a protocol *we* defined: declared parameters (an explicit disposition, a destination), a declared reply through `PendingOutcome`, arriving from an automation thread, raising neither `Gather` nor `Consequence` (0002 D7.5) and running `Unattended` (0003 D8.2, as `ARCHITECTURE.md` reads it).

Merging them breaks one side. Fold everything into `OperationRequested` and a Finder double-click can ask nothing; restore that with an `attended: bool` and the channel has been collapsed and re-split by a flag, which is what the owner's "do not collapse channels that carry meaning" warns against. Fold everything into `OpenRequested` and the designed verb loses its typed parameters and reply. And the left column exists with no automation in the picture at all: it is how every file-manager open, recent file and drop arrives. C7 only *notices* the overlap when a script stands on both sides.

They converge in one function, and one test holds them together:

```rust
fn open_location(state: &mut …, location: DocumentLocation, origin: OpenOrigin,
                 asked: Option<OpenDisposition>) -> Vec<Effect>;
// OpenRequested { location, origin }           => open_location(.., location, origin, None)
// OperationRequested { operation: "open", .. } => open_location(.., location, OpenOrigin::Automation, asked)
// Test: the first with origin Automation and the second with no disposition yield equal effects.
```

A realiser never chooses between the intents by judgement: the entry point decides, and the table above is that decision. `OpenOrigin::Automation` stays for the left column driven by a script (0006 lists AppleScript's `open` in the same funnel as Finder).

## Who carries what (C3)

`platform_candidates()` is the only place 0007 D1's member lists become code. As I read them with 0009 D4.3: GNOME carries `rust-zip`, `rust-tar`, `libarchive`, `gnome-autoar` and `UnixModeAndXattrApply`; KDE the same plus `kde-kio-archive` under the one feature; macOS the floor, `libarchive`, `macos-ditto` and its appliers; Windows the floor, `windows-tar-exe` and `WindowsZoneIdentifierPropagation`. Which of them a job *consults* stays with 0007 D4's rule files. A `.rar` opened on KDE after the worker failed to start then reports `libarchive: NeedsWorkerIsolation`, the true reason, instead of "not registered".

## Costs

- **C1.** Types prefixed `Job` are declared in a crate called archive-model. If the judge wants name and crate to agree, a five-type crate below both is the fallback; every user names these through a re-export, so it can be done later without touching a call site.
- **C2.** The constructor is public, so a backend *could* build a context that ignores cancel. It is one grep.
- **C3.** Two new edges: `archiver-<p>` depends on `diogenes-job`'s library target and so links the backend crates (the `dlopen` ones add no link-time dependency, 0007 D7; KIO core is already in the KDE app), and `InProcessJobHost` names the registry through the engine edge 0008 §2 already allows it. If a product binary depending on another's package is disliked, the same function in a `diogenes-backends` crate is equivalent.
- **C4.** Proto holds one thing that is not a wire type, under a rule.
- **C5.** A non-archive app on the store carries a serde-only data crate it does not use, until a second client says where the line is.
- **C7.** Two paths to keep equal; one test.
- **C8.** `JobControl` repeats three of `JobCommand`'s variants; a cancel takes one more hop through `update`, against a cancel ladder measured in seconds (0008 §3).

## Objections

**"C1 and C5 together say: split proto now, while there is no code."** A split with the path types in a generic half does make C1's cycle disappear. It does nothing for C5, for the reasons above, and it adds an engine crate cut along a line no second client has drawn. Deferring is cheap because of the re-export discipline, and the tripwire is a failing check, not somebody's memory.

**"A trait is closure-shaped; proto forbids closures."** The rule is about values that cross the boundary. A trait declaration is not a value; `Arc<dyn JobObserver>` appears only in `JobHost::start`, in the host crate.

**"Objects in the registry will tempt someone to send one across."** `JobSpec` is `Serialize`; trait objects are not.

## What the judge can copy

| Item | Final names | Crate |
|---|---|---|
| C1 | `JobWirePath`, `JobWireOsString`, `JobAccessGrant`, `JobArchiveFingerprint`, `EntryIndependence` | declared in `diogenes-archive-model`; `pub use` in `diogenes-job-proto` |
| C2 | `JobStageContext`, `JobStageControl`, `JobStageCounters`, `JobCancelled`, `JobSyscallGuard`, `JobSyscallToken` | `diogenes-archive` (`JobSyscallSite`, `JobPromptQuestion`, `JobPromptAnswer`, `JobDiagnostic` stay in proto) |
| C3 | `ArchiveCandidateRegistry`, `ArchiveCandidateAlreadyRegistered`; `run_job(spec, link, candidates)`; `platform_candidates()` | `diogenes-archive`; `diogenes-job-engine`; library target of `diogenes-job` |
| C4 | `JobObserver` | declared in `diogenes-job-proto`; `pub use` in `diogenes-job-host` |
| C5 | one allow-listed edge, `diogenes-store → diogenes-job-proto`; no direct edge from any realiser or the gallery to proto or the data crate; re-exports in one store module | `xtask layout --check` |
| C7 | `Intent::OpenRequested`, `Intent::OperationRequested`, both kept; `open_location` | `diogenes-store` |
| C8 | `JobControl`; `Intent::JobControlRequested { job, control }`; `StoreJobState` | `diogenes-job-proto`; `diogenes-store` |

## What was run

Linux 6.18, cargo and rustc 1.97.0, std only. Files under `/tmp/claude-0/s/696068242576/scratchpad/litigation/m12-for/` (they will not persist).

- `literal/`: two crates as 0007 D2, 0008 §3 and 0009 literally say. `cargo check`: "error: cyclic package dependency: package `am v0.0.0` … depends on itself".
- `ws/`: eight crates, 287 lines, shaped as the listing above but cut down (`run_job` takes the archive's bytes as a fourth argument in place of an `ArchiveSource`; the store is two plain functions). Four tests pass: a backend's own test builds a `JobStageContext` with no engine in its closure; `run_job` runs an injected fake backend and records `BackendRefusal::Absent` for a candidate the spec names and the registry lacks; a gallery depending on the store alone drives a job view, turns a cancel into `Effect::CommandJob` and absorbs a second cancel arriving after the end; the two open intents give equal effects where they should. `cargo tree -p store -e normal` lists exactly `job-proto` and `archive-model`.
- Not shown: anything about a real toolkit. The platform rows rest on the documents cited, not on a run.

## Sources (read 2026-12-25)

1. Desktop Entry Specification, "D-Bus Activation": the `org.freedesktop.Application` interface. <https://specifications.freedesktop.org/desktop-entry/latest/dbus.html>
2. GIO, `GApplication::open`: "emitted on the primary instance when there are files to open". <https://docs.gtk.org/gio/signal.Application.open.html>
3. Apple, *Cocoa Scripting Guide*, "How Cocoa Applications Handle Apple Events" (archived documentation). <https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_handle_AEs/SAppsHandleAEs.html>
4. Apple, `Progress.cancellationHandler` (read through the page's documentation JSON). <https://developer.apple.com/documentation/foundation/progress/cancellationhandler>
5. GIO, `g_notification_add_button`. <https://docs.gtk.org/gio/method.Notification.add_button.html>
6. KDE Frameworks, `KJob`: `kill()`, `doKill()` ("This simply kills the job, no error reporting or job deletion should be involved"). <https://api.kde.org/kjob.html>
7. Microsoft, `ITaskbarList3::ThumbBarAddButtons`, Remarks. <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-thumbbaraddbuttons>
8. KDE Frameworks, `KDBusService`: `openRequested`; `activateRequested` ("a command launcher may also call the Activate() D-Bus method"). <https://api.kde.org/kdbusservice.html>
9. Microsoft, "Rich activation with the app lifecycle API", activation kinds for unpackaged apps. <https://learn.microsoft.com/windows/apps/windows-app-sdk/applifecycle/applifecycle-rich-activation>
10. KJobWidgets, `src/kuiserverv2jobtracker.cpp` (master), lines 178–181: `cancelRequested` is connected to `job->kill(KJob::EmitResult)`, `suspendRequested` to `&KJob::suspend`. <https://invent.kde.org/frameworks/kjobwidgets/-/blob/master/src/kuiserverv2jobtracker.cpp>
