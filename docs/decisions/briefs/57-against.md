# Motion 57, against: measure the names, as Ark does, at the moments when a person changes the rows

**Summary.** The proposition reserves room for sixteen characters below the deepest open folder, wherever that folder is; so it still cuts the names that somebody went down there to read, and charges every row for a branch that may be out of sight. The name's column should instead be as wide as the names that are there, measured in Ark's way by Qt's own function, when a person opens, closes, searches or sorts, and not while they scroll; and the arrow keys should bring the *name* into view. I accept the proposition's unit for KDE's other columns and for the panel, and ask that its clause about "any platform" be left out of this ruling.

## What the proposition gets right

- A list that scrolls sideways is better than three icons without a name. Dolphin does the latter (`kde-idiom-rules.md`, "Run on 2026-12-27"), and it is no model here.
- `WidestOfFormat` and `Characters(n)` for size, date, share and the panel. `0043`'s reason holds on KDE: a date has a widest text, and pixels are wrong in every other font. Those columns need no look at the rows.
- Columns must hold still during a scroll. I keep that as a condition, with one exception that I name below.
- It is cheaper: it never measures a name.

What is wrong is the formula for **one** column. A name has no widest text. `0043` had to pick a number for it because GTK's alternative moved during a scroll. On KDE that reason is gone: the motion's own appendix found that Ark's column "kept its width through the wheel, End, Page Up and typing a name", and says that the objection is to (a) as written "and not to what Ark does". So the choice is no longer between (b) and a moving column.

## The alternative: `Contents`, measured on an act

```rust
// diogenes-plan/src/kde.rs
pub enum KdeColumnWidth {
    /// As wide as the names that are there, with icon and indentation, and at least what the
    /// others leave. Where that does not fit, the list scrolls sideways.
    /// Measured when somebody changes which rows there are, and not by scrolling.
    Contents {
        /// How many rows are looked at, beginning with those in view.
        /// `QHeaderView::setResizeContentsPrecision`. Ark has Qt's 1000.
        rows_looked_at: u32,
        /// No row in view is left with fewer than this once scrolling has come to rest.
        least_characters: u32,
    },
    /// The widest text that the column's format ordinarily writes, or the title (0043).
    WidestOfFormat,
    /// About this many characters, for values without a widest one.
    Characters(u32),
}

/// What the arrow keys bring into view, beside the row.
pub enum KdeKeysReveal { /** Qt's own */ StartOfColumn, /** the text itself */ Name }
```

```rust
// diogenes-realise-kde/src/collection/columns.rs
enum KdeRowsChangedBy { Opening, Closing, SearchSettled, Sorting, ListingEnded, FontChanged }

fn measure_names(&self, ui: KdeUiThread, by: KdeRowsChangedBy) -> Result<(), KdeQtObjectGone> {
    let names = self.view.size_hint_for_column(ui, NAME)?;      // indentation is in it
    let wanted = names.max(self.left_by_the_others(ui)?);
    // Opening one folder takes no room from names that had it.
    let width = match by { Opening => wanted.max(self.width_of(ui, NAME)?), _ => wanted };
    self.set_width(ui, NAME, width)
}
```

1. **Why this needs no new mechanism.** `QTreeView::sizeHintForColumn` already honours the precision, and `widthHintForIndex` adds the indentation ([qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2947)). The binding has it (`QTreeView_SizeHintForColumn`). The mode stays `Interactive`, so an edge can still be dragged; that is where we do better than Ark, whose `ResizeToContents` forbids it.
2. **The exception for scrolling.** A search that opens everything can put a deep branch beyond the thousand rows. If scrolling comes to *rest* on rows that would have fewer than `least_characters`, the column grows once. It never moves during the scroll, and never for a name that is merely long. This uses the proposition's sixteen where a floor belongs: for rows that are in view.
3. **Keys.** After an arrow key, scroll sideways so that `visualRect(current name)`, which leaves the indentation out, is in view. Not after a click: the row must not move under the pointer.
4. **"Type" on request on KDE.** Ark has no such column ([its list of titles](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp) has none), and `0043` hides it on GNOME because the icon and the ending say it. It gives back 150 pixels, about seven levels. This is an addition; the alternative stands without it. The panel stays, as in Ark.

## Where the proposition goes wrong

I ran both formulas in a **replica, not our app**: PyQt6 6.12.0, offscreen, Fusion, DejaVu Sans 10, icons of 16, indentation of 20, a viewport of 616, size and date at 100 and 150 pixels, no "Type". The proposition's least width was taken as 16 × `averageCharWidth()` + 26 for the icon and its margins + 20 for each level.

### 1. KDE: the Java project of the motion, with ordinary Java names

`project/src/test/java/org/example/inventory/service/internal/` with four files: `InventoryReservationServiceTest.java`, `…Replenishment…`, `…Reconciliation…`, `…Valuation…`.

| | Name's width | What the four rows say |
|---|---|---|
| Proposition | 366 (its floor is 338, and what is left is a little more) | `Inventory…Test.java`, **four times the same** |
| Alternative | 493 | all four names, whole; the date is partly scrolled off |

The person went ten levels down to pick one of these files for "Extract". Under the proposition they cannot tell which is which, **there is no scroll bar** in this window, because everything "fits", and no key widens the column. (With "Type" shown, as today, there is a scroll bar, but the column falls to its floor of 338 and the names are cut shorter still; scrolling does not uncut them.) That is W2 again: before, no name; now, four equal ones. Ark, beside it on the same desktop, shows all four. `kde.column.identifying-takes-the-rest` says that this column is there because it "says which row this is"; here it does not.

`0043` accepted that "no number can promise that two names differ". It had no better source of a width. On KDE we do: the names.

### 2. KDE: one deep branch, far below

An archive with `docs/` (5000 pages) and, after it, `zz-vendor/` that goes 30 levels down. A search opens everything, or somebody opened that branch earlier.

| Looking at the first pages of `docs/` | Name's width | Size and date |
|---|---|---|
| Proposition | **758** in a viewport of 616 | beyond the edge, for 5000 rows with short names at level 2 |
| Alternative | 352, what the others leave | in view |

Nothing on the screen explains the empty 400 pixels. The motion names this as (b)'s strongest objection, and the proposition has no answer to it. Counting only levels *in view* would answer it by moving during a scroll. With the alternative, going down to `zz-vendor` makes the column grow once, to 676, when the scroll rests: a cost, paid by whoever goes there.

This is not removed in every case. If the deep branch lies within the thousand rows, the alternative widens the column too, as Ark does.

### 3. KDE: moving by keys, some thirty levels down

Neither the proposition nor Ark handles this, and the motion lists it as something to be decided. `scrollTo` goes to the beginning of a column that is wider than the viewport. In the replica, a chain of 40 folders and a file, Down from top to bottom:

| | Rows whose name was not whole in view, of 41 |
|---|---|
| Qt's own | 16 |
| with point 3 | **0**, and 0 with the layout from right to left |

A floor that grows with the depth makes the column wider than the window *by design*, and so walks into this. A proposition that relies on sideways scrolling has to say how somebody without a pointer gets there.

## The questions of the motion

1. **Which option:** Ark's form of (a), with "Type" on request.
2. **Unit:** `WidestOfFormat` and `Characters` for the rest, in KDE's own enum. `GnomeColumnWidth` has no `Contents` and should not get one, so the types are not shared; `widest_samples` can be done alike. The panel's first width in characters.
3. **macOS and Windows: not now.** The proposition's last clause would rewrite two plans whose screens nobody has seen, on evidence from KDE. The direction is probably right for Windows: its text size goes to 225 % independently of the display's scale, and Microsoft says "Don't specify absolute sizes for your controls" ([text scaling](https://learn.microsoft.com/windows/apps/develop/input/text-scaling)). But Windows shows one folder at a time and has no depth, and for macOS nothing was looked up. Record both as questions for M8. Four peers are not served by a rule that was tested on one.
4. **`0056`: a conflict, whichever side wins.** Section 4 keeps widths "from the first drag of an edge on, for *every* column", and `share_out` then stops. So whoever nudges "Size" by five pixels freezes the *name* as well, in every later tab, and deep names are gone again until "Reset Columns". The proposition's "never narrower" and its "what a person has dragged stays theirs" contradict each other there. I propose an amendment: a drag makes *that* column the person's. `KeptColumn::width` is already an `Option` for each column. The name then stops taking the rest, so no edge moves under the pointer, but goes on being measured on an act. A name that was itself dragged stands until the reset. Kept widths stay in pixels: a hand gave them.
5. **How deep:** no limit of ours. `QHeaderView`'s largest section is 1,048,575 pixels ([qheaderview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview.cpp#L61)), some 50,000 levels of 20. With 1000 levels open both designs have a column of about 20,000 pixels, and only point 3 makes it usable.
6. **Rules:** `identifying-takes-the-rest` becomes "is as wide as the names in it, and takes what is left"; source: Ark, `archiveview.cpp`, seen running. `width-by-value` cites `0043`, and loses the sentence that Ark's way "would have to look at every row", which is false.
7. **Cost:** with 100,000 rows open in the replica one measurement took about 6 ms, at the top and in the middle, since it is bounded by 1000 rows. To be measured again with our model and delegate. It must run once after a search has settled and not for each folder that is opened.

## The best objections to this side

- **A long name beyond the thousandth row is cut,** as in Ark. True. It still has sixteen characters and its ending, which is all that the proposition gives to *every* name.
- **The width depends on where one was when one opened a folder.** True, and the proposition's does not. The change always follows something that the person just did, and opening never makes the column narrower. Ark's users see it grow by 20 with each level today.
- **One very long name makes the column wide.** Also true, and in Ark too. The person can drag the edge, which in Ark they cannot.
- **"Then the date is a scroll away."** For the deep rows, yes. `0043` ruled on that trade: "The name is worth more than the minutes."

The motion asks more reason of "a shape that no app has". The proposition's floor is in neither Ark nor Dolphin, and its result is worse than Ark's in the case that raised the motion. The alternative's base is what Ark does, and each of its departures (the edge can be dragged, keys reach the name, no row is left without one) mends something that was seen or read to be missing there.

## Not checked

Our app, Breeze, a real KWin session, a screen reader. The growth when scrolling rests was not built; only the widths at both places were measured. The replica had no panel. Script and pictures: `/tmp/claude-0/s/696068242576/scratchpad/litigation/57against/` (`exp.py`, `java-straw.png`, `java-mine.png`), not kept.
