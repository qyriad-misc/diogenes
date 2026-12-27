# Motion 59, brief for: each platform's plan says what becomes of the order, and every realiser does what the plan says

**Summary.** `0056` section 2 should stand: on KDE the order outlives its column, and on GNOME, macOS and Windows the list goes back to its default order. The new fact about Files is real and counts against GNOME's row, but the run also showed Files in a state where neither its header nor its menu says what the order is, which is the state GNOME's rule exists to prevent. What needs mending is that KDE's realiser never reads the field that carries the ruling, that no rule says what becomes of the sort, and that GNOME's departure from Files is written down nowhere.

## The proposition, and what I changed in it

> What a list is sorted by once its column is put away is each platform's, in its plan, as `sort_offer`, with a `Because` that says so. GNOME, macOS and Windows: `ShownColumns`. KDE: `EverySortable`. **What the two values mean is one pure function beside the type, and every realiser calls it.** GNOME's rule names its departure from Files. The rows of macOS and Windows are provisional until Finder and Explorer have been looked at.

| Changed | Why |
|---|---|
| The meaning becomes a function in `diogenes-plan` | Today it is a doc comment, implemented once and ignored once. M8 would write it twice more. This gives what option (c) is good for, one implementation, without telling the store about columns |
| macOS and Windows are called provisional | Nobody knows what Finder or Explorer does here. I searched again and found nothing from Apple or Microsoft that says |

## The design

```rust
// crates/diogenes-plan/src/columns.rs
impl PlannedSortOffer {
    /// Whether a command may sort by the column.
    pub fn offers(self, column: ColumnId, there: &[ColumnThere]) -> bool {
        match self {
            Self::ShownColumns => there.iter().any(|there| there.column == column && there.is_there),
            Self::EverySortable => true,
        }
    }

    /// What the list is to be sorted by instead, now that its columns are these. `None`: the order stays.
    pub fn sort_instead(
        self,
        sorted_by: ColumnId,
        there: &[ColumnThere],
        default_sort: (ColumnId, SortDirection),
        identifying: ColumnId,
    ) -> Option<(ColumnId, SortDirection)> {
        if self.offers(sorted_by, there) {
            return None;
        }
        Some(if self.offers(default_sort.0, there) { default_sort } else { (identifying, SortDirection::Ascending) })
    }
}
```

I compiled this outside the repository with stand-in types. It gives the ruled answer in five cases: the default; a default by another column; a default by the column that has gone; a column that is still there; and `EverySortable`. It returns a pair and not a `SortSpec`, which is the store's type.

- **GNOME:** `can_be_sorted_by` and `sort_by_what_is_there` (`arrangement.rs`) call it. Nothing changes on the screen.
- **KDE:** two places read the field. `KdeCollectionAdapter`'s `change_columns`, through which both `put_column` and `begin_with_columns` go, asks `sort_instead` after the change and dispatches `Intent::SortRequested` if there is an answer. `KdeColumnActions::show` enables a `SortBy` by `offers`; today it enables all of them whenever there is a list. With KDE's plan neither does anything new.
- **The rules say it.** The first sentence of each is there today; the second is new:

```rust
// gnome.collection.sort-by-command
"What a click on a column's title does, a menu does too, for the columns that are there. \
 A list whose sorted column is put away goes back to its default order, because the titles are where one sees the order. \
 Files keeps the order, and can then be in one that neither its titles nor its menu names."
// source, added: docs/research/gnome.md section 22, seen running, Files 51.1

// kde.collection.sort-by-command
"What a click on the header does, the View menu does too, for every column, whether it is there or not. \
 The order stays when its column is put away, and the menu says which it is."
// source, added: docs/research/kde-idiom-rules.md, "Run on 2026-12-27", Dolphin 26.12.0
```

**Which test breaks if a realiser ignores the field.** One in `crates/diogenes-realise-kde/tests/collection.rs` that builds the list with `sort_offer: ShownColumns`, sorts by size, puts "Size" away and expects the default. It fails today. Its twin on GNOME sets `EverySortable` and expects the order to stay. **Each realiser is tested with the value its own plan does not have**, since only that tells reading the field from happening to agree with it. M8's two realisers owe the same test.

## Worked example 1: the largest files, then room for the names

Somebody opens `photos.zip`, sorts by "Size", largest first, sees what they wanted, and puts "Size" away.

| | What happens | What says the order afterwards |
|---|---|---|
| **GNOME** | the list goes to Name, ascending | the arrow on "Name"; "Name" and "Ascending" marked under "Sort", where "Size" is no longer listed |
| **KDE** | nothing moves | no arrow; View > Sort By has "Size" and "Largest First" marked, as in Dolphin |
| **macOS**, planned | as GNOME | the indicator on "Name"; "Size" greyed in "Sort By" |
| **Windows**, planned | as GNOME | the arrow on "Name"; "Size" greyed in "Sort" |

Bringing "Size" back does not bring its order back where the list was sorted anew (`0043` amendment 7). One click on its title does.

## Worked example 2: a caller who knows better

Another app on this library wants its GNOME list to keep its order, as Files does. It overrides the rule table's `sorting.offer` with `EverySortable`. The realiser obeys: the order stays and all sort commands are enabled, so the menu lists and marks the hidden column. The mirror image, `ShownColumns` on KDE, **does nothing today and says nothing**. "Expose real choices" asks that such rules can be overridden, and a field that is silently ignored is worse than none, because the plan's printed outline then states something false. After this ruling:

| | Overridden to | After "Size" is put away |
|---|---|---|
| **GNOME** | `EverySortable` | the order stays; the menu has "Size", marked |
| **KDE** | `ShownColumns` | the list goes to Name, A-Z; "Size" is greyed in "Sort By" |
| **macOS, Windows** | `EverySortable` | the order stays; "Size" stays enabled and marked |

## Why

**1. An order is a claim about every row, and the claim needs a place where it is read.** Where that is differs by platform, so the answer does too. This is the project's own division: the definition says that a list can be sorted, and the adapter owns the idiom.

**2. The two surprises are not equal.** A list that goes back to its default order does so under the hand that caused it, at that moment, with an arrow that says what it is now. An order that nothing on the screen names is met later, perhaps by somebody who has forgotten the cause.

**3. Files is evidence for the danger as well as for the behaviour.** Sorted smallest first, with "Size" hidden, it has no arrow and no marked item (`gnome.md` section 22; captures `files-sorted-column-hidden.png` and `files-sorted-column-hidden-menu.png`). The source shows how the order survives: `apply_columns_settings` only calls `gtk_column_view_column_set_visible` ([nautilus-list-view.c, 230](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-list-view.c#L230)), and in GTK that function does not touch the sorter ([gtkcolumnviewcolumn.c, 835](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c#L835)). So the order survives because nothing takes it away. Whether anybody wanted that, the source does not say.

**4. On KDE the order staying is part of a whole.** Dolphin's menu lists every role, marks the one in force and words the direction by it. All of that was seen running, and ours has the same parts. A Dolphin user who puts "Size" away knows where the answer is.

## What it costs

- **GNOME departs from the platform's own file manager.** Somebody who hides the sorted column in Files and then in ours will see a difference. By `VISION.md`'s test that is a real mark against us. It is worth paying because what we depart from can leave a list unexplained, and because the way back is short. It has to stand in the `Because`, so that the next reader finds a decision and not an oversight.
- **The person loses an order they had asked for.** Somebody at 360 pixels who wants "largest first" *and* the room of that column cannot have both on GNOME. That is the best case for the other side.
- **Two desktops, two behaviours**, to be explained and tested twice.
- **Work:** one function, two call sites on KDE, two tests, four sentences. No plan changes its shape.

## Objections

**"Our GNOME menu is not Files'. It has a direction of its own, so with `EverySortable` it would always name the order."** True, and the strongest point for option (b): the fault I hold against Files would not be ours. But the price is the menu. Our definition has nine sortable columns (`plans/gnome/outline.txt`, lines 27–35), so "Sort" would go from five items at the start to eleven, for everybody and always. GNOME's guideline says that "submenus should contain between three and six items" ([menus](https://developer.gnome.org/hig/patterns/controls/menus.html)). Today only a person who asks for more columns gets a longer one. Keeping the order while still hiding the item would bring Files' fault back: nothing marked, no arrow. And the header, which is what one sees without opening anything, would be silent either way.

**"KDE's header is just as silent."** It is, and our menu bar is hidden at first there (`plans/kde/outline.txt:67`), so I do not claim that KDE's answer can be seen at a glance. What decides KDE is that its menu names every order whatever is shown, that its idiom has no limit of six that this breaks, and that the owner names Dolphin as a model for it (`0019` D6). GNOME has the first of these only by giving up the second.

**"Then put it in the store, once."** The store does not know which columns are there, and `0056` and `0025` item 4.4 keep it so. The function above is the one implementation, on the side that knows.

**"This was ruled already; why litigate?"** The ruling did not know what Files does, and its reason for GNOME, that nothing would say the order, is weaker since "Sort" exists. It should stand on the reasons above: the header, the length of the menu, and which surprise is worse.

## What the ruling should say

1. **Files does not change GNOME's row.** (a), with the sentence above in the `Because`.
2. **Every realiser reads `sort_offer` through `offers` and `sort_instead`,** and has the test with the value that its own plan does not have.
3. **macOS and Windows stay `ShownColumns` for now.** M8.Mac-b and M8.Win-c sort by size, hide the column and look, in Finder and in Explorer. If the order stays there *and* a menu still names it, the row becomes `EverySortable`, by an amendment.
4. **Revisit GNOME** if the "Sort" submenu goes away or stops being limited by its length, if Files changes, or if somebody reports that their list jumped.

## Not verified

- **Finder and File Explorer:** not seen, and no page found.
- **Our own apps:** I ran neither. What I say of them is read from the plans and the source. What I say of Files and Dolphin comes from the runs recorded in `docs/research/`; I looked at two of their captures and read the cited lines of Files and GTK again.
- **The KDE change** is a sketch. That `change_columns` is a safe place to dispatch from is read, not tried: it must happen after the selection has been put back.
