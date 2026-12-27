# Decision 0011: The library's `update` calls the application through one trait, over state the app can see

## Status

Decided 2026-12-25; litigated.
Motion: `motions/11-store-application-seam.md`. Briefs: `briefs/11-for.md`, `briefs/11-against.md`.
Outcome: **synthesis**. The *for* side wins the direction of control and the method set: the
library's `update` is on top and calls the application through one trait, at four named
crossings. The *against* side wins where the application's state lives (a typed value beside
the store's, erased only inside the running `Store`), how app behaviour is tested (plain
values through `update`, no fake and no downcast), and the names `StoreState` and
`AppState<_>`.

This resolves `ARCHITECTURE.md` C6. It is numbered after its motion; there is no Decision
0010 yet (Motion 10, the GNOME frontend, is unruled). Motion 12 (C1–C5, C7, C8) was unruled
when this was written; D4's `OpenResolved` is written to survive either outcome of C7.

## Decision

### D1. There is one function named `update`, and it is the library's

```rust
// crates/diogenes-store/src/state.rs

/// The library's half of what `update` may mutate: documents, each collection's specs and
/// snapshot `Arc`s, selections, expansion, prompts, pending invocations, job summaries,
/// observable storage, parked reply slots (0003 D2.1). Fields are private. Only `update`
/// changes it, in tests too: a test reaches a state by feeding inputs.
#[derive(Debug)]
pub struct StoreState { /* … */ }

impl StoreState {
    pub fn new(definition: &'static AppDefinition, instance: StoreInstanceNonce) -> StoreState;
    pub fn view(&self) -> StoreView<'_>;
}

/// Tells this process's `JobId`s from another instance's (0008 §3: "unique across app
/// instances"). Random in a composition root; fixed in a test, so `update` is deterministic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreInstanceNonce(pub u64);

/// 0003 D1.2's `AppState`, given a body: everything `update` may mutate, the two halves
/// side by side. `A` is the application's own type wherever the app or a test holds the
/// value, and is erased (the default) wherever the library does.
#[derive(Debug)]
pub struct AppState<A: ?Sized = dyn StoreApplication> {
    pub store: StoreState,
    pub application: A,
}

/// 0003 D1.2, verbatim, and public. Not generic: `&mut AppState<ArchiverApplication>`
/// unsizes to `&mut AppState` at the call site.
/// No I/O, no toolkit, no threads, no clock. A plain function to test.
pub fn update(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect>;
```

"The app's `update`" in 0001 A4, 0003 A15 and 0009 D4 is `impl StoreApplication for
ArchiverApplication` in `archiver-core`: the application's half of `update`. Nothing in an
app crate is named `update`.

### D2. The trait

```rust
// crates/diogenes-store/src/application.rs

/// The application as the store sees it: the half of `update` no library can write.
/// Each method is the behaviour of something the definition declares and cannot contain
/// (0001 D1.1: "no closures, no function pointers, no trait objects").
///
/// Called only from inside `update`, on the store's thread, inside `UPDATE_BUDGET`.
/// The rules of `update` are the rules here: no I/O, no toolkit, no threads, no clock.
/// `Send` keeps 0003's door open ("move the writer off the UI thread").
pub trait StoreApplication: Any + Debug + Send {
    /// An `OperationDeclaration`'s behaviour: 0002 D7.2's "the app's operation handler".
    /// Everything was gathered, any consequence accepted, every declared parameter is
    /// present with its declared type. The first statement is 0001 A4's exhaustive match
    /// on the app's operation enum.
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome;

    /// A `ParamDefault::Computed`'s behaviour (0002 D2.1; smart extract's destination).
    /// A heuristic: what it returns is a default a person or a script can replace.
    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal>;

    /// An input arrived whose generic part the library has already applied and whose
    /// meaning is the app's. Matched without a wildcard: a variant the library adds does
    /// not compile in any app until that app says what it does with it.
    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>);

    /// The app's `ObservableDeclaration`s, restated from current state. `&self`: derived,
    /// never stored, so no fact has two copies to keep in step.
    fn derive_observables(&self, out: &mut ObservableWriter<'_>);
}
```

No method has a default body. The method set changes only when 0002's vocabulary gains a new
kind of declared thing whose behaviour the definition cannot hold; new *moments* are
`StoreNotice` variants.

### D3. What crosses

Every type below is `Debug`; all live in `crates/diogenes-store/src/application.rs`.

```rust
pub struct OperationCall<'a> {
    pub operation: OperationId,                 // erased (0001 D2.2)
    pub document: Option<DocumentId>,
    pub arguments: &'a OperationArguments,
    pub origin: OperationOrigin,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperationOrigin { Person { action: ActionId }, Automation }
impl OperationOrigin { pub fn prompt_route(self) -> JobPromptRoute; }   // Person => Interactive, Automation => Unattended

/// A newtype over `Vec<(ParamId, ParamValue)>` (the form 0002 D7 already uses).
pub struct OperationArguments(/* … */);
impl OperationArguments {
    pub fn get(&self, param: ParamId) -> Option<&ParamValue>;
    /// Typed getters, one per `ParamType`. A wrong ask is an app bug the library's own
    /// validation cannot cause; it is still a refusal (`BadArgument`), never a panic.
    pub fn directory(&self, param: ParamId) -> Result<&Path, OperationRefusal>;
    pub fn entries(&self, param: ParamId) -> Result<&SelectionRef, OperationRefusal>;
    /* … flag, choice, number, text, files, new_file, secret */
}

#[derive(PartialEq, Eq)]
pub enum OperationOutcome {
    /// State changed in this call. A remote caller is answered now.
    Completed,
    /// The answer is this job's end (0003 D8.2). The library parks the reply; the app does not.
    AwaitsJob(JobId),
    Refused(OperationRefusal),
}

#[derive(Clone, PartialEq, Eq)]
pub struct OperationRefusal {
    pub operation: OperationId,
    pub reason: OperationRefusalReason,
    /// What happened, to what, what can be done. English until 0002 Deferred 3 is ruled.
    pub message: String,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperationRefusalReason {
    Undeclared,                          // the id names nothing the definition declares
    BadArgument { param: ParamId },      // missing, unknown or mistyped
    NoComputedValue { param: ParamId },  // `compute_param` could not answer
    NotNow,                              // the app's state does not allow it
}

pub struct ComputedParamRequest<'a> {
    pub operation: OperationId,
    pub param: ParamId,
    pub document: Option<DocumentId>,
    pub known: &'a OperationArguments,    // every value bound before this one
    pub origin: OperationOrigin,          // Person: the value seeds a dialog; Automation: it is used
}

pub enum StoreNotice<'a> {
    /// `Intent::OpenRequested` was resolved. C7's "one app function" is what this arm calls.
    OpenResolved    { location: &'a DocumentLocation, origin: OpenOrigin, resolution: OpenResolution },
    /// `CloseRequested`/`QuitRequested`: delivered while the document's state is still readable.
    DocumentClosing { document: DocumentId },
    DocumentFile    { document: DocumentId, event: &'a DocumentFileEvent },      // 0003 A2
    JobEnded        { job: JobId, end: &'a JobEnd },
    /// A `Declared` prompt was answered. `Dismissed` arrives as the question's `if_dismissed`.
    QuestionChosen  { prompt: PromptId, question: QuestionId, choice: ChoiceId },
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OpenResolution { pub disposition: OpenDisposition, pub document: Option<DocumentId> }
```

A remote caller's `PendingOutcome::wait` (shape unruled, G3) returns
`Result<OperationCompletion, OperationRefusal>`, with
`enum OperationCompletion { Done, JobEnded(JobEnd) }`.

### D4. When each crossing happens

This is 0002 D7.2's flow with the crossings placed. It is library code, written once.

1. **`Intent::ActionInvoked`, for `ActionEffect::Performs`.**
   a. An unknown id, or an action whose `enabled` key reads false, is dropped with a
      diagnostic. Nothing is computed or asked.
   b. Bind in declaration order: `Fixed`; `CurrentSelection` (a `SelectionRef`, O(1));
      `Default` and the defaults of asked parameters from `Fixed`/`FromSetting`. Then, in
      declaration order, **`compute_param`** for each parameter still without a value whose
      default is `Computed`. `Ok` for an asked parameter goes into `Gather::initial`
      (0002 D7 names `initial` without saying what fills it: it is each asked parameter's
      default, `Computed` included); `Ok` otherwise is the argument. `Err` for an asked
      parameter means no initial value and a diagnostic; `Err` otherwise ends the invocation
      as that refusal.
   c. If the action `asks()`: raise `Gather` and stop. `Gathered` continues; `Dismissed`
      drops the pending invocation and the application is not called.
   d. If the operation is `Destructive`: raise `Consequence` and stop. `Proceed` continues;
      `Dismissed` drops it and the application is not called (0002 D7.3).
   e. **`perform`**, `origin: Person { action }`.
2. **`Intent::OperationRequested`** (0002 D7.5). Validate against the declaration: an unknown
   operation, an unknown or mistyped parameter, or a missing `Required` one is
   `Refused(BadArgument)` without calling the application. Fill defaults, `compute_param`
   included (`Err` is the refusal). **`perform`**, `origin: Automation`.
3. **After `perform`.** `Completed`: complete the `ReplySlot`, if any. `AwaitsJob(job)`: park
   it under `job`. `Refused`: complete it with the refusal and write the refusal to the
   diagnostic log. The library shows a person nothing for a refusal (Deferred 1).
4. **`Message::JobEnded`.** Update the job summary; **`notice(JobEnded)`**; then complete a
   reply parked under that job, so a caller that is answered finds the app's reaction applied.
5. **`PromptAnswered` on a `Declared` prompt**: **`notice(QuestionChosen)`**.
   **`OpenRequested`**: resolve (existing document, or create one, or neither, by the
   disposition), then **`notice(OpenResolved)`**. **`CloseRequested`, `QuitRequested`**:
   **`notice(DocumentClosing)`** per document, then drop its state.
   **`Message::DocumentFile`**: **`notice(DocumentFile)`**.
6. **Everything else is the library's alone**: sort, filter, selection, expansion, location,
   job events and progress, job prompts and commands, derived snapshots, `Presents`,
   `Toggles`, `RoleDefined`.
7. **Last, on every `update` without exception: `derive_observables`, exactly once.**
   `ObservableWriter::set` marks the `ChangeSet` only when a value differs.

Two rules hold the shape:

- **The application is called only from inside `update`,** and at most: any number of
  `compute_param`, one `perform`, any number of `notice`, one `derive_observables`.
- **No scope method calls the application.** A notice reports what an *input* did; what the
  application causes through its scope is not reported back to it. (`scope.open_document`
  returns the `OpenResolution`; the app's `perform` arm for an "open" verb and its
  `OpenResolved` arm call the same app function.)

### D5. What the application may read and cause

```rust
/// Read-only, `Copy`. Exactly what 0003 D2 lets a reducer see.
#[derive(Clone, Copy)]
pub struct StoreView<'a> { /* &'a StoreState */ }
impl<'a> StoreView<'a> {
    pub fn definition(&self) -> &'static AppDefinition;
    pub fn get<T: ObservableValue>(&self, key: Observable<T>) -> T;
    pub fn documents(&self) -> impl Iterator<Item = DocumentId> + 'a;        // bounded by gestures
    pub fn location(&self, document: DocumentId) -> Option<&'a DocumentLocation>;
    pub fn snapshot(&self, document: DocumentId, collection: CollectionId) -> Option<&'a CollectionSnapshot>;
    pub fn selection(&self, document: DocumentId, collection: CollectionId) -> Option<SelectionRef>;
    pub fn selection_summary(&self, document: DocumentId, collection: CollectionId) -> SelectionSummary;
    pub fn session_facts(&self, document: DocumentId) -> Option<&'a ArchiveSessionFacts>;   // 0003 A14
    pub fn job(&self, job: JobId) -> Option<&'a JobSummary>;
    pub fn prompts(&self) -> impl Iterator<Item = (PromptId, &'a PromptQuestion)> + 'a;
}

/// What the application may cause. It can start a generic transition; it cannot skip one.
/// No public constructor: a scope exists only inside `update`.
pub struct StoreUpdateScope<'a> { /* &mut StoreState, &mut Vec<Effect>, &mut ChangeSet */ }
impl StoreUpdateScope<'_> {
    pub fn view(&self) -> StoreView<'_>;
    /// Assigns the id (nonce in the high 64 bits, a counter in the low), records the job
    /// summary, pushes `Effect::StartJob`. The app never invents a `JobId`.
    pub fn start_job(&mut self, work: JobWork) -> JobId;
    pub fn command_job(&mut self, job: JobId, command: JobCommand);
    pub fn open_document(&mut self, location: DocumentLocation, origin: OpenOrigin) -> OpenResolution;
    pub fn close_document(&mut self, document: DocumentId);
    pub fn ask(&mut self, question: QuestionId, arguments: PhraseArguments, about: Option<DocumentId>) -> PromptId;
    pub fn withdraw(&mut self, prompt: PromptId);
}

/// One handle that reads and writes, so the view is of the state being written.
pub struct ObservableWriter<'a> { /* &mut StoreState, &mut ChangeSet */ }
impl ObservableWriter<'_> {
    pub fn view(&self) -> StoreView<'_>;
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T);
}
```

1. **No method on these three types is O(document)**, returns an `EntryTable`, or iterates
   entries (0003 D2.3). The listed methods are the floor; adding a read is additive.
   `JobSummary` and `ObservableValue` name things 0003 describes without a shape (G3); M0
   gives them the smallest one.
2. There is **no `push(Effect)`** and **no `set` on the scope**. Each `Effect` variant an app
   may cause has exactly one scope method (so the library records what it must);
   `Effect::Derive` has none. Observables are written only in `derive_observables`.
3. An observable named by any `ActionEffect::Toggles` is library-stored: the library flips
   it, the app reads it. `ObservableWriter::set` on one writes a diagnostic and changes
   nothing. Every other declared observable is the app's to derive.
4. `JobRequest` (G3, provisional) is `pub struct JobRequest { pub id: JobId, pub work: JobWork }`;
   `JobWork` is what the app states (kind, document, `SelectionRef`s, destination,
   `prompts: JobPromptRoute`). A job started `Interactive` inside a `perform` whose origin is
   `Automation` is started `Unattended` and a diagnostic records the correction (0002 D2.3).

### D6. The running store

`Store`, `StoreHandle`, `StoreInbox`, `ChangeSink` and every realiser signature stay
non-generic. The store's constructor takes the pair, `Store::new<A: StoreApplication>(state:
AppState<A>, /* executor, waker, tuning: 0003 */)`, and keeps it as `Box<AppState>`; that
constructor and `AppState<A>` are the only places the application's type appears in library
signatures. It derives observables once before the first turn.

```rust
impl Store {
    /// The one sanctioned downcast, for hand-written parts in a composition root (0001 D5),
    /// the only code besides the app and its tests that may know the concrete type.
    pub fn application<T: StoreApplication>(&self) -> Option<&T>;
}
```

### D7. Testing without a toolkit

1. **App behaviour is tested through `update`**, the function every platform runs:

   ```rust
   let mut state = AppState { store: StoreState::new(&ARCHIVER, StoreInstanceNonce(0)),
                              application: ArchiverApplication::default() };
   let effects = update(&mut state, input, &mut changed);
   // assert on `effects`, on `state.application.<field>`, on `state.store.view()`.
   ```

   No `Store`, waker, executor, fake or downcast. `StoreUpdateScope` cannot be built outside
   the store crate, so a single trait method cannot be tested out of the order `update` gives
   it. `diogenes_store::testing` builds *inputs* (synthetic `DerivedSnapshot`s of any size,
   job events), never states.
2. **The library's flow** is tested the same way over
   `AppState<testing::RecordingApplication>`, whose `calls:
   Vec<testing::RecordedApplicationCall>` (`PartialEq`) is compared as a value. M1.F's "the
   app handler is called; dismissed → nothing happens" is an `assert_eq!` on it.
3. **Turns, wakes and re-entry** are tested with a `Store`, a fake waker and a recording
   executor (M0.3b), with either application.
4. `diogenes-kde-gallery` implements `StoreApplication` itself: the second implementor.

### D8. The budget across the join

1. **One timer.** The application runs only inside `update`, which the `Store` already times
   on every input (0003 D2.5). There is no second budget and nothing to enforce "across".
2. **Attribution.** `Store::new` wraps the application in a private `MeteredApplication<A>`
   (itself a `StoreApplication`; `Store::application` sees through it). The over-budget
   diagnostic gains "of which N ms in the application's `perform` (`OperationId("…")`)" or
   the method and id concerned. `update` reads no clock; a test that calls it directly has
   no meter.
3. **By API** (D5.1): there is no O(n) call to make from an application either.
4. **The scale test takes the application as a parameter**:
   `testing::run_scale_session(definition, application, tuning)` is 0003 D2.5's scripted
   10⁶-entry session. `diogenes-store` runs it with `RecordingApplication`; `archiver-core`
   runs it with `ArchiverApplication` in `cargo test`, and fails the same way.
5. `apps/archiver/core/src/application.rs` begins
   `#![deny(clippy::disallowed_methods, clippy::disallowed_types)]`, and
   `apps/archiver/core/clippy.toml` is a copy of `crates/diogenes-store/clippy.toml`, which
   `cargo xtask layout --check` compares. The crate's effect wiring is outside that module.

### D9. Names

Final: `StoreApplication`, `StoreState`, `AppState<A>`, `StoreInstanceNonce`, `StoreView`,
`StoreUpdateScope`, `ObservableWriter`, `StoreNotice`, `OpenResolution`, `OperationCall`,
`OperationArguments`, `OperationOrigin`, `OperationOutcome`, `OperationCompletion`,
`OperationRefusal`, `OperationRefusalReason`, `ComputedParamRequest`, `JobWork`; in
`testing`, `RecordingApplication`, `RecordedApplicationCall`, `run_scale_session`. The app's
type is `ArchiverApplication`, in `apps/archiver/core/src/application.rs`. The *for* brief's
`GenericState` is `StoreState`; the *against* brief's `S`/`app` are `A`/`application`.

## Why

**The principle.** The definition is data that declares things whose behaviour it may not
contain (0001 D1.1). The library reads that data and drives everything it implies: asking,
confirming, validating a script's arguments, answering a remote caller. What is left is one
behaviour per kind of declared hole: an operation, a computed default, a question, the
observables, and the app's reaction to an input the library has finished with. The
application's obligations are those holes and nothing else, so the join should be shaped like
them. Three of the holes are questions with typed answers (`perform` → an outcome,
`compute_param` → a value, `derive_observables` → the values); a call is a question with a
typed answer. The fourth has no answer, and there the crossing *is* data: `StoreNotice`, an
enum matched without a wildcard. The ruling uses a call where an answer is wanted and a value
where none is, which is the distinction both briefs were circling.

**Why the library is on top.** Both sides agree the generic flow is library code tested once,
that ids are erased at the join, and that `Store` and the realisers stay non-generic; the
*against* brief concedes that with the app on top "an app that forgets to call `advance` is an
app in which nothing generic happens". What decides it is what the app would have to carry
under that design: the `ReplySlot` (*against* hands it to the app inside
`StoreOperationAsker::Automation`, so answering a script at a job's end is each operation's
duty), a continuation token for every mid-flow question (`StoreComputedParamsDue::resume`,
which its own author calls less simple than a callback), and a loop over an
`Option<StoreDue>` that cannot express an input with two consequences (a quit that closes
three documents). Each is library work moved into every app. 0002 D7.2 and 0003 A4 also say,
in so many words, that library code "then call[s] the app's operation handler"; the
*against* brief asks for that sentence to be amended, and nothing it showed requires it.

**Why the state is visible anyway.** The *against* brief's best argument was not about
control. It was that `Box<dyn StoreApplication>` inside `AppState` makes the one function
0003 calls "a plain function to test" return into state a test can read only by downcasting.
That does not follow from having a trait. `AppState<A: ?Sized = dyn StoreApplication>` keeps
0003 D1.2's signature to the letter, costs one unsizing coercion at the call, and gives a
test `state.application.entries_outside` with its real type. With that, the *against* brief's
scenario A (Ark's open, edit, update) is one `perform` arm and three `notice` arms over the
same visible enum it proposed, fed the same four inputs (run; see below).

**Why tests go through `update` only.** The *for* brief offered a `StoreFixture` for calling
one method against a hand-built scope. That tests a hook outside the function that orders the
hooks, which is exactly what the *against* brief warned about. A scope with no public
constructor makes "called only from inside `update`" a fact about the API rather than a rule.

**Why not a table, and not `Store<A>`.** Neither brief champions them. A table keyed by id
trades E0004 for a lookup (0001 A4 rules E0004). A generic store puts a parameter in every
realiser signature for one crate's benefit, and `define_class!` "does not support generic
types", so macOS would erase it again at once.

## What was checked

All on 2026-12-25, in the 4-vCPU Linux sandbox, rustc 1.97.0.

- **Both briefs' experiments recompiled and ran** (`rustc --edition 2024 -O`): *for* printed
  32.3 ns per toy `update`, 92.1 ns behind its metering decorator (the brief says 35.4 and
  101.1; same order). *Against*: all assertions pass.
- **This ruling's shapes** (verified by experiment:
  `/tmp/claude-0/s/696068242576/scratchpad/litigation/m11judge/join.rs`; the directory may
  not survive). `AppState<A: ?Sized = dyn StoreApplication>` with `#[derive(Debug)]`; a
  non-generic `update(&mut AppState, …)` called with `&mut AppState<ArchiverApplication>`;
  `Box<AppState<MeteredApplication<A>>>` unsizing to `Box<AppState>` inside a non-generic
  `Store`; `Store::application::<T>()` through the meter by trait upcasting;
  `out.set(KEY, out.view().selected_rows() > 0)` through one `ObservableWriter`; the
  `Send` supertrait; the *against* brief's scenarios A, B and C driven through `update` with
  typed app state; the library flow asserted on a `RecordingApplication`. Compiles without
  warnings; every assertion passes. Adding a `StoreNotice` variant fails the app with E0004;
  building a scope outside its module fails with E0451.
- **Trait upcasting** to `dyn Any` is stable since Rust 1.86: "the ability to upcast trait
  objects … may be especially useful with the `Any` trait".
  <https://blog.rust-lang.org/2025/04/03/Rust-1.86.0/>
- **objc2 0.6.5 `define_class!`**: "The macro does not support generic types."
  <https://docs.rs/objc2/latest/objc2/macro.define_class.html>. **glib 0.22.11
  `ObjectSubclass::NAME`**: "This must be unique in the whole process"; the page does not
  say generic subclasses are rejected, as the *for* brief itself notes.
  <https://docs.rs/glib/latest/glib/subclass/types/trait.ObjectSubclass.html>
- **Ark `part/part.cpp` at `b13fe146`** (*against*, confirmed in full): the watcher is added
  only `if (isArchiveWritable())`; the timer is single-shot, 200 ms; the question is "The
  file <filename>%1</filename> was modified. Do you want to update the archive?" with
  *Update* and *Ignore*; `slotShowExtractionDialog` calls `setExtractToSubfolder`,
  `setSubfolder(detectSubfolder())` and `setCurrentUrl` before `show()`.
  <https://invent.kde.org/utilities/ark/-/blob/b13fe146d0e3d8bf9a884d0b533c5c830362d7a4/part/part.cpp>
- **Crux `App::update`** is as quoted: `fn update(&self, event: Self::Event, model: &mut
  Self::Model) -> Command<Self::Effect, Self::Event>`.
  <https://github.com/redbadger/crux/blob/c2be878a60422c57cb2e1691cd8f651a2ffdd58d/crux_core/src/lib.rs>
- **Windows file dialog**: "After that, the dialog will open in the last folder a user opened
  or the last folder they used to save an item." The same page says of forcing a folder with
  `SetFolder`: "we do not recommended doing this … `SetDefaultFolder` is the better method."
  <https://learn.microsoft.com/windows/win32/shell/common-file-dialog>
- **Clippy configuration** is found from `CARGO_MANIFEST_DIR` upward, so D8.5's copy beside
  `archiver-core` is what that crate reads.
  <https://doc.rust-lang.org/clippy/configuration.html>
- The quotations of 0001–0004, 0009, `ARCHITECTURE.md` and the roadmap that either brief's
  argument rests on were read against the records and match.

**Corrections to the briefs.**

- *For*, §3 and its experiment: `derive_observables(&self, view: &StoreView, out: &mut
  ObservableWriter)` cannot be called as written, because `StoreView::get` reads the storage
  the writer holds mutably. The experiment hides this by handing the view a second,
  fabricated `GenericState` (`selected_rows: 3`). D5's single handle is the repair.
- *For*, §8: the experiment's `MeteredApplication` times `perform` only; `notice` must be
  timed too.
- *Against*, §5: "`advance` records its own elapsed time in `StoreState`" reads a clock inside
  the function 0003 D1.2 says reads none, which the brief elsewhere calls "unchanged".
- *Against*, §4 A: "spread across four hook methods joined by a hidden `HashMap`" is true of
  the motion as moved, not of a trait with a notice enum and typed state (two methods, the
  same enum). The briefs were written independently; this is a limit of the argument, not a
  misstatement.
- No misstatement of an outside source was found in either brief.

**Not verified:** anything on macOS or Windows; any real `AppDefinition` (M0 has no code);
whether `JobWork` and `OperationArguments` survive contact with 0008's `JobSpec`.

## What the losing side got right

*Against* lost the direction of control. Its strongest points, to revisit first:

- **This is the one call in a loop made of data.** Every other crossing in 0003 is a `Debug`
  value produced by code that has finished. Here the library is suspended, not finished,
  when the app runs, and must have restored its invariants at each of four call sites.
- **The app cannot see an input the library did not think to announce.** With the app's own
  `update` on top, an unforeseen moment costs a `match` arm; here it costs a `StoreNotice`
  variant in a "Seam change:" commit, and a new app-usable `Effect` costs a scope method too.
- **A default that is a ceiling.** The order gather → consequence → perform cannot be
  skipped or reordered by an app that knows better. That is deliberate (0002 D7.3 depends
  on it), and it is still the shape CLAUDE.md warns about.
- **The library's own flow test needs a stand-in** where `advance` would have needed none.
- **"`update` … in `archiver-core`"** (0001 A4, 0003 A15, 0009 D4) reads more naturally its
  way; D1 has to say what those words now mean.

Adopted outright from *against*: app state as a typed value beside the store's; tests that
feed inputs to `update` and read plain values; the names `StoreState` and `AppState<_>`; its
table showing that "the handler" was already several crossings; `Computed` defaults seeding
`Gather::initial` before anyone is asked (scenario C); enablement restated after *every*
input (scenario B).

*For* lost hidden state with `downcast_ref` as the test's way in, the per-method
`StoreFixture`, `Option<ParamValue>` (a refusal needs a reason), and its
`derive_observables` signature. Its `StoreSession` survives as D7.3.

## Consequences for other areas

- **`ARCHITECTURE.md`.** C6 is resolved by this record. "The life of one gesture", step 5,
  stands as written; `archiver-core`'s purpose reads "this app's state and its
  `StoreApplication`". The roadmap's seam table replaces "`StoreApplication` (provisional
  name)" with D9's list.
- **0001 D2.2.** "Not generic over the app's enum" is read as being about ids, which stay
  erased. `AppState<A>` and `Store::new<A>` are generic over the application's *type*, and no
  realiser, plan or `ChangeSink` signature gains a parameter. If that reading is rejected,
  the fallback is under "Revisit if".
- **0002.** D2.1's "`update` computes the value" is `update` calling `compute_param`.
  D7's `Gather::initial` is filled as D4.1b says. A refusal has no way to a person in the
  vocabulary (Deferred 1). `ObservableDeclaration` (G3) must let the library tell a
  toggled observable from a derived one (D5.3).
- **0003.** D1.2 stands verbatim. D2.5's scale test becomes `testing::run_scale_session`.
  The "move the writer off the UI thread" door stays open: the application is `Send`.
  `ReplySlot`s are parked and completed by library code only.
- **0004 D7.** The gallery writes its own `impl StoreApplication`; it does not reuse
  `RecordingApplication`.
- **0005 / Windows plan.** `Gather::initial` is a value. Whether a computed directory is
  applied with `SetFolder` or `SetDefaultFolder` is `WindowsPlan`'s decision, and Microsoft
  advises against the first; this fact belongs in `docs/research/windows.md`.
- **0006.** A UI-thread automation endpoint (`MacosScriptCommand`) dispatches
  `OperationRequested` through `StoreHandle`; `OperationOutcome::AwaitsJob` is what its
  deferred reply waits on.
- **Motion 12.** C7: both paths end in one app function without re-entry (D4, second rule);
  if the two intents are merged, `OpenResolved` is unchanged. C8: a job command intent is
  generic and crosses nowhere.
- **Roadmap.** M0.3b lands D1–D6's types. M1.F's "done when" is D7.2. M1.J adds: the scale
  session passes with `ArchiverApplication`. `layout --check` gains D8.5's comparison.
- **Research.** This record could write nowhere else. The clippy lookup rule and the Windows
  dialog guidance above belong in `docs/research/`.

## Deferred / open

1. **How a refusal reaches a person.** 0002 has notices driven by observables and declared
   questions, and no alert. Settled by a 0002 amendment once two operations refuse for
   reasons a person should read. Until then: the app asks a declared question, or sets state
   a `NoticePart` shows, before returning `Refused`; the library logs.
2. **A verb that answers at the end of a chain of jobs, or returns a value.** Settled by the
   first scripted verb that needs either (0006's Cocoa Scripting spike S2, or the D-Bus
   interface). Until then:
   `AwaitsJob` names the first job and `Completed` carries nothing.
3. **Effects and messages only one app could mean.** "Open an entry in another application,
   then offer to update the archive" needs a launch-and-watch effect and a file-changed
   message. Settled by building it: if it fits as one `Effect` variant, one scope method, one
   `Message` variant and one `StoreNotice` variant, the rule in D5.2 holds; if a second
   feature needs the same four for something no other app would use, add an opaque
   application effect and message pair. Until then: the four additions, in one seam change.
4. **Who chooses the `OpenDisposition`.** 0006 D1.3 says the store does and gives no rule.
   Settled by Motion 12 or the decision that implements extracting from a file manager.
   Until then: library code returns `Browse` for every origin, and the notice carries it.
5. **Refusing to close.** `DocumentClosing` only informs. Added by the decision that
   implements a staged commit policy (0006 Deferred 1), as that record prescribes.
6. **`derive_observables` on every input.** Settled by the scale session's attribution: if
   it exceeds 5 % of `UPDATE_BUDGET`, call it only when the store's readable state or the
   application was touched. Until then: always.

## Revisit if

- The trait needs a fifth method that is not the behaviour of a new kind of declared thing,
  or `StoreNotice` gains a third variant whose whole content is "this input arrived". Then
  the *against* design was right: make `update` the app's function over library functions.
  D1 and D7 are chosen so that flip keeps the state type and every app test.
- An app needs to skip or reorder a generic step for a reason the definition cannot state.
- The library needs to call the application from a scope method.
- Two callers use `Store::application::<T>()` for the same fact: it should be an observable.
- The attribution shows time lost in the join itself and not in either half.
- `AppState<A: ?Sized>` gets in the way (the application must be moved out, or the unsized
  default confuses a tool or a reader), or 0001 D2.2's reading above is rejected. Fall back
  to `update(store: &mut StoreState, application: &mut dyn StoreApplication, input, changed)`
  and amend 0003 D1.2's parameter list; nothing else in this record changes.

## Amendments

Appended 2026-12-25 by the consolidation pass, the first reading of 0011 and 0012 together.
Nothing above this heading was changed.

### By later rulings

1. **D3, D5, `OpenOrigin`** is `RequestOrigin`, variants unchanged (0012 C7).
2. **Deferred 4, "settled by Motion 12".** It was not: 0012 C7.4 rules that one library
   function is the only caller of the disposition policy, and C7.3 that an unattended `Ask`
   is `Browse`, but not the policy. "Until then: `Browse`" stands.

### Provisional, pending a ruling

Not rulings: what `ARCHITECTURE.md`, "Unresolved conflicts", adopts under the same
identifiers so that work is not blocked.

- **C9.** D3's `OperationOrigin::Automation`, and D5.4's forced `Unattended`, do not fit
  0012 C7.2–C7.4, where an `OperationRequested` may come from an attended origin. Treated as
  `Requested(RequestOrigin)`, with the route taken from its attendance.
- **C10.** D5's `open_document(location, origin)` lacks 0012 C7.4's
  `asked: Option<OpenDisposition>`. It is added.
- **C11.** D3's `OperationCompletion::JobEnded(JobEnd)` hands a realiser's automation
  endpoint a type 0012 E3–E5 keep from it. It carries `StoreJobEnding`.
- **C12.** D5's `JobSummary` is 0012 C8's `StoreJobState`; `JobWork` states the `operation`
  that type needs.
- **C13.** 0012 ("For other areas", Motion 11) expects unconsumed `JobEvent`s to reach the
  app's handler. D4.6 is followed: they do not.

### 2026-12-25: by 0013

Appended after 0013 (the seam reconciliation) was decided. It settles every entry under
"Provisional" above and Deferred 4; those are history.

3. **D3, `OperationOrigin`** is `Invoked { action } | Requested { origin: RequestOrigin }`,
   with `attendance()` and `prompt_route()`. Read `Invoked` for `Person` and `Requested` for
   `Automation` throughout D3–D5 (0013 C9).
4. **D5.4, the forced `Unattended`** applies when the scope's attendance is `Unattended`, in
   `perform` and in notices; a `JobEnded` notice inherits it from the job (0013 C9.3).
5. **D5, `open_document(location, origin: OperationOrigin, asked: Option<OpenDisposition>)`.
   D3, `OpenResolution.document`** is an `OpenedDocument`: `NotOpen`, `AlreadyOpen` or
   `Created` (0013 C10).
6. **D3, `OperationCompletion`** is `Done | JobEnded(StoreJobEnding)` and lives in
   `src/job_view.rs`. `StoreNotice::JobEnded` still hands the app a `&JobEnd` (0013 C11).
7. **D5, `JobSummary`** is `StoreJobState`. **D5.4, `JobWork`** has the shape 0013 C12
   gives; it states an `operation` and an `archive`.
8. **D4.6** stands: the app is told of no `JobEvent` (0013 C13).
9. **Deferred 4, who chooses the `OpenDisposition`:** `OpenDispositionPolicy`, in library
   code, by 0013's table. `StoreState::with_open_disposition_policy` replaces it.
10. **D8.4, "in `cargo test`"** is a plain `cargo test`: `archiver-core` becomes a default
    member (0013, "Where the app's scale session runs").

### 2026-12-25: by 0015

Appended after 0015 (gaps in the vocabulary) was decided. Numbering continues.

11. **D5.1, `ObservableValue` (G3).** An observable is declared with a `CellValueType`; an
    `Observable<bool>` is declared `Flag` (0015 D4.4).
12. **D5, `PhraseArguments`** are the arguments of a message too: a declared question's body
    is a `MessageKey`. An argument is a value, never a sentence (0015 D2.5).

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

13. **"Status", "there is no Decision 0010 yet".** There is; it changes nothing ruled here.
14. **D3, a remote caller's `PendingOutcome` (G3)** must be `Send` and must reveal the
    `JobId` once a job has started (0010 "Consequences"). What `wait` returns is unchanged.

### 2026-12-25: by 0017

Appended after 0017 (gaps in the store's contract) was decided. Numbering continues.

15. **D1, `StoreState::new(definition, platform, instance)`** (0017 item 5).
16. **D6, `Store::new`** takes a `StoreInbox`, which holds the waker. **D3,
    `OperationArguments`** also holds its operation and has `entries_or_all`. **D7.2,
    `calls`** is a type that compares with a list (0017 item 8).
17. **D3, "every declared parameter is present".** Every one offered on this platform
    (0017 item 5).
18. **D4.1d, "if the operation is `Destructive`"**: `is_destructive()` (0017 item 3).
    **D4.6, `Presents` and `RoleDefined`** are the library's, by way of
    `StorePlatformRequest::CarryOut` (0017 item 4).
19. **D2, `derive_observables`, and D5, `StoreView::get`** know no document, provisionally;
    `StoreView::only_document` is what an app derives from meanwhile (0017 item 2).

### 2026-12-25: how the budget is measured

20. **D8.1, D8.4.** One timer still, and the application's share is still by the clock on the wall.
    What the scale test subtracts from the whole, and why, is 0003 item 46. The rest of D8 stands.

### 2026-12-25: by 0025

21. **D2** stands at four methods. **D5:** `StoreView::get` and `StoreHandle::read` take the document, `StoreView::is_available` says
    whether an action can be used there, and `ObservableWriter::each_document` goes through every open document on every input.
    An app that has observables of a document and does not call it is told, once. **Item 19 is history:** `only_document` is gone.

### 2026-12-26: by 0029 and 0030, as built

Written by the package that built both. All of it carries out what they rule. Numbering continues.

22. **D2, `notice`** returns a `NoticeAnswer`: `Nothing`, or `Item` with what came of what the app asked for. Still four methods (0030 item 1).
23. **D3, `OperationOutcome`** gains `ForEach`, which only `OperationCall::for_each` makes. An operation says in its declaration in which form it answers
    (`OperationDeclaration::answers`), and an answer in another is `AnswerLost`, a new `OperationRefusalReason` (0029 items 1, 2, 4.5).
24. **D3, `OperationCompletion`** gains `ForEach`, and `all_done`. **`PendingOutcome::job()`** (amendment 14) is `jobs()`, each with whether this request began it
    (0029 items 3, 4.4). **D4.3, `AwaitsJob`, "park it under `job`":** a reply waits for as many jobs as its items name, and a job is waited for by as many replies as there are.
25. **D4.3, "The library shows a person nothing for a refusal",** is no longer so, and **Deferred 1's interim** ("asks a declared question, or sets state … before returning
    `Refused`") is withdrawn: whoever made the gesture is told, by `StoreTurn::refusals` (0030). What the realisers do with it until the plans have a node for it is to write it to the log.

### 2026-12-26: by 0045, as built by M3.B

26. **D2, the trait** has a fifth method, `arrangement`: how the rows of a collection compare. Pure, and called when a document has opened and for every open one after a setting has changed (0045 section 6).
27. **D3, `OperationRefusalReason`** gains `Setting { setting, because }`. With `NotKept` it is the second exception to "nothing was done", after `AnswerLost`.

### 2026-12-27: by 0044, as built by M4.J

28. **D3, `OperationCall` and `ComputedParamRequest`** have `about: OperationThing` in place of `document`: the app, something open, or a file. It follows the operation's declared target.
29. **D2, "at most one `perform`"** in one `update` holds no longer for an operation that is given files: there is one for each of them (0044 section 3).
30. **D3, `OperationRefusalReason`** gains `BadSubject`, for whoever wrote the call.
