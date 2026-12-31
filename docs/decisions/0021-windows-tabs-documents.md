# Decision 0021: Documents may share a window; the realiser keeps which one, by a shared rule

## Status

Decided 2026-12-25; litigated (motion 13; briefs `briefs/13-for.md`, `briefs/13-against.md`).
A synthesis. The store does not own windows, as the proposition has it. The vocabulary, the closing
of a failed document and the intents that carry a whole gesture are nearer to the opposition's.

It settles 0020's "which window a new document takes, or replaces", and findings 2 and 3 of
`docs/research/vocabulary-findings-m1.md`. It leaves 0010 Deferred 5 open.

## Decision

In short:

1. A definition states one fact about a document kind: whether its documents **may share a window**.
2. Each plan says how that platform houses documents, with its reason.
3. The store knows documents only. It records **how each was asked for**, and it gives up a failed
   document that an open replaces.
4. **Which window holds which documents** is the realiser's. It chooses the window with one pure
   function that all four call.

### 1. Vocabulary

```rust
// diogenes-ui-model, document.rs
/// Whether moving between open documents is part of the work.
///
/// A permission and not a request: how windows are shared, or whether they are at all, is each
/// platform's to say, and its plan gives the reason.
pub enum DocumentWindowSharing {
    /// One goes from one to another, as between folders in a file manager.
    MayShare,
    /// Each is a place of its own, and the platform is told not to join them.
    KeepApart,
}
pub struct DocumentKindDeclaration { /* … */ pub window_sharing: DocumentWindowSharing }
impl DocumentKindDeclaration { pub const fn new(id: DocumentKindId, window_sharing: DocumentWindowSharing) -> Self; }
```

1. An argument of `new`, because either default would hide a choice. The archiver says `MayShare`.
2. No variant says "at most one document". The store admits several today, and "one" would need
   behaviour (what happens to the first?) that no app here wants. The decision that implements it
   adds it, as `DocumentCommitPolicy` has it.
3. **In an operation that an action of the role Open performs, `ParamType::ExistingFiles { many: true }`
   means one document each.** That is said in the documentation of `many`; no new field and no new
   check. The archiver's `open` becomes `many: true`, and its `perform` calls `open_document` once
   for each file, in order.

### 2. Plans

Every window plan of a browser scene has a housing node; a fact sheet's has `None`. That is a
conformance check, beside 0002 D10.4's.

```rust
// diogenes-plan: a field `housing: Option<<P>WindowHousingPlan>` in each <P>WindowPlan
pub struct KdeWindowHousingPlan { pub housing: KdeHousing, pub because: Because }      // and so on for each
pub enum KdeHousing     { OneDocument, Tabs(KdeTabsPlan) }
pub enum MacosHousing   { OneDocument { tabbing: MacosWindowTabbing } }  // Automatic | Disallowed: NSWindow.tabbingMode
pub enum GnomeHousing   { OneDocument }
pub enum WindowsHousing { OneDocument }

pub struct KdeTabsPlan {
    pub placement: DocumentPlacementPlan,          // item 4
    pub detach: KdeActionName,                     // of catalog actions
    pub merge_all: KdeActionName,
    pub before_closing_several: KdeBeforeClosingSeveral,
}
pub enum KdeBeforeClosingSeveral {
    Proceed,
    /// A `KMessageBox` with "Do not ask again".
    Ask { message: PlanMessage, close_window: PlanLabel, close_tab: PlanLabel },
}
```

`<P>Housing::placement(&self) -> DocumentPlacementPlan` gives the tabs' own plan, and
`DocumentPlacementPlan::ONE_EACH` for `OneDocument`. So a plan cannot ask for tabs in a window that
has none.

| Platform | `MayShare` | `KeepApart` | Rule | Because |
|---|---|---|---|---|
| KDE | `Tabs`; both placements `SameWindow` | `OneDocument` | `kde.window.shared-by-tabs` | the owner (0019 D7); in detail Dolphin, and Konsole for converting |
| macOS | `OneDocument { Automatic }` | `OneDocument { Disallowed }` | `macos.window.tabbing-is-the-users` | a tab there *is* an `NSWindow`, and whether to join is a setting of the user's |
| GNOME | `OneDocument` | the same | `gnome.window.one-document` | File Roller, Image Viewer and Document Viewer have no tabs |
| Windows | `OneDocument` | the same | `windows.window.one-document-for-now` | **a limitation, and it says so**: File Explorer browses archives in tabs; ours are not shown to work in 0005's frame (0005 Deferred 6) |

What does not vary is in the documentation of `KdeTabsPlan`: a `QTabWidget` in document mode; its bar
hidden while there is one tab (`tabBarAutoHide`); tabs movable, each with a close button; a tab says
the document's name, with its location as tooltip; new tabs go to the end, so that several files keep
their order, and the last one added is shown; the window's title, toolbar, status bar and
actions are about the current tab's document. Each tab has its own page: the view, its adapter, its
placeholder and its messages.

### 3. The store

```rust
// input.rs
Intent::OpenRequested  { locations: Vec<DocumentLocation>, origin: RequestOrigin, beside: Option<DocumentId> },
Intent::CloseRequested { documents: Vec<DocumentId> },

// document/mod.rs
/// How a document came to be asked for: what a realiser needs to choose its window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentOpening {
    /// Equal for all that one request opened.
    pub request: OpenRequestNumber,
    /// The document in whose window it was asked for. It may have closed since.
    pub asked_beside: Option<DocumentId>,
    /// The document that was given up for this one: nothing of it could be read.
    pub instead_of: Option<DocumentId>,
}
impl StoreView<'_> { pub fn opening(&self, document: DocumentId) -> Option<DocumentOpening>; }
```

1. **One gesture is one intent.** Three files from the file manager are one `OpenRequested`. The
   store resolves each by itself (0013 C10) and sends one `OpenResolved` for each. AppKit calls
   once for each file; there each is a request of its own, which costs nothing, as nothing is shared.
2. **`beside`** is what the entry point knows:

   | Asked by | `beside` |
   |---|---|
   | our Open, or activating a nested archive (`ActionInvoked`, through a prompt too) | `ActionContext::document`; no `OpenRequested` is sent |
   | a drop on a window that opens; a recent-documents menu in a window | that window's current document |
   | AppKit's open panel; macOS's Open Recent | the key window's document. Nothing on macOS reads it |
   | the file manager, the command line, a jump list, a script, session restoration | `None` |

3. **The library fills in `DocumentOpening`, not the app.** `StoreUpdateScope` carries `beside` and the
   request number, as it carries the attendance. `open_document` keeps its signature. One served
   input is one request.
4. **A failed document is given up in the store.** When an input has been served, if `beside` is a
   document whose `listing` is `Failed { nothing_listed: true, .. }` and the input created a document
   that is still open, the store closes `beside` (with the usual `DocumentClosing` notice), and the
   first such document gets `instead_of`. It is one `update` and one turn. An open that finds
   its file already open, is refused, or is dismissed, gives nothing up. Opening the *same* file again
   lists it again (0020 item 1.2).
5. **`CloseRequested` is one decision about all it names.** It names one document for a tab, and all of a
   window's for the window. Until M2.G there is nothing to ask, and all go. **From M2.G it asks at most
   once, and closes all or none.** A document in it that is not open is diagnosed, and the rest are
   served.
6. The store learns of no window: no id, no activation, no move. Detaching and merging dispatch
   nothing. 0017 item 1.2 stands: which window is in front is the toolkit's to know.

### 4. Which window a new document takes

Stated once, in a crate without a toolkit, generic so that it needs no edge to the store:

```rust
// diogenes-plan, housing.rs. Shared by all four, like `render_label`.
pub enum DocumentPlacement { SameWindow, WindowOfItsOwn }
pub struct DocumentPlacementPlan { pub asked_in_a_window: DocumentPlacement, pub rest_of_a_request: DocumentPlacement }

/// One window that can hold documents.
pub struct HousedWindow<'a, D> {
    pub documents: &'a [D],
    /// A prompt that is still open (`StoreView::prompts`) is shown in it.
    pub is_asking: bool,
}
pub struct DocumentToPlace<'a, D> {
    pub instead_of: Option<D>, pub asked_beside: Option<D>,
    /// Those of the same request that have been placed already.
    pub asked_with: &'a [D],
}
pub enum PlacedIn<D> { InsteadOf { window: usize, document: D }, AddedTo { window: usize }, Empty { window: usize }, NewWindow }

/// `windows` begins with the one in front. The numbers in the answer count into it.
pub fn place_document<D: Copy + PartialEq>(plan: DocumentPlacementPlan, new: &DocumentToPlace<'_, D>, windows: &[HousedWindow<'_, D>]) -> PlacedIn<D>;
```

The first row that applies decides:

| # | If | Then |
|---|---|---|
| 0 | it is open already | nothing to place: `BringForward`; the realiser selects its tab and raises its window |
| 1 | a window holds `instead_of` | `InsteadOf`: that place, tab position included |
| 2 | the plan's `asked_in_a_window` is `SameWindow`, and a window holds `asked_beside` | `AddedTo` it |
| 3 | the plan's `rest_of_a_request` is `SameWindow`, and a window holds one of `asked_with` | `AddedTo` it |
| 4 | a window is empty and not asking | `Empty`, the frontmost such |
| 5 | otherwise | `NewWindow` |

So, for one file and for three:

| Asked | KDE | GNOME, Windows |
|---|---|---|
| in an occupied window | tabs in it | the empty window if there is one, then a window each |
| in an empty window | that window, the rest as tabs in it | that window, then a window each |
| from outside | the empty window if there is one, else **one** new window; the rest are tabs in it | the empty window if there is one, then a window each |
| in the window of a failed open | its place, the rest as tabs beside it | its window, then a window each |

macOS does not call it: AppKit makes the window (0006 D4 rows 1–2), and shows it as window or tab by the
user's setting. A failed open there goes with its alert (0020 item 1).

**In a turn**, which amends the order in the documentation of `ChangeSink::apply`:

1. Place, one at a time and in the order of creation, every document that has no window, carrying
   each placement out before asking for the next. A new window is not raised yet.
   `InsteadOf` puts the new page where the old one was.
2. Close what documents have left: the tab, and with its last tab the window.
3. The rest as before; then raise the windows that took documents.

A script's or a caller's other wish is met by the plan's overrides (0001 D5): `placement` is data.

### 5. Commands

None is declared by an app. Those without a role are catalog actions that a platform's rules add, and
the realiser carries them out at once.

| | KDE | macOS | GNOME | Windows |
|---|---|---|---|---|
| **Close** | the current tab; with the last tab, or an empty window, the window. A new effect `CloseTabElseWindow`, chosen by the resolver | ⌘W, as 0006 D4 row 6. AppKit sees a tab as a window | Ctrl+W, the window | Ctrl+W, the window. A catalog row, as KDE's Close is |
| **The window's own close button** | all its tabs, in one `CloseRequested`, after `before_closing_several` if there are two or more | the front tab | the window | the window |
| **Quit, Exit** | every window | every window | every window | every window |
| **New Window** | yes: an empty window (`new_window`), first in File | no: there is no window without a document | yes, in the primary menu, as Image Viewer has it | not yet: M3.F's to add |
| **New Tab** | no. An archive tab needs an archive; Open… is the way to one | no | no | no |
| **Detach Tab** | `detach_tab`, enabled with two tabs or more; in View, as Konsole's, and in the tab's context menu | AppKit's "Move Tab to New Window" | — | — |
| **Merge All Windows** | `merge_all_windows`, enabled with two document windows or more; beside Detach Tab. The tabs of the others, frontmost first, join the window it was invoked in | AppKit's own | — | — |
| **Next, previous tab** | `activate_next_tab`, `activate_prev_tab`, with KDE's standard shortcuts | AppKit's | — | — |

1. New Window has Ctrl+N only where no action has the role New.
2. **Quit on KDE ends the app.** KDE is of two minds: Dolphin's and Okular's Quit close one window,
   Gwenview's closes all and Kate's is explained as "Quit the application". The command keeps its plain
   meaning, and Close and the close button do the smaller thing.
3. `before_closing_several` is `Ask`, by `kde.window.asks-before-closing-tabs`: Dolphin and Konsole both
   ask, and let one turn it off. The buttons are "Close Window", "Close Current Tab" and Cancel. It is
   about tabs, is put by the realiser before it dispatches, and is not put when the session ends.
   What a *running job* makes the store ask is M2.G's, and comes after.
4. Closing an empty window that is asking dismisses its prompt.
5. **Dragging a tab** out of a window detaches it, and onto another window's tab bar moves it there. That
   is part of what the owner asked for ("easily be made into each other"), so it is owed and not optional.
   It comes after the commands: see "Deferred".

### 6. The end of the last window

The last tab's closing closes its window. The last window's closing means only that the realiser has
no window. It is **not** `QuitRequested`. Whether the process then lives on for its jobs is 0010
Deferred 5. Whoever rules that has both facts in one place, the realiser's turn: no windows,
and `view.jobs()` with one that has not ended. Until then both shells do what they do now.

### 7. What changes, and when

| When | What |
|---|---|
| **M1, now** | `window_sharing` and the archiver's `MayShare`; `open` with `many: true`; both intents; `DocumentOpening`; item 3.4; `housing.rs` and its tests; **both `open_windows_for_new_documents` replaced by calls of it**; a housing node on every platform. KDE's row yields `OneDocument` until its realiser has tabs, with a `because` that says exactly that |
| **A new package, KDE tabs, before M2.M** | `KdeHousing::Tabs` and the switch of KDE's row; `KdeSceneWindow` split into window and pages; Close, Detach, Merge, next and previous; `before_closing_several`. Before M2.M, because that builds prompts and job surfaces for each window |
| M2.G | one question for a whole `CloseRequested`, all or none |
| M2.I, M2.J | New Window on GNOME; on KDE with the tabs package or here |
| M3.F, or with M8's idiom work | New Window on Windows |
| M8.Mac | `tabbingMode`; run Merge All Windows on two archives |
| M8.Win | the spike of "Deferred" 1 |

## Why

**Why the store does not own windows.** This was the real dispute, and it was close. The opposition is
right that the realisers lack facts, that two of them have written the same rule twice, and that a rule
belongs where `cargo test` can reach it. But of its four failures none needs a *window* in the store:

| The opposition's case | What it needs |
|---|---|
| A. three archives from Dolphin | that they were one request: `OpenRequestNumber` |
| B. an outside open takes the window that has its file dialog open | that the window is asking, which the realiser knows, having put the dialog there |
| C. an open where one failed | that the store closes the failed document itself |
| D. closing a window with three tabs, one busy | an intent that names three documents |

I ran A, B and C against the function of item 4, and they come out as the opposition wants. D is a
matter of the intent's shape. What is left for the store to hold is then a copy of something each
toolkit keeps anyway, with reports to keep the copy true: three intents that change nothing else, sent
after Qt has moved the tab. On macOS the copy would be wrong by design, since AppKit groups windows into
tabs without telling us, and the opposition concedes the store would not see it. The comparison with
selections does not carry: a selection is copied into the store because actions, summaries and scripts
consume it. No reducer decision here consumes a window.

The opposition's fallback says a shared function would be "that alternative with its state kept in four
places". The state is in the realisers in either design. What must not be in four places is the
*decision*, and it is in one.

**Why the store closes the failed document, against the proposition.** There, a realiser would dispatch a
`CloseRequested` nobody asked for, from inside `apply`. For a turn the failed document would be open with
no window. That a document leaves is a change of store state, decided by what the store alone knows (that
nothing was listed, that a new one was made). The realiser only needs to be told whose place to give away.

**Why `MayShare`, and not an inference from the browser scene.** The proposition derives tabs from
"several" and "is browsed". An image viewer is browsed too, and Gwenview has no document tabs. The rule
would guess at what the author knows. 0019 D7 also asks for just this: a way "for a definition to say that
its documents may share a window". It names no widget, and it is not idle elsewhere: the same fact decides
AppKit's `tabbingMode`, and will decide Windows' row if the spike succeeds.

**Why outside opens get a window, and our own Open a tab, on KDE.** Dolphin's default is the first
(`OpenExternallyCalledFolderInNewTab` is false, and what is left goes to one new window). Okular's default
would give our own Open a window as well. The owner asked for tabs, and tabs that only a
setting turns on would not be an answer.

**Why no tabs on GNOME.** Files and Text Editor have them, and the guidelines allow them for "documents". But
they are "primarily used as part of editor or browser apps", and the platform's own archive manager opens "each
archive in a window". Following the app that does this job is the smaller claim. If it is wrong,
one row and one realiser change.

## What was checked

Sources fetched 2026-12-25 from the main branches and **read, not run**, unless it says so.

- **Our code.** `StoreTurn` and `StoreView` carry neither origin, asker nor batch. Both shells give a new
  document to the first window without one, and neither looks whether it is showing a dialog, so case B is
  real today. `diogenes-store` depends on no plan, nor may `diogenes-plan` depend on the store
  (`xtask/src/layout/rules.rs`): hence the generic function. The KDE plan's documentation already
  says that which thing Close closes "is the resolver's to say".
- **Dolphin** ([tab widget](https://github.com/KDE/dolphin/blob/master/src/dolphintabwidget.cpp),
  [tab bar](https://github.com/KDE/dolphin/blob/master/src/dolphintabbar.cpp),
  [main window](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp),
  [global.cpp](https://github.com/KDE/dolphin/blob/master/src/global.cpp),
  [kcfg](https://github.com/KDE/dolphin/blob/master/src/settings/dolphin_generalsettings.kcfg)): bar hidden with
  one tab; `closeTab` with fewer than two closes the window; `ConfirmClosingMultipleTabs` defaults to true;
  detaching starts `dolphin --new-window` and closes the tab; its drag carries an empty `QMimeData`; Quit
  calls `close()`. Both briefs are right on all of it.
- **Konsole, which neither brief looked at**
  ([DetachableTabBar.cpp](https://github.com/KDE/konsole/blob/master/src/widgets/DetachableTabBar.cpp),
  [ViewContainer.cpp](https://github.com/KDE/konsole/blob/master/src/widgets/ViewContainer.cpp),
  [Application.cpp](https://github.com/KDE/konsole/blob/master/src/Application.cpp),
  [konsoleui.rc](https://github.com/KDE/konsole/blob/master/desktop/konsoleui.rc)): "Detach Tab" moves the live
  page to a new window *of the same process*, and a tab released over another Konsole window moves into it
  (`moveTabToWindow`). `detach-tab` is in the View menu. So KDE has a precedent for both directions,
  with live content. Its question before closing several tabs has the buttons
  "Close Window" and "Close Current Tab", and can be turned off
  ([MainWindow.cpp](https://github.com/KDE/konsole/blob/master/src/MainWindow.cpp)). I found no "merge all" there; that one is borrowed from macOS under 0019 D1.2.
- **Okular** ([shell.cpp](https://github.com/KDE/okular/blob/master/shell/shell.cpp),
  [okular.kcfg](https://github.com/KDE/okular/blob/master/conf/okular.kcfg)): `ShellOpenFileInTabs` is false by
  default, and then its Open makes another `Shell` *in the same process*. Its Quit is `close()`.
  **Gwenview** ([mainwindow.cpp](https://github.com/KDE/gwenview/blob/master/app/mainwindow.cpp)): Quit is
  `closeAllWindows`; its only `QTabWidget` is the side bar. **Kate**
  ([katemainwindow.cpp](https://github.com/KDE/kate/blob/master/apps/lib/katemainwindow.cpp)): "Quit the
  application", through `shutdownKate`.
- **GNOME.** File Roller's comment "Open each archive in a window"
  ([fr-application.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-application.c)). Papers
  takes an empty window or the one with that file, and otherwise **spawns a process**
  ([application.rs](https://gitlab.gnome.org/GNOME/papers/-/blob/main/shell/src/application.rs)). Loupe has
  `app.new-window` with Ctrl+N, and shows several files in *one* window
  ([application.rs](https://gitlab.gnome.org/GNOME/loupe/-/blob/main/src/application.rs)).
  [Guidelines on tabs](https://developer.gnome.org/hig/patterns/nav/tabs.html).
- **Apple.** [`tabbingMode`](https://developer.apple.com/documentation/appkit/nswindow/tabbingmode-swift.property):
  automatic by default, and then the user's preference decides. "Prefer tabs when opening documents",
  Merge All Windows, Move Tab to New Window:
  [Mac User Guide](https://support.apple.com/guide/mac-help/use-tabs-in-windows-mchla4695cce/mac).
- **Microsoft.** [TabView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tab-view):
  recommended where users "open documents or web pages directly into tabs"; tear-out needs the
  `AppWindow` id of a window we make; tabs in the title bar need a declared drag region. File Explorer:
  "Open a new tab and switch to it", "Closes the active tab. Closes the window if there's only one tab open"
  ([shortcuts](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)).
- **Qt.** [`QTabWidget`](https://doc.qt.io/qt-6/qtabwidget.html): `removeTab` does not delete the page.
- **Run:** the function of item 4 with four tests (three from outside; a window that is asking, then
  answered; a failed one with two chosen; our own Open with another window empty), each for a tabbed and an
  untabbed plan; rustc 1.97.0, passes. The opposition's own sketch passes too. Both are in the session's scratch
  directory and will not last; M1's tests replace them.

**Not checked:** any of this in a running app. That our page, with its item model and selection, survives a
move between `KXmlGuiWindow`s rests on Konsole and Qt's documentation. Nothing was run on macOS or Windows.

## What the losing side got right

**The opposition**, on the store:

- *One model, tested where agents can test.* If the four window maps turn out to differ in more than widgets
  (detaching, merging, restoring, raising), its design is the remedy, and `WindowId`, `windows()` and
  `DocumentMoved` in its brief are the shape to begin from.
- *Atomicity.* A turn that must place before it closes is an ordering rule that realisers can get wrong. In
  its design there is no such order to keep.
- *A prompt that belongs to an empty window* has no name in the store. We infer its window from the front one.
- It found all four failure cases, and they are now this record's tests.

**The proposition**, on the vocabulary: `MayShare` changes nothing visible on two platforms today, so an author
gets no feedback on whether they chose well.

**Misstatements that mattered.** For: Papers "otherwise opens another"
window; it is a window of another process. For: "no KDE app I read shows the way back"; Konsole
does. Against: that per-window Quit "follows from one process per window"; Okular has several windows in one
process and closes one. Against: the motion's word that Gwenview has tabs is wrong, and it was right to say so.

## Consequences for other areas

- **0002 D11** is amended: tabs, and several documents in a window, are no longer out of scope. No layout
  vocabulary follows.
- **0001 D3.2** ("the plans share ids, provenance and wording, and nothing else") is amended by one module,
  `housing`. It is no common "concrete UI" type: it is the evaluation of a datum, so that realisers go on
  holding no rules. The documentation of `diogenes-plan` must say so.
- **0003 D3, 0006 D4 rows 1 and 6, 0017**: `OpenRequested` and `CloseRequested` have the shapes of item 3.
  macOS sends vectors of one.
- **0020 Deferred**, first row: settled. A window with a failed open is replaced by an open asked for *in it*,
  and by no other.
- **Realisers.** Keep the window-to-documents map in one type each. Note in which window a prompt was
  put. Nothing may assume one document for a window on KDE: look observables, actions and title up through
  the *current* document.
- **Motion A (0017)**, whose is a toggle: "the window's" is now an answer with a price, since the store has
  no window. In Dolphin a side panel is a dock of the window and not of the tab. Its judge should
  weigh that, and may reopen item 3.6 if the answer is "the window's".
- **Automation.** The store answers for documents. Windows are the toolkits' own objects: AppKit's `windows`,
  KDE's `/MainWindow_N`. The COM and D-Bus models expose no window and no tab.
- **0010 Deferred 5**: untouched, see item 6.

## Deferred / open

1. **Tabs on Windows.** *Settled by* a tier 2 spike in 0005's frame: a `TabView` island above the native
   list; Ctrl+Tab and Ctrl+W from every band; tear-out into a second frame of ours and back; then the caption
   (0005 Deferred 6). If it works, the row becomes tabs. *Until then:* one window each.
2. **Dragging tabs on KDE.** *Settled by* an experiment under Plasma on Wayland, by hand: Konsole asks
   `topLevelAt` where the button was released, which may not see other windows there, while Dolphin uses a `QDrag`.
   Try a `QDrag` with a private MIME type that our tab bars accept, and count the lines of C++ it needs. *Until
   then:* the two commands. Due with M3's KDE realiser work.
3. **What a scripted `open` of several files waits for.** `AwaitsJob` names one job. *Settled by* M4.A. *Until
   then:* with one file, its job, as now; with several, the outcome is `Completed` once the listings have
   begun, and each document's `listing` tells the rest.
4. **A setting for where outside opens go on KDE**, as Dolphin and Okular have. *Settled by* M3's settings
   work, if the owner wants it: it would choose between two values of `placement`. *Until then:* the plan's.

## Revisit if

- A bug of the kind "a document has no window", "a window shows a closed document" or "it opened in the wrong
  window" is fixed in a second realiser. Then the opposition's store-owned windows should be taken up.
- Any reducer rule, or motion A's ruling, needs to know which documents share a window.
- KDE's tabs package finds that a page cannot be moved between windows without making its view anew.
- A second app is defined and its author cannot say whether its documents `MayShare`.
- File Roller gains tabs, or the owner finds windows on GNOME as surprising as Ark's.

## Amendments

### 2026-12-25: what building the row "M1, now" of section 7 found

What the text did not say, or could not be built as written, and what was done.

1. **Item 2, "a field in each `<P>WindowPlan`".** On Windows it is in `WindowsScenePlan`, which is that
   plan's word for it. `KdeHousing::Tabs`, `KdeTabsPlan` and `KdeBeforeClosingSeveral` are not written:
   they belong to the tabs package. `MacosHousing::placement` exists, as item 2 has it for each, and
   nothing asks it.
2. **Item 2, KDE's rule until then** is not `kde.window.shared-by-tabs`, for it would name what the plan
   does not do. It is `kde.window.one-document-for-now`, after Windows' name for the same thing. For
   `KeepApart` it is `kde.window.one-document`, because there one window each is not a limitation.
   The tabs package brings the ruled name with the ruled row.
3. **Item 2, the conformance check** is C13, beside 0002 D10.4's.
4. **`plan --explain`** finds a node by what it names, and a housing node names nothing that is declared.
   So it is asked for by its rule's id, which `plans/<platform>/outline.txt` shows beside the node:
   `plan --explain kde kde.window.one-document-for-now`. Asked about the scene, it does not mention it.
5. **Item 3.3, "one served input is one request".** The number is counted up with every input,
   whether or not it opens anything. `asked_beside` comes from `OpenRequested`, `ActionInvoked` and the
   answer to a prompt that an action raised. It is `None` for a script's `OperationRequested`, and also
   for two that the table does not have: the answer to a *declared* question, and the end of a job.
   The first app function that opens a document from either has to say what it wants (M5.B, M5.C).
6. **Item 3.5.** If *none* of the documents named is open, the intent as a whole is dropped, so that a
   script which named one is refused, as before. One named twice is closed once.
7. **Deferred 3, a scripted `open` of several of which some are refused.** Those that can be are opened, and
   the outcome is a refusal that names each of the others. "`Completed`" would hide them.
8. **Item 4, "`windows` begins with the one in front".** GTK keeps an app's windows by when each had the
   focus. Qt says only which is active: on KDE the others follow with the newest first. And a prompt
   that is raised in the very turn in which a document arrives from outside is in no window yet, so
   that window does not count as asking.
9. **An empty window beside a full one** can now exist (row 4 passes over one that is asking, and its dialog
   may then be cancelled), and nothing says what it shows. The archiver's placeholder is shown while
   `nothing-open` holds, which is about the app (0017 item 2), so on GNOME that window went blank.
   *Until it is ruled* both realisers leave an empty window the page it has. That does not help a window
   that is made empty while something is open: **New Window (M2.I, M2.J) needs the answer first.** It is
   motion A's question in another form.
10. **Item 4, "then raise the windows that took documents".** They are raised in the order of the files. KWin
    then has the last in front. GTK puts several new windows on the screen in the reverse order, so under
    sway the first of the *new* ones is in front (`docs/research/gnome-first-window.md`).
11. **Item 3.1, one gesture in one `update`.** About 200 files are within the 2 ms of 0003 D2.5; 500 took
    7.8 ms (`docs/research/store-collections-at-scale.md`). Not split up, because the request is the unit.

### 2026-12-25: by 0025

12. **Amendment 9 is settled.** An empty window shows the page for no document, whatever else is open: `PlaceholderCondition::NoDocument`.
    The realisers no longer leave it the page it has. Seen on both desktops. New Window (M2.I, M2.J) needs nothing more.

### 2026-12-25: by 0026

13. **Amendment 11 is replaced.** The 7.8 ms were loops over all documents and all jobs, for each file. Each file costs the same
    now, however many there are; the archiver opens about a thousand in the 2 ms. That a request is not split up stands
    (0026 item 1).
14. **Amendment 7** (a refusal, where some of the files were opened) is referred to litigation (0026 "Referred", 1).

### 2026-12-25: the owner on Quit, for KDE

Item 5's row "Quit, Exit" and its note 2 are overruled **for KDE alone** by the owner's direction
`0019` D15: on KDE, Quit closes the window it was invoked in, with its tabs, as the window's own
close button does. The judge had kept Quit's plain meaning because Diogenes is one process; the
owner's view is that the process architecture is not what a window is to its user, and KDE has no
guideline that says otherwise (`docs/research/kde.md`, "Instances, windows and what Quit ends").
macOS, GNOME and Windows are as ruled. "Revisit if" gains: the owner says "for now".

**Built the same day, for windows of one document:**

15. **No effect was added for it.** `KdeActionEffect::CloseWindow` was there for Close and says what Quit does:
    the window it was triggered in, with every document in it, by one `CloseRequested`. Close
    leaves it for `CloseTabElseWindow` when there are tabs (M2.N), and Quit keeps it. `KdeActionEffect::Quit`
    (`QuitRequested`) stays in the vocabulary, given by no standard rule: a caller whose app is of
    Gwenview's kind changes one field of one row, and so would the owner.
16. **The rule** is `kde.action.quit-closes-the-window`, in place of `kde.action.role-quit`. What a role does,
    where that is fixed, is now a field of its row (`KdeRoleRule::effect`) and no longer the resolver's code.
17. **`KdeActionPlan::description` was added**, because KDE's own tool tip for Quit is "Quit application", which is untrue
    now. The plan says "Close this window" (`docs/research/kde-idiom-rules.md`, "What Quit closes").
18. **A realiser remembers in which window an action was invoked.** `CarryOut` names the document alone, as item 3.6
    wants, and the KDE realiser took the window in front where that was not enough: for a window without a
    document, and for one that had closed in between. For Quit that would have closed somebody else's
    window. M2.N's windows need the same: a tab may have moved.
19. `xtask verify kde` still asks by Quit and still means what 0023 item 1.4 says, for it has one window open,
    and has checked that.
20. **Two things still end the whole app on KDE**, neither of them ours: `quit` on Qt's own object `/MainApplication`
    of the session bus, and the end of the session.

### 2026-12-26: by 0027

Appended after 0027 (jobs that outlive their windows) was decided. Nothing above was changed.

21. **Item 6** is settled: the process lives on while a job that serves the person runs, and for no other (0027 items 1, 3).
22. **Item 5, the row "Quit, Exit", GNOME and Windows.** "Every window" is now an effect in the plan that closes every window by one
    `CloseRequested` (`CloseEveryWindow`, `CloseEveryFrame`), and no longer the end of the process, which lives on for a job. macOS' Quit ends
    the app, and asks if a job runs (0027 item 5).
23. **Item 3.5**, one question for a whole `CloseRequested`, stands for whatever may one day be lost by closing. A running job is not that, so nothing
    asks today (0027 item 2).
24. **Amendment 20**, `quit` on Qt's own object: it is to be intercepted, and closes every window without ending a job (0027 item 5, KDE).

### 2026-12-26: by M2.I

25. **Item 5, New Window on GNOME** is the catalog action `app.new-window`, first in the primary menu together with Open, as in Image Viewer. Its window is that of an empty
    start. The plan has it; until M2.L the shell says in the log that it cannot do it yet.

### 2026-12-26: by M2.K

26. **Item 5, New Window on macOS and Windows** is as ruled, and so neither plan has it: macOS has no window without a document, and Windows' is M3.F's to add.

### 2026-12-26: by M2.N, tabs on KDE

Built as ruled. What the text left open, the smallest way:

27. **"Revisit if", the third condition, does not hold.** A page goes from one `QTabWidget` to another as it is: rows, selection,
    current row and scroll place are the same before and after, also once the first window has gone. Tested with 100,000 rows and seen.
28. **Item 2, `KdeBeforeClosingSeveral::Ask`** has more than three fields (`KdeCloseSeveralPlan`): the title, the words and the name in
    the settings of "Do not ask again", icons, and its reason. It is a `KMessageDialog`, which is a `KMessageBox` that answers later:
    closing a window is a callback, in which no event loop may begin (0004, amendment 29).
29. **"Do not ask again"** means that the window closes, whichever of the two actions it was checked with. With Cancel nothing is kept.
30. **Item 2, `KdeTabsPlan::tab_menu`** was added. The tab's menu is about the tab that was clicked, shown or not, so its items cannot be
    the window's actions. It has Detach Tab and Close Tab.
31. **Item 5, the next and the previous tab** are in the View menu, below Detach Tab and Merge All Windows. Dolphin has them in none; the
    guidelines say that the menu bar shows everything, and only what is in a menu is on D-Bus.
32. **Item 5, Merge All Windows.** A window that is asking something keeps its tabs, as its question would go with it. An empty window
    stays. The tab that was shown where it was invoked still is.
33. **Item 5, New Window** is in File above Open, at the point that KDE's file has for it (`KdeRcFile::OursAt`).
34. **A question that is about no document** is put in the window where its action was invoked, and only failing that in the one in front.
    Under KWin a window is not in front the moment it is made.
35. **C13** also asks that the two actions which make tabs and windows into each other are there.
36. **`quit` on `/MainApplication`** (amendments 20, 24) now runs into the question of each window that has several tabs, and ends nothing
    until it is answered. M2.M intercepts it, and should decide whether a script is asked.
37. **Not settled: the tab of an archive inside another** has no text, for the store does not say its name (`DocumentLocation::Nested`).
    A window without a title could pass; a tab without one cannot. The first package that opens such an archive has to have it.

### 2026-12-26: by 0029, as built

- **Amendment 7 and Deferred 3** are history: a call for several files is answered file by file, when the last of them is over (0029).

### 2026-12-26: by M2.M

Appended by the package that built KDE's job surface and dialogs. It settles an item.

- **Amendment 36: a script is not asked.** The plan has it (`KdePlan::quit_from_outside`, rule `kde.quit.nobody-to-ask-over-dbus`): a `quit` over the bus closes every window, however many tabs it has.
  Nobody may be there to answer, nothing is lost by closing, and jobs go on (0027 item 5).

### 2026-12-27: by M3.F, New Window on Windows

38. **Item 5 is done:** "New window" is first in the overflow of the command bar and first in the classic File menu, with Ctrl+N as in File Explorer, unless an action has the role New (item 5.1). An app without a browser has none.

### 2026-12-31: by M3.AE, names on KDE's tabs

39. **How much of a name a tab has is in KDE's plan** (`KdeTabsPlan::names`, rule `kde.window.tab-names-cut-and-without-keys`): 40 characters at most, less where there is no room, cut at the end, and no letter of it is a key. All of it as in Dolphin. The record had said nothing of it, and a long name made its tab wider than the window. The whole name and its place are in the tab's tool tip, as before.
