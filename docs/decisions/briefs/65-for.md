# Motion 65, brief FOR option (a), sharpened

**Summary.** Where a record hands a realiser a number, the number goes. Where `0064` says "never" or "everything" about something nobody has looked at, `0064` says less.
Two of the six points need no exception at all once looked at: the fallback can be made a finding of `plan --check`, and the least height of 1 can be −1.
The one real exception, column widths on macOS and Windows, covers numbers that no code executes today, and I give it an end.

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| 1. "reported, and as wide as its title" | the same, **and a conformance property refuses such a plan** | today it is reported to a log, while the app runs. The person who can mend it is whoever changed the rule |
| 2. an exception "until M8 has looked" | an exception that **ends with** M8.Mac-b and M8.Win-c: neither package is done while a text's width is in points or effective pixels | `0062` only says what to try *if* dates are cut. An "until" without a consequence is how an estimate becomes permanent |
| 3. `rows_looked_at` goes | unchanged | measured below |
| 4. the documentation says less | unchanged | |
| 5. M3.AM classifies the rest | unchanged, but three rows are answered here | they need no second question |
| 6. a crate "that has an item of code" needs a list | unchanged | decidable from `syn::File::items` |

## The design

```rust
// diogenes-ui-model/src/collection.rs
impl CellValueType {
    /// Whether a format has a text that is as wide as any it ordinarily writes for such a value.
    /// `false`: a name, a kind and a count can always be longer, so no plan may ask for the widest.
    pub const fn has_a_widest_text(self) -> bool {
        match self {
            Self::ByteCount | Self::Timestamp | Self::Ratio | Self::Flag => true,
            Self::Text | Self::Kind | Self::Count => false,
        }
    }
}
```

```rust
// diogenes-plan/src/kde.rs
pub enum KdeColumnWidth {
    /// … (as 0062). How many rows are looked at is Qt's own number, those in view first:
    /// `QHeaderView::resizeContentsPrecision`, 1000 in Qt 6.12. It is a cost, and no part of what this promises.
    Contents { least_characters: u32 },
    WidestOfFormat,
    Characters(u32),
}
```

```rust
// diogenes-realise-gnome/src/collection/cell.rs: WITHOUT_A_WIDEST and the arm that used it are gone
GnomeColumnWidth::Characters(count) => (NO_REQUEST, characters(count), characters(count)),
// Not measured: no request, and one character at most. So the title decides.
GnomeColumnWidth::WidestOfFormat => (self.measured.get(), NO_REQUEST, 1),
```

- **Conformance**, the next free number, in the crates of GNOME and KDE (and of macOS and Windows when they get the variant): *no column asks for the widest text of a value that has none.*
  `cargo xtask plan` already runs `gnome_conformance(&resolution.plan, &ARCHIVER)` on the plan **with the app's overrides in it** (`xtask/src/plan/platforms.rs:105`), so it sees whatever rules an app brings.
- **A test in each realiser**: `widest_samples(value).is_some() == value.has_a_widest_text()`, for all seven. So the two lists cannot part.
- The message of `g_critical!` ends "… it is as wide as its title. Mend the rule and regenerate the plan."

**The words for `0064` section 2:** "The widths of columns on macOS and Windows are the one exception. They are estimates that no code executes yet. The exception ends with M8.Mac-b and M8.Win-c: whoever first shows the list replaces them by what holds there (`WidestOfFormat`, `Characters(n)`, or what AppKit does by itself), after looking. No other is added."
This goes one step past `0062`, whose question is only whether dates are whole. A number that holds at one text size is a result by `0064` section 1, so the look decides *which* relation, and not whether there is one.

The other amendments stand as the motion words them.

## Why, point by point

### 1. A number for a fault is worth nothing, and hides it

No rule table of ours can bring this case about: only the four values that have a widest text ask for it (`crates/diogenes-idiom-gnome/src/standard.rs:1582-1590`). It needs an app's own rule.

**What it looks like**, run on 2026-12-27 by a Python replica, not our app: GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome`, 3000 rows, window 700 wide. "Type" and "Comment" ask for `WidestOfFormat` and have none.

| | Text | Name | Type | Comment | at row 2000 |
|---|---|---|---|---|---|
| sixteen characters | 100 % | 374 | 144 | 144 | the same |
| | 150 % | 224 | 224 | 224 | the same |
| title | 100 % | 574 | 30 | 58 | the same |
| | 150 % | 532 | 44 | 86 | the same |

It holds still, keeps its "…", and every title is whole. The values are cut to "Fo…" and "Scann…". **That is ugly, and I say so.** But it is a real relation ("as wide as its header"), it is what `0062`'s own formula gives on KDE without samples (the header's `sectionSizeHint`), and a person can drag the edge.
Sixteen characters look right. A faulty plan that looks right is the one that ships.

`0062` section 2's other `Characters(16)`, from the *resolver*, stays: it is in a plan, where one can see it.

### 2. Changing macOS and Windows now would do what `0064` forbids

Option (b) looks like `0064` to the letter. It is not. `WidestOfFormat` is a relation and true unseen. But "Kind" and "Text" have no widest text, so (b) needs `Characters(n)` for them, and `n` is a choice. `0064` section 7: "**A choice that nobody can source is not filled in ahead of a screen.**" (b) would fill in at least two on each platform.

On macOS even the shape is unknown. `NSOutlineView.autoresizesOutlineColumn` is on by default and resizes the outline column as items are expanded ([Apple](https://developer.apple.com/documentation/appkit/nsoutlineview/autoresizesoutlinecolumn)). How that meets a column that takes the extra width is `0062`'s open question to M8.Mac-b.

And the exception costs nobody anything meanwhile: both realisers are 16 lines of documentation and a `#![cfg]`.

### 3. Which rows Qt looks at is a cost

Qt's documentation calls it a trade of accuracy against speed ([qheaderview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview.cpp#L1323)), and `sizeHintForColumn` reads it "To avoid this to take forever" ([qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2959)). Ark sets `ResizeToContents` and no precision ([archiveview.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/archiveview.cpp#L32)).

**Does a person see it?** Run today: PySide6 6.12.1, offscreen, a flat standard model of 100,000 rows, a view of 616, one long name in row 2500 and one of middling length in row 600. **Not our app.** What `sizeHintForColumn(0)` says, and how long it takes:

| Precision | at the top | with row 2500 in view | time |
|---|---|---|---|
| 200 | 85 | 457 | 2 ms |
| **1000** (what Qt has when nobody sets it) | 298 | 457 | 10 ms |
| −1, all rows | 457 | 457 | 610 ms |

So the honest answer is: yes, a little. At the top the number decides whether a longer name *out of sight* already counts. **Whatever is in view when it is measured is whole at every setting**, because Qt begins there.
And that difference is mostly covered by the rest of `0062`: the column is `max(asked, left)`, and `left` was 381 in its view of 616, more than the 298. Once scrolling rests, a row in view that needs more gets it, up to `least_characters`. *That* is the promise to a person, and it stays in the plan.

A field `rows_looked_at` would say that a designer chose 1000. Nobody did. `0062` itself gives as its whole reason "Qt's default, and so Ark's", and lets a stopwatch lower it. By `0064`'s order kind 2 comes first: the toolkit has it under a name. If the gate of 16 ms fails, a smaller number is kind 4, marked, and `plan --report` lists it.

### 4. "Everything has to fit" was never ruled

`0043`, ruling 5, says of the list that it must be *usable* at 360, and "no promise about the rest of the window"; it runs over by 37 pixels on purpose. A type's documentation that says otherwise will be believed by whoever writes the next realiser. The motion's words say what `FitsNarrowestScreen` really uses the number for.

### 5. Three rows of the table, answered

- **The least height of 1** (`job/window.rs:46`) needs neither a mark nor a wider check. libadwaita sets its 360×200 by an ordinary `gtk_widget_set_size_request` when the window is made ([adw-window.c](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-window.c#L344)), so −1 takes it away again. Run today on 1.10.0 with a header bar and one row: untouched, 200 high; with 1, **88**; with **−1, 88**. The check already allows −1, which also says what is meant: "as high as its content".
- **`MARK_SIZE` 16** is `gtk::IconSize::Normal` (`-gtk-icon-size: 16px`, [_common.scss](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss#L34)). Both measure 16 in the replica, at 100 % and at 150 %. In a box below the list, not in a cell: M3.AM looks at it there.
- **The 12 in `window.rs:528`** is `groups_px`. Two buttons on a page each stand by themselves. They are not "the lines of one row, a field and what it is about". Nothing moves.

**The ten seconds stay mechanism.** What goes wrong without them is that a hanging storage holds the process for ever. KDE's sentence is the plan's (`not_in_time`), and `{seconds}` is filled from the constant itself (`settings/storage.rs:205`). It reports how long was waited, as a job reports how many files it wrote. Telling a fact does not make it an idiom.

**One table, by M3.AM.** Whoever builds the check has every number in front of them anyway. The counts and `PATIENCE_MS` get marks too, though the check cannot see them: a mark is for the reader first.

### 6. An empty crate has no measures

A check that is red until M8 is a check that people learn to ignore. "No item, no list" is one condition on the parsed file, and the first `mod` in Mac-a or Win-a ends it. Printing the crate as empty keeps the gap in sight.

## Two examples from the archive manager

**A. Somebody wants "Type" to show whole words, and writes `WidestOfFormat` for `Kind`.**

| | As the records stand | As proposed |
|---|---|---|
| GNOME | builds; "Type" is sixteen characters wide; one line in the log | `cargo xtask plan` names the column and the value. Past that: as wide as "Type", and logged |
| KDE | the same, by `0062` section 3 | the same as GNOME; past that, `sectionSizeHint` |
| macOS, Windows | cannot be written: the width is a number | the same, until M8.Mac-b and Win-c bring the variant and the property with it |

**B. An archive of 100,000 entries with a long name in row 2500, and dates.**

- **KDE:** at first the name takes what the others leave. A folder is opened while row 2500 is in view: the column grows until that name is whole, and the list scrolls sideways. The date is as wide as its format's widest. No plan names a thousand, and an app loses nothing that it could have had a reason to set.
- **GNOME:** nothing depends on the rows. The name has at least sixteen characters and the date is `WidestOfFormat`. Unchanged.
- **macOS:** the plan says 180 points for the date, and "estimated". M8.Mac-b opens this archive in American English, sees what AppKit does with the outline column, and replaces the 180.
- **Windows:** 150 effective pixels, "Estimated for 9 pt Segoe UI". Microsoft asks for "default column widths appropriate for the longest data" ([List Views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views), written for Windows 7), which is a relation. M8.Win-c writes it, with larger text on the screen.

## The costs

- **Three records are amended days after they were made.** Leaving two texts that contradict each other, for two packages to build one each, costs more.
- **An exception to "never".** It is one, named, on two platforms, and it ends with two packages of the roadmap.
- **Under a faulty plan a column is nearly useless.** The property is there so that no person meets it.
- **Seven values are listed twice**, in the type and in the realiser. A test compares them.
- **Qt may change its default** and our column with it. Then Ark's changes too, which is what following the toolkit means; `0062`'s gate is a time and would still hold.

## The strongest objections

**"An app cannot choose the thousand any more; you say *expose real choices*."** What an app can want is how much of a name is safe, and that is `least_characters`. An app that wants all rows wants another promise ("never cut, whatever it costs"), which is a variant with a name and not a 1000 changed to −1.

**"`0062` admits its width *depends on which thousand rows were looked at*."** Yes, and the table above shows it. Having the number in the plan would not remove that. It would only make the plan say that it was meant.

**"(c)'s fifth kind changes nothing that is built."** It makes "what we do when we are wrong" a home for chosen numbers, right after `0064` closed the last one. Its only tenant would be a case that a check can rule out.

**"Give macOS and Windows `WidestOfFormat` now for dates and sizes, and leave the rest."** This is the best version of (b), and it is true unseen. But it puts two units into one table, half relation and half estimate, for a realiser that does not exist, and M8 has to open every row again anyway. If the judge wants it, nothing else here changes.

## Not verified

Our own app, in any of this. A drag or a screen reader over a column as wide as its title. `IconSize::Normal` inside a cell. Our model's time for 1000 rows (the 10 ms are of a standard model). The conformance property and the test are sketches and were not compiled. Nothing was run on macOS or Windows.
Scripts: `litigation/65for/{col,q,win}.py` in the session's scratch directory.
