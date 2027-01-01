# Decision 0025: An observable says whose it is, every open document is restated on every input, and a reader says which document it stands in

## Status

Decided 2026-12-25; litigated (motion 15; briefs `briefs/15-for.md`, `briefs/15-against.md`). A
synthesis. It is the "Motion A" of `0017` items 2 and 4b, and settles `0015` Deferred 3 and `0021`
amendment 9 (New Window's question).

| Question | Outcome | Nearer to |
|---|---|---|
| Scopes, and how stated | two, declared: the app, a document | for |
| How a value is read | one read that always takes the document, or `None` | for |
| Which documents are derived | all, on every input | against |
| Shape of the trait | four methods; the writer offers each document | for |
| "There is no document" | never an observable: a word of the vocabulary, for placeholders **and for actions** | both; the second half is the judge's |
| Toggles | the app's only | against |
| Whether a pane is shown | not in the store | for |
| Facts | not observables; computed on request, for a pane or a script alike | against |

## Decision

### 1. Vocabulary (`diogenes-ui-model`)

```rust
// app.rs
/// What an observable is about.
pub enum ObservableScope {
    /// One value, whatever is open.
    OfTheApp,
    /// One for each open document. It comes and goes with the document.
    OfADocument,
}
pub enum ObservableSource {
    DerivedByApp { scope: ObservableScope },
    /// The app's, always (item 4).
    ToggledByUser { initially: bool },
}
impl ObservableDeclaration {
    /// A yes-or-no the app derives. `scope` has no default, because either would hide a choice.
    pub const fn new(id: ObservableId, scope: ObservableScope) -> Self;
    pub const fn scope(&self) -> ObservableScope;      // a toggle's is `OfTheApp`
}

// action.rs
pub enum ActionAvailability {
    Always,
    /// Wherever there is a document to do it to.
    InADocument,
    /// While this holds, of the document the action would act on if it is a document's.
    When(Observable<bool>),
}

// scene.rs
pub enum PlaceholderCondition {
    /// The window or tab holds no document, whatever else is open.
    NoDocument,
    While(Observable<bool>),
}
pub struct PlaceholderPart { pub shown_when: PlaceholderCondition, /* … */ }   // `new`: While(UNSTATED)
```

`NoticePart::shown_when` stays an `Observable<bool>` of either scope: an app's shows in every window.
`Observable<T>` stays one type.

**Well-formedness**, in const evaluation (0015 D1), each a `DefinitionProblem` that names the ids:

1. `ObservableOfAnotherScope`: an automation class for the application reads only `OfTheApp`; one for a
   document only `OfADocument`; one for an item reads no observable.
2. `WayOutNeedsADocument`: the `way_out` of a `NoDocument` placeholder is an action that is `InADocument`
   or `When` a document's observable. It would always be shut.
3. `FactOutsideDocument`: an automation class for the application reads a fact.

**Conformance**, C14, in each platform's checks: an action that is `InADocument`, or `When` a document's
observable, is in no place that has no document. Today that means: on GNOME its group is `Win` and not `App`.
A Dock menu, a jump list or a tray menu joins the check when a plan gets one.

**Plans** carry `PlanPlaceholderCondition { NoDocument, While(ObservableId) }` in `diogenes-plan`, in place of
the placeholder's `shown_when: ObservableId`. On macOS a `NoDocument` placeholder is not realised, by
`macos.part.no-window-without-a-document`, which stops inferring it from `way_out`.

**The archiver**: `NOTHING_OPEN` is deleted; its placeholder says `NoDocument`. `ENTRY_CAN_BE_OPENED` is
`OfADocument`. No observable may say "a document is open": the toy's `DOCUMENT_OPEN` and the sketch's
`ARCHIVE_OPEN` become `InADocument`.

### 2. The store

```rust
impl StoreView<'_> {
    /// `document`: the one the reader stands in; `None` where there is none. An app's observable is
    /// the same for each. A document's is its initial value (`false`, or absent) for `None` and
    /// for a document that is not open: it enables and shows nothing.
    pub fn get<T: ObservableValue>(&self, key: Observable<T>, document: Option<DocumentId>) -> T;
    /// The one answer to "can this be used here?", for the store's own check and for realisers.
    /// `offered_on` included. `InADocument` wants a document that is open.
    pub fn is_available(&self, action: ActionId, document: Option<DocumentId>) -> bool;
}   // `only_document` is deleted. `StoreHandle::read` takes the document too.

impl ChangeSet {
    /// Did what `StoreView::get` answers for the same arguments change?
    pub fn contains<T>(&self, key: Observable<T>, document: Option<DocumentId>) -> bool;    // and `contains_id`
    /// `None`: an app's.
    pub fn iter(&self) -> impl Iterator<Item = (Option<DocumentId>, ObservableId)>;
}

// StoreApplication keeps its four methods; still called once for each input, last.
fn derive_observables(&self, out: &mut ObservableWriter<'_>);

impl ObservableWriter<'_> {
    pub fn view(&self) -> StoreView<'_>;
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T);                 // OfTheApp
    /// Every open document, oldest first.
    pub fn each_document(&mut self, derive: impl FnMut(&mut DocumentObservableWriter<'_>));
}
impl DocumentObservableWriter<'_> {
    pub fn document(&self) -> DocumentId;
    /// The whole store: what is true of one document may follow from another.
    pub fn view(&self) -> StoreView<'_>;
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T);                 // OfADocument
}
```

1. **A document's values live in its `DocumentState`**, begin at `initial_value`, and go with it, their
   bits in the `ChangeSet` included.
2. **`each_document` visits all of them, on every input.** It is not told what the input was about.
3. `set` in the wrong scope is refused with `ObservableNotWritten`, saying which writer to use. If a
   definition has derived observables of a document, a document is open, and `derive_observables` did not
   call `each_document`, the store writes a new `StoreDiagnostic::DocumentObservablesNotDerived`, once.
4. `Flow::action` asks `is_available(action, context.document)`: an action is judged by the document it
   was invoked in, whichever window is in front.
5. **The writer looks up the position after the last one written first**, and searches only if that is
   another observable. This is part of the ruling, because without it the cost at 100 documents is about double.
6. **Work over jobs is done before the loop.** `StoreView::jobs` has the ended ones too, so a predicate that
   goes through them once for each document costs documents × jobs. Collect the busy documents first.

**Cost, held by a test.** `crates/diogenes-store/tests/many_documents.rs`, alone in its binary as `scale.rs`
is: 100 open documents, 32 derived observables each, 200 inputs with every value changing and 200 with none;
no `update` over `UPDATE_BUDGET`, by the method of `0003` item 46. Not promised at 1,000 (see "What was
checked").

### 3. The realiser

One question for each window, or each tab: `shown: Option<DocumentId>`, which it already keeps.

| It shows | By |
|---|---|
| an action's sensitivity | `is_available(action, shown)` |
| a notice, a placeholder's `While(k)` | `get(k, shown)` |
| a `NoDocument` placeholder | `shown.is_none()` |

1. **When `shown` changes, read everything again**, whatever the `ChangeSet` says. That is a document placed in
   an empty window, `InsteadOf`, a change of the current tab, a detached or merged tab, the last tab closed.
   Nothing in the store changed, so no input is dispatched. Otherwise read again what
   `changed.contains(k, shown)` names. `InADocument` changes only with `shown`.
2. The window's document is passed, never the front one's. One menu bar (macOS) passes the document
   of the window its action is aimed at, when AppKit asks.
3. Placeholders are tried in the order declared; the first that holds is shown. The workaround in both
   realisers ("it keeps the page it has") is deleted.

| Case | KDE, two tabs | GNOME and Windows, two windows | macOS |
|---|---|---|---|
| `a.zip` has a selection, `b.zip` none; the selection in `a` is cleared | current `a`: Extract goes grey. Current `b`: nothing; read again on going to `a` | `a`'s window greys its own; `b`'s finds nothing in its document's bits | asked at validation, for the target window's document |
| New Window while `a.zip` is open | `NoDocument`: the welcome page with Open… | the same (Windows: when M3.F adds the command) | there is no window without a document |

### 4. Toggles, and panes that are shown or hidden

1. **`ActionEffect::Toggles` flips one value of the app's.** All windows follow. It lasts as long as the process.
2. **What should outlive that is a setting.** Whether an action may flip a `Flag` setting is for the settings
   ruling that is due before M3.B.
3. **There is no document's toggle.** The type cannot say it. No app here wants one; the decision that brings the first
   adds the scope to `ToggledByUser`.
4. **Whether a pane is shown is never an observable** (`0015` Deferred 3: its interim rule is now the rule). It is
   like how wide the pane is. The plan offers the platform's own command (`ToggleUtilityPane` on GNOME, the
   dock's `toggleViewAction` on KDE, `toggleInspector(_:)` on macOS). It is the window's, so on KDE it stays as
   it is when the tab changes. Where a platform remembers it (KDE's window state, a `GSettings` key, an autosave
   name) is that platform's, with M3.G and M3.H; a new window begins as the last one was left. Until that is
   built, it begins as the plan says. Scripts do not see it, as they see no window (`0021`).

### 5. Facts

A fact is not an observable. It is an answer, computed when somebody asks.

```rust
// diogenes-ui-model
pub enum DetailDescribes { Nothing, TheDocument, TheSelection }
impl DetailPart { pub const fn describes_now(&self, anything_is_selected: bool) -> DetailDescribes; }

// diogenes-store, remote/publication.rs: two fields more
pub struct DocumentPublication { /* … */ pub location: DocumentLocation, pub session: Option<Arc<ArchiveSessionFacts>> }

// diogenes-store, fact.rs
pub enum FactSubject {
    Document,
    /// The one that is selected, or that a script asks about.
    Entry(EntryId),
    /// Two or more. `summary` is kept current by the store, so counts and total size need no visit.
    Entries { selected: SelectionRef, summary: SelectionSummary },
}
#[derive(Clone)]
pub struct FactBasis { pub publication: Arc<DocumentPublication>, pub subject: FactSubject }

/// The application's, given to `DerivationWorkers::new` as `EntryPresentation` is, and to the automation
/// endpoint. Never called on the UI thread. It opens no file (0003 D7.5).
pub trait StoreFactSource: Debug + Send + Sync {
    /// A fact that is left out is absent, and is not shown (0002 D1).
    fn facts(&self, sheet: FactSheetId, basis: &FactBasis, cancelled: &AtomicBool) -> Vec<(FactId, StoredCellValue)>;
}

Intent::FactsWatched   { document: DocumentId, part: PartId, watched: bool }
Effect::DeriveFacts(FactRequest)                    // { part, sheet, basis }
Message::FactsDerived  { document: DocumentId, part: PartId, revision: u64, values: Vec<(FactId, StoredCellValue)> }
impl StoreView<'_> { pub fn facts(&self, document: DocumentId, part: PartId) -> Option<&[(FactId, StoredCellValue)]>; }
StoreTurn::facts_changed: Vec<(DocumentId, PartId)>
```

1. **The declaration does not change.** Whose facts they are is on the *part* (`DetailPart::describes`), since
   `SelectionElseDocument` shows one sheet for both. What a fact is of several entries is the application's to
   compute: a size is their sum, a modification date is left out.
2. **Watching.** A realiser reports that a part has come into view for a document, and that it has gone: the pane
   opened or closed, the tab changed, the Properties window opened. The store asks for facts then, and whenever
   the document is published while watched. The store reads the part's subject through `describes_now`, which
   names no hint type (`0017` item 3).
3. **Latest wins.** One in flight for each `(document, part)`; a newer request cancels the older; an answer whose
   `revision` is not the last one asked for is dropped (`0003` D7.2–D7.3). The old values stay until the new
   arrive, and go when the part is no longer watched or the document closes. `Nothing`, or a wrong value type
   (diagnosed), is no value.
4. **At 10⁶ selected entries** the basis costs O(1). "1,000,000 items" and the total size come from `summary`.
   A heading that counts the items is the platform's, from `selection_summary` and
   `CollectionDeclaration::item`. Another sum over the entries may be made, on the worker, looking at `cancelled`.
5. **A fact that needs the disk is a job's to find.** It reaches the source through `ArchiveSessionFacts`. The
   proposition's "it may need the archive" is not adopted: `0003` D7.5 makes anything that touches an archive a job.
6. A document is published when its session facts change, too.

### 6. Scripts

| Read | From | On |
|---|---|---|
| an observable `OfTheApp`, a setting | the application | one store turn (`ARCHITECTURE.md` C14, provisional) |
| an observable `OfADocument` | that document, whether or not it is in front | the same turn's read, `get(key, Some(document))` |
| a fact, in a document's class | `FactSubject::Document` | the caller's own thread: `StoreInbox::publication` and `StoreFactSource`. No pane need be open, no turn is taken |
| a fact, in an item's class | `FactSubject::Entry` | the same |

Facts of the selection have no property: a script reads the selected items, and each one's facts. An endpoint whose
platform calls it *on* the UI thread (Apple events) hands the call to a worker and defers its reply (`0003`
D8.3). M4.A carries the reads, M4.B the declarations, M4.C the emitters.

### 7. What changes, and when

| When | What |
|---|---|
| **Now, before M2.H** | items 1 to 3 whole, with checks 1–2 and C14; the four plans; both realisers' reads; the archiver's two observables; `many_documents.rs`; a test in which an input about a nested document changes a value of its outer one; a test that `None` disables |
| M2.H | `ENTRIES_ARE_SELECTED`, `OfADocument`; "Extract All" kinds of action are `InADocument` |
| M2.I, M2.J or M2.N | New Window, which needs nothing more; reading again on a change of tab |
| M3.A | the fact worker, `fact.rs`, the publication's new fields |
| M3.C | the sheets and the first `DetailPart`; check 3; the archiver's `StoreFactSource` |
| M3.G, M3.H | watching; the pane's command and where it is remembered |
| M4.A–C | item 6 |

## Why

**Why the scope is declared and not a type.** Two types find one mistake that one type does not: reading a document's
value without saying whose. Making the document a required argument finds it too, for realisers and apps alike,
and also in code that holds erased ids, as plans do: both realisers rebuild a handle with
`Observable::new(page.shown_when)`, where a second type would have to be chosen by looking at the declaration
again. What types find in addition is a `set` in the wrong writer; the store refuses that and says so the first time the
line runs, as it does for a wrong value type today. Neither design finds the *wrong* document passed. For that remainder,
types ask for a second variant in `ActionAvailability`, `AutomationPropertySource` and each condition.

**Why all documents, every time.** `0011` D2 promises that an observable is "restated from current state",
with no second copy to keep in step. A value left alone because the input was about something else is
such a copy. The *for* brief's rule for choosing (all of them after any call of the app's `&mut self`, else the one the
input names) is sound, unlike the strawman's "touched". But it holds only if a document's derivation cannot see another
document, so it forbids a true statement: "an archive opened from inside this one has changes" is about the outer
document and follows from the inner. It also has to be defended by a test and by the absence of interior
mutability. What it saves was measured: about 0.1 ms at a hundred open archives. That does not buy a rule.

**Why a closure and not a fifth method.** The four methods are the seam (`0011`, and the motion's own terms). The
opposition's reason for a fifth is that no app can then forget the loop. The diagnostic of item 2.3 says so instead.

**Why `InADocument`.** Both briefs saw that "nothing is open" is not the app's to say of a window, and cured
placeholders only. The same fault stands on the other side: our two test definitions each declare an observable for "a
document is open", and the sketch enables Extract Here, Extract To, Test and Properties by it. As a document's
observable it would be a constant that every app writes out; as the app's it lights Extract in an empty window.

**Why no document's toggle.** The one case in hand is a pane, and neither brief thinks a pane's visibility belongs to
an archive. With such a toggle, opening a second archive would hide what the user had just shown, and on KDE the
pane would jump when the tab changes. The *for* brief itself refuses "at most one document" and a third scope because
nothing wants them; the same holds here.

**Why facts are settled here and not in a motion of their own.** The briefs agree on nearly everything: not
observables, the subject on the part, a report of what is shown, latest wins, O(1) at 10⁶. They differ on whether the
vocabulary says what a fact is over several entries. It need not: that is computed once, for all platforms, by code
that has the subject in its hand.

## What was checked

All on 2026-12-25.

- **Built and run**, in a scratch copy of this tree (rustc 1.97.0, release): items 1 and 2 on the real
  `diogenes-ui-model` and `diogenes-store`, without `InADocument`, `is_available`, `PlaceholderCondition` and
  the well-formedness checks. The borrow in `each_document` works with `&mut self` and a closure. Opening a nested archive changes a
  value of its *outer* document, in the change set as well; `None` reads `false`. The types of item 5
  compile and are `Send`; no fact was derived. The existing test suites were not run against it.
- **Cost of a whole `update`** with 32 observables for each document, 500 inputs, on a 4-vCPU sandbox that was busy with other
  work (load 6–9). Medians, µs:

  | Open documents | lookup as today | with item 2.5, none changes | with item 2.5, 30 of 32 change |
  |---|---|---|---|
  | 1 | 0.9–1.1 | 0.4 | 0.6 |
  | 10 | 10–12 | 4 | 7 |
  | 100 | 160–204 | 57 | 100 |
  | 1,000 | 1,850–2,480 | 840 | 1,670 |

  At 100, 99 % were under 0.18 ms with item 2.5. Single runs reached 4–5 ms, the scheduler's tick on a loaded
  machine, which is why the test uses item 46's method. At 1,000 the tail is over budget.
- **Nested**: `DocumentLocation::Nested { outer, entry }` is in `crates/diogenes-store/src/open.rs`.
- **Dolphin** ([main window](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp),
  [action handler](https://github.com/KDE/dolphin/blob/master/src/views/dolphinviewactionhandler.cpp)), read: on a
  change of view the window's one set of actions gets `setCurrentView` and is then updated; "hidden files" reads the current
  view; panels are docks with `toggleViewAction`. The *for* brief is right on each.
- **Ark** ([part.cpp](https://github.com/KDE/ark/blob/master/part/part.cpp),
  [infopanel.cpp](https://github.com/KDE/ark/blob/master/part/infopanel.cpp)), read: a part reads
  `showInfoPanel` when made and writes it when destroyed; for several entries, a count and a sum made by visiting
  each, and the rest hidden. Both briefs are right.
- **File Roller** ([callbacks](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window-actions-callbacks.c),
  [window](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c)), read: the toggle writes the
  `GSettings` key, and every window follows its `changed::`. The *against* brief is right.
- **Apple**: [`toggleInspector(_:)`](https://developer.apple.com/documentation/appkit/nssplitviewcontroller/toggleinspector(_:))
  "Collapses or expands the first inspector";
  [`NSUserInterfaceValidations`](https://developer.apple.com/documentation/appkit/nsuserinterfacevalidations) has
  the target answer "based on the current state of the instance".

**Corrections.** *Against*: 835 µs at 1,000 documents, "42 %", left out the lookup by id, as the brief says; with it, the
store as it stands is at or over the whole budget. *For*: "another archive is busy" is not always "about the app", see "Why". *For*:
its cost table is of a model, and at 100 documents and more the store as it stands costs about twice that. *The motion, and against after it*: facts "may
need the archive"; `0003` D7.5 forbids it.

**Not checked:** any toolkit or any window; macOS and Windows in any form; whether a property read
through Cocoa Scripting can be deferred (spike S2 or M8.Mac-e).

## What the losing side got right

**The opposition**, on types:

- A scope in a field is found wrong when the line runs; a type, when it is written. If wrong-scope diagnostics turn up
  in review more than once, its two handle types are the remedy, and its brief has the shapes.
- `get` answers `false` for a document's key and `None`. That is right for what it enables, and hides a caller who
  passed `None` out of laziness. Its `get_of` returns an `Option` and would not.

**The proposition**, on cost and on toggles:

- Its choice of documents by input is correct where predicates are local, and is ready behind the same signature if the
  scale test fails: `each_document` then skips.
- A toggle about one document is a real thing. Dolphin's hidden files are the *view's*, and two tabs differ.
- `over_several` in the declaration would let a plan know that a fact vanishes when several entries are selected,
  and lay out for it. Here a plan cannot know.
- **A view of a document** is the scope that a selection truly has. Both briefs leave it out, rightly for now.

## Consequences for other areas

- **0002** D3 (`ActionAvailability`), D5 (`PlaceholderPart`), D10.4 (C14) and D10.5 (three checks) are amended.
- **0003** D4, D7.1 and item 37: one value for each key and scope. D8.1: the publication has two more fields.
- **0011** D2 stands at four methods. D5: `get` takes the document, `ObservableWriter` gains `each_document`. Deferred 6
  is measured with one document, as before. Item 19 is history.
- **0015** Deferred 3 is settled by item 4.4. `AutomationPropertySource` is unchanged.
- **0017** items 2 and 4b are settled; `only_document` goes.
- **0021** amendment 9 is settled. Item 3.6 stands: nothing here needs the store to know a window.
- **`docs/research/vocabulary-findings-m1.md`**, row 14: `NoDocument` answers it.
- **The settings ruling (before M3.B)** must say whether an action may flip a setting, and may rely on this: the
  store keeps no other lasting preference.
- **M5.C**: a notice on an outer archive is an ordinary `OfADocument` observable that reads its nested ones.
- **`docs/roadmap.md`**: the row "Which document an observable, or a fact, is about" is no longer provisional.

## Deferred / open

1. **A document's toggle.** *Settled by* the first option that two open archives should hold differently.
   *Until then:* the app's, or a setting.
2. **Whether an open pane in one window should follow another's**, as in File Roller, or be each window's own, as in
   Dolphin. *Settled by* M3.G, looking at what current GNOME apps do. *Until then:* each window's own.
3. **A script's read of a fact on macOS.** *Settled by* a Cocoa Scripting spike that suspends a property read.
   *Until then:* M4.B declares them, and M8.Mac-e reports what it finds.
4. **Whether the reads of C14 deserve a publication of their own** (observables, settings, the list of documents).
   *Settled by* M4.A. *Until then:* a store turn.

## Revisit if

- `many_documents.rs` fails after the lookup of item 2.5 is in, or the app's share passes 5 % of the budget with
  one document open. First remedy: skip documents by the *for* brief's rule, and accept its limit.
- A realiser is found passing the wrong window's document twice.
- A document can be shown twice: a split view, or a second window on one archive. Then selection, sort, filter and
  folder need a view to belong to, and observables follow them.
- An app declares an observable that is constant within a document. A word is missing from the vocabulary.
- A definition wants to know whether a pane is shown.
- A fact's worker is seen to lag behind the arrow keys in a list of 10⁶ entries.

## Amendments

### 2026-12-25: by whoever built the row "Now, before M2.H" of section 7

Nothing above was changed. Where the text was silent, or could not be built as written:

1. **Item 1, "No observable may say 'a document is open'".** The three checks do not catch one that does. A fourth
   was added, `OfferedWithoutItsDocument`: an action that performs an operation on a document (`OperationTarget::Document`),
   or presents a fact sheet, is `InADocument` or `When` a document's observable. So `When` an app's observable for "a
   document is open" is refused, and so is `Always`, which would light the action in an empty window just the same.
   **What it does not catch:** the same observable declared `OfADocument`, which is always true and does no harm
   ("Revisit if" has the case); and an app's observable for "nothing is open" under a placeholder.
2. **Item 1, macOS.** "A `NoDocument` placeholder is not realised" holds where an empty start shows a panel or nothing.
   An app without an Open begins with its window (`MacosEmptyStart::Window`), and there the page is realised, or the
   window would be blank. The plan's own node for the empty start decides; `way_out` does not. For the archiver the
   macOS plan came out as it was.
3. **C14.** GNOME: the group. macOS: also the action that an empty start's panel invokes, which is a place without a document
   today. The KDE and Windows plans have no such place, and say in their documentation that whoever adds one adds the check.
4. **Check 3** (`FactOutsideDocument`) is not built: section 7 gives it to M3.C.
5. **Item 2, `contains`** of a document that has closed is `false`, by item 2.1, although what `get` answers for it may have
   changed. Nobody shows it any more.
6. **Item 2.5.** The search begins after the last one written and goes round, so that an app's observables declared in between
   cost nothing.
7. **Item 3, GNOME's `app.` actions** are read with `None`, though one is *invoked* with the document in front. By C14 no answer
   there depends on it.
8. **Cost**, by `many_documents.rs`: the slowest of 300 inputs with 100 documents took 0.12 ms in a release build with every
   value changing, 0.10 ms with none, and 0.94 and 0.87 ms unoptimised, of the 2 ms allowed.
9. **The archiver's first observable that differs between two archives** is 0024's `ARCHIVE_CAN_BE_OPENED_ANYWAY`: with
   `ENTRY_CAN_BE_OPENED` alone, which is false until M5, no window could have shown that its commands follow its own
   document. Seen on both desktops (`docs/research/gnome-first-window.md`, `kde-first-window.md`).

### 2026-12-26: by M2.H

10. **Section 7, `ENTRIES_ARE_SELECTED`** is false while the archive is being read and if it was not read to its end, also if rows are selected. A job
    cannot address an entry then (0014 item 5), the application would refuse, and nobody is shown a refusal (0011 Deferred 1): the button would do nothing.
11. **Section 7, "Extract All"** is the third action over `extract`. It asks where to, unlike "Extract Here", because nobody has looked at what would land beside the archive.

### 2026-12-26: by M3.C, the archiver's facts

Each fills a gap.

12. **Item 1, check 3** is built as ruled: `FactOutsideDocument`, for a class that represents the application. One for an item may read a fact, by item 6.
13. **Item 5.1, what a fact is of several entries.** Files, folders, size, packed size and their ratio are added up, with what is in the selected folders, since that is what would be extracted. A name, a type, a date, a comment and whether it is encrypted are left out. One selected folder has the sums of what is in it, and its
    own name and date.
14. **Item 5, no sum of a part.** Counts and sizes of an archive are absent until its listing is complete *and* its rows are in the list. The first is true a moment before the second, and in that moment the sheet said "Files: 0" on a hosted runner. The archiver compares the two numbers; it cannot see
    a gap that as many unlisted folders fill. **For whoever next works on `publication_of`:** `PublishedListing::Complete` says "Everything there is, is there", and should wait for the rows.
15. **Item 5.5.** How large the archive file is, and when it was changed, are on no sheet. Only the job could say, and `ArchiveSessionFacts` has neither.
16. **A fact in words** ("Compared 7,000 of 20,000 items so far") is a message of the definition, filled in by the source and given as `Text`. So its numbers are written as in English on every platform. Whoever brings a second language needs a value that holds a message and its arguments (0002 Deferred 3).

### 2026-12-26: by M3.A, item 5 as built

17. **The publication** has two fields more than were ruled: `listing`, how far the reading has come, and `own_headers`. Without them neither a source nor a script can tell "none" from "not known yet", which 0037 items 4.5 and 4.6 want. It is published when either changes, and when the file has moved.
18. **Amendment 14 is settled at the source.** `PublishedListing::Complete` waits until as many entries of *that* listing are in the table as its seal has; folders that only a name implies do not count. A listing with more entries than there can be rows for is `NotToItsEnd`. `StoreView::has_every_row` is the same on the UI thread, and
    **whoever shows a page for an empty archive has to ask it**: `DocumentListing::Complete` comes at the seal, as 0037 item 4.1 rules, a moment before the last rows. The archiver's own counting is gone.
19. **`Effect::DeriveFacts` comes from the running store and not from `update`**: what the facts are about is the publication, which is made after the `update`. It goes to `DerivationWorkers::derive_facts`; `new` takes the source, and `NoFactSource` is for a definition without sheets.
20. **Item 5.2, "whenever the document is published while watched".** Not if nothing that the facts could follow from has changed: a selection says nothing about the archive, nor the comparison of headers about a selection. Else an archive's sizes were added up once more for every arrow key.
21. **Item 5.3.** Each part in view has a thread, and what is declared is a part and not a window's. A source that panics is heard of (`Message::FactsNotDerived`), and asked again at the next change.
22. **Item 5.4, how a source goes through entries:** `FactBasis::visit`, each entry once. The document: all, hidden ones too. A folder that is selected: with what the snapshot has in it, as an extraction takes it. It panics on the UI thread, by 0003 D2.3.

### 2026-12-26: by 0047, the second reading of these

23. **Amendment 15 is overturned.** The job does say how large the archive file is and when it was changed: `ArchiveListingSeal::archive`. The publication gains it as `archive_file`, and both sheets gain the two facts. Not built: M3.P (0047).
24. **Amendment 18:** a listing whose derivation has failed is `NotToItsEnd`, and not `Underway` for ever. Not built: M3.P.
25. **Amendment 20:** where own headers differ, the rows that are marked are a new snapshot, and the facts of a selection are worked out again for it, at most four times in a second.

### 2026-12-27: by M3.P, as built

26. **Amendment 23 is built.** `DocumentPublication::archive_file` is there from `Listed` on, and is `None` again while the archive is read anew. The facts are `archive-size` ("Archive size", new) and `modified`, which was there for an entry and is now also of the archive, in both sheets. In both they stand below "Contents", which says
    of what is missing *below* it why. An archive inside another has the date of the file it was taken out to, which is for M5.C to look at.
27. **Amendment 24 is built, with three things that it leaves open.** A listing whose derivation has failed is `Complete` all the same if every row is there. One that is longer than there can be rows for says `NotToItsEnd` at once, and not only when its job has ended. And where a thread has panicked it stays dead for that document: if the archive is listed anew,
    the worker says `DerivationFailed` once more, or that listing would be `Underway` for ever in its turn. A new thread was not tried, since the numbers of entries must never be used twice in a document (0003 D5) and only the dead one knows how far it had got.
28. **Item 5.5, "3 found".** While own headers are compared, a count is told as "At least 3 found. Compared … so far." where entries differ on two points, as it is at the end (0047, "Faults found").

### 2026-12-27: by M3.E, item 4.4 on KDE

29. **The pane's command** is a catalog action, `show_information_panel`: "Show Information Panel", F11, in View. The name, the icon, the key and the menu are Dolphin's, the words Ark's. No action was planned for it before, though item 4.4 names it.
30. **The panel is there when the app is started for the first time**, as in Ark, where GNOME's and Dolphin's are not. Ark is the nearer app. How much of the window of 846 pixels it leaves to the names was not looked at: M3.H does.
31. **Properties say of what:** "Properties for “letters.zip”" is not KDE's way of quoting, so it is "Properties for letters.zip", as in Ark and in the guidelines.

### 2026-12-27: by M3.F, item 4.4 on macOS and Windows

32. **macOS:** the details are an inspector, with AppKit's own `toggleInspector`: "Show Inspector" in View, ⌥⌘I, and an item at the end of the toolbar. **Windows:** a button "Details" at the end of the command bar, the first to go into the overflow, and Alt+Shift+P, which is File Explorer's. Neither was planned before, so nothing could have brought the pane up.
33. **The pane is hidden at first on both,** as on GNOME. ~~That Finder's and Explorer's are is remembered and not looked up.~~ (Looked for since: amendment 49.)
34. **Properties say of what:** "letters.zip Info" and "letters.zip Properties". The second is Microsoft's own rule; Apple says how such a window behaves and not how it is titled.

### 2026-12-27: items 4.4 and 5.2 on GNOME, as built by M3.G

Items 35 to 39 fill gaps.

35. **Deferred 2 is settled: each window's own,** as in Files. ~~A new one begins as the last was left.~~ (More exactly: amendment 46.)
36. **Where it is remembered:** the key `side-pane-shown` of the settings schema, named by the plan (`UtilityPane::remembered_as`) and written by the settings' thread. It is no setting: no page shows it, and the store does not know of it. Without the schema it lasts as long as the process.
37. **In a narrow window** the pane goes, and comes back with the room. Opened there it lies over the list, and that is not remembered: a new window would else begin covered.
38. **The names of the rows are the plan's** (`GnomeFactRowPlan`), for the pane and the dialog from one function. The plan had none, and the realiser would have had to choose the capitals.
39. **Item 5.3, the heading that counts** follows the selection at once, and the facts come a moment later. So for that moment the heading can be of more things than the rows below it. The other way round, a heading would stay wrong where one more selected thing changes none of the facts.

### 2026-12-27: by M3.H, items 4.4 and 5 on KDE as built

40. **What is watched is compared once for the app and not reported by each pane.** Item 5.2 has a realiser report that a part has come into view "and that it has gone". A tab that goes from one window to another is seen by both, and if the old one speaks last, the facts are gone from the new one. So the
    realiser makes one set of all that is in view, and tells the store the difference.
41. **The plan has the rows** (`KdeFactPlan`: the fact and its label), as it has a list's columns. The realiser read the sheet's declaration otherwise, and chose the casing of the labels itself.
42. **230 pixels for the panel, on amendment 30's question:** 616 of the 846 are left, in which the names have 215 beside size, date and type. A value is one line there and is cut in its middle, as in Ark's; in Properties its lines break.
43. **"Files" has a phrase of its own as a label.** The noun "files" was used, which begins with a small letter on GNOME and KDE.
44. **Properties are the document's, whichever tab is shown,** once for each, over the window that has the document. If that changes, the window is made anew over the other, for a dialog closes with what it is over.
45. **No panel in a window without a document,** as in Ark: a blank panel stood beside the page that says so. So `KMainWindow` cannot keep whether somebody wants it, as item 4.4 and the plan had it, for a window that is closed without a document would have the next one begin without a panel. It is noted beside that, in
    `[Panels]` of the app's file; the side and the width are `KMainWindow`'s.

### 2026-12-27: by the second reading of M3

Items 46 and 47 confirm amendments that change what was ruled. Item 48 is about one that was thought to.

46. **Amendment 35 is confirmed.** Deferred 2 itself named who settles it and how ("M3.G, looking at what current GNOME apps do"), and Files' `action_toggle_sidebar` changes the split view of its own window and no setting (`nautilus-window.c`, read again). It agrees with item 4.4, "It is the window's".
    File Roller, the nearer app, has every window follow; but it does so by a setting, and this record refuses to make the pane one. More exactly: a new window begins as the pane was last *changed* in any window, and not as the last window was when it closed. So it is on both desktops.
47. **Amendment 45 is confirmed.** It overrides the example in item 4.4 ("KDE's window state") and not the sentence that the example is for. The example was mistaken on a fact: that state keeps what is *visible*, and our panel is hidden in a window without a document though somebody wants it.
    Ark does the same in the same way, which is the stronger reason and is missing there: its main window reads `ShowSidebar` from its own configuration, `true` if there is nothing, after `setupGUI` ([mainwindow.cpp](https://github.com/KDE/ark/blob/master/app/mainwindow.cpp), `SIDEBAR_VISIBLE_KEY`).
48. **Amendment 40 holds, and changes nothing that was ruled.** Item 5.2 says that *a realiser* reports, and not that each pane does. `Intent::FactsWatched` means one thing on both desktops: somebody can see the part now, or nobody can any more. On GNOME a document is in one window, so what that window sees is all there is; with tabs "nobody" is not one window's to know.
49. **Amendment 33, the source.** For Explorer there is one user's account (cited at the rule `windows.part.detail-in-browser`), and for neither a page of the vendor's that says what is there at first. The choice rests on what the window is for, so nothing hangs on it.
50. **Amendment 38, "from one function".** On GNOME that function does not ask `offered_on` of the sheet and its facts, and KDE's does. No fact is withheld today, so nothing of it is seen. Not mended yet. Nor does one function give a thing one name: the two sheets of the definition call the same number "Size" and "Unpacked Size".
51. **Amendment 39, the heading,** counts what is selected on GNOME also for a part that is about the document alone; KDE asks, but reads the definition for it. No part of the archiver's is so. 0054 section 8 puts it into the plan (`several_selected` is there only where the part can be about the selection). Not built yet.
52. **Amendment 42, one line here and several there,** is so far said in the documentation of `KdeFactPlan` alone. 0054 section 8 makes it a field of the plan. Not built yet.

### 2026-12-27: the word mends that went with M3.Z

53. **Amendment 50 is mended.** GNOME's `fact_rows` asks `offered_on` of the sheet and of each fact, as KDE's does. And one number has one name: beside the list, too, the archiver's `FACT_SIZE` is "Unpacked Size". On KDE the panel and Properties stand side by side.
    *2026-12-27, by the short second reading (M3.AB):* "one number has one name" is said of the pane and of Properties. The list's column beside them has the same number of the selected file and is called "Size", on GNOME and on KDE. A column's title is short everywhere, and no "Archive Size" stands beside it. Motion 48 is about such titles, and this is not a reason to open it.
54. **Item 5, GNOME's Properties say which archive they are about:** its name stands under the title (`GnomeWindowTitle::OverTheDocument`, `fact_sheet_subtitle`), as in the report of a job. The dialog lies over a list in which something else may be selected. KDE, macOS and Windows have the name in the title.
55. **Item 4.4, GNOME's pane is hidden at first:** the rule says so now, and that it is our own choice. The guidelines let a pane be "permanent or transient" and say no more.

### 2026-12-27: by the short second reading at the end of M3

56. **Amendment 53 holds for the pane and Properties,** and its "one number has one name" does not hold for the column beside them; the line under it says why that may stay. 54 and 55 hold. (Reader D.)

### 2026-12-27: by 0054, as built by M8.Both-a

57. **Amendments 51 and 52 are mended.** `several_selected` is there only where the part can be about the selection, on all four platforms, and no realiser asks. How many lines a value has is `KdeFactValueLines` in KDE's plan.

### 2026-12-27: by M3.AC

58. **Item 5, sums.** What an archive says of its sizes can come to more than 2^64. No sum that was cut is told as one: a fact says "More than any disk can hold", the share is left out, and `SelectionSummary::bytes` and `RangeSummary::bytes` are `None`. Not a wider sum: every platform's formatter takes 64 bits, and nobody has that many bytes,
    so the number would be exact and of no use. Not "more than 18.4 EB" either: the core would have to write a size, which is the platform's to write.
59. **`contents`** of a file that no backend has opened says "Not known: this file could not be read as an archive". That it was not read to its end is said of one that was opened.

### 2026-12-31: by M3.AE, KDE's panel

60. **The panel breaks the lines of what it says, but for the name** (rule `kde.detail.values-in-lines-and-a-name-in-one`). One line cut in its middle was chosen for every value because a name has no place where a line could end; it also cut dates, types and comments, which have. A name is the fact that is called as the list's identifying column is. The rows of the panel and of Properties are in a `QGridLayout` now, as in Dolphin's panel, and not in a `QFormLayout`.
    *2027-01-01 (third reading):* narrowed by no. 62: this is the rule for the name, and another form of the name is not cut.
61. **Tab goes past the panel and Properties while there is nothing to scroll in them,** and stops once where there is. The realiser does it and no plan says it: a stop at which no key does anything is nobody's choice.
    *2027-01-01 (third reading):* no. 63 has the exception: Tab stops at a spelled-out name.

### 2027-01-01: by M3.AS, for 0075

62. **No. 60 is for the name alone.** A fact that is another form of the name has a rule of its own, `kde.detail.another-form-of-a-name-is-whole`: it stands below its label, whole.
63. **No. 61 has an exception:** while that fact is in the panel, Tab stops at it, whether or not there is anything to scroll. What can be selected and copied by keys is worth a stop.
