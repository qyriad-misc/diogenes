# Roadmap

As of 2026-12-26: M0, M1 and M2 are done, and M3 is next. Read `VISION.md`, `CLAUDE.md` and `ARCHITECTURE.md` first.
This file orders the building of what decisions 0001–0041
decided, for many agents working at once. It is a plan, not a ruling: where it had to choose
something the rulings do not settle, that is listed in
[Provisional choices](#provisional-choices-this-plan-makes) and nowhere hidden.
Citations are as in `ARCHITECTURE.md`: "(0003 D6.2)" is a ruling and section,
"(0001 A9)" an item of a record's appended "Amendments", "C9" and "G1" the
conflicts and gaps listed there; "(0012 C3)" is a section of a
ruling, and "0002 D10.4 (C7)" a conformance property.

## How to use this file

- A **milestone** is defined by something that can be run and looked at. It
  is done when someone has run it and said, in the commit, exactly what they
  ran and saw (CLAUDE.md, "Verify by running").
- A **work package** is the unit handed to one agent (who delegates within
  it). Each has: what it **owns** (the only paths it writes), what it
  **implements** (the sections its agent is given), what it **needs**, when
  it is **done** (tests that pass *and* what was run and looked at), and a
  **size**: S (hours), M (a day), L (several days; delegate inside it).
- **Packages listed as concurrent own disjoint paths.** Five places are
  shared by construction, and have a rule each:
  - `Cargo.lock`: on conflict, take either side and run `cargo check`; never
    hand-merge.
  - `plans/`: regenerate with `cargo xtask plan --write`; never edit, never
    hand-merge (0001 "Consequences", Motion 09).
  - `xtask/`: one module per subcommand (`xtask/src/<command>/`), laid out by
    M0.1 with every ruled subcommand already dispatched to a stub. A package
    owns its module only.
  - `crates/diogenes-archive-candidates`: one row per candidate (0012 C3). A
    backend's package edits its own row and dependency line, nothing else.
  - A **seam type** (below) changes only in a commit that touches nothing but
    the seam crate and its callers' call sites, whose message starts
    "Seam change:" and says who is affected.
- Where two concurrent packages own parts of one crate, the first listed
  owns its `Cargo.toml`; the other adds a dependency in a commit of its own
  that touches nothing else.
- A package that finds a ruling wrong says so and stops at that point
  (CLAUDE.md); it does not route around it.
- **A letter is given once.** A decision that needs a package describes it, and this file names it: on one day two decisions
  both named theirs M3.L. What each is called is in that decision's amendments. P and Q are left free in a milestone, for the verifying and the closing that come back
  at the end of each (M1.P, M1.Q). In M2 the letter Q went to a package, so its closing is M2.W. After Z comes AA (M3).
- **`M8.Both-`** are packages of M8 that both platforms need. All but the comparison of names (Both-d) can be done without either system.

## Seams first

Parallel work meets at a small set of shared types. If they exist as real
signatures before anything else, a realiser can be written against a store
that does not yet derive, an idiom crate against plan types nobody yet
realises, a backend against an engine that does not yet run. So the first
step, **M0, is serial and lands the workspace and the seams exactly as the
rulings write them**; everything after proceeds against them.

### M0. Skeleton and seams

**Run and look at:** on a bare host with only rustup, `cargo test` passes;
`cargo xtask layout --check` passes, and fails with a message naming the edge
when a test adds a forbidden one; `cargo xtask layout --report` prints lines
per layer and platform; `cargo run -p archiver-macos` on Linux prints which
platform it is for and the `cargo xtask build` command to use, and exits 2.
CI shows all of it on a hosted Linux runner.

Three steps, in order. Within a step the packages are concurrent.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M0.1 Workspace** | root `Cargo.toml`, `.cargo/config.toml`, every crate's `Cargo.toml` and empty `lib.rs`/`main.rs`, `clippy.toml`, `xtask/` (dispatch, stubs, `layout`), `.github/workflows/ci.yml` | 0009 D4 (layout, metadata, wrong-OS behaviour, default-members), D8 (command names); 0001 D7; 0003 D2.6 and 0001 D1.4 (deny-lists); 0012 "The crates" (edges, E1–E5); 0011 D8.5 | nothing | every crate of `ARCHITECTURE.md`'s table exists with `layer` and `platform` metadata; the run-and-look above; `layout --check` has a test per rule it enforces. The skeleton landed before 0012; what 0011 and 0012 add to it: `diogenes-job-model` and `diogenes-archive-candidates`; 0012's edges (the backends move from `diogenes-job` to the candidates crate); E1–E5 with a test each; `apps/archiver/core/clippy.toml`, compared with the store's. What 0013 adds: `archiver-core` in `default-members`, and in the check's rule for them; the check's rows for engine crates admit the data crates they name | M |
| **M0.2a Vocabulary** | `crates/diogenes-ui-hints`, `crates/diogenes-ui-model` | 0002 D1–D9, D10.5; 0001 D1–D2 as amended (0001 A1–A4, A9); 0015 | M0.1 | a toy definition (not the archiver) is a `static` under test; a duplicate id fails const evaluation and a missing `declaration()` arm fails with E0004, both as compile-fail tests; `problems()` reports each well-formedness rule | L |
| **M0.2b Archive and job data** | `crates/diogenes-job-model`, `crates/diogenes-archive-model`, `crates/diogenes-job-proto` | 0012 "The crates", C1, C4, C5.2, C8 (`JobControl`); 0007 D2, D4, D5, D6 (types and function signatures); 0008 §3 as amended (0008 A2, A4, A7); 0014 | M0.1 | every type round-trips through `postcard` and JSON in a test; no `Instant`, closure or `Arc` in any of the three crates; job-model has no workspace dependency; nothing is re-exported; `JobEnd::failure` has a test per kind of end; `JobEnd` is `PartialEq` and `JobCommitReport` answers `entries_left_out` (0013 C11) | L |
| **M0.3a Plan and idiom seams** | `crates/diogenes-plan`, the public signatures of `crates/diogenes-idiom-*` | 0001 D3.1–D3.2, D4.2, D5.2 as amended; 0005 D5; 0004 "Consequences", 0001; 0002 D8.2; 0015 D2, D5; 0010 D1.3, D2.1, D5 (`GnomeEntryTransferPlan`), D8 | M0.2a | a hand-written `static GNOME_PLAN` and `static KDE_PLAN` for the toy definition compile; the same values built `Owned`, written by `databake` + `prettyplease` and included back, compare equal (0001 Deferred 4, settled or reported here); a note in `docs/research/` records the plan nouns chosen for M1 and why | L |
| **M0.3b Store contract** | `crates/diogenes-store` | 0011 D1–D6, D7.1–D7.3, D8.2, D9; 0012 C7, C8, E4, E5; 0003 D1–D8 as amended; 0002 D7; 0006 D1.2–D1.3; 0013; 0014 items 5–6 (the seal; `backend_rule_platform`, in a module `backend`); 0017; 0015 D4 (`CellValue`); 0010 "Consequences" (0003; 0012 C7, 0013), D7.3; G3, G4 | M0.2a, M0.2b | the loop of 0003 D4 works: a test with a fake waker, a recording executor and `RecordingApplication` drives `dispatch` and `run_turn`, including wake coalescing and a re-entrant `dispatch`; `update` accepts `&mut AppState<RecordingApplication>`; the three control rules of 0012 C8, 0013's disposition table (`Clipboard` included) and its cap on prompt routes each have a test; a compile-time assertion that `PendingOutcome` is `Send`, and a test that it reveals the `JobId` once a job has started and before it ends; a `testing` module builds synthetic snapshots and transitions of any size for realiser packages | L |
| **M0.3c Archive traits and job signatures** | `crates/diogenes-archive`, `crates/diogenes-archive-candidates`, the public signatures of `crates/diogenes-job-engine` and `crates/diogenes-job-host` | 0007 D3; 0008 §3 (engine and host listings), §4 (`JobExecutionPlan`); 0012 C2, C3; 0014 item 1 (what `presence` and `self_test` return); 0016 | M0.2b | a fake backend in tests implements every trait (they are object-safe and `Send` as written), and `run_job_among` accepts a set of fakes (that a job runs on one is M1.I's to show: 0016 item 8); `run_job(spec, link)` and `JobHost::start` exist with their ruled signatures; `ArchiveCandidateSet::new` refuses duplicates and mismatched ids; `linked_archive_candidates()` has a row for every candidate 0007 D1 names for the platform, each `NotInThisBuild` until its backend lands | M |

**The seam types, by crate.** "As written" means the ruling's listing is
copied, names and all; a type the ruling names without a shape (G3) gets the
smallest shape its description allows and a comment saying no ruling fixes it.

| Crate | Types landed in M0 | From |
|---|---|---|
| `diogenes-ui-hints` | `StandardActionRole`, `ActionGroupAbout`, `ActionProminence`, `OperationConsequence`, `OperationReversal`, `QuestionChoiceRole`, `DetailSubject`, `CollectionShape`, `ColumnStanding`, `SemanticIcon`, `ShortcutIntent` | 0002 D9 |
| `diogenes-ui-model` | `Platform`, `PlatformSet` | 0001 D1.3 |
| | the wire-id newtypes (`ActionId` … `PhraseKey`, plus `SettingId`, `ObservableId`, `MessageKey`); `closed_keys!`; `Observable<T>`, `Setting<T>` | 0001 D2; 0002 D1; G2; 0015 D2 |
| | `AppDefinition` and every `…Declaration`; `ActionNaming`, `ActionEffect`, `ParamBinding`, `ActionRelevance`; `SceneDeclaration` and the six part types plus `HandWrittenPart`; `QuestionDeclaration`; `SettingsDeclaration`; `PhraseDeclaration`, `MessageDeclaration` | 0002 D1–D8; 0015 D2–D3 |
| | `assert_well_formed`, `problems()`, `DefinitionProblem` | 0001 D1.1; 0002 D10.5; 0015 D5 |
| | `DeclaredRef`; `DocumentCommitPolicy`; `CellValueType` | 0001 A9 (G5); 0006 D1.2 (G4); 0002 D1; 0015 D4 |
| `diogenes-plan` | `IdiomRuleId`, `Because`, `IdiomDiagnostic`, `IdiomResolution`; `PlanDigest`, `PlanSealedArtifact` | 0001 D3.1–D3.3, D5.2; 0018 item 5 |
| | `GnomePlan`, `KdePlan` with the nouns M1 needs; `MacosPlan`, `WindowsPlan` with a complete menu bar and 0005 D5's `WindowsPlacement`, `WindowsPlacedAction`, `WindowsAccelerator`, `WindowsFramePlan`; a `<P>PlanCondition` each | 0001 D3.2, D4.2; 0005 D5; 0004 "Consequences" |
| | `GnomeActionName`, `GnomeActionGroup`; `GnomeDragOutPolicy`, `GnomeCopyOutPolicy`, `GnomeEntryTransferPlan`; `GnomePlanCondition` has `WindowNarrowerThan` | 0010 D1.3, D2.1, D5 |
| | the plan label type and `render_label`; its counterpart for messages, which says whether the final full stop is shown | 0002 D8.2 (G5); 0015 D2 |
| `diogenes-idiom-<p>` | `resolve_<p>`, `<P>IdiomRules` with `STANDARD`, `<P>Override`, `<P>OverrideChange`, emitter signatures | 0001 D3.1, D5.2, D6.1 |
| `diogenes-store` | `StoreInput`, `Intent` (fourteen variants: 0003's six, 0002's two, 0006's three, `JobControlRequested`, and 0028's two for a job's question that is left), `Message` (with `DocumentFile` and `DocumentReach`), `Effect`, `EffectExecutor`, `StoreTuning` | 0003 D1, D3; 0003 A1–A2; 0012 C7, C8; 0010 "Consequences" (0003) |
| | `UiThreadWaker`, `StoreInbox`, `StoreHandle`, `ChangeSink`, `StoreTurn`, `ChangeSet`; `StorePlatformRequest` | 0003 D4; 0017 item 4 |
| | `DerivationRequest`, `DerivationBasis`, `DerivationEpoch` | 0003 D7; 0017 item 6 |
| | `EntryId`, `SnapshotRow`, `SnapshotGeneration`, `CollectionSnapshot` (its methods, with the prefix search), `CellValue`, `CollectionChange`, `Splice`, `CollectionTransition` | 0003 D5; 0003 A5–A6 |
| | `RowRanges`, `CollectionSelection`, `SelectionEdit`, `SelectionRef`, `SelectionSummary` | 0003 D2.4, D6 |
| | `DocumentPublication`, `PendingOutcome` (`Send`; reveals the `JobId` once a job has started), `TextCollation` | 0003 D8, Deferred 1; 0010 "Consequences" (0003) |
| | `PromptQuestion`, `PromptAnswer`, `ParamValue` | 0002 D7 |
| | `DocumentLocation`, `OpenDisposition`, `DocumentFileEvent` | 0006 D1.2–D1.3 (G4) |
| | the type `DocumentReach` (`FolderReachable`, `SingleFileGrant`), which `Message::DocumentReach` carries | 0010 D7.3 |
| | in `src/open.rs`, with the first two above and the two below: `OpenDispositionPolicy`, `OpenDispositionCase`, `OpenDispositionChoice`, `OpenDispositionBecause`, `OpenedDocument`, `OpenResolution` | 0013 |
| | `RequestOrigin` (0006's `OpenOrigin`, renamed; with `Clipboard`, `Attended`), `RequestAttendance` | 0012 C7; 0010 D5.4 |
| | `StoreState`, `StoreInstanceNonce`, `AppState<A>`, `update`; `Store`, with `Store::new<A>` and `Store::application<T>` | 0011 D1, D6 |
| | `StoreApplication` and its four methods | 0011 D2 |
| | `OperationCall`, `OperationOrigin`, `OperationArguments`, `OperationOutcome`, `OperationRefusal`, `OperationRefusalReason`, `ComputedParamRequest`, `StoreNotice` | 0011 D3; 0013 C9, C10 |
| | `StoreView`, `StoreUpdateScope`, `ObservableWriter`, `JobWork`, `JobWorkKind`, `JobWorkEntries`, `JobRequest`; `ObservableValue` | 0011 D5; 0013 C9, C10, C12 |
| | `StoreJobState` (0011's `JobSummary`), `StoreJobEnding`, `OperationCompletion`, in `src/job_view.rs` | 0012 C8, E5; 0013 C11, C12 |
| | the module `store::job`, in `src/job.rs`: re-exports of `diogenes-job-model` and nothing else | 0012 E4 |
| | in `testing`: `RecordingApplication`, `RecordedApplicationCall`, `run_scale_session` (signature; M1.G fills it) | 0011 D7–D9 |
| `diogenes-job-model` | `JobId`, `JobPromptId`; `JobWirePath`, `JobWireOsString`, `JobAccessGrant` | 0008 §3, placed by 0012 C1 |
| | `JobCommand`, `JobControl`; `JobState`, `JobQueueReason`, `JobPauseOrigin`, `JobSyscallSite`; `JobProgressSnapshot`, `JobAmount`, `JobTotal`, `JobItemLabel`; `JobIsolation`, `JobIsolationReason`, `JobStartError` | 0008 §1.5, §3; 0012 "The crates", C5.2, C8 |
| | `JobPrompt`, `JobPromptQuestion`, `JobPromptAnswer` and its scope type, `JobFileFacts`, `JobTimestamp`, `JobFailure`; `JobConflictPolicy`, `JobPromptRoute` | 0008 §3; 0012 "The crates", C5.2 |
| `diogenes-archive-model` | `BackendId`, `ArchiveDelegateId`, `BackendCandidate`, `BackendBuildIdentity`, `ArchiveFormat`, `BackendFormatOffer`, `ArchiveSessionFacts` | 0007 D2 |
| | `BackendRule`, `BackendExclusion`, `BackendChoice`, `BackendResolution`, `BackendRefusal` (with `NotInThisBuild` and `Failed`), `choose_backend`, `governing_rule` | 0007 D4; 0012 C3; 0014 item 4 |
| | `BackendProbe`, `BackendProbeFindings`, `BackendPresence`, `ArchiveDelegatePresence`, `BackendCodeKind`, `BackendSelfTestReport`, `BackendFormatSelfTest` | 0007 D3, D4.7; 0014 item 1 |
| | `ArchiveListingSeal`, `EntryRecord`, `EntryRef`, `EntryCheck`, `EntrySelection`; `stored_name_hash` | 0007 D5; 0016 item 7 |
| | `ArchiveReported`, `EntryPath`, `EntryMetadata`, `EntryTimestamp`, `EntryNameUnits`, `EntryNameDeclaration`, `decode_entry_name`, `entry_path_hazards`, `classify_entry_companion` | 0007 D6; 0014 item 3; 0016 item 7 |
| | `JobArchiveFingerprint`, `EntryIndependence` | 0008 §3–§4, placed by 0012 C1 |
| `diogenes-job-proto` | `JobSpec`, `JobKind`, `JobPlanOverrides`, `JobStagingPlan`, `JobOnSupervisorLoss`, `JobTuning`; `JobEvent`, `JobEntryBatch`, `JobDiagnostic`; `JobExecutionPlan` and its parts; `JobHello` | 0008 §2–§4; 0008 A2; 0012 "The crates" |
| | `JobOutcome`, `JobEnd` (with `failure()`), `JobError`, `JobCommitReport`, `JobAbandonedWorker`, `JobWorkerExit`, `JobKillReason`, `JobStagingDebt` | 0008 §3; 0012 "The crates", C5.2 |
| | `JobObserver` | 0008 §3, placed by 0012 C4 |
| | `DestinationNameChange`, `DestinationApplied`, `DestinationApplierId`: diagnostics carry them | 0007 D3, D6 |
| `diogenes-archive` | `ArchiveBackend`, `ArchiveSession`, `ArchiveIndexedReader`, `ArchiveSequentialReader`, `ArchiveWriter`, `ArchiveRewriter`, `ArchiveOperationDelegate`, `DestinationApplier`, `ArchiveSource`, `ArchiveSecrets`, `BackendAttemptError` | 0007 D3; 0016 item 1 |
| | `JobStageContext`, `JobStageControl`, `JobStageCounters`, `JobCancelled`, `JobSyscallGuard`, `JobSyscallToken`, `JobChildGuard`, `JobChildToken` | 0008 §3; 0008 A3; 0012 C2 |
| | `ArchiveCandidateSet`, `ArchiveCandidateRow`, `ArchiveCandidateLinkage`, `ArchiveCandidateSetProblem` | 0012 C3 |
| `diogenes-archive-candidates` | `linked_archive_candidates` | 0012 C3 |
| `diogenes-job-engine` | `JobLink`, `run_job`, `run_job_among`, `JobExecutionPlanner`, `JobPlanFacts` and its parts; `destination_name` and its types (but `DestinationNameChange` is in proto), `destination_link_target`, `DestinationNameClaims`; `DestinationRoot`, `DestinationSlot`, `DestinationError` | 0008 §3–§5; 0007 D6; 0012 C3; 0016 items 3–4 |
| `diogenes-job-host` | `JobHost`, `JobHandle`, `InProcessJobHost`, `WorkerProcessJobHost` | 0008 §2–§3; 0012 "The crates" |

Four things in this table are easy to get wrong:

- **A crate that names a type declares the edge to the crate that declares
  it** (0012 E1). `diogenes-archive-candidates` names `BackendCandidate`, so
  it depends on archive-model although 0012's list of edges omits it (0013).
  `layout --check` copies that list, so widen its row with the manifest;
  `archiver-core` depends on the data crates whose types it names.
- **`src/job.rs` of the store may contain only `pub use
  diogenes_job_model::…;` lines** (0012 E4), so it cannot declare submodules:
  the store's job logic lives in another module.
- **0011's listings are superseded in places.** `OpenOrigin` is `RequestOrigin`
  (0012 C7); `OperationOrigin`, `OpenResolution`, `open_document`, `JobWork` and
  `OperationCompletion` are as 0013 writes them.
- **0010 came after the listings it changes.** Those in 0003, 0012 and 0013 lack
  `Message::DocumentReach`, `RequestOrigin::Clipboard` and what `PendingOutcome`
  must do. Their "Amendments" have them.

Not in M0: the build model's types (0009 D5–D7). Nothing meets at them until
staging; M1.P lands the part it needs.

**Alongside M0, not code:**

- **Rulings.** Those later milestones need are under
  [Provisional choices](#provisional-choices-this-plan-makes).
- **Research owed.** Each record's "Owed to research" list (see its
  appended section) is one docs-only package: it owns `docs/research/` and
  nothing else, and can run at any time.
- **Spikes.** W0–W5 and S1–S3 have reported (`docs/research/{windows,macos}-spikes.md`); no fallback that changes a plan was needed. Their code is in
  `spikes/` (0005 D11; 0006 D7).

## M1. A walking skeleton on GNOME and KDE

**Done on 2026-12-26**: `docs/milestones/m1/README.md` has what was run and seen, clause by clause.

**Run and look at:** `cargo xtask verify gnome` and `cargo xtask verify kde`.
Each stages the app, starts it under `tools/headless-run` with a fixture zip
as its argument, and leaves a screenshot, an AT-SPI dump and a D-Bus dump.
In the GNOME screenshot: a libadwaita window whose header bar and primary menu
hold Open and About where that platform's rules put them, and the zip's
entries in a column view. In the KDE screenshot: a `KXmlGuiWindow` under a
Breeze title bar, a menu bar and toolbar merged from `ui_standards.rc` and
the generated `.rc` (expected: Open, Close and Quit under File, About under Help; the menu bar is hidden
until a user shows it, as in Dolphin),
and the same entries in a tree view. Both windows are realised from
`plans/gnome/plan.rs` and `plans/kde/plan.rs` (and `plans/kde/diogenesui.rc`),
which `cargo xtask plan --check` shows to be what the one definition resolves
to, for all four platforms. Started without an argument, each shows the placeholder with its
way out; activating Open over the free D-Bus action surface shows the
platform's file dialog. `cargo xtask plan --explain kde open` prints why Open
is where it is.

The definition as M1 leaves it: one document kind, whose documents may share a window; one flat collection with three columns; the
operations `open` (of several files), `open-anyway` and `open-entry`; the actions Open (asks for files), Open Anyway, About and Quit, and
`open-entry`, the collection's activation, disabled until M5; two observables of a document,
`ARCHIVE_CAN_BE_OPENED_ANYWAY` and `ENTRY_CAN_BE_OPENED`; and one `Browser` scene with its collection, one placeholder, and the parts
`unreadable` and `in_doubt`. Close is a platform's own and in no definition (0019 D2).

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M1.A Definition** | `apps/archiver/definition`, `apps/archiver/idiom` | 0002 D1–D5, D8; 0001 D1–D2, D5.2 | M0 | `ARCHIVER` is well-formed; the four override files exist and are empty | S |
| **M1.B GNOME idiom** | `crates/diogenes-idiom-gnome`, `crates/diogenes-plan/src/gnome.rs` | 0001 D3, D4.6; 0002 D3.5, D4, D5.4, D8.2, D10.4; 0002 "Consequences" (GNOME realiser); 0010 D1.2–D1.3, D2.1–D2.2, D8; 0018 item 6; `docs/research/gnome.md` §1 | M0 | every rule row carries a citation; a snapshot test pins the plan for M1.A's definition; C1–C12 hold or are vacuous; the plan names each action's group, `app.` or `win.`; nothing is emitted that 0010 D8 does not list | M |
| **M1.C KDE idiom** | `crates/diogenes-idiom-kde`, `crates/diogenes-plan/src/kde.rs` | M1.B's 0001 and 0002 sections; 0001 D6.4; 0004 D1.2–D1.3, "Consequences" (0001); 0018 items 2, 3, 5; `docs/research/kde.md` §1 | M0 | every rule row carries a citation; a snapshot test pins the plan for M1.A's definition; C1–C12 hold or are vacuous; the emitted `.rc` does not place what `ui_standards.rc` places; the version rule of 0001 D6.4 has a test | M |
| **M1.D macOS and Windows idiom, minimal** | `crates/diogenes-idiom-macos`, `crates/diogenes-idiom-windows`, `crates/diogenes-plan/src/{macos,windows}.rs` | 0001 D3, D4.6; 0005 D5; 0006 D2.3, D4; 0018 Deferred 1 (what an empty start shows on macOS) | M0 | both plans are conformant for M1.A's definition: a complete menu bar on macOS, `classic_menu_bar` and island placements on Windows, a node for every part; reviewed as a diff only | M |
| **M1.E Plan tool** | `xtask/src/plan/`, `plans/` | 0001 D3.3–D3.5, D7; 0002 D10.1, D10.3; 0018 items 3, 5 | M0 | `--write`, `--check`, `--explain`, `--report` work for four platforms; editing a rule without regenerating fails the build of `archiver-plans` with the ruled message; `DIOGENES_STALE_PLANS=warn` downgrades it | M |
| **M1.F Store core** | `crates/diogenes-store/src/` except `collection/` | 0011 D4, D7.2, D8.1–D8.2; 0003 D1–D4, D7.1, D7.5; 0002 D7.2–D7.3; 0006 D1.3; 0012 C7.3–C7.5; 0017 items 2–5, 7; 0026 items 1, 2, 4 | M0 | through `update` over `AppState<RecordingApplication>`, asserted with `assert_eq!` on its `calls`: `ActionInvoked` → `Gather` → answered → `perform`; dismissed → no call; a script's missing `Required` parameter is a refusal without a call; `derive_observables` runs once per input; every `update` in a `Store` is timed, and an over-budget one writes the ruled diagnostic with the application's share; what comes late for a document that closed, was given up or is read again reaches no other (`tests/several_documents.rs`); a file costs the same however many one gesture opens | L |
| **M1.G Store collections** | `crates/diogenes-store/src/collection/` | 0003 D2, D5, D6.1–D6.5, D7.3–D7.4; 0007 D5 (`EntryId → EntryRef`); 0017 item 6; 0026 items 2.2, 5 | M0 | batches of `EntryRecord` become snapshots and `Spliced` transitions at the listing cadence; selection is ranges; the first form of the scale test (list, select all, summarise at 10⁶) is `testing::run_scale_session`, takes the application as a parameter (0011 D8.4), and runs in `cargo test` with `RecordingApplication` within budget | L |
| **M1.H Zip listing and the corpus** | `crates/diogenes-backend-rust-zip`, `crates/diogenes-archive-model/src/` (function bodies), `tests/corpus/` | 0007 D3 (`rust-zip` acceptance), D4 (`choose_backend`, D4.1–D4.5), D5, D6 (name decoding, companions), D8 (corpus rule); 0012 C3 (its row in the candidate set); 0014 items 3–4; 0016 items 1, 7, 9, "Consequences"; 0022 items 1, 2; 0024 items 1, 2 | M0 | `choose_backend`, `decode_entry_name` and `classify_entry_companion` no longer panic and each has table tests (for the first: origin, specificity and file order; an unknown format; a known document; exclusions); `linked_archive_candidates()` carries `rust-zip`; `dup.zip` lists two entries with `DuplicateNames`; `cdlh.zip` reports `OwnHeadersDisagree`; the table of 0024 item 1 is a test; ordinals reproduce across re-opens; the four disagreement fixtures are generated by a checked-in program | M |
| **M1.I List job, in-process** | `crates/diogenes-job-engine/src/`, `crates/diogenes-job-host/src/{in_process,handle}.rs` | 0008 §1.2, §1.5, §3 (events, batches); 0007 D4.2 (resolution by attempt), D5 (seal); 0012 C3; 0014 items 4–5, Deferred 1; 0016 items 1, 6, 8, 9; 0022 items 3–5; 0024 items 2.5, 3 (the words) | M0, tested among a fake set; H for the real one | a `List` job among a set of toy backends (`diogenes_archive::testing`), through `run_job_among`, lists a toy archive; an unreadable file, a cancel, a dismissed password and a disputed archive each stop the chain with their own outcome; `run_job` for `JobKind::List` emits `Hosted`, `Planned` with a `BackendResolution`, `Entries` batches of at most 4096, and `Finished`; the event sequence for a fixture is pinned as a transcript M2 will reuse | M |
| **M1.J App core** | `apps/archiver/core` | 0011 (`ArchiverApplication` implements `StoreApplication`, in `src/application.rs`), D7.1, D8.4–D8.5; 0012 C7.4; 0009 D4; 0003 D1.3, D4.5; 0001 A4; 0013 C9, C10, the policy; 0026 items 1, 3, 6 | M0; integrates F, G, H, I | with no toolkit, in `cargo test`: `Intent::OpenRequested` for a fixture ends in a snapshot with the fixture's entries, through a real `List` job; the scale session passes with `ArchiverApplication`; for every `RequestOrigin`, `OpenRequested` and the open operation's `OperationRequested` give equal effects and equal prompts; app behaviour is tested only through `update` | M |
| **M1.K GNOME realiser, shell** | `crates/diogenes-realise-gnome/src/` except `collection/`, `apps/archiver/gnome` | 0001 D4; 0003 D4, D7.1, D9 (waker, sink); 0003 "Corrections" (no `g_main_context_invoke`); 0002 D5 (placeholder), D7; 0010 D1, D2, D7.1, D7.3 (`GtkFileDialog` only); 0017 item 4; 0020 items 1, 5, 6 | M0; real plans from B and E when ready | under `headless-run --desktop gnome`: the window, header bar, primary menu and placeholder as the plan says; `org.gtk.Actions` lists exactly the plan's actions, by wire id, and its catalog actions, by the name stated there; an action's sensitivity changes only through `set_enabled`; the crate holds no `.ui`, Blueprint, template or relm4 | L |
| **M1.L GNOME collection adapter** | `crates/diogenes-realise-gnome/src/collection/` | 0003 D5, D6, D9 (GNOME column); 0003 "Consequences" (no stock sort, filter or multi-selection models); 0010 D4; 0020 items 2, 4 | M0 (`testing` snapshots) | one object, `GnomeCollectionModel`, is both `GListModel` and `GtkSelectionModel`, and shows 10⁶ synthetic rows of one folder in a `GtkColumnView`; every `CollectionChange` is replayed in a test window, `Permuted` and `Rebuilt` as two signals; after a sort the focused entry is focused again if the list had focus, and only scrolled to if not; select all edits one range; clicking a header yields `Intent::SortRequested` and no GTK sort runs; reorder and select-all times are in `docs/research/gnome.md`, beside 0010's | L |
| **M1.M KDE binding** | `crates/diogenes-kde-qt6c-sys`, `crates/diogenes-kde-toolkit`, `xtask/src/kde/` | 0004 D2, D3, D4, D6; 0004 A3–A4 | M0 | `kde-vendor --check`, `kde-bindings --check` and `kde-check` pass; the supplement holds S1 and S2 within the line count; a toolkit-only example shows an empty `KXmlGuiWindow` under `headless-run --desktop kde` | L |
| **M1.N KDE realiser, shell** | `crates/diogenes-realise-kde/src/` except `collection/`, `apps/archiver/kde` | 0004 D1, D5.1, D5.3; 0001 D4, D6.4; 0003 D4, D9; 0017 item 4; 0018 item 5, "Consequences"; 0020 items 1, 6 | M1.M; plans from C and E | under `headless-run --desktop kde`: window, merged menus and toolbar from the staged `.rc`; `org.kde.KMainWindow.actions` equals the plan's names | L |
| **M1.O KDE collection adapter** | `crates/diogenes-realise-kde/src/collection/` | 0004 D5.2; 0003 D5, D6, D9 (KDE column); 0020 items 2, 6 | M1.M | as M1.L for `QAbstractItemModel`; 0004 D5.2's two budgets measured on synthetic 10⁶ rows and recorded | L |
| **M1.P Stage and verify** | `xtask/src/{stage,verify}/`, `crates/diogenes-build-model`, `crates/diogenes-buildkit`, the CI job that runs in the Nix shell | 0009 D5.2, D7.1, D7.3; 0004 D1.3, D7; 0001 Deferred 1 (first form); 0023 items 1, 2, 4 | M0 | `xtask stage gnome` and `xtask stage kde` lay out `target/stage/<target>/`; `xtask verify` captures screenshot and dumps, compares what is shown, drawn and printed with the plan, opens the file dialog and quits over the bus; CI uploads the captures | M |
| **M1.Q Integration** (done on 2026-12-26; last) | nothing new; reference captures in `docs/milestones/m1/` | all of the above | everything, R, S and T too | the run-and-look at the head of this section, by one agent, with what was seen written down; what was learned goes to `docs/research/` | S |
| **M1.R Windows and documents** (done on 2026-12-25) | `crates/diogenes-plan/src/housing.rs`; across the store, the idiom crates and both realisers | 0021 section 7, "M1, now" | J, K, N | `place_document` has a test for every row of its table; one gesture is one intent; the plans have a housing node each (C13); on both desktops an open from outside, from an occupied window, from a failed one, and of a file that is open were looked at | M |
| **M1.S Opened anyway, or in doubt** (done on 2026-12-25) | `crates/diogenes-ui-model/src/scene.rs`, `crates/diogenes-plan`, `crates/diogenes-idiom-{gnome,kde}`, both realisers, `crates/diogenes-store`, `apps/archiver/{definition,core}` | 0024 item 3, "Now, in M1's code", the last bullet; its amendment, "What is left"; 0020 item 1 | R | `UnreadablePart::way_past` and the slot `in_doubt` have a node in the GNOME and KDE plans (macOS' and Windows' come with M8; until then 0020 item 1.1); `OpenAnyway` lists the failed document again with `Preferred`, and opening the file anew asks again; `StoreView::is_in_doubt` follows `others_may_show_different_files`; on GNOME and KDE, `two-ends.zip` was refused and opened anyway, `two-directories.zip` with every reading damaged has no such button, and `count-too-small.zip` has the notice for as long as it is open: seen, and in the accessibility tree; no menu or toolbar holds the action | M |
| **M1.T State about a document** (done on 2026-12-25) | `crates/diogenes-ui-model`, `crates/diogenes-plan`, the idiom crates, `crates/diogenes-store`, both realisers, `apps/archiver/{definition,core}`, `plans/` | 0025 section 7, "Now, before M2.H" | R | through `update`, two open documents hold different values of one observable, and an input about one restates both; an observable for "a document is open" cannot enable an action that is done to one; 100 documents of 32 observables stay in the budget; on GNOME and KDE two archives were opened and each window's commands followed its own | M |

**Order.** After M0, packages A–I, K, L, M and P start together. J starts
with them against M0's signatures and completes when F, G, H and I have. N
and O start when M shows a window. R, then S and T, were added while M1 was built, and came after N. Q is last and serial. **The critical path is M → N, O → Q**: the KDE binding is the only
package whose output others cannot stub.

## M2. Jobs: the worker process, Extract, prompts

**Done on 2026-12-26**: `docs/milestones/m2/README.md` has what was run and seen, clause by clause, what is not right yet, and what nobody has checked.

Why next: it is the first time the app changes anything outside itself, every
smart operation is built from it, and it is the largest shared piece that the
sandbox can verify completely.

**Run and look at:** in both windows, Select All then Extract Here (both
activated over the D-Bus action surface) extracts a large fixture: a
screenshot taken mid-job shows progress where each plan puts it; the files
are on disk; no `.diogenes-staging-*` remains. Extracting again onto the
result shows each platform's conflict prompt. Killing `diogenes-job` mid-job
leaves the app running and reporting `WorkerDied`. `diogenes-job --spec-json
… --events json-lines` prints the same discrete events as the in-process
host for the same spec.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M2.A Worker and process host** (done on 2026-12-26) | `crates/diogenes-job`, `crates/diogenes-job-host/src/` (worker host, journal, scheduling, `config.rs` with `JobHostConfig`; and `handle.rs`) | 0008 §1.3, §1.5, §2 (wire; `Planned` no longer grows with the number of entries, 0024), §3 (host scheduling, as it was; 0034 changes it in M3.L), §5 G2; 0009 D7.6; 0010 "Consequences" (0008 §5: the journal names the sibling file too); 0012 C3 (the worker's one feature forwards); 0014 Deferred 1 (what a frame cannot hold); 0016 "Consequences" (the worker leads a process group); 0026 Deferred (a gesture that starts hundreds of jobs) | M1 | spawn, hello, build mismatch, EOF on host death, journal sweep at next launch, each tested with a real child | L |
| **M2.B Pipeline** (done on 2026-12-26) | `crates/diogenes-job-engine/src/pipeline/`, `plan/`, `cancel/` | 0008 §3 (progress, pause, cancel ladder, stall, prompts), §4; 0012 C2, C5.2 (labels and `JobFileFacts` filled by the engine); 0016 items 3, 4, 9 | M1.I | fan-out and stream lane; a thread blocked on a FIFO is reported abandoned; a conflict gates commit, not extraction | L |
| **M2.C Commit and devices** (done on 2026-12-26) | `crates/diogenes-job-engine/src/commit/`, `device/`, `destination_root.rs`; `tests/corpus/escape/` | 0008 §5 (G1–G4, primitives), §4 (device facts); 0010 "Consequences" (0008 §5: `WholeArchive` stages as a file on `EPERM` or `EACCES`); 0016 item 3, Deferred 4 | M0 | nothing in the escape corpus of 0016 item 3 changes a file outside, on Linux, under Wine and on the hosted Windows and macOS runners; no other module of the engine makes a file; the three commit units on Linux; the macOS and Windows code paths type-check for their targets; degradation is a diagnostic; a destination that refuses `mkdir` gets the sibling file, and G1 holds | M |
| **M2.D Destination names** (done on 2026-12-26) | `crates/diogenes-job-engine/src/destination_name/` | 0007 D6; 0016 item 3 | M0 | Windows, macOS and Unix rules as pure tests on Linux, reserved names and collisions included | M |
| **M2.E Zip reading** (done on 2026-12-26) | `crates/diogenes-backend-rust-zip` | 0007 D3 (indexed, `try_clone`, sequential), D5 (checks); 0022 item 1, "Consequences"; 0024 items 4, 5; as delivered without Deflate64 (M6.N) and without passwords (no backend asks for one yet) | M1.H | every `true` in its offer has a passing fixture; what entries that share data unpack to is bounded, and `EntriesShareData` says that there are some; every row of 0024 item 4 is a test, `own-headers-disagree.zip` among them | M |
| **M2.F Host equivalence, linked closure** (done on 2026-12-26) | `crates/diogenes-job-host/tests/`, `xtask/src/closure/` | 0008 §1.3; 0009 D7.2, D7.4 | A, B | same spec, same discrete events under both hosts; the worker's linked closure names no GUI library | M |
| **M2.G Store: jobs and prompts** (done on 2026-12-26) | `crates/diogenes-store/src/job_flow/`, `src/job_view.rs` | 0003 D3 (job messages), D4.5; 0002 D7 (`Job`, `Consequence`); 0007 D4.6 (re-list after a death); 0011 D4.3–D4.4; 0012 C7.3, C8; 0013 C9, C11, C12; 0014 Deferred 3 (a cancelled job's debris); 0021 items 3.5, 5.3; 0026 item 2 (whom a re-listing is heard by); 0027 items 1, 2, 5 (`serves`, what closing cancels, the store's side of Quit) | M1.F | `StoreJobState` as small state; latest-wins progress; a job prompt round trip; `JobControlRequested` end to end; an unattended origin never raises a prompt, and a file manager's does; closing never asks because of a job: it cancels those that serve `TheDocument`, and `StoreView::jobs_that_outlive_windows` lists the others (0021 item 3.5, one question and all or none, stands for whatever may one day be lost); a job's question outlives its document; `QuitRequested` says whether anybody is there, raises one `JobsUnfinished` at most, and is answered by `QuitDecided` once each job has ended; a re-listing and every `JobEnded` notice cope with a document that has closed; all of it in plain `update` tests; an ended job is forgotten, and not before its end was shown (0026, amendment) | M |
| **M2.H Definition and core** (done on 2026-12-26) | `apps/archiver/definition`, `apps/archiver/core` | 0002 D2–D4; 0003 D1.3; 0007 D4.3 (pinning), D5 (`EntrySelection`); 0011 D3–D5 (`perform`, `start_job`); 0024 item 2.6 (an archive that nobody listed is opened with the default options, or is told others); 0025 section 7 (`ENTRIES_ARE_SELECTED` is `OfADocument`, "Extract All" is `InADocument`); 0027 item 1.2 | M1.J, M1.T; G for `serves` | `extract` with Extract Here and Extract To…; `JobSpec` built off the UI thread; `extract` serves `ThePerson` and the three that open serve `TheDocument`; `stop_listing` is gone | M |
| **M2.I, J, K Idiom** (done on 2026-12-26: GNOME in I; KDE in J, with New Window left to N; macOS and Windows in K, with New Window on Windows left to M3.F) | each its `crates/diogenes-idiom-<p>` and `plan/src/<p>.rs` | 0002 D6.3, D7.2, D10.4 (C7, C11); 0004 "Consequences" (0001); 0005 A5; 0018 item 4 (a job's questions); 0021 item 5 (New Window: on GNOME in I; on KDE in J, or with N); 0027 items 3, 5 (`GnomeActionEffect::CloseEveryWindow` for GNOME's Quit, which today is `QuitApplication`; `WindowsActionEffect::CloseEveryFrame`; `JobsWindow`; `quit_with_jobs`) | H's definition | gathering nodes, job surfaces including the no-scene case, context menu from `selection_actions`; four plans conformant; New Window shows the page for no document, whatever else is open (0025; it needs nothing more); C15 holds on four plans: a job that serves the person always has a visible place, and `quit_with_jobs` is there where Quit ends the process | M each |
| **M2.L GNOME realiser** (done on 2026-12-26, and what Escape answers and "Answer…" with 0028) | `crates/diogenes-realise-gnome/src/{prompt,job,context_menu}/`, and what M1 left of them: `gather.rs` (the file dialog), `jobs.rs` (the popover), `shell.rs` (the hold, Quit) | 0008 §6; 0002 D7; 0003 D6; 0012 C5.2, C8; 0027 items 3, 4, 6 (hold, notification, `JobsWindow`, a question without a parent, inhibit) | G, I | the run-and-look, on GNOME; the application is held for `jobs_that_outlive_windows` alone (today the shell holds it for every job, listings too, and its Quit calls `app.quit()`, which ignores the hold: both go); the last window closed during a job, in three runs: without a notification server, where the `JobsWindow` is in the screenshot; with a stand-in that has `persistence`; with one that has not | L |
| **M2.M KDE realiser** (done on 2026-12-26, and keeping both with 0028) | `crates/diogenes-realise-kde/src/{prompt,job,context_menu}/`, and what M1 left of them: `gather.rs` (the file dialog), `failure.rs` (the message, whose first line does not stand out), `shell.rs` | 0004 D1.5, D5.4, Deferred 2; 0008 A6; 0012 C5.2, C8, Deferred 3; 0027 items 3.5, 4.5, 5 (KDE) | G, J, N | the run-and-look, on KDE; without a job-view server KDE's own window is in the screenshot, and the process ends after the job and not before; a D-Bus `quit` closes every window and loses no job, with that server and without; a test double of the job-view server asserts what Plasma would receive, with `doKill` returning true and false, written to `docs/research/kde.md` | L |
| **M2.N KDE tabs** (done on 2026-12-26) | `crates/diogenes-plan/src/kde.rs` (housing), `crates/diogenes-idiom-kde`, `crates/diogenes-realise-kde/src/{shell,window}.rs` and a new `page.rs`, `crates/diogenes-kde-toolkit` (`QTabWidget`) | 0021 items 2, 4, 5 and "Consequences" (Realisers); 0019 D7 | M1.R | `KdeHousing::Tabs`, and KDE's row says it by `kde.window.shared-by-tabs` where M1 has `kde.window.one-document-for-now`; the window is split into window and pages, each with its view, placeholder and message, and nothing assumes one document for a window; Close closes a tab and with the last one the window (`CloseTabElseWindow`); Detach Tab, Merge All Windows, next and previous tab; the question before several tabs close, with "Do not ask again"; three archives from outside are three tabs of one window, looked at under `headless-run`. A page that is detached keeps its rows, selection and scroll place, or 0021 is revisited. Quit closes the window it was invoked in, with all its tabs (0019 D15, built: `kde.action.quit-closes-the-window`). It keeps the effect `CloseWindow` when Close gets the new one, and goes where the close button goes, so the question before several tabs close and the one `CloseRequested` for them all are written once, in `ask_the_store_before_closing`. That question is about tabs; a running job asks nothing (0027 item 2). Dragging a tab is owed later, with M3.H (0021 Deferred 2) | L |
| **M2.Q Answers for each, and refusals heard** (done on 2026-12-26) | `crates/diogenes-ui-model` (`OperationDeclaration::answers`), `crates/diogenes-store`, `apps/archiver/{definition,core}`; how each sink writes `StoreTurn::refusals` to its log | 0029 section 9, "Now" and "With motion 19"; 0030 section 7, first row | M2.G, M2.H | through `update`: what 0029 section 9 lists (`crates/diogenes-store/tests/answers.rs`, `apps/archiver/core/tests/{perform,open}.rs`); each row of 0030 section 3, and at most one report for a gesture (`crates/diogenes-store/tests/refusals.rs`); a call for several files is within the budget (`many_documents.rs`). The alert is M2.R's | M |
| **M2.R What a person sees when something is refused** (done on 2026-12-26) | the node `refusals` in `crates/diogenes-plan` and the four idiom crates, `plans/`; `crates/diogenes-realise-{gnome,kde}/src/refusal.rs`; `apps/archiver/{gnome,kde}/examples/`; `xtask/src/verify/refusals.rs` | 0030 sections 4, 5 and 7, second row | M2.Q, M2.L, M2.M | C16 in each idiom crate; `crates/diogenes-realise-kde/tests/refusals.rs`; `cargo xtask verify gnome` and `kde`: the alert over its window and by itself, forty things in one, Escape and the button, and the process ends when it closes and not before. macOS and Windows show it with M8.Mac-d and M8.Win-e, f . Nothing in the shipped app refuses a person anything yet, so this was seen in two examples (0030 amendment 12); M5.B is the first to need it | M |
| **M2.S Answers to a job's question** (done on 2026-12-26) | what 0028 item 10 lists: job-model, engine, store, all four plans, the realisers for GNOME and KDE | 0028 | M2.G, M2.I–M | 0028 item 10's tests; Escape, "Answer…", a typed name, a refused one and the first second, in `verify gnome`; a typed and a refused name in `verify kde`. A name can be typed on GNOME and KDE alone, by the ruling | M |
| **M2.T Where "Open Anyway" may end** (done on 2026-12-26) | `crates/diogenes-backend-rust-zip`, the contract in `crates/diogenes-archive`, store, definition, the plans and realisers for GNOME and KDE | 0031 section 5 | M2.E | 0031 section 5's fixtures and tests; both notices in `verify gnome` and `kde` | M |
| **M2.U A cancelled job takes back what it made** (done on 2026-12-26) | `crates/diogenes-job-engine/src/{cancel,commit}/`, the host's `worker_process.rs` | 0036 section 5; the rest of 0036 is M3.O and M3.R | M2.B, M2.C | 0036's tests 3 and 4, under both hosts | M |
| **M2.V Three second readers** (done on 2026-12-26) | what each found wrong | 0032 (the job side), 0040 (the store and the core), 0041 (what is seen on GNOME and KDE) | all of the above | each fault has a test that failed before, or a run in `verify`; what was not theirs to rule is in motions 21 to 25 and 28 to 32 | L |
| **M2.X Ctrl+E on KDE as in Ark** (done on 2026-12-26) | `crates/diogenes-idiom-kde`, `crates/diogenes-plan/src/kde.rs`, `plans/kde/`, `crates/diogenes-realise-kde`, a run in `xtask/src/verify/` | 0019 D16, the owner's direction | M2.J, M2.M | on KDE the key extracts the selection where there is one, and everything where there is none; what Ark does in full is cited in `docs/research/kde.md`; the other three plans are as they were | S |
| **M2.W Closing** (done on 2026-12-26; last) | `docs/milestones/m2/`, this file, `ARCHITECTURE.md` | – | everything | the run-and-look at the head of this section, on a clean clone, with what was seen written down | M |

**Order.** A–E, G and H start together, and the three idiom packages when H's definition stands. F follows A
and B. H's last step, `serves`, waits for G's. L and M follow G and their idiom package. N needs nothing of M2's and comes before M,
because M builds prompts and job surfaces for each window (0021 section 7). R to X were added while M2 was built; X is the owner's answer to a question that 0041 had left them, and came after the closing run.

**What M2 taught about working side by side.** What cost the most was two agents in one file; the packages met above all in the four plan modules, in `diogenes-store/src/job_flow/` and in `pipeline/extract/`. So
M3 says for each pair which files they share, and a package is not started beside one with which it shares any.

## M3. The rest of the vocabulary

Why before automation: automation projects the same declarations (settings,
facts, properties), and two deferred questions about the vocabulary itself
(0002 Deferred 1–2) are cheapest to answer before more is built on it.

**Run and look at:** on both platforms: the Properties window and the info
panel, realised by one function per platform; a settings dialog whose values
survive a restart (`headless-run --session-dir` reused); an archive with files in it that
cannot be extracted, showing its notice; Find narrowing the list, and a column header sorting what is left;
folder navigation; an extraction that left something out, and what it says of it. The KDE gallery runs with invented data.
`cargo xtask verify` compares each AT-SPI dump with its plan mechanically.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M3.N A zip opened from its directory** (done on 2026-12-26: 0037, amendments 2 to 11) | `crates/diogenes-archive-model`, `crates/diogenes-archive`, `crates/diogenes-backend-rust-zip`, `crates/diogenes-job-proto`, `crates/diogenes-job-engine/src/{list.rs,pipeline/extract/}`; in the store `src/{job_flow,document}/`, `src/collection/{listing,table}.rs` | 0037 items 1 to 5 and 7 | M2 | 0037 item 8's six tests, among them: `open` and `list` of 1000 entries make fewer than 60 reads; a worker killed between `Listed` and `Finished` leaves a complete document; `cdlh.zip` looked at on GNOME and KDE, where the notice comes over rows | M |
| **M3.S The KDE binding holds itself** (done 2026-12-26: 0038, amendments 2 to 6) | `xtask/src/kde/`, the profile entries in the root `Cargo.toml`, the key `not_kept` in `crates/diogenes-kde-qt6c-sys`, `crates/diogenes-kde-toolkit`; one attribute at the root of `diogenes-realise-kde` and `archiver-kde` | 0038 items 2 to 5 and 6 "First" | M2 | three commits. `kde-check` prints the figures, fails at 150 units, for a kept argument and for a wrapper that nothing calls, each with a test that shows it failing; `kde-bindings --check` in under two minutes; `kde-binding.md` has its list of faults | S |
| **M3.L Host places** (done on 2026-12-26: 0034, amendments 3 to 9) | `crates/diogenes-job-host/src/{config,scheduling,hosting,lib}.rs` and its tests; `JobQueueReason` in `crates/diogenes-job-model/src/state.rs`; the words in the four `crates/diogenes-plan/src/<p>.rs` and idiom crates; `crates/diogenes-realise-gnome/src/job/words.rs`; `crates/diogenes-realise-kde/src/job/{mod,row}.rs` | 0034; 0037 item 6 (`ComparingHeaders`); 0041 items 8, 9 (neither realiser shows a queued job as one that waits) | M3.N, which brings `Listed` | 0034 item 7's six tests, under both hosts; seen on GNOME and KDE: the row of an extraction that waits for the disk, and an archive opened beside four paused extractions | S |
| **M3.O The listing's limit** (done on 2026-12-26: 0036, amendments 12 to 17) | `crates/diogenes-store/src/collection/listing.rs`, `StoreTuning::unlisted_folder_rows`; `JobUnlistedFolderLimit` in `crates/diogenes-job-model` | 0036 section 6, and the type of section 2 | M3.N | 0036's test 7 | S |
| **M3.M The account of a job** (0033 calls it M3.L; done on 2026-12-26: 0033, amendments 2 to 12) | `crates/diogenes-job-model/src/account.rs`, `crates/diogenes-job-proto/src/outcome.rs`, `crates/diogenes-job-engine/src/pipeline/{ledger.rs,extract/}`; in the store `src/{job_view.rs,job_flow/}`; the sweep's findings from `apps/archiver/{core,gnome,kde}` into the store | 0033 sections 1, 3 and 6, without surfaces; 0032 items 2 and 7; 0040 item 13 (move the account and do not copy it; free it on the other thread; forget a job that was put away by the same count) | M3.N, M3.L | the tests that 0033 section 7 lists; the invariant `entries_left_out == left_out + kept_as_chosen` | M |
| **M3.R Bounded making** (done on 2026-12-26: 0036, amendments 19 to 29) | `crates/diogenes-job-engine/src/{pipeline,cancel,device}/`, `commit/job_destination.rs`; the question's types in `diogenes-job-model` and `diogenes-job-proto`; the store's `src/prompt.rs`; the question in the four plans and idiom crates, and in `src/prompt/` of both realisers; "Making folders" in the rows | 0036 sections 1 to 4 (section 5 is built) | M3.L, M3.M, M3.O | 0036's tests 1, 2, 5 and 6; both texts of the question seen on GNOME and KDE, and Escape in each | M |
| **M3.T What a definition says by itself** (done on 2026-12-26: 0042, amendments 1 to 12) | `crates/diogenes-ui-model` (`ParamConstant::Everything`, `Computed { described }`, `Absent { means }`, `OperationDeclaration::verb`, the checks); `crates/diogenes-store` (`DocumentLocation::folder_beside`, `ParamValue::NotGiven`, `amounts_to`); the Windows idiom crate where it reads `Computed`; KDE's rule `selection-else-everything`; `apps/archiver/{definition,core}`; the test definitions | 0042 sections 1 to 7 | M3.N; before M3.C | each problem of 0042 section 3 has a test; a destructive action that binds `Everything` asks with the right count; the KDE outline differs in the two buttons and nothing else; the dialogs were seen on GNOME and KDE. Not beside A or R, which write in the store | S |
| **M3.A Store derivations** (done on 2026-12-26: 0003, amendments 62 to 69; 0024, 43; 0025, 17 to 22; 0036, 18; 0037, 15 and 16; 0040, 3 to 5; 0045, 13, by which a setting for the order of names is still to be declared) | `crates/diogenes-store/src/collection/`; the folding of names, in a place that both engine and store can use | 0003 D6.3–D6.7, D7.2–D7.3, Deferred 1 (portable collation); 0002 D5.6; 0003 A5; 0025 item 5 (`StoreFactSource`, the fact worker, the publication's new fields); 0024 item 3 (`CollectionSnapshot::is_in_doubt`, from the record's four flags); 0037 item 4.7 (which rows are in doubt comes from the remarks); 0035 section 4 (the filter compares names as a selection does, so the folding is not private to the engine) | M1.G, M3.N, M3.O | a filter arrives as `Spliced` or `Rebuilt`, where M1.G shows all rows and says so (a sort arrives as `Permuted`, and stale epochs are dropped, since M1.G); the worker projects the selection; the whole scripted scale test of 0003 D2.5 passes at 10⁶ | L |
| **M3.B Settings flow** (done 2026-12-26: 0045, amendments 1 to 12) | `crates/diogenes-store/src/setting/`; the settings in `apps/archiver/definition`, and their use in `apps/archiver/core` | 0045 sections 1, 2, 5 (what is shared), 6 and 8, with 0002 D6.2 and 0001 D2.3 | – | `tests/settings.rs` and `src/setting/judge.rs` in the store: a `Setting<T>` is read through the store, a change is in force at once and in the next turn, and a script is answered by the storage; `tests/setting_flips.rs`: a flip with 500 documents within 2 ms. Until M3.G and M3.H both desktops remember nothing and say so once in the log | M |
| **M3.C Definition** (done on 2026-12-26: 0002, amendments 44 to 49; 0025, 12 to 16; 0037, 12 to 14. On GNOME and KDE the filter, the facts, the settings and the notice are declared and held back for M3.G and M3.H, and GNOME's list has no folders before its path bar: the constants in `content.rs`, and `arrangement_on` in `archiver-core`) | `apps/archiver/definition`, `apps/archiver/idiom`, and what they need in `crates/diogenes-ui-model` | 0002 D5 (hierarchical collection, location, filter, detail, notices, `FactSheet`), D6, D7; 0025 item 5 (the sheets, the first `DetailPart`, the archiver's `StoreFactSource`), item 1 check 3 (`FactOutsideDocument`); 0024 item 3 (the other anomalies are among the properties); 0026 Deferred (an edit of a selection under many folders); 0040 item 8 ("Extract All" is off where nothing could be read); 0037 item 4.5 (Properties say how far own headers were compared); 0041 item 7 (a phrase for what an operation does, so that a folder dialog's button says "Extract"; motion 29 may say more) | M2.H, M3.N, M3.O (the tree is not turned on before it) | well-formed; the collection is `Hierarchical` with its `LocationPart` | M |
| **M3.P What the second reader found** (done on 2026-12-27: 0002, amendment 50; 0003, 72 and 73; 0025, 26 to 28; 0033, 16 and 17; 0036, 31; 0040, 7; 0045, 18 to 20; 0048, 1 to 6) | `crates/diogenes-store/src/{collection/{order,worker,table}.rs,setting/state.rs,state.rs,remote/publication.rs,testing/scale.rs}`; `crates/diogenes-job-engine/src/pipeline/extract/{names_told.rs,tests/}`; `apps/archiver/{definition,core}`, and `plans/` | 0047: 0003 no. 64, 0025 no. 15 and 18, 0033 no. 3 and 12, 0036 no. 15, 0040 no. 3, 0045 no. 2 and 13, and "Faults found"; 0048 sections 1, 4 and 7, and the pair of section 5 | M3.R | six Thai names stand in the order that 0047 has; past the limit a late folder that is selected brings `a/x`; a name with U+FFFD in both places is not told; Properties has the size and the date of the archive file; `order-of-names` is declared and flips the rows; a wait of 3 ms beside 2.1 ms of work fails the gate at once; each with a test that failed before | S |
| **M3.D Idiom, GNOME** (done on 2026-12-27: 0043, amendments 2 to 6; 0048, 7 to 12; 0033, 18 to 21; 0045, 21 to 25; 0036, 38; 0024, 44; 0002, 52; 0009, 21; 0010, 9 and 10) | `crates/diogenes-idiom-gnome`, `crates/diogenes-plan/src/{gnome,setting}.rs`, `plans/gnome/`; the columns of `crates/diogenes-realise-gnome` (0043 section 3), the schema in `xtask/src/{plan,stage}/` | as the next row has it; besides, for all four plans, `SettingDefaultPlan`, `setting_defaults` and C17 | M3.C, M3.L, M3.M, M3.R, M3.P | C1 to C17 hold on `plans/gnome/` and with nothing held back (`xtask/tests/nothing_held_back.rs`), each with a test that breaks a plan; the schema carries its digest as `plan-digest` and is staged | M |
| **M3.E Idiom, KDE** (done on 2026-12-27: the amendments headed "M3.E" of 0048, 0045, 0033, 0036, 0024 and 0025) | `crates/diogenes-idiom-kde`, `crates/diogenes-plan/src/kde.rs`, `plans/kde/`; `apps/archiver/kde/src/main.rs`, whose defaults are the plan's | as the next row has it | M3.D | C1 to C17 hold on `plans/kde/` and with nothing held back (`xtask/tests/nothing_held_back.rs`), each with a test that breaks a plan; what was read for it is in `docs/research/kde-idiom-rules.md` | M |
| **M3.F Idiom** (macOS and Windows; done on 2026-12-27: the amendments headed "M3.F" of 0048, 0045, 0033, 0024, 0036, 0025, 0021, 0020 and 0039. Nothing was seen on either system: what to look at is at the end of `docs/research/{macos,windows}-idiom-rules.md`) | each its `crates/diogenes-idiom-<p>` and `plan/src/<p>.rs` | 0002 D3.5 (complete role tables), D5.4, D6, D10.4; 0001 D6.1 (GSettings schema, KConfig); 0010 D6.2; 0021 item 5 (F: New Window on Windows, or with M8); 0024 item 3 (a row in doubt has an emblem and a description, never colour alone); 0033 sections 4, 5 (the words for the four classes, the report, the close button); 0047, "What M3.D, E, F, G and H take from this" (case in the filter, the words for settings that were not saved, three settings); 0048 sections 2 and 3 (one row for `StandardSettingRole` in `standard.rs`, and the override; `setting_defaults` and C17 are there, by M3.D, and answer as declared), after which each `main.rs` that runs makes its `SettingDefaults` of its plan in the place of `as_declared`; a singular for the question whether to go ahead, which says "Extracting 1 items" and "The first 1 items" | M3.C, M3.L, M3.M, M3.R, M3.P, M3.D | all of C1–C17 hold on four plans; every part has a node | M each |
| **M3.G GNOME realiser** (done on 2026-12-27: 0043, amendments 7 and 8; 0047, 1 to 3; 0048, 18 and 19; 0024, 49; 0010, 11 and 12; 0045, 42 to 48; 0025, 35 to 39; 0027, 41 and 42; 0028, 24, which changes what was ruled; 0033, 37 to 44; 0036, 42; 0037, 19. 0033 Deferred 1 is open) | new modules of `crates/diogenes-realise-gnome/src/` (detail, settings, notice, filter, location, question, about) | 0002 D5–D7; 0001 "Consequences" (GNOME: schema digest checked before `g_settings_new`); 0010 D1.3 (breakpoints, shortcuts dialog), D6; 0025 items 4.4 (the pane's own command, and where it is remembered), 5.2 (`Intent::FactsWatched`), Deferred 2; 0024 item 3 (the emblem); 0033 section 5 (toast, row with "Details" and a close button, report) and its Deferred 1; 0041 items 8, 12 (the dialogs that nobody has seen); 0047 items 1, 9, 11; **the nodes of M3.D, listed under this table**; 0048 section 5 (`gnome_name_collations`, both halves, held by `testing::assert_name_collations_are_a_pair`) | M3.A, M3.D | the run-and-look, on GNOME; with the schema absent the app runs on defaults, refuses writes and names the missing file; with a stale one it says so | L |
| **M3.H KDE realiser** (done on 2026-12-27 but for dragging tabs: 0047, amendments 4 to 7; 0045, 36 to 41; 0024, 50; 0025, 40 to 45; 0033, 32 to 36, 46 and 47; 0038, 7 to 9. What it had not checked was looked at afterwards: `docs/milestones/m3/kde.md`, "Looked at once more", and four questions in `docs/research/kde-idiom-rules.md`. **To do:** dragging a tab, 0021 Deferred 2) | the same modules of `crates/diogenes-realise-kde/src/` | 0004 D1.5, D5.6; 0002 D5–D7; 0021 Deferred 2 (dragging tabs); 0025 items 4.4, 5.2; 0024 item 3 (the emblem); 0038 item 6, "Then" (the settings dialog through generated units; after that `KFileWidget`); 0033 section 5 (message widget, report, box, `infoMessage`), section 2 (a switch for the log), Deferred 1, 3; 0041 items 8, 12; 0047 items 1, 3, 9 | M3.A, M3.E, M3.S | the run-and-look, on KDE; the figures of 0038 item 2 after each of its two parts | L |
| **M3.I KDE gallery** (done on 2026-12-27: `docs/milestones/m3/kde.md`; 0004, 42; 0012, 19 and 20; 0033, 45) | `crates/diogenes-kde-gallery` | 0004 D7; 0011 D7.4 (its own `StoreApplication`); 0012 C5.5; settles G7; 0033 section 7 (an end of each standing, and one report); 0038 item 5.1 | M1.M, M2.M; M3.M and M3.R for its last part, M3.S | it runs under `headless-run` with one collection, one prompt of each stock kind, one job view, one settings page; its action list equals its plan; its job view goes through every state, control, job prompt and end 0012 C5.5 lists with no edge to `diogenes-archive-model` (if it needs one, do 0012 Deferred 1 instead) | M |
| **M3.J Plan against accessibility** (done on 2026-12-27: `docs/research/plan-against-accessibility.md`, "The whole plan, by one matcher"; the special cases are counted there, with the verdict on 0001 "Revisit if") | `xtask/src/verify/` | 0001 Deferred 1 | M3.G, M3.H | `xtask verify gnome` and `kde` match the AT-SPI dump against the plan, or the special cases needed are counted and reported (0001 "Revisit if") | M |
| **M3.K Two measurements** (done on 2026-12-27: `docs/research/vocabulary-measured.md`; 0002, amendments 53 and 54) | `docs/research/` | 0002 Deferred 1–2 | M3.G, M3.H | how much fact-sheet code each realiser shares between the two places; the override count from `plan --report`; each with a verdict | S |
| **M3.U A GNOME window keeps its question** (done on 2026-12-27: 0028, amendments 25 and 26; 0027, 43 and 44. Three questions for a real GNOME session are in `docs/milestones/m3/gnome.md`) | `GnomeJobQuestionsPlan::window_asked_to_close` in `crates/diogenes-plan/src/gnome.rs`, `crates/diogenes-idiom-gnome`, `plans/gnome/`; `crates/diogenes-realise-gnome/src/{prompt/,shell.rs}`, without `closing.rs`; `xtask/src/verify/gnome_ends.rs` | 0049 | M3.G | 0049 item 6: for each of the four questions a window told to close twice stays with its question and nobody has answered; a button and Escape answer once; Escape belongs to what takes it in an entry; `verify gnome` closes one window by the compositor and one by `win.close` | S |
| **M3.V GNOME's mark on a doubtful row** (done on 2026-12-27: 0050, amendments 1 to 4; 0024, 51; 0043, 9; 0037, 20. Two questions for a real GNOME session are in `docs/milestones/m3/gnome.md`) | `GnomeRowInDoubtPlan::place` in `crates/diogenes-plan/src/gnome.rs`, `crates/diogenes-idiom-gnome`, `plans/gnome/`; `crates/diogenes-realise-gnome/src/collection/{cell,columns,adapter}.rs` | 0050 | M3.G | 0050 section 5, in `crates/diogenes-realise-gnome/tests/row_in_doubt.rs`: no column changes its width at 360, 460 and 890 pixels when a doubt comes or a doubtful row is scrolled to; the mark is whole, 6 pixels after the last letter; a cell that is used again shows what its row is; the name comes before the sentence; looked at in light, dark and high contrast | S |
| **M3.W Whose words a job speaks** (done on 2026-12-27: 0051, amendments 1 to 5; 0036, 43 to 46; 0027, 45; 0002, 55 and 56; 0024, 52) | `OperationRuns::AsJob::doubts` in `crates/diogenes-ui-model`, `StoreDiagnostic::JobDoubtNotDeclared` in the store; `go_on` and `about` in the four `crates/diogenes-plan/src/<p>.rs` and idiom crates, `plans/`; `src/prompt/` of both realisers; every definition; `xtask/src/verify/going_ahead.rs` | 0051 | M3.R, M3.G, M3.H, M3.I; before M5.C, M8.Mac-d and M8.Win-e | 0051 section 8: C12 as section 6 has it, and in each idiom crate no word of the platform's about archives in the plan of the herbarium; a doubt that was not declared is told to nobody and ends its job; each of the four doubts looked at on GNOME and KDE, with a window and without; the gallery says "Lend Anyway" | S |
| **M3.X A share that rounds to 0 % or 100 %** (done on 2026-12-27: 0055, amendments 1 to 5; 0015, 4; 0043, 12. The formatters of macOS and Windows are M8's) | `crates/diogenes-store/src/value.rs` (`ShareReading`, `SharePercent`); the documentation of `CellValueType::Ratio` in `crates/diogenes-ui-model`; `crates/diogenes-realise-gnome/src/collection/format.rs`, `crates/diogenes-realise-kde/src/collection/cells.rs` and `KdeLocaleFormat` | 0055 | M3.G, M3.H; before M8.Mac-b and M8.Win-c, which call `ShareReading::of` | 0055 section 2's table and its test over every share; no realiser rounds; a capture of the motion's three files on GNOME and KDE says "0.5%"; what Orca says for "<0.1%" and ">100%" is in `docs/research/shares-that-round.md` | S |
| **M3.Y Columns by keys, and remembered** (done on 2026-12-27: 0056, amendments 1 to 7; 0004, 45; 0043, 15 and 16; what was run is in `docs/research/columns-by-keys.md`) | `KeptColumns`, `PlannedColumnMemory`, `PlannedSortOffer` in `crates/diogenes-plan`; the four plan modules and idiom crates, `plans/`; three classes more in `crates/diogenes-kde-qt6c-sys` and `crates/diogenes-kde-toolkit`; the collections, menus and what is kept in both realisers; `xtask/src/verify/` | 0056 | M3.G, M3.H, M3.J; before M3 closes, and before M5.D, M8.Mac-b, Mac-c, Win-c, Win-d and Win-e | 0056 section 5: both conformance properties with a test that breaks a plan; hide, move and widen, and a new view has it; after the reset a new view is the plan's first one; `verify` has lost its known fault that no key leads to the titles of the columns, on both desktops; the figures of 0038 item 2. It begins with KDE's order of columns | L |
| **M3.Z GNOME's headings say first how a job ended** (done on 2026-12-27: 0057, amendments 1 and 2; 0030, 22; 0051, 6 to 8. With the word mends of the second reading: 0025, 53 to 55; 0043, 14; 0045, 55 to 58; 0048, 21; 0033, 50. No real GNOME Shell was seen) | `OperationRuns::AsJob::act` in `crates/diogenes-ui-model`; every definition; `GnomeJobPlan::act` in `crates/diogenes-plan/src/gnome.rs`, `crates/diogenes-idiom-gnome`, `plans/gnome/`; the words of a job and of a refusal in `crates/diogenes-realise-gnome`; `xtask/src/verify/against_plan.rs` | 0057 | M3.W, which writes in the same declaration; before M5.D | 0057 section 5: the checks of its section 4; looked at on GNOME: the alert of a refusal, the row of a failed job, and what the notification server receives for all three endings, one with a name of 50 characters; `docs/research/gnome-headings-of-endings.md` is corrected | S |
| **M3.AA What the second reading has to have mended** (done on 2026-12-27: 0033, amendments 57 to 60; 0043, 13; 0045, 59 to 62; 0053, 1 to 3; 0004, 44; the words are M3.Z's builder's) | the shells, `job/`, `leftovers.rs`, `refusal.rs` and settings of both realisers; `crates/diogenes-job-host/src/{hosting,journal}.rs`; `job_flow/put_away.rs` in the store; the words named in the idiom crates, `plans/`; `xtask/src/verify/`, `xtask/src/stage/`; `docs/milestones/m2/kde.md` | 0053 section 8, "Now" alone; motion 46, "The mend"; 0033, amendments 50, 52 and 53; 0045, 49, 51 and 54; 0043, 10; 0048, 20; 0025, 50; and the host's second removal, which drops the system's reason (`hosting.rs`) | M3.W; not beside M3.Y (the plans, the realisers) | on KDE a quit from outside closes the boxes of refusals, and `a_quit_does_not_wait_for_it` asks as from outside; on GNOME a quit leaves the small window with an end that nobody has read; `JobNotAllAsAsked` is written; a leftover whose folder was missing has no "Open Folder", and a folder that is gone is told of; KDE's plan says "Details"; on GNOME a settings folder that cannot be written is `NoStorage` and blames nobody. Each has a test that failed before | M |

**For whoever bisects:** commit `2a57627` does not compile by itself. It had picked up a line of KDE's gallery, `mod kde_gallery`, for a file that was not in the tree yet. The next commit, `a814248`, takes it out. So `git bisect skip 2a57627`.

**When `main` was red on 2026-12-27.** By `gh run list` and the failed jobs' logs, in the order of the pushes (UTC). A push has one run, for its last commit; the commits between two runs were never built by themselves there. A run that was cancelled, and a macOS job that no runner took, say nothing.

| From | Mended by | What was red |
|---|---|---|
| `a433f2b` (02:21) | `febacbf` | every bare host: `three_columns_and_the_type_are_there_at_first` in the archiver's definition |
| `c5313fe` (02:14), seen from `84cd3d9` on | `8aabf6c` | Windows: `many_archives_cost_the_archiver_no_update_its_budget`, whose paths had no drive |
| `923f9a9` (06:53) | `76437f8` | Windows: `xtask` did not compile |
| `f27432b` (13:13) | `e30ffab` | every bare host: two of `xtask`'s unit tests; and `verify` on GNOME and on KDE |
| `b865137` (15:17) | `f19869c` | every bare host: `what_an_earlier_run_left_is_told_and_logged` |
| `6551f99` (15:41) | `0ddd0d0` | `verify gnome`: a toast that it took for an alert that nobody planned |
| `5c384df` (16:18) | `32ed23c` | Linux: one of `xtask`'s unit tests |
| `b82cd61` (16:26) | `c8550b9` | `verify kde`, on both versions of Qt: what KIO says of the list of jobs. Nothing was wrong with the app |
| `ddfd300` (16:30) | `ab10ee7`, `6ae070a` | `verify gnome`: four file dialogs not checked, until `ab10ee7`. `verify kde`, on both: the dialog for shortcuts, until `6ae070a` |
| `c209887` (19:17) | `76fe89e` | `verify kde`, on both: what the gallery prints |

So from `b865137` until `c8550b9`, 15:17 to 17:56, every push had a red run. Besides these, single tests failed now and then on a hosted runner, and passed in the next run:
`what_is_odd_about_an_archive_is_among_its_properties` (`b939c91`; mended by `2fb19c0`), `an_entry_that_is_not_the_one_that_was_chosen_ends_the_job` (`3d26dff`; `29dc042`), `a_listed_folder_counts_if_something_came_into_it_before_the_stop` (`febacbf`; `0a413bf`), `a_job_that_was_put_away_is_forgotten_as_any_other` (`5713150`, `f27432b`; `4fb05c3`), the GNOME run of a question that is set aside (`b129c2b`; `966f17b`),
and `folders_that_come_by_are_counted_as_they_come` (`42b556f`, `f1cdff1`, `b939c91`, `a4bdcf1`), **which nobody has mended.**

Commit `4fb05c3` has no message but its trailers. It gives the store's test rig budgets that a machine's pause does not reach (`crates/diogenes-store/tests/common/mod.rs`).

**What M3.D planned and M3.G realises**, each in `crates/diogenes-plan/src/gnome.rs` with what is to be done in its documentation:

- Done: `UtilityPane` and `PropertyRows`; `GnomePlan::settings`, but for a row that chooses a folder, which no setting needs yet; `GNOME_GSETTINGS_SCHEMA_DIGEST` against the installed schema; `GnomeRefusalsPlan::settings_not_saved`; `GnomePlan::name_order`, `SearchBar`, `GnomePlan::row_in_doubt`, `offer_columns`.
- Done as well: `GnomeJobEndingWords`, `GnomeJobRowPlan::{details, close_icon, close}`; `toast`, `report` and `leftover` of `GnomeJobPresentationPlan`.
- Done as well: `GnomeGoAheadPlan::body_of_one` and that of `GnomeGoAheadWords`.

**What M3.E planned and M3.H realises**, each in `crates/diogenes-plan/src/kde.rs` with what is to be done in its documentation. What was read of KDE's classes for it is in `docs/research/kde-idiom-rules.md`, "For M3.H, from the sources":

- Done: `KdePlan::settings`, `KdeRefusalsPlan::settings_not_saved`, `FilterBar`, `KdeTreeViewPlan::{elides, scrolls_by, empty}`, `KdePlan::row_in_doubt`, the menu on the header of the list, `InfoPanel`, `KdeWindowFrame::Dialog::title`.
- Done as well: `KdeJobEndingsPlan` whole, `KdeGoAheadPlan::text_of_one`, `KdeJobMakingFoldersWords::bar_measures`, `KdePlan::log`, and the question in front of KDE's own window of a job.

**What M3.F planned and M8 realises**, each in `crates/diogenes-plan/src/{macos,windows}.rs` with what is to be done in its documentation:

- Both: `settings` (Mac-c, Win-e); `ignoring_case` and `nothing_found` of the filter; `row_in_doubt` (Mac-b, Win-c); the parts `Unreadable` and `InDoubt` (Mac-c, Win-e); the sentences of all four classes, `details`, `close`, `report` and `leftover` of a job (Mac-d, Win-f); the texts of the question whether to go ahead for one thing; `settings_not_saved`.
- macOS: the catalog item `ToggleInspector`, `Inspector::{shown_at_first, several_selected}` (Mac-c); `MacosJobQuestionsPlan::without_window` (Mac-d).
- Windows: `WindowsPlan::catalog`, two commands that no app declares, `NewWindow` and `ToggleDetailsPane`, on the bar and in the classic menus (Win-b, Win-d, Win-e); `empty_folder` (Win-c).

**Order.** N first, since six others need what it changes. Then, a line at a time; what stands on one line can run side by side:

| | Together | Because |
|---|---|---|
| 1 | **N**, S; B once its ruling is there | N is in the engine, the proto and the store; S in the KDE crates' tooling; B in a module of its own |
| 2 | **L**, O | L is in the host, the plans and two realisers; O in one file of the store |
| 2½ | **T**, alone among those that write in the store or the model | 0042: the model, the store, the Windows idiom crate and the archiver change together; C needs it |
| 3 | **M**, A, C | M is in the engine and in the store's jobs; A in the store's collection; C in the definition |
| 4 | **R**, and what is left of A; I | R writes in the plans before D to F |
| 4½ | **P** | it changes the definition, which D, E and F share (0047) |
| 5 | D, E, F | one platform each |
| 6 | G, H | one realiser each |
| 7 | J, K | |
| 8 | W, then X and Z; then Y and AA, one after the other; then the closing | X and Z share no file; Y and AA both write in the plans and in both realisers. M4.K may run beside X |

**Pairs that share files, and so never run at once:**

| Pair | What they share |
|---|---|
| N with M, R, O, A | `diogenes-job-proto`; `pipeline/extract/`; the store's `job_flow/`; `collection/listing.rs` and `table.rs` |
| L with M | `hosting.rs` of the host and the realisers' `job/`: a job's end is matched there |
| L with R, D, E, F | `crates/diogenes-plan/src/<p>.rs`, the idiom crates, `plans/` |
| M with R | `pipeline/extract/`, `diogenes-job-proto` |
| O with A | `crates/diogenes-store/src/collection/` |
| B with M | `apps/archiver/core`, for the sweep's findings. B's part there is small: whoever is second waits |
| R with C, D to H | `plans/` with C, which changes `diogenes-ui-model` under the idiom crates; the plans with D to F; `src/prompt/` with G and H |
| S with H | `crates/diogenes-kde-toolkit` |
| P with D, E, F, I | `apps/archiver/definition`, `plans/`, the store |
| T with A, R, M, C, B | `crates/diogenes-store`, `crates/diogenes-ui-model`, `apps/archiver/{definition,core}` |
| M4.I with N, M, R | `pipeline/extract/selection.rs`, `diogenes-job-proto` |

If M3 must shrink: R can wait until just before M6.A, and then goes after G and H. L cannot, nor N, nor M; of M's surfaces GNOME's report can follow (0033 section 7).

## M4. Automation, D-Bus first

Why here: D-Bus can be verified in the sandbox, and once the app can be
driven through its own verbs, every later milestone is tested that way. The
headless session has a pointer (`linux-dev-environment.md` §12), but a click goes to a
place in a picture, and a verb says what it means.

**Run and look at:** from a second shell attached to the session: introspect
the designed interface on each platform; list the documents and the entries
of an open archive without the UI thread being involved; call `extract` with
arguments, get a handle to its job, and learn its result when the job ends. The
verb set is the same
on GNOME and KDE. The same verbs run from a command line. `plans/macos/`
holds the sdef and `plans/windows/` the automation table, reviewable as
diffs.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M4.A Store remote path** | `crates/diogenes-store/src/remote/` | 0003 D8; 0002 D7.5; 0011 D3, D4.2–D4.4; 0012 C7.3; 0013 C11; 0010 D3.4–D3.5; 0025 item 6; C14; 0029 items 3, 4, 8 (the store's side is built: M2.Q); 0030 item 3, "Who may wait"; 0029 Deferred 4 (a relative path in a script's `open`); 0040, on 0025 amendment 10 (`ENTRIES_ARE_SELECTED` gets a name that is true) and Deferred 3; 0033 "Consequences" (which entries were left out, from `job_account`; the numbers of the entries in `JobAccountPart` that this needs are also what "Show Items" needs, 0033 Deferred 1: M6.Q) | M2.G, M3.M; M4.K is done, and a script finds the typed error in `archive.error` (0052) | from another thread: a state-change request completes at once, a job verb on `JobEnded`; `wait` asserts it is off the UI thread; a bulk read through the publication causes no turn; a setting, an observable and the list of documents can be read (C14) | M |
| **M4.B Definition** | `apps/archiver/definition` | 0002 D2.3–D2.4, D10.4 (C9); 0006 D5.1; 0024 item 3 (`reading` on the open operation, a `Choice`), Deferred 2 (how a script names an `At`); 0031 item 4 (its description says that `preferred` may end in `ArchiveDisputed`); 0040 items 9 (`extract` and a name that is taken) and 11 (an unknown encoding on a disputed archive, in `rust-zip`); 0035 section 6 (the words for items and patterns); 0036 section 4 (`allow_many_folders`, `allow_full_disk`); 0037 item 4.6 (`own_headers` with its end); motions 28 and 29, ruled | M3.C, M4.I; motion 28 | the object model is declared; every operation is `Scripted` or `NotScripted` with a reason | S |
| **M4.I A selection by name** (before B) | `crates/diogenes-archive-model/src/predicate.rs`; `NothingMatched` in `crates/diogenes-job-proto`; `crates/diogenes-job-engine/src/pipeline/extract/`; `JobWorkEntries::Matching` in the store; the parsing in `apps/archiver/core`; `tools/fuzz` | 0035 sections 1 to 5 | M3.N, M3.R; M3.A for the folding | 0035 section 8's tests, section 7's table as whole jobs among them; `extract` of two files with a pattern that is in one and not in the other fails one item (0044 section 8); CI builds `tools/fuzz`, whose targets have already been broken once without anybody noticing (`d938731`); it does not run them (0032 item 18) | M |
| **M4.J One verb for documents and files** (before B; done on 2026-12-27: 0044, amendments 1 to 11, but for the clause about a pattern, which M4.I shows) | `crates/diogenes-ui-model` (`OperationTarget::DocumentOrFiles`, the two new problems); `crates/diogenes-store` (`OperationSubject`, `OperationThing`, `BadSubject`, the per-file walk); `apps/archiver/{definition,core}`; the KDE and macOS idiom crates where they match on `OperationTarget`; `plans/macos/` (an App Intent) | 0044 sections 1 to 4; it withdraws 0013 C10.4 | M3.T (the same declarations); not beside M3.A or M3.R (the same store files) | 0044 section 8: two archives in two folders, one of them open, each extracted beside itself, and no new document; a relative path and a missing file are their own items' failures; a pattern that is in one archive and not in the other fails one item; every refusal of section 3.1; "Extract To" with two files asks once; both new problems do not compile | M |
| **M4.K The end of a job without an archive in it** (done on 2026-12-27: `docs/milestones/m4/job-end.md`) | `crates/diogenes-job-model` (`JobEnd`, `JobOutcome`, `JobCommitReport` and what they name), `crates/diogenes-job-proto` (`ArchiveJobOutcome`, `ArchiveJobReport`, `ArchiveJobEnding`), `crates/diogenes-job-engine`, `crates/diogenes-job-host`, `crates/diogenes-job`, `crates/diogenes-store`, `apps/archiver/core`, `crates/diogenes-kde-gallery`, `tools/fuzz`; `xtask/src/layout/`; for its section 5 `DocumentKindDeclaration::contents` and `KdeNameTakenPlan::source` | 0052 | M3.I, M3.W; not beside anything that writes in the wire's types. **M5.A must not begin before it** | 0052 section 6: every end round-trips; the last line of `diogenes-job --events json-lines` has `own_headers`; `layout --check` holds the gallery to two names of `diogenes-job-proto`; the gallery ends a job as `Failed` and one as `WorkerDied`; `verify` on GNOME and KDE with no change in the words | L |
| **M4.C Automation emitters** (four, one per idiom crate) | `crates/diogenes-idiom-<p>/src/automation/` | 0001 D6.1; 0004 D5.5; 0005 D9; 0006 D4, D5.1–D5.2; 0012 C7.5 (which shell verbs may be operations); 0024 item 3 (the facts and the dispute can be read); 0029 section 8 and 0035 section 6 (the forms); 0044 Deferred 5 (a file that a sandbox grants by itself and that is not open: "beside" is to be refused with "Choose where to extract to"), or M9.E if that is first | M4.B; the interface ruling | D-Bus introspection XML (GNOME, KDE), sdef and `Info.plist` fragment, DISPID table and registry verbs, all under `plans/`; the verb set is equal on four platforms | M each |
| **M4.D KDE endpoint** | `crates/diogenes-realise-kde/src/automation/` | 0004 D5.5, Deferred 3; 0003 D8.3 | A, C | the run-and-look, on KDE; one bus name; a deferred reply for a job verb | L |
| **M4.E GNOME endpoint** | `crates/diogenes-realise-gnome/src/automation/` | 0010 D3, D7.2; 0003 D8; the interface ruling | A, C | the run-and-look, on GNOME; served on `GApplication`'s own connection, registered before the bus name is requested; a listing is paged; a query is answered while a test hook blocks the UI thread, and while another caller waits for a job; a second instance leaves no thread behind | M |
| **M4.F Command line** | as G6's ruling says | 0002 D2 (one subcommand per operation), D2.3; 0008 §3 (`Unattended`); 0012 C7.1–C7.2 (its origin); 0029 section 8 (exit statuses); 0030 item 3, "Who may wait"; 0035 "Consequences" (a status for `NothingMatched`) | A | the same verbs from a shell; omitting a `Required` parameter is an error that names it | M |
| **M4.G Verify through automation** | `xtask/src/verify/` | CLAUDE.md ("driven through its automation interface") | D, E | `xtask verify` opens and extracts by verb and asserts the results | M |
| **M4.H Desktop artifacts** | `crates/diogenes-idiom-{gnome,kde}/src/artifacts/`, staging rows in `xtask/src/stage/` | 0001 D6.1; 0009 D7.3; 0004 D1.4; 0012 C7.2 (a file association's command line states `FileManager`, or a double-click is treated as a script) | M1.P | on GNOME, with M1.B's and M3.D's, the files of 0010 D8 and no others; `.desktop`, D-Bus `.service` and metainfo are emitted, staged, and D-Bus activation starts the app in the session | M |

**Order.** K can come at any time after M3.W, and best before A. A, I and H start together; B follows I; C follows B; D, E and F follow A and C;
G is last.

## M5. Smart operations

Why here: each needs jobs (M2), settings and questions (M3), and is exposed
and tested as a verb (M4).

**Run and look at:** smart extract of two fixtures (one top-level folder; loose
files) lands where the written rule says, the reason is in the job's
diagnostics, and a caller's override changes it. Files are added to an open
archive, and a new archive is created from files, each committed by one
replace-rename. Activating an entry opens it in its default application.
Delete asks, or does not, as each plan says, and `--explain` shows why.
On GNOME a drag to Files extracts after the drop, a hover extracts nothing, and
a paste after "Copy" extracts on paste (0010 D5).

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M5.A Engine: add, delete, create** | `crates/diogenes-job-engine/src/mutate/`, the writer in `crates/diogenes-backend-rust-zip` | 0008 §4 (Add row), §5 (`WholeArchive`, G3); 0007 D3 (`begin_rewrite`, `carry_over`); 0014 Deferred 4 (the staged archive a failed replace leaves); 0010 Deferred 4; 0032 items 12, 13 (an archive that is a link to another disk; attributes and access lists); 0033 section 2 (`LessProtected`: "its old owner and permissions could not be kept"); 0036 "Consequences" (whether room is asked about) | M2.B, M2.E, M3.M, M4.K | a kill at any point leaves the original archive whole; output order is deterministic; unchanged entries are not re-encoded | L |
| **M5.B Smart extract** | `apps/archiver/core/src/smart_extract/`, a note in `docs/research/` | 0002 D2.1 (`Computed`); 0011 D2, D4 (`compute_param`); CLAUDE.md (heuristics overridable, reasoning written down); 0030 sections 4, 5, 7 and its amendments; 0029 Deferred 1; 0040 items 3, 5.3 and Deferred 1 (an app that begins a job at every end of one); 0041 "Consequences" (loose files make a folder in Dolphin, and "Extract Here" of ours leaves them loose); 0047 item 2 (`DocumentListed`, if it acts on a listing); motion 28, ruled; a settings row that chooses a folder, if this declares the first such setting: no realiser builds one yet, and each reports a plan that asks for it | M2.H; motion 28 | a pure function under table tests; an override parameter; the reason reaches the job's diagnostics | M |
| **M5.C Open in place** | `apps/archiver/core/src/open_entry/`, `crates/diogenes-store/src/document/` | 0008 §1.4; 0006 D1.2 (`Nested`); 0004 D1.5; 0040 item 10 (the store keeps a nested archive's name); 0011 Deferred 3 (its new effect and message are one seam change); 0034 Deferred 1 (a field by which such an extraction does not wait like one); 0029 "Consequences" (`NotOpen` for one that is closed at once); 0051 "Consequences" (its job carries the operation `open-entry`, or it is asked "Extract Anyway" in place of "Open Anyway") | M3.N, M3.L | an entry is extracted to a temporary place and launched; an archive inside an archive opens as a document; nothing temporary is shown as a place or left behind | M |
| **M5.D Definition** | `apps/archiver/definition`, `apps/archiver/idiom` | 0002 D2 (`Destructive`), D5 (`drag_out`, `drop_in`), D7; 0010 "Consequences" (0002), D7.3; 0040 item 8 ("Extract Here" under `SingleFileGrant` is off); motion 29, ruled; 0051 (each new operation that is a job answers `doubts`) | M3.C; motion 29 | add, delete, new archive, and the activation action now enabled; the operation `drag_out` performs places entries relative to the folder shown (G10), so `a/b/c.txt` dragged out of `a/b` is `c.txt`; an `Observable<bool>` derived from `DocumentReach` disables extracting beside the archive under `SingleFileGrant`; an archive that cannot be changed shows a notice that says so (0047 item 7) | M |
| **M5.E Idiom** (three packages, as before) | the idiom crates and plan modules | 0002 D7.2, D10.4 (C8), Deferred 6; GNOME: 0010 D5 | M5.D | every destructive action has a consequence node or `ProceedWithoutAsking` with its `Because` | M each |
| **M5.F GNOME realiser** | new modules of `crates/diogenes-realise-gnome/src/` | 0002 D5, D7; 0010 D5, D7.3 | A–E | the run-and-look, on GNOME; `cancel` after the drop cancels the job, and after `dnd-finished` is ignored; "Copy" extracts nothing until the paste; the formats offered are 0010 D5.2's and never the GType; transfers are deleted by age, never at quit; `DocumentReach` is reported when a document opens | L |
| **M5.G KDE realiser** | new modules of `crates/diogenes-realise-kde/src/` | 0004 D1.5, D5.5 (the drag-extract service name) | A–E | the run-and-look, on KDE | L |

**Order.** A–D start together; E follows D; F and G follow E.

## M6. More formats, platform backends

Why here: the chain, seal and hand-off exist since M1–M2 with one candidate;
adding candidates before the smart operations would have multiplied their
test matrix for no gain. The order inside is 0007 D8's.

**Run and look at:** a `.tar.gz`, a `.7z` and a `.rar` open in both windows;
each platform shows which backend opened the archive and why, and automation
returns the `BackendResolution`. A fixture that crashes a foreign backend
costs one strike, and the listing is re-requested without it. `diogenes-job
--probe-backends --events json-lines` reports every candidate.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M6.A `rust-tar`** | `crates/diogenes-backend-rust-tar` | 0007 D1, D3, D8; 0016 "Consequences"; 0037 item 8 (`AfterAllEntries`); 0036 items 2.3 and "Consequences" (it counts as it goes), Deferred 1; 0032 "Consequences" (a stream that fails halfway); 0035 item 5 (a rule that finds nothing is heard of at the end) | M2, M3.N, M3.R | `dup.tar` lists two entries; a `.tar.gz` session has no indexed reader | M |
| **M6.B `libarchive`** | `crates/diogenes-backend-libarchive` | 0007 D3 (explicit options, `zip:mac-ext` off), D4.8, D7; 0024 item 2.5, Deferred 3–4; 0031 item 5.4, "Consequences", Deferred 3 (it takes the place of `CarelessZipBackend` in `diogenes-job-engine`'s `tests/list.rs`, and the tests stay; whether the notice for `OpenedLeniently` is ever seen); 0037 (`NotCompared`); 0041 item 12 (the first password dialog in a running app may be this) | M2.A, M3.N | absent library → `BackendRefusal::Absent`; the per-backend expectations of the four disagreement fixtures hold; it refuses in-process; `compares_descriptions` is `false`, and `At` is refused; a `Disputed` zip never reaches it by the shipped rules; the corpus's `Malformed` files were run through it, and whether any opens is written down | L |
| **M6.C Health and probing** | `crates/diogenes-job-engine/src/probe/`, `crates/diogenes-job-host/src/ledger/`, `crates/diogenes-store/src/backend/` | 0007 D4.6–D4.7; 0012 C3 (probing walks the set's rows); 0014 item 1, Deferred 2; 0016 item 2; 0031 item 2.2, Deferred 1 (a strike while a dispute was being answered); 0040 item 6 (`BackendProbed` leaves the default arm) | B | a backend that writes what another cannot read fails its self-test; a worker death after `BackendAttempting` is a strike; the re-list is bounded and each retry is a diagnostic | M |
| **M6.D Hand-off** | `crates/diogenes-archive/src/resolve/` | 0007 D4.4; 0037 (it compares `entry_offset`); 0031 "Consequences" (a `Preferred` seal is allowed) | B | a hand-off proves one match per requested entry, or fails with both views | M |
| **M6.E `gnome-autoar`** | `crates/diogenes-backend-gnome-autoar` | 0007 D1, D3 (delegate), D4.5; 0016 item 3 | B | extract-all inside staging; it passes the escape corpus; the staged tree is vetted and reconciled; the terms are a diagnostic | M |
| **M6.F `kde-kio-archive`** | `crates/diogenes-backend-kde-kio-archive`; `core` units in `crates/diogenes-kde-qt6c-sys/wrappers.toml` | 0007 D7; 0004 D2.8; 0009 D4.3; 0012 C3 (where the feature lives) | M1.M | the KDE worker built with the feature loads no GUI library (closure check) | L |
| **M6.G Appliers** | where a ruling places them (unruled: 0007 "Amendments", provisional) | 0007 D6; 0008 A3; 0012 C3 (the set carries them, in fixed order); 0016 item 9 (never through a link), Deferred 2; 0032 item 19 (narrows the access, or gives what the entry says); 0033 section 2 (`LessProtected`); 0032 item 27 | M2.B, M3.M; 0016 Deferred 2 settled | the Unix applier is tested; a failure to propagate a security marker fails the entry | M |
| **M6.N Deflate64 in `rust-zip`** | `crates/diogenes-backend-rust-zip` | 0032 item 15; 0024 item 5 (the bound needs its own number for it) | M5.A | an entry of method 9 is extracted; the decoder is pure Rust; `tools/fuzz` has run on it. Before the Windows app ships, where no other backend is in the chain | S |
| **M6.O Password standing** (before B) | `crates/diogenes-job-engine` (the pipeline's asking and the standing of a password), `JobSpec::passwords`, `JobPromptQuestion::Password { last }` in `crates/diogenes-job-model`; the second message in the four `crates/diogenes-plan/src/<p>.rs`, the idiom crates and both realisers' `prompt/` | 0046 sections 2, 4, 5; it changes 0007 D3's signatures (`ArchiveOpenedEntry`, `ArchiveNextEntry`, `ArchiveSecrets::Passwords`) | M3.M (the account gains `WrongPasswordOrDamaged`), M3.R (the same files) | with the toy format, which gains a first look that wrong passwords can pass: 0046's tests (one damaged entry among many with the right password is `Damaged` and asks nothing again; the smallest entry damaged, the same; a single damaged entry is `DidNotFitOrDamaged`, and the same password again ends it) | M |
| **M6.P Decryption in `rust-zip`** (before B) | `crates/diogenes-backend-rust-zip`; the corpus and its generator; `tools/fuzz` | 0046 sections 1.1, 1.2, 3; 0024 item 5 (the shared-data bound counts the inner method of an AES entry) | M6.O | archives by Info-ZIP, libarchive, 7-Zip and WinZip are read, or it is written down which could not be had; the fuzz target `zip` has run on it; it type-checks for Windows and macOS; a locked link is `Unsupported`; **both desktops' password dialogs have been seen in the running app** (closes 0041 item 12 for the password). Before the Windows app ships. The licences of the new crates against EUPL-1.2, and Apple's export declaration, are M9's and the owner's | M |
| **M6.Q A document keeps its password** (before B) | `crates/diogenes-store` (a document's proven passwords, in memory until it closes) | 0046 section 6 items 1 to 4; 0033 Deferred 1, the prototype of "Show Items" (`FilterSpec::among`, a notice with "Show All"): the locked entries, extracted again with the password | M6.O; M4.A for "Show Items" | two extractions from one open document ask once; after closing it, again; no password in the journal, a snapshot, a setting, a log or a command line; whether "Show Items" takes fewer steps than the report and a search is written into 0033 | S |
| **M6.H `rust-7z`** | `crates/diogenes-backend-rust-7z` | 0007 D1, D3 | A | it passes the corpus before any rule lists it | M |
| **M6.I Names** | `crates/diogenes-archive-model/src/entry_path.rs`, `crates/diogenes-store/src/collection/` (re-decode) | 0007 D6, Deferred 5; 0014 item 3, Deferred 5 | M1.H | "Reopen names as…" re-decodes from stored bytes with no I/O | M |
| **M6.J The "why" surfaces** (definition; three idiom; two realisers) | new modules in each | 0007 "Consequences" (Frontends); 0007 A5, A7 | C | the run-and-look | M each |
| **M6.K Targets and research** | `xtask/src/check/`, `targets/`, `docs/research/archive-backends.md` | 0009 D5.4; 0007 A4 | — | `xtask check` fails on a candidate no target accounts for | S |
| **M6.L `macos-ditto`** | `crates/diogenes-backend-macos-ditto` | 0007 D1, D3 (delegate), D4 (the shipped macOS rule), D4.5, D7, Deferred 3; 0016 items 3, 6; 0036 item 2.4 (not started before our own backend has counted) | M2.C, M3.R | on the hosted macOS runner: extract-all and compress inside staging; a cancel ends the child; it passes the escape corpus; its output for the AppleDouble fixtures is recorded in `docs/research/macos.md` | M |
| **M6.M `windows-tar-exe`** | `crates/diogenes-backend-windows-tar-exe` | 0007 D1, D3 (delegate), D4.5, D7; 0012 Deferred 4 (is a pid enough); 0016 items 3, 6; 0036 item 2.4 | M2.C, M3.R | on the hosted Windows runner: extract-all of a `.7z` and a `.rar` inside staging; the program is found by its full path in `System32`; a cancel ends the child; it passes the escape corpus | M |

**Order.** A, B, F, I, K, L and M start together; C, D, E follow B; H follows A; J
follows C.

## M7. Performance at 10⁶ entries

Why here and not earlier: the contract was shaped for this from M0 and its
budgets are tests from M1 (the scale test; the adapters' first numbers). This
milestone runs the deferred experiments on the real thing, with every backend
present, and applies the remedies the rulings name.

**Run and look at:** a generated 10⁶-entry zip opened in both windows: time
to first rows, one scroll repaint, select all, and a sort with half the rows
selected, each measured, written to `docs/research/` and asserted against
0004 D5.2's budgets and 0003's. Extraction of 500 000 small files and of one
50 GB file, measured.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M7.A Fixtures** | `tests/perf/` | 0008 Deferred 4; 0003 D2.5 | — | generators for the 10⁶-entry zip, 500 000 small files, one sparse 50 GB entry | S |
| **M7.B GNOME collection** | `crates/diogenes-realise-gnome/src/collection/` | 0003 D6.8; 0010 D4.4–D4.5, Deferred 3 | A | scroll position and focus across a sort, measured and screenshotted before and after; an AT-SPI event log around a sort says what a screen reader is told; what Orca says of a row, of which its log had the name alone (M3.X), is found out. **Before it:** motion 53, the order in which a screen reader hears KDE's columns, which waits for somebody who listens | M |
| **M7.C KDE collection** | `crates/diogenes-realise-kde/src/collection/` | 0003 Deferred 4; 0003 A12; 0004 D4 (shaped entry only on a measurement), D5.2; 0047, amendment 9 (the filter while rows arrive) | A | `layoutChanged` with 5 × 10⁵ selected rows measured; the clear, permute, re-apply remedy measured if over 100 ms; in a release build, how long the UI thread is held when "12" is typed while a million rows arrive (264 ms in a debug build), and one of the two remedies if that is over the budget | M |
| **M7.D Store** | `crates/diogenes-store/src/collection/` | 0003 Deferred 1, 6; 0003 A5 | A | a prefix search that is not O(n), or a recorded reason it cannot be; prefix-column memory measured | M |
| **M7.E Engine** | `crates/diogenes-job-engine/src/plan/`, `docs/research/` | 0008 Deferred 3–4; 0032 items 8, 9 (several large entries at once; writers behind a slow decoder); 0034 Deferred 2, 3 (two writers on a disk that seeks; a dead share); 0036 Deferred 3; 0037 Deferred 1, 2; 0034 no. 10 (thirty comparisons on a share, and a listing beside them); motion 47, what a job says that makes no progress: the measurements here say how often a stall is told, and so whether 5 s is the time to say it | A | the §4 defaults measured on the storage the sandbox has; single-entry latency against the 150 ms threshold | M |

All concurrent after A.

## M8. The macOS and Windows realisers

Gated on the spikes, not on M7. **The spikes W0–W5 and S1–S3 reported on 2026-12-25, and what they changed changes no plan, so these packages can start.** They run beside M2–M7, because they own crates nobody else
writes. Until then both platforms are present as plans: every milestone above
keeps `MACOS_PLAN` and `WINDOWS_PLAN` conformant (0002 D10.4 is checked for
all four platforms), so the review surface for them grows from M1. What the spikes changed is in the
"Spike results" of 0005 and 0006, which each package here reads with its sections.

**Run and look at, Windows:** tier 1 in the sandbox: the cross-built exe
under Wine with classic chrome lists a zip. Tier 2 on the hosted runner:
`cargo xtask verify windows-x86_64` asserts the UI Automation tree against
`WINDOWS_PLAN` and uploads screenshots in light, dark and high contrast
(0005 D10). **macOS:** on the hosted runner, a screenshot and an
accessibility dump of the window listing a zip, against `MACOS_PLAN`; then
S1's checks repeated on the real app (0006 Deferred 2).

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M8.Win-a Bindings and staging** | `crates/diogenes-winui-sys`, `xtask/src/{stage_winappsdk,windows_identity}/` | 0005 D7, D8; 0005 A2 | spike W0 | bindings committed; the class list is checked-in data; the runtime stages on any host | M |
| **M8.Win-b Frame and loop** | `crates/diogenes-realise-windows/src/frame/`, `theme.rs`, `apps/archiver/windows` | 0005 D2, D3, D6.4; 0003 D9 | spikes W0, W1 | tier 1: a frame with accelerators and the waker, under Wine | L |
| **M8.Win-c Collection** | `…/src/collection/` | 0005 D4; 0003 A7–A8 | Win-b; spike W2; M8.Both-a | tier 1: 10⁶ synthetic rows; every row of 0005 D4's table exercised. **0056 Deferred 1, on the hosted runner:** whether the header takes the focus, and what arrows, Enter and the Menu key do there (`SetFocus`, `HDM_SETFOCUSEDITEM`, then keys, with `HDN_ITEMKEYDOWN` and `LVN_COLUMNCLICK` logged); if they come, the header is a stop of Tab and F6, by an amendment to 0056. What is kept of the columns is written as `KeptColumns` (0056 section 4) | L |
| **M8.Win-d Classic chrome** | `…/src/classic/` | 0005 D1.4, D5.1–D5.2 | Win-b | tier 1: the plan's `classic_menu_bar` as an `HMENU`; nothing imported from `diogenes-winui-sys` | M |
| **M8.Win-e Islands** | `…/src/islands/` | 0005 D1–D3, D5.2, D6.1–D6.3, D7; 0021 Deferred 1 (the spike of tabs in our frame); 0024 item 3 (the `InfoBar`'s `ActionButton`; the notice); 0031 item 3.2 (both sentences of the notice); 0030 section 4 (what is refused, in a prompt frame); 0028 item 4 and Deferred 4 (a key that was meant for something else); 0036 section 4 with the words of 0051 (`{go_on}`, `about`; also in the question before quitting); motion 32, ruled | Win-a, Win-b; M8.Both-c; motion 32; spike W4 | tier 2: command bar, context flyout, prompt frame; each `AutomationId` is a wire id; the spike has a verdict: a `TabView` above the native list, Ctrl+Tab and Ctrl+W from every band, tear-out and back. If it works, Windows' housing row becomes tabs | L |
| **M8.Win-f Shell and jobs** | `…/src/shell/` | 0005 D6.5–D6.6, D8.2; 0008 §6; 0012 C8; 0027 items 3–6 (`ProgressFrame` is required; the reason that holds up a shutdown); 0033 section 5 (row and report); 0034 item 6 (why a job waits); 0041 item 13 | Win-c; spikes W3, W5; M8.Both-b | tier 2: taskbar progress, pickers, the identity probe; drag-out read back by a test target; the last frame closed during a job leaves the `ProgressFrame`, and the app ends with the job | M |
| **M8.Win-g Automation and shell extension** | `crates/diogenes-automation-com`, `crates/diogenes-shellext-windows` | 0005 D8–D9, "Consequences" (Automation); 0009 D12.1; 0012 C7.2, C7.5 (shell verbs state `FileManager`); 0029 section 8; 0035 section 6; 0030 item 3, "Who may wait" | M4.C | the server works under classic chrome in tier 1; tier 2 drives the app through it | L |
| **M8.Win-h Tier-2 driver** | `xtask/src/verify/windows/`, the runner workflow | 0005 D10; 0005 A3 | Win-e | the UI Automation tree is compared with `WINDOWS_PLAN`; leaked COM objects fail the run | M |
| **M8.Mac-a Window without a document** | `crates/diogenes-realise-macos/src/` (app, window controller, menus, toolbar, waker, sink), `apps/archiver/macos` | 0006 D2.1, D4 (class registration), D7; 0001 D4, D4.6 | spike S1; M8.Both-c, M8.Both-e | on the runner: the window, menu bar and toolbar as `MACOS_PLAN` says | L |
| **M8.Mac-b Collection** | `…/src/collection/` | 0003 D9 (macOS column), Deferred 2 | Mac-a; M8.Both-a | on the runner: 10⁶ synthetic rows in an `NSTableView`; data-source calls counted. **0056 Deferred 2:** sort by size, close, open another document, and log each `sortDescriptorsDidChange`: whether the sort that AppKit restores can be told from a click. If not, macOS writes `KeptColumns` itself, under the same name | L |
| **M8.Mac-c Document shell** | `…/src/document/` | 0006 D2–D4; 0021 item 2 (`tabbingMode`); 0024 item 3 (the alert's second button; the notice); 0031 item 3.2 (both sentences) | Mac-a; spike S1 | the checks of 0006 Deferred 2 on the real app; a test greps the class block for a `&self` receiver; Merge All Windows was run on two archives | L |
| **M8.Mac-d Prompts and jobs** | `…/src/{prompt,job}/` | 0006 D4 (rows 2, 7); 0008 §6; 0012 C8 (cancellation arrives on any queue); 0027 items 3–6 and Deferred 3 (`ProgressWindow` is required; Quit asks; the waker runs in the modal-panel mode too); 0039, **beginning with the spike of its item 7** (eight rows, on the runner); 0030 section 4 with its amendment 15; 0028 item 4; 0033 section 5; 0034 item 6; 0036 section 4 with the words of 0051 (`{go_on}`, `about`; also in the question before quitting); 0041 item 9 (Return is taken from "Replace"); motion 31, ruled | Mac-a, Mac-g, M8.Both-b; motion 31 | sheets on the window; `NSProgress`; quitting with a job running asks once, "Stop and Quit" ends the app when the job has cleaned up, and Cancel changes nothing; whether a script's quit can be told from a person's is written down | M |
| **M8.Mac-g Questions without a window, planned** (before Mac-d; done on 2026-12-27 with M3.F: 0039, amendment 2) | `crates/diogenes-plan/src/macos.rs`, `crates/diogenes-idiom-macos`, `plans/macos/` | 0039 item 6 (`MacosJobQuestionsPlan::without_window`, `macos.job.question-is-a-window`, what C12 and C16 gain). The part about refusals is built (0030 amendment 15) | M2.K; not beside M3.L, M3.R or M3.F | the plan is conformant, and C12 fails for a question that arrives with the keyboard; `docs/research/macos.md` §9.3 says what the plan does | S |
| **M8.Mac-e AppleScript** | `…/src/scripting/` | 0006 D5; 0029 section 8 and Deferred 2 (a spike of `partial result`); 0035 section 6 (`matching`) | spike S2; M4.C | `osascript` reads the object model and runs one job verb | L |
| **M8.Mac-f App Intents** | `…/swift/`, `…/src/intents_abi.rs`, `apps/archiver/macos/build.rs` | 0006 D6; 0006 A1–A3, A5 | spike S3; M4.C | the action appears in Shortcuts and a run returns files; where it is absent, the hole is printed and compiled in | M |
| **M8.Both-a When a thing shows, as data** (before Mac-b and Win-c; **done on 2026-12-27**: `docs/milestones/m8/when-a-thing-shows.md`; 0054, amendments 1 to 10. The two choose what is shown while the rows for the last letter are still to come, amendment 7) | `crates/diogenes-ui-model/src/circumstance.rs`, `crates/diogenes-plan/src/job_line.rs`, the four plan modules and idiom crates, `plans/`; two functions of `crates/diogenes-store`; `job/` and the pages of an empty list in both realisers; the tables in `xtask/src/verify/` | 0054 | M3.X to M3.AA (the same plans). **M8.Mac-b and M8.Win-c must not begin before it** | 0054 section 9: a table test in the store; a test of each plan's order against the lines of before; looked at on GNOME and KDE: a paused job that makes folders, one that is done and cleans up, and a search that finds nothing in a listing that was stopped; `verify` goes red if a step is taken out of a copy of a plan | M |
| **M8.Both-b An end that nobody has read, written down** (before Mac-d and Win-f; not built) | `crates/diogenes-job-model/src/untold.rs`, `crates/diogenes-job-host/src/untold.rs`; the store's effects, messages and `job_view.rs`; `apps/archiver/core` (`untold_ends_into`); `untold_ends` and `ended_earlier` in the plans and idiom crates, `plans/`; both realisers for GNOME and KDE; `xtask/src/verify/` | 0053 sections 2 to 7 | M3.AA, which builds its "Now"; best after M4.K, whose types it names. **M8.Mac-d and M8.Win-f must not begin before it** | 0053 section 8, "Done when", on GNOME with lasting notifications and without, and on KDE: among them, two files left out with the window closed, `quit`, status 0, and the next first window says it; the same after `SIGKILL`; a state directory that cannot be written to keeps the window | M |
| **M8.Both-c The rows of facts on macOS and Windows, planned** (before Mac-a and Win-e; not built) | `crates/diogenes-plan/src/{macos,windows}.rs`, `crates/diogenes-idiom-{macos,windows}`, `plans/{macos,windows}/` | 0025, amendments 38 and 41, for these two: `Inspector`, `FactGrid`, `DetailsPane` and `FactRows` have no rows, so a realiser would have to read the definition and choose the capitals | M3.F; not beside M8.Both-a | each has its rows with their labels; `undeclared` and C12 hold them, with a test that breaks a plan | S |
| **M8.Both-d Names in the order of Finder and Explorer, compared** (with Mac-b and Win-c; not built) | the 78 names as a file, a small program for each host, the workflow `other hosts`, `docs/research/order-of-names.md` | 0048 Deferred 2 and "Consequences" (M8); `order-of-names.md`, "What a comparison would take" | the hosted runners | the names are checked in, and the figures of `order-of-names.md` are made again with them; the pairs that stand the other way round under `localizedStandardCompare:`, `StrCmpLogicalW` and `LCMapStringEx`'s key are listed; the citations of the two rules follow | S |
| **M8.Both-e A manual for "Help" to point to** (before Mac-a; not built) | the manual's first text and its place, which are the owner's to say; one address in `AppIdentity`; what each platform does with it and without it, in the four plans | 0019 D10: Help points at one manual, the vocabulary can say where, and the manual exists first. Until then macOS' "Diogenes Help" and KDE's Handbook on F1 lead nowhere | the owner's word on where it lies | on KDE F1 opens it; where there is no address no plan offers Help | S |

**Order.** Windows: Win-a and Win-b first; Win-c, Win-d and Win-e after Win-b;
Win-f after Win-c; Win-g when M4.C exists; Win-h after Win-e. macOS: Mac-a
first; Mac-b, Mac-c and Mac-d after it, and Mac-g before Mac-d at any time; Mac-e and Mac-f when M4.C exists. The
two platforms are independent of each other, but for the packages called Both: a and c one after the other, a before Mac-b and Win-c, b before Mac-d and Win-f, c and e before Mac-a, c before Win-e.

## M9. Packaging and the cross-compilation matrix

Pulled forward where needed (staging in M1, the closure check in M2); the rest
is last because a deliverable is only worth packaging once it does something,
and because its evidence must be `Ran`, not `Claimed` (0009 D10).

**Run and look at:** `docs/build-matrix.md` generated by `cargo xtask matrix
--write`, with a `Ran` record for each cell someone watched. A GNOME Flatpak
built offline and launched under `headless-run`. The Nix package, and an
install tree for KDE. The Windows directory cross-built from Linux and
launched on the hosted runner. The macOS bundle built natively on the runner,
and cross-built from Linux with its holes printed. About shows each binary's
`BuildProvenance`.

| Package | Owns | Implements | Needs | Done when | Size |
|---|---|---|---|---|---|
| **M9.A Build model** | `crates/diogenes-build-model`, `targets/` | 0009 D5, D6; 0010 D7.1, D7.4 (the GNOME Flatpak target); 0023 item 5 | M1.P; the litigation 0023 asks for (what a build host is) | the seven targets of D5.1 are checked in; a snapshot test pins `resolve_build` for every host and target; a networked step outside `FetchInputs` fails a test | L |
| **M9.B Buildkit** | `crates/diogenes-buildkit` | 0009 D2, D3, D5.5, D7.4 | A | every failed probe prints probe, looked for, reason, remedy; `sdk fetch --write-pin` | L |
| **M9.C Commands** | `xtask/src/{build,package,doctor,explain,matrix}/` | 0009 D6.1–D6.5, D7, D8 | A, B | a required capability that is a hole fails before anything compiles; `matrix --check` is in `xtask check` | L |
| **M9.D Provenance** | the product binaries' `build.rs`; one module in `archiver-core` | 0009 D7.5; 0004 A4 | C | About and the log show how each binary was built; a bare `cargo build` says "host build, inputs unpinned" | M |
| **M9.E Flatpak** | `packaging/flatpak/` | 0009 D9, D9.1, Deferred 1–2; 0007 A4; 0010 D7, Deferred 1, 2, 4; 0032 item 14 (whether the portal removes what a killed worker left); 0033 Deferred 2; 0044 Deferred 5 (a granted file that is not open), if M4.C has not done it | C | the GNOME manifest has 0010 D7.2's permissions and no more, and the app is correct with `--filesystem=host` revoked; drag, paste and the sibling-file commit are run from inside it; built offline; launched under `headless-run`; the manifest says it is not a Flathub manifest; `gnome-flatpak-*` lists `gnome-autoar` under `absent_by_decision` | L |
| **M9.F Nix package and install tree** | `nix/package.nix`, the install-directory table and its test | 0009 D9, D9.3, Deferred 8 | C | `nix build` output runs; directory names equal ECM's `KDEInstallDirs6` defaults | M |
| **M9.G Windows deliverable** | Windows rows of the product table; the runner workflow | 0005 D8; 0009 D9, D10 | M8 (Windows), C | cross-built from Linux, launched on the runner, recorded `Ran` | M |
| **M9.H macOS bundle** | macOS rows; signing steps; `check-platform-sources` | 0006 D6.1, D6.4; 0009 D9, D12.1 | M8 (macOS), C | native on the runner with `--require shortcuts`; cross-built from Linux with every hole printed | L |

**Order.** A, then B, then C; D–H together after C.

## Provisional choices this plan makes

Where the rulings leave a gap that would block M0 or M1.

| Gap | Choice in use | Blocks |
|---|---|---|
| The store's job logic cannot sit under `src/job.rs` (0012 E4) | a module `job_flow` | M2.G |
| KDE: holding up a logout while a job runs (0027 Deferred 1) | nothing is promised; the job is aborted and cleaned up. Settled by a real Plasma session | nothing; a recorded limitation |
| GNOME: whether notifications last from inside a Flatpak (0027 Deferred 2) | assumed to, with a diagnostic. Settled by the first Flatpak | M9.E |
| macOS: a script's quit against a person's, and against a logout (0027 Deferred 3) | every quit is `Attended`. Settled on the hosted runner | M8.Mac-d |
| Windows: what Exit does with a job running (0027 Deferred 4) | it closes every frame, and the job goes on. The owner's word, or a first-party app seen to do otherwise, settles it | M8.Win-f |
| C14: how a script on GNOME reads settings, observables and the document list | one store turn, asked for through `StoreInbox` | M4.A, M4.E |
| G10: the job data has no field for the folder entries are placed relative to | a "Seam change" by the first package that needs it. (A staging file needed none: `JobStagingPlan::sibling_files`) | M5.D |
| G2, G3, G4, G5 | as `ARCHITECTURE.md` lists them | M0 |
| G9: 0008 §1.3 builds both hosts "in the first milestone" | M1 uses `InProcessJobHost` alone and says so in `JobEvent::Hosted`; the worker host is M2.A | M1.I |
| The M1 collection | declared `Flat`; `Hierarchical` with a `LocationPart` since M3.C (0002 D5.3) | M1.A |
| `CollectionPart::activation` is not optional | the activation action is declared and disabled until M5 | M1.A |
| `xtask verify` operates no dialog | it checks that the file dialog appears, and opens the fixture through the program's argument (`Intent::OpenRequested`). By hand both dialogs were answered with `tools/headless/pointer.py` | nothing |
| How a person is told that something happened (0015 Deferred 1) | undecided; no question or notice is declared in its place. Candidate for a motion | the operation `test`, which no package here has yet |
| How the value of an extended attribute gets out of a backend and into a writer (0016 Deferred 2) | it does not; the applier says so. Needs a short ruling | M6.G |
| How somebody outside asks to have an archive extracted that is not open (0040 "Referred", 1) | ruled by 0044 and built by M4.J: `extract` takes files too | – |
| What a definition may say of a default without the app's code, and an operation's bare verb (0040 "Referred", 2) | ruled by 0042 and built by M3.T | – |
| What gives way when a window on GNOME is narrow (0041 "Referred", 1) | nothing: the name's column is squeezed until it cannot be read. Motion 30 | M3.D |
| Whether macOS' alert for a taken name must have "Cancel" or "Stop" (0041 "Referred", 2) | "Replace", "Keep Both", "Skip"; Escape leaves the question. Motion 31 | M8.Mac-d |
| "Cancel" or "Stop" for a running extraction on Windows (0041 "Referred", 3) | "Cancel". Motion 32 | M8.Win-e |
| Whether a taken name can be answered by the files' dates (KDE's "Overwrite older files") | no; KDE's dialog is given no times, so it does not offer it, and Ark gives it none either. Motion 33 | M3.E, M4.B |
| Who reads the encrypted entries of a zip | ruled by 0046: `rust-zip` reads ZipCrypto and WinZip AES on every platform; packages M6.O, M6.P and M6.Q. Strong encryption and encrypted directories stay refused by name. Delegates are passed over unless the archive is known to have no locked entries | M6 |
| Parameters that depend on another (0015 Deferred 2; 0042 section 9). Absent ones are declared since 0042 | not declared: a combination that is not supported is refused, and the refusal names both | M5.D |
| Whether folders come first until somebody says otherwise, as each platform has it, and names on GNOME stand as in Files (0048 section 6: the owner is asked) | folders not first, and our own order, everywhere. What each needs is built or planned either way | one line each, once they have answered |
| The shape of the designed D-Bus interface; the command line's crate (G6) | undecided; needs rulings before M4.C–F. The first must say how a caller gets a job handle, since ordinary D-Bus callers give up after 25 s, and must page entry listings (0010 "Consequences") | M4 |

## Risks to the plan

1. **A seam is wrong.** Everything after M0 leans on types copied from
   rulings nobody has compiled together. M0's packages each build a toy
   client to find this early; after M0, a seam changes only by a "Seam
   change" commit.
2. **The seam reconciliation has met one operation.** 0013 ruled C9–C13 from a
   sketch with toy types. They hold for `open` in M1; the first operation that writes, asks and can fail in part is
   `extract`, so M2.G and M2.H are where friction shows.
3. **GNOME's drag, paste and focus behaviour was seen under sway only.** Mutter
   or the portal may differ; then the plan says `NotOffered` for what fails, and
   only the GNOME crates are affected (0010 Deferred 1–2).
4. **The KDE binding rests on one upstream maintainer** (0004 "What the losing side got right"). M1 has shown that it carries a
   window, and M2 that it carries tabs, a job's dialogs and `KJob`; settings (M3.H) need more of it. Its size is no trigger any more, and a fault is (0038).
5. **No automatic check makes a gesture.** A pointer can click in the headless session on both desktops since 2026-12-26
   (`tools/headless/pointer.py`), and the first hour of it found a sort that no test had (`docs/research/gnome.md` §8.5). `verify` and
   CI use only the store's intents and the free D-Bus action surface, so what lies between a click and its intent is seen when somebody
   looks. Keys can be pressed too (`tools/headless/keyboard.py`), and `verify` does so
   in a few runs since M2: those found what two packages had each called done. A drag was not tried.
6. **Two platforms are planned by agents who cannot run them.** Their plans
   are kept conformant from M1, but conformance is not correctness, and nobody has seen
   either plan as a window. The spikes showed that the means work, not that the plans are right.
7. **`plans/` and `Cargo.lock` are merge hot spots** with many agents
   pushing to one branch. The rule is to regenerate; if stale or conflicted
   plans become a routine cause of broken commits, 0001's own "Revisit if"
   applies.
8. **What is verified is not what is shipped** on Linux until M9: the dev
   shell is newer than the Flatpak runtimes and contains `gnome-autoar`,
   which the GNOME runtime lacks (0009 "Why").
9. **"Done" was said too early.** The fourteen packages of M2 each reported done, with tests, and three second readers then found some thirty faults, most of them where two packages meet
   (`docs/milestones/m2/README.md`). M3 has more seams. A second reader for each area belongs in the plan of a milestone, before its closing.
10. **The experiment's own measure can fail quietly.** `layout --report`
    exists from M0; if the shared fraction falls milestone over milestone,
    that is the result, and it should be said (0009 "Revisit if").
