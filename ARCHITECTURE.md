# Architecture

Read `VISION.md` first. This file maps what decisions 0001–0041 in
`docs/decisions/` decided, read together. It decides nothing. Statements cite
their ruling as "(0003 D6.2)"; "(0001 A9)" is item 9 of that record's appended
"Amendments". Where the rulings do not fit, or leave a hole, see
[Unresolved conflicts](#unresolved-conflicts).

As of 2026-12-26 milestones M0 to M2 of `docs/roadmap.md` are built: the definition, four plans, the store, and a window on GNOME and on KDE that lists a zip and extracts from it, in a
worker process, with progress, questions and refusals where each desktop has them (`docs/milestones/m2/README.md`). There is no macOS or Windows frontend.
Where a section describes more, it says what is decided, and the roadmap says who builds it. Several rulings of that day are not built yet: see [Decided and not built](#decided-and-not-built).

## The shape

An application is one `static` Rust value, the **definition**, which states
what can be done and what there is to show, and nothing about menus, buttons
or windows (0001 D1; 0002 D1). For each of four platforms a pure function, the
**resolver**, turns the definition into a **plan**: that platform's interface
in that platform's own nouns, with a reason on every node. Plans are resolved
ahead of time on any host and checked in (0001 D3). At run time a per-platform
**realiser** executes its plan against the platform's own toolkit and makes no
idiom decision (0001 D4). All state lives in one **store** on the UI thread;
document-sized data lives in immutable snapshots built on worker threads
(0003 D1–D2). The store's one `update` is library code; it calls the app
through one trait, `StoreApplication` (0011 D1–D2). Everything that reads an archive or writes a destination is a
**job**, run by default in a separate worker process that links no GUI toolkit
(0008 §1), using archive **backends** chosen by trying an ordered chain against
the actual file (0007 D4). Automation surfaces are projections of the same
definition (0002 D2). A Cargo workspace driven by `cargo xtask` builds it
(0009 D1).

## Layout

Library crates are `crates/diogenes-*`; this app's crates are
`apps/archiver/*`, named `archiver-*`; `plans/` and `xtask/` sit at the root
(0009 D4). "Layer" is each crate's `[package.metadata.diogenes] layer`
(0009 D4.4); a dagger marks an assignment 0009 does not state (G8).

| Crate | Layer | Purpose |
|---|---|---|
| `diogenes-ui-hints` | ui-pure | The enums idiom rules read and realisers may not name (0001 D4.4; 0002 D9) |
| `diogenes-ui-model` | ui-pure | The vocabulary: `AppDefinition`, declarations, wire ids, `Platform`, `closed_keys!` (0001 D1–D2; 0002 D1–D8) |
| `diogenes-plan` | ui-pure | The four plan types, conditions, `Because`, `IdiomRuleId`, wording, `PlanDigest`, `SettingDefaultPlan`; the two rules that run, `place_document` and `PlanJobLineOrder::told` (0001 D3.2, D7; 0018 item 5; 0021 item 4; 0048; 0054) |
| `diogenes-idiom-{macos,windows,kde,gnome}` | ui-pure | Rule tables, `resolve_<p>`, override types, artifact emitters (0001 D3, D5, D6) |
| `diogenes-store` | store | The UI-thread store, `update`, `StoreApplication`, intents, messages, effects, snapshots, selection, settings; `store::job`, the job names realisers use (0003; 0011; 0012 E4; 0045). The library's, for an app whose collection is the listing of an archive (0052) |
| `diogenes-realise-{macos,windows,kde,gnome}` | ui-toolkit | Executes a plan against the toolkit; holds the waker, change sink and collection adapter (0001 D4; 0003 D9) |
| `diogenes-kde-qt6c-sys` | ui-toolkit† | Vendored generated C ABI for Qt/KF6, the supplement, raw bindings (0004 D2) |
| `diogenes-kde-toolkit` | ui-toolkit | Ownership, strings, callbacks and UI-thread proof over the raw ABI (0004 D3) |
| `diogenes-kde-gallery` | product-binary† | A second, non-archiver client: the test that the KDE closure is generic, and that a job can be shown, and end in every way, without one of an archive's types (0004 D7; 0012 C5.5; 0052) |
| `diogenes-winui-sys` | ui-toolkit† | Committed `windows-bindgen` output for the Windows App SDK (0005 D7) |
| `diogenes-automation-com` | ui-toolkit† | The `IDispatch` local server (0005 D9) |
| `diogenes-shellext-windows` | product-binary† | `IExplorerCommand` cdylib; no UI toolkit (0005 D8–D9) |
| `diogenes-job-model` | engine | The job vocabulary a supervisor, a view and a commander read: ids, wire paths, state, progress, prompts, `JobControl`, and how a job ended (0052). Names no archive type (0012 "The crates") |
| `diogenes-archive-model` | engine† | Archive data types and pure functions (0007 D2, D4–D6; 0007 A1) |
| `diogenes-job-proto` | engine | The rest of what crosses the job boundary: specification, event stream, what the end of an archive's job says of the archive (`ArchiveJobReport`, beside the end); the trait `JobObserver` (0008 §2–3; 0012 C4; 0052) |
| `diogenes-archive` | engine† | Backend, delegate and applier traits; chain resolution; `JobStageContext`; `ArchiveCandidateSet` (0007 D3–D4; 0012 C2–C3) |
| `diogenes-backend-<id>` | engine† | One crate per backend or delegate, named by its id (0009 D4.3) |
| `diogenes-archive-candidates` | engine | `linked_archive_candidates()`: the only list of what this build carries (0012 C3) |
| `diogenes-job-engine` | engine | `run_job`, `run_job_among`, pipelines, planner, commit primitives (0008 §2–5; 0012 C3) |
| `diogenes-job-host` | engine | `JobHost`, both hosts, the staging journal (0008 §2, §5) |
| `diogenes-job` | product-binary | The worker; also the headless entry point (0008 §1.3, §2) |
| `diogenes-build-model` | build | Pure: target descriptions, the step table, `resolve_build` (0009 D5–D6) |
| `diogenes-buildkit` | build | Probes, SDK fetch, cc/Swift helpers, staging, closure check (0009 D4) |
| `archiver-definition` | ui-pure† | `ARCHIVER` and the app's closed enums (0001 D1; `apps/archiver/definition`) |
| `archiver-idiom` | ui-pure† | The four override files (0001 D5.2) |
| `archiver-plans` | app† | `plans/`: generated plans and artifacts, with a verifying build script (0001 D3.3, D3.5) |
| `archiver-core` | app | This app's state and its `StoreApplication` (`ArchiverApplication`); effect wiring (0009 D4; 0011 D1, D9) |
| `archiver-{macos,windows,kde,gnome}` | product-binary | Composition root and hand-written regions; staged as `diogenes` (0001 D7; 0009 D4.1–D4.2) |
| `xtask` | build | The only orchestrator; app-specific (0009 D1, D4) |

Also at the root: `targets/` (one TOML per build target, and `evidence.toml`;
0009 D5, D6.4), `packaging/` (0009 D9; not there before M9), `tools/` (the headless session,
a pointer for it, and fuzz targets), `tests/` (the corpus), `nix/` (the dev shells), `spikes/`, `docs/`.

```mermaid
flowchart TD
  %% an arrow reads "depends on"
  subgraph pure["ui-pure: platform is a value, never a cfg"]
    model[diogenes-ui-model] --> hints[diogenes-ui-hints]
    plan[diogenes-plan] --> model
    idiom["diogenes-idiom-{p}"] --> plan & model & hints
  end
  subgraph engine["engine: no toolkit, no re-exports"]
    amodel[diogenes-archive-model] --> jmodel[diogenes-job-model]
    proto[diogenes-job-proto] --> jmodel & amodel
    archive[diogenes-archive] --> jmodel & amodel & proto
    backends["diogenes-backend-{id}"] --> archive
    cands[diogenes-archive-candidates] --> archive & backends & amodel
    jengine[diogenes-job-engine] --> archive & cands & proto & amodel & jmodel
    host[diogenes-job-host] --> proto & jmodel
    host -. "InProcessJobHost, device_facts, remove_staged (0032)" .-> jengine
    worker(["diogenes-job"]) --> jengine & proto
    worker -. "forwards its one feature" .-> cands
  end
  store[diogenes-store] --> model
  store -- "allow-listed" --> jmodel & proto & amodel
  subgraph toolkit["ui-toolkit: one closure per platform"]
    realise["diogenes-realise-{p}"] --> plan & model & store
    realise -- "windows" --> winui[diogenes-winui-sys]
    realise -- "kde" --> kdetk[diogenes-kde-toolkit]
    kdetk --> kdesys[diogenes-kde-qt6c-sys]
    com["diogenes-automation-com"]
  end
  shellext(["diogenes-shellext-windows"])
  gallery(["diogenes-kde-gallery"]) --> plan & model & store & realise
  gallery -- "allow-listed" --> jmodel & proto
  subgraph app["apps/archiver and plans/"]
    def[archiver-definition] --> model & hints
    aidiom[archiver-idiom] --> def & idiom
    plans[archiver-plans] --> plan & model
    plans -. "build-dependency: verifier" .-> aidiom
    core[archiver-core] --> def & store & host
    bin(["archiver-{p}"]) --> core & def & host & plans & realise
    bin -. "kde: enables kde-kio-archive" .-> cands
  end
  subgraph build["build"]
    buildkit[diogenes-buildkit] --> bmodel[diogenes-build-model]
    bmodel --> model
    xtask([xtask]) --> buildkit & def & aidiom & idiom & plan
  end
```

Not drawn: the macOS and GNOME realisers' third-party bindings (`objc2`;
`gtk4` and `libadwaita`, 0010 D1.1); the KDE backend's use of
`diogenes-kde-qt6c-sys` with `core` only (0007 A2); the data crates
`archiver-core` declares for the types it names (0012 E1); the data-crate edges
any engine crate may add for the same reason (0013). No ruling says who
links `diogenes-automation-com`.

## Dependency rules, and what enforces them

1. **Pure crates.** The ui-pure crates and `diogenes-build-model` use no
   `cfg` on a target, no `std::env`, `fs`, `net` or `time`, and never iterate
   a `HashMap` (0001 D1.4; 0009 D4.4). Platform is the value `Platform`
   (0001 D1.3).
2. **A realiser cannot make an idiom decision.** `diogenes-realise-*` depends
   on ui-model, plan, store and its toolkit, never on an idiom crate or on
   `diogenes-ui-hints`; no shipped binary has a normal dependency edge to an
   idiom crate or to `archiver-idiom` (0001 D4.4).
3. **A stale plan cannot be built.** `archiver-plans` has a build script that
   re-resolves and compares; `xtask` does not depend on `archiver-plans`, so
   it can always regenerate (0001 D3.5, D7).
4. **Library below app.** No `diogenes-*` crate depends on an `archiver-*`
   crate (0009 D4.4).
5. **UI below engine.** No ui-pure, ui-toolkit or store crate depends on an
   engine crate, except on a written allow-list (0009 D4.4) of five edges:
   `diogenes-store` to job-model, job-proto and archive-model, and
   `diogenes-kde-gallery` to job-model and job-proto (0012 E3). A realiser
   names job types only as `diogenes_store::job::…`, a file that re-exports
   job-model alone (0012 E4); what it is handed about a job names no proto or
   archive type (0012 E5).
6. **The job boundary is data.** The data crates job-model, archive-model and
   job-proto are serde + std and each other, and job-model has no workspace
   dependency (0012 "The crates", E2). The engine knows no host and no
   toolkit; the worker links no GUI library (0008 §2). `dlopen` backends have
   no link-time dependency (0007 D7). No crate
   0012 E1 lists re-exports another's item: whoever names a type depends on
   the crate that declares it.
7. **The store is platform-free** and denies blocking calls (0003 D2.6). The
   app's `application.rs` denies the same, from a copy of the store's
   `clippy.toml` that must stay equal (0011 D8.5).
8. **KDE and Windows internals.** `diogenes-kde-toolkit` depends only on the
   `-sys` crate (0004 D3); Windows `classic/` may not import
   `diogenes-winui-sys` (0005 D9).
9. **Build scripts read; `xtask` writes.** A build script produces only what
   its own crate links; anything that writes checked-in files, fetches, or
   combines crates is an `xtask` `--write`/`--check` pair (0009 D2).
10. **One Cargo invocation per product binary**, so features never unify
    across the app and the worker (0009 D7.2).

Enforcement: `cargo xtask layout --check` reads `cargo metadata` and each
crate's metadata for whatever in rules 1–8 is a fact about crates
(0009 D4.4), 0012's E1–E5 and 0011 D8.5's comparison among them; clippy
deny-lists plus a source scan in `xtask plan --check` for rules 1 and 7
(0001 D1.4; 0003 D2.6); the linked closure is read from the built artefact
for rule 6 (0009 D7.4), by `stage`, and of the worker on Linux, Windows and macOS (`xtask/src/closure/`). `cargo xtask check` is to run every check that needs no
toolkit (0009 D8). Three of its nine are not written, and it fails and names them until they are; CI runs the others by name.

## The life of one gesture

"Extract To…" on the selected entries, on KDE, where it is called "Extract…".

1. **Definition.** `archiver-definition` declares an `OperationDeclaration`
   (`OperationId("extract")`, typed `params`, `OperationRuns::AsJob`) and an
   `ActionDeclaration` whose `ActionEffect::Performs` binds `destination:
   ParamBinding::Ask` and the entries to `CurrentSelection`. The action is
   listed as an `ActionRelevance` in the `CollectionPart`'s
   `selection_actions` (0002 D2–D5).
2. **Plan.** `resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD,
   KDE_OVERRIDES)` yields `KdePlan`: the action's name, resolved label (the
   ellipsis derived from `asks()`), icon, shortcut and placements, its
   gathering dialog, and where its job shows, each node with a `Because`. The `.rc` is emitted from the same plan. Both are checked in
   under `plans/kde/` (0001 D3; 0002 D3.2; 0004 "Consequences").
3. **Realised action.** `realise_kde(&KDE_PLAN, &ARCHIVER, store)` creates a
   `QAction` in the window's own `KActionCollection`; `setupGUI`, told to
   `Create`, places it from the `.rc` (0018 item 2). `QAction::setEnabled` follows `StoreTurn::changed`
   (0004 D1.2–D1.3, D5.1; 0003 D7.1). Whether it is
   enabled is `StoreView::is_available` for the document of its window (0025 item 3).
4. **Intent.** `triggered` calls
   `StoreHandle::dispatch(Intent::ActionInvoked { action, context })`
   (0004 D5.1; 0003 D3, D4.2).
5. **Store update.** Store library code finds the declaration; because the
   action asks, it raises `PromptQuestion::Gather`. In the next turn the
   `ChangeSink` shows the dialog the plan names; its answer returns as
   `Intent::PromptAnswered` with `PromptAnswer::Gathered`. The operation is
   `Benign`, so no `PromptQuestion::Consequence` is raised. `update` calls
   `ArchiverApplication::perform` with an `OperationCall`. Its exhaustive
   match on `ArchiverOperation` reaches the arm that calls
   `StoreUpdateScope::start_job(JobWork)`, which assigns the `JobId` and
   pushes `Effect::StartJob(JobRequest)` holding a `SelectionRef`; the arm
   answers `AwaitsJob` for each file, by `OperationCall::for_each`, since `open` is
   declared to answer file by file (0002 D7.2; 0011 D2–D5; 0029; 0001 A4). What it
   refuses instead reaches whoever waits, or the person, in the turn's `refusals` (0030).
   An action that shows something (About) or has a role's own effect (Quit)
   comes back in the turn instead, as a `StorePlatformRequest`, and the realiser
   does what its plan says (0017 item 4).
6. **Job request.** The `EffectExecutor`, off the UI thread, resolves the
   `SelectionRef` through the `EntryTable` to `EntryRef`s in an
   `EntrySelection`, fills `JobSpec.backend` with `BackendChoice::Pinned
   { seal }` from the pure `choose_backend`, and calls `JobHost::start`. The
   host names the staging directory and writes its journal first
   (0003 D1.3; 0007 D4.3, D5; 0008 §3, §5).
7. **Worker process.** The host's scheduler lets a few jobs begin and queues the rest, listings apart from all others, so that opening an
   archive never waits behind extractions. It asks when a job begins and never again: "Resume" and an answer take effect at once, and a job
   that stands still leaves its place to others. One that waits says why, `JobState::Queued { reason }` (0034).
   `WorkerProcessJobHost` spawns `diogenes-job` for each and exchanges
   length-prefixed `postcard` frames over its stdin and stdout, after each has said
   which build it is. The first event is `JobEvent::Hosted` (0008 §1.3, §2, §3). If the app
   dies, the worker cleans up; if both die, the next app does, by the journal, which
   it can lock only if nobody is left who holds it (0008 amendment 34).
8. **Backend.** `run_job`, in `JobState::Planning`, looks the pinned id up in
   `linked_archive_candidates()` (0012 C3), opens that `ArchiveBackend` into an `ArchiveSession`, verifies each `EntryRef`,
   probes the devices and emits `JobEvent::Planned` with the
   `BackendResolution` and the `JobExecutionPlan`. Workers read through
   `ArchiveIndexedReader`, write inside the staging directory, name files
   through `destination_name`, and run the `DestinationApplier`s
   (0007 D3–D6; 0008 §4). Every file, staged or final, is made in the place
   `DestinationRoot::enter` gives out, which goes through no link: that function
   is what keeps extraction inside its destination (0016 item 3).
9. **Progress.** Stages bump atomics through `JobStageContext`; the sampler
   emits `JobProgressSnapshot`s. The store's `JobObserver` forwards each to
   `StoreInbox::post_latest_progress`, which calls `UiThreadWaker::wake`
   (on KDE, `QCoreApplication::postEvent`). `StoreHandle::run_turn` drains
   the inbox through `update` and hands one `StoreTurn` to the `ChangeSink`,
   which updates the `KdeJobView` in KIO's tracker from `StoreJobState`.
   Plasma's own cancel button returns as `Intent::JobControlRequested`
   (0012 C8). A name conflict arrives as `JobEvent::PromptRaised`, becomes
   `PromptQuestion::Job` over two `JobFileFacts` (0012 C5.2), is shown as the
   stock dialog the plan names, and is answered through `Effect::CommandJob`
   (0008 §3; 0003 D4; 0004 D5.3–D5.4; 0002 D7; 0028).
10. **Commit, and the UI.** Each file leaves staging by a no-replace rename
    according to the `JobCommitUnit`. `JobOutcome::Completed` reaches the
    store as `Message::JobEnded`; `update` applies it, then tells the app with
   `StoreNotice::JobEnded` (0008 §5; 0003 D3; 0011 D4.4). After an operation that
    changes the archive, a `List` job (whose backend is a `Chain`: the worker
    sniffs the format, then takes the rule that governs it, 0014) starts. When
    it has sent every entry it says `JobEvent::Listed`, with the seal that later jobs are pinned by: the
    document is complete, and to whoever looks at jobs the listing has ended (0014; 0037 item 4). Its
    `JobEvent::Entries` batches go to a
    derivation worker, which returns `Message::SnapshotDerived`; the turn
    carries a `CollectionTransition`, and `KdeCollectionAdapter` replays it
    in `QAbstractItemModel`'s protocol (0003 D5, D7.4, D9). If the change was somebody's, and not a listing's
    next batch, it ends the turn by asking Qt once how wide the names are now; never while one scrolls, nor while
    Qt shows how a folder closes (0062).

A script calling the same verb over D-Bus enters at step 5 as
`Intent::OperationRequested` with `RequestOrigin::Automation` through
`StoreInbox::request`. Nothing is gathered or confirmed (0002 D7.5), and the
job is `JobPromptRoute::Unattended` because that origin is (0012 C7.3; 0013 C9).
It may name files in place of a document, if the operation is `OperationTarget::DocumentOrFiles`, as `extract` is: the store then has the app do it to one
after the other, opens nothing, and answers for each (0044).

A document may be read more than once: opened again after a failure, or when somebody stopped it, or opened
anyway. Only the latest listing is heard, its rows replace the ones before it, and one that
finds nothing empties the list (0026 item 2). What comes late for a document that has closed is dropped, since
no id is used twice.
Where entries are shown in folders, folders that the archive does not list have rows only up to `StoreTuning::unlisted_folder_rows`;
what is in one of the others is under the deepest folder that has a row, with the rest of its path as its name (0036 section 6).

## Whether a file is open already

Two paths are one document if the system resolves both to one place; if it did not say for either of them, equal paths are one (0066). So a
link, `..` or other capitals bring the open window forward, and a link that leads elsewhere by now opens what it leads to now. A hard link is another.

- **The store asks by an effect**, `Effect::FindPlaces`, since it may not touch the disk, and hears `Message::PlacesFound`. In the host `FilePlaces` answers it, from threads
  that nobody waits for longer than `StoreTuning::place_patience`, a second, and of which four at most are out. The function itself is the engine's, `resolved_place`, because
  a job compares with it too.
- **What waits:** every `OpenRequested` but the first file of an app that has none open, a call over files that an app answers one by one, and an operation on a document that
  starts a job, for that document's place alone. None waits for another, and quitting refuses them. `StoreView::is_a_request_waiting` is what keeps an app without a window.
- **A job is called by the name that the request had** for the archive, opens that path, and puts what it makes beside it (`OperationThing::Document { named }`; 0068). It is held to
  the place of the open document that it belongs to (`JobArchiveHold`), and stops with `ArchiveLeadsElsewhere` before it reads anything if the path leads elsewhere by then. Where that place is not known the
  job goes on, and the log says that it is not held.

## Which window a document is in

The store knows documents and no window (0017 item 1.2; 0021 item 3.6). Four things decide where a
document shows, each in one place (0021):

1. **The definition** says of a document kind whether its documents may share a window
   (`DocumentKindDeclaration::window_sharing`). The archiver's may.
2. **The plan** of each browser window has a housing node with its reason: `KdeHousing`,
   `MacosHousing`, `GnomeHousing`, `WindowsHousing`. KDE has `Tabs`, and the other three
   `OneDocument`. On Windows that is a limitation until a spike shows that tabs work in 0005's frame, and
   its node says so. On macOS the node also says whether AppKit may join windows into tabs.
   Conformance C13 asks for the node.
   What Quit ends is the plan's too: see [Jobs that outlive their windows](#jobs-that-outlive-their-windows).
3. **The store** records how each document was asked for (`StoreView::opening`): with which others, because
   one gesture is one intent; beside which document; and instead of which. It gives up a document of
   which nothing could be read for the first one opened in its window, in the same `update`.
4. **`diogenes_plan::place_document`** is the rule: given a plan's `DocumentPlacementPlan`, a new document and
   the windows there are, it names the window. Both Linux realisers call it, first in every turn and before
   anything closes. macOS does not: AppKit makes the window (0006 D4). It is tested without a toolkit, in
   `crates/diogenes-plan/tests/housing.rs`, for tabbed plans too.

The map from windows to documents is the realiser's, in its shell. Which prompt was put in which
window is too, because a window with an open question takes no document from outside.

## An archive that contradicts itself

A zip says most things twice. What is done when the two differ (0024) is in six places:

- **How many places can the directory start at?** `rust-zip` counts them (`src/end.rs`). One: it opens, and
  each false number is an `ArchiveAnomaly::EndRecordWrong`. Two: `BackendAttemptError::Disputed`, with the
  readings that can be opened (0024 item 1). Each has been tried, by the code that opens one, and what fails is
  not offered (0031 item 1).
- **The chain stops there**, as at a wanted password, so that no candidate that does not look opens it
  (`diogenes-job-engine`, `src/resolve.rs`; 0024 item 2.5). The job ends with `JobError::ArchiveDisputed`.
  Whoever has found a dispute never refuses afterwards, whichever reading is asked for, and a listing of a chosen
  reading whose worker dies is not started again: what somebody agreed to was a reading of that backend (0031 item 2).
- **Which reading**, for whoever knows better, is `ArchiveOpenOptions::reading`. It is in the seal, so a pinned
  job opens the same one (0024 items 2.1–2.4).
- **An entry's own header** is not read to open or list an archive, but where the directory shows entries on top of
  each other, and for links (`src/session.rs`, `src/sharing.rs`; 0037 item 2). When everything is listed the same job compares
  them all and says which differ (`JobEvent::OwnHeaders`), for which nobody waits, and nothing that goes wrong there is a failure
  of the listing. Whoever reads an entry compares its header again: no job believes what an earlier one found
  (`ArchiveJobReport::own_headers`).
- **What comes out of an entry** is what the directory listed, to the size and the checksum, or an error (`src/contents.rs`; 0024 item 4). Entries that
  share data are bounded together, and `EntriesShareData` counts them (`src/sharing.rs`; 0024 amendment 32).
- **What a person reads** is `JobEnd::failure`, of which no sentence names a backend or an offset. Those are in
  `diagnosis_of_end`, which the store writes to its log, and in the typed error (0024 item 3).
  `JobFailure::way_past` says that opening it anyway would help. On GNOME and KDE the page then has a second
  button, for the action that the scene's `UnreadablePart::way_past` names; it is placed there and nowhere else.
  Over a listing for which there is a `StoreView::contents_doubt` stands the scene's `in_doubt` part, with a
  sentence for each `ContentsDoubt` (0031 item 3.2). macOS and Windows have both in their plans: an alert and an `InfoBar`
  (0024 item 3 and its amendments 16–23, 46–48).

## State about the app, and state about a document

An observable is small state that enables, shows or is read by a script. What one is about is declared (0025):

- **The definition** gives each a scope, `OfTheApp` or `OfADocument`. A toggle is always the app's. That there *is* a
  document is no observable. It is a word: `ActionAvailability::InADocument`, `PlaceholderCondition::NoDocument`.
  Three well-formedness checks (`ObservableOfAnotherScope`, `WayOutNeedsADocument`, `OfferedWithoutItsDocument`) and conformance
  property C14 keep the scopes apart (0025 item 1, amendments 1, 3). A fourth, `FactOutsideDocument`, is for facts.
- **The store** keeps a document's values with the document. After every input the app restates its own, and in
  `ObservableWriter::each_document` those of *every* open document, because a value left alone would be a
  second copy to keep in step (0011 D2). `crates/diogenes-store/tests/many_documents.rs` holds the cost.
- **Whoever reads says where it stands**: `get(key, document)`, `is_available(action, document)`,
  `ChangeSet::contains(key, document)`. `None` is a window without a document, where a document's observable
  enables and shows nothing.
- **A realiser** passes the document its window shows, never the front one's, and reads everything again when that
  becomes another one. A store that has no window cannot tell it to (0025 item 3).
- **Not observables:** whether a pane is shown, which is the window's (0025 item 4.4); and facts, which are computed on
  a worker when a pane or a script asks (0025 item 5). The store works them out and the archiver's `ArchiverFactSource` says what they are; GNOME shows them in a pane and in Properties (`facts`, from one function), and KDE does with M3.H.

## Settings

Ruled by 0045. What is shared is built, and KDE's storage and page; the others' are not.

- **The store owns what is in force, the platform's storage what is remembered.** `StoreView::setting` reads the first. A realiser supplies the second, a `SettingStorage`, when the store is made, and it is asked what it holds before the first input.
- **A change is one thing, whoever asks**: a page, an action that flips one (`ActionEffect::TogglesSetting`) or a script. `Intent::SettingsChangeRequested` is checked as a whole, is in force at once, and goes to the storage as a numbered
  `SettingsWrite`. The storage writes, reads back what it wrote, and answers with `SettingsKept`; only then is a script answered. What could not be saved stays in force until the process ends, and is said.
- **What somebody changes outside wins**, as `SettingsObserved`. So does an administrator's lock.
- **A stored value that does not fit** is not used, not clamped and not written over: what lies beneath it is used, and the log has it. On GNOME nobody can know, because GLib hides it, and on macOS a write that failed is not reported: two
  exceptions, made by the platforms, to "never swallow an error".
- **How rows are arranged** is a setting of all documents: after a change the store asks the application's pure `arrangement()` for each, and derives anew where the answer differs. By which column a list is sorted is one document's, and no setting. It stays so when that column is put away, and the menu for sorting goes on having it: the plan says by which columns a command may sort and whether an order may outlive its column (`PlannedSortOffer`), and a realiser asks its functions and does not match on it (0063).
- **Quit does not wait for a write.** The realiser does, after its loop has ended (`StoreHandle::finish_settings`).
- **What holds until somebody sets it** may be the platform's own (0048). Each plan says it of every setting that its platform has, by its rules (C17), and the store is told with `SettingDefaults`, for which every composition is asked. GNOME's and KDE's programs make them of their plans, and GNOME's schema is made of its own too. In what order names stand is the platform's too: on GNOME as in Files, elsewhere our own (0019 D18).
- **An order of names is a pair** (`NameCollations`): one with numbers by value and one digit by digit, which differ in digits and in nothing else.

The archiver has three: `group-folders-first`, `order-of-names` and `when-a-file-manager-opens`. On KDE they are in `diogenesrc`, on a thread of their own (`KdeSettingStorage`), and in a `KConfigDialog`. On GNOME they are in `GSettings`, on a thread of their own (`GnomeSettingStorage`), and in an `AdwPreferencesDialog`; without its schema, or while the folder of a file that they are kept in is closed, they cannot be changed there, and the dialog says which it is (0045, 59 to 61).

## Jobs that outlive their windows

Ruled by 0027, and built in the store and on GNOME and KDE. macOS and Windows have it in their plans.

- **Whom a job serves** is declared with its operation (`OperationJobServes`). `TheDocument`: closing the document cancels
  the job, as with a listing. `ThePerson`: it outlives every window, and ends by itself or by being cancelled (0027 item 1).
- **Closing never asks** because of a job, on any platform (0027 item 2). A job's question outlives the document, and
  is put in a window without a parent if there is no other. On macOS that is a window of ours and no alert (0039).
- **The process lives** while `StoreView::jobs_that_outlive_windows` is not empty, and shows them where the plan's
  `without_window` or `without_frame` says. On GNOME that is a notification, or a small window where
  notifications do not last. Conformance C15 sees that there is always a place (0027 items 3, 4).
- **Quit** closes every window on GNOME and Windows and ends no job. On KDE it closes the window it was invoked in, as that
  window's close button does (`KdeActionEffect::CloseWindow`; 0019 D15, "for now"), and this is built. **Only macOS' Quit asks**,
  since there it must end the process: `Intent::QuitRequested`, answered by `StorePlatformRequest::QuitDecided` when each job that
  was stopped for it has ended. A script's `quit` on Qt's own D-Bus object is intercepted on KDE, so that it loses no
  work (0027 item 5). What a quit does not close, on GNOME and KDE, is the window or box that is all there is about how a job ended; every refusal goes
  (0053 section 8, "Now"). Such an end is in the log too.
- **The end of the session** is held up for the same jobs where the platform lets an app do so; on KDE it does not yet
  (0027 item 6, Deferred 1).
- **A job that has ended** is forgotten some time later, and never before a sink was shown its end (0026, amendment by M2.G;
  `StoreTuning::ended_jobs_kept`).

## What a person is asked and told

- **A job's question** is state in the store, and a dialog on the screen. *Leaving* it is no answer: it stays open, the job goes on, and the job's row has "Answer…" (`Intent::JobQuestionSetAside`; 0028 items 1, 3).
  Escape presses the button called "Cancel" if there is one. Which it is, each question's plan says. Stopping a job is a command and never an answer.
- **A call over several things is answered thing by thing**, once, when all are over (`OperationDeclaration::answers`, `OperationCompletion::ForEach`; 0029). `Refused` means that nothing was done.
- **A refusal is heard in one place**, `Flow::hear`: by the caller if one waits, by the person if a gesture led to it, and by the log always (`RefusalHearer`; 0030; how the job *began* decides, 0040 item 3). The person gets one alert for each gesture,
  by the plan's node `refusals`. Nothing in the shipped app refuses a person anything yet.
- **How a job ended** is a toast, a row, a notification, a message or a box, by the plan. What did not come out as asked is told by number and class. Which, and why, the engine keeps an account of, by cause, and the store holds it (`StoreView::job_account`, `JobAccountCounts::standing`); a report shows it on GNOME and KDE (0033). On GNOME a job that failed, or was cancelled and left something behind, is told in an alert over its archive's window, which waits until nothing else is asked or told there (0058; `job/not_done.rs`).
- **A job that stops** cleans up first, for as long as that takes, and says so where there are rows (0036 section 5; 0041 item 13). What it made it takes back, unless each file goes to its place by itself: those stay.

- **What a job's line tells, of several things that are true of it,** is the plan's order, as data: the store says which circumstances hold (`StoreView::job_circumstances`), and `PlanJobLineOrder::told` finds the first that counts. Why a list has no rows is a case that the store names
  (`StoreView::empty_list_case`), and each plan has something for each, or a reason for nothing (`PlanTold`). So a realiser holds no order of its own, and a silence is written down (0054).

- **A job says how much it will make** before it makes anything (`JobEvent::Planned { makes }`), and asks whether to go ahead in two cases: if folders that no entry stands for are more than `max(10,000, 4 × entries)`, and if all of it is new at the
  destination and the disk says that it does not fit, in bytes or in number of files. Unattended it fails with a typed error, and nothing is written. An archive without an index is counted as it is read (0036 sections 1 to 4; the engine's `pipeline/extract/makes.rs`).

## The GNOME realiser

It fills the same roles as the KDE realiser in the walk above, and differs so:

- **Widgets and actions.** Every widget is built in Rust from `GnomePlan`. Every
  offered action is a `GSimpleAction` named by its wire id; the remote
  `org.gtk.Actions` is a click by another route, not the automation interface
  (0010 D1–D2).
- **Collection.** One object, `GnomeCollectionModel`, is both `GListModel` and
  `GtkSelectionModel`, and shows one folder at a time. A sort or a rebuild
  empties the list and refills it, in two signals, and so does a splice of more than
  100 000 rows (0010 D4; 0020 item 4). An icon comes from `CollectionSnapshot::kind`.
- **A document that could not be read** has a status page in place of its list, by
  `GnomePartRealisation::Unreadable` and `StoreView::listing` (0020 item 1). KDE has a message above the
  list, `KdePartRealisation::Unreadable`; the macOS and Windows plans have no node for it yet.
- **Text from outside**, a name in an archive above all, reaches GTK only through the
  store's `legible_text`; a NUL would end the process (0020 item 6).
- **Automation** is planned and not built (roadmap M4.E), and the app says so in its log. A `GnomeAutomationEndpoint` is to serve the
  designed interface on `GApplication`'s own connection, from a thread of its own that holds a
  `StoreInbox` and no `StoreHandle`; replies that list entries are to be paged
  (0010 D3).
- **Drag and copy out** are not built (roadmap M5.F). One provider is to serve both. A drag is to extract only after
  the drop, a copy only on paste, into a private cache directory from which the
  destination copies; so large transfers will be written twice (0010 D5).
- **Settings** are in `GSettings`, on a thread of its own; a missing schema is reported, not fatal
  (0010 D6; 0045 section 4). The schema is emitted from the plan, checked in, and staged with what
  `glib-compile-schemas` makes of it.
- **Columns** are as wide as the widest text that their format writes, measured in the person's font, and none goes because the
  window is narrow: the name keeps sixteen characters, and then the list scrolls sideways (0043).
- **Floor and sandbox.** The GNOME 51 runtime. The Flatpak has
  `--filesystem=host`, and the app must be correct without it: the realiser
  reports each document's `DocumentReach` (0010 D7).

## Decided and not built

Each is a package of the roadmap. Until it is done the code does the older thing, and the sections above say that.

| Decision | What it will change | Package |
|---|---|---|
| 0033, sections 4 and 5 | the end of a job says how many did not come out as asked, by class, and a report says which; an ended row, and what an earlier run left behind, has a close button. It is planned on all four, and built on GNOME and KDE | M8 |
| 0035 | a script's selection: names in one list, patterns in another | M4.I |
| 0019 D16, the owner's | on KDE, Ctrl+E extracts the selection where there is one, as in Ark; a rule of the KDE resolver alone | M2.X |
| 0045, sections 3 to 5 and 7 | a storage of settings and a page of them on macOS and Windows, where they are planned. GNOME and KDE have both | M8 |
| 0039 | the window for a question on macOS, which is planned | M8.Mac-d |
| 0010 D3; 0004 D5.5 | the designed D-Bus interface for scripts, on GNOME and on KDE: its names are planned, and nothing serves it | M4.E |
| 0010 D5 | dragging out of a window and copying to the clipboard, on GNOME | M5.F |
| 0053, sections 2 to 7 | an end that nobody has read is written down when it comes, so a quit closes what tells of it and the next window says it | M8.Both-b |
| 0060 | a failure crosses as an English text with its values still typed, and whoever shows it formats them; a refusal says whether its words are its own or the plan's, which three about settings are | M8.Both-f, M8.Both-g |
| 0064 | a measure that something else determines is planned as that relation, and one that is only a choice as a number with its own reason; a realiser has neither, and `plan --check` looks. Rows of jobs on GNOME wrap in what the narrowest screen leaves, at every text size | M3.AM |
| 0065 | in a plan's words, what a job works on is `{worked_on}` and an open document `{document}`, and no longer `{archive}`; each text says which arguments it takes, and C21 holds it to that | M3.AL |
| 0067 | a plan that asks for the widest text of a value that has none is refused by C22, and a realiser has no number of its own for it: such a column is as wide as its title. KDE has both; the others do not yet. On macOS and Windows sizes, dates, shares and flags are as wide as their format's widest text, and the other widths are called estimates until M8 has looked | M3.AM |
| 0069 | folders stay on top of a list that is turned round on GNOME, KDE and macOS and go below the files on Windows, if a look at Explorer bears the accounts out; the plan says it, and Windows' setting has words of its own | M8.Win-i |
| 0070 | a job that was cancelled, or failed, says how many finished things it left in place, if there are any or if nobody can know: a toast and a row on GNOME, a message in the page on KDE, and it stays until somebody closes it. Without a window it is written down as in 0053. Today whole files that a stopped job leaves are told by nobody | M3.AN; the record, M8.Both-b |
| 0075 | in KDE's side panel the spelled-out form of a name stands below its label, over the whole width, in as many lines as it takes, and is never cut; beyond twelve lines it scrolls. The plan says where a fact's value stands (`KdeFactValuePlace`) and that its lines end anywhere. Today it is one line cut in its middle, so that a hidden character in the middle of a name is cut out of the very row that is to show it | M3.AS, after M3.AR and before M3.AL |

## The life of a definition change

1. Edit the definition (`apps/archiver/definition`), a rule table
   (`crates/diogenes-idiom-<p>`) or an override (`apps/archiver/idiom`).
   Change a shared hint when every platform should move; write an override,
   naming the rule it supersedes and why, when one should (0001 D5).
2. If the edit is ill-formed, compilation fails in
   `const _: () = ARCHIVER.assert_well_formed();` (0001 D1.1); `xtask plan
   --check` prints the full diagnostic from `AppDefinition::problems()`
   (0002 D10.5). An operation without a handler arm does not compile (0001 A4).
3. Otherwise the build fails in `archiver-plans`' build script, naming the
   stale plan and the command to run (0001 D3.5).
4. `cargo xtask plan --write` resolves all four platforms on this host, runs
   the conformance properties on each plan, C1 to C20 and what a platform has of its own, and rewrites
   `plans/<platform>/plan.rs` and that platform's artifacts (0001 D3.3–D3.6;
   0002 D10.4). A failed property, an override that did not apply or changed
   nothing, or a purity violation fails here (0001 D5.2).
5. Read `git diff plans/`: it is the review of what the change does on each
   platform. `cargo xtask plan
   --explain <platform> <wire-id>` gives the reason for every node of one
   declared thing (0001 D3.3–D3.4; 0002 D10.1).
6. Commit the regenerated plans with the change that caused them. A merge
   conflict in `plans/` is resolved by regenerating, never by editing
   (0001 "Consequences", Motion 09).
7. Build, stage, run, look: `cargo xtask verify <target>` (0009 D7–D8).

## Non-Rust code, and its budgets

| Platform | What | Where | Budget |
|---|---|---|---|
| KDE | Generated C++ (libqt6c units), unedited and hash-checked | `crates/diogenes-kde-qt6c-sys/vendor/` | Any amount; each unit listed with a reason in `wrappers.toml` (0004 D2, D4) |
| KDE | Hand-written C++ supplement | `…/supplement/` | 300 counted lines; one projected symbol per function; no string literal; a row in `SUPPLEMENT.md` (0004 D4) |
| macOS | One generic Swift runtime and its C header | `crates/diogenes-realise-macos/swift/` | Names no app concept; re-argue at about 300 lines or a second file (0006 D6.1, "Revisit if"; 0006 A1) |
| macOS | Generated App Intents declarations | The build directory; never committed | One `AppIntent` per verb, each a single call into the runtime (0006 D6.1) |
| Windows | None | — | No C#, no C++, no compiled XAML; `XamlReader::Load` strings only in `islands/markup.rs` (0005 D7) |
| GNOME | None | — | Zero lines; no `.ui`, Blueprint or templates (0010 D1.1, D1.4) |

No QML, `.ui`, `.kcfg`, nib or Objective-C exists anywhere (0004 D1.1, D2.2;
0006 D2, D6.1; 0010 D1.1). No shell runs in the build path; `tools/headless-run` is
session plumbing (0009 D1.4). `cargo xtask check-platform-sources` holds the
allow-list of every non-Rust source file, each with its justification, and
fails on any other (0006 D6.1). Generated text artifacts are checked in under
`plans/<platform>/` (0001 D6). GNOME's are the `.desktop` file, the D-Bus
activation `.service`, the AppStream metainfo, the `.gschema.xml`, which holds
its digest as a key (0018 item 5), and the introspection XML: a file is emitted only if
something other than our own process reads it (0010 D1.2, D6.2, D8).

## How things are verified

| Where | What | Source |
|---|---|---|
| Any host (in CI: Linux, Windows and macOS) | `cargo test` over the default members: pure crates, engine, and the store's scripted 10⁶-entry scale session. What runs inside `update` is optimised there, as its budget wants (0040 item 1). `archiver-core`, a default member by name, runs the same session with `ArchiverApplication` | 0009 D4.6; 0003 D2.5; 0011 D8.4; 0013 |
| Any host | `cargo xtask check`: all four plans current and conformant; layout; build matrix; platform-source list; KDE vendor and binding checks | 0009 D8 |
| Any host | The engine without a UI: `diogenes-job --spec-json … --events json-lines`; both hosts against the same transcripts; the per-backend fixture corpus | 0008 §1.3, §2; 0007 D8 |
| Sandbox | GNOME and KDE: built in the Nix dev shell, staged, run under `tools/headless-run`: screenshot, AT-SPI dump, D-Bus dump; held against the plan, the picture against the tree, and what the app prints against nothing; Open and Quit are done over the bus, and the exported actions are compared with the plan (0023 item 1). The KDE and GNOME realisers' own tests run there too. A pointer can click (`tools/headless/pointer.py`) and keys can be pressed (`keyboard.py`); a few of `verify`'s runs use them, and the rest go over the bus. `verify kde` runs the KDE gallery too. *Later:* on GNOME, a query answered while the UI thread is blocked (M4.E), and a drag to Files with a slow job (M5.F) | 0009 D1.4, D11.1; 0004 D7; 0010 "Consequences"; `docs/research/linux-dev-environment.md`; `docs/research/plan-against-accessibility.md` |
| Sandbox | Windows tier 1: cross-checked for `x86_64-pc-windows-gnullvm`; classic chrome under Wine. Evidence about our logic, never about Windows | 0005 D10 |
| Hosted runner | The bare-host suite on Windows and macOS, for each push. The spikes W0–W5 and S1–S3, which have run. *With M8:* Windows tier 2 on `windows-2025-vs2026`: the UI Automation tree against `WINDOWS_PLAN`, screenshots, the scale test | 0005 D10; 0006 D7; `docs/research/hosted-runners.md` |
| The owner's machines | Windows tier 3; a real Mac; a real Plasma session | 0005 D10; 0006 Deferred 2–4; 0004 Deferred 8 |
| Not yet anywhere | GNOME Shell and Mutter, a Plasma session, anything inside Flatpak, a screen reader, the end of a session, a right-to-left language: `docs/milestones/m2/README.md`, "Not checked" | 0010 "What was checked", Deferred 1–2 |

A build-matrix cell is "promised" only when `targets/evidence.toml` records
that someone ran it; until then it is "expected" (0009 D10). A commit says
which tiers ran (0005 D10).

## Glossary

Terms the sections above already define are not repeated.

- **Wire id.** A stable kebab-case string id (`ActionId("extract")`) that
  ends up in files users keep; written out, never derived (0001 D2).
- **Operation / action.** What can be done, with typed parameters and a
  consequence: the automation verb. One way of offering it to a person
  (0002 D2–D3).
- **Phrase, message.** What something is *called*, in two casings, to which a
  plan adds what its platform adds (0002 D8). What the user is *told*, in whole
  sentences, from which a plan may only take the final full stop (0015 D2).
- **Hint.** A value rules read and a realiser cannot name (0002 D9).
- **Scene shape.** A closed, typed kind of window: `Browser`, `FactSheet`
  (0002 D5). **Part.** A role-typed slot in one; a **hand-written part**'s
  toolkit code lives in the binary crate (0002 D5; 0001 D5).
- **Question, prompt.** A prompt is store state; its question is gathered
  parameters, a consequence, a job's question, or a declared one (0002 D7).
- **Override.** An app-owned, typed, per-platform change to what a rule
  produced, naming the rule it supersedes (0001 D5.2; 0001 A9).
- **Intent, message, effect.** What a user did; what a worker reports; what
  `update` asks to be done elsewhere. All data (0003 D1, D3).
- **Scope, notice.** How the app may cause things (`StoreUpdateScope`); what
  the library tells it after handling an input (`StoreNotice`) (0011 D3–D5).
- **Disposition.** What "open this" means: show it, extract it, or ask
  (`OpenDisposition`); chosen by `OpenDispositionPolicy` (0013).
- **Origin, attendance.** Where a request from outside our windows' actions
  came from (`RequestOrigin`), and whether a person is there to be asked,
  which follows from the origin alone (0012 C7).
- **Snapshot, transition.** An immutable, versioned presentation of a
  collection with no O(n) method; how it relates to the next (`CellsChanged`,
  `Spliced`, `Permuted`, `Rebuilt`) (0003 D5).
- **`EntryId`, `SnapshotRow`, `EntryRef`.** Who an entry is for the life of
  a document; where it sits in one snapshot; how the listing backend
  addresses it (0003 D5; 0007 D5).
- **Job command, job control.** Everything a job can be told; the subset a
  platform facility may ask for: pause, resume, cancel (0012 C8).
- **Staging, commit unit.** Partial output lives in one staging directory, or,
  for a whole archive where a directory is refused, one sibling file; the commit
  unit says how it leaves (0008 §5; 0008 A26).
- **Reach.** Whether an archive's own folder is usable or we were given one file
  (`DocumentReach`) (0010 D7.3).
- **Transfer.** Entries extracted to a private directory for a drop or a paste on
  GNOME; deleted a day after its last delivery (0010 D5.5, D5.7).
- **Backend roles.** An entry-level *backend*, a whole-verb *delegate*, a
  *destination applier*. The **floor** is the pure-Rust backends compiled in
  everywhere (0007 D1).
- **Chain, pin, seal, hand-off.** Candidates tried in order by opening, until one
  succeeds or something happens that no other could do better (`BackendAttemptError`,
  0016 item 1); a
  listing's backend pinned to later jobs by its seal; the one verified mix
  (0007 D4–D5). One **rule** gives a chain its order; which one is settled when
  the worker knows the format (0014). The **candidate set** maps ids to the code a build carries,
  with a reason for each it does not (0012 C3).
- **Target, capability, hole.** A checked-in description of what a build is
  for; what a host can produce for it; what it cannot, said loudly and
  compiled in (0009 D5–D6).

## Resolved conflicts

Settled 2026-12-25. The answers are in the sections above and in the rulings;
other documents cite these ids.

| Id | Was about | Settled by |
|---|---|---|
| C1, C2, C4 | which crate declares the path types, `JobStageContext`, `JobObserver` | 0012 C1, C2, C4 |
| C3 | how `run_job` finds the backends | 0012 C3 |
| C5 | splitting the job vocabulary from the archive's | 0012 C5, E3–E5 |
| C6 | how the store calls the app | 0011 |
| C7 | two intents for one "open", and who may be asked | 0012 C7; 0011 D4 |
| C8 | how a platform job facility controls a job | 0012 C8 |
| C9–C13 | where 0011 and 0012 met: origins, opening, endings, job records, job events | 0013 C9–C13 |
| G1 | the GNOME frontend. New against the provisional choice: drag-out is offered | 0010 |

Gaps found while writing the archive and job data are settled by 0014, in the
vocabulary by 0015, in the archive traits by 0016, in the store's contract by
0017, in the plan types by 0018, by the first realiser by 0020, by the second
reader of the zip backend and the list job by 0022, and in the tooling by 0023. 0021 settles
which window a new document takes, which 0020 had left open. 0024 settles the first three
questions that 0022 had referred ("An archive that contradicts itself", above). 0025 settles whose
an observable, a toggle or a fact is, which 0017 had referred. What the second reader of the store and
the application core found is settled by 0026. 0027 settles what becomes of a job when its window closes or the app is quit. The
records they change have amendments. 0028 settles what a person can answer to a job's question. 0029 settles what a caller gets back of an operation
that was to be done to several things: one answer, thing by thing, when all are over. 0030 settles who hears a refusal that nobody waits for: the
person who made the gesture, in an alert, which GNOME and KDE show. 0031 settles where "Open Anyway" may end: in a reading of the backend
that found the dispute, or it is not offered. What the second reader of the store found where the parts of M2 meet is settled by 0040: when the app
has ended for the store, whose a refusal is after a job, and what a timing gate may assert. 0032 is the same for the job side: what an archive keeps private, whose date a question shows, when an old file may go. What the second reader of what M2 shows on GNOME and KDE found is
settled by 0041. 0033 to 0039 settle seven questions that those readers and the packages had referred; the table [Decided and not built](#decided-and-not-built) has them.
In `docs/decisions/motions/`, 28 to 33 wait for a judge: how somebody outside asks to extract an archive that is not open; what a definition may say without the app's code; what gives way in a narrow window on GNOME; "Cancel" or "Stop",
on macOS and on Windows; and whether a taken name can be answered by the files' dates. Two more want a motion: how foreign code
is known before it is loaded (0022 "Referred", 4), and what a build host is (0023).

## Unresolved conflicts

Nothing below is a ruling. (C14 below is a conflict. The conformance property C14 of 0002 D10.4 is another thing.)

- **C14. How a script on GNOME reads what is not an entry.** 0010 D3.4: "Queries
  read `StoreInbox::publication` on that thread", and D3.2: the endpoint holds
  "never a `StoreHandle`". But a publication holds one document's entries,
  snapshot and selection (0003 D8.1), while automation properties are also drawn
  from "observables, columns, facts **and settings**" (0015 D3.1), and the list of
  open documents is in no publication. *Provisional:* entries and selection come
  from the publication. Anything else is small state, so its read takes one store
  turn, asked for through `StoreInbox` and answered later; 0003 D8.1 keeps only
  *bulk* reads off the UI thread. The request needs a signature (M4.A).

Gaps, with the provisional choice:

- **G2.** `SettingId` and `ObservableId` are used by 0002 but missing from
  its list of id families; both are added.
- **G3.** Settled for the vocabulary's own types: they have landed in
  ui-model, each marked in its documentation. For
  the rest: types named without a shape (`ActionContext`, `DocumentId`,
  `PromptId`, `ParamValue`, `PhraseArguments`, and those 0011
  D5 and 0012 C5.2, C8 mark) get minimal shapes in the roadmap's M0, each
  marked. `ActionContext` must be able to carry locations a platform's shell
  hands over (0012 "For other areas").
- **G4.** 0006 D1.2's "abstraction crate" is two crates:
  `DocumentCommitPolicy` in ui-model; `DocumentLocation`, `OpenDisposition`,
  `RequestOrigin`, `DocumentFileEvent` in the store.
- **G5.** `DeclaredRef` goes in ui-model, `render_label` in plan;
  conformance checks live in each idiom crate.
- **G6.** No crate is the command-line interface 0002 D2 and 0005 D8.2
  assume; until ruled, the product binary parses its own arguments. Whatever
  is ruled must let a command line state its origin (the default is
  `Automation`) and invoke an action (0012 C7.2, "For other areas").
- **G7.** Settled: the gallery's build script resolves its `KdePlan`, and nothing
  of it is checked in (0004 no. 42).
- **G8.** The layer metadata marked † above.
- **G9.** The roadmap's M1 lists through `InProcessJobHost` alone; 0008 §1.3
  ("both hosts … in the first milestone") is read as the job engine's first.
- **G10. The job data cannot yet say one thing 0010 needs**: the folder an
  extraction is placed relative to (0010 "Consequences", 0002). No ruling fixed that
  field; `JobKind::Extract` gains it when the first package needs it. The other half, a staging
  *file* (0008 A26), needed no field: `JobStagingPlan::sibling_files` works its name out.

## Known unknowns

The deferred items that most threaten the design, with what settles each.

1. **What the Windows spikes left open.** W0–W5 ran and none of 0005's F1–F4 was needed: islands in a Rust Win32 frame work. W2
   passed in part: putting back a much-divided selection takes seconds, so it is done in idle slices (0005 "Spike results").
   Open: input methods, tabs in our frame (0021 Deferred 1), a Windows 11 client. Settled by M8 and the owner's machines.
2. **What the macOS spikes left open.** S1–S3 ran and no retreat was needed: the `NSDocument` shell, Cocoa Scripting and the listing
   of App Intents work. An ad-hoc signed app cannot *run* its intents (`docs/research/macos-spikes.md`). Settled by a signing identity.
3. **How much of a plan can be compared with an accessibility dump.** Settled in its first form: what is there, its words and its order can,
   its looks cannot (`docs/research/plan-against-accessibility.md`). Whether it lasts for a window with everything in it: M3.J.
4. **`databake` over the real plan vocabulary** (0001 Deferred 4) is settled: `xtask plan --write` writes all four plans
   with it.
5. **Are parts the unit of reuse, and are three prominence levels enough?**
   (0002 Deferred 1–2) is settled for this app, on GNOME and KDE: yes, and yes (`docs/research/vocabulary-measured.md`).
   To be counted again with M5.D's actions, and when macOS and Windows have been looked at (M8).
6. **Collections at 10⁶ in real toolkits**: what a screen reader says when a
   GNOME sort empties and refills the list (0010 Deferred 3); where a list should be after a sort
   if nobody chose a row (`docs/research/gnome.md` §8.5); and a prefix search that is not O(n), which nobody has
   designed (0003 D2.3, A5). Settled by measurement.
7. **Soundness of the generated Qt ABI** (0004 Deferred 1, 3, 4). Settled by
   gallery tests under AddressSanitizer.
8. **The Linux floor, and what a Flatpak user gets** (0004 A5; 0007 A4; 0009
   Deferred 1–2). Settled by building one.
9. **The worker on real packaging**: the macOS sandbox hand-off and per-job
   spawn cost (0008 Deferred 1, 3). Settled on a Mac and by measurement.
10. **The vocabulary cannot say that something happened** (a test that found an
    archive intact), which is a candidate for a litigated motion and wanted by
    whichever package declares `test` (no milestone does yet); nor that a
    parameter depends on another, which a refusal says instead (0015 Deferred
    1–2; 0042 section 9). That one may be absent it can say (0042).
11. **No design exists** for translation (0002 Deferred 3), for the backends
    page (0002 Deferred 8), or for how a per-platform presentation choice
    such as hiding `__MACOSX/` (0007 D6) enters the store when a realiser may
    not decide it (0001 D4.4). Until ruled: English, no page, nothing hidden.
12. **What "open this" should do from a file manager.** Ruled: `Browse` unless the
    request asked otherwise, with that one case adjustable (0013). Whether it is
    the right default on macOS and GNOME is settled by using it there.
13. **Whether an effect only one app means needs its own channel** (0011
    Deferred 3). Settled by the first operation that needs it. (How a refused
    operation tells a person is ruled: 0030.)
14. **Whether the job vocabulary was cut in the right place** (0012 Deferred 1,
    6). Settled by the gallery: right for state, progress and questions, and wrong for the end, which has
    moved (0052). The stream of events is still one, until an app without archives is to ship.
15. **What a job boundary frame cannot hold.** Settled: a message goes on in the next frame
    (0008 amendment 40).
16. **Whether a pid is enough to kill a child on Windows** (0012 Deferred 4). Settled by the first subprocess
    delegate. (What KDE's `doKill` returns is settled: `true`, 0012 amendment 15.)
17. **Drag and paste out of GNOME windows** under Mutter, and from inside Flatpak
    (0010 Deferred 1–2). Offered until a run there fails; then the plan says
    `NotOffered`.
18. **What the sibling-file commit leaves on a document portal** if the worker is killed (0010
    Deferred 4). The commit works there (0010 A6). On the host the unfinished file has another
    name, which the journal does not know. Settled by a run from the Flatpak, with the worker
    killed midway.
19. **What a job without a window can rely on**: whether KDE's logout can be held up, whether a notification from inside
    Flatpak lasts, and how macOS tells a script's quit from a person's (0027 Deferred 1–3). Settled by a real Plasma session, by the first
    Flatpak, and by M8 on the hosted runner.
20. **What two writers cost on a disk that seeks**, and a comparison of headers beside an extraction, on such a disk or a share. "Resume" and an answer can bring the first about (0034 Deferred 2; 0037 Deferred 1). Settled
    by M7.E, on real disks.
21. **Whether a second reader finds as much in M3** as in M2, where most faults were where two packages meet. Settled by having one.
