# Motion 43: brief for the proposition

**Sorting a list and choosing its columns are commands that each platform already has a place for, so each plan's resolver should make them from the columns the definition declares, and the definition should not change.** Which columns are there and in what order is kept for the app, named by the plan and unknown to the store; widths are kept where that platform keeps them, and the sort is not kept. This closes, with four idioms, a gap that `0001` D3.6 already forbids for every declared action and that escaped only because a column is not one.

As of 2026-12-27. I read sources and ran nothing. What rests on reading alone is marked in "Not verified".

## What I sharpened, and why

| Strawman | Here | Why |
|---|---|---|
| GNOME: a "Sort" submenu, size unstated | It offers the columns **that are shown**, then the two directions | Three columns at first and two directions make five items. The guideline asks for three to six in a submenu |
| GNOME: "in Files, a Sort submenu" | In Files it is a *section* of the view menu, not a submenu. We have no view menu, so a submenu is our adaptation | Accuracy |
| Directions unspecified | Two items on every platform with a menu, worded by the column's value type where the platform does so | Dolphin's own rule (below) |
| Windows: the header takes the keyboard | That, **and** "Sort by" in the list's context menu | Microsoft's guideline asks for both |
| Widths kept everywhere | Not on GNOME | Files keeps none, and `0043` measures ours |
| Two windows: silent | Each window has its own; a new one begins as the last change left it | `0025` amendment 35 ruled this for the pane |
| Reset: silent | "Reset to Default" wherever something is kept | `CLAUDE.md`: a default is "not a ceiling", and a person must be able to get back to it |

## Why commands, made by the resolver

**The intent is already declared.** `ColumnDeclaration::sort` says a column can be sorted by, and `standing` says it can be asked for. What is missing is each platform's idiom for that fact, which `VISION.md` gives to the adapter. Option (C) would state the same intent twice.

**We have already ruled that commands need a keyboard.** `0001` D3.6: "every offered action has at least one placement on that platform's complete, keyboard-reachable surface". A sort is something the user can do, and it is planned nowhere, so no check could notice. As planned commands they come under the same check and under `verify`.

**(B) is not findable.** By the motion's research, none of the six apps read has a key that opens the header's menu. Somebody who cannot use a pointer would need to know it already.

**The guidelines agree.** GNOME: "every action should also be possible with the keyboard" ([keyboard](https://developer.gnome.org/hig/guidelines/keyboard.html)). Apple, on commands in the menu bar: it "makes them more accessible to people using Full Keyboard Access" ([the menu bar](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar)).

## The design

### One shared piece: what is kept

```rust
// diogenes-plan: shared, pure, tested without a toolkit
/// What somebody made of a list's columns. No setting: no page shows it, no script sees it (0025 item 4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptColumns {
    /// Wire ids of those that are there, in the order they stand in.
    pub shown: Vec<String>,
    /// Only widths that a person set, and only on platforms whose plan keeps them.
    pub widths: Vec<(String, u32)>,
}

impl KeptColumns {
    /// Leaves out ids the plan no longer has and reports them; puts the identifying column back
    /// if it is missing. A column new in this version stays hidden until it is asked for.
    pub fn against(&self, planned: &[ColumnId], identifying: ColumnId) -> (Vec<ColumnId>, Vec<UnknownColumn>);
}
```

### Each plan

```rust
// gnome.rs
pub enum GnomeMenuEntry { Item(GnomeMenuItem), Submenu(GnomeSubmenuPlan) }     // new: no submenus today
pub enum GnomeCatalogAction { /* … */
    SortBy(CollectionId, ColumnId), SortDirection(CollectionId, SortDirection), ChooseColumns(CollectionId) }
pub struct GnomeColumnViewPlan { /* … */
    pub sort_menu: GnomeSortMenuPlan,            // offers: ShownColumns
    pub column_chooser: GnomeColumnChooserPlan,  // title, "Move Up", "Move Down", "Reset to Default"
    pub columns_remembered_as: Cow<'static, str> }   // gschema key "entry-list-columns", type `as`

// kde.rs: KdeMenuItem::Submenu exists
pub enum KdeActionEffect { /* … */
    SortBy(CollectionId, ColumnId), SortDirection(CollectionId, SortDirection),
    ShowColumn(CollectionId, ColumnId), ResetColumns(CollectionId) }
pub struct KdeTreeViewPlan { /* … */ pub columns_remembered_as: Cow<'static, str> }  // in [Columns], beside [Panels]

// macos.rs: MacosMenuItem::Submenu exists, autosave_name exists
pub enum MacosCatalogItem { /* … */ SortBy(CollectionId, ColumnId), SortDirection(CollectionId, SortDirection),
    ShowColumn(CollectionId, ColumnId), ResetColumns(CollectionId) }

// windows.rs, on the collection band
pub struct WindowsHeaderPlan {
    pub takes_focus: WindowsHeaderFocus,   // InTheTabOrderBeforeTheRows
    pub menu: WindowsColumnMenuPlan,       // for a right click and for the Menu key
    pub columns_remembered_as: Cow<'static, str>,
}
```

Each row of the rules has a citation, for example `kde.view.sort-by` (Dolphin) and `gnome.menu.sort-shown-columns` (Files and the menu guideline). All can be overridden.

**New conformance checks.** Every column whose `sort` is not `NotSortable` has a way to be sorted by, and every column but the identifying one has a way to be shown, that needs no pointer. On GNOME "shown" is itself reachable by keys, so sorting by any column is two steps at most. A menu on GNOME that has more than twelve items fails.

All of these commands send the existing `Intent::SortRequested`, or change the view. The store gains nothing.

### Platform by platform

**KDE.** View gets "Sort By" and "Show Additional Information", as in Dolphin ([dolphinviewactionhandler.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L296)). Dolphin words the directions by kind of value: "A-Z", "Smallest First", "Newest First" (same file, line 864 on). Our definition has the value type, so a rule can do the same. Hidden columns can be sorted by, as in Dolphin.

**GNOME.** The primary menu gets one more section: "Sort" and "Visible Columns…". It has nine items now and would have eleven; the guideline allows twelve ([menus](https://developer.gnome.org/hig/patterns/controls/menus.html)). It already holds commands about the document ("Extract All", "Search", "Properties"), because this app has no secondary menu. If it outgrows twelve, a rule moves the view's commands to a secondary menu, which the guideline describes as for "a particular view or content item". The dialog is Files' ([nautilus-column-chooser.blp](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-column-chooser.blp)) without its switch for one folder.
"Sort" offers only shown columns because `0043` section 5 ruled that no list there is sorted by a hidden one. It is also just what a pointer can do.

**macOS.** Submenus "Sort By" and "Columns" in View. AppKit supplies the header's menu to a pointer when the delegate allows it ([`userCanChangeVisibilityOf`](https://developer.apple.com/documentation/appkit/nstableviewdelegate/tableview(_:usercanchangevisibilityof:))). `autosave_name` stays as it is.

**Windows.** "Make the list view column header accessible using the keyboard … by setting focus on the column header control", and "If users can change the sort order and grouping, provide Sort By and Group By context menus" ([list views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views), written for Windows 7). `0005` chose the comctl32 list-view, whose header has [`HDM_SETFOCUSEDITEM`](https://learn.microsoft.com/windows/win32/controls/hdm-setfocuseditem). Explorer's own help describes F6 to the header, arrows, Enter ([Microsoft](https://support.microsoft.com/en-us/accessibility/windows/use-a-screen-reader-to-explore-and-navigate-file-explorer-in-windows)). Once the header can have the focus, the Menu key there opens the column menu, so columns need no second surface.

## Two worked examples

### 1. "Which of these 40 000 files is largest?", without a pointer

| | Keys | What happens |
|---|---|---|
| KDE | F10 opens the hamburger menu, whose submenu "More" has what only the hidden menu bar has ([khamburgermenu.h](https://invent.kde.org/frameworks/kconfigwidgets/-/blob/v6.33.0/src/khamburgermenu.h)), so View's items; or Ctrl+Alt+I and type "size". Then "Size", "Largest First" | two actions, one `SortRequested` each; the arrow in the header follows. Whoever does this daily gives it a key in "Configure Keyboard Shortcuts" |
| GNOME | F10, "Sort", "Size"; again for "Descending" | the same. "Size" and the direction are marked as radio items |
| macOS | the menu bar by its keys: View, Sort By, Size, then the direction | the table's sort descriptors follow the store |
| Windows | Tab to the header, arrows to "Size", Enter, Enter | the first Enter ascending, the second descending, as Microsoft's guideline has it for clicks. `LVN_COLUMNCLICK`'s path is reused |

The derivation runs on the worker as for a click (`0003` D7), and the row with the focus is restored by `EntryId` (`0003` D9, Deferred 2).

### 2. "Show me which are encrypted, and keep it", then a second archive

- **KDE:** View > Show Additional Information > Encrypted. The view inserts the column and `[Columns] entry-list=name,size,modified,kind,encrypted` is written. The next tab or window begins with it; tabs already open do not change. A tab that is detached takes its view, and so its columns, with it.
- **GNOME:** "Visible Columns…", which lists the shown columns first; the switch "Encrypted", which puts it after the last of them; "Move Up" once if wanted. The key becomes `['name', 'size', 'encrypted', 'modified']`. From then on "Sort" offers "Encrypted" too.
- **macOS:** View > Columns > Encrypted; AppKit writes it under `autosave_name`.
- **Windows:** the header, Menu key, "Encrypted"; kept with order and widths.

The second archive opens **by name**, the declared `default_sort`, on all four. If "encrypted" is dropped from a later version, the id is skipped and that is logged.

## What is kept, and why just that

**For the app, not for each archive.** Both desktop file managers default to it for columns: Dolphin's `GlobalViewProps` is `true` ([kcfg](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/dolphin_generalsettings.kcfg#L90)), and Files keeps one list for all folders. Microsoft: "make those settings persist … on a per-list view, per-user basis". Kept for each archive it would be a record of every archive somebody opened.

**It matters more without a pointer.** Forgetting costs a mouse user two clicks in each window, and a keyboard or switch user a walk through a menu for each column.

**Not the sort.** This is my weakest half, so here is what stands against it: Dolphin and File Roller keep a sort, AppKit does by default, and the Microsoft sentence above covers sorting. My reasons:

1. Columns say what somebody wants to know about files in general. A sort is a question put to *this* archive. A file manager reopens the same folder; most archives are opened once.
2. `0045` section 6: `SortRequested` "is one document's, and writes no setting". Keeping it would make the store ask a realiser how a document begins.
3. `default_sort` is the author's intent, and Ark, the nearest KDE app, begins each archive by name.

On macOS the realiser sets `sortDescriptors` from the store when a document opens. The property is settable, and Apple says that setting it may call the data source ([`sortDescriptors`](https://developer.apple.com/documentation/appkit/nstableview/sortdescriptors)), so the realiser must not take that call for a person's. If the judge prefers to keep the sort, that is one more field; the rest of the ruling stands.

**No widths on GNOME.** `0043` derives them from font and locale because "no number of pixels is right in every font". A stored pixel width would bring that number back.

## Costs

- **Many commands.** KDE gets 20 actions beside today's 33 (nine sorts, two directions, eight columns, one reset). Dolphin's users know these menus. They sit in two submenus. In the shortcuts dialog Dolphin groups them with `KActionCategory`, which our binding does not have; without it they are 20 more rows there.
- **A new noun on GNOME** (a submenu), and a dialog to build.
- **GNOME's menu items have no accessible name** in GTK 4.24.1, by our own research (`plan-against-accessibility.md`, 1). So "Sort" may be silent in Orca, as our whole primary menu may be. That fault is GTK's, needs a report, and is no reason to leave out the command; the dialog's switch rows are not menu items.
- **Not everything a pointer can do.** Widths have no key anywhere here, and order has none on KDE or Windows. `verify`, or the milestone's notes for Windows, should go on saying so. The part that decides whether somebody can *find* something, sorting and seeing a column, is closed.

## Objections

**"The strawman invents an idiom on GNOME."** A submenu in a primary menu is an adaptation, yes. The contents, the dialog and the names are Files', and the limits are the guideline's.

**"Let the header take the focus on all four."** `QHeaderView` is `NoFocus` and handles no key; GTK's header is `can-focus` `FALSE` in `gtk_column_view_init`. We would be writing keyboard behaviour that neither toolkit has, on the two platforms whose file managers already answer with a menu.

**"Four answers for one question."** They are one answer, made by one check: every declared column reachable without a pointer. That the surfaces differ is the experiment.

**"Folders first belongs in this menu."** It is a setting (`0045`) with its default before the owner (`0048` section 6). Adding it later is one row in the rules.

## What I ask to be ruled

1. (A) for GNOME, KDE and macOS; for Windows the header, plus "Sort by" in the context menu.
2. GNOME: a "Sort" submenu of the shown columns and the two directions, and the dialog "Visible Columns…", both in the primary menu while it has at most twelve items.
3. Directions are commands of their own; on Windows a second Enter turns the order round.
4. Columns and order are kept for the app, on all four; widths on KDE, macOS and Windows; the sort nowhere. This closes `0043` Deferred 4: on GNOME, not remembered.
5. The plan names it `columns_remembered_as` (`autosave_name` on macOS). Each window has its own, and a new one begins as the last change left it.
6. The two known faults leave `verify` when both realisers are built and the check passes. That Tab passes the header by becomes a fact about the toolkit, and what cannot be done by keys is still listed.

## Not verified

- That a comctl32 header given the focus handles arrows, Enter and the Menu key by itself. If not, the realiser handles them; the plan is the same.
- The macOS override of the restored sort.
- Whether Finder's View menu has "Sort By": Apple's guide names only the window of ⌘J ([Apple](https://support.apple.com/guide/mac-help/sort-and-arrange-items-in-the-finder-on-mac-mchlp1745/mac)). The macOS submenus therefore rest on Apple's guideline for the menu bar and not on Finder.
- The way through F10 and "More" on KDE, read in KDE's sources and not tried.
- What a screen reader says after a sort.
- How our two apps behave after a column is dragged. The kept order needs it, and it should be the first thing the building package tries.
