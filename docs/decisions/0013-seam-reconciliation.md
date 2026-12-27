# Decision 0013: Reconciling the store seam (0011) with origins and job views (0012), and what "open this" does

## Status

Decided 2026-12-25; ruled by a single neutral judge **without advocates**. 0011 and 0012
were litigated in parallel by different judges and do not meet in five small places, listed
as C9–C13 in `ARCHITECTURE.md`. These are reconciliations between two rulings that already
heard both sides, not new questions, so no briefs were written. Three items beside them are
settled here: the `OpenDisposition` policy (0006 D1.3; 0011 Deferred 4), a missing crate
edge (0012 "The crates"), and which command runs the app's scale session (0011 D8.4
against 0009 D4.6).

Nothing here reopens the direction of control (0011) or the crate split (0012).

| Item | Provisional resolution | Ruling |
|---|---|---|
| C9 | `Requested(RequestOrigin)`; route follows attendance | substance confirmed; variants renamed; the cap is inherited through a job's end |
| C10 | `open_document(location, RequestOrigin, asked)` | `asked` confirmed; the origin is an `OperationOrigin`; the resolution says whether the document is new |
| C11 | `StoreJobEnding` | confirmed; `Completed` counts what was left out; `OperationCompletion` moves to `job_view.rs` |
| C12 | `StoreJobState`; `JobWork` gains `operation` | confirmed; `JobWork` also names its archive; its shape is given |
| C13 | the app sees no `JobEvent` | confirmed |
| Disposition policy | `Browse` for every origin | `Browse` is the ruled default; the policy is a value with one adjustable cell |
| Candidates → archive-model | add the edge | confirmed; the general rule is stated |
| App scale session | none | plain `cargo test`: `archiver-core` becomes a default member |

## Decision

Paths are under `crates/diogenes-store/src/` unless a crate is named. Every type is `Debug`.

### C9. Who caused an operation, and whether anyone can be asked

```rust
// application.rs
/// How a call of `perform` came about. Mirrors the two intents that lead there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationOrigin {
    /// `Intent::ActionInvoked`: one of our own actions, wherever the platform put it.
    Invoked { action: ActionId },
    /// `Intent::OperationRequested`, or a request being carried on from `OpenResolved`.
    Requested { origin: RequestOrigin },
}
impl OperationOrigin {
    pub const fn attendance(self) -> RequestAttendance;   // Invoked => Attended; Requested => origin.attendance()
    pub const fn prompt_route(self) -> JobPromptRoute;    // self.attendance().prompt_route()
}

// open.rs (0012 C7's types, unchanged, get a file)
pub enum RequestOrigin { FileManager, OpenPanel, Recents, Restoration, Automation, DragAndDrop }
pub enum RequestAttendance { Attended, Unattended }
```

1. `Person` is not kept. `Requested { origin: FileManager }` is a person too, so the name
   would claim a distinction the variants no longer make.
2. Read `Invoked` for `Person`, and `Requested { origin }` with the intent's own origin for
   `Automation`, throughout 0011 D3–D5. In `ComputedParamRequest`, the value seeds a dialog
   if the parameter is asked (possible only for `Invoked`) and is used otherwise.
3. **The cap.** Each `StoreUpdateScope` privately knows the attendance of the input it
   serves. Under an `Unattended` one, `start_job` turns `prompts: Interactive` into
   `Unattended` and writes a diagnostic. It never raises `Unattended` to `Interactive`: an
   app may choose silence.

   | Scope given to | Attendance |
   |---|---|
   | `perform` | `call.origin.attendance()` |
   | `notice(OpenResolved)` | `origin.attendance()` |
   | `notice(JobEnded)` | that of the scope which started the job, recorded privately beside its `StoreJobState` |
   | `notice(QuestionChosen)`, `notice(DocumentClosing)`, `notice(DocumentFile)` | `Attended` |

   The `JobEnded` row matters: without it, a script's second job in a chain could wait on a
   dialog nobody sees.

### C10. Admitting an open

```rust
// open.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenedDocument {
    /// Nothing is open at the location, and nothing was opened.
    NotOpen,
    /// It was open before this request. Its listing exists or is on its way.
    AlreadyOpen(DocumentId),
    /// Created by this request. It has no listing until the app starts a `List` job.
    Created(DocumentId),
}
impl OpenedDocument { pub const fn id(self) -> Option<DocumentId>; }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenResolution { pub disposition: OpenDisposition, pub document: OpenedDocument }

// application.rs
impl StoreUpdateScope<'_> {
    pub fn open_document(&mut self, location: DocumentLocation, origin: OperationOrigin,
                         asked: Option<OpenDisposition>) -> OpenResolution;
}
// StoreNotice::OpenResolved { location: &'a DocumentLocation, origin: RequestOrigin, resolution: OpenResolution }
```

1. This is 0012 C7.4's one function. `OpenRequested` reaches it inside the library with
   `OperationOrigin::Requested { origin }` and `asked: None`; the open operation's `perform`
   arm calls it with `call.origin`, **passed through and never translated**. An own action
   is therefore `Invoked`, not `OpenPanel`: activating an archive inside an archive opens
   something with no panel in sight. `OpenPanel` is what an entry point says when the
   *platform's* panel sent the open (AppKit's, 0006 D4 row 1).
2. Only `Browse` creates a document. For the other dispositions `document` is `NotOpen`, or
   `AlreadyOpen` if it happened to be.
3. The app has one function `(location, origin: OperationOrigin, resolution, scope) ->
   OperationOutcome`, called from `perform` and from the `OpenResolved` arm. It does:

   | `disposition` | `document` | The app |
   |---|---|---|
   | `Browse` | `Created` | starts the `List` job; `AwaitsJob` |
   | `Browse` | `AlreadyOpen` | nothing; `Completed` |
   | `ExtractBeside`, `ExtractSmart` | any | starts an `Extract` job of all entries; `AwaitsJob` |
   | `Ask` | any | `scope.ask(…)` a declared question, remembering location and origin; `Completed`. On `QuestionChosen`, calls `open_document` again with `asked: Some(chosen)` |

4. 0002's `ParamDefault` has no "absent", and every declared parameter reaches `perform`
   with a value. So when the open operation gains a `disposition` parameter, it is a
   `Choice` whose `Fixed` default is a choice `"automatic"`, which the app maps to
   `asked: None`. The parameter is not declared before an extracting disposition works
   (M2.H at the earliest). Until then the app always passes `None`.

### C11. What a remote caller is told

```rust
// job_view.rs (scanned by 0012 E5)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreJobEnding {
    /// The job ran to its end. `entries_left_out`: entries it was asked to handle and did
    /// not, skipped or failed one by one. 0 is an unqualified success.
    Completed { entries_left_out: u64 },
    Cancelled,
    Failed(JobFailure),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationCompletion { Done, JobEnded(StoreJobEnding) }

// crate diogenes-job-proto
impl JobCommitReport { pub fn entries_left_out(&self) -> u64; }
```

1. `PendingOutcome::wait() -> Result<OperationCompletion, OperationRefusal>` stands.
2. `OperationCompletion` is declared in `job_view.rs`, not `application.rs`: that file is
   where E5 already forbids proto and archive types, and this is a thing a realiser's
   endpoint is handed.
3. `JobCommitReport` must be able to answer `entries_left_out`; how it stores it is
   M0.2b's. A `List` job reports 0.
4. The *app* still receives `&JobEnd` in `StoreNotice::JobEnded`. `archiver-core` is not a
   realiser and may depend on proto. `JobEnd` and everything in it derives `PartialEq`, so
   that `RecordedApplicationCall` can (0011 D7.2).

### C12. One record of a job, and what the app states to start one

`JobSummary` does not exist. `StoreView::job(&self, job: JobId) -> Option<&'a StoreJobState>`,
with `StoreJobState` as 0012 C8 wrote it.

```rust
// application.rs
#[derive(Debug, Clone, PartialEq)]
pub struct JobWork {
    /// Whose work this is, for showing: the declared operation whose `activity` phrase
    /// titles the job. Not necessarily the one that was requested.
    pub operation: OperationId,
    /// The open document it belongs to. `None`: extracting without opening a window.
    pub document: Option<DocumentId>,
    /// What it works on. Stated even when `document` is `Some`: a job may have no document.
    pub archive: DocumentLocation,
    pub kind: JobWorkKind,
    pub prompts: JobPromptRoute,
}
#[derive(Debug, Clone, PartialEq)]
pub enum JobWorkKind {
    List,
    Extract { entries: JobWorkEntries, destination: JobWirePath, conflicts: JobConflictPolicy },
    // Add, Delete, Test: added by the packages that implement them, mirroring 0008's `JobKind`.
}
/// `All` exists because an archive that was never listed has no snapshot to select from.
#[derive(Debug, Clone, PartialEq)]
pub enum JobWorkEntries { All, Selected(SelectionRef) }
#[derive(Debug, Clone, PartialEq)]
pub struct JobRequest { pub id: JobId, pub work: JobWork }
```

1. If `SelectionRef` cannot derive `PartialEq` cheaply, drop the derive from these four
   types; nothing in the ruling depends on it.
2. `start_job` fills `StoreJobState`: `operation` and `document` copied, `destination` from
   `Extract`, the rest at its starting value.
3. `operation` must be declared `OperationRuns::AsJob`, since only that carries an
   `activity`. Otherwise `start_job` writes a diagnostic naming the operation and starts the
   job all the same. It follows that the archiver declares its open operation `AsJob`, with
   a phrase such as "Opening", and names it on every `List` job, re-lists included, and
   that an extracting open names the *extract* operation.
4. The executor adds what it alone knows (fingerprint, resolved entries, pinned backend).

### C13. The app is not told of job events

0011 D4.6 stands: library code consumes every `JobEvent`, and the app learns that a job
ended. 0012's sentence that unconsumed variants "are delivered" to the app's handler is
void. If the app comes to need something a running job says, it gets a `StoreNotice` variant
that names what *happened*, never one that carries a `JobEvent`.

### The `OpenDisposition` policy

```rust
// open.rs
/// What "open this" means when the request does not say. Pure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionPolicy {
    /// For a file the platform's file manager hands us and that is not open yet.
    pub from_file_manager: OpenDisposition,
}
impl OpenDispositionPolicy {
    pub const STANDARD: Self = Self { from_file_manager: OpenDisposition::Browse };
    pub const fn choose(&self, case: OpenDispositionCase) -> OpenDispositionChoice;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionCase { pub origin: OperationOrigin, pub asked: Option<OpenDisposition>, pub already_open: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionChoice { pub disposition: OpenDisposition, pub because: OpenDispositionBecause }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenDispositionBecause { AskedFor, AlreadyOpen, FileManagerPolicy, PlainOpen, NobodyToAsk }

// state.rs: for the caller who knows better. `StoreState::new` starts with STANDARD.
impl StoreState { pub fn with_open_disposition_policy(self, policy: OpenDispositionPolicy) -> Self; }
```

The first row that matches decides:

| `asked` | Origin | Already open | Disposition | `because` |
|---|---|---|---|---|
| `Some(d)` | any | any | `d` | `AskedFor` |
| `None` | any | yes | `Browse` (bring it forward) | `AlreadyOpen` |
| `None` | `Requested { FileManager }` | no | `policy.from_file_manager`; standard `Browse` | `FileManagerPolicy` |
| `None` | `Invoked`; `OpenPanel`, `Recents`, `Restoration`, `Automation`, `DragAndDrop` | no | `Browse` | `PlainOpen` |

Then, if the result is `Ask` and the origin is `Unattended`: `Browse`, `NobodyToAsk`, and a
diagnostic (0012 C7.3).

`from_file_manager` becomes a declared setting when the ruling on settings values, which
the roadmap wants before M3.B, exists. Its default is `Browse` on all four platforms. A
file-manager verb that means "extract" is not an open at all: it is the extract operation
or an action (0012 C7.5), and never consults this policy.

### The engine's crate edges

`diogenes-archive-candidates → diogenes-archive-model` is added: `ArchiveCandidateRow`
cannot be built without naming `BackendCandidate`. In general, **E1 outranks 0012's list of
edges**: an engine-layer crate or `diogenes-job` may depend on any of the three data crates
(`diogenes-job-model`, `-archive-model`, `-job-proto`) whose types it names, provided the
data crates' own order (job-model, archive-model, job-proto) is kept. This is permission,
not a requirement. It covers `diogenes-job-host → diogenes-archive-model`, which the host
needs if it names the `BackendId` or `EntryPath` it puts in `JobEnd::WorkerDied`.
`diogenes-job-model` still has no workspace dependency (E2), and the UI allow-list (E3)
does not change.

### Where the app's scale session runs

**`archiver-core` joins the workspace's `default-members`, so plain `cargo test` runs the
session, and CI runs it through the `cargo test` step it already has.** `cargo test -p
archiver-core` runs it alone. `cargo xtask check` does not: it holds checks, not tests
(0009 D8).

`layout --check` computes the default members from layers. Its rule becomes: the `ui-pure`,
`store`, `engine` (except backends that link a platform library) and `build` crates,
`xtask`, **and `archiver-core`, by name and with this reason**. The other `app`-layer crate,
`archiver-plans`, stays out; nothing here rules on it. `archiver-core` must therefore never
gain a dependency that needs a toolkit or a system library. It has none, and an app core
that needed one would be broken for other reasons (0009 D4).

The manifest edit, the check's rule and its test are one commit, owned by whoever holds the
workspace skeleton, and due before M1.J.

## Why

**C9.** 0012 was decided on the case of a person at Explorer whose files would be silently
skipped. 0011's two variants recreate exactly that. The app needs to know two things: which
of our actions was used, if one was, and otherwise where the request came from. Those are
the two intents, so the variants are named after them. Attendance is computed from the
origin, never stored beside it in the call, so the two cannot disagree.

**C10.** 0011 hands the app an `OperationOrigin`; the provisional signature wanted a
`RequestOrigin`. Every app would have to write that conversion, and for its own actions
would have to say `OpenPanel` whether or not it was true. Taking the type the app already
holds removes the only place it could state a wrong origin. `OpenedDocument` replaces
`Option<DocumentId>` because the first thing an app must decide is whether to list, and
`Some(id)` does not say; an app that guessed would list twice on a second double-click.

**C11.** `JobEnd` in a realiser's endpoint breaks 0012 E3–E5. But the plain `Completed` that
the provisional resolution leaves a script with is not honest: 0008 §3 resolves an
unattended conflict as `Skip`, so a script whose every file was skipped would be told
"completed". A count is bounded state (0003 D2.1) where a list of what was skipped is not.
The details stay in the job's diagnostics.

**C12.** Two records of one fact would have to be kept in step. The `archive` and `All`
fields come from following an extracting open through: it has no document and no snapshot,
and with 0011's sketch its job could not say which archive it meant.

**C13.** 0012 deferred to 0011 here. On the merits: a 10⁶-entry listing arrives in at least
245 batches, each of which would call the app to be told nothing it may look into; and an
app matching `JobEvent` without a wildcard would be coupled to the wire format.

**The policy.** Platforms disagree about double-click, but they disagree about *their own*
handler:

| Platform | What the file manager does with a double-clicked archive | What our app being opened implies |
|---|---|---|
| macOS | the stock handler expands it beside the archive | someone chose an archive manager instead |
| GNOME | Files extracts it, **only while Files is itself the default handler** | the default was changed to us, or "Open With" was used |
| KDE | Dolphin hands it to the default application; browsing it as a folder is a setting, off by default. Ark, given a file, opens a window on it | the ordinary case: a window |
| Windows | Explorer treats a zip as a folder; extracting is the separate *Extract All…* | the ordinary case: a window |

Two platforms browse. On the two that extract, the platform's extractor steps aside when
our app is chosen, so extracting would repeat what the person opted out of. Browsing also
writes nothing: if the guess is wrong, the cost is closing a window, not cleaning up files.
It is still a guess about people, so the cell is adjustable. It is one cell and not a map
over all origins because no other origin has a rival convention: a panel, a recent item or a
restored window plainly means "show me this".

**The scale session.** 0009 D4's own statement of `default-members` is "every crate that
needs no platform SDK"; D4.6 then spelled that as a list of layers, and `app` fell outside
although `archiver-core` meets the principle. The principle wins. The session guards against
someone writing O(n) app code, and that person will run plain `cargo test`; a guard behind a
second command is one CI finds later. Naming one crate, not admitting the layer, leaves
`archiver-plans` alone: its build script fails on a stale plan, and whether that should
break every bare `cargo test` is a different question.

## What was checked

**Compiled and run**, 2026-12-25, rustc 1.97.0, an eight-crate sketch in
`/tmp/claude-0/s/696068242576/scratchpad/judge13/ws` (it may not survive; toy ids, no real
`SelectionRef`, a two-method `StoreApplication`):

- The signatures above compile across 0012's crate boundaries, with `job_view.rs` naming no
  proto or archive type.
- Five tests pass. For every `RequestOrigin`, under `STANDARD` and under
  `from_file_manager: ExtractSmart`, on a first and a second open, the two intents give
  equal effects, and the job's route is the origin's. A second open starts no second
  `List`. The setting moves only a file manager's first open. An unattended `Ask` browses
  and leaves a diagnostic. A job started `Interactive` on the end of an unattended job is
  started `Unattended`; `entries_left_out: 3` reaches `StoreJobEnding`.
- Building an `ArchiveCandidateRow` with no edge to the archive-model crate fails with
  E0433; with the edge it compiles.

**On the repository at `35cba16`:** `cargo tree -p archiver-core -e normal,build` lists only
`archiver-definition` and `store`-, `ui-pure`- and `engine`-layer crates, none of which links
a platform library; `cargo test --locked -p archiver-core` builds and passes on this bare
host (it has no tests yet). CI's test step is `cargo test --locked`, over the default members.

**Read**, 2026-12-25:

- macOS: "Double-click the .zip file. The unzipped item appears in the same folder as the
  .zip file." <https://support.apple.com/guide/mac-help/zip-and-unzip-files-and-folders-on-mac-mchlp2528/mac>
- GNOME Files, `main`: `get_activation_action` returns `ACTIVATION_ACTION_EXTRACT` if
  `nautilus_file_is_archive (file) && nautilus_mime_file_defaults_to_nautilus (file)`.
  <https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-mime-actions.c>
- Dolphin, `master`: `BrowseThroughArchives`, "Browse through archives", default `false`.
  <https://invent.kde.org/system/dolphin/-/blob/master/src/settings/dolphin_generalsettings.kcfg>
- Ark, `master`: the desktop file has `Exec=ark %U`; `main.cpp` has separate add and batch
  branches, and otherwise calls `window->openUrl(…)`.
  <https://invent.kde.org/utilities/ark/-/blob/master/app/main.cpp>
- Windows: "Zipped folders behave like regular folders"; "To unzip all the contents of the
  zipped folder, right-click (or press and hold) the folder, select Extract All...".
  <https://support.microsoft.com/en-us/windows/zip-and-unzip-files-8d28fa72-f2f9-712f-67df-f80cf89fd4e5>

**Not checked:** any of these gestures on a running desktop; what third-party macOS
archivers do on double-click; the real types and the real session, which do not exist yet.

## Consequences for other areas

- **M0.2b.** `JobCommitReport::entries_left_out`; `PartialEq` on `JobEnd` and its parts.
- **M0.3b.** Everything above in `diogenes-store`. `src/open.rs` holds `DocumentLocation`,
  `RequestOrigin`, `RequestAttendance`, `OpenDisposition`, the policy types,
  `OpenedDocument` and `OpenResolution`. Tests: the policy table, and the cap.
- **M0.3c and `cargo xtask layout --check`.** At `35cba16` the manifest of
  `diogenes-archive-candidates` does **not** have the archive-model edge, and the check's
  rows for it, for `diogenes-job-host` and for `diogenes-job` are exact lists copied from
  0012 that would reject the edges permitted here. Rows and manifest change together. This
  record may not touch code.
- **The skeleton.** `default-members`, the check's rule, its test, and the comment above the
  list in the root `Cargo.toml` gain `archiver-core`. CI needs no change.
- **M1.A, M1.J.** The open operation is `AsJob`; the app has the one function of C10.3.
- **M2.G, M2.H.** A finished job with `entries_left_out > 0` must not be shown as a plain
  success.
- **M4.** An endpoint reports `entries_left_out`. The command line should exit non-zero for
  it; which code is for G6's ruling.
- **M4.H and M8.** A file association's command line must state `FileManager`
  (0012 C7.2), or the policy's one adjustable cell is never reached.
- **Research.** The Dolphin, Ark and Explorer facts above belong in `docs/research/kde.md`
  and `docs/research/windows.md`; they have not been written there.

## Deferred / open

1. **Refusing an open.** `Nested` can name an outer document that has closed. *Settled by*
   M5.C, which first builds one. *Until then:* `Browse` with `NotOpen` and a diagnostic; no
   other case yields that pair, and the app treats it as nothing to do.
2. **Telling a script *why* a job failed.** `JobFailure` is words. *Settled by* the ruling
   on the designed D-Bus interface, which needs error names: likely a closed `kind` on
   `JobFailure`. *Until then:* words.
3. **What `ExtractBeside` and `ExtractSmart` do, exactly.** 0006 names them and defines
   neither. *Settled by* M5.B. *Until then* no declared choice offers them, and an app arm
   reached with one refuses with `NotNow` (from a notice: a diagnostic).
4. **Whether `Browse` is the right file-manager default on macOS and GNOME.** *Settled by*
   the owner using the app as the default handler there. *Until then:* `STANDARD`.
5. **The budget in an unoptimised build.** 0003 D2.5 states its budgets for release builds,
   and `cargo test` is not one. *Settled by* M1.G's first run. *Until then:* if the debug
   build misses the budget, raise `opt-level` in `[profile.test]`; do not loosen the budget
   and do not mark the session `#[ignore]`.

## Revisit if

- An app needs to know whether an `Invoked` action came from inside a window or from a
  shell surface: `Invoked` has collapsed something.
- A second origin wants its own policy cell: make the policy a table over origins.
- `StoreNotice` gains a variant that merely repeats a `JobEvent`: C13 was wrong.
- The app is found translating an origin before `open_document`, or comparing document ids
  to learn whether a document is new.
- A realiser's automation endpoint needs a job fact that `StoreJobEnding` lacks more than
  once: the D-Bus and scripting interfaces want a richer ending, designed as a whole.
- The two scale sessions make plain `cargo test` slow enough that people stop running it.

## Amendments

Nothing above this heading was changed. Each item says what changed and names the ruling and
section that changed it.

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided.

1. **C9, `RequestOrigin`** gains `Clipboard`, `Attended` (0010 D5.4, "Consequences").
2. **"The `OpenDisposition` policy", the table.** `Clipboard` is in the last row, with
   `DragAndDrop`: `Browse`, `PlainOpen` (0010 "Consequences").

### 2026-12-25: by 0017

Appended after 0017 (gaps in the store's contract) was decided. Numbering continues.

3. **"The `OpenDisposition` policy", "`Browse` (bring it forward)".** The platform is told by
   `StorePlatformRequest::BringForward` (0017 item 4).

### 2026-12-25: by 0020

Appended after 0020 (gaps found by the first realiser) was decided. Nothing above was changed.

4. **C10.3, `Browse` with `AlreadyOpen`, "nothing; `Completed`".** If the document's listing failed, the
    app lists it again and answers `AwaitsJob` (0020 item 1.2).

### 2026-12-25: how the budget is measured

5. **Deferred 5** stands: the budget was not loosened and the session is not `#[ignore]`d. What a
   busy machine takes away is subtracted (0003 item 46).

### 2026-12-25: by 0021

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

6. **C10, an `OpenRequested`** names several locations. Each is resolved by itself, and there is one
   `OpenResolved` for each, in their order (0021 item 3.1).
7. **C10.2, `open_document`** keeps its signature. What a document was asked for with and beside, the
   library records from the input it serves (`DocumentOpening`), as it takes the attendance (0021
   item 3.3).

### 2026-12-26: by M2.G

Appended by the package that wrote what jobs ask. Both fill gaps.

8. **C9.3, the cap, for a question of the app's own.** `StoreUpdateScope::ask` in a scope that nobody attends asks nobody: "a script is never asked
   anything" (0002 D2.3). The app hears `QuestionChosen` with the question's `if_dismissed` in the same `update`, in an `Unattended` scope and not in the
   `Attended` one that the table has for an answer a person gave; and a diagnostic says so. If it asks again because of that, it gets no answer, or it could go on for ever.
9. **C9.3, a job that asks although it was started `Unattended`.** The engine sees to it that none does. If one does all the same, the store
   answers `Dismissed` at once, with a diagnostic: it would wait for ever.

### 2026-12-26: by M2.H

Appended by the package that wrote `extract`. **Item 10 changes what Deferred 3 has for the time being**, and somebody else should confirm it.

10. **C10.3 and Deferred 3, `ExtractBeside`.** The archiver does it, and no longer refuses it: everything, into the folder that the archive is in, by a
    job of the operation `extract` that has a document only if the archive happens to be open. That is what its name says and
    leaves nothing to a heuristic; and 0024 item 2.6 rules how an archive is read that nobody listed, which nothing else could reach. `ExtractSmart`
    and `Ask` are refused as before, until M5.B. No declared choice offers any of them: only `ArchiverComposition::open_policy` does, which stays `STANDARD`.
11. **C12, a listing's `prompts`** follow from who asked for it, since a job's questions reach a person now (M2.G).

### 2026-12-26: by 0029 and 0030, as built

**Item 14 changes what Deferred 1 has for the time being**, and somebody else should confirm it. The others carry out what 0029 and 0030 rule.

12. **C10.3, the one function** returns an `OperationItemOutcome`, whose `document` is what `open_document` answered, or `NotOpen` if it was closed again.
13. **C10.3, `Browse` with `AlreadyOpen`, "nothing; `Completed`",** holds only for an archive that was read to its end. While it is being read, for whomever, the answer is
    `AwaitsJob` of that listing: it may yet fail (0029 item 2). **C11, `OperationCompletion`** gains `ForEach`.
14. **Deferred 1, `Browse` with `NotOpen`, "the app treats it as nothing to do".** The archiver now refuses it, with `NotNow`, saying that the outer archive has been closed. There was no way to
    say so when that was written. With an answer for each thing, "nothing to do" would be `Done` of something that is not open, and somebody who dropped it on a window would see nothing happen.
    The store's diagnostic stays. Who builds M5.C may still find a better answer.
15. **Deferred 3, "(from a notice: a diagnostic)".** From a notice as from `perform` it is a refusal, and is heard as any other. That of `ExtractSmart` names the operation `extract`, as 0030 wants of
    a verb that extracts.

### 2026-12-26: by 0040

Confirms items 10 and 14, and item 8, which is a change of C9.3's table and right.

16. **C9.3, what a job keeps privately** beside its attendance: in whose window it was asked for, whether that was a gesture, and whether a caller waited for it. What is started when it ends, and a listing that takes its place, inherit
    the first two and the attendance; the third passes only to a listing that takes its place (0040 item 3).

### 2026-12-26: by 0033

Appended after 0033 (what a person is told when a job ends) was decided. Item 17 is built (roadmap M3.M); what is seen of it, and item 18, is M3.D to M3.H.

17. **C11, `StoreJobEnding::Completed`** has a second field, `account: JobAccountCounts`. `entries_left_out` keeps its meaning and its number. "Has something to tell", by which ended jobs are kept, is `standing() == NeedsAttention` (0033 section 3).
18. **C11, an ended job of a document** that needs attention goes by its close button or with its window, and no longer because another job begins (0033 section 5, "Going away").

### 2026-12-26: by 0045, as built by M3.B

19. **"`from_file_manager` becomes a declared setting".** It is one: `when-a-file-manager-opens`, by `OpenDispositionSetting`. A policy that a composition root states still wins (0045 amendment 8).

### 2026-12-27: by 0044, as built by M4.J

20. **C10.4 is withdrawn.** `open` has no parameter that says what opening means, and gets none. Whoever wants files of an archive asks for `extract`, which takes archives that are not open.
