# Brief 59, against: putting a column away must not re-sort the list

**Position.** Option (a) should lose its GNOME row, and with it the rows for macOS and Windows that were copied from the same reasoning: putting a column away is a statement about what is *shown*, and it should not discard the order somebody asked for. The right rule is neither (a) nor (b) but a third offer, `ShownColumnsAndTheOneInForce`: the order stays, and the Sort menu lists the columns that are there *plus the one the list is sorted by*, marked, so that the menu always says what the order is. This keeps the short menu that `0056` wanted, rules out the unexplained state that `0043` feared (and that Files really gets into), and does what both Linux file managers were seen to do with the order.

## What the proposition gets right

- **`sort_offer` belongs in the plan, for each platform.** I keep it. Option (c), a rule in the store, is wrong for the reason the motion gives: the store does not know which columns a view shows.
- **KDE's row is right**, and KDE's realiser ought to read the field.
- **An order that nothing explains is a real fault.** `0043` section 5 was right to rule it out with what it knew.
- **Listing every sortable column on GNOME is too much.** This is why I do not champion (b). It is worse than the motion says: the archiver has nine sortable columns (`plans/gnome/outline.txt:67-75`), so (b) gives *eleven* items, not "up to eight orders and two directions". GNOME's guideline: "submenus should contain between three and six items" ([menus](https://developer.gnome.org/hig/patterns/controls/menus.html)).

## This is a conflict with two rulings, on new facts

`0043` section 5 and the GNOME, macOS and Windows rows of `0056` section 2 say the opposite. I ask for an amendment to both, not for a silent departure. Two of the facts under them have changed:

1. **`0043`'s premise is gone.** Its reason, as the realiser still has it, is "since nothing would say any more by what it is" (`arrangement.rs:187`). GNOME had no Sort menu then. Since `0056` it has one, with the sorted column marked *and* the direction marked in words, as two radio groups.
2. **`0056` contrasted KDE with "the others"**: "Dolphin does … On the others the header is where one looks." Files has since been *run* (51.1, GTK 4.24.1; `docs/research/gnome.md` section 22): the order stays, and one can even sort by a column that is not there (`captures/files-sort-by-a-hidden-column.png`). On GNOME the contrast is false.

For Finder and File Explorer nobody knows. I looked too and found no Microsoft page that says it. So of the four platforms' file managers, two have been seen to keep the order and none has been seen to drop it.

I do not rest on imitation. Our GNOME app rightly departs from Files where Files is faulty: `0010` amendment 7 does so on scrolling, with an upstream bug to cite. The question is which part of Files is the fault here.

## Which part of Files is the fault

The run separates two things that the proposition treats as one:

| | Files | Cause |
|---|---|---|
| The order survives the hiding | yes | – |
| The menu can fail to say what the order is | yes, when smallest first | its "Size" item means *largest first* only, and there is no item for the other way |

`gnome.md` says of the second: "That has nothing to do with the hiding: with the column shown and sorted smallest first, none is chosen either."

So the state `0043` wanted to exclude comes from a menu that cannot express a direction. **Our menu can.** It has "Ascending" and "Descending" as items of their own. We need not throw the order away to avoid a fault that our menu does not have. What is missing in ours is only the *column's* item, and it is missing because `ShownColumns` hides it. The proposition removes the explanation and then removes the order for want of an explanation.

## The alternative

### The plan

```rust
// crates/diogenes-plan/src/columns.rs
pub enum PlannedSortOffer {
    /// Those that are there, and the one that the list is sorted by, there or not. The sort stays if its column is put
    /// away, and the menu says by which it is. Once the list is sorted by another, that one is offered no longer.
    ShownColumnsAndTheOneInForce,   // GNOME, macOS, Windows
    /// Every sortable one. The menu says by which it is. The sort stays if its column is put away.
    EverySortable,                  // KDE
    /// Only those that are there. If the one that the list is sorted by is put away, the list is sorted anew. (As today.)
    ShownColumns,                   // no platform's default; for an app that overrides the rule
}

impl PlannedSortOffer {
    /// Whether a command may sort by `column`.
    pub fn offers(self, column: ColumnId, is_there: bool, in_force: Option<ColumnId>) -> bool {
        match self {
            Self::ShownColumnsAndTheOneInForce => is_there || in_force == Some(column),
            Self::EverySortable => true,
            Self::ShownColumns => is_there,
        }
    }

    /// Whether the list stays sorted by a column that is put away.
    pub fn keeps_the_order(self) -> bool {
        !matches!(self, Self::ShownColumns)
    }
}
```

`ShownColumns` stays because idiom rules "must be overridable by a caller who knows better" (`CLAUDE.md`). Both questions are answered by pure functions in the shared crate, tested without a toolkit, and every realiser calls them.

### GNOME's realiser

```rust
// collection/arrangement.rs
pub fn can_be_sorted_by(&self, column: ColumnId) -> bool {
    self.offer.offers(column, self.is_there(column), self.sorted_by())
}

fn sort_by_what_is_there(&self) {
    if self.offer.keeps_the_order() { return; }
    /* as today */
}
```

`sorted_by()` is the `sort_requested` lookup that `sort_by_what_is_there` already makes. `GnomeColumnCommands::show` already sets each action's enabled state from `can_be_sorted_by`, and its state from the store. The items already have `when_disabled: Hidden`. So the item of a hidden "Size" stays, marked, while the list is sorted by it, and goes once another is chosen. There is no new widget, action or string.

### The rule's words

> `gnome.collection.sort-by-command`: "What a click on a column's title does, a menu does too, for the columns that are there and for the one that the list is sorted by. Putting a column away does not change the order." Source: Files 51.1, run on 2026-12-27, `gnome.md` section 22, with one departure: Files lists every order; we list fewer, and always mark the one in force.

macOS and Windows get the same first sentence for their menus. There the items of absent columns are greyed (`0056`), so the only difference is that the one in force is *not* greyed.

### The menu's length

With the archiver's three columns on GNOME, sorted by "Size", which is then put away:

| | Items in "Sort" | Marked | Order |
|---|---|---|---|
| (a) | Name, Modified; Ascending, Descending | Name, Ascending | **changed** |
| (b) | all nine; Ascending, Descending | Size, Descending | kept |
| Mine | Name, Size, Modified; Ascending, Descending | Size, Descending | kept |

The menu is exactly what it was before the hiding. In general, putting the sorted column away never lengthens it.

### Which test breaks

- The three-variant table of `offers` and `keeps_the_order`, in `diogenes-plan`.
- In each realiser, **one test with the plan's offer set to `ShownColumns` and one with its platform's default**: sort by size, put it away, assert the order and which commands are enabled. KDE's first test fails today, since `sort_offer` is read nowhere in `crates/diogenes-realise-kde/src`. M8's realisers copy the pair.
- GNOME's `a_list_goes_back_to_its_own_order_if_the_column_it_is_sorted_by_is_put_away` becomes the `ShownColumns` one.

## Where the proposition goes wrong

### 1. GNOME: largest first, in a narrow window

Somebody opens a backup of 100,000 entries to see what makes it large, and sorts by size, largest first. The names are long and the window is narrow, so they put "Size" away to give the name its room. `0043` section 5 offers the header's menu for exactly that: "whoever finds the list too wide can put a column away".

*Proposition:* the list becomes A to Z. The largest files, the only reason they were looking, are scattered over 100,000 rows. If nothing was selected, the list also goes to its beginning, wherever it had been scrolled to (`0010` amendment 7: "a list that was scrolled, with nothing chosen, goes to its beginning too"). Switching "Size" back on does not help: "A column that is brought back does not take the sort back with it" (`0043` amendment 7).

*Mine:* the largest are still on top, with full names. The menu has "Size" and "Descending" marked. Bringing the column back restores the header's arrow, as was seen in Files.

### 2. GNOME: "Reset Columns" in the middle of a task

Somebody switches on "Packed Size", sorts by it, moves some columns about, dislikes the result and presses "Reset Columns".

*Proposition:* "Packed Size" is not there at first, so the reset also re-sorts the list (`0043` amendment 16 says so expressly). A button that says "columns" has discarded a sort, behind a dialog that covers part of the list.

*Mine:* the columns are as planned and the order is untouched. `0056` itself says these are different kinds of thing: "Columns say what somebody wants to know of files; a sort is a question put to this archive." The proposition lets an edit of the first erase the second.

### 3. macOS and Windows: a loss on no evidence

The same steps in the planned AppKit table and Windows list give the same loss, and here nobody has seen the platform do it. If Finder or Explorer keeps the order, M8 will have built a resetting path in two realisers in order to be *less* native. If M8 builds mine and one of them turns out to reset, the mend is one value in that platform's rules, since the variant exists. Where nothing is known, the default should be the one that destroys nothing.

### A fault that the proposition's mechanism brings along

By reading, not by running: a definition may declare a `default_sort` by a column that is not shown at first. `check_collection` only asks that the column exist. On GNOME such a list starts sorted by it, with *no* item marked, since its item is hidden. Then the first change to any *other* column makes `sort_by_what_is_there` run, find neither the sort's nor the default's column, and re-sort by name. The archiver is not affected, since its default is the name, but M8 "builds two more lists on whatever holds". Under my offer this cannot arise: the item is there and marked, and no change of columns re-sorts.

## "Which surprise is worse?"

The motion says that whoever puts "Size" away while sorted by it "has just seen both". Then they know the order, and the hiding is no reason to think they want another. If they wanted another, one click on any title gives it.

The two errors are not alike:

- **We keep an order they no longer want.** Nothing is lost. One click ends it, and one menu explains it.
- **We drop an order they did want.** The place in the list is gone, and re-showing the column does not bring the order back. They have to show the column, sort by it, and then *cannot put it away again*, since that re-sorts. Under the proposition, "largest first, without the size column" **cannot be had on GNOME at all**, though both Files and our own KDE app allow it.

## Objections, answered

- **"On GNOME the header is where one looks."** Then its missing arrow is a prompt to look in the menu, which answers. I concede this costs two steps where an arrow costs none, and that somebody returning an hour later may wonder. They can find out; an order that was discarded cannot be found out.
- **"A menu item that comes and goes."** On GNOME the items already come and go with the columns. The one oddity: after choosing "Name", the item of the hidden "Size" goes, and to sort by it again one shows it. That is today's rule for every hidden column.
- **"A screen reader."** GTK 4.24.1 gives menu items a role and state but no name (`0056`, "What was checked"), so the explanation may not be heard there. That weakness is of the whole Sort menu, and `0056` has it as Deferred 4. It is a true cost of leaning on the menu.
- **"Why not leave it as built?"** The cost is one enum variant, two small functions, an early return, a sentence in each of three rules, and the KDE mend that (a) needs anyway. After M8 it is two more realisers.

## Asked of the ruling

1. **GNOME's row changes**, to neither (a) nor (b), but to `ShownColumnsAndTheOneInForce`.
2. The rule's text names the one departure from Files: fewer orders listed, and the one in force always marked.
3. All realisers use `offers` and `keeps_the_order`, with the pair of tests above.
4. macOS and Windows get the same value now. M8.Mac-b and M8.Win-c look at Finder and Explorer *before* they realise it, and change the value if what they see says so.
5. `0043` section 5 (with amendments 7 and 16) and the table of `0056` section 2 are amended accordingly.

## Not checked

I ran nothing. The behaviour of our app is from its source, plans and tests; that of Files and Dolphin from the project's runs, with `nautilus-list-view.c` 51.2 and `gtkcolumnview.c` 4.24.1 re-read ([Files](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-list-view.c#L221), [GTK](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnview.c#L1733)): Files hides with `set_visible`, and GTK's sorter drops a column in `gtk_column_view_remove_column`. The sketches were not compiled. Finder and File Explorer remain unseen.
