# Brief for: scope is declared, and a value is read in a context

**Summary.** Whose a piece of small state is, the app's or a document's, is a fact only the author knows, so the definition says it. The store keeps one value where the declaration says; a realiser always reads with the context it stands in and never asks which kind it has. The library decides which documents to derive, from facts it already holds, so no app marks anything as changed and the cost of selecting a row does not grow with the number of open archives.

## What I changed in the strawman

| Strawman | Here | Why |
|---|---|---|
| derive "the documents that the input touched" | the library computes the set by one rule (§2), and a document's derivation can see *only* that document | "touched" invites stale values. The rule and the type close that |
| `ChangeSet` names `(document, key)`; reads unspecified | one read, `get_in(key, context)` | realisers stay free of rules (0001). This is the good half of the "every value in a context" alternative |
| "no value where there is none" | a flag reads `false` there, anything else `Absent` | the existing `initial_value`; it enables and shows nothing (0017 item 2) |
| the plan may keep a window's toggle and apply it to each document | **removed** | it needs realisers to write store state. The one case in hand is not store state (§4) |
| nothing on empty windows | `PlaceholderCondition::NoDocument` | 0021 amendment 9 needs it before New Window |
| facts declare `OfADocument` or `OfASelection` | the subject stays on the *part* (`DetailPart::describes`); a fact says what it is over several entries | `SelectionElseDocument` shows one sheet for both subjects, so the sheet cannot have one |

## 1. Vocabulary

```rust
// diogenes-ui-model, app.rs
/// What an observable is about.
pub enum ObservableScope {
    /// One value, whatever is open.
    OfTheApp,
    /// One for each open document. It comes and goes with the document.
    OfADocument,
}
pub struct ObservableDeclaration { /* … */ pub scope: ObservableScope }
impl ObservableDeclaration { pub const fn new(id: ObservableId, scope: ObservableScope) -> Self; }

// scene.rs
pub enum PlaceholderCondition {
    /// Where there is no document to show: an empty window, whatever else is open.
    NoDocument,
    While(Observable<bool>),
}
pub struct PlaceholderPart { pub shown_when: PlaceholderCondition, /* … */ }
```

`scope` is an argument of `new` because either default would hide a choice, as `window_sharing` is (0021 item 1).

Well-formedness, all `const`, so a mistake is a compile error that names the id (0015 D1):

1. An automation property of the *application* class reads only `OfTheApp`; of a *document* class, only `OfADocument`. An item class reads neither.
2. The `way_out` of a `NoDocument` placeholder may not be enabled by a document's observable: it would be a way out that is always shut.

Whether a *platform's* placement ever has a document (a Dock menu, say) is known only to its plan. That is one more conformance check per plan, not a definition check.

## 2. The store

```rust
pub enum ObservableContext { NoDocument, Document(DocumentId) }

impl StoreView<'_> {
    /// An app's observable is the same in every context. `only_document` and `get` go.
    pub fn get_in<T: ObservableValue>(&self, key: Observable<T>, context: ObservableContext) -> T;
}
impl ChangeSet {
    /// Did what `get_in` answers here change?
    pub fn contains_in<T>(&self, key: Observable<T>, context: ObservableContext) -> bool;
}

// StoreApplication: still four methods, still one call per input, still last.
fn derive_observables(&self, out: &mut ObservableWriter<'_>);

impl ObservableWriter<'_> {
    pub fn view(&self) -> StoreView<'_>;
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T);     // OfTheApp only
    /// Calls `derive` for each document whose values may differ now.
    pub fn each_document(&mut self, derive: impl FnMut(&mut DocumentObservableWriter<'_>));
}
impl DocumentObservableWriter<'_> {
    /// This document, its jobs, the platform, settings, and the app's toggles. No other document.
    pub fn view(&self) -> DocumentView<'_>;
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T);     // OfADocument only
}
```

A `set` in the wrong scope is refused with the existing `ObservableNotWritten` diagnostic. Values live in `DocumentState`, so closing a document needs no cleaning up.

**Which documents are derived.** One sentence: *if the app's own code could have changed something, all of them; otherwise the one the input is about.*

- The app's state can change only through `&mut self`, that is in `perform` and `notice` (0011 D2). An input that called either derives all, as does one that changed an app's toggle or a setting.
- Any other input (a selection edit, a sort, a derived snapshot, job progress) changes library state of one document, which the input or its job names.
- `DocumentView` cannot reach another document, so a value cannot secretly depend on one. "Another archive is busy" is about the app and is declared so.

Interior mutability in the app could defeat this. A test can catch it: after each input of the store's scripted sessions, derive all again and assert that nothing changed.

**Cost, measured.** I wrote this shape as a standalone program (it is a model, not the store crate) with 32 document observables, every value changing, and a linear search by string id as `position_of` does. rustc 1.97.0, `-O`, 4-vCPU sandbox, 200 rounds each:

| Open documents | one derived, median | all derived, median | all derived, worst |
|---|---|---|---|
| 1 | 1.0 µs | 0.9 µs | 1.8 µs |
| 10 | 1.0 µs | 9.1 µs | 26 µs |
| 100 | 1.0 µs | 89 µs | 4.3 ms |
| 1000 | 1.0 µs | 0.91 ms | 5.0 ms |

Gestures cost the same whatever is open. "All" follows operations and job ends. The two worst cases exceed 2 ms; I did not separate the scheduler from the work, as 0003 item 46 does. The ruling should therefore ask `tests/scale.rs` for 100 documents within `UPDATE_BUDGET`, both ways, under that item's method. If it fails, resolving a key to its position once is the first remedy.

## 3. The realiser

Whoever shows a document already knows it: 0021 has each realiser keep its window-to-documents map. A page (a KDE tab, or the only page of a window elsewhere) has a context, and an empty window's is `NoDocument`.

```rust
for (action, condition) in &self.conditional {
    if context_changed || turn.changed.contains_in(*condition, context) {
        action.set_enabled(view.get_in(*condition, context));
    }
}
```

`context_changed` is true when the current tab changes. No store input is involved, because the value did not change; what is looked at did.

This is what first-party apps do. Dolphin has one action collection per window and re-aims it: `DolphinMainWindow::activeViewChanged` calls `m_actionHandler->setCurrentView(…)` and then refreshes the actions ([dolphinmainwindow.cpp](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp)), and its hidden-files action takes its state from `m_currentView->hiddenFilesShown()` ([dolphinviewactionhandler.cpp](https://github.com/KDE/dolphin/blob/master/src/views/dolphinviewactionhandler.cpp)). GTK separates the same two scopes by name: actions with the prefix `win.` belong to a window and those with `app.` to the application ([GtkApplicationWindow](https://docs.gtk.org/gtk4/class.ApplicationWindow.html)). AppKit has the *target* of an item answer whether it is enabled "based on the current state of the instance" ([NSUserInterfaceValidations](https://developer.apple.com/documentation/appkit/nsuserinterfacevalidations)).

### Worked example 1: Extract, with `a.zip` (three selected) and `b.zip` (none)

```rust
pub const ENTRIES_ARE_SELECTED: Observable<bool> = Observable::new(ObservableId("entries-are-selected"));
ObservableDeclaration::new(ENTRIES_ARE_SELECTED.id(), ObservableScope::OfADocument)

fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
    out.each_document(|out| {
        let selected = out.view().selection_summary(ENTRY_LIST).rows > 0;
        out.set(ENTRIES_ARE_SELECTED, selected);
    });
}
```

The user clears the selection in `a.zip`. `SelectionEdited` names it, one document is derived, and the change set holds `(a, entries-are-selected)`.

| | What happens |
|---|---|
| **KDE**, two tabs | with `a` current, the window's `QAction` goes grey. With `b` current nothing is touched; going to `a` later re-reads |
| **GNOME**, two windows | `a`'s window has its own `GSimpleAction`, which is disabled. `b`'s window finds no change in its own context |
| **macOS**, two windows or AppKit tabs (each an `NSWindow`, 0021) | one menu bar. When asked, the item reads `get_in(key, a)` or `(key, b)` for the window its action is aimed at. With no window: `NoDocument`, disabled. Each window's toolbar reads its own |
| **Windows**, two windows | each command bar sets its own button; both bars are visible and both are right |

The store's own check in `Flow::action` reads with `ActionContext::document`, which exists already. So an Extract that arrives from `b` is judged by `b`, whichever window is in front. Under "the document in front" it could be judged by `a`.

Close `b.zip` on GNOME and then choose New Window: the new window is empty while `a` is open. Its placeholder is `NoDocument`, so it shows "Open…". Today it is left with whatever page it has (0021 amendment 9). `NOTHING_OPEN` is no longer needed for this. macOS never shows it: there is no window without a document.

## 4. Toggles

A toggle has the same two scopes. `ActionEffect::Toggles` flips the value in the action's context; for a document's toggle and `NoDocument`, the action is dropped with a diagnostic. A new document begins with `initially`, and the value ends with the document or the process. **What must outlive that is a setting**, whose storage M3.B's ruling owns. A second store of preferences here would compete with it.

**0015 Deferred 3 ("Show Details") is then not an observable.** Whether a pane is folded is like how wide it is: window chrome, which the toolkit keeps and offers a command for. Qt has [`QDockWidget::toggleViewAction`](https://doc.qt.io/qt-6/qdockwidget.html#toggleViewAction), which Dolphin's panels use; AppKit has [`toggleInspector(_:)`](https://developer.apple.com/documentation/appkit/nssplitviewcontroller/toggleinspector(_:)); our GNOME plan has `ToggleUtilityPane`. (Ark remembers its panel in a setting, [`showInfoPanel`](https://github.com/KDE/ark/blob/master/kerfuffle/ark.kcfg): per app, and not per document either.) This confirms 0015's interim rule. It also answers 0021's warning: "the window's" has no price in the store because what is truly the window's is not in the store.

## 5. Facts

Facts belong in this ruling because they ask the same question, *about what?*, and M3.C waits for it. They do **not** share the mechanism.

```rust
// diogenes-ui-model
/// What a fact says when several entries are selected.
pub enum FactOverSeveral { NotShown, Items, Folders, Bytes }
pub struct FactDeclaration { /* … */ pub over_several: FactOverSeveral }   // default NotShown

// diogenes-store
/// From the plan; the store names no hint type (0017 item 3).
pub enum FactSubject { Document, Selection, SelectionElseDocument }
Intent::FactsWatched { document: DocumentId, sheet: FactSheetId, subject: FactSubject, watched: bool }
Effect::DeriveFacts(FactRequest)          // epoch; Arc of the snapshot; one EntryId or none; ArchiveSessionFacts
Message::FactsDerived { document, sheet, subject, epoch: DerivationEpoch, values: Vec<(FactId, StoredCellValue)> }
```

- **Derived** by a function the app gives the derivation workers, as it gives them `EntryPresentation`. It is not a trait method, because it does not run in `update`.
- **Latest wins**, one in flight per watched sheet, and a stale epoch is dropped: 0003 D7.2–D7.3 unchanged.
- **Kept** while watched. Nothing is derived for a closed pane.
- **At 10⁶ selected**, `Items`, `Folders` and `Bytes` are fields of `SelectionSummary`, which the store keeps current already (`Bytes` is the entries' own sizes, not what is inside selected folders). The store fills them in itself: no worker runs and no entry is visited. All other facts are absent, and an absent fact is not shown (0002 D1).

### Worked example 2: the information pane, then Select All on 10⁶ entries

One entry is selected: name, size, modified, method come from the worker. After Select All: "1 000 000 items" and the total size, in the same turn. This is Ark's own behaviour: for several, its `InfoPanel::setIndexes` shows "%1 files selected" and their total size and hides the rest. But it visits every selected index to add them up ([infopanel.cpp](https://github.com/KDE/ark/blob/master/part/infopanel.cpp)). We need not.

| | |
|---|---|
| **KDE** | one pane for the window. A change of tab stops watching `a`, starts `b` |
| **macOS** | the inspector of each window watches its own document |
| **GNOME** | the utility pane; closed on a narrow window means unwatched |
| **Windows** | the same facts in its details pane |

If the judge prefers to split facts off, §§1–4 stand alone. M3.C then needs at least the subject and `over_several`.

## 6. Scripts

AppleScript reads `entries selected of document "a.zip"`; D-Bus and COM read the property on the document's object; the app's are on the application. Which object has which property follows from the scope and is checked at compile time. A document's fact is a property of the document, an entry's of the item. If nobody watches it, it is derived on demand and the reply is parked (M4.A). No script must bring a window to the front to learn something.

## Costs, and why they are worth paying

- **A word per observable, and an author can choose wrongly.** A wrong scope shows at once: `set` is refused, and `DocumentView` lacks what an app-wide value needs.
- **Every realiser must pass a context.** That is the actual bug surface; a required argument makes forgetting it impossible, though not passing the wrong one.
- **Two writers** instead of one.
- **A realiser must report watching**, and count when two views show one sheet.
- **A toggle is forgotten** at close until settings exist.

## The alternatives

**The document in front.** 0017 already found it wrong wherever two windows show toolbars. It also needs activation reported to a store that 0017 item 1.2 and 0021 say does not know it.

**Every value in a context, undeclared.** Its read is good and I took it. Undeclared, nothing can check the automation classes, "nothing is running" is stored once per archive, and nobody can say what a toggle flips.

**Scope by type.** Its promise is that a wrong definition does not compile. Ours does not either, and the error names the id. Its types would not reach the realisers: plans carry erased `ObservableId`s, and both realisers rebuild handles with `Observable::new(page.shown_when)`. `ActionAvailability`, `NoticePart` and `Toggles` would each need two variants to say what one field says.

**A view of a document.** The strongest objection. A selection *is* a view's, and AppKit does let a document have several window controllers ([windowControllers](https://developer.apple.com/documentation/appkit/nsdocument/windowcontrollers)). But no document here can be shown twice: opening it again brings it forward (0013, 0017 item 4). Sort, filter, selection, expansion and folder are already addressed by `(document, collection)` in five intents (0017 item 1). If views come, all of those move, and observables are the easy part: `ObservableContext` gains a variant and the signatures above stay. Declaring a scope today that always equals another would ask authors to choose without consequences. 0021 left out "at most one document" because no app here wants its behaviour; the same holds here.

## What changes, and when

| Now, before M2.H | `ObservableScope`, `PlaceholderCondition`, checks 1–2, `get_in`, `contains_in`, `each_document`, `DocumentView`; `ENTRY_CAN_BE_OPENED` becomes a document's; `only_document` is deleted; both realisers pass a context; the scale and re-derivation tests |
|---|---|
| M2.H | `ENTRIES_ARE_SELECTED` |
| M2.I, M2.N | `NoDocument` for New Window; re-reading on a change of tab |
| M3.C; M3.A; M3.G, M3.H | fact declarations; the fact worker; watching |
| M4.A, M4.C | per-object properties; facts on demand |

## Checked, and not

Read on 2026-12-25: the cited KDE sources (`master`), Apple, GTK and Qt pages, and this tree's store, ui-model and realiser code. Run: the model of §2, asserting two documents' values, the reads with no document, the change set and the refused wrong-scope `set`. Not run: any toolkit, the store crate with these changes, the fact path. The macOS and Windows columns are designs, not observations.
