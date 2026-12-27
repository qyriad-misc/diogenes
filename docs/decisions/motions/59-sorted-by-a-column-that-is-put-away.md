# Motion 59 — What is a list sorted by when its sorted column is put away?

(Raised by the review at the end of M3: `docs/research/m3-rules-and-seams-read.md` R5. Facts read on 2026-12-27.)

**Recommendation: no litigation, unless the directing session finds the new fact about Files (below) worth one.** The question was ruled on the day it was asked: `0056` section 2 has a table for just this, and the plan has it as `sort_offer`. The review says "Two answers, neither in a plan"; that is not so, and was not so in the commit it read. What is left is a mend.

## Question
*A list is sorted by "Size", and somebody puts the column "Size" away. On GNOME the list is sorted anew, by name. On KDE it stays sorted by size, with no column that says so. Is that one rule with two answers, or a fault in one of the two?*

It has a little lasting shape: M8 builds two more lists on whatever holds.

## What happens today

| | How it is known |
|---|---|
| `PlannedSortOffer::ShownColumns`: "an order that no title explains is not offered. If the one that the list is sorted by is put away, the list goes back to its declared `default_sort`, or, if that is by the same column, to the identifying one, ascending." `EverySortable`: "The menu says by which it is. The sort stays if its column is put away." | **read**, `crates/diogenes-plan/src/columns.rs:15`; the same text is in `4e49793`, the commit that was reviewed |
| The four plans: `ShownColumns` on GNOME, macOS and Windows, `EverySortable` on KDE | **read**, `plans/*/plan.rs`, `outline.txt` |
| GNOME's realiser does as the field says, whichever it is (`can_be_sorted_by`, `sort_by_what_is_there`) | **read**, `crates/diogenes-realise-gnome/src/collection/arrangement.rs:92` and `:188` |
| **KDE's realiser does not read the field.** It does what `EverySortable` says because it does nothing. An app that overrode it to `ShownColumns` would get no change and no complaint | **read**: `sort_offer` is in no file of `crates/diogenes-realise-kde/src` |
| No rule says it in so many words. `gnome.collection.sort-by-command`: "for the columns that are there"; `kde.collection.sort-by-command`: "for every column, whether it is there or not". What becomes of the sort is in the documentation of the type alone | **read**, the two `standard.rs` |
| What the reviewers of the two desktops saw of it: nothing is recorded | – |

## What the Sort menus show then
- **GNOME:** the item of a column that is not there is hidden. After putting "Size" away, "Name" is marked, or whatever is the default.
- **KDE:** every sortable column is there, and "Size" stays marked. That and the words of the directions ("Largest First") are what says by what the list is sorted.
- **macOS and Windows,** planned: the item is there and grey.

## What has been ruled
- **`0056` section 2**, the table "Which columns can be sorted by, and what if one is put away": as above. "Why": "**KDE sorts by hidden columns and the others do not.** Dolphin does, the owner named it, and the check mark in the menu says by what. On the others the header is where one looks."
- **`0043` section 5**, GNOME: "If the column that the list is sorted by is put away, the realiser sends `Intent::SortRequested` with the collection's `default_sort` … So no list is sorted by a column that is hidden." Amendment 7: a column that is brought back does not take the sort back with it. Amendment 16: the same whichever way it goes.
- **`0056` no. 6**: the sort is kept nowhere; each document begins in its `default_sort`.
- **`0056`, "What the losing side got right"**, and "Revisit if", do not name this point.
- **The owner**, of KDE: "we think of Ark and Dolphin, primarily" (`0019` D6). Of this they have said nothing.

## What the platforms do

| | The sorted column is put away | Can one sort by a column that is not there? | Source |
|---|---|---|---|
| **Dolphin** 26.12.0 | the sort stays: choosing the visible roles does not touch the role that is sorted by (`DolphinView::setVisibleRoles`, `KFileItemModel::setRoles`) | yes: the menu "Sort By" has every role there is | [dolphinviewactionhandler.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L442), read; not run |
| **Ark** 26.12.0 | cannot happen: nobody chooses columns | – | `docs/research/columns-by-keys.md` |
| **Files** 51.2 | **the sort stays** (inferred from its source and GTK's). A column that is put away is made invisible and stays in the view (`apply_columns_settings`), and GTK's sorter lets go of a column only when it is taken out (`gtk_column_view_remove_column`), not when it is hidden | **yes**: the view menu has "Size", "Type", "Last Modified" whatever columns are there, and `real_set_sort_state` looks among all of them | [nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-list-view.c#L221), [gtkcolumnview.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnview.c), [gtkcolumnviewcolumn.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c), [the menu](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/resources/menu/nautilus-toolbar-view-menu.ui) |
| **Finder** | **not verified.** Apple says that the sort order can be chosen in "Show View Options" in any view, a list among them, and columns shown and hidden by a Control-click ([Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac)); not what happens when the two meet | not verified | – |
| **File Explorer** | **not verified.** No page of Microsoft's was found that says it | not verified | – |

**This is new:** neither `0043` nor `0056` knew what Files does. `0043`'s reason was that "nothing would say any more by what it is". When it was written GNOME had no Sort menu; since `0056` it has one, which could say it as KDE's does.

## The options
**(a) As ruled**: each platform's own, by `sort_offer`. KDE's realiser reads the field, and both sorting rules say in a sentence what becomes of the sort.
*Costs* a few lines in KDE's `collection/`, a test and two texts. *Against:* on GNOME it departs from Files without saying so.

**(b) `EverySortable` on GNOME too, after Files**, and the sort stays.
*Costs* one row of a table, and items in a menu that has five now: up to eight orders and two directions. *Gives* one behaviour on both desktops, and nobody's list jumps because they put a column away. *Against:* the header, where one looks on GNOME, says nothing; the menu grows beyond the six items that the guideline wants of a submenu (`0056`).

**(c) One rule for all, in the store**, whichever of the two.
*Gives* one implementation in place of four. *Against:* the store knows no columns that are "there": what a view shows is not in it (`0056` section 1, `0025` item 4.4), and would have to come in for this alone.

## Proposition (a strawman, written to be attacked)
**Option (a): `0056` section 2 stands.** What a list is sorted by when its column goes is each platform's own, in its plan, as `sort_offer`, with a `Because`. On GNOME, macOS and Windows the list goes back to its default order, since the title of a column is where one sees by what it is sorted, and its menu offers only what is there. On KDE the order stays, as in Dolphin, and the menu says which it is. KDE's realiser reads the field, and GNOME's rule says that it departs from Files, and why.

## What a ruling must decide
1. Whether the fact about Files changes GNOME's row, (a) or (b).
2. If (a): the sentence in GNOME's `Because` that names the departure.
3. That each realiser reads `sort_offer`, M8's too, and which test breaks if one does not (the mend list's A12 asks for such a check of every plan field).
4. For macOS and Windows: whether their rows wait for a look at Finder and Explorer in M8.Mac-b and M8.Win-c.

## Things the advocates should weigh
- Which surprise is worse: a list that jumps when one tidies its columns, or one whose order nobody can explain an hour later?
- Whoever puts "Size" away while the list is sorted by it has just seen both.

## Meanwhile
As built, which is as ruled.

## Not checked
Files and Dolphin were read and not run; that Files' order stays is concluded from two sources and should be looked at before anybody rests a ruling on it. Finder and File Explorer were not seen.

## Run on 2026-12-27, after this motion was written
Files 51.1 (the motion read 51.2) with GTK 4.24.1, and Dolphin 26.12.0; six files, sorted by "Size", then "Size" put away. How, and captures: `docs/research/gnome.md` section 22, and `docs/research/kde-idiom-rules.md`, "Run on 2026-12-27".

**Confirmed**, each of which was only read or inferred above:
- **In Files the sort stays.** The header then has no arrow at all. The column comes back in its place, with its arrow.
- **In Files one can sort by a column that is not there:** the view menu has all six orders whatever is shown, and "Size" chosen with its column hidden is done and marked.
- **In Dolphin the sort stays,** and "Sort By" has every role with "Size" and "Largest First" marked. The column comes back as the last one.

**Contradicted:** nothing.

**New, and it bears on (b):** Files' menu does not always say what the order is. It has "Size" for largest first only. Sorted smallest first by a click on the title, with the column then put away, *no* item is marked and no title has an arrow: nothing says by what the list is sorted. That is the state that `0043` wanted to rule out, and Files gets into it. A menu like Dolphin's, with the direction in words, does not.
