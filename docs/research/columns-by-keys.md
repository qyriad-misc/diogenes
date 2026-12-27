# Columns and their order: by keys, and what is remembered

As of 2026-12-27, for motion 43. **Everything here was read and nothing was run**, unless it says otherwise. Versions: Dolphin and Ark 26.12.0, Files (Nautilus) 51.1, File Roller 44.8, GTK 4.24.1, Qt 6.11 and 6.12 (branches), the guidelines as served that day.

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
