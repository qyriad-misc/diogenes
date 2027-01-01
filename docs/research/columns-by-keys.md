# Columns and their order: by keys, and what is remembered

As of 2026-12-27, for motion 43. **Everything down to "Run" was read and not run**, unless it says otherwise. Versions: Dolphin and Ark 26.12.0, Files (Nautilus) 51.1, File Roller 44.8, GTK 4.24.1, Qt 6.11 and 6.12 (branches), the guidelines as served that day.

## What the toolkits' headers do with a keyboard

- **Qt: nothing.** `QHeaderView::initialize` calls `setFocusPolicy(Qt::NoFocus)` ([6.11, line 334](https://github.com/qt/qtbase/blob/6.11/src/widgets/itemviews/qheaderview.cpp#L334); 6.12, line 352), and the class handles no key.
- **GTK: nothing.** `gtk_widget_set_can_focus (self->header, FALSE)` ([gtkcolumnview.c 4.24.1, line 1495](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnview.c#L1495); the same line is on `main`). Its one key is Escape, during a drag.
- **Both let a pointer reorder columns unless told not to:** `QTreeView` sets `setSectionsMovable(true)` ([qtreeview.cpp, 6.12](https://github.com/qt/qtbase/blob/6.12/src/widgets/itemviews/qtreeview.cpp#L3143)), and `GtkColumnView:reorderable` is `TRUE` at first (line 1536).
- **AppKit remembers by itself:** with an `autosaveName` "the table saves the table column width, the table column order, **any applied sort descriptors**, and the table column hidden state" ([`autosaveTableColumns`](https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns)). Whether a header takes the keyboard there was not found out.
- **WinUI's `TableView`:** "Users can't sort from the keyboard by using column headers in this release. If sorting is important in your app, provide another keyboard-accessible way to sort, such as a menu" ([TableView](https://learn.microsoft.com/windows/apps/develop/ui/controls/table-view#accessibility-and-keyboard-support)).

## What the guidelines want

- **GNOME:** "every action should also be possible with the keyboard" ([keyboard](https://developer.gnome.org/hig/guidelines/keyboard.html)). Menus have three to twelve items, submenus three to six; submenus are not nested; a secondary menu holds "actions and settings for a particular view or content item" ([menus](https://developer.gnome.org/hig/patterns/controls/menus.html)).
- **KDE:** "attempt to interact with every UI element solely with the keyboard" ([accessibility](https://develop.kde.org/hig/accessibility/)).
- **Microsoft:** "Make the list view column header accessible using the keyboard. … You can do this by setting focus on the column header control"; and "When appropriate, allow users to add and remove columns, as well as change the order" ([list views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views), written for Windows 7).

## What the apps do

| | Sorting by keys | Columns by keys | Remembered |
|---|---|---|---|
| **Dolphin** | View > "Sort By": one item for each role, then "Ascending"/"Descending", then "Folders First" and "Hidden Files Last" ([dolphinviewactionhandler.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L299)) | View > "Show Additional Information", a check mark for each (line 337) | roles, widths, sort and direction, together, as "view properties" (`viewproperties.cpp`). **For all folders alike by default** (`GlobalViewProps`, `true`, in `dolphin_generalsettings.kcfg`), in the app's own data and not in `dolphinrc`; for each folder if the person says so |
| **Ark** | none: `setSortingEnabled(true)` and the header (`part/archiveview.cpp`); no View menu (`ark_part.rc`) | nobody chooses | nothing: `ark.kcfg` has no key for it, and each archive starts at `sortByColumn(0, Qt::AscendingOrder)` (`part/part.cpp`, 853) |
| **Files** | the view menu's section "Sort": "A-Z", "Z-A", "Last Modified", "First Modified", "Size", "Type": one action, `view.sort`, with column and direction as its target ([nautilus-toolbar-view-menu.ui](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/menu/nautilus-toolbar-view-menu.ui)) | "Visible Columns…" in the same menu: a dialog with a switch for each, "Move Up" and "Move Down" ([nautilus-column-chooser.blp](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-column-chooser.blp)) | which columns and their order **for all folders** (`default-visible-columns`, `default-column-order`), or, by a switch "Only Apply to Current Folder", for that one. The sort for each folder. Widths: no key and no metadata for them |
| **File Roller** | none found in its menus (`src/ui/menus.ui`) | none; keys `show-size` and so on, without a surface | the sort (`sort-method`, `sort-type`) and the name's width, for the app ([schema](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/data/org.gnome.FileRoller.gschema.xml)) |
| **Finder** | clicking a heading, or "Sort By" in the window of View > Show View Options, ⌘J ([Apple](https://support.apple.com/guide/mac-help/sort-and-arrange-items-in-the-finder-on-mac-mchlp1745/mac)) | "Control-click any column"; whether ⌘J's window has them too was not verified | for a folder; "Use as Defaults" for every one with that view ([Apple](https://support.apple.com/guide/mac-help/change-how-folders-are-displayed-in-the-finder-mchldaafb302/mac)) |
| **Explorer** | the header itself: "use the F6 or Shift+F6 key to navigate to the sorting buttons", then Enter ([Microsoft](https://support.microsoft.com/en-us/accessibility/windows/use-a-screen-reader-to-explore-and-navigate-file-explorer-in-windows)) | not verified | not verified |

No app of the six opens the header's *menu* by a key of its own, as far as was read.

To falsify: press Tab and F6 round Files, Dolphin and Explorer in their detailed views; drag a column in Files, close the window and open it again.

## Run

2026-12-27, in `tools/headless-run`: GTK 4.24.1 and libadwaita 1.10.0; Qt 6.12.1 and KDE Frameworks 6.33.0 on KWin nested in sway.

**By the judge of motion 43**, with replicas in Python and the builds of that day (0056, "What was checked"):

- GNOME: a header bar with Open, Extract All, a title, the main menu and close asks for 329 pixels, and for 369 with one menu button more. At 360 the close button is cut then.
- GNOME: `hidden-when="action-disabled"` hides an item only if its *own* action is disabled. With one action and a target for each item, as Files has it, all go or none.
- KDE: Qt does not let another column in front of the first while a pointer drags it. A column that is taken out of the model and put back stands where the model has it.

**By M3.Y**, with the app:

- **GTK: the button that opened a submenu stays in it.** While a submenu of a `GtkPopoverMenu` is open its opener is at the top, with a chevron, and keeps its access key. So an item in it must not have the same letter: GTK moves between widgets that share one, and starts neither (its rule for mnemonics; not pressed here). To falsify: a `GMenu` with a submenu "S_ort" that has an item "_Other".
- **GTK: what a menu item says to a screen reader.** An item with `hidden-when`, a target and a state has the role `menu item`, checked or not, and one without `hidden-when` the role `radio menu item`; neither has a name (`plan-against-accessibility.md`, 1).
- **Qt: a header that was rearranged is read in the model's order.** After a drag, the accessible children of a `QTreeView` go by logical index: "Name", "Size", "Modified", while "Modified" is drawn before "Size". Only their places on the screen say otherwise. So it is in every Qt app with such a view. To falsify: drag a title in `verify kde`'s capture `column-moved` and compare the picture with the dump.
- **Qt: a mnemonic that is not there yet.** An item without one gets it when its menu is shown, and the accessibility tree has none before that: "Largest First" had none in the tree, and L chose it in the open menu. That it is `KAcceleratorManager` that gives it was not looked up. Letters that the text brings along are left alone.
- **KDE: `activateAction` of a window on the bus answers when the action is over.** For `options_configure_keybinding`, whose dialog runs a loop of its own, that is when the dialog has closed; until then the caller times out. A key press does not wait.
- **KDE: the dialog for shortcuts** leaves out a `KActionMenu` and shows what is in it, each under the heading of its `KActionCategory`. Searching it keeps the headings.

## What a list is sorted by when its sorted column is put away (motion 59)

As of 2026-12-27; Dolphin 26.12.0, Files 51.2, GTK 4.24.1. **Read, nothing run.**

- **Dolphin keeps the order.** `DolphinView::setVisibleRoles` and `KFileItemModel::setRoles` do not touch the role that is sorted by, and "Sort By" has every role ([dolphinviewactionhandler.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L442)).
- **Files keeps it, too** (concluded, not seen). `apply_columns_settings` hides a column with `gtk_column_view_column_set_visible` and leaves it in the view ([nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-list-view.c#L221)); the view's sorter forgets a column only in `gtk_column_view_remove_column`
  ([gtkcolumnview.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnview.c)). Its Sort menu offers "Size" and "Type" whether they are shown or not. Ours on GNOME sorted anew (0043 section 5) until 0063 was built on 2027-01-01, and keeps it now. Files was run since, and does as it says here (`docs/research/gnome.md`, section 22).
- **Finder and Explorer: not known.** Neither Apple's nor Microsoft's pages say.

*To falsify:* in Files' list view sort by size, then switch "Size" off in "Visible Columns", and look at the order; the same in Finder, by a Control-click on the header, and in Explorer, by a right click on it.
