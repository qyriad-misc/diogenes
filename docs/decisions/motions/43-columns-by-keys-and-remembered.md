# Motion 43 — How does somebody without a pointer sort a list and choose its columns, and what of that is remembered?

(Raised by the second reading of M3, reader B, proposals C and D; found independently by M3.J, whose comparison noticed it by pressing Tab: `docs/research/plan-against-accessibility.md`, "What it found"; and by M3.H, question 2 in `docs/research/kde-idiom-rules.md`. Ruled by nobody.
**An accessibility gap that is on screen today, so it should be litigated first of the motions of this round.**)

## Question
*On GNOME and KDE a list is sorted by clicking a column's title, and its columns are chosen in the menu of a right click there. No key reaches either. By what are both reached without a pointer? And what somebody has chosen (which columns, in what order, how wide): is it kept, for whom, and where?*

It needs lasting shape. A command for a column is a thing that no plan type can name; whichever noun is chosen, four plans, their conformance checks and two realisers not yet written (M8) will have it. The two halves are one motion because both need the plan to speak of a list's columns as something that a person changes.

## What the code does today
Read at `ece0cca`, unless marked.

- **GNOME.** `offer_columns` (`crates/diogenes-realise-gnome/src/collection/columns.rs`) makes one `GMenu` with a check mark for each column but the name, and gives it to every header by `set_header_menu`. The actions are a group `columns.<wire id>` on the view. A header click sorts, through a sorter that never compares, by `Intent::SortRequested`.
- **KDE.** `offer_columns` (`crates/diogenes-realise-kde/src/collection/adapter.rs`, from `on_header_menu_asked`) shows a `QMenu` with the same list. A click on the header comes by `on_sort_asked`. *Run, by M3.H:* "**The columns cannot be chosen by keys**: Qt gives a header no focus" (`docs/milestones/m3/kde.md`).
- **`verify` carries both as known faults** ("no key leads to the titles of the columns", one row for each desktop, `docs/research/plan-against-accessibility.md`). *Run, by M3.J, with Tab.*
- **Nothing is kept.** Each window makes its columns from `initially_visible` and `width` (`KdeColumnsThere::at_first`; `column` in GNOME's `columns.rs`). *Run on KDE:* "**Not kept:** which columns somebody has chosen, and how wide they are. No plan says where."
- **Order.** Both toolkits let a pointer drag a column to another place by default, and neither realiser turns that off (searched: no `setSectionsMovable`, no `reorderable`). So an order can be chosen by a pointer today and is forgotten too. Not tried.
- **macOS's plan already says that it remembers:** `MacosTablePlan::autosave_name`, "the widths, order and visibility the user chose are remembered under it". GNOME's, KDE's and Windows' plans have no such field. So the four plans disagree, and no record gives a reason.
- **No plan has a command for sorting or for a column,** on any platform: not GNOME's primary menu, KDE's and macOS' "View", nor Windows' command bar (`plans/*/outline.txt`).

## What has been ruled
- **`0043` section 5** (GNOME): the header's menu lists every column but the one with the icon; if the column that the list is sorted by is put away, the default sort comes back. **Deferred 4:** "Whether a width that a person has set is remembered after the window closes. Not ruled here, for M3.G with the settings." M3.G's amendments (7, 8) do not take it up. Section 3: `fixed-width` "belongs to the person".
- **`0025` item 4.4:** whether a pane is shown is never an observable. "Where a platform remembers it … is that platform's"; "Scripts do not see it, as they see no window". Nos. 36 and 45 built that: the key `side-pane-shown` on GNOME, "no setting: no page shows it, and the store does not know of it", and `[Panels]` on KDE.
- **`0045` section 6:** folders first "applies to **every open document**: it says how rows compare. `SortRequested` says by which column, is one document's, and writes no setting." So the sort is state of a document in the store; columns and widths are the view's, and the store does not know them.
- **`0021`** and **`0019` D7:** on KDE documents share a window as tabs, and a tab can move to another; on GNOME a window has one. So "the window's columns" does not mean the same on both.
- **`0024` item 3, `0050`:** a doubtful row has a mark on the icon or after the name. The name's column cannot be put away, so the mark cannot be lost by choosing columns.
- **`0038` item 2:** what KDE's binding may grow by is 150 units; it has 96 (no. 9). A menu with named actions needs no new class.
- **`0047` item 1:** no row moves under a pointer. A column that comes or goes by a command does not change rows.
- **The owner, `0019` D12:** "Perfect, but also allow a user preference to override the sort order or to group folders first". That has been taken to mean how names *compare* (`0048`), and not by which column a list begins. No word of theirs on columns was found. `0019` D1 allows an answer from another platform where one has none.

## What the platforms do
Sources and versions: `docs/research/columns-by-keys.md`, new with this motion. Read, not run.

**The toolkits give a header no keyboard.** `QHeaderView` sets `Qt::NoFocus`; `GtkColumnView` sets `can-focus` of its header to `FALSE`, on purpose. So this is not our oversight alone, and an app has to add another way.

**The guidelines want one.** GNOME: "every action should also be possible with the keyboard" ([keyboard](https://developer.gnome.org/hig/guidelines/keyboard.html)). KDE: "attempt to interact with every UI element solely with the keyboard" ([accessibility](https://develop.kde.org/hig/accessibility/)). Microsoft: "Make the list view column header accessible using the keyboard … by setting focus on the column header control" ([list views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views)).

| | Sort without a pointer | Choose columns without one | What is kept |
|---|---|---|---|
| **Dolphin** | View > "Sort By": each role; "Ascending", "Descending"; "Folders First" | View > "Show Additional Information", with check marks | columns, widths, sort: one set for **all folders** by default (search, trash and a few others have their own), for each folder if the person wants it |
| **Ark** | no way | nobody chooses | nothing |
| **Files** | the view menu's "Sort": six items, each a column *and* a direction ("Last Modified", "First Modified") | "Visible Columns…" there: a dialog that also moves columns up and down | columns and order for **all folders** by default; the sort for each folder; no widths |
| **File Roller** | no way found | no way | the sort and the name's width, for the app |
| **Finder** | "Sort By" in the window that ⌘J opens | Control-click on a heading; by ⌘J not verified | for a folder, or as defaults |
| **Explorer** | F6 to the header, arrows, Enter | not verified | not verified |
| **AppKit's table**, given a name | – | – | widths, order, visibility, **and the sort** |

Three things follow.
1. The two file managers of the Linux desktops agree: a menu about the view, made of the columns. Neither archive manager has an answer. For KDE the owner named "Ark and Dolphin, primarily".
2. Windows has its own answer, the header itself. A rule for four platforms that says "a menu" would be wrong for one.
3. **Both file managers keep columns for everything by default** and for one folder only when asked. The KDE follow-up's note "for each folder, or for all" does not say which is the default; it is all (`GlobalViewProps`, `true`).

## The options

The two halves are independent. **A to C** say how it is reached, **1 to 3** what is kept.

### (A) Each plan has commands made of the declared columns, in the platform's own menu
The resolver goes through `CollectionDeclaration::columns` and plans, for each that is sortable and offered there, "sort by it", and for each but the identifying one, "show it".
- **Types.** GNOME: `GnomeCatalogAction::{SortBy, ShowColumn}` with a `ColumnId`, or two stateful actions with a target as in Files, and a submenu in `GnomeMenuItem`, which has none. KDE: `KdeActionEffect::{SortBy(CollectionId, ColumnId), SortDirection(…), ToggleColumn(…)}`; `KdeMenuItem::Submenu` is there. macOS: `MacosCatalogItem`, a submenu of "View". Windows: no menu, but a field that says how the header takes the focus. Rules with citations; a conformance check that every sortable column has a command.
- **Gives.** What Files and Dolphin users look for. On KDE each command can be given a key in "Configure Keyboard Shortcuts" and is found in the command bar (Ctrl+Alt+I). The words are the columns' own, so nothing new is translated but the titles of the menus. `verify` compares it as it does all commands.
- **Strongest objection.** It is many commands for a small list: nine to sort by, two directions and eight to show make 19 on KDE beside today's 33. GNOME's guidelines want submenus of three to six items, and eight columns are more; so GNOME needs either a dialog, as Files has, or a menu against the guideline. And GNOME's app has no view menu, only a primary one, which is "for standard features".

### (B) A key opens the header's menu, and sorting is in that menu
Sorting joins the columns in the menu that is there. A key on the list opens it.
- **Types.** One field on the four list nodes (`header_menu_keys`), and the sorting items in the realisers.
- **Gives.** One surface for pointer and keys, next to what it changes. No menu grows. The least to build.
- **Strongest objection.** It is nobody's idiom: no app that was read has such a key, so nobody will press it, and only the shortcuts dialog would tell. A way that cannot be found is hardly one. On KDE a header's menu that sorts is not Dolphin's either.

### (C) The definition declares sorting and columns as actions
An `ActionEffect` "sort this collection by this column", so that every platform and every script gets it as it gets "Extract All".
- **Types.** A new effect in `diogenes-ui-model`; an author writes, or a helper makes, an action for each column; a rule where they go.
- **Gives.** Scripts can sort, and an author can leave a column out or give it a key.
- **Strongest objection.** The definition already says it: `ColumnDeclaration::sort` and `standing`. To say it a second time as an action is two sources for one intent. And scripts have no use for the order of rows in a window that `0021` says they do not see.

### (1) Kept for the app
Which columns, their order and their widths, written when they change; a new window begins as the last change left it. Beside `side-pane-shown` and `[Panels]`, as `0025` nos. 36 and 45.
- **Types.** `remembered_as` on `GnomeColumnViewPlan`, `KdeTreeViewPlan` and Windows' list, as `UtilityPane` has and as macOS' `autosave_name` is. GNOME: keys in the emitted schema. The value is by wire id, so that a column that is new, or gone, in a later version does no harm.
- **Strongest objection.** An archive of photographs and one of source want other columns, and what was wanted once ("which are encrypted?") then stands in every window until it is put away.

### (2) Not kept
As built, and as in Ark. *Objection:* whoever needs a wider name or another column does the same work in every window, and without a pointer it is more work still. macOS' plan would have to change.

### (3) Kept for each archive
As Finder and, when asked, Dolphin and Files. *Objection:* an archive is a file and not a folder, so there is no `.directory` to write to; it would be a list, in our own data, of every archive that anybody opened, which is a privacy question of its own. Most archives are opened once.

## Proposition (a strawman, written to be attacked)

**Sorting and choosing columns are commands of the platform, made by each plan's resolver from the columns that the definition declares: (A). On KDE they are "Sort By" and "Show Additional Information" in View, as in Dolphin; on GNOME a "Sort" submenu and "Visible Columns…", a dialog, as in Files; on macOS a submenu of View; on Windows the header itself takes the keyboard, as in Explorer.
Which columns are there, their order and their widths are kept for the app as a whole (1), named by the plan and unknown to the store, as whether the pane is shown is. By what a list is sorted is not kept: every document begins in its declared `default_sort`.
The definition does not change.**

## What a ruling must decide
1. (A), (B) or (C), and whether it is one answer or each platform's.
2. For GNOME: in which menu, given that there is only the primary one; and a dialog, a submenu of more than six items, or fewer items (Files offers six ways of sorting and leaves the rest to the header).
3. Whether directions are commands of their own (Dolphin), or part of each item (Files), or a second choice of the same item turns the order round (Explorer's header).
4. For Windows: that the control's header takes the keyboard, or a command as well.
5. (1), (2) or (3); and for which of the three: columns, order, widths. `0043` Deferred 4 is to be closed by it. Files keeps no widths, and `0043` measures ours from the format, so "widths no" is a real answer on GNOME.
6. Whether the sort is kept. AppKit's table keeps it with the rest, by its documentation, and no way to leave only that out was found; so "not kept" may cost macOS something. If it is kept, the store has to be told by which column a new document begins, while `0045` section 6 has it "one document's", writing no setting.
7. Where it is written on each platform, and what a plan calls it.
8. Two windows open at once: whether a change in one shows in the other (`0025` Deferred 2 answered "each window's own" for the pane).
9. Which package builds it, and whether the known faults leave `verify` with it.

## Things the advocates should weigh
- **Folders first.** Dolphin has it in "Sort By". We have it as a setting, and whether it is on by default is open with the owner (`0048` section 6). *If they say yes,* a person who wants files and folders mixed will look for it in this menu; *if no,* one who wants them apart will. Either way a second surface for the same setting is possible and not needed by this motion.
- **`VISION.md`:** "Accessibility … comes with using the real toolkit and must not be broken by how we use it." Here the real toolkit does not bring it, on two of four.
- **"Expose real choices; make convenience additive."** The commands can be overridden like any other; what is kept should be possible to reset. A double click on an edge gives a GNOME column its width back, by pointer only.
- A command that changes a *width* by keys is in no option. Is that a gap of the same kind? No app that was read has it.
- What a screen reader hears after sorting: does the row that has the focus stay it?

## Meanwhile
As built, with the two known faults in `verify`. If the litigation takes long, (B)'s key could be added for GNOME and KDE in a day; but a key that people learn is hard to take away again.

## Not checked
Nothing was run for this motion. Not verified: whether Finder's View menu has "Sort By" (Apple's guide names the window of ⌘J only; other sites say that it appears with Option held); how Explorer's columns are chosen by keys and what it keeps; whether ⌘J's window in Finder chooses columns; whether an AppKit header takes the focus with "Full Keyboard Access"; whether the list-view control of Windows gives its header the focus by itself or has to be told; whether dragging a column to another place works in our two apps, and what KDE's realiser does with a column put back after that.
