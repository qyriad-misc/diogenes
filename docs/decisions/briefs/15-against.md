# Motion 15, brief against the proposition

**Position.** Giving document state one value per document is right, but the proposition records the
scope in a run-time field, updates only the documents an input "touched", gives toggles to documents,
and stores facts only while they are shown; each of those four choices yields a wrong value somewhere.
I champion a synthesis: **scope by type** (`AppObservable<T>` and `DocumentObservable<T>`), with
**every open document re-derived on every input**, **"no document" as a context the plan can name**, and
**toggles that belong to the app alone**. **Facts are not observables**: they are answers to a request,
computed from the existing publication, for a panel or a script alike.

## What the proposition gets right

- App and document are the scopes needed now. The definition should state which one applies.
- `ChangeSet` must name `(document, key)`, and a window or tab reads through the document it houses.
- Fact values can need the archive, so they are computed off the UI thread.
- Its well-formedness check already runs in const evaluation (0015 D1). *Inside a definition*, a type
  therefore buys little over a declared scope. The type earns its place in the code that *reads*.

## The four faults

### 1. "The documents that the input touched" cannot be known

`derive_observables` reads the store *and the application's own state* (`&self`, 0011 D2). The library
can see which document an input names. It cannot see which documents' answers depend on what the input
changed. 0011 states the present guarantee as "restated from current state … never stored, so no fact
has two copies to keep in step". Deriving a subset breaks it: every value left out is a stored copy.

**Failure A: GNOME, two windows; the same on Windows.** `outer.zip` is open. The user opens
`inner.zip` from inside it, which gives a second document in a window of its own
(`DocumentLocation::Nested { outer, entry }`, `crates/diogenes-store/src/open.rs`). They change
`inner.zip`, and the job ends. `outer.zip` now needs updating, and its window should show a notice.
The input was a `JobEnded` for a job whose `JobWork::document` is *inner*. Outer was not touched, so its
notice stays hidden. Both windows are on screen, and the one that warns of unsaved work is wrong until
the user happens to click in it. (M5.C has not built nesting yet; the location type exists.)

The same happens when a document predicate reads a setting: a change of setting names no document
(0017 item 7 puts settings in `StoreState`).

The proposition can be patched with a `scope.touch(document)` call or a declared list of dependencies.
The first is a rule each app can forget silently. The second is the reactive graph that 0003 D7.1
declined.

**The saving is not needed.** 0003 D2.1 bounds state "by the central definition *and by the user's
gestures*", and open documents are gestures. I measured 20 predicates per document, each reading
`selection_summary` and `location` through the real `StoreView` and comparing with a kept value
(release build, rustc 1.97.0, this sandbox, 300 rounds):

| Open documents | Median | Worst | Share of the 2 ms budget (median) |
|---|---|---|---|
| 1 | 0.3 µs | 1.2 µs | under 0.1 % |
| 10 | 3.7 µs | 19 µs | 0.2 % |
| 100 | 51 µs | 131 µs | 2.5 % |
| 1,000 | 835 µs | 907 µs | 42 % |

This is a stand-in. It omits the key lookup by id and the cost of whatever a real app computes. A
thousand open archives would mean a thousand windows, or tabs on KDE. A test at 100 documents holds the
line. If it ever fails, partial derivation can be added behind the same signature.

### 2. A window without a document has no answer

This defect exists today. Row 4 of 0021's placement table passes over an empty window that is asking,
so an empty window can stand beside a full one. 0021 amendment 9 reports that on GNOME "that window went
blank", because `nothing-open` is about the app. Both realisers now work around it by keeping whatever
page the window had (`KdeSceneWindow::show`, "It keeps the page it has"). The amendment adds that **New
Window (M2.I, M2.J) "needs the answer first"**.

**Failure B: KDE and GNOME.** One archive is open. The user chooses File > New Window. Under the
proposition `nothing-open` has two possible scopes, and both fail:

- `OfTheApp`: false, because an archive is open. The new window has no placeholder and no Open button.
- `OfADocument`: "no value where there is none". The window has no document, so the condition has no value.

The motion asks "what a context with no document shows". The proposition answers for actions
(disabled) and leaves placeholders unanswered. "This window has no document" is known to the realiser and
to nobody else, since the store has no window. So it must not be an observable. The definition should name
the *occasion*, and the realiser should recognise it. Row 14 of `vocabulary-findings-m1.md` asks for the
same fact ("What a placeholder stands for: no document, or an empty one"); macOS infers it today.

### 3. A view option is not a property of an archive

The proposition gives a toggle to the document. On KDE the plan may instead have the realiser keep "one
for the window" and apply it "to each document it houses".

- **It resets.** A new document starts from `initially`. A GNOME user who shows the details and opens a
  second archive finds them hidden again. GNOME's own archive manager does the opposite. File Roller
  stores `view-sidebar` in GSettings
  ([callback](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window-actions-callbacks.c),
  `fr_window_activate_view_sidebar`), and every window connects to `changed::` on that key
  ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c)). There is one
  value, and all windows follow it. Ark also keeps one stored value: a new part reads
  `ArkSettings::showInfoPanel()`, and a closing one writes it
  ([part.cpp](https://github.com/KDE/ark/blob/master/part/part.cpp)).
- **It gives a realiser state and a rule.** On KDE, two windows have different values and a tab is
  detached or merged (0021 item 5). Which value wins? The store cannot say, since no intent reports the
  move. A realiser that settles it "holds a rule" (0001). A script reading document B gets a value that
  depends on which window B was dragged through.
- **It makes one definition mean two things.** A toggle would be per document on three platforms and per
  window on the fourth, in state that scripts read.

### 4. Facts "kept only while something shows it", and yet readable by scripts

These two sentences of the proposition contradict each other.

**Failure C: macOS, and D-Bus on both Linux desktops.** The archive manager sketch declares AppleScript's
`file count` of an archive as `AutomationPropertySource::Fact { sheet: FACTS, fact: "files" }`
(`crates/diogenes-ui-model/tests/archive_manager_sketch.rs`). A script asks for it with no details panel
showing. The fact is not kept, so the script gets nothing, or its answer depends on whether a panel is
open.

**A declared subject also splits the sheet.** `FactSheetDeclaration` is "declared once and shown by any
`DetailPart`, so that the two never drift apart". In the sketch the *same* sheet, `archive-facts`, serves
the panel (`SelectionElseDocument`) and the Properties window (`Document`). If a fact is `OfADocument` or
`OfASelection`, then "size" must be declared twice, or `SelectionElseDocument` cannot be written. The
subject belongs to the asker, where `DetailPart::describes` already has it.

## The alternative

### Vocabulary (`diogenes-ui-model`)

```rust
// Canonical, prefixed names. `Observable<T>` goes away: it would hide the choice.
pub struct AppObservable<T>      { /* AppObservableId */ }
pub struct DocumentObservable<T> { /* DocumentObservableId */ }

pub struct AppObservableDeclaration {
    pub id: AppObservableId, pub value: CellValueType,
    pub source: ObservableSource,          // DerivedByApp | ToggledByUser { initially }
    pub offered_on: PlatformSet,
}
/// No `source`: a document's observable is always derived. A document's toggle cannot be written.
pub struct DocumentObservableDeclaration { pub id: DocumentObservableId, pub value: CellValueType, pub offered_on: PlatformSet }

pub enum ActionAvailability {
    Always,
    WhileApp(AppObservable<bool>),
    /// Of the document the action would act on. Where there is none: not available.
    WhileDocument(DocumentObservable<bool>),
}
pub enum PlaceholderOccasion {
    /// The window or tab holds no document. The realiser knows; no observable says it.
    NoDocument,
    While(DocumentObservable<bool>),
}
// ActionEffect::Toggles(AppObservable<bool>)
// NoticePart::shown_when: DocumentObservable<bool>
// AutomationPropertySource::{AppObservable(..), DocumentObservable(..), Column, Fact, Setting}
```

`NOTHING_OPEN` is deleted from the archiver, and its placeholder says `NoDocument`. One well-formedness
check remains: an automation class for the application may not read a document's observable. Plans
carry the erased id of either family, so 0001 D2.2 stands.

### Store

```rust
pub trait StoreApplication: Any + Debug + Send {
    // perform, compute_param, notice: unchanged
    fn derive_app_observables(&self, out: &mut AppObservableWriter<'_>);
    /// Called by the library for every open document, on every input.
    fn derive_document_observables(&self, document: DocumentId, out: &mut DocumentObservableWriter<'_>);
}
impl StoreView<'_> {
    pub fn get<T: ObservableValue>(&self, key: AppObservable<T>) -> T;
    /// `None`: the document is not open.
    pub fn get_of<T: ObservableValue>(&self, document: DocumentId, key: DocumentObservable<T>) -> Option<T>;
}
impl ChangeSet {
    pub fn contains<T>(&self, key: AppObservable<T>) -> bool;
    pub fn contains_of<T>(&self, document: DocumentId, key: DocumentObservable<T>) -> bool;
}
```

The one derivation pass per input stays (0011 D4.7). It is split into two methods so that the *library*
owns the loop and no app can forget a document. The cost is a fifth trait method, which I concede.
A new document's bits are all set, and a closed document's values go with it. `only_document()` is
deleted.

**What the types buy.** With one `Observable<T>`, `view.get(ANYTHING_SELECTED)` compiles, and `get`
returns a plain `T`. For a document's key it must invent `false` or panic. Both realisers make that
unscoped call today, for the sensitivity of actions and for finding the placeholder. With two types
each such read of a document's key is an E0308 until it says *whose*. That is the mistake 0021 warns of ("Nothing may assume one
document for a window on KDE"), and the compiler finds it.

I compiled a toy of these shapes. The unscoped read fails with E0308; deriving only the touched document
leaves failure A's notice stale, and deriving all corrects it; `NoDocument` holds for an empty window
beside a full one.

### Realisers

One question for each window or tab: `shown: Option<DocumentId>`. `WhileDocument(k)` is
`shown.and_then(|d| view.get_of(d, k)).unwrap_or(false)`, and `NoDocument` is `shown.is_none()`. When the
current tab changes, or a tab moves, the KDE realiser re-reads for the new `shown`. No store input is
needed, because nothing in the store changed.

### Toggles

A declared toggle is the app's: one value, stored by the library, read by scripts from the application,
and remembered through M3.B's settings path. All windows follow it, as in File Roller. For 0015
Deferred 3, `DetailPart` gains `shown_while: Option<AppObservable<bool>>`, which connects the toggle to
what it shows.

**The cost:** on KDE and macOS, users can expect one window's panel to change alone. Dolphin's panels are
docks of a window, and in Ark a toggle does not reach a part that is already open. There I am less
native while two windows are open. If the owner minds, the remedy is to leave that panel's visibility to
the toolkit's own window state, undeclared, which is what 0015 Deferred 3 already does "until then". It
is not a document-scoped toggle, which would match neither app.

### Facts: a request, with two kinds of asker

```rust
/// Runs on a derivation worker or an automation thread; never on the UI thread.
pub trait StoreFactSource: Send + Sync + Debug {
    fn facts(&self, sheet: FactSheetId, basis: &FactBasis, cancelled: &CancelFlag) -> Vec<(FactId, StoredCellValue)>;
}
#[derive(Clone)]
pub struct FactBasis {
    pub publication: Arc<DocumentPublication>,   // 0003 D8.1; holds the entries and a SelectionRef
    pub session: Option<ArchiveSessionFacts>,
    pub subject: FactSubject,                    // Document | Selection, resolved from DetailSubject
}
Intent::FactsShown  { document: DocumentId, part: PartId, shown: bool },
Message::FactsDerived { document: DocumentId, part: PartId, revision: u64, values: Vec<(FactId, StoredCellValue)> },
```

- **A panel** says that it is shown. The store requests facts when the publication's revision moves, with
  at most one request in flight for each part and the newest winning, as 0003 D7.3 has it for snapshots.
  An answer with an old revision is dropped. Values go when the part does.
- **A script** calls the same function, on its own thread, over `StoreInbox::publication(document)`. No
  panel is involved. An Apple event arrives on the main thread, so macOS should suspend the
  command and answer from a worker, as 0006 D5.3 does for verbs that start jobs. Whether a plain property
  read can be suspended the same way is for spike S2's successor to show; the proposition has the same
  question to answer.
- **At 10⁶ selected entries** making the basis is O(1), because `SelectionRef` holds ranges behind an
  `Arc`. The number of items and their size come at once from `SelectionSummary`; the worker does the
  rest. `SelectionElseDocument` is decided in the turn by `summary.rows == 0`.

This part stands alone. If the judge wants facts in a motion of their own, the observable half does not
change.

## The judge's seven points

| # | Answer |
|---|---|
| 1 | Two scopes, as two handle types and two declaration types |
| 2 | Values are kept with the document; all open documents are derived; `(document, key)` in `ChangeSet`; a scale test at 100 documents |
| 3 | `shown: Option<DocumentId>` for each window or tab; `NoDocument` is a named occasion |
| 4 | The app's, one value, remembered; 0015 Deferred 3 gets `shown_while` |
| 5 | A requested answer, computed by `StoreFactSource`; the subject is the part's, not the fact's |
| 6 | Application: app observables and settings. Document: its observables, and its facts whether shown or not. M4.A carries the reads, M4.C the emitters |
| 7 | **Now:** the types, `get_of`, `NoDocument`, both realisers' reads. M2.H: `anything-selected`. M2.I/J: New Window. M3.C: facts and `shown_while` |

**Why not a third scope, "a view of a document"?** No platform's plan shows a document twice, and 0021
gave the store no window to hang a view on. If that changes, a third type makes the compiler list every
site to revisit.

## What was checked

- **Read in the repository, 2026-12-25:** 0011, 0015, 0017 and 0021 whole or nearly so; the cited
  sections of 0002, 0003 and 0006; the crate files named above.
- **Read, not run:** File Roller and Ark at the links;
  [dolphinmainwindow.cpp](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp) for its
  docks.
- **Run:** the benchmark and the toy, in
  `/tmp/claude-0/s/696068242576/scratchpad/litigation/m15against/` (will not last).
- **Not checked:** any of this in a running window; Windows' or macOS's own treatment of a details pane
  across windows; `StoreFactSource`, which is a sketch and was not compiled.
