# Decision 0017: What the store's contract left unsaid: several documents, windows, the platform, a listing's first epoch

## Status

Decided 2026-12-25; ruled by a single neutral judge **without advocates**. The items are
gaps found while implementing rulings 0003, 0011 and 0013 in `diogenes-store` (M0.3b), not
questions between two designs.

| Item | Outcome |
|---|---|
| 1. Intents that name a collection and no document | ruled: whatever names a collection names its document |
| 2. One observable value for several documents | **referred to litigation** (motion A, below); provisional: one value |
| 3. The store cannot see that an operation is destructive | ruled: `OperationDeclaration::is_destructive` |
| 4a. `Presents` and `RoleDefined` have no way to the platform | ruled: `StoreTurn::platform_requests` |
| 4b. Values of facts | **referred to litigation** with item 2; provisional: no detail part is declared |
| 5. The store does not know its platform | ruled: `StoreState::new` is told |
| 6. A first listing's epoch | ruled: every derivation request carries a `DerivationBasis` |
| 7. `FromSetting` before settings exist | confirmed: the declared default |
| 8. The implementation's departures and unruled shapes | confirmed |

## Decision

Paths are under `crates/diogenes-store/src/` unless a crate is named. Every type is `Debug`.

### 1. Whatever names a collection of a document names the document

```rust
// input.rs
Intent::SortRequested    { document: DocumentId, collection: CollectionId, sort: SortSpec },
Intent::FilterEdited     { document: DocumentId, collection: CollectionId, filter: FilterSpec },
Intent::SelectionEdited  { document: DocumentId, collection: CollectionId, generation: SnapshotGeneration, edit: SelectionEdit },
Intent::ExpansionChanged { document: DocumentId, collection: CollectionId, entry: EntryId, expanded: bool },
Intent::LocationRequested{ document: DocumentId, collection: CollectionId, parent: Option<EntryId> },
Message::SnapshotDerived { document: DocumentId, collection: CollectionId, epoch: DerivationEpoch, derived: DerivedSnapshot },
// collection/transition.rs
pub struct CollectionTransition { pub document: DocumentId, pub collection: CollectionId, /* from, to, change */ }
// store.rs
StoreTurn::selections_set_by_store: Vec<(DocumentId, CollectionId)>
```

1. An input about a document that is not open is dropped with a diagnostic, but for
   `SnapshotDerived`, whose document may have closed while the worker was busy.
2. The store has no "active document". Which window is in front is the toolkit's to know,
   and a gesture can come from one that is not.

### 2. Observables and several documents: referred

**Motion A (candidate): small state about a document.** *When several documents are open,
which of them is an observable, or a fact, about?* It needs advocates because the answer
changes the vocabulary (0002), the application's trait (0011 D2), every realiser's turn
(0003 D4) and what a script can read (0015 D3).

| Option | What it is | What it costs |
|---|---|---|
| Declared scope | `ObservableDeclaration` says "of the app" or "of a document"; a document's have one value per document | a word in the vocabulary; two kinds of read; an action enabled by an observable of a document is meaningless outside one, which well-formedness must handle |
| Every value in a context | each observable is evaluated for each open document and once for none; no declaration | `derive_observables` runs once per document on every input; an app-wide fact is stored many times; who owns a *toggle* (window, document, app) goes unsaid |
| The document in front | one value, about an `active_document` that a new intent reports | wrong wherever two windows show a toolbar at once, which is all four platforms; a script reads whatever is in front |

The motion must also say: whether a user's toggle belongs to the app, a document or a
window (0015 Deferred 3 is the case in hand); how `ChangeSet` names the document; and where
the values of a `FactSheetDeclaration`'s facts come from, whose subject may be the document
*or its selection* (`DetailSubject`) and who derives them (item 4b).

**Provisional**, until then:

```rust
impl<'a> StoreView<'a> { pub fn only_document(&self) -> Option<DocumentId>; }   // exactly one is open
```

One value for each key, as 0003 and 0011 write it. An observable that depends on a document
is derived from `only_document()`; with none or several open it takes the value that enables
and shows nothing. An action that is wrongly disabled is a nuisance; one enabled by another
window's selection may destroy something. For M1 this costs nothing visible: its placeholder
depends on there being *no* document, which is a fact about the app.
**Due before M2.H**, whose Extract is enabled by a selection. A realiser should read
observables in one place per window, so that a document can be added to the read.

### 3. Whether a person must be asked before an operation

```rust
// diogenes-ui-model, operation.rs
impl OperationDeclaration { pub const fn is_destructive(&self) -> bool; }
```

1. The store raises `PromptQuestion::Consequence` for an `ActionInvoked` whose operation
   answers `true` (0002 D7.2). It names no hint type and gains no edge to
   `diogenes-ui-hints`.
2. A realiser does not call it. It is handed the question, and its plan says whether and how
   it is put. `OperationReversal` stays visible to idiom rules only.

### 4. What only the platform can do; the values of facts

```rust
// store.rs
pub struct StoreTurn { /* … */ pub platform_requests: Vec<StorePlatformRequest> }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorePlatformRequest {
    /// The action's effect is `Presents` or `RoleDefined`: do what the plan's node for it says.
    CarryOut { action: ActionId, document: Option<DocumentId> },
    /// A request to open met a document that is open: put its window in front.
    BringForward { document: DocumentId },
}
```

1. **One way in.** A gesture dispatches `ActionInvoked` and does nothing else. The store
   checks that the action is offered and enabled, and puts `CarryOut` in the turn. The
   realiser then looks the action up in its plan and does that node's effect
   (`GnomeActionEffect`, `KdeActionEffect` and their like). The plans' "*besides*
   dispatching" is read so: after, and because the store said so.
2. The exception is what a framework handles from beginning to end
   (`KdeActionEffect::FrameworkHandles`): nothing is dispatched.
3. Where the effect is to close or to quit, the realiser dispatches `CloseRequested` or
   `QuitRequested`.
4. A request is an event and not state: it is in one turn, once, in order. A `BringForward`
   for a document that closes in the same turn is dropped.
5. `BringForward` is how 0013's "`Browse` (bring it forward)" reaches a window. It follows
   every open that resolves to `Browse` and `AlreadyOpen`, whatever the origin.
6. **Facts (4b): referred**, as part of motion A. Provisional: no definition declares a
   `DetailPart` or a fact sheet scene until it is ruled; **due before M3.C**, the first that
   wants one.

### 5. The store is told its platform

```rust
// state.rs
impl StoreState { pub fn new(definition: &'static AppDefinition, platform: Platform, instance: StoreInstanceNonce) -> StoreState; }
// application.rs
impl StoreView<'_> { pub fn platform(&self) -> Platform; }
```

What is not offered there does not exist for the store (0001 D1.3):

| Not offered here | A use of it |
|---|---|
| an operation | `Refused(Undeclared)`, saying that it is not offered on this platform |
| a parameter | neither accepted (`BadArgument`) nor filled in: `perform` does not get it |
| an action | dropped with a diagnostic |

Everything else is named only by the definition or by the app's own code, so nothing from
outside can reach it, and it is not checked. `platform()` is also what an effect executor
hands `backend_rule_platform` (0014 item 6).

### 6. What a derivation worker is told

```rust
// collection/derivation.rs
#[derive(Clone)]
pub struct DerivationBasis {
    pub document: DocumentId, pub collection: CollectionId,
    pub epoch: DerivationEpoch,                 // what the answer must carry
    pub sort: SortSpec, pub filter: FilterSpec, // what is wanted
    pub from: Arc<CollectionSnapshot>,          // what the store shows
    pub selection: CollectionSelection,         // what is selected in `from`
}
pub enum DerivationRequest {
    Ingest { basis: DerivationBasis, listing: JobId, batch: JobEntryBatch },
    Present(DerivationBasis),
    ProjectSelection { basis: DerivationBasis, derived: DerivedSnapshot },
}
```

1. A document's collection has an epoch from the moment it opens, and every batch carries
   the one of now. A worker answers with the epoch of the last request it has taken, so a
   listing during which the user sorts goes on in the new order.
2. `listing` is the job. Records from another job than the last begin the table anew.
   (Whether entries keep their `EntryId`s across that is for the first package that re-lists.)
3. Entries go into the first declared collection, the one `DocumentPublication` speaks of.
   Nothing says otherwise until an app declares two.

### 7. Parameters bound to a setting

Confirmed: `ParamDefault::FromSetting` yields the setting's declared default. It hides
nothing, because until M3.B nothing can give a setting another value. M3.B must

- keep each setting's current value in `StoreState`, beginning with what the platform's
  storage holds, *before the first input is handled*: a file manager's verb may be the first
  thing that arrives, and must not run on defaults the user has changed;
- read it in the one place that now reads the declaration, `Flow::default_of` in `state.rs`;
- keep `NoDirectoryChosen` a refusal that names the parameter.

How values travel is the settings ruling's, still owed.

### 8. Departures and unruled shapes, confirmed

| Point | Ruling |
|---|---|
| `Store::new` takes a `StoreInbox`, not a waker (0011 D6) | stands: the executor is made first and must know where to post, and 0003 A13 wants the inbox to exist before the store |
| `OperationArguments` holds its operation (0011 D3: "a newtype") | stands: its getters return refusals, and a refusal names its operation |
| `entries_or_all` beside `entries` | stands: "all" is not a selection (0013 C12), and each getter answers one question |
| `RecordingApplication::calls` is a `RecordedCalls`, not a `Vec` (0011 D7.2) | stands: two trait methods take `&self`; it compares with an array as ruled |
| The over-budget diagnostic names the input, not its `Debug` (0003 D2.5) | stands: the text would have to be made before *every* `update` to be there for the slow one. M1.F may add ids |
| `EffectExecutor::execute(effect, view)` | stands: the seal and the platform are read there |
| `ActionContext { document, locations }`; `CellKind`; `StoreDiagnostic` | stand |
| Timestamps are `JobTimestamp` | stands: realisers can name it through `store::job`, and a second type would be the same two integers |
| A summary's `bytes` adds up the first summable `ByteCount` column | stands: a sum of anything else is not bytes |

And two that review found:

- **An answer comes last.** A remote caller is answered after the input's effects are with
  the executor and its publication is out (0011 D4.3–D4.4 say when within `update`; this says
  that the caller, on its own thread, finds what it was told of).
- **Snapshots and tables free themselves on another thread** when they are large. The last
  owner is mostly the UI thread, and freeing 10⁶ entries there took 4–5 ms of a 2 ms budget.

## Why

**1.** A `CollectionId` is declared once and is the same in every open document, so by itself
it names a kind of thing and not a thing. Each of the five intents comes from an adapter
that shows one document and knows which. `SelectionEdited`, the transition and
`SnapshotDerived` could be told apart by generation or epoch, and are changed anyway: 0003
D5.4 has an adapter treat a `from` it does not know as `Rebuilt`, and without the document a
transition that is *broken* looks the same as one that is *for the other window*. One rule
is also less to remember than a rule and three proofs that it is not needed.

**3.** 0001 D4.4 keeps realisers from branching on a hint where the plan should have spoken.
That an operation can cost the user something is a hint to a planner and a fact to the store,
which acts on it identically everywhere. So the fact gets a method where the declaration is.
The hints crate is in every realiser's closure already, through ui-model; what the rule
forbids is the direct edge, and none is added. An edge from the store alone would also have
obeyed the letter, and would have let the store read prominence and icons.

**4.** Two smaller answers were considered. *The realiser does it itself, and the store is
told for form's sake*: then the store's check decides nothing, and the same action behaves
differently by the route it came. *Scenes are store state* (a set of open ones): then the
store must be told when a window is closed, and "present it again", which should raise the
window, changes no state and so says nothing. An event in the turn has neither fault, and
the store does not learn which role Close is, a hint it may not name. The bring-forward case
has the same shape, which is a sign that the channel is the right one.

**5.** `Platform` is a value and never a `cfg` (0001 D1.3), and no `cfg` tells KDE from
GNOME. It is a required argument because every default would be wrong on three platforms.

**6.** The worker cannot read the store, so whatever it needs must be in the request. All
three requests need the same things, and naming them once keeps `Ingest` from lacking what
`Present` has. That is how the gap arose.

## What was checked

- **Compiled and tested in the crate itself**, 2026-12-25, rustc 1.97.0; there is no separate
  sketch. New tests: two documents, one sorted, filtered, selected, expanded and navigated,
  the other untouched; a sort during a listing, with the older epoch's answer dropped; an
  operation, a parameter and an action withheld from one platform, on that one and on
  another; `CarryOut` and `BringForward` once each and gone when the document closes; an
  answer that is not there yet when the executor is handed the effects.
- **Two adapters were written from the documentation of `collection` alone**
  (`crates/diogenes-store/tests/toy_adapters.rs`): a tree told of removals and insertions
  apart, as Qt's is, and a list of one folder, as GTK's is. Each toolkit stand-in asks every
  question it can between notifications. Both work. The documentation lacked four things,
  now in it: what to answer between two parents' splices and between a removal and its
  insertion; how a folder-at-a-time view learns that its folder changed; when expansion must
  be asserted again; the order of work within a turn.
- **Freeing** (release build, 4-vCPU sandbox, 10⁶ entries, single runs): installing a
  successor 5.0 ms before and 0.2 ms after; dropping a snapshot and its table 5.4 ms before
  and 0.1 ms after; closing the document 4.0 ms before and 0.1–0.2 ms after, with one run of
  7.2 ms among four, taken for the scheduler's and not explained.
- **Read:** the cited sections; `diogenes-plan`'s four `…ActionEffect` enums; the manifests of
  `diogenes-ui-model` and `diogenes-ui-hints`.

**Not checked:** any toolkit; whether M1.G's worker is served by `DerivationBasis` in
practice; any claim on macOS or Windows.

## Consequences for other areas

- **M1.A.** Declare only observables that are about the app, or derive them as item 2 says.
- **M1.F.** Raises `Consequence` from `is_destructive`. `Presents`, `RoleDefined` and the
  `offered_on` checks are written.
- **M1.G.** The worker's requests are item 6's. A re-projection (0003 D6.4) uses the same basis.
- **M1.J and every composition root.** `StoreState::new` takes the platform.
- **M1.K, M1.N.** A gesture only dispatches; the plan node's effect is done on `CarryOut`.
- **M1.L, M1.O.** Match transitions by document and collection; the module documentation of
  `diogenes_store::collection` says how to replay several splices.
- **Motion A** before M2.H (observables) and M3.C (facts).

## Deferred / open

1. **Motion A.** Above; the provisional choices are in items 2 and 4.
2. **Should a script's open take the front?** `BringForward` follows every origin. *Settled
   by* M4, when a script first opens something. *Until then:* yes, as 0013's table reads.
3. **A selection restored by the toolkit in 2.7 × 10⁵ ranges** (`ReplaceAll`) took 1.6–2.1 ms,
   the whole of `UPDATE_BUDGET`. No gesture makes one; a toolkit that reports its selection
   back after a sort might. *Settled by* M1.O's measurement. *Until then:* adapters do not
   report what they are given (0003 D6.6).

## Revisit if

- An app is found reading `only_document` for anything but an observable.
- `StorePlatformRequest` gains a third variant that only repeats a change of state.
- An idiom rule and the store come to need different answers from `is_destructive`.
- A definition declares two collections for one document.

## Amendments

### 2026-12-25: by 0021

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

1. **Item 1.** Of a document that is new, a realiser also reads `StoreView::opening`, to choose its
   window. Item 1.2 stands: the store knows no window.
2. **Item 4, `BringForward`**, in a window that holds several documents, also selects that one's tab.
3. **Motion A.** Its judge should weigh that the store has no window, so that "the window's" is an
   answer with a price (0021 "Consequences"), and what 0021's amendment 9 found: "nothing is open" is
   true of the app and not of a window, and an empty window beside a full one shows that.

### 2026-12-25: by 0025

4. **Items 2 and 4b, "Motion A"**, are settled by 0025: an observable declares whether it is the app's or a document's, a toggle is
   the app's, and a fact is computed when asked for. `StoreView::only_document` is gone.

### 2026-12-26: by 0045, as built by M3.B

5. **Item 7** is done as it asks: the store holds each setting's value from before the first input on, `FromSetting` reads it, and a folder that nobody has chosen is still a refusal that names the parameter.
