# Platform facts behind the held motions

**As of 2026-12-27.** Motions 47 to 52 (`docs/decisions/motions/`) are litigated later. This file says what their facts rest on and how to see whether they still hold; the tables with the links are in the motions.
**Nothing here was run.** Sources were read as published that day: KDE Frameworks 6.33.0, Plasma 6.8.0, Dolphin, Ark and baloo-widgets 26.12.0, Files (nautilus) 50.5, libadwaita 1.9.2, Qt 6.11, and `main` or `master` where that is said.
Confidence: high for what a source says, medium for what follows from it on a screen, low for accounts by users.

## A copy that makes no progress (motion 47)
- **`KJob` announces a speed of 0 by itself**, five seconds after the last `emitSpeed` (`kjob.cpp`, `speedTimeout`). `KWidgetJobTracker` and `KStatusBarJobTracker` write "Stalled" for 0. In the second the word is behind the bar in the mode `ProgressOnly`, until somebody clicks on it (`eventFilter`).
  A paused job has no speed either, so the word cannot tell the two apart.
- **Plasma** shows no word: `JobDetails.qml` leaves the line out unless `speed > 0`.
  Of a *paused* job it says more (added on 2026-12-27, read in 6.8.0): the heading is "%1 (Paused)" ([Summary.qml](https://github.com/KDE/plasma-workspace/blob/v6.8.0/applets/notifications/components/Summary.qml#L36)).
- **`KStatusBarJobTracker` shows its label or its bar, never both** (`setMode`, with its author's TODO, kjobwidgets 6.33.0). Our row asks for the bar, so in our window neither a pause nor a stall has a word until somebody clicks on the bar.
- **Files** makes its line only when progress is reported, so it stands still (`nautilus-file-operations.c`, `report_copy_progress`).
- Apple's page on progress indicators and Microsoft's older one on progress bars both ask for words when something stalls. GNOME's and KDE's pages do not mention it.
- **Unknown:** Finder's and Explorer's words.

*To falsify:* extract an archive to a FUSE mount whose writes never return, under each desktop, and look after ten seconds.

## What lists call their columns (motion 48)
- Dolphin and Files say "Modified" and "Type". Ark says "Date", and has no column for the type; its sizes are "Original Size" and "Compressed Size".
- **Finder has two words for one thing:** "Date Modified" as an order and, by all accounts, over the column, and "Modified" in Get Info. "Kind" is in both.
- Explorer: "Date modified" and "Type", by accounts alone. No page of Microsoft's was found that lists the titles.

*To falsify:* one look at a list view and at an info panel on each hosted runner.

## Whether accents count in a search (motion 49)
- **They count** in Dolphin's filter bar and in Ark's search.
- **In Files it depends on who answers.** Its own comparison (`nautilus-query.c`, `prepare_string_for_compare`) puts both sides into form D and looks with `strstr`. So an accent at the end of what was typed is overlooked ("cafe" finds "café"), and one in the middle is not ("resume" does not find "résumé"). The index of localsearch (`main`) is made with `FTS_ENABLE_UNACCENT`.
  `g_str_tokenize_and_fold`, which would have been the obvious function, is not used in the files that were read.
- **They do not count** for Apple's `localizedStandardContains`, "similar to how searches are done generally in the system", nor in Microsoft's index by default.
- `icu_collator` 2.4.1 compares whole strings; nothing for searching inside one was found in its documentation.

*To falsify:* four files, `cafe`, `café`, `resume`, `résumé`, and the two words without accents typed into each file manager, in a folder that is indexed and in one that is not.

## Folders when the order is turned round (motion 50)
- **First:** Dolphin, Files and File Roller (`master`); the last two have code for just that. **Last:** Ark, because `QSortFilterProxyModel` asks `lessThan` with the two exchanged. By accounts also Explorer; the Microsoft developer's page of 2008 that our rule cites says nothing of the direction.
- **Finder's option is for one order only:** "In windows when sorting by name". Ours holds for every column.

*To falsify:* a folder with one folder and two files, sorted by date and turned round, in each.

## Where About is on Windows 11 (motion 51)
- Microsoft's guidelines for app settings recommend a section at the bottom of the settings page, in a `SettingsExpander` whose closed row has the name, the icon and the version.
- So built in Calculator and WinUI Gallery (read, `main`) and in Notepad (accounts). **Terminal has a dialog of its own**, opened from its menu (read, `main`).
- **Unknown:** Photos (a search engine's summary says Settings) and File Explorer.

*To falsify:* open the settings of each on Windows 11 and scroll down.

## Copying out of an error or a report (motion 52)
- **KDE:** the text of a `KMessageWidget`, and the text and the details of a `KMessageDialog`, can be selected. Its list cannot (`setListWidgetItems` sets `NoSelection`), nor can the text of KIO's `SkipDialog`, a `QLabel` with Qt's default flags.
- **GNOME:** the labels of an `AdwAlertDialog` are not selectable, and Files does not change that for its errors. The values in its Properties are.
- **Windows:** a standard message box copies itself with Ctrl+C, by a Microsoft blog of 2005; one that an app draws itself does not.
- **Unknown:** Finder's alert, and Explorer's dialogs about a copy.

*To falsify:* copy a folder with an unreadable file in it, and try to copy what is said.
