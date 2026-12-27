# Brief against motion 43's proposition

**Summary.** The proposition is right that columns need commands, and wrong in three places: on Windows it gives no way to *choose* columns by keys, it keeps what only a pointer can make or undo, and it offers to sort by columns that are not there.
I champion **"a view menu on all four platforms, and nothing is kept that no key can put back"**: commands for the columns that are shown, a planned "Reset Columns", and a memory that cannot be planned without it.
It is a synthesis on (A) and (1): the definition still does not change, GNOME keeps no widths, and macOS gives up `autosaveName`, which keeps the sort that the proposition says is not kept.

Read 2026-12-27; nothing was run for this brief. Code is as in the tree today.

## What the proposition gets right

- (A) over (B) and (C). A key that no app has will not be found, and `ColumnDeclaration::{sort, standing}` already states the intent.
- The words and places of Dolphin and Files.
- Kept for the app and not for each archive: a list of every archive that anybody opened is a cost to privacy with little return.
- The store does not learn of columns, and the sort stays the document's (`0045` section 6).
- Keeping things at all. Microsoft's guide asks for more than I do: "If users can change views, group, sort by columns, or change columns and their widths and order, make those settings persist" ([list views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views), written for Windows 7). I follow it on Windows but for the sort, as the proposition does.

## Where it goes wrong

### 1. Windows: half of the question has no answer

Somebody without a pointer wants to see which files of an archive are encrypted. "Encrypted" is hidden at first (`plans/windows/outline.txt`, `windows.column.on-request-in-the-header-menu`).
The proposition says only that "the header itself takes the keyboard, as in Explorer". What it cites for that, F6, arrows and Enter, *sorts*. Nothing says how a column is added, and the motion's own table has "not verified" there. The gap that this motion exists to close stays open on a platform that is "a first-class target".

The reason given is that "a rule for four platforms that says 'a menu' would be wrong for one". That is mistaken:

- Explorer in Windows 11 has a menu for it on its command bar, "Sort and group options", "to sort content by name, date modified, type, and more" ([Windows Central](https://www.windowscentral.com/whats-new-file-explorer-windows-11); press, since I found no page of Microsoft's that describes it).
- The guide that the motion quotes for the header *also* says: "If users can change the sort order and grouping, provide Sort By and Group By context menus."
- Our Windows plan already has places for it: a command bar, and a classic menu bar with a "View" of one item.

The header is also the less certain way. Explorer's behaviour is not evidence for ours: `0005` chose `SysListView32`. Microsoft does say that one can do it "by setting focus on the column header control", and `HDM_SETFOCUSEDITEM` [exists](https://learn.microsoft.com/windows/win32/controls/hdm-setfocuseditem), so I expect that it can be built. But the motion lists it under "Not checked". It should be an addition, and not the only way.

### 2. GNOME: a width that outlives its reason

At 100 % somebody drags "Modified" narrower to see more of a name. GTK writes `fixed-width`; our cells then drop their request, and measuring again no longer moves that column (`0043` section 3; `GnomeColumnRoom::is_the_persons`). Today that ends with the window.

The proposition writes the number down. Later the person sets large text, 150 %. Every new window now has a date column in yesterday's pixels, and the date is cut in each of them.
`0043` threw out `Fixed(u32)` because "no number of pixels is right in every font, text size and locale". Keeping widths brings that number back for good.
The only way out is a double click on the edge: in GTK 4.24.1 that is where −1 is set again ([gtkcolumnview.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnview.c#L1456)). **It needs a pointer.** So a motion about an accessibility gap makes a lasting one, and for people who enlarge text.
Files, whose menu the proposition copies, keeps no widths.

### 3. KDE: a slip that stays

`QTreeView` lets a pointer drag columns about, and we do not turn it off. One drag also changes widths for good: after the first, "all widths are the user's" and the name no longer takes what is left (`share_out` in `crates/diogenes-realise-kde/src/collection/columns.rs`).
So somebody at a small window nudges an edge. By the proposition every later window, a maximised one too, begins with a name as narrow as that, and with whatever order was dragged. "Show Additional Information" has check marks only. It restores neither order nor width, so for somebody without a pointer there is no way back but to edit a file.

Dolphin, which does keep widths, has a way back: "Automatic Column Widths" in its header's menu ([dolphinview.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinview.cpp#L1449)). The proposition copies the memory and leaves that out. The motion notices ("what is kept should be possible to reset"), and the proposition does not.

### 4. GNOME: sorting by what is not there

(A) plans "sort by it" for each sortable column. All nine are sortable, and on GNOME six are hidden at first. Choose "Created" while it is hidden, and the list is in an order that nothing explains.
`0043` section 5 rules this out: "So no list is sorted by a column that is hidden." The proposition either breaks that record or needs a rule that it does not state.
It also gives a submenu of nine, where the [guidelines](https://developer.gnome.org/hig/patterns/controls/menus.html) want three to six, and does not say in which menu. The one that we have is the primary, for "standard features which every app is expected to have".

### 5. macOS: the sort is kept all the same

"By what a list is sorted is not kept", while the plan has `autosave_name`. Apple: the table saves widths, order, "**any applied sort descriptors**, and the table column hidden state" ([autosaveTableColumns](https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns)).
Somebody sorts by size and closes the window. The next archive's table has "size, descending" from AppKit, and its store "name, ascending". Either the arrow is wrong, or the restored descriptor has to be told apart from a click before it becomes a `SortRequested`.
Setting the descriptors again after the restore may mend it; that is untested, and the proposition does not mention the conflict.

## The alternative

**Rule 1. Commands for the columns are in a menu about the view, on every platform.** Sorting is offered by the columns that are *there*.
**Rule 2. Nothing about columns is kept that no key can put back.** The plan's type says so.

### Types

```rust
// diogenes-plan, shared: the facts are the same on all four
/// What a new window takes over from what somebody did to a list's columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedColumnMemory {
    /// The key it is written under. Not a setting: no page shows it, the store does not know of it,
    /// and no script sees it (as `UtilityPane::remembered_as`).
    pub remembered_as: Cow<'static, str>,
    /// Whether widths are kept beside which columns there are and their order.
    pub widths: PlannedWidthMemory,
    /// Puts back all three as planned, in this window and in what is remembered.
    /// Not an `Option`: what cannot be reset by a command may not be kept.
    pub reset: PlanLabel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlannedWidthMemory {
    /// They end with the window, because they are measured from the font (0043).
    EndsWithTheWindow,
    Kept,
}

// on GnomeColumnViewPlan, KdeTreeViewPlan, MacosTablePlan (in place of `autosave_name`)
// and Windows' collection band:
pub column_memory: Option<PlannedColumnMemory>,   // None: nothing is kept. A caller may choose that.

// diogenes-plan/src/kde.rs; the other three have the same nouns in their own catalogs
pub enum KdeActionEffect {
    // …
    /// Disabled while the column is not there.
    SortBy(CollectionId, ColumnId),
    SortDirection(CollectionId, SortDirection),
    ShowColumn(CollectionId, ColumnId),
    ResetColumns(CollectionId),
}
```

What is written goes by wire id, so a column that a later version adds or drops does no harm:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RememberedColumns {
    /// Every column that was known, in the person's order.
    pub order: Vec<RememberedColumn>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RememberedColumn { pub id: String, pub is_there: bool, pub width: Option<u32> }
```

A column that is not in it is placed and shown as the plan says; an id that is not known is skipped, with a line in the log.

### Each platform

| | Sorting | Columns | Kept |
|---|---|---|---|
| **GNOME** | a secondary menu in the header bar, "View Options": a section of the shown columns, and one of "Ascending", "Descending" | "Visible Columns…" there: Files' dialog, with a switch for each, "Move Up", "Move Down", and "Reset Columns" | which, order |
| **KDE** | View > "Sort By": the shown columns, "Ascending", "Descending" | View > "Show Additional Information": eight check marks, and "Reset Columns" | which, order, widths |
| **macOS** | View > "Sort By" | View > "Columns", with "Reset Columns" | which, order, widths, written by us |
| **Windows** | "Sort" on the command bar, and in the classic "View" | "Columns", in both, with "Reset columns" | which, order, widths |

- **GNOME's menu stays inside the guidelines without a submenu.** Three columns, two directions and the dialog are six items; with all nine shown, twelve, which is the most they allow. The guidelines say that a secondary menu holds "actions and settings for a particular view or content item".
  The realiser needs little for it: GTK leaves out an item with `hidden-when="action-disabled"`, and Files does this in the [very same menu](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/menu/nautilus-toolbar-view-menu.ui).
- **Windows' header** takes the focus as well, once a run has shown that it does. The ruling does not hang on it.
- **Putting away the sorted column** follows `0043` section 5 on GNOME as built. KDE's realiser does today what it does, and I ask for no change there.
- **The commands act on the window,** as the pane's does (`0025` item 4.4: "It is the window's, so on KDE it stays as it is when the tab changes"). So on KDE a check mark in View does not flip from tab to tab, which the proposition leaves open. Another window keeps its own, and a new one begins as the last change left it (`0025` amendment 35).

### Checks

1. Every sortable column has a sort command, and every one but the identifying has a way to be shown, **on all four**.
2. A plan with a `column_memory` places its reset where a key reaches it.
3. A realiser test: hide, move and widen; reset; a new window equals the plan's first one.

With them the two known faults leave `verify`.

### The same scenarios again

| | Proposition | Alternative |
|---|---|---|
| Windows, "Encrypted" by keys | no way stated | "Columns" on the command bar |
| GNOME, narrowed at 100 %, then 150 % | dates cut in every window until somebody double-clicks | the next window measures anew |
| KDE, a nudged edge or a dragged column | in every later window, no way back by keys | "Reset Columns" in View |
| GNOME, sort by the hidden "Created" | contradicts `0043` | not offered until the column is shown |
| macOS, sorted by size | AppKit brings it back, the store does not | not written, so nothing to reconcile |

## What it costs

- **A button more in GNOME's header bar.** It has to be looked at in 360 pixels. Were it too much there, the same two sections could go into the primary menu at that width, against the guideline.
- **Two steps to sort by a hidden column.** Dolphin allows it in one. I think an order that one can see is worth the step, and `0043` has decided it for GNOME.
- **macOS writes by hand** what AppKit would have done, some lines in the realiser. In exchange the four plans say one thing, where today one remembers and three do not.
- **On KDE, macOS and Windows no key *moves* a column or sets a width.** That is a gap that remains, and should be recorded as one. It harms less than the proposition's: the person who lacks the pointer is no longer left with what a pointer did.
- **"Reset Columns" is our wording,** found in none of the apps.

## If the judge prefers the proposition

Then these four, each separable: a way to choose columns by keys on Windows; a reset wherever something is kept; no widths on GNOME; and a stated order between AppKit's restore and the store's sort.
