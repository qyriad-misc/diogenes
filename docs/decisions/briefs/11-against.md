# Brief 11, against: the app owns `update`; the library hands it data

The proposition puts the library's `update` on top and the app underneath it, as a trait object holding state nobody else can see, called at moments the library picks. The rulings already name at least six such moments, so "one handler" is a callback trait whose method set is `update` cut into pieces, and it is the only crossing in 0003's loop that is a call into opaque state where every other crossing is a `Debug` value. I champion a synthesis of the motion's second and third alternatives: **`update` is the app's plain function over one visible state value, and the library's generic transitions are one function, `advance`, that never calls app code and returns what is left for the app as data (`StoreDue`).**

As of 2026-12-25. "Ran" means I compiled and ran it today in the Linux sandbox (rustc 1.97.0); see §7.

## 1. What the proposition gets right

- **The generic flow belongs to library code and is tested once** (0002 D7.2). I keep it whole: it is the body of `advance`.
- **Erased ids at the join, the exhaustive match at the app's typed edge** (0001 D2.2, A4). Kept unchanged.
- **`Store`, `StoreHandle`, `ChangeSink` and every realiser stay non-generic.** Kept, which is why I do not champion `Store<A>`: a type parameter in every realiser signature, for the benefit of one crate.
- **One budget covers library and app code together** (0003 D2.5). Kept.
- **With the library on top, an app cannot skip the generic flow.** Under my alternative an app that forgets to call `advance` is an app in which nothing generic happens. The first scripted test catches that; the compiler does not. This is the proposition's real advantage and I concede it.
- Dynamic dispatch costs nothing that matters here. I make no performance argument.
- A trait with a context argument *can* be made to do everything below. My case is about what that costs and where it puts the app's behaviour, not that it is impossible.

## 2. Where it is wrong for this project

### 2.1 "The handler for each operation" is already six hooks, by ruled text

The proposition's method set is "the handler for each operation". These passages each put app behaviour somewhere else in `update`:

| App behaviour | Ruled where | When it must run |
|---|---|---|
| Perform an operation | 0002 D7.2 | after gather and consequence |
| Compute a `ParamDefault::Computed` value | 0002 D2.1: "`Computed` means `update` computes the value (smart extract's destination) … It is app logic, not vocabulary" | before the arguments exist; before `Gather` if it is to seed `PromptQuestion::Gather::initial` |
| Enablement | 0001 D1.1: behaviour "is referred to by a declared key (`enabled_when: Observable<bool>`, per 0003 D7.1) and lives in `update`"; the definition holds "No closures, no function pointers, no trait objects", so the library cannot evaluate it | after every input that can change it, `SelectionEdited` included, and before `dispatch` returns (0003 D4.2: "a synchronous read straight after sees the new state") |
| Act on the answer to one of "the app's declared questions" | 0002 D7 (`PromptQuestion::Declared`, `PromptAnswer::Chose`) | on `PromptAnswered` |
| React to a job ending | 0003 D8.2 (the reply slot completes "on `Message::JobEnded`"); every multi-step feature | on `Message::JobEnded` |
| Open a location | `ARCHITECTURE.md` C7: "Both reach one app function" | on `OpenRequested` and on an automation verb |

So the trait is `operation`, `compute_params`, `refresh_availability`, `question_answered`, `job_ended`, `open_requested` on the day M0 lands, and it grows whenever a feature needs a moment the library did not foresee. The roadmap makes that expensive on purpose: "A **seam type** … changes only in a commit that touches nothing but the seam crate and its callers' call sites, whose message starts 'Seam change:'".

The rulings also speak of `update` as the app's: "`update` matches `ArchiverOperation::from_id(..)` exhaustively" (0001 A4); "This app's state, `update` and effect wiring are in `archiver-core`" (0003 A15, from 0009 D4); and the two quotations in the table. Under the proposition `update` is a library function and `archiver-core` holds an `impl`.

### 2.2 The one call in a loop made of data

0003 is built on a single device: what crosses a boundary is a value. "Effects are data" (D1.3). "An intent is a `Debug` value that names what the user did, never a closure" (D3). "Prompts are data" (0002 D7.4). "The job boundary is data" (`ARCHITECTURE.md`, rule 6). The reason is the same each time: a value can be recorded, asserted on and logged, and the code that produced it has finished by the time anyone reads it.

The proposition makes one exception, in the middle of the function whose purity the rest relies on. Two consequences follow from the mechanism:

- **The library is suspended, not finished, when the app runs.** The handler must be able to mutate library state (raise a declared question, set an observable). So at each call site the library must have let go of every borrow into its own state, restored every invariant, and said through some curated context type what the app may touch at that moment. A function that returns has done all of that by construction.
- **The library's own test needs a mock.** M1.F's acceptance is "`ActionInvoked` → `Gather` → answered → the app handler is called". With a trait, that is a recording fake. With data it is `assert!(matches!(due, Some(StoreDue::Operation(..))))`.

### 2.3 State nobody can see

The motion: "whatever app state it needs lives behind the trait object". 0003 D1.2 calls `update` "a plain function to test" over `&mut AppState`, and its "Revisit if" keeps the door to an off-thread writer open because "`update` is already a pure function". With part of the state behind `dyn` inside the store, a test that goes through `update` can read the app's state afterwards only by downcasting; the other choice is to test the hooks one at a time, outside the function that orders them. And since `ChangeSet` covers only declared observables, anything a widget depends on has to be copied out of the hidden state into an observable by hand: two copies of one fact, kept in step by discipline.

### 2.4 A default that is a ceiling

CLAUDE.md: "Expose real choices; make convenience additive. A good default is a default, not a ceiling." A library-owned `update` with hooks is a ceiling: the app does what the hook set allows, in the order the library fixed. A library *function* that does everything generic in one call is a default, and the finer functions it is made of remain callable by an app that knows better. And because the app's function receives the `StoreInput` itself, it can look at any input before handing it on: a moment the library did not foresee costs a `match` arm in the app, where under the proposition it costs a hook.

Crux, whose "pure `update → effects`" 0003 adopts, has this shape: `fn update(&self, event: Self::Event, model: &mut Self::Model) -> Command<Self::Effect, Self::Event>`, the app's function, with the model passed in and visible (<https://github.com/redbadger/crux/blob/c2be878a60422c57cb2e1691cd8f651a2ffdd58d/crux_core/src/lib.rs>, `pub trait App`). That is evidence the two halves of the device belong together, not an appeal to popularity.

## 3. The alternative

```rust
// ---- diogenes-store ----

/// Everything the library knows: documents, collections, selections, prompts, job
/// summaries, observable storage. One `Debug` value. Its public API is the bounded one
/// (0003 D2): there is no O(n) call to make from an app either.
#[derive(Debug)]
pub struct StoreState { /* … */ }

/// 0003 D1.2's `AppState`, given a body: all that `update` may mutate, side by side.
#[derive(Debug)]
pub struct AppState<S> {
    pub store: StoreState,
    /// This app's own bounded state. The library never looks inside; realisers cannot reach it.
    pub app: S,
}

/// The join. 0003 D1.2's signature, unchanged. A `fn`, not a trait and not a closure.
pub type StoreUpdateFn<S> = fn(&mut AppState<S>, StoreInput, &mut ChangeSet) -> Vec<Effect>;

impl Store {
    /// `Store` itself is not generic: `S` is erased in one private slot (a private `dyn`
    /// that no app implements), and nowhere else. `StoreWiring` stands for the executor,
    /// waker and `StoreTuning` that 0003 already passes at construction.
    pub fn new<S: Debug + 'static>(state: AppState<S>, update: StoreUpdateFn<S>, wiring: StoreWiring) -> StoreHandle;
    pub fn state(&self) -> &StoreState;          // what realisers and `ChangeSink`s read
}

/// Every generic transition, 0002 D7.2's flow among them. Never calls app code.
pub fn advance(store: &mut StoreState, input: StoreInput, changed: &mut ChangeSet, effects: &mut Vec<Effect>)
    -> Option<StoreDue>;

/// What the library could not decide: the app's share of this input.
#[derive(Debug)]
#[must_use = "a `StoreDue` is the app's share of this input; dropping it drops behaviour"]
pub enum StoreDue {
    /// `ParamDefault::Computed` values are wanted before anyone is asked (0002 D2.1).
    ComputedParams(StoreComputedParamsDue),
    /// Gathering and consequence are over, or were not needed (0002 D7.2).
    Operation(StoreOperationCall),
    /// One of the app's declared questions; `Dismissed` arrives as `if_dismissed` (0002 D7.3).
    QuestionAnswered { question: QuestionId, arguments: PhraseArguments, choice: ChoiceId },
    JobEnded { job: JobId, end: JobEnd },
    /// C7's "one app function". The store has chosen the disposition (0006 D1.3).
    OpenRequested { location: DocumentLocation, origin: OpenOrigin, disposition: OpenDisposition },
}

#[derive(Debug)]
pub struct StoreOperationCall {
    pub operation: OperationId,                          // erased (0001 D2.2)
    pub document: Option<DocumentId>,
    pub arguments: Vec<(ParamId, ParamValue)>,
    pub asked_by: StoreOperationAsker,                   // Person { action, context } | Automation { reply: ReplySlot }
}

impl StoreComputedParamsDue {
    /// Resumes the suspended invocation: raises `Gather` seeded with `computed`, or yields the call.
    pub fn resume(self, store: &mut StoreState, computed: Vec<(ParamId, ParamValue)>, changed: &mut ChangeSet)
        -> Option<StoreDue>;
}
```

```rust
// ---- archiver-core: the whole of the app's behaviour, read top to bottom ----

pub fn update(state: &mut AppState<ArchiverState>, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect> {
    let mut effects = Vec::new();

    let mut due = diogenes_store::advance(&mut state.store, input, changed, &mut effects);
    while let Some(now) = due.take() {
        due = match now {
            StoreDue::ComputedParams(request) => {
                let computed = compute_params(state, &request);        // smart extract's destination
                request.resume(&mut state.store, computed, changed)
            }
            StoreDue::Operation(call)               => { perform(state, call, changed, &mut effects); None }
            StoreDue::QuestionAnswered { question, choice, .. }
                                                    => { answered(state, question, choice, changed, &mut effects); None }
            StoreDue::JobEnded { job, end }         => { job_ended(state, job, end, changed, &mut effects); None }
            StoreDue::OpenRequested { location, origin, disposition }
                                                    => { open(state, location, origin, disposition, changed, &mut effects); None }
        };
    }

    // 0001 D1.1: enablement "lives in `update`". After every input, the generic ones included.
    refresh_availability(state, changed);
    effects
}

fn perform(state: &mut AppState<ArchiverState>, call: StoreOperationCall, changed: &mut ChangeSet, effects: &mut Vec<Effect>) {
    match ArchiverOperation::from_id(call.operation) {
        Some(ArchiverOperation::Extract)   => { /* Effect::StartJob(..) */ }
        Some(ArchiverOperation::OpenEntry) => { /* … */ }
        None => { /* diagnostic: an operation id the definition does not declare */ }
    }
}
```

`StoreDue` is matched without a wildcard, so a variant the library adds fails to compile in every app (E0004), which is the device 0001 D2.2 already chose. A table of function pointers keyed by `OperationId` (the motion's third alternative as written) would lose exactly that, which is why I turn the data around: the library hands data to the app, not the app to the library.

## 4. Three places the proposition goes wrong

**A. KDE: open an entry in another application, edit it, update the archive.** This is VISION's "open archive's file 'in-place'", and Ark defines what a KDE user expects. Ark extracts to a temporary directory, and if the archive is writable puts a `QFileSystemWatcher` on the file before launching `KIO::OpenUrlJob` (`Part::slotOpenExtractedEntry`); debounces `fileChanged` through a 200 ms single-shot timer; then asks "The file <filename>%1</filename> was modified. Do you want to update the archive?" with *Update* and *Ignore*, and on *Update* adds the file back (`Part::slotWatchedFileModified`). Source: <https://invent.kde.org/utilities/ark/-/blob/b13fe146d0e3d8bf9a884d0b533c5c830362d7a4/part/part.cpp>.

In store terms that is four inputs: `ActionInvoked`, `Message::JobEnded` for the extraction, a message that the file changed, and `PromptAnswered` on a `Declared` question, which starts a second job. Only the first is an operation call. *Under the proposition as moved*, the handler returns `Effect::StartJob` and is never called again: the file is extracted and nothing opens. Patched, the feature is spread across four hook methods joined by a hidden `HashMap<JobId, …>`, and its test must build an application object and drive it through the library. *Under the alternative* it is four arms of one function over `state.app.entries_outside: Vec<ArchiverEntryOutside>`, an enum with `Extracting { job }`, `Watched { path }` and `AskingToUpdate { path }`, and the test feeds four values and reads the state after each. (Both designs need a new effect for launching and watching and a new message for the change; 0003 D7.5 says how those are added. Under the alternative the app reads the new message off the `StoreInput` it is handed. Under the proposition that is one more hook.)

**B. macOS and KDE: "Extract Selected" after a selection edit.** `SelectionEdited` is a generic transition; the library "applies it verbatim, synchronously" (0003 D6.1). A selection edit is not an operation, so the handler is not called. But the value of the action's `enabled: When(Observable<bool>)` is app behaviour that "lives in `update`" (0001 D1.1). On macOS the user selects three rows and opens the File menu; AppKit asks `validateMenuItem(_:)`, which 0003 D7.1 serves from `StoreHandle::read`; the key still holds the value from before the selection, and the item is disabled. On KDE, "enablement is `QAction::setEnabled` from `StoreTurn::changed`" (0004 D5.1); no bit was set, so the toolbar button never enables. Under the alternative the last line of the app's `update` runs after every input.

**C. KDE and Windows: the computed destination arrives after the question.** Ark seeds its extraction dialog *before* showing it: `setExtractToSubfolder(hasMultipleTopLevelEntries())`, `setSubfolder(detectSubfolder())`, `setCurrentUrl(<the archive's directory>)` (`Part::slotShowExtractionDialog`, same file). That is a `Computed` default feeding `Gather::initial`. The proposition's order is gather → consequence → handler, so the only app code runs after the dialog has closed: on KDE the subfolder field is empty, and on Windows the folder picker opens where Windows puts an unseeded one, "the last folder a user opened" (<https://learn.microsoft.com/windows/win32/shell/common-file-dialog>), not beside the archive. This one is symmetric in cost, and I say so: the proposition fixes it with a hook, I fix it with a `StoreDue` variant and `resume`, and a callback that returns a value is the simpler of the two *here*. I include it because it shows the method set is wrong before any code exists. (0002 does not say which default seeds `initial`. If the judge reads it as "none", this scenario falls and A and B stand.)

## 5. What the judge must decide, answered

| Question | Answer |
|---|---|
| Signatures at the join | `StoreUpdateFn<S>`, `AppState<S>`, `Store::new`, `advance`, `StoreDue`, `StoreOperationCall`, `StoreComputedParamsDue::resume`, as in §3 |
| Where app state lives | `AppState::app`, a typed value the app declares in `archiver-core`; erased only in `Store`'s private slot |
| How observables and the change set are reached | through `&mut state.store` (`StoreState::set(Observable<T>, T, &mut ChangeSet)` and reads) and the `changed` argument, both held exclusively by the app between library calls |
| Testing without a toolkit | the app: call `archiver_core::update` on an `AppState` value and compare `Vec<Effect>` and state; no `Store`, waker, executor or fake. The library's flow: call `advance` on a `StoreState` and compare the `Option<StoreDue>`; no app |
| The budget across the join | `Store` runs one stopwatch around the one `fn` call per input (0003 D2.5); nothing is timed "across". `advance` records its own elapsed time in `StoreState`, so the over-budget diagnostic says how much was library and how much was app |
| The 10⁶ scale test | `diogenes_store::testing::run_scale_session::<S>(state, update, tuning)`, run by the store crate with an `update` that only advances and by `archiver-core` with the real one |
| Names | `StoreState`, `AppState<S>`, `StoreUpdateFn<S>`, `advance`, `StoreDue`, `StoreOperationCall`, `StoreOperationAsker`, `StoreComputedParamsDue`; the app's are `ArchiverState` and `archiver_core::update`. `StoreApplication` is not needed |

## 6. Conflicts and costs, stated

- **0002 D7.2 and 0003 A4 say library code "then call[s] the app's operation handler".** Read literally, that is the proposition. I read the ruled content as *which code owns the flow* (library code, identical on four platforms, tested once), which `advance` satisfies; C6 records that no signature was ruled. If the judge holds "call" to be literal, my alternative amends that sentence, and I ask for the amendment openly.
- **0001 D2.2** forbids library code "generic over the app's enum". `AppState<S>` is generic over the app's *state*, in one struct, one alias and one constructor; ids stay erased and nothing a realiser names has a parameter. If the judge reads D2.2 as forbidding this too, the fallback is the two-argument form `fn(&mut StoreState, &mut dyn Any, …)`, which I think is worse and do not recommend.
- **0003 D1.1** (the `Store` "holds application state") is met: `Store` owns the `AppState<S>`.
- Costs of my side: every app writes the twelve-line loop (the KDE gallery would use a provided `update` that only advances); forgetting `advance` is a test failure, not a compile error; the suspended invocation behind `StoreComputedParamsDue` is one more piece of bounded store state than a callback would need.

## 7. What I ran, and sources

- **Ran:** `/tmp/claude-0/s/696068242576/scratchpad/litigation/m11against/exp/seam.rs` (271 lines; the directory may not survive), `rustc --edition 2024 -O`, under `allow(dead_code)`. It is §3 in miniature: a non-generic `Store` built by a generic constructor from a typed `fn`; scenario A's four inputs driven through the plain function with the app state read between them (the file-change message is invented there, and routed as a `StoreDue` variant); scenarios B and C; the library flow asserted with no app; one timed call in `dispatch`. All assertions pass. It shows that the shapes compile and compose, and nothing about any toolkit.
- **Not run:** anything on KDE, macOS or Windows. Scenarios A–C are derived from the rulings' text, Ark's source and Microsoft's documentation; no Diogenes exists to observe.
- Ark `part/part.cpp` at `b13fe146` (fetched 2026-12-25): `Part::slotOpenExtractedEntry`, `Part::slotWatchedFileModified`, `Part::slotShowExtractionDialog`, and the timer set up in the `Part` constructor.
- Crux `crux_core/src/lib.rs` at `c2be878` (fetched 2026-12-25): `pub trait App`.
- Every other quotation is from `VISION.md`, `CLAUDE.md`, `ARCHITECTURE.md`, `docs/roadmap.md` or decisions 0001–0009 as they stood on 2026-12-25.
