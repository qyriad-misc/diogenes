# Brief FOR motion 13: documents are declared, housing is planned, the store never hears of a window

**Summary.** The definition should state one fact, whether several documents of a kind may be open at once. Each platform's plan turns that into a housing node, and the relation of window to document stays in the realiser, because no store decision reads it and, on macOS, AppKit's own commands change it without asking us. The motion's one serious weakness, that four realisers would each re-implement "which window does this document take", is cured by making that rule a single pure function over plan data, tested in `cargo test` with no toolkit and no window in the store.

Platform sources were read on 2026-12-25 and not run, unless a line says otherwise. KDE and GNOME sources are the tips of `master`/`main` that day.

## What I changed in the proposition, and why

| Strawman | Sharpened | Why |
|---|---|---|
| `DocumentCompanyDeclaration` on the app: `Single`/`Several` and `Independent` | one field on `DocumentKindDeclaration`: `open_at_once` | An enum with the single value `Independent` says nothing. The other fact is about a *kind*. |
| The placement rule "resolved by rule" and carried out by each realiser | plan **data**, executed by one shared pure function | This is the opposition's best point, and it is right about the strawman. |
| Placement keyed on `RequestOrigin` | keyed on **the document in whose window it was asked for**, if any | The origin does not say which window. It would also force four realisers to classify eight cases to learn one bit. |
| A window showing a failed open is always taken over first | only by an open **asked for in that window** | A double-click in the file manager must not destroy an error nobody has read yet. |
| KDE: "a window dropped into another as a tab" is Dolphin's behaviour | it is **ours to build**; Dolphin does not do it | See "KDE" below. The owner asked for both directions, so it stays required. |

## The design

### 1. Vocabulary: one field

```rust
// diogenes-ui-model, document.rs
pub enum DocumentsOpenAtOnce { One, Several }
pub struct DocumentKindDeclaration { /* … */ pub open_at_once: DocumentsOpenAtOnce }
```

Well-formedness: an action with the role Open whose file parameter says `many: true` needs a kind that says `Several`. There, "many" means one document each. That settles findings 2 and 3 of `vocabulary-findings-m1.md` together.

Nothing else needs saying, because **the definition already says why an archive is like a folder**. Its scene is a `BrowserSceneDeclaration`: "a window whose purpose is one collection of a document" (0002 D5). KDE's row reads *`Several`, shown in a browser scene → tabs*. An app of independent documents that are not browsed does not match it. An app that disagrees has the typed overrides of 0001 D5, with a reason and a citation.

### 2. Plan: housing and placement as data

```rust
// diogenes-plan: shared, as `PlanLabel` is
pub enum DocumentPlacement { TabBesideIt, OwnWindow }
pub struct DocumentPlacementPlan {
    pub asked_in_a_window: DocumentPlacement,
    pub rest_of_a_batch:   DocumentPlacement,
}

// kde.rs (gnome.rs, macos.rs and windows.rs have their own)
pub struct KdeWindowHousingPlan { pub housing: KdeHousing, pub placement: DocumentPlacementPlan, pub because: Because }
pub enum KdeHousing {
    OneDocument,
    /// A `QTabWidget`, its bar hidden while there is one tab.
    Tabs { detach: KdeCatalogActionName, merge: KdeCatalogActionName },
}
// macos.rs
pub enum MacosHousing { OneDocument { tabbing: MacosWindowTabbing } }   // Automatic | Disallowed
```

### 3. Placement: one function, stated once

```rust
// diogenes-plan, housing.rs. Generic over the id, so the crate gains no edge to the store.
pub struct PlacementCase<'a, D> { pub beside: Option<D>, pub beside_is_unreadable: bool, pub earlier_in_batch: &'a [D] }
pub enum PlacedIn<D> { InsteadOf { window: usize, document: D }, TabIn { window: usize }, Empty { window: usize }, NewWindow }

/// `windows`: the one in front first.
pub fn place_document<D: Copy + PartialEq>(plan: DocumentPlacementPlan, case: &PlacementCase<'_, D>, windows: &[HousedWindow<'_, D>]) -> PlacedIn<D>;
```

The first row that applies decides:

| Case | Result |
|---|---|
| Already open | never reaches the function: the store sends `BringForward`; the realiser raises the window and selects the tab |
| Asked for in the window of a document of which **nothing** could be read | `InsteadOf`: takes its place, and the realiser dispatches `CloseRequested` for the failed one |
| Asked for in a document's window, plan says `TabBesideIt` | `TabIn` that window |
| A later file of one request, plan says `TabBesideIt` | `TabIn` the window its siblings took |
| There is an empty window | `Empty`, the frontmost |
| Otherwise | `NewWindow` |

I compiled a version of this and ran the table as a test for a KDE-shaped and a GNOME-shaped plan. It is about 25 lines and passes (rustc, edition 2024, in the scratch directory).

`RequestOrigin` still matters, through one question: did it come from a window of ours?

| Origin | `beside` |
|---|---|
| our Open or our Recents menu (`Invoked`), `DragAndDrop` | the document of that window |
| `OpenPanel` | the document of the key window, if any |
| `FileManager`, `Automation`, `Restoration` | none |

### 4. Store: documents only, but it must remember how one was asked for

```rust
// diogenes-store
Intent::OpenRequested { locations: Vec<DocumentLocation>, origin: RequestOrigin, beside: Option<DocumentId> }
pub struct DocumentOpening { pub origin: OperationOrigin, pub beside: Option<DocumentId>, pub batch: OpenBatchId }
impl StoreView<'_> { pub fn opening(&self, document: DocumentId) -> Option<DocumentOpening>; }
```

For an invoked action, `beside` is the `ActionContext::document` that already exists. A batch is what one `update` created. All of it names documents.

This is needed today. Both shells give a new document to `windows.iter().find(|w| w.document().is_none())`, the first empty window in creation order, whoever asked (`diogenes-realise-gnome/src/shell.rs`, `diogenes-realise-kde/src/shell.rs`). They have written the same rule twice, and `StoreView` cannot tell them more.

### 5. Commands

No application declares them. Rules add them to the catalog when the housing has the thing they act on.

| | KDE | macOS | GNOME | Windows |
|---|---|---|---|---|
| Close | `file_close`: the tab; with the last tab, the window | ⌘W: the front tab, which is a window | Ctrl+W: the window | Ctrl+W: the window (a new row) |
| Quit / Exit | all windows | all | all | all |
| New Window | later, by rule | none: no window without a document | later, by rule (Image Viewer has it) | later, by rule |
| New Tab | none: an archive tab needs an archive, so Open is it | not offered, for the same reason | none | none |
| Detach / merge | both | AppKit's Window menu | none | none |

**Quit on KDE ends everything.** Dolphin's and Okular's Quit close one window. Dolphin's says so: "This closes this window." But Dolphin's windows are usually separate processes. Gwenview wires Quit to `closeAllWindows`. We are one process, so Quit keeps its plain meaning, and Close is there for the smaller one.

### 6. The end of the last window

The last tab closing closes its window. The last window closing only means that the realiser has no windows; it is not `QuitRequested`. Whether the process then lives on for its jobs is exactly 0010 Deferred 5, left open.

## Why the store must not own windows

**The test is whether `update` would decide anything differently.** Selection is in the store because actions consume it. No reducer decision consumes a window: Close closes a *document*, Quit closes all of them, and jobs and prompts name documents. 0017 already ruled that "the store has no 'active document'. Which window is in front is the toolkit's to know". It also rejected scenes as store state, because "then the store must be told when a window is closed".

**The relation is not ours alone.** On macOS a tab *is* an `NSWindow`. `tabbingMode` defaults to automatic, whereupon "the system uses `userTabbingPreference` to determine tabbing behavior" ([Apple](https://developer.apple.com/documentation/appkit/nswindow/tabbingmode-swift.property)), a preference the user sets in System Settings. `mergeAllWindows(_:)` and `moveTabToNewWindow(_:)` are AppKit's own actions. If GNOME ever has tabs, `AdwTabView` transfers a page between windows during a drag and asks us only for a new window (`create-window`). A store that owned this would hold a mirror, corrected after the fact. 0003 rejected an off-thread writer for that very cost: "an optimistic mirror of view state plus reconciliation, written four times".

**What the opposition wants from the store, it gets.** "Which window does this document take" is pure and tested without a toolkit. "Focus the tab that already shows this file" is `BringForward`. "What does Close close" is a plan node. Their remaining question, "is this the last window", is one `is_empty()`.

## The four platforms, on evidence

**KDE: tabs (the owner's ruling, 0019 D7).** The details, as checked:

- Dolphin hides the bar with one tab (`AlwaysShowTabBar` defaults to false), and closing the last tab closes the window ([dolphintabwidget.cpp](https://invent.kde.org/system/dolphin/-/blob/master/src/dolphintabwidget.cpp)).
- A folder opened from outside gets a **new window** by default (`OpenExternallyCalledFolderInNewTab` is false, [kcfg](https://invent.kde.org/system/dolphin/-/blob/master/src/settings/dolphin_generalsettings.kcfg)). Several folders given at once become tabs (`openDirectories`). My table does both.
- "Detach Tab", or dragging a tab out, starts a **new process** on the same URL and closes the tab (`detachTab`). The drag carries an empty `QMimeData` ([dolphintabbar.cpp](https://invent.kde.org/system/dolphin/-/blob/master/src/dolphintabbar.cpp)), so another window has nothing to accept.
- Okular has tabs, but `ShellOpenFileInTabs` defaults to **false** ([okular.kcfg](https://invent.kde.org/graphics/okular/-/blob/master/conf/okular.kcfg)), and I found no command to detach one in `shell.cpp`. Gwenview has no document tabs in its main window. I therefore rest the rows on Dolphin.

The owner wants tab and window to be convertible both ways, and no KDE app I read shows the way back. 0019 D1.2 lets a rule borrow where a platform has no answer, so KDE's merge command follows macOS's "Merge All Windows".

**macOS: one window each, AppKit's tabbing left on.** Apple documents the user's "Prefer tabs when opening documents" setting, Merge All Windows and Move Tab to New Window ([Apple Support](https://support.apple.com/guide/mac-help/use-tabs-in-windows-mchla4695cce/mac)). Housing costs us nothing here except not interfering.

**GNOME: one window each.** File Roller, the platform's archive manager, makes a new window for each archive, under the comment "Open each archive in a window" ([fr-application.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-application.c)). A search of the trees of File Roller, Image Viewer (Loupe) and Document Viewer (Papers) finds no libadwaita tab widget. Papers reuses an empty window and otherwise opens another, which is our rule. The counter-evidence is real: Files and Text Editor use `AdwTabView`, and the HIG says tabs suit "pages, documents or images" but are "primarily used as part of editor or browser apps" ([HIG](https://developer.gnome.org/hig/patterns/nav/tabs.html)). An archive browser could be argued either way; I follow the app that does this job.

**Windows: one window each for now, and the plan should call that a limitation.** The first-party evidence leans to tabs. File Explorer, which browses zips, has them ([shortcuts](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)), and Microsoft recommends `TabView` when users will be able to "open documents or web pages directly into tabs" ([Tab view](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tab-view)). But 0005 gives us a Win32 frame with WinUI islands and a native list between them. Tear-out hands over an `AppWindow` id, tabs in the title bar need the frame's non-client area, and nobody has run either in an island here. The honest `because` is "not yet shown to work in our frame". A spike decides, and success changes one plan row plus realiser code: no definition, store or intent changes. **That is the strongest property of this split: being wrong about a platform is cheap.**

## Worked example 1: `b.zip` and `c.zip` are chosen in Open, in the window showing `a.zip`

Shared: `perform` calls `open_document` twice in one `update`. Two documents result, both with `beside: a` and one batch id. Two `List` jobs start. (On macOS the opens arrive as `OpenRequested`, one from each `openDocumentWithContentsOfURL:` call of 0006 D4, to the same end.)

| Platform | What happens |
|---|---|
| KDE | `TabIn` twice: three tabs, and the bar appears. The toolbar acts on the current tab's document. |
| macOS | Two `NSWindow`s, which AppKit shows as windows or tabs by the user's setting. |
| GNOME | `NewWindow` twice, or the empty window first if there is one. |
| Windows | Two more frames. |

Then Ctrl+W on KDE dispatches `CloseRequested { document: c }`. The store drops `c`, the turn finds it gone, the tab goes, the window stays. On the others the same intent ends with a window going.

## Worked example 2: an archive is still listing when the user detaches its tab

`big.zip` has 10⁶ entries, half listed, with rows selected.

| Platform | What happens |
|---|---|
| KDE | "Detach Tab": the realiser makes a `KdeSceneWindow` and moves the document's page into it (`QTabWidget::removeTab` does not delete the page, [Qt](https://doc.qt.io/qt-6/qtabwidget.html#removeTab); I have not run this with our adapter). The collection adapter, the snapshot it shows and the selection in the store are untouched. **The store receives nothing.** The job streams on, because it names the document. Dolphin's way, a new process, would list the archive again and lose the selection. |
| macOS | "Move Tab to New Window". AppKit does all of it; the window controller does not notice. |
| GNOME, Windows | Already separate windows. |

Had the window been store state, this gesture would need an intent, a reducer case and a change notification, on macOS sent after the fact, to record something no decision reads.

And the failed open: `broken.zip` shows its error, and the user presses the page's "Open…". On KDE, GNOME and Windows the new archive takes that place (`InsteadOf`). On macOS the failed window has already gone with its alert (0020 item 1). A double-click elsewhere leaves the error standing.

## Costs, and why they are worth paying

1. **Realisers keep a window-to-documents map that can have bugs.** They must hold the widgets anyway. The deciding part is shared and tested; what is left is moving widgets.
2. **KDE's realiser changes shape.** `KdeSceneWindow` holds one `document` and one collection; it must hold several, with actions following the current tab. Any design that honours 0019 D7 pays this.
3. **Closing a window with several tabs is several closes.** Each `CloseRequested` could raise its own question. Before the first such prompt exists (M2), the intent should take a list of *documents*, so that one question can cover them. Dolphin does ask before closing a window with several tabs; a plan node can say so.
4. **A script cannot ask the store for windows.** The realiser answers for AppleScript's `windows` and KDE's `/MainWindow_N`, which are toolkit objects already.
5. **`OpenRequested` changes shape** and its senders with it. There are few today, and each already knows what it must say.

## Objections answered

**"Rules in toolkit code: 0001 forbids it."** Agreed, so there are none. The data is in the plan and the algorithm in a toolkit-free crate; the realiser executes a returned value.

**"Selection is owned by toolkits too, and 0003 still puts the fact in the store."** Because actions, summaries and scripts read it there. 0003 D6.8 leaves keyboard focus and scroll position with the adapter, since nothing in the store reads them. Housing is of that sort.

**"Let the definition prefer tabs."** `PreferTabs` names a widget, not a meaning, and could change nothing on macOS, where the user decides. The meaning behind the owner's argument, "it is like a file manager", is already declared as a browser scene.

**"Then declare nothing."** Then no rule can tell an app that manages one library from one with many documents, a file dialog cannot know whether to take several, and 0019 D7 calls the addition "required".

## What changes, and when

- **Now:** `open_at_once` and its check; `DocumentOpening`, `beside` and the batch id; `place_document` and its test; both shells call it in place of their own search. The housing nodes land with today's truth, `OneDocument`, on every platform.
- **A KDE tabs package, before M2.M builds per-window job and prompt surfaces:** `KdeHousing::Tabs`, detach, merge, and Close by tab.
- **macOS realiser:** tabbing `Automatic`, checked by running Merge All Windows on two archives.
- **Windows:** a spike of a `TabView` island with tear-out, before its row is final.
