# Architecture

Read `VISION.md` first. This file maps what decisions 0001–0009 in
`docs/decisions/` decided, read together. It decides nothing. Statements cite
their ruling as "(0003 D6.2)"; "(0001 A9)" is item 9 of that record's appended
"Amendments". Where the rulings do not fit, or leave a hole, see
[Unresolved conflicts](#unresolved-conflicts). As of 2026-12-24 there is no
code: this is what is to be built, in the order `docs/roadmap.md` gives.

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
(0003 D1–D2). Everything that reads an archive or writes a destination is a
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
| `diogenes-plan` | ui-pure | The four plan types, conditions, `Because`, `IdiomRuleId`, `PlanDigest` (0001 D3.2, D7) |
| `diogenes-idiom-{macos,windows,kde,gnome}` | ui-pure | Rule tables, `resolve_<p>`, override types, artifact emitters (0001 D3, D5, D6) |
| `diogenes-store` | store | The UI-thread store, intents, messages, effects, snapshots, selection (0003) |
| `diogenes-realise-{macos,windows,kde,gnome}` | ui-toolkit | Executes a plan against the toolkit; holds the waker, change sink and collection adapter (0001 D4; 0003 D9) |
| `diogenes-kde-qt6c-sys` | ui-toolkit† | Vendored generated C ABI for Qt/KF6, the supplement, raw bindings (0004 D2) |
| `diogenes-kde-toolkit` | ui-toolkit | Ownership, strings, callbacks and UI-thread proof over the raw ABI (0004 D3) |
| `diogenes-kde-gallery` | product-binary† | A second, non-archiver client: the test that the KDE closure is generic (0004 D7) |
| `diogenes-winui-sys` | ui-toolkit† | Committed `windows-bindgen` output for the Windows App SDK (0005 D7) |
| `diogenes-automation-com` | ui-toolkit† | The `IDispatch` local server (0005 D9) |
| `diogenes-shellext-windows` | product-binary† | `IExplorerCommand` cdylib; no UI toolkit (0005 D8–D9) |
| `diogenes-archive-model` | engine† | Archive data types and pure functions; serde + std (0007 D2, D4–D6; 0007 A1) |
| `diogenes-archive` | engine† | Backend, delegate and applier traits; chain resolution (0007 D3–D4) |
| `diogenes-backend-<id>` | engine† | One crate per backend or delegate, named by its id (0009 D4.3) |
| `diogenes-job-proto` | engine | Every type that crosses the job boundary (0008 §2–3) |
| `diogenes-job-engine` | engine | `run_job`, pipelines, planner, commit primitives (0008 §2–5) |
| `diogenes-job-host` | engine | `JobHost`, both hosts, the staging journal (0008 §2, §5) |
| `diogenes-job` | product-binary | The worker; also the headless entry point (0008 §1.3, §2) |
| `diogenes-build-model` | build | Pure: target descriptions, the step table, `resolve_build` (0009 D5–D6) |
| `diogenes-buildkit` | build | Probes, SDK fetch, cc/Swift helpers, staging, closure check (0009 D4) |
| `archiver-definition` | ui-pure† | `ARCHIVER` and the app's closed enums (0001 D1; `apps/archiver/definition`) |
| `archiver-idiom` | ui-pure† | The four override files (0001 D5.2) |
| `archiver-plans` | app† | `plans/`: generated plans and artifacts, with a verifying build script (0001 D3.3, D3.5) |
| `archiver-core` | app | This app's state, `update`, effect wiring (0009 D4) |
| `archiver-{macos,windows,kde,gnome}` | product-binary | Composition root and hand-written regions; staged as `diogenes` (0001 D7; 0009 D4.1–D4.2) |
| `xtask` | build | The only orchestrator; app-specific (0009 D1, D4) |

Also at the root: `targets/` (one TOML per build target, and `evidence.toml`;
0009 D5, D6.4), `packaging/` (0009 D9), `tools/` (the headless session),
`docs/`.

```mermaid
flowchart TD
  %% an arrow reads "depends on"
  subgraph pure["ui-pure: platform is a value, never a cfg"]
    model[diogenes-ui-model] --> hints[diogenes-ui-hints]
    plan[diogenes-plan] --> model
    idiom["diogenes-idiom-{p}"] --> plan & model & hints
  end
  subgraph engine["engine: no toolkit"]
    proto[diogenes-job-proto] --> amodel[diogenes-archive-model]
    archive[diogenes-archive] --> proto
    backends["diogenes-backend-*"] --> archive
    jengine[diogenes-job-engine] --> archive
    host[diogenes-job-host] --> proto
    host -. "InProcessJobHost only" .-> jengine
    worker(["diogenes-job"]) --> jengine & backends
  end
  store[diogenes-store] --> model
  store -- "allow-listed edge" --> proto
  subgraph toolkit["ui-toolkit: one closure per platform"]
    realise["diogenes-realise-{p}"] --> plan & model & store
    realise --> binding["kde-qt6c-sys + kde-toolkit / winui-sys / objc2 / gtk4-rs"]
  end
  subgraph app["apps/archiver and plans/"]
    def[archiver-definition] --> model & hints
    aidiom[archiver-idiom] --> def & idiom
    plans[archiver-plans] --> plan & model
    plans -. "build-dependency: verifier" .-> aidiom
    core[archiver-core] --> def & store & host
    bin(["archiver-{p}"]) --> core & plans & realise
  end
  xtask([xtask]) --> aidiom & idiom
```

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
   engine crate, except edges on a written allow-list; today that is
   `diogenes-store → diogenes-job-proto` (0009 D4.4; see C4, C5).
6. **The job boundary is data.** `diogenes-job-proto` is serde + std; the
   engine knows no host and no toolkit; the worker links no GUI library
   (0008 §2). `dlopen` backends have no link-time dependency (0007 D7).
7. **The store is platform-free** and denies blocking calls (0003 D2.6).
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
(0009 D4.4); clippy `disallowed-methods` and
`disallowed-types` plus a source scan in `xtask plan --check` for rules 1 and
7 (0001 D1.4; 0003 D2.6); the linked closure is read from the built artefact
for rule 6 (0009 D7.4). `cargo xtask check` runs every check that needs no
toolkit (0009 D8).

## The life of one gesture

"Extract To…" on the selected entries, on KDE.

1. **Definition.** `archiver-definition` declares an `OperationDeclaration`
   (`OperationId("extract")`, typed `params`, `OperationRuns::AsJob`) and an
   `ActionDeclaration` whose `ActionEffect::Performs` binds `destination:
   ParamBinding::Ask` and the entries to `CurrentSelection`. The action is
   listed as an `ActionRelevance` in the `CollectionPart`'s
   `selection_actions` (0002 D2–D5).
2. **Plan.** `resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD,
   KDE_OVERRIDES)` yields `KdePlan`: the action's name in the action
   collection, its resolved label (the ellipsis derived from `asks()`), icon,
   shortcut, its menu, toolbar and context-menu placements, the composition
   of its gathering dialog, and where its job shows, each node with a
   `Because`. The `.rc` is emitted from the same plan. Both are checked in
   under `plans/kde/` (0001 D3; 0002 D3.2; 0004 "Consequences").
3. **Realised action.** `realise_kde(&KDE_PLAN, &ARCHIVER, store)` creates a
   `QAction` in the window's own `KActionCollection`; `setupGUI` places it
   from the `.rc`. `QAction::setEnabled` follows `StoreTurn::changed`
   (0004 D1.2–D1.3, D5.1; 0003 D7.1).
4. **Intent.** `triggered` reaches one callback, which calls
   `StoreHandle::dispatch(Intent::ActionInvoked { action, context })`
   (0004 D5.1; 0003 D3, D4.2).
5. **Store update.** Store library code finds the declaration; because the
   action asks, it raises `PromptQuestion::Gather`. In the next turn the
   `ChangeSink` shows the dialog the plan names; its answer returns as
   `Intent::PromptAnswered` with `PromptAnswer::Gathered`. The operation is
   `Benign`, so no `PromptQuestion::Consequence` is raised. The app's
   handler, an exhaustive match on `ArchiverOperation` in `archiver-core`,
   returns `Effect::StartJob(JobRequest)` holding a `SelectionRef`
   (0002 D7.2; 0001 A4; 0003 D1.3, D6).
6. **Job request.** The `EffectExecutor`, off the UI thread, resolves the
   `SelectionRef` through the `EntryTable` to `EntryRef`s in an
   `EntrySelection`, fills `JobSpec.backend` with `BackendChoice::Pinned
   { seal }` from the pure `choose_backend`, and calls `JobHost::start`. The
   host names the staging directory and writes its journal first
   (0003 D1.3; 0007 D4.3, D5; 0008 §3, §5).
7. **Worker process.** `WorkerProcessJobHost` spawns `diogenes-job` and
   exchanges length-prefixed `postcard` frames over its stdin and stdout. The
   first event is `JobEvent::Hosted` (0008 §1.3, §2).
8. **Backend.** `run_job`, in `JobState::Planning`, opens the pinned
   `ArchiveBackend` into an `ArchiveSession`, verifies each `EntryRef`,
   probes the devices and emits `JobEvent::Planned` with the
   `BackendResolution` and the `JobExecutionPlan`. Workers read through
   `ArchiveIndexedReader`, write inside the staging directory, name files
   through `destination_name`, and run the `DestinationApplier`s
   (0007 D3–D6; 0008 §4).
9. **Progress.** Stages bump atomics through `JobStageContext`; the sampler
   emits `JobProgressSnapshot`s. The store's `JobObserver` forwards each to
   `StoreInbox::post_latest_progress`, which calls `UiThreadWaker::wake`
   (on KDE, `QCoreApplication::postEvent`). `StoreHandle::run_turn` drains
   the inbox through `update` and hands one `StoreTurn` to the `ChangeSink`,
   which updates the `KdeJobView` in KIO's tracker. A name conflict arrives
   as `JobEvent::PromptRaised`, becomes `PromptQuestion::Job`, is shown as
   the stock dialog the plan names, and is answered through
   `Effect::CommandJob` (0008 §3; 0003 D4; 0004 D5.3–D5.4; 0002 D7).
10. **Commit, and the UI.** Each file leaves staging by a no-replace rename
    according to the `JobCommitUnit`. `JobOutcome::Completed` reaches the
    store as `Message::JobEnded` (0008 §5; 0003 D3). After an operation that
    changes the archive, a `List` job's `JobEvent::Entries` batches go to a
    derivation worker, which returns `Message::SnapshotDerived`; the turn
    carries a `CollectionTransition`, and `KdeCollectionAdapter` replays it
    in `QAbstractItemModel`'s protocol (0003 D5, D7.4, D9).

A script calling the same verb over D-Bus enters at step 5 as
`Intent::OperationRequested` through `StoreInbox::request`; nothing is asked
and the job is `JobPromptRoute::Unattended` (0002 D7.5; 0003 D8.2).

## The life of a definition change

1. Edit the definition (`apps/archiver/definition`), a rule table
   (`crates/diogenes-idiom-<p>`) or an override (`apps/archiver/idiom`).
   Change a shared hint when every platform should move; write an override,
   naming the rule it supersedes and why, when one should (0001 D5).
2. If the edit is ill-formed, compilation fails in
   `const _: () = ARCHIVER.assert_well_formed();` (0001 D1.1); `xtask plan
   --check` prints the full diagnostic from `AppDefinition::problems()`
   (0002 D10.5). An operation added without a handler arm does not compile
   (0001 A4).
3. Otherwise the build fails in `archiver-plans`' build script, naming the
   stale plan and the command to run (0001 D3.5).
4. `cargo xtask plan --write` resolves all four platforms on this host, runs
   the conformance properties C1–C12 on each plan, and rewrites
   `plans/<platform>/plan.rs` and that platform's artifacts (0001 D3.3–D3.6;
   0002 D10.4). A failed property, an override that did not apply or changed
   nothing, or a purity violation fails here (0001 D5.2).
5. Read `git diff plans/`: it is the review of what the change does on each
   platform, including the two that cannot be run here. `cargo xtask plan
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
| GNOME | None ruled | — | See G1 |

No QML, `.ui`, `.kcfg`, nib or Objective-C exists anywhere (0004 D1.1, D2.2;
0006 D2, D6.1). No shell runs in the build path; `tools/headless-run` is
session plumbing (0009 D1.4). `cargo xtask check-platform-sources` holds the
allow-list of every non-Rust source file, each with its justification, and
fails on any other (0006 D6.1). Generated text artifacts are checked in under
`plans/<platform>/` (0001 D6).

## How things are verified

| Where | What | Source |
|---|---|---|
| Any host | `cargo test` over the default members: pure crates, engine, and the store's scripted 10⁶-entry scale test | 0009 D4.6; 0003 D2.5 |
| Any host | `cargo xtask check`: all four plans current and conformant; layout; build matrix; platform-source list; KDE vendor and binding checks | 0009 D8 |
| Any host | The engine without a UI: `diogenes-job --spec-json … --events json-lines`; both hosts against the same transcripts; the per-backend fixture corpus | 0008 §1.3, §2; 0007 D8 |
| Sandbox | GNOME and KDE: built in the Nix dev shell, staged, run under `tools/headless-run`: screenshot, AT-SPI dump, D-Bus dump. On KDE the gallery, and the exported action list compared with the plan | 0009 D1.4, D11.1; 0004 D7; `docs/research/linux-dev-environment.md` |
| Sandbox | Windows tier 1: cross-checked for `x86_64-pc-windows-gnullvm`; classic chrome under Wine. Evidence about our logic, never about Windows | 0005 D10 |
| Hosted runner | Windows tier 2 on `windows-2025-vs2026`: the UI Automation tree against `WINDOWS_PLAN`, screenshots, the scale test. macOS spikes S1–S3 on `macos-latest` | 0005 D10; 0006 D7; `docs/research/hosted-runners.md` |
| The owner's machines | Windows tier 3; a real Mac; a real Plasma session | 0005 D10; 0006 Deferred 2–4; 0004 Deferred 8 |

A build-matrix cell is "promised" only when `targets/evidence.toml` records
that someone ran it; until then it is "expected" (0009 D10). A commit says
which tiers ran (0005 D10).

## Glossary

Terms the sections above already define (definition, resolver, plan, realiser,
store, job) are not repeated.

- **Wire id.** A stable kebab-case string id (`ActionId("extract")`) that
  ends up in files users keep; written out, never derived (0001 D2).
- **Operation / action.** What can be done, with typed parameters and a
  consequence: the automation verb. One way of offering something to a
  person; several actions may perform one operation (0002 D2–D3).
- **Relevance, prominence.** "In this context, this action matters this
  much"; the context is a position in the definition (0002 D4).
- **Hint.** A value rules read and a realiser cannot name (0002 D9).
- **Scene shape.** A closed, typed kind of window: `Browser`, `FactSheet`
  (0002 D5).
- **Part.** A role-typed slot shared between shapes: collection, location,
  filter, detail, placeholder, notice. A **hand-written part** is a declared
  slot whose toolkit code lives in the binary crate (0002 D5; 0001 D5).
- **Question, prompt.** A prompt is store state; its question is gathered
  parameters, a consequence, a job's question, or a declared one (0002 D7).
- **Phrase.** A text in both casings, with no ellipsis or mnemonic (0002 D8).
- **Idiom rule.** A row of a platform's rule table, with an `IdiomRuleId`
  and a citation. **`Because`** is the reason on a plan node (0001 D3).
- **Override.** An app-owned, typed, per-platform change to what a rule
  produced, naming the rule it supersedes (0001 D5.2; 0001 A9).
- **Catalog node.** A plan item the platform supplies, with no central
  action behind it (0001 D4.6; 0002 D3.4).
- **Condition.** A closed per-platform enum for what varies at run time
  (0001 D4.2).
- **Composition root.** The per-platform binary crate (0001 D7).
- **Intent, message, effect.** What a user did; what a worker reports; what
  `update` asks to be done elsewhere. All data (0003 D1, D3).
- **Turn.** One drain of the inbox, ending in one `StoreTurn` applied by the
  realiser's `ChangeSink` (0003 D4).
- **Observable.** A declared key for a piece of small state (0003 D7.1).
- **Snapshot, transition.** An immutable, versioned presentation of a
  collection with no O(n) method; how the one being shown relates to the
  next (`CellsChanged`, `Spliced`, `Permuted`, `Rebuilt`) (0003 D5).
- **`EntryId`, `SnapshotRow`, `EntryRef`.** Who an entry is for the life of
  a document; where it sits in one snapshot; how the listing backend
  addresses it (0003 D5; 0007 D5).
- **Publication.** What other threads read without reaching the UI thread
  (0003 D8).
- **Job host.** What starts and supervises a job, in a worker process or
  in-process (0008 §1.3, §3).
- **Staging, commit unit.** Partial output lives in one staging directory;
  the commit unit says how it leaves (0008 §5).
- **Backend roles.** An entry-level *backend*, a whole-verb *delegate*, a
  *destination applier*. The **floor** is the pure-Rust backends compiled in
  everywhere (0007 D1).
- **Offer, facts.** What a backend declares it may do, an upper bound; what
  one opened archive is observed to be (0007 D2).
- **Chain, pin, seal, hand-off.** Candidates tried in order by opening; a
  listing's backend pinned to later jobs by its seal; the one verified mix
  (0007 D4–D5).
- **Target.** A checked-in description of platform, architecture and what a
  build is compiled against (0009 D5).
- **Capability, hole.** What a host can produce for a target; what it
  cannot, said loudly and compiled in (0009 D6).

## Unresolved conflicts

Nothing below is a ruling. Each entry gives the passages, the provisional
resolution in use, and why. Each needs a short ruling; until then the affected
types are marked provisional in code.

**C1. `diogenes-archive-model` and `diogenes-job-proto` depend on each
other.** 0007 D2 and D5 put `JobWirePath` and `JobArchiveFingerprint` inside
data-crate types; 0008 §3 declares both in proto; 0009 has proto depend on
the data crate. *Provisional:* those types, with `JobWireOsString`,
`JobAccessGrant` and `EntryIndependence`, are declared in the data crate
under their ruled names and re-exported by proto. *Why:* they are plain data;
merging the crates would undo 0009's choice.

**C2. `diogenes-archive` and `diogenes-job-engine` depend on each other.**
0007 D3's traits take `&JobStageContext`; 0008 §3 lists that type under the
engine, which depends on the trait crate (0008 §2). *Provisional:*
`JobStageContext` is declared in `diogenes-archive` and constructed by the
engine. *Why:* a backend must name it without linking the engine.

**C3. Nothing says who links the backends or how `run_job` receives them.**
0008 §2 has the engine depend on "archive backends" and fixes `run_job(spec,
link)`; 0009 D4.3 has `diogenes-job` take the backend crates; 0007 D4.7
speaks of "every registered candidate". *Provisional:* `run_job` takes a
third argument, a registry of candidates (`ArchiveCandidateRegistry`, a
provisional name, in `diogenes-archive`) built by whoever hosts it. *Why:*
the engine stays free of platform libraries and the in-process host can
carry the floor. Which crate builds each platform's registry is open.

**C4. The store must implement a trait from a crate it may not depend on.**
0003 D4.5: the store crate provides the one `JobObserver`. 0008 §3 declares
`JobObserver` in `diogenes-job-host`. 0009 D4.4 allows the store only
`diogenes-job-proto`. *Provisional:* the trait is declared in proto and
re-exported by the host crate. *Why:* it names only proto data; the
alternative puts the engine in every realiser's closure.

**C5. The UI library depends on archive vocabulary.** 0009 "Consequences",
0003, surfaces and leaves this: store → job-proto → archive-model.
*Provisional:* keep the edge on the allow-list; 0008's job kinds are archive
verbs, so no split is known to be right. *Settled by:* the KDE gallery's job
view (0004 D7): if it must fabricate archive values, split proto.

**C6. No signature joins the store library to the app's `update`.** 0003
D1.2 gives `update` over `AppState`; 0001 D2.2 forbids library code generic
over the app's enums; 0002 D7.2 has store library code "call the app's
operation handler"; 0009 D4 puts `update` in `archiver-core`. *Provisional:*
the store holds one app-supplied trait object (`StoreApplication`, a
provisional name), called only inside the library's `update`, under the same
budgets, returning effects. It is the least that satisfies all four, has
lasting shape, and should be litigated.

**C7. Two intents can carry "open".** 0006 D1.3 has
`Intent::OpenRequested { origin }` with `OpenOrigin::Automation`; 0002 D7.5
has `Intent::OperationRequested` for automation. *Provisional:* both stay.
`OpenRequested` is for a location the platform hands over outside our verbs
(file manager, recents, restoration, a drop, activation, AppleScript's
standard `open`); a designed verb is `OperationRequested`. Both reach one app
function, and the store chooses the `OpenDisposition` in both.

**C8. Realisers are told to hold a `JobHandle` they cannot reach.** 0008 §6
attaches platform job facilities "to a `JobHandle`"; 0003 D1.3 routes
commands through `Effect::CommandJob`; 0009 D4.4 keeps realisers off
`diogenes-job-host`. *Provisional:* a job facility is a view of job state in
the store, and its cancel or pause dispatches a new intent
(`Intent::JobCommandRequested { job, command }`, a provisional name).

Gaps, with the provisional choice:

- **G1. There is no GNOME frontend ruling** and no motion for one (0009
  "Consequences"). What binds GNOME is scattered: 0001 D4.1, D6.1; 0002
  "Consequences"; 0003 D6.2, D9; 0008 §6; 0009 D9. *Provisional, first
  milestone only:* the `gtk4` and `libadwaita` crates, widgets built in Rust
  from `GnomePlan`. Automation, minimum versions and sandbox posture wait
  for a motion.
- **G2.** `SettingId` and `ObservableId` are used by 0002 but missing from
  its list of id families; both are added.
- **G3.** Types named without a shape (`ActionContext`, `DocumentId`,
  `PromptId`, `JobRequest`, `ParamValue`, and those listed in 0002's
  amendments) get minimal shapes in the roadmap's M0, each marked.
- **G4.** 0006 D1.2's "abstraction crate" is two crates:
  `DocumentCommitPolicy` in ui-model; `DocumentLocation`, `OpenDisposition`,
  `OpenOrigin`, `DocumentFileEvent` in the store.
- **G5.** `DeclaredRef` goes in ui-model, `render_label` in plan;
  conformance checks live in each idiom crate.
- **G6.** No crate is the command-line interface 0002 D2 and 0005 D8.2
  assume; until ruled, the product binary parses its own arguments.
- **G7.** Who resolves the gallery's `KdePlan` is unstated (0004 D7).
- **G8.** The layer metadata marked † above.
- **G9.** The roadmap's M1 lists through `InProcessJobHost` alone; 0008 §1.3
  ("both hosts … in the first milestone") is read as the job engine's first.

## Known unknowns

The deferred items that most threaten the design, with what settles each.

1. **Islands from a Rust Win32 host** (0005 D11, W0–W5). If W0, W1 or W4
   fails, fallback F1 replaces the frame and the list. Settled by the spikes
   now running.
2. **The `NSDocument` shell, Cocoa Scripting from Rust, Shortcuts** (0006
   Deferred 2–4). Each has a named retreat. Settled by S1–S3.
3. **Can a plan be compared with an accessibility dump mechanically?** (0001
   Deferred 1). The case for ahead-of-time plans leans on it. Settled by
   `xtask verify gnome`, then KDE.
4. **`databake` over the real plan vocabulary** (0001 Deferred 4). Settled by
   the first `xtask plan --write`; the retreat is a hand-written trait.
5. **Are parts the unit of reuse, and are three prominence levels enough?**
   (0002 Deferred 1–2). Settled by building `FactSheet` after `Browser` on
   GNOME and KDE, and by counting overrides.
6. **Collections at 10⁶ in real toolkits**: GNOME `Permuted` (0003 Deferred
   3); KDE sort under a fragmented selection (0003 A12); Windows re-applying
   ranges (0005 W2); and the prefix search, which 0003 D2.3 requires not to
   be O(n) and nobody has designed (0003 A5). Settled by measurement in the
   sandbox and on tier 2.
7. **Soundness of the generated Qt ABI** (0004 Deferred 1, 3, 4): callback
   signatures, D-Bus marshalling, teardown. Settled by gallery tests under
   AddressSanitizer.
8. **The Linux floor, and what a Flatpak user gets.** The KDE floor (0004 A5;
   0009 Deferred 2), a Flatpak built at all (0009 Deferred 1), and
   `gnome-autoar` missing from the GNOME runtime (0007 A4). Settled by those
   experiments.
9. **The worker on real packaging**: the macOS sandbox hand-off (0008
   Deferred 1) and per-job spawn cost (0008 Deferred 3). Settled on a Mac and
   by the 500 000-entry fixture.
10. **No design exists** for translation (0002 Deferred 3), for the backends
    page (0002 Deferred 8), or for how a per-platform presentation choice
    such as hiding `__MACOSX/` (0007 D6) enters the store when a realiser may
    not decide it (0001 D4.4). Until ruled: English, no page, nothing hidden.
