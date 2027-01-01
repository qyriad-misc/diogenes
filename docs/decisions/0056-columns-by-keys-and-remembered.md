# Decision 0056: Sorting and choosing columns are commands in a menu on all four platforms, and nothing about columns is kept that no key can put back

## Status

Decided 2026-12-27; litigated (motion 43; briefs `43-for.md`, `43-against.md`). A synthesis. From the brief for: the places on GNOME and KDE, the words of the directions, AppKit's own memory. From the brief against: a menu on Windows too, the reset as a condition of keeping, the form of what is kept.
Closes `0043` Deferred 4: a width is not remembered on GNOME. Built on 2026-12-27 with roadmap M3.Y: on GNOME and KDE to the screen, on macOS and Windows in the plans (Amendments).

| Question of the motion | Ruling |
|---|---|
| 1. (A), (B) or (C) | (A) on all four. The definition does not change |
| 2. GNOME: where | the primary menu: a submenu "Sort", and "Visible Columns…", a dialog |
| 3. Directions | two commands of their own |
| 4. Windows | commands. The header takes the focus as well once somebody has seen that it can (Deferred 1) |
| 5. What is kept | which columns and their order, for the app, on all four; widths on KDE, macOS and Windows |
| 6. The sort | not kept. Every document begins in its `default_sort` |
| 7. Where, and what it is called | `PlannedColumnMemory::remembered_as`; section 4 |
| 8. Two windows | each view has its own; a new one begins as the last change left it |
| 9. Who builds it | "Consequences" |

## Decision

### 1. Commands

Each resolver makes them from `CollectionDeclaration::columns`: "sort by it" for each column whose `sort` is not `NotSortable`, "show it" for each but the identifying one, two directions, and a reset. Each has a rule with a citation, and can be overridden like any other.

```rust
// the same four nouns in GnomeCatalogAction, KdeActionEffect, MacosCatalogItem and WindowsCatalogCommand
SortBy(CollectionId, ColumnId),
SortDirection(CollectionId, SortDirection),
ShowColumn(CollectionId, ColumnId),       // not on GNOME, which has ChooseColumns(CollectionId) in its place
ResetColumns(CollectionId),               // on GNOME a button of the dialog, and no action
```

What they do is the same everywhere:

- `SortBy` sends `Intent::SortRequested` with that column and **the direction that is in force**. For the column that is sorted by already it does nothing. `SortDirection` sends the column that is in force with that direction. Both show what `StoreView::sort_requested` says, as radio items. The store gains nothing.
- `ShowColumn` and `ResetColumns` change the view and what is kept, and send nothing, but for the sort in the next section.
- All act on the view in front (on KDE the current tab's) and are disabled without a document.

### 2. Which columns can be sorted by, and what if one is put away

```rust
// diogenes-plan, shared; a field `sort_offer` on each of the four list nodes
pub enum PlannedSortOffer {
    /// Only what is there: an order that no title explains is not offered.
    ShownColumns,
    /// Every sortable one. The menu says by which it is.
    EverySortable,
}
```

| | `sort_offer` | A column that is not there | The sorted column is put away |
|---|---|---|---|
| GNOME | `ShownColumns` | its item is hidden | `0043` section 5, as built |
| macOS, Windows | `ShownColumns` | its item is greyed | as on GNOME |
| KDE | `EverySortable`, as Dolphin | its item stays | the sort stays, as built |

### 3. Each platform

**GNOME.** `GnomeMenuSection::items` becomes a list of

```rust
pub enum GnomeMenuEntry { Item(GnomeMenuItem), Submenu(GnomeSubmenuPlan) }
/// Its sections hold items only: the guidelines do not want a submenu in a submenu, so the type has none.
pub struct GnomeSubmenuPlan { pub label: PlanLabel, pub sections: Cow<'static, [GnomeSubmenuSection]>, pub because: Because }
pub struct GnomeSubmenuSection { pub items: Cow<'static, [GnomeMenuItem]> }
```

- One new section of the primary menu, after the one with "Search" and before the side pane's: "Sort" and "Visible Columns…". That makes eleven items; twelve are allowed.
- "Sort" has two sections: the sortable columns (`when_disabled: Hidden`), and "Ascending", "Descending". With the three columns of the start these are five items.
- **One `GAction` for each column**, `win.sort-by-<wire id>`, disabled while its column is not there. The state of each is the wire id of the sorted column and its target its own, which makes radio items of them. One action with a target, as Files has, could not hide a single item. The directions are one action, `win.sort-direction`.
- "Visible Columns…" opens an `AdwDialog` like Files':

  ```rust
  pub struct GnomeColumnChooserPlan { pub title: PlanLabel, pub move_up: PlanLabel, pub move_down: PlanLabel, pub because: Because }   // on GnomeColumnViewPlan
  ```

  A row with a switch for every column but the identifying one, in the order in which they stand, those that are not there too. On each row **two buttons**, "Move Up" and "Move Down", with these words as tooltip and accessible name, and not Files' menu: items of a menu have no accessible name in GTK 4.24.1, and these are the way for whoever has no pointer. The first cannot go up, nor the last down.
  At the end the button "Reset Columns", which is `PlannedColumnMemory::reset`. Every change is in force at once.
- The header's menu stays as it is.

**KDE.** In View, before the group of the tabs: "Sort By" and "Show Additional Information", Dolphin's words, names and icons (`sort`, `view-sort`; `additional_info`, `documentinfo`).

- Both are **`KActionMenu`s in the collection**, placed by name, and not `<Menu>`s of the `.rc`: KDE's command bar titles a group of items by the action whose menu they are in. `KdeCatalogActionMaker` gains `ActionMenu { label, icon, items: Cow<'static, [KdeMenuItem]> }`.
- "Sort By" has `sort_by_<id>` for each, a separator, `ascending`, `descending`: two exclusive `QActionGroup`s. "Show Additional Information" has `show_<id>` for each, a separator, and `reset_columns`, "Reset Columns".
- **The directions are worded by the sorted column**, as in Dolphin: `KdeColumnPlan` gains `sort_words: Option<KdeSortWords>` (`ascending` and `descending`, each a `PlanLabel`; `None` for a column that is not sortable). By rule on the value: `Text`, `Kind` "A-Z", "Z-A"; `ByteCount`, `Count` "Smallest First", "Largest First"; `Timestamp` "Oldest First", "Newest First"; `Ratio` "Lowest First", "Highest First"; `Flag` "Ascending", "Descending".
- **In the shortcuts dialog they stand in groups**, or it would have two rows "Size" with nothing to tell them apart. `KdeCatalogActionPlan` gains `category: Option<PlanLabel>`, "Sorting" and "Show Field", which the realiser makes a `KActionCategory`.
- Three classes more in the binding, which has 96 units of 150 (`0038`), and what `QHeaderView` needs for the order.

**macOS.** In View, before the toolbar's items: submenus "Sort By" (columns, separator, "Ascending", "Descending") and "Columns" (check marks, separator, "Reset Columns"). `MacosMenuItem::Submenu` is there. The header's menu is AppKit's own, by `tableView(_:userCanChangeVisibilityOf:)`, which refuses the identifying column.

**Windows.** Two menus, "Sort" (columns, separator, "Ascending", "Descending") and "Columns" (check marks, separator, "Reset columns"), each in both chromes:

- on the command bar an `AppBarButton` with a `MenuFlyout`: "Sort" among the primary commands, just before "Details", and the next to go into the overflow after it; "Columns" among the secondary ones, before "Properties". `WindowsCommandBarItem` gains `Menu(WindowsCommandMenuPlan)`;
- in the classic menu bar two submenus of "View". `WindowsClassicMenuItem` gains `Submenu { title, access_key, items }`.

```rust
pub struct WindowsCommandMenuPlan { pub label: PlanLabel, pub glyph: Option<WindowsGlyph>, pub access_key: Option<WindowsAccessKey>, pub items: Cow<'static, [WindowsCommandMenuItem]>, pub because: Because }
pub enum WindowsCommandMenuItem { Catalog(WindowsCatalogCommand), Separator }
```

The menu of a right click on the header stays. The header is not planned as a way for keys until Deferred 1 is settled.

### 4. What is kept

```rust
// diogenes-plan, shared; a field `column_memory: Option<PlannedColumnMemory>` on each of the four list nodes.
// On macOS it takes the place of `autosave_name`. `None`: nothing is kept.
/// What a new view takes over from what somebody did to a list's columns.
pub struct PlannedColumnMemory {
    /// The key it is written under; on macOS the `autosaveName`. No setting: no page shows it, the store does not know of it, no script sees it (0025 item 4.4).
    pub remembered_as: Cow<'static, str>,
    pub widths: PlannedWidthMemory,
    /// The command that puts all of it back as planned, in this view and in what is kept.
    /// Not an `Option`: what no command can put back may not be kept.
    pub reset: PlanLabel,
}
pub enum PlannedWidthMemory {
    /// They end with the window, because they are measured from the font (0043).
    EndsWithTheWindow,
    Kept,
}

/// What is written, for GNOME, KDE and Windows. Pure, and tested without a toolkit. Empty: as planned.
pub struct KeptColumns { pub columns: Vec<KeptColumn> }
/// Every column that was known, hidden ones too, in the person's order.
pub struct KeptColumn { pub id: String, pub is_there: bool, pub width: Option<u32> }

impl KeptColumns {
    pub fn read(texts: &[String]) -> (Self, Vec<KeptColumnProblem>);
    pub fn written(&self) -> Vec<String>;
    /// What a view begins with. `planned` has each column with whether it is there at first.
    pub fn against(&self, planned: &[(ColumnId, bool)], identifying: ColumnId) -> (Vec<ColumnThere>, Vec<KeptColumnProblem>);
}
pub struct ColumnThere { pub column: ColumnId, pub is_there: bool, pub width: Option<u32> }
pub enum KeptColumnProblem { Unknown(String), Twice(String), NotReadable(String) }
```

- **One text for each column**, the same on three platforms: `size`, `size=120`, `-created`, `-created=150`. A wire id begins with no `-` and has no `=`.
- **A column that is not in it**, because a later version added it, is there or not as the plan says, and stands after the one that it follows in the plan. An id that is unknown, twice or cannot be read is left out, and logged with the key and the text.
- The identifying column is always there, whatever is written.

| | Key | Where |
|---|---|---|
| GNOME | `entry-list-columns`, type `as`, default `[]` | the emitted schema, by the settings' thread, as `side-pane-shown` |
| KDE | the same, a list | `[Columns]` of the app's file, beside `[Panels]` |
| Windows | the same, `REG_MULTI_SZ` | `HKCU\Software\me.qyriad.Diogenes\Columns`, beside the settings' key and not in it. Widths are in effective pixels |
| macOS | `autosaveName` `entry-list` | AppKit writes it |

- `<collection>-columns` is the rule for the name. A conformance check says that it is nobody else's, as for the pane.
- **Written** once nothing has changed for half a second, and when the view goes; not for each pixel of a drag. A failure is logged with the key and the reason, and nobody is asked: it costs a layout and no work.
- **Reset removes the key** and does not write the plan's state: a later version's better default then reaches whoever never chose.
- **Each view has its own** (`0025` amendment 35). On KDE a view is a tab: one that is open does not change when another does, and one that is detached takes its columns with it. Its commands show the current tab's.
- **KDE's widths**: written from the first drag of an edge on, for every column, as `share_out` has it ("from then on all widths are the user's"). A view that begins with widths begins in that state. Until then none is written.
- **KDE's order**: `KdeCollectionColumns::put` finds a column's place by the plan's order today. It has to go by the person's, hidden columns included.

**macOS and the sort.** AppKit keeps the sort descriptors with the rest, and says so. So the realiser, after it has turned `autosaveTableColumns` on, sets `sortDescriptors` from the store, and takes no `sortDescriptorsDidChange` that comes while it does so (or while it follows the store later) for a person's. It is what KDE's `asserting` is. If a run shows that this cannot be told apart, macOS writes `KeptColumns` itself, under the same name, and the plan does not change.

### 5. Checks

In each idiom crate, two conformance properties with the next numbers that are free:

1. Every sortable column has a `SortBy`, both directions are there, and every column but the identifying one has a `ShowColumn`, or the list has a chooser; all in a menu that keys reach, which a menu of a right click on the header is not.
2. A list with a `column_memory` has its reset in such a place.

GNOME's has besides: no primary menu has more than twelve entries. For both realisers a test: hide, move and widen (KDE); a new view has it; reset; a new view equals the plan's first one.

`verify` loses the known fault "no key leads to the titles of the columns" on both desktops when that is built. That Tab passes the header by goes among what the toolkit does. In its place there is one line about what still needs a pointer: widths everywhere, and the order on KDE.

## Why

**A sort is something that a person can do, and `0001` D3.6 wants a place that keys reach for everything of that kind.** It escaped because a column is no action. The definition says it already, by `sort` and `standing`; (C) would say it twice. (B) is a key that no app has, and so nobody would look for it. Neither brief defends either.

**Windows: a command, because the other way answers half of the question and is not seen to work.** What Microsoft describes for F6, the arrows and Enter sorts; it adds no column. The brief for has the Menu key open the header's menu, and lists under "Not verified" that comctl32 does any of it. Nobody here can look. A menu on a command bar is certain, and can be found by somebody who does not know that a header takes the focus. Microsoft says of its own table that apps should offer "another keyboard-accessible way to sort, such as a menu".

**GNOME: the primary menu, because a second button does not fit.** By the guideline's words the brief against is right: a secondary menu is for "a particular view". But the window has to be usable at 360 (`0043`), and with one more button the header bar asks for 369 and the close button is cut off (run). So the items would have to be in the primary menu at that width anyway, and then the button is a second place for them. This primary menu holds commands about the document already, for the same reason.

**What only a pointer can undo is not kept.** That is the brief against's best idea, and it is in the type. By the strawman, a slip of somebody's hand would have stood in every later window of somebody who cannot take it back. With the reset the memory is safe to have, and it matters more to whoever has to walk through a menu for each column.

**No widths on GNOME.** Both briefs say so, Files keeps none, and `0043` threw pixels out because none is right in every font. KDE's, macOS' and Windows' plans are in pixels to begin with, so there nothing is lost by it.

**Not the sort.** Columns say what somebody wants to know of files; a sort is a question put to this archive. `0045` section 6 has it as one document's, and Ark begins each archive by name. Microsoft's guide and Dolphin keep it, so this is a choice and no fact.

**Hidden columns and the order.** The brief for keeps only the columns that are shown. Then a column that is put away forgets its place, which our KDE app does today (run), and a column that a new version shows by default could not be told from one that somebody put away. The brief against's list of all of them has neither fault.

**KDE sorts by hidden columns and the others do not.** Dolphin does, the owner named it, and the check mark in the menu says by what. On the others the header is where one looks.

## What was checked

On 2026-12-27.

**Run**, in `tools/headless-run`, with the builds that were staged in the tree (GTK 4.24.1, libadwaita 1.10.0, Qt 6.12.1), 900×500, and a replica in Python; `litigation/43judge/` in the session's scratch directory.

| What | Result |
|---|---|
| a header bar like ours (Open, Extract All, title, main menu, close) at 360, replica | asks for at least 329 pixels; with one more menu button **369**. In the picture the close button is cut |
| a section of nine columns, one action each, six disabled, `hidden-when="action-disabled"`, replica | three items, as radio items, with the right one marked; the directions below them |
| the items of that menu in the accessibility tree | role and state, **no name**, as `plan-against-accessibility.md` 1 has it |
| KDE: "Size" dragged past "Modified" | it moves. Dragged to the front, it stops after "Name", which Qt does not let go of the first place |
| KDE: then "Size" put away and brought back by the header's menu | **it is back at the plan's place**, before "Modified" |
| GNOME: "Size" and "Modified" dragged by their titles | the list was sorted by it, and nothing moved. A stock `GtkColumnView` in the replica did not move one either, so this may be the tool and not the app. Not found out |

**Read**

- Dolphin 26.12.0, [dolphinviewactionhandler.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp): "Sort By" and "Show Additional Information" are `KActionMenu`s; every role is in both; `slotSortRoleChanged` words the directions as above; `KActionCategory` "Sorting" and "Show Field". `setSortRole` is all that choosing a role does, so the direction stays. [dolphinview.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinview.cpp): "Automatic Column Widths" is the way back.
- [kxmlguiwindow.cpp](https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiwindow.cpp) 6.33.0: the command bar's groups come from actions with a menu.
- Files 51.1: the [chooser](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-column-chooser.blp) and its [view menu](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/menu/nautilus-toolbar-view-menu.ui).
- GNOME's [guidelines on menus](https://developer.gnome.org/hig/patterns/controls/menus.html): three to twelve items, submenus three to six and not nested; "actions and settings for a particular view or content item" for secondary menus.
- Apple: [`autosaveTableColumns`](https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns) saves "any applied sort descriptors"; setting [`sortDescriptors`](https://developer.apple.com/documentation/appkit/nstableview/sortdescriptors) "may have the side effect of calling" the data source; [`userCanChangeVisibilityOf`](https://developer.apple.com/documentation/appkit/nstableviewdelegate/tableview(_:usercanchangevisibilityof:)) is macOS 14's.
- Microsoft: [list views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views), as both briefs quote it, "created for Windows 7"; [`HDM_SETFOCUSEDITEM`](https://learn.microsoft.com/windows/win32/controls/hdm-setfocuseditem) and [`HDN_ITEMKEYDOWN`](https://learn.microsoft.com/windows/win32/controls/hdn-itemkeydown) exist since Vista, so a focused header is meant to be possible; what its keys do is said nowhere; [`TableView`](https://learn.microsoft.com/windows/apps/develop/ui/controls/table-view#accessibility-and-keyboard-support), the sentence above; [Explorer's keys](https://support.microsoft.com/en-us/accessibility/windows/use-a-screen-reader-to-explore-and-navigate-file-explorer-in-windows).

**Misstatements in the briefs**

- **Against: Files hides single items "in the very same menu"**, so little is needed. Its items do have `hidden-when`, but all have one action, `view.sort`, which is enabled or not for all of them. An action for each column is needed.
- **Against: the button in the header bar "has to be looked at in 360 pixels".** It does not fit there.
- **For: "columns need no second surface" on Windows.** It rests on two things that the same brief lists as not verified.
- **For: 20 more actions "are 20 more rows" in the shortcuts dialog.** It is worse: eight pairs of rows would have the same words. So the category is not optional.
- **For: "Reset to Default" among what is Files'.** Files has "Revert", for one folder, and nothing for the rest.

**Not checked:** anything on macOS or Windows; the way by F10 on either desktop; a screen reader; that Explorer's command bar has a "Sort" menu, for which there is press only; Finder's View menu.

## What the losing side got right

Of the brief **for**:

- **On Windows the header is Explorer's way**, and long-time users will press F6. A command bar button is the more certain way and not the more native one. This is the first thing to add.
- **The sort is the weakest half**, by its own word. Dolphin, AppKit and Microsoft's guide are against it. Keeping it would be one more field.

Of the brief **against**:

- **GNOME's guideline is on its side about the menu.** If Extract All ever gives up its label at 360, or Open leaves the header bar, its secondary menu is the better answer: six items without a submenu at the start, and exactly twelve with all nine columns.
- **With more than four columns shown our submenu has more than the six items** that the guideline wants. Only a person can bring that about.
- **AppKit's memory is another mechanism than the other three.** If it makes trouble, writing it by hand is ready.
- **A width that somebody nudged on KDE stands in a maximised window too**, with a narrow name, until they find "Reset Columns".

## Consequences for other areas

- **One package before M3 closes**, with the next free letter: the shared types and `KeptColumns`; the four plans, rules, checks and `plans/`; the realisers of GNOME and KDE, with the order in `columns.rs`; `verify`. It begins with KDE's order, which is the part most likely to surprise. The plans of macOS and Windows are realised by M8.Mac-b and Mac-c, and by M8.Win-c (the list and what is kept), Win-d and Win-e.
- **`0001` D3.6** covers from now on what a person can do to a list's columns, though no action is declared.
- **`0043`**: Deferred 4 is closed, and section 5 holds on macOS and Windows as well.
- **`0025` item 4.4** is the pattern, and stays: no observable, no script.
- **M5.D** adds actions to GNOME's primary menu, which has room for one more. The check fails at the thirteenth. Whoever is there first moves the document's commands to a secondary menu, and has to find the 40 pixels at 360.
- **Motion 48** (column titles by platform): the commands take a column's title from the plan's column, so whatever is ruled reaches them.
- **Folders first** stays a setting and is not in these menus. Dolphin has it in "Sort By"; it is one row in KDE's rules if the owner wants it.
- **`docs/research/columns-by-keys.md`** should be given what "Run" found.

## Deferred / open

1. **Whether the header of a comctl32 list takes the focus, and what arrows, Enter and the Menu key do there.** *Settled by* M8.Win-c on the hosted Windows runner: `SetFocus` on the header, `HDM_SETFOCUSEDITEM`, then keys, with `HDN_ITEMKEYDOWN` and `LVN_COLUMNCLICK` logged. If they come, the header becomes a stop of Tab and F6 before the rows, by an amendment here. Until then: the commands only.
2. **Whether AppKit's restored sort can be told from a click.** *Settled by* M8.Mac-b on the runner: sort by size, close, open another, and log each `sortDescriptorsDidChange`. Until then: section 4, with its way out.
3. **Moving a column by keys on KDE, macOS and Windows, and widths by keys anywhere.** No app that was read has it. *Settled by* somebody who needs it. Until then it is written in `verify` and in the notes of M8.
4. **What a screen reader says after a sort, and of GTK's menu items without a name.** *Settled by* Orca in a real session, and a report to GTK for the second. Until then: as ruled; the dialog's rows and buttons have names.

## Revisit if

- The owner, or somebody who uses the app daily, sorts each archive the same way again: then the sort is kept, beginning with KDE.
- Deferred 1 shows that the header does all of it: then ask whether "Columns" is still wanted on the command bar.
- Orca says nothing for "Sort" and its items, and GTK does not mend it: then sorting belongs in the dialog too, whose controls have names.
- GNOME's primary menu gets a thirteenth entry.
- Somebody reports columns that they did not choose and could not get rid of.
- A second app on this library has two lists in one window: "the view in front" then needs a rule.

## Amendments

### 2026-12-27: by M3.Y, which built it

1 to 7 fill gaps or carry the ruling out; 3 departs from its letter. Nothing else of it is changed.

1. **Section 4, `PlannedColumnMemory`** has a `because` as well: which columns are kept, and that widths are not on GNOME, is a rule's doing like anything else in a plan.
2. **Section 3, Windows.** Two things that the types there leave no room for. `WindowsCommandMenuPlan` has `dynamic_overflow_order`, since "the next to go into the overflow after it" has to be said of the menu's button; and a command that is only in such a menu has the placement `CommandBarMenu`, without which it would say
   of itself that it is nowhere on the command bar. The items have no glyph, so a catalog command's is optional.
3. **Section 3, GNOME, "at the end the button 'Reset Columns'".** It is in a bar below the rows and not after the last. After the last it was out of sight at 890 pixels and at 360 (looked at), and nobody who opens the dialog would have known of it.
4. **Section 3, GNOME, the letters.** GTK has what opened a submenu at its top while that is open, with its letter, as the way back. "Sort" and "Type" both had T, and `verify` found it. So what is in a submenu yields to what opens it, and the conformance check that no two items of one menu share a letter looks at both together.
5. **Section 3, KDE, the words of the directions while there is no document** are "Ascending" and "Descending", the plan's words of the two actions. Without a list nothing is sorted by anything. KDE gives the two their letters each time the menu is shown, for their words change.
6. **Section 4, KDE, where the order is.** The model goes on having the columns in the plan's order and the header moves them, as it does for a drag. The model's first column holds the tree and is what the keyboard's place is kept by, so it has to stay the first there. So a screen reader, which reads the model, hears the plan's order (`docs/research/columns-by-keys.md`).
   *2026-12-27, by the short second reading (M3.AB):* the reason given carries the first column alone, and Qt never lets that one leave its place. The others could follow the person's order. **The true reason is that a header moves its sections and no model,** in every Qt app with such a view. Nothing here departs from section 4, which rules by which order a column finds its place and not what the model has. Whether the model shall follow is motion 53, held until somebody has heard Orca on KDE.
7. **Section 5.** The two properties are C18 and C19 in all four crates. The toy application of the tests has fourteen entries in GNOME's primary menu, by its own two actions there more than the archiver; its tests leave that one finding out, and one test is about it.

### 2026-12-27: by the short second reading at the end of M3

Item 8 confirms an amendment that changes what was ruled.

8. **Amendment 3 changes the ruling, and is confirmed.** Section 3 has "At the end the button “Reset Columns”"; it is in a bar below the rows. **The ruling was mistaken on a fact:** with eight rows the end of the dialog is out of sight, at 890 pixels and at 360, and nobody had looked. The condition of this record is that what is kept can be put back, and a button that nobody sees serves that badly. (Reader D.)
9. **Amendment 6 holds, and is no change of the ruling;** its reason was another (the line under it). 1, 2, 4, 5 and 7 hold.

**Deferred 1 and 2** stay open and are in the roadmap's rows of M8.Win-c and M8.Mac-b. **Deferred 3** is as it was: `verify` says on both desktops what still needs a pointer.

### 2026-12-27: by 0062 (built on 2026-12-31 by M3.AI)

10. **Section 4, KDE's widths:** "for every column" and "A view that begins with widths begins in that state" are replaced by 0062 section 4. A drag makes *that* column the person's and no other, and only its width is written. The form and the unit of what is kept stay. The old text stands as history.

### 2026-12-27: by 0063 (built on 2027-01-01 by M3.AJ)

11. **Section 2, the rows of GNOME, macOS and Windows** are replaced by 0063 section 1: `ShownColumnsAndTheOneInForce`. The order stays when its column is put away, and the menu goes on having that column, marked. KDE's row stands. In "Why", that KDE sorts by hidden columns and the others do not is overtaken. The old text stands as history.

### 2026-12-31: by M3.AD, as built on GNOME

12. **Section 1, "All … are disabled without a document",** says too little: on GNOME they are disabled without a *list*. A document whose reading failed before anything of it was known has none (`StoreView::has_a_list`). One that is being read, or is empty, has one. No ruling is departed from; without a document there is no list either.

### 2026-12-31: by M3.AE

13. **Section 3, KDE: a menu's button opens on a click** (`KdeCatalogActionMaker::ActionMenu` has `button: OpensOnAClick`). The section has "Sort By" and "Show Additional Information" as in Dolphin, and by KDE's default a click on such a button on a toolbar does nothing. This fills a gap.
14. **"Configure Toolbars…" lists "Size", "Modified" and the others twice, and so does Dolphin,** with nothing to tell them apart (`docs/research/kde.md`, "What Dolphin and Ark do at the edges"). Nothing was changed.
