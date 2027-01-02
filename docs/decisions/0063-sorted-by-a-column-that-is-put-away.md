# Decision 0063: Putting a column away does not change the order, and the Sort menu always has the column that the list is sorted by

## Status

Decided 2026-12-27; litigated (motion 59; briefs `briefs/59-for.md`, `briefs/59-against.md`). A synthesis, much nearer to the brief against. From the brief for: one pure function that does the sorting anew, and the test with the value that a platform's own plan does not have.
Amends `0043` section 5 (its last paragraph, and amendments 7 and 16) and three rows of the table in `0056` section 2. Tried in a clone (below). Built on 2027-01-01 (M3.AJ): "Amendments", 1 to 4.

| The motion asks | Ruling |
|---|---|
| 1. Does the fact about Files change GNOME's row? | yes, to neither (a) nor (b), but to a third value |
| 2. The sentence that names a departure from Files | section 3. The departure is another one now |
| 3. Does each realiser read `sort_offer`, and which test breaks? | yes, through two functions; section 5 |
| 4. macOS and Windows | the new value now. M8 looks at Finder and Explorer before it builds |

## Decision

### 1. The rule

> **What is shown is one thing and the order is another. Putting a column away, or "Reset Columns", leaves the order as it is. The menu for sorting always has the column that is sorted by, and marks it.**

| | `sort_offer` | Offered | A column that is not offered |
|---|---|---|---|
| GNOME | `ShownColumnsAndTheOneInForce` | those that are there, and the one that is sorted by | its item is hidden, as now |
| macOS, Windows | `ShownColumnsAndTheOneInForce`, until M8 has looked | the same | its item is greyed, as in `0056` |
| KDE | `EverySortable`, unchanged | all | – |

Once the list is sorted by another column, one that is put away is offered no longer on the first three. A column that is brought back has its arrow again if the list is still sorted by it. New documents begin in their `default_sort` as before (`0056` no. 6).

### 2. The type, in `crates/diogenes-plan/src/columns.rs`

```rust
/// By which columns a list can be sorted with a command, and what becomes of the order if its column is put away (0063).
pub enum PlannedSortOffer {
    /// Those that are there, and the one that the list is sorted by, there or not. The order stays if its column is put away, and
    /// the menu says by which it is. Once the list is sorted by another, that one is offered no longer.
    ShownColumnsAndTheOneInForce,
    /// Every sortable one. The order stays if its column is put away, and the menu says by which it is.
    EverySortable,
    /// Only those that are there. If the one that the list is sorted by is put away, the list goes back to its declared
    /// `default_sort`, or, if that column is not there either, to the identifying one, ascending.
    /// No platform's own rule has this; it is for an app that wants no order without a title.
    ShownColumns,
}

impl PlannedSortOffer {
    /// Whether a command may sort by `column`. `there` has every column of the list, the identifying one too.
    pub fn offers(self, column: ColumnId, there: &[ColumnThere], in_force: Option<ColumnId>) -> bool {
        let is_there = there.iter().any(|there| there.column == column && there.is_there);
        match self {
            Self::ShownColumnsAndTheOneInForce => is_there || in_force == Some(column),
            Self::EverySortable => true,
            Self::ShownColumns => is_there,
        }
    }

    /// What the list is to be sorted by instead, now that its columns are these. `None`: the order stays.
    pub fn sort_instead(self, in_force: ColumnId, there: &[ColumnThere], default_sort: (ColumnId, SortDirection), identifying: ColumnId)
        -> Option<(ColumnId, SortDirection)>
    {
        if self.offers(in_force, there, Some(in_force)) {
            return None;
        }
        Some(if self.offers(default_sort.0, there, None) { default_sort } else { (identifying, SortDirection::Ascending) })
    }
}
```

**No realiser matches on the value.** Each calls `offers` for the state of its commands and `sort_instead` after every change of columns, and dispatches `Intent::SortRequested` if there is an answer. The store learns nothing of columns.

### 3. The rules' texts

The first half of each is there today, but for "and for the one …".

| Rule | Because | Source, added |
|---|---|---|
| `gnome.collection.sort-by-command` | "What a click on a column's title does, a menu does too, for the columns that are there and for the one that the list is sorted by. Putting a column away does not change the order. Files keeps the order too; it lists every order, and has none marked where its list is turned round." | `docs/research/gnome.md` section 22, Files 51.1, run |
| `kde.collection.sort-by-command` | "What a click on the header does, the View menu does too, for every column, whether it is there or not. The order stays when its column is put away, and the menu says which it is." | `docs/research/kde-idiom-rules.md`, "Run on 2026-12-27", Dolphin 26.12.0 |
| `macos.…`, `windows.collection.sort-by-command` | today's sentence with "and for the one that the list is sorted by", then "Putting a column away does not change the order. What Finder (File Explorer) does here has not been seen." | this record |

### 4. The realisers

**GNOME**, `collection/arrangement.rs`: `can_be_sorted_by` calls `offers` with the store's `sort_requested`; `sort_by_what_is_there` calls `sort_instead`. `GnomeColumnCommands` needs no change.

**GNOME, a fault that has to go first or with it.** `show_sort` (`collection/columns.rs`) calls `sort_by_column` with the new column alone. GTK then tells only the new title, so **the old one keeps its arrow**. This is so in the app today: sorted by "Size" from the menu, "Name" *and* "Size" have an arrow. With "Size" put away, "Name" would say that the list is sorted by it, and it is not. The mend is Files' own, under the `asserting_sort` that is there already:

```rust
// GTK tells only the title it is given, and the last one would keep its arrow (https://gitlab.gnome.org/GNOME/gtk/-/issues/4696).
view.sort_by_column(None, direction);
view.sort_by_column(column.as_ref(), direction);
```

**KDE** reads the field for the first time. `KdeColumnActions::show` enables a `SortBy` by `offers`, where it enables all today. `KdeAdapterState::change_columns`, through which all changes go, asks `sort_instead` at its end, after the selection is back and outside `store.with`. With KDE's own plan neither does anything new.

**macOS and Windows** (M8.Mac-b, M8.Win-c) are built the same way.

### 5. Tests

- **`diogenes-plan`:** the three values, each with the column there and gone; for `ShownColumns` also a default by another column, and one by the column that has gone.
- **Each realiser, a pair:** the list sorted by size, "Size" put away; then the order and which commands are enabled. Once with the platform's own value, and once with one that behaves otherwise: `ShownColumns` for all four. Only the second tells reading the field from happening to agree with it. KDE's fails today. GNOME's exists already, as `a_list_goes_back_to_its_own_order_if_the_column_it_is_sorted_by_is_put_away`, and says from now on which value it is for.
- **GNOME, the arrows:** after a `SortRequested` that comes from the store, exactly one title has a `sort-indicator` of the class `ascending` or `descending`; with that column put away, none.
- **`verify gnome`:** in `gnome_columns.rs`, `chosen_by_keys` puts the sorted column away and expects `BY_NAME`. It expects the order by size from now on, and that the "Sort" menu has "Size" marked; `turned_round` follows from that. `found_again` stays.

## Why

**`0043`'s reason has gone, and `0056`'s was not so.** `0043` sorted anew because "nothing would say any more by what it is". GNOME had no Sort menu then; it has one now, with the column and the direction each marked. `0056` set KDE apart from "the others", for whom "the header is where one looks". Files, run since, keeps the order and lets one sort by a column that is not shown. Both of the file managers that were seen keep it, and none was seen to drop it.

**The state to avoid is Files' menu and not Files' order.** The brief for is right that Files can be in an order that nothing names. But its menu fails there because "Size" means largest first and has no item for the other way; with the column shown it is no better. Ours has items for the direction. All it lacked was the column's item, and our own rule had hidden that. To take the explanation away and then the order, for want of an explanation, is to answer a fault of our making.

**What each mistake costs.** An order that somebody no longer wants is ended by one click on any title. One that they did want is lost, with their place in the list if nothing was chosen (`0010` amendment 7), and bringing the column back does not bring it back. On GNOME "largest first, without the sizes" could not be had at all, although `0043` itself names putting a column away as the remedy for a list that is too wide. "Reset Columns" threw a sort away without a word of it.

**The menu does not grow.** (b) would give nine columns and two directions, eleven items, to everybody and always, where the guideline wants three to six. Here, putting the sorted column away leaves the menu as it was: five items at the start.

**macOS and Windows: where nothing is known, the value that destroys nothing.** It also needs the least built, for `sort_instead` never answers there. If Finder or Explorer sorts anew, the mend is one word in a rule table.

**`ShownColumns` stays**, since a rule must be open to a caller who knows better, and it is the way back.

## What was checked

On 2026-12-27.

**Run:** the ruling's functions, GNOME's change and the mend of the arrow, in a clone at `472d432`, staged by `cargo xtask stage gnome`, under `tools/headless-run --desktop gnome` (GTK 4.24.1), with a ZIP of four files whose orders by name and size differ. Driven by keys, and a click on the switch in "Visible Columns". Each picture was looked at.

| Step | Seen |
|---|---|
| "Size" and "Descending" from the menu, then "Size" put away | the order stays, largest first; with the mend, no title has an arrow |
| the "Sort" menu then | Name, **Size (marked)**, Modified; Ascending, **Descending (marked)** |
| "Name" chosen | sorted by name; "Size" is gone from the menu; the arrow is on "Name" |
| the same without the mend | "Name" has an arrow pointing up over a list sorted by size |
| **the unchanged app** (the build staged in the tree at 17:49): "Size", "Descending" from the menu | **two arrows**, on "Name" and "Size" |
| the unchanged app: "Size" put away, and brought back | sorted by name, and again two arrows |

`cargo test -p diogenes-realise-gnome --test adapter` in the clone: 29 passed. The functions' test in `diogenes-plan` passed.

**Read again**

- Files 51.2, [nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-list-view.c#L221): `apply_columns_settings` hides with `set_visible`; `real_set_sort_state` looks among all columns, and clears the sort first "to avoid double triangle".
- GTK 4.24.1: [`gtk_column_view_column_set_visible`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c#L835) does not touch the sorter; [`gtk_column_view_sorter_set_column`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewsorter.c#L367) notifies the new column alone.
- Dolphin 26.12.0, [dolphinview.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinview.cpp#L643): `setVisibleRoles` does not touch the sort.
- GNOME's [guideline on menus](https://developer.gnome.org/hig/patterns/controls/menus.html): "submenus should contain between three and six items".
- Our code: `sort_offer` is in no file of KDE's realiser; nine sortable columns in `plans/gnome/outline.txt`.
- **Finder and File Explorer:** searched again, nothing found that says it. Windows' shell has separate calls for the visible columns ([`IColumnManager::SetColumns`](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-icolumnmanager-setcolumns)) and for the sort ([`IFolderView2::SetSortColumns`](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview2-setsortcolumns)), and neither page mentions the other. That proves nothing about Explorer.

**Misstatements**

- **For:** after the list goes back to "Name", "the arrow on 'Name'" says the order. In the app as built two titles have an arrow once "Size" is brought back. The title was no safe witness.
- **Against:** "There is no new widget, action or string", and an early return is all that GNOME needs. Without the mend of the arrow its design would have had the header say something false. Neither brief ran the app.
- **The motion:** "up to eight orders". There are nine. Both briefs corrected it.

**Not checked:** KDE's change, which is read and not compiled; a screen reader; anything on macOS or Windows.

## What the losing side got right

- **The header is silent, and it is what one sees without opening anything.** Whoever comes back an hour later sees rows in no evident order and no arrow, and has to think of a menu two steps away. This is the first thing to look at if the ruling goes badly.
- **A list that jumps explains itself**, at that moment and under the hand that did it. An order that has lost its title is met later.
- **For somebody who cannot see the menu it may be worse still:** GTK 4.24.1 gives menu items no name (`0056` Deferred 4), so a screen reader may say nothing of the order.
- **A field that is ignored is worse than none,** for the printed plan then says what is not so. The function, and the test with the other value, are that brief's.
- **It is a third behaviour**, that neither Files nor Dolphin has: an item that is there only while it is in force.

## Consequences for other areas

- **`0043`:** the last paragraph of section 5 no longer holds; "no list is sorted by a column that is hidden" is not promised any more. Amendments 7 and 16 are true of `ShownColumns` alone. An amendment there points here.
- **`0056` section 2:** GNOME's, macOS' and Windows' rows are replaced by section 1. In "Why", "KDE sorts by hidden columns and the others do not" is overtaken. An amendment there points here.
- **One small package, before M8.Mac-b and M8.Win-c:** the type, the four rules, `plans/`, both realisers, the tests, `verify`. **The mend of the arrow can go ahead of it by itself**, since it is a fault today.
- **M8.Mac-b, M8.Win-c:** the two calls, the pair of tests, and Deferred 1.
- **`docs/research/gnome.md`** should be given the finding about `sort_by_column` and the old title's arrow.
- **Any menu that marks an order**, in any later list, has an item for the direction as well as for the column. Without it this ruling's reason fails.

## Deferred / open

1. **What Finder and File Explorer do.** *Settled by* M8.Mac-b and M8.Win-c, each before it builds its list: sort by size, put "Size" away, look at the order and at the menu for sorting. Only if the platform's own app sorts anew does its row become `ShownColumns`, by an amendment here. Until then: section 1.
2. **What Orca says of a list whose sorted column is put away.** *Settled by* `0056` Deferred 4, whose session should try this too.
3. **`ShownColumns` with a `default_sort` by a column that is not there at first:** the list begins sorted by it, unexplained, and is sorted anew at the first change of any column. With the two other values this cannot come about. *Settled by* the first app that overrides to `ShownColumns` and declares such a default; its mend is to ask `sort_instead` when the list begins as well.

## Revisit if

- Somebody reports a list whose order they could not explain. Then first look for something in the window that says it, before the order is thrown away again.
- The "Sort" submenu goes from GNOME's primary menu, or loses its items for the direction.
- Files changes what it does here, or GTK puts a sign of the order somewhere other than on a title.
- Deferred 1 finds that Finder or Explorer sorts anew.
- Orca says nothing of the marked items and GTK does not mend it.

## Amendments

### 2027-01-01: by M3.AJ, which built it

How it looks is in `docs/milestones/m3/{gnome,kde}.md`, "An order whose column is put away". 1 departs in the letter, and the others fill gaps.

1. **Section 3, the four texts, departs in the letter: each rule says it in one sentence.** The texts there have two or three, and a rule has to be one sentence of fewer than 200 bytes, because `cargo xtask plan --explain` shows it to somebody who asks why (`every_row_says_what_it_does_in_one_sentence`, in all four idiom crates).
   GNOME, macOS and Windows: "What a click on a column's title does, a menu does too, for the columns that are there and the one that the list is sorted by, whose order stays when it is put away.", each with its own words for the title and the menu.
   KDE: "…for every column, whether it is there or not, so the order stays when its column is put away; on a toolbar a click opens the same menu." The last part is 0056 amendment 13's, and that the menu says which it is went for want of room.
   What Files does, what Dolphin does, and that nobody has seen Finder or File Explorer do it, is in the *source* of each rule, which the plan prints beside it.
   *2027-01-01 (third reading):* **confirmed.** The test that allows one sentence of fewer than 200 bytes was there before the ruling, and what the rules do is as ruled. What was taken out of the texts stands in the source that each rule cites, but for KDE's "the menu says which it is", which went for want of room.
   *2027-01-01 (third reading, for KDE):* there is room for it, and it was the reason: an order that stays is no riddle because the menu says which it is. The rule says now: "Like a click on the header, the View menu sorts by every column, there or not, and it marks the one in force, so the order can stay when its column is put away; on a toolbar a click opens this menu." So KDE's text departs from section 3 in its words alone.
2. **Section 2, `offers`, is asked about a list and not about a window.** Without a list no command that sorts can be used, also with `EverySortable`, for which `offers` says yes to everything (0056 section 1 and amendment 12).
3. **Section 5, the pair of tests.** A second test on GNOME held for `ShownColumns` alone and did not say so: that no list *begins* sorted by a column that somebody has put away for good. It goes over all three values now. With the two that keep an order such a list begins in its declared order, and the menu says which.
   On GNOME "which commands are enabled" is asked of `GnomeListColumns::can_be_sorted_by`, which is all that the commands ask. That the `GAction`s follow it is seen in `verify`, and so with GNOME's own value alone.
4. **Section 5, `verify gnome`,** has one step more: sorted by another column, "Size" has gone from the menu. It leaves the list with the last name first, so that `found_again` still finds another order than the one that was left.

**To Deferred 2,** what the accessibility tree has: no title says that the list is sorted by it, on GNOME or on KDE, so nothing is lost with the title that a screen reader had before. The menu says it: on KDE "Size" and "Largest First" are `checked`; on GNOME the items are `checked` too, and have keys and no name. Nobody has listened to either.
