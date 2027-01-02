# Decision 0020: What the first realiser found missing: a document that cannot be read, the kind of a row, a folder one has left

## Status

Decided 2026-12-25; ruled by a single neutral judge **without advocates**. The items are gaps
found while implementing the first realiser (M1.K, M1.L) and reviewing it, not questions
between two designs. The judge was also the reviewer and applied the rulings.

| Item | Outcome |
|---|---|
| 1. A failed open looks like an empty archive | ruled: `StoreView::listing`, `UnreadablePart`, a node in each plan; applied on GNOME |
| 2. The kind of a row | ruled: `CollectionSnapshot::kind` |
| 3. The selection when one leaves a folder | ruled: cleared by the store |
| 4. A splice that covers the list | ruled: two signals above 100 000 inserted rows |
| 5. Smaller nouns | ruled: how long a job's row stays; the smallest window; first focus. Deferred: the rest |
| 6. What is shown of a hostile name | ruled: `legible_text` |
| Which window a new document takes, or replaces | **referred to litigation**, with tabs (0019 D7) |

## Decision

### 1. A document that could not be read

**The store** says it of each document, without the word "job" being needed to ask:

```rust
// diogenes-store, document/mod.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentListing<'a> {
    Underway { job: JobId },
    Complete,
    Stopped,
    Failed { job: JobId, failure: &'a JobFailure, nothing_listed: bool },
}
impl<'a> StoreView<'a> { pub fn listing(&self, document: DocumentId) -> Option<DocumentListing<'a>>; }
```

It is compared in every turn, like a job's state. `nothing_listed` counts the entries that came,
not the rows shown, because rows arrive after the end of the job.

**The vocabulary** has a slot for it in a browser scene:

```rust
// diogenes-ui-model, scene.rs
pub struct UnreadablePart {
    pub id: PartId, pub heading: PhraseKey, pub incomplete: PhraseKey,
    pub way_out: Option<ActionId>, pub offered_on: PlatformSet,
}
BrowserSceneDeclaration::unreadable: Option<UnreadablePart>
```

It is a placeholder by 0002 D5's definition ("what stands in for content when there is none, and
the way out") and not a `PlaceholderPart`, whose condition is an observable with one value for the
app (0017 item 2) and whose explanation is a declared message. If only some entries were read it is
a notice by the same section ("a lasting condition"), titled `incomplete`. The explanation is always
`failure.what` and `failure.remedy`.

**The rule.** `nothing_listed` decides between the columns.

| Platform | Nothing was read | Some was |
|---|---|---|
| GNOME, **written** | a status page in the list's place: `GnomePartRealisation::Unreadable` | an `AdwBanner` over the list; the reason is in the job's row |
| KDE, owed | a `KMessageWidget` of type `Error` at the top of the window's content, over the empty list, with heading, reason and remedy, and the way out as its action | the same, type `Warning`, over the list |
| macOS, owed | an alert with heading, reason and remedy; dismissing it closes the document | a notice over the list |
| Windows, owed | an `InfoBar` of severity `Error` over the empty list, not closable, with the way out as its button | the same, severity `Warning` |

```rust
// diogenes-plan, gnome.rs
pub struct GnomeUnreadablePlan {
    pub icon: GnomeIconName, pub title: PlanLabel,
    pub button: Option<GnomeStatusPageButton>, pub incomplete: PlanLabel,
}
```

Rule `gnome.part.unreadable`: icon `dialog-error-symbolic`; the button by
`gnome.placeholder.way-out-suggested`.

1. The part is offered only where a plan has a node (0002 D5.4). The archiver's is offered on GNOME.
   Whoever writes a platform's row adds the platform there. **Until then a realiser still may not
   leave the empty list alone**: it shows the failure's words as its row above says, and names the
   missing node in its log.
2. **Trying again is opening again.** An open that finds its document lists it again if its
   listing failed. This amends 0013 C10.3, whose "nothing" supposed a listing.
3. A listing that failed with nothing read has no row among the jobs besides.

### 2. The kind of a row

```rust
impl CollectionSnapshot { pub fn kind(&self, entry: EntryId) -> Option<CellKind<'_>>; }
```

Every row has one, whatever columns are declared. `None` is an entry of an earlier listing. An
icon is taken from this and never from a cell. No hidden column.

### 3. Leaving a folder

`Intent::LocationRequested` for another folder than the current one clears the selection of the
collection and names it in `selections_set_by_store`. A view of a whole tree never sends it.

### 4. A splice that covers the list

The GNOME adapter replays a splice of the folder shown in one signal, as 0010 D4.4 has it, unless
`removed > 0` and `inserted > LONGEST_SPLICE_IN_ONE_SIGNAL` = 100 000. Then it is replayed as
`Rebuilt` is, in two, and focus and place are restored by 0010 D4.5.

### 5. Smaller nouns

What does not vary is said in the documentation of the plan's node (0018 item 6), not in a field.

| Point | Ruling |
|---|---|
| How long a job's row stays | while it runs; a failed one until the window closes, but for item 1.3. In `GnomeHeaderControl::JobsButton` |
| The smallest window | libadwaita's own, 360×200, which is all a breakpoint needs. No noun. A plan with a condition on width can be executed once somebody writes it |
| First focus | what comes to be shown has it: the list, or the button of a page. In `GnomeColumnViewPlan` |

Of the choices the shell's engineer listed, these are mechanics and stay in the realiser: turns at
idle priority; an app that is started again comes to the front; the spacing of the popover. Two are
decisions with no home yet: see "Deferred".

### 6. What is shown of a name

```rust
// diogenes-store
pub fn legible_text(text: &str) -> Cow<'_, str>;
```

A line break shows as `⏎`; every other control character, and U+202A–U+202E and U+2066–U+2069, as
`�`; everything else as itself. Every string that an archive, a path or a job's report had a hand in
passes through it on its way to a toolkit, on all four platforms. The snapshot keeps the true name.

## Why

**1.** Asking the jobs could have been made to work, and is what KDE's engineer would have written a
second time: find this document's jobs, know which operation is a listing, take the last. The store
knows all three. The two flags are one enum because a list and a reason exclude each other in all
but one case, and that case must not be forgotten.

*Why a page and not a dialog on GNOME.* The guidelines say of error dialogs that they "should be
avoided where possible, since they are disruptive". Document Viewer and Image Viewer both have a page.
Only File Roller, the oldest of them, has a dialog. *Why a message widget on KDE.* Ark does exactly
that. *macOS* has no window for a document that did not open: an open that fails hands its error to
AppKit, which presents it. We learn of it after the window is there, so the window goes when the
alert does. *Windows* says of a `ContentDialog` that it is for what the user must read before going
on; here they can go on.

**2.** A hidden column would be a declaration whose only purpose is to be ignored by every view but
one, and `--explain` would have to say so. The table has the kind of every row already.

**3.** 0003 D6.3 gives its reason: "what cannot be seen is not selected, so a destructive action
never applies to rows a filter is hiding". A folder one has left hides rows as well as a filter does.
It is done in the store, because each folder-at-a-time adapter would otherwise have to.

**4.** One signal costs 0.63 µs for each inserted row, two cost about 65 ms whatever the number.
They meet near 100 000. Below that one signal is cheaper *and* keeps widgets and focus, so the limit
is the point where it stops being better and not the point where it passes a frame.

**6.** 0007 D6 flags hazards and fixes none. That is about what is *done* with a name. A label that
turns `txt.exe` into `exe.txt` is not showing the name, so putting a sign there is the faithful
choice, and leaving the character out silently would not be. One sign and not `U+202E` spelled out:
the control pictures (U+2400) were too small to read, and a spelled-out code point lengthens a
name that a column cuts in the middle. Right-to-left letters and marks stay, as they are how
some names are written.

## What was checked

GTK 4.24.1, libadwaita 1.10.0, under `tools/headless-run --desktop gnome`, 2026-12-25.

- **Run:** `not-a-zip.zip` shows the page, with nothing about it left in the header bar;
  `name-hazards.zip` opens and the End key alone goes to its last row
  (`docs/milestones/m1/gnome-unreadable.png`, `gnome-hostile-names.png`). `links.zip` shows a folder's and a
  link's icon. Labels with 17 kinds of character, photographed (`docs/research/gnome.md` §8.4).
- **Measured**, release build, single run, 10⁶ rows: a covering splice with a row focused 77 ms and
  205 rows asked for; it was 633–641 ms and 1 000 410.
- **valgrind 3.27.1**, memcheck without checks of undefined values: the app opening three
  archives, closing a window, About, Quit; and the adapter's twelve tests. No invalid access. With
  leaks looked for, three windows closed one by one: everything lost was fontconfig's.
- **Read:** Papers `pps-window.blp` (`error_page`: `dialog-error-symbolic`, "Unable to Open Document",
  a suggested "Open Other File…"), <https://gitlab.gnome.org/GNOME/papers/-/raw/main/shell/resources/pps-window.blp>;
  Loupe `image_page.ui` ("Could not Load Image"),
  <https://gitlab.gnome.org/GNOME/loupe/-/raw/main/src/widgets/image_page.ui>; File Roller `fr-window.c`
  ("Could not open “%s”", an error dialog); the pages on
  [dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html),
  [placeholders](https://developer.gnome.org/hig/patterns/feedback/placeholders.html) and
  [banners](https://developer.gnome.org/hig/patterns/feedback/banners.html). Ark `part.cpp`,
  `Part::slotLoadingFinished`: `displayMsgWidget(KMessageWidget::Error, …)`,
  <https://invent.kde.org/utilities/ark/-/raw/master/part/part.cpp>. Microsoft's page on
  [InfoBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar). Apple's
  `openDocument(withContentsOf:display:completionHandler:)`: "If not successful, an error object that
  encapsulates the reason". `adw-application-window.c` line 296, 1.10.0: `gtk_widget_set_size_request
  (GTK_WIDGET (self), 360, 200)`. Files 51.1 `nautilus-list-base.c` (it gives the list the focus),
  `nautilus-progress-info-widget.blp` (a cancel button with the tooltip "Cancel").

**Not checked:** the KDE, macOS and Windows rows were not run, and that AppKit presents the error is
from its documentation. A listing that fails half way was made only in tests: no file of the corpus
does it, so the banner has not been seen in the app. No screen reader. Files itself, with a hostile name.

## Consequences for other areas

- **M1.N, M1.O (KDE), now.** Icons from `snapshot.kind(entry)`. Names, cells, titles and failures
  through `legible_text`: a `QString` holds a NUL, but U+202E turns it round there too. In every turn
  match `view.listing(document)` and show a failure as item 1.1 says.
- **M1.C, M1.D or their successors.** A node and a rule for `UnreadablePart` on each platform; then add
  the platform to the part in `apps/archiver/definition/src/content.rs`.
- **0003 D6.3, D9**; **0010 D1.3, D4.4**; **0002 D5**; **0013 C10.3**: amended.
- **M2.** A cancel button in a job's row; see below.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **Which window a new document takes.** The empty one first is the title rule's consequence. Whether "Open…" on the page of an archive that could not be read *replaces* that window is not ruled | the motion on documents that share a window (0019 D7) | a new window, and the failed one stays |
| The app lives on while jobs run | 0010 Deferred 5, unchanged | it does |
| A job row's cancel button and its label | M2.I, with the first job worth cancelling. Files' is an icon with the tooltip "Cancel" | none; closing the window stops a listing |
| What a notification says; where an error of the file dialog, or a file with no path, is told | 0015 Deferred 1 (events with no declared words). GNOME's answer will be a toast | the log |
| Which kind of document opened | the first definition with two kinds: then `StoreView` must say | the one browser scene |
| **The words of a failure name our parts**: "rust-zip: says it is not a format it reads" | the engine's owner. When all refuse alike the first sentence has said it; the names belong in the log | shown |
| An entry whose name is empty has a row without a name | whoever words it; it needs a phrase | an icon and nothing beside it |

## Revisit if

- An app wants a different heading for different failures ("needs a password"): then the failure needs
  a kind, and the part a table.
- GTK's search stops fetching every row (0010 "Revisit if"): item 4 goes.
- Someone whose names need isolates (U+2066–U+2069) reports them shown as `�`.

## Amendments

### 2026-12-25: what KDE's plan must carry, exactly

Added by the same judge once the KDE realiser existed and asked. It replaces nothing above; it
spells out item 1's KDE row.

```rust
// diogenes-plan, kde.rs
KdePartRealisation::Unreadable(KdeUnreadablePlan)

/// A `KMessageWidget` above the view, as Ark has it. When, is `StoreView::listing`'s to say.
pub struct KdeUnreadablePlan {
    /// Its first line if nothing was read (`Error`). Under it the failure's `what` and `remedy`.
    pub heading: PlanLabel,
    /// The same if something was (`Warning`).
    pub incomplete: PlanLabel,
    /// The action it offers if nothing was read: `addAction`.
    pub button: Option<KdeActionName>,
}
```

1. A node of its own and not `KdeMessageWidgetPlan`, whose `shown_when` is an observable and whose
   `text` is a declared message. The types of message do not vary, so they are in the node's
   documentation and not in fields. So is that the widget cannot be closed: without it the empty
   list would be left to speak for itself.
2. The rule is `kde.part.unreadable`; its citation is Ark's `Part::slotLoadingFinished`.
3. `heading`, `incomplete` and `button` come from the scene's `UnreadablePart`: its `heading` and
   `incomplete` in KDE's casing for a message, and its `way_out`.
4. With the node, `Platform::Kde` joins `offered_on` of the part in
   `apps/archiver/definition/src/content.rs`, and the realiser's line in the log about a missing node
   goes.

What the KDE realiser shows without it (the reason and the remedy, in a widget of the right type) is
what item 1.1 asks for until then.

### 2026-12-25: by 0021

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

5. **Deferred, which window a new document takes, or replaces.** Settled: by `place_document`. A
   window whose document could not be read at all gives it up to one that is asked for *in it*, and
   to no other (0021 items 3.4, 4).

### 2026-12-25: by 0024

Appended after 0024 (contradictory archives) was decided. Nothing above was changed.

6. **Item 1.** `UnreadablePart` gains `way_past: Option<ActionId>`, offered where the failure's `way_past` is `Some`, and
   `BrowserSceneDeclaration` a slot `in_doubt`. Ruled and not built: roadmap package M1.S. The failure has the
   field already.
7. **"The words of a failure name our parts"** is settled as it says there: the names are in the log, and offsets
   with them (0024 item 3).

### 2026-12-25: by 0025, and by what built 0024's item 3

8. **Item 1.** `way_past` and `in_doubt` are built, for GNOME and KDE.
9. **Item 5.** A failed listing's row goes when the document is read again (`StoreView::is_overtaken_listing`; 0024 amendment 21).
10. **Item 1, "whose condition is an observable with one value for the app"**: an observable can be a document's now (0025). The slot
    stays as it is, for its words are the failure's.

### 2026-12-25: by 0026

11. **Item 1.2, "trying again is opening again"**, holds for a listing that somebody stopped, too (0026 item 3).

### 2026-12-27: by M3.F

12. **Item 1.1 on macOS and Windows** has a node on each now (0024, amendments 46 and 47).

### 2026-12-31: by 0071 (built by M3.AO)

13. **Item 6** stands, and so does what `legible_text` does. Beside it there is `spelled_text`, which takes the true name and says what is hidden in it, for the side pane, the tool tip and the screen reader. Whoever wants to show something hidden adds to that and not to `legible_text`.
    *2027-01-01 (third reading):* `legible_text` does one thing more since 0071 amendment 9: `�` stands for a noncharacter too, U+FDD0 among them, at which Qt ends a line.
    One sentence of the function's *documentation* gives way: that "two names that differ must not look the same". They still can: "by a blank at the end, by the two forms of "é", by letters of another script" (0071 section 5).
