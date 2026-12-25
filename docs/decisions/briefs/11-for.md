# Brief 11 — FOR the proposition (the seam between the store library and the app's `update`)

**Summary.** The rulings already force the app's behaviour to reach the store *erased*
(realisers hold a non-generic `StoreHandle`; no `diogenes-*` crate may name an `archiver-*`
type), so the only free variable is how *wide* the erased interface is; the proposition
picks the narrowest one that works: one named trait object, called only from inside the
library's `update`. Sharpened to four methods, each traced to a ruling that already demands
the crossing, it keeps 0002 D7.2's flow in one place tested once, keeps 0003 D2's
"by API, not by rule" intact across the join because the app is handed a *scope* and never
`&mut` store state, and keeps 0001 A4's exhaustive match exactly where it was ruled to be.
Its costs are runtime-checked argument extraction at the typed edge, app state the type
system cannot see from library code, and purity of the app's half held by lint and test
rather than by construction; each is smaller than what any alternative pays.

Evidence: a throwaway program,
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m11for/seam.rs` (rustc 1.97.0 `-O`,
4-vCPU sandbox, single run; the directory may not survive), compiles the join sketched
below: object safety, the split borrow, the `Any` upcast, the metering decorator.

## 1. What I changed in the proposition, and why

1. **Four crossings, not one.** The motion says "the app implements the handler for each
   operation". A handler alone cannot satisfy rulings already made: 0002 D2.1 has `update`
   *compute* a `ParamDefault::Computed` value before anyone is asked; 0001 D1.1 puts
   enablement behind `Observable<bool>` keys whose behaviour "lives in `update`", while
   0003 D6.1 has the library apply `SelectionEdited` verbatim, so the app must be asked
   to re-derive; and a job's end means something only the app knows (`ARCHITECTURE.md`,
   "The life of one gesture", step 10: a `List` job after an operation that changed the
   archive). So: `perform`, `compute_param`, `notice`,
   `derive_observables`.
2. **Effects leave through a scope, not a returned `Vec`.** The app must correlate a job it
   starts with that job's end, and the library must record the job summary and the reply
   slot (0003 D8.2). `scope.start_job(request) -> JobId` does all three; the effects still
   come out of `update` as 0003 D1.2's `Vec<Effect>`.
3. **`perform` returns an `OperationOutcome`**, so that completing a `ReplySlot` (at once,
   or on `JobEnded`) is library code written once, and a refusal is a value with a message
   (CLAUDE.md: errors are a feature).
4. **The word `update` is disambiguated; no ruling is changed.** 0003 D1.2's `update` is
   the library function. "The app's `update`" of 0001 A4 and 0009 D4 is
   `impl StoreApplication for ArchiverApplication` in `archiver-core`. I flag this as the
   one place the rulings use one word for two things.

## 2. The principle

`StoreHandle::dispatch` is library code held by four realisers. It must end up running app
code. Dependency rule 4 (0009 D4.4) says it cannot name that code; 0001 D2.2 says it is
"**not generic over the app's enum**". Therefore there *is* an erased call from store to
app under every alternative that respects the rulings. "The app owns `update`" needs the
store to hold a `Box<dyn FnMut(&mut …, StoreInput, …)>`: a one-method trait object with no
name and the widest possible contract. A function table is a hand-written vtable. A
generic `Store<A>` moves the erasure outward into each realiser (§6). The proposition is
the version that *names* the erased thing, makes it narrow, and puts it where a Linux
`cargo test` exercises it for all four platforms.

Narrow matters for a reason specific to this project: 0003's safety argument is that the
reducer "is kept away from document-sized data by the API and not by a rule". An app that
owns `update` holds `&mut` over everything the library owns and that sentence stops being
true at the join. An app behind a scope cannot make an O(n) call because there is none
to make.

## 3. The signatures

```rust
// crates/diogenes-store/src/application.rs
//
// Every type here is #[derive(Debug)]; omitted for width.

/// The application, as the store sees it: the half of `update` no library can write.
/// Called only from inside `update` (0003 D1.2), on the UI thread, inside UPDATE_BUDGET.
/// No I/O, no toolkit, no threads, no clock: the rules of `update` are the rules here.
pub trait StoreApplication: Any + Debug {
    /// 0002 D7.2's "the app's operation handler". Everything has been gathered, the
    /// consequence accepted, the arguments checked against the `OperationDeclaration`.
    /// The implementation's first statement is the exhaustive match of 0001 A4.
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome;

    /// 0002 D2.1: a `ParamDefault::Computed` value (smart extract's destination).
    /// Asked before `Gather` is raised (it becomes the prompt's `initial` value, which the
    /// person may change) and for an automation call that omitted the argument.
    /// `None` is a refusal the library words, naming operation and parameter.
    fn compute_param(&self, request: ComputedParamRequest<'_>, view: &StoreView<'_>) -> Option<ParamValue>;

    /// Something happened whose *generic* part the library has already applied, and whose
    /// meaning is the app's. Exhaustive on purpose: a notice the library adds does not
    /// compile in any app until that app says what it does with it.
    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>);

    /// Re-state the app's declared observables from current state. `&self`: derived, never
    /// stored. Called once at the end of an `update` that changed anything readable here.
    fn derive_observables(&self, view: &StoreView<'_>, out: &mut ObservableWriter<'_>);
}

impl dyn StoreApplication {
    /// For hand-written parts in the composition root (0001 D5), the only code allowed to
    /// know the concrete type. Trait upcasting to `dyn Any`: stable since Rust 1.86 [R1].
    pub fn downcast_ref<T: StoreApplication>(&self) -> Option<&T>;
}

pub struct OperationCall<'a> {
    pub operation: OperationId,              // erased (0001 D2.2)
    pub document:  Option<DocumentId>,
    pub arguments: &'a OperationArguments,   // typed getters keyed by ParamId; Entries is a SelectionRef
    pub origin:    OperationOrigin,          // Person { action: ActionId } | Automation
}
pub enum OperationOutcome {
    Completed,                               // state changed now; a remote caller is answered now
    AwaitsJob(JobId),                        // the answer is this job's end (0003 D8.2)
    Refused(OperationRefusal),               // what, to what, what can be done
}
pub enum StoreNotice<'a> {
    DocumentOpened  { document: DocumentId, origin: OpenOrigin },   // C7's "one app function"
    DocumentClosing { document: DocumentId },
    DocumentFile    { document: DocumentId, event: &'a DocumentFileEvent },   // 0003 A2
    JobEnded        { job: JobId, end: &'a JobEnd },
    QuestionChosen  { question: QuestionId, choice: ChoiceId },     // a `Declared` prompt answered
}

/// Read-only. Exposes exactly what 0003 D2 lets a reducer see.
pub struct StoreView<'a> { /* &GenericState, &'static AppDefinition */ }
impl StoreView<'_> {
    pub fn get<T: Copy>(&self, key: Observable<T>) -> T;
    pub fn documents(&self) -> impl Iterator<Item = DocumentId> + '_;     // bounded by gestures (D2.1)
    pub fn snapshot(&self, collection: CollectionId, document: DocumentId) -> Option<&CollectionSnapshot>;  // no O(n) method (D5)
    pub fn selection_summary(&self, collection: CollectionId, document: DocumentId) -> SelectionSummary;    // D2.4
    pub fn session_facts(&self, document: DocumentId) -> Option<&ArchiveSessionFacts>;                      // 0003 A14
}

/// What the app may *cause*. It can start a generic transition; it cannot skip one.
pub struct StoreUpdateScope<'a> { /* &mut GenericState, &mut Vec<Effect>, &mut ChangeSet */ }
impl StoreUpdateScope<'_> {
    pub fn view(&self) -> StoreView<'_>;
    pub fn start_job(&mut self, request: JobRequest) -> JobId;       // pushes Effect::StartJob, records the summary
    pub fn command_job(&mut self, job: JobId, command: JobCommand);
    pub fn open_document(&mut self, location: DocumentLocation, origin: OpenOrigin) -> OpenDisposition;
    pub fn close_document(&mut self, document: DocumentId);
    pub fn ask(&mut self, question: QuestionId, arguments: PhraseArguments) -> PromptId;
}

// crates/diogenes-store/src/state.rs
pub struct AppState { generic: GenericState, application: Box<dyn StoreApplication> }

/// 0003 D1.2, verbatim.
pub fn update(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect>;
```

**Where state lives.** The library owns everything 0003 D2.1 lists (observable storage,
prompts, job summaries, sort and filter specs, expansion, selection, `Arc`s to snapshots,
reply slots). The app owns what those things *mean* to it, in ordinary fields of its own
struct: which job is a preview, which archive needs re-listing. `AppState: Debug` prints
both halves.

`JobId` is "random" (0008 §3). In `update` it is drawn from a seeded source held in
`GenericState`, so tests are deterministic. `JobRequest` has no ruled shape (G3); its
constructors below are invented.

## 4. Worked example: "Extract To…"

```rust
// apps/archiver/core/src/application.rs
#[derive(Debug, Default)]
pub struct ArchiverApplication { awaiting: BTreeMap<JobId, ArchiverJobPurpose> }

impl StoreApplication for ArchiverApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        let Some(operation) = ArchiverOperation::from_id(call.operation) else {
            return OperationOutcome::Refused(OperationRefusal::undeclared(call.operation));
        };
        match operation {                    // E0004 when an operation is added (0001 A4)
            ArchiverOperation::Extract => OperationOutcome::AwaitsJob(scope.start_job(JobRequest::extract(
                call.document,
                call.arguments.entries(ArchiverParam::Entries.id()),
                call.arguments.directory(ArchiverParam::Destination.id()),
                call.origin.prompt_route(),  // Person => Interactive, Automation => Unattended (0008)
            ))),
            ArchiverOperation::Delete => { /* §5 */ }
            /* … */
        }
    }
    /* … */
}
```

What differs by platform happens entirely *before* the join, in realisers executing plans:

| | How the gesture arrives | How `Gather` is put | Where the job shows | A script |
|---|---|---|---|---|
| KDE | `QAction::triggered` → `dispatch(ActionInvoked)` (0004 D5.1) | the dialog `KdePlan` names | `KdeJobView` in KIO's tracker | D-Bus thread → `StoreInbox::request` (0003 D8.2) |
| GNOME | the action the plan names (G1 is unruled) | the dialog `GnomePlan` names | where the plan says | D-Bus → `StoreInbox::request` |
| macOS | a menu item, validated by `validateMenuItem(_:)` → `StoreHandle::read` (0003 D7.1) | the panel `MacosPlan` names | where the plan says | `MacosScriptCommand` on the main thread → `StoreHandle`, `suspendExecution` (0006 D5.3) |
| Windows | accelerator from the plan's `HACCEL`, or the command island (0005) | the dialog `WindowsPlan` names | where the plan says | `IDispatch` local server (0005 D9) |

What crosses the join is the same on all four: after `PromptAnswered(Gathered)`, one
`perform(OperationCall { operation: OperationId("extract"), origin: Person { .. }, .. })`.
For the script, `OperationRequested` skips `Gather` and `Consequence` (0002 D7.5), the
library checks the arguments, and the same `perform` runs with `origin: Automation`. The
library, not the app, parks the `ReplySlot` under the `JobId` in `AwaitsJob` and completes
it on `JobEnded`. Under "the app owns `update`", that parking is the app's to remember,
once per app.

## 5. Worked example: "Delete", then smart extract

`Delete` is `Destructive`, the action does not ask, and its availability follows the
selection.

1. The person drags a selection. The library applies each `SelectionEdited` (0003 D6.1)
   and calls `derive_observables`; the app writes
   `out.set(CAN_DELETE, view.selection_summary(..).rows > 0 && facts.is_writable())`.
   `ObservableWriter::set` marks the `ChangeSet` only if the value changed. KDE, GNOME and
   Windows are *told* through `StoreTurn::changed` (`QAction::setEnabled`,
   `g_simple_action_set_enabled`, `IsEnabled`); macOS *asks* in `validateMenuItem(_:)`
   (0003 D7.1). The app wrote one line and knows none of this.
2. `ActionInvoked`. Library: no `Gather`; `Destructive` and a person, so
   `PromptQuestion::Consequence`. A plan that says `ProceedWithoutAsking { because }` has
   its realiser answer `Proceed` and show nothing; the others ask in their own dialog
   (0002 D7.2). `Dismissed` ends it (0002 D7.3) without the app ever being called: the
   least-destructive rule cannot be forgotten by an app.
3. `Proceed` → `perform(Delete)`: the app starts the job and remembers why:
   `self.awaiting.insert(job, ArchiverJobPurpose::Relist { document })`.
4. `Message::JobEnded`. Library: update the job summary, complete any reply slot, then
   `notice(StoreNotice::JobEnded { job, end })`. The app removes its entry and, if the job
   completed, calls `scope.start_job(JobRequest::list(document))`. The batches then flow
   through the library's generic path (0003 D7.4) to each platform's collection adapter.

**Smart extract** is the `Computed` crossing. Before raising `Gather` for "Extract Here",
the library calls `compute_param`; the app answers from `view.snapshot(..).child_count(None)`
(one top-level entry: extract beside the archive; otherwise into a folder named for it),
which is O(1) by 0003 D5. On every platform the value is only the dialog's *initial* value;
a script that passes a destination overrides it (CLAUDE.md: a default, not a ceiling).

## 6. The objections

**"A generic `Store<A>` keeps app state typed and avoids dynamic dispatch."**
(a) With typed ids it is what 0001 D2.2 forbids. (b) For state only, the parameter must
travel through `StoreHandle<A>`, `ChangeSink` and every realiser type, and no realiser can
read it: rule 4 stops them naming an app type. (c) It does not survive the toolkits.
Realisers keep the handle inside toolkit subclasses; objc2's `define_class!`, which 0006
rules for `MacosDocument` and `MacosScriptCommand`, says "The macro does not support
generic types" [O1]; a GObject subclass has one `const NAME`, which "must be unique in the
whole process" [G1], and 0003 D9 requires a custom `GListModel`. So the handle is erased
at the realiser boundary anyway: four times, in the crates that differ most, two of which
the agents cannot run. (For GNOME this is my inference from the registration mechanism; I
found no statement that generic subclasses are rejected.) (d) Dispatch cost: the toy
`update` in my experiment, with two calls through the trait object, an effect `Vec` and a
job id, took 35 ns; `UPDATE_BUDGET` is 2 ms.

**"Let the app own `update`; nothing inverted, nothing the library can forget."**
0002 D7.2's words are "library code in the store … then call the app's operation handler",
"identical on four platforms and … tested once". The KDE gallery (0004 D7) is a second
app: under app-owned `update` it is a second copy of the ordering. The store's required
scale test (0003 D2.5) would exercise an `update` no app runs. The fear that the library
forgets a case is real, and answered structurally: `StoreNotice` is exhaustive, so the
library *adding* a case is a compile error in every app; an app *needing* a case is a
"Seam change:" commit adding a variant, which is the roadmap's rule for seams.

**"A table of pure function pointers is inspectable data."** A function pointer's only
inspectable property is its address. Handlers need state (the `awaiting` map), so each
entry takes `&mut dyn Any` and downcasts: a vtable without a name. And a table keyed by id
is checked by a run-time lookup or a const assertion, not by E0004 as 0001 A4 rules. An
"enum of effect recipes" would have to express smart extract, which 0002 D2.1 calls "app
logic, not vocabulary". What the table rightly wants, testing without building an
application, is already true: `ArchiverApplication::default()` is plain data.

## 7. Testing without a toolkit

- **Library, alone.** `diogenes_store::testing::RecordingApplication` records every call.
  M1.F's "done when" ("`ActionInvoked` → `Gather` → answered → the app handler is called;
  dismissed → nothing happens") needs a stand-in app inside a crate that may not depend on
  `archiver-*`; a trait is what makes that stand-in one small struct.
- **App, unit.** `ArchiverApplication::perform` against `testing::StoreFixture`, which
  builds a scope over synthetic snapshots (M0.3b's `testing` module); assert on the
  outcome, `fixture.effects()`, and `downcast_ref` for the app's own fields.
- **App, session.** `testing::StoreSession::new(&ARCHIVER, Box::new(ArchiverApplication::default()))`
  with a fake waker and recording executor: the same `update` every platform runs.

## 8. The budget across the join

1. **One timer, in one place.** The app is called only inside `update`, which the store
   already times on every input (0003 D2.5). An over-budget app handler is an over-budget
   `update`; nothing new can escape.
2. **Attribution by decorator.** The store wraps the application in a
   `MeteredApplication` (itself a `StoreApplication`; verified to compile), so the ruled
   diagnostic can add "of which 3.1 ms in the application's `perform`
   (`OperationId("extract")`)". `update` itself still reads no clock, so tests that call
   it directly stay deterministic. Measured overhead: about 65 ns per metered `perform`.
3. **By API.** `StoreView` and `StoreUpdateScope` expose no `EntryTable` and no iterator
   over entries; a selection is a `SelectionRef` the app can only pass on.
4. **The scale test is parameterised.** `testing::run_scale_session(definition, application)`
   is 0003 D2.5's scripted session; the store runs it with `RecordingApplication`, and
   `archiver-core` must run it with the real application (add to M1.J's "done when").
5. `archiver-core`'s application module carries the store's clippy deny-list (0003 D2.6).

## 9. Costs, plainly

- **Arguments are checked at run time at the typed edge.** `call.arguments.directory(id)`
  can be asked for the wrong type. The library validates every call against its
  `ParamDeclaration`s first, so a mismatch is a bug in the app's getter, caught by the
  first session test; it is still not a compile error. This is 0001 D2.2's price, already
  paid.
- **App state is opaque to library code.** Deliberate (rule 4), but hand-written parts
  must `downcast_ref`, and equality of whole states in tests is by `Debug` or by the app's
  own accessors.
- **The app's half is pure by lint and test, not by type.** `&mut self` could hide a
  clock. So could a free function.
- **Inversion.** The app cannot reorder generic transitions. That is the point of 0002
  D7.2, and it will sometimes chafe; the remedy is a seam change, in the open.

## 10. Names, and when to revisit

`StoreApplication` stands: it reads "the application, as the store sees it", beside
`StoreInput`, `StoreTurn`, `StoreHandle`. The app's is `ArchiverApplication`. New:
`StoreUpdateScope`, `StoreView`, `StoreNotice`, `OperationCall`, `OperationOutcome`,
`OperationRefusal`, `ComputedParamRequest`, `ObservableWriter`. I would also ask the judge
to consider respelling 0003's `AppState` as `StoreState`, since it is declared in the
store and holds the app as one field; that is an amendment and I do not assume it.

Revisit if: the trait needs a fifth method (variants of `StoreNotice` are expected to
grow; methods are not); two apps `downcast_ref` for the same fact (it should be an
observable); or the metering shows time lost *in the join itself* rather than in either
half.

## Sources

- [R1] Rust 1.86.0 release notes, "Trait upcasting": "Trait upcasting may be especially
  useful with the `Any` trait, as it allows upcasting your trait object to `dyn Any`".
  <https://blog.rust-lang.org/2025/04/03/Rust-1.86.0/> (fetched 2026-12-25).
- [O1] objc2 0.6.5, `define_class!`: "The macro does not support generic types."
  <https://docs.rs/objc2/latest/objc2/macro.define_class.html> (fetched 2026-12-25; also
  recorded in `docs/research/macos.md` §2.2).
- [G1] glib 0.22.11, `ObjectSubclass::NAME`: "`GObject` type name. This must be unique in
  the whole process."
  <https://docs.rs/glib/latest/glib/subclass/types/trait.ObjectSubclass.html> (fetched
  2026-12-25).
- Rulings quoted: 0001 D1.1, D2.2, A4; 0002 D2.1, D7.2, D7.3, D7.5; 0003 D1.2, D2, D5,
  D6.1, D7.1, D7.4, D8.2, D9, A2, A14; 0004 D5.1, D7; 0005 D9; 0006 D5.3; 0008 §3; 0009 D4.4;
  `ARCHITECTURE.md` C6, C7; `docs/roadmap.md` M0.3b, M1.F, M1.J.
- Verified by experiment: `seam.rs` as above. Output: the join compiles and runs;
  35.4 ns per toy `update` through the trait object, 101.1 ns behind the metering
  decorator (two `Instant::now` calls per `perform`).
