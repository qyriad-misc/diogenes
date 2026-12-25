# Brief 13, against: the store houses its documents

**Summary.** The proposition gives the realiser a decision (which window a document takes) whose
inputs the store has and discards, and whose consequences (a failed document is given up, a
window with three archives closes or does not) are changes to the store. I champion one
alternative: **the store owns which window holds which documents, as small identity-only state;
the plan supplies the platform's policy as data; the realiser makes the store's windows real and
reports what the user did to them.** The definition says in one typed fact that its documents
*may share a window*, which is what `0019` D7 asks for and `Independent` does not say.

Repository facts are from the working tree of 2026-12-25; KDE and GNOME sources are the main
branches as fetched that day (read, not run).

## Conceded

- **The definition must not name tabs.** Tabs are idiom, and a platform rule chooses them.
- **Close, New Window, Detach and Merge as catalog actions**, added by rule: right, and kept.
- **The per-platform outcomes.** KDE tabs; macOS one `NSWindow` each with AppKit's tabbing left
  on; GNOME and Windows one window each for now. I dispute who computes the outcome, not these.
- **Geometry, stacking, tab-bar visibility, tab tear-off** are presentation and stay in the
  realiser. The store should know no more than identity, membership, order and which is shown.
- An obstacle on my side: the store's documentation says windows are something "the store has
  none" of (`StorePlatformRequest`, citing `0017` item 4). That describes today's division of
  work and explains `BringForward`; it was not a ruling on this question, which `0020` refers
  here. My alternative does amend it.

## What is wrong with the proposition

**1. The realiser does not have the facts the rule needs.** Point 2 says `RequestOrigin` decides
between "here", "a new tab" and "a new window"; point 4 says the store never hears of a window.
But the origin ends in the store: `open_document` hands it to the disposition policy, creates the
document, and the turn that reaches the realiser (`StoreTurn`) carries no origin, no asking
window, and nothing saying which documents came from one gesture. Both realisers therefore
diff `view.documents()` against their windows and give the first newcomer to the first empty
window (`open_windows_for_new_documents` in `diogenes-realise-gnome/src/shell.rs` and
`diogenes-realise-kde/src/shell.rs`: near enough the same twenty lines, twice). KDE's comment
says the empty window "is the window that asked for it". Nothing checks that, and nothing can.

The easy repair is to put the origin and the asking window in the turn. Then the store *has*
heard of a window, and four realisers each interpret a placement policy over it in toolkit code.

**2. Placement is not only presentation.** "A window showing a failed open is taken over" means
the failed document leaves the store. Closing a window means closing its documents, perhaps after
asking. These are transitions of store state decided by state the store cannot see, so they
become several dispatches from inside `ChangeSink::apply`, spread over turns.

**3. It cannot be tested where the project can test.** Two of the four frontends cannot be run by
the agents who build them; `0001` gives that as a reason for resolving idiom ahead of time. The
same reasoning applies here. `0006` D4 row 6 set the standard for closing: "One decision, in
`update`, tested on Linux." The proposition gives that up as soon as a window holds two documents.

**4. The vocabulary says the wrong thing.** `0019` records that a definition "has no way … to say
that its documents may share a window; that is now a required addition". `Independent` with its
only alternative left out says nothing a document kind does not already mean. And a KDE rule keyed
on it gives tabs to every multi-document app, although the owner's reasons were about apps like
this one, and KDE's own apps differ: Dolphin and Okular have tabs, Gwenview and Ark do not
(Gwenview's only `QTabWidget` use in
[`mainwindow.cpp`](https://github.com/KDE/gwenview/blob/master/app/mainwindow.cpp) is its side
bar, so the proposition's "Dolphin, Okular, Gwenview" is wrong about the third).

## The alternative

**Vocabulary**, on the document kind and not the app, since two kinds may differ:

```rust
// diogenes-ui-model/src/document.rs
pub enum DocumentCompany {
    /// At most one is open.
    Alone,
    /// Several may be open, each complete by itself.
    Several { sharing: DocumentWindowSharing },
}
/// Whether moving between open documents is part of the work. Permission, not a request:
/// a platform without the idiom ignores it, and gives its reason in the plan.
pub enum DocumentWindowSharing { MayShare, Apart }
// DocumentKindDeclaration gains `company`. The archive: Several { sharing: MayShare }.
```

Well-formedness: an Open action whose file parameter takes many, over a kind that is `Alone`, is a
`DefinitionProblem`. Over `Several` it means one document each.

**Policy**, in `diogenes-ui-model` because both the plan and the store may name that crate and
neither depends on the other. Each `<P>Plan` holds one, with its `Because`. The composition root
hands it to the store as `with_open_disposition_policy` is handed today, so a caller who knows
better can override it.

```rust
pub struct WindowHousingPolicy {
    pub capacity: WindowCapacity,             // OneDocument | SeveralAsTabs
    pub opened_in_a_window: WindowPlacement,  // InThatWindow | NewWindow
    pub opened_from_outside: WindowPlacement, // outside: the last active window, or a new one
}
```

| | capacity | own Open | from outside | evidence |
|---|---|---|---|---|
| KDE | `SeveralAsTabs` | `InThatWindow` | `NewWindow`, one for the whole gesture | Dolphin: `OpenExternallyCalledFolderInNewTab` defaults to `false` ([kcfg](https://github.com/KDE/dolphin/blob/master/src/settings/dolphin_generalsettings.kcfg)), and the remaining URLs go to *one* `openNewWindow` call ([global.cpp](https://github.com/KDE/dolphin/blob/master/src/global.cpp)) |
| macOS | `OneDocument` | `NewWindow` | `NewWindow` | an AppKit tab *is* an `NSWindow` ([`NSWindowTabGroup`](https://developer.apple.com/documentation/appkit/nswindowtabgroup): "a group of windows that display together"), so grouping needs no store state |
| GNOME | `OneDocument` | `NewWindow` | `NewWindow` | Papers takes an empty window or the one with that file, otherwise a new process ([application.rs](https://gitlab.gnome.org/GNOME/papers/-/blob/main/shell/src/application.rs)) |
| Windows | `OneDocument` | `NewWindow` | `NewWindow` | cost, not taste: tabs in our caption are `0005` Deferred 6, unproven |

KDE is not unanimous: Okular's `ShellOpenFileInTabs` also defaults to `false`, and then even its
own Open makes a window
([shell.cpp](https://github.com/KDE/okular/blob/master/shell/shell.cpp), `openUrl`). I follow
Dolphin because the owner wants tabs and its `0019` D2 Close is already the rule. If Windows later
gets tabs, which is plausible since Explorer browses archives in a tabbed window, the placement
half is one changed value.

**Store**, bounded by the user's gestures as `StoreState` already is:

```rust
pub struct WindowId(NonZeroU64);
pub struct WindowView<'a> {
    pub id: WindowId, pub documents: &'a [DocumentId], pub shown: Option<DocumentId>,
}
impl<'a> StoreView<'a> {
    pub fn windows(&self) -> impl Iterator<Item = WindowView<'a>> + 'a;
    pub fn window_of(&self, document: DocumentId) -> Option<WindowId>;
}

ActionContext::window: Option<WindowId>               // beside `document`; an empty window has an id
Intent::OpenRequested { locations: Vec<DocumentLocation>, origin }          // one gesture, one intent
Intent::WindowRequested                                                     // "New Window"
Intent::WindowCloseRequested { window: WindowId }                           // one gesture, one decision
Intent::WindowActivated { window: WindowId }
Intent::DocumentShown { document: DocumentId }                              // a tab was chosen
Intent::DocumentMoved { document: DocumentId, to: DocumentPlace }           // detach, merge, drop
pub enum DocumentPlace { NewWindow, Window { window: WindowId, before: Option<DocumentId> } }
```

Intents about a collection keep naming their document only. Settings and fact sheets are not
housed. The last three intents are reports in the sense that `SelectionEdited` is one, whose
documentation says "the toolkit already shows it": Qt moves the tab, the store agrees, and the next
turn finds nothing to do. A toolkit that needs a window during a drag (WinUI's
[`TabTearOutWindowRequested`](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tab-view)
asks for one) dispatches and reads back, as `0006` D4 row 1 already does.

**The rule, stated once** (pure, in `update`):

1. An open that resolves to `AlreadyOpen` goes nowhere: its window comes forward and shows it.
2. Asked in a window that is *vacant* (empty, or holding only a document of which nothing could be
   read): that window. The unread document is closed in the same `update`.
3. Asked in an occupied window: `opened_in_a_window`.
4. From outside: a vacant window *that is not waiting for its own Open*, else `opened_from_outside`.
5. Several from one gesture: under `SeveralAsTabs`, together; under `OneDocument`, the first by
   1–4 and a new window for each of the rest.

**The realiser** compares `view.windows()` with its own, as it now compares documents: make, drop,
move, show. It has no "if empty".

## Where the proposition fails and this does not

**A. KDE: three archives from Dolphin.** The user has one archive open, selects three others in
Dolphin and presses Enter. By the convention above they belong together in one new window. Today
`open_files` dispatches one `OpenRequested` per file, and the realiser finds three new documents
with no sign that they are one gesture or came from outside. To do it right it must keep its own
table of paths it was handed and match it against documents afterwards, allowing for those that
were already open and those the disposition extracted without a window. With one intent carrying
the gesture, the store places them where it creates them.

**B. KDE and GNOME: the window that asked loses its place.** An empty window is showing its file
dialog. Meanwhile the user double-clicks `a.zip` in the file manager. The realiser gives `a.zip` to
the empty window, underneath its own dialog. The user then picks `b.zip`, and it opens somewhere
else, because `ActionContext` had `document: None` and nobody recorded who asked. Rule 4 prevents
it: the store holds the pending `Gather` prompt, and with `ActionContext::window` it knows which
window is waiting.

**C. GNOME, KDE and Windows: Open… in a window whose archive could not be read.** `0020` keeps the failed document
in the store, with its failure. The proposition puts `good.zip` into that window. Either `bad.zip`
stays, a document in no window that D-Bus and COM still list, or the realiser dispatches a
`CloseRequested` nobody asked for. Then its order against the teardown matters: `apply` first
destroys the windows of closed documents, and this window belongs to one until it is rebound. In
the store it is one transition, with one test.

**D. KDE: closing a window with several tabs.** Tabs A, B, C; a job runs on B. `0006` D4 row 6
(written for macOS; the GNOME realiser cites it too) has the store decide a close and raise a prompt
for running jobs. That prompt is not built yet, and whether KDE asks is M2's to settle; suppose it
does. The proposition's intents name "their document and never a window", so the realiser sends three `CloseRequested`. A and C go at once, B asks, the user
says Cancel, and two archives are gone from a window they decided to keep. Dolphin treats this as
one gesture with one question ("You have multiple tabs open in this window, are you sure you want
to quit?", `closeEvent` in
[dolphinmainwindow.cpp](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp)).
`WindowCloseRequested` asks once and closes all or nothing.

I wrote the placement rule and the close decision as about 60 lines of plain Rust in
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m13against/housing.rs`. Four tests, one for
each of A–D, pass with no toolkit (rustc 1.97.0; B and C under both the KDE and the GNOME policy).
It is a sketch with toy ids: it shows that the rule is pure and small, not that it is integrated.

## Commands, and the end of the app

| Command | Added when | Does |
|---|---|---|
| Close | always | KDE: `CloseRequested` for the shown document; when none is left the window goes (Dolphin). An empty window: `WindowCloseRequested`. Elsewhere: the window |
| New Window | `Several`, where the platform's apps have it | `WindowRequested` |
| Detach Tab, Merge into… | `SeveralAsTabs` | `DocumentMoved` |
| New Tab | not planned | an empty tab has nothing to browse; Open… makes tabs |
| Quit | always | `QuitRequested`, the whole app; per-window Quit follows from one process per window, which ours is not |

On KDE, detach and merge are ours to write in any case. Dolphin's `detachTab` starts
`dolphin --new-window` with the tab's URL and closes the tab
([dolphintabwidget.cpp](https://github.com/KDE/dolphin/blob/master/src/dolphintabwidget.cpp)); I
found no detach in Okular's `shell.cpp`. We cannot copy the process trick without listing the
archive again, so moving a live `DocumentId` between windows is the design, and the store is where
`DocumentId`s live.

`0010` Deferred 5 stays open and becomes a question about state: `windows()` is empty and a job is
unfinished. The store reports it; the pending ruling says what follows.

## What it costs, honestly

- **Two copies of membership**, the toolkit's and the store's, which must agree. The project already
  pays this for selections, by the same report-and-compare method, for something far larger.
- **macOS tab groups stay invisible to the store.** That is correct while one tab is one window, but
  a script asking which archives share a tab group is answered by AppKit.
- **"Last active" depends on focus reports.** It is used only for `InThatWindow` from outside, which
  no platform's default chooses, and never for observables, where `0017` item 2 noted that a
  "document in front" would be wrong.
- **`OpenRequested` changes shape** (`location` to `locations`), touching both realisers and the core.

## What changes now

M1: `WindowId`, `windows()`, the policy and the rule in `diogenes-store`; `ActionContext::window`; both
`open_windows_for_new_documents` functions replaced by a comparison; every platform at
`OneDocument`, so what changes visibly is that B is fixed and the failed window in C is reused, which `0020` left
to this motion. Next: `DocumentCompany`,
the KDE rule and its tab realisation. With M2.G, where prompts about jobs arrive:
`WindowCloseRequested` asks once. M4: automation reads `windows()`.

**If the judge keeps windows out of the store**, the least that makes the proposition workable is
that the turn carries, for each new document, its gesture, origin and asking window, and that one
shared pure function does the placement. That is this alternative with its state kept in four
places instead of one.
