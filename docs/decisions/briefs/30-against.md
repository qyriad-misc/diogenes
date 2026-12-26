# Motion 30, against: columns should be as wide as what they hold, and none should vanish

**Summary.** The name is unreadable at 460 pixels because the plan spends 400 of them on values that need about 210, so the fault is the widths; the proposition keeps the fault and hides its victims. I propose that a column's plan name a *way of measuring*, the widest value its format can write, in the user's font, and that the name's column have a least width in characters, below which the list scrolls sideways. In GTK 4.24 this gives the name 235 pixels at 460 and 135 at 360 with "Size" and "Modified" still there, no breakpoint, no new fact in the definition, and no movement while scrolling.

## What I measured

A throwaway list (`/tmp/claude-0/s/696068242576/scratchpad/litigation/30a/exp.py`; 3000 rows, GTK 4.24.1, libadwaita 1.10, `tools/headless-run --desktop gnome`). It is a replica of the column setups, neither our app nor Files. Rows are short ("5 bytes") except twenty in the middle ("999.9 MB"). The numbers are the header titles' widths, which leave out about 13 pixels of padding a column.

| Columns | Window | Name | Size | Modified | Sideways scroll |
|---|---|---|---|---|---|
| Fixed 150 and 250 (today) | 460 | **48** | 137 | 237 | 0 |
| | 360 | 35 | 137 | 237 | 87 |
| As wide as the cells (as Files) | 460 | 256 | 52 | 114 | 0 |
| **Widest of the format (mine)** | 460 | **235** | 72 | 115 | 0 |
| | 360 | **135** | 72 | 115 | 0 |
| **Mine, text at 200%** | 1000 | 590 | 143 | 229 | 0 |
| | 460 | 228 | 143 | 229 | 178 |

This also answers two of the motion's open questions.

- **Whose widths does Files use?** Those of its cells. It sets `expand` on the name and `resizable` on the others, and no width ([nautilus-list-view.c, `setup_view_columns`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-list-view.c)). GTK then takes the maximum over the header and the cells that exist ([gtkcolumnviewcolumn.c, `gtk_column_view_column_measure`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c)).
- **Does such a width move while one scrolls?** In the replica, yes. "Size" went 52 → 69 → 52 on the way past the large files. With dates written "Today" for some rows and in full for others, "Modified" went 53 → 114 → 53, and the name lost 78 pixels and got them back.

So copying Files exactly is not my alternative. A list of a hundred thousand entries should not twitch, and the guidelines ask that "widgets should not jump around or disappear without an animation" when a window is resized ([adaptive.rst](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/guidelines/adaptive.rst)).

## The alternative

### In the plan

```rust
/// How wide a column is until the user changes it.
pub enum GnomeColumnWidth {
    /// What the others leave, and never less than this many characters.
    /// Below that the list scrolls sideways.
    Expand { least_characters: u32 },
    /// The widest text the column's format can write, or its header if that is wider.
    /// Only for values whose format is bounded.
    WidestOfFormat,
    /// For values without a bound: a description, a count, any text. Longer ones end in "…".
    Characters(u32),
}
```

`Fixed(u32)` goes: no value we show has a width in pixels that is right in every font. The rule table stays a table, and stays overridable:

```rust
const COLUMN_WIDTHS: &[GnomeColumnWidthRule] = &[
    row(CellValueType::ByteCount, WidestOfFormat),
    row(CellValueType::Timestamp, WidestOfFormat),
    row(CellValueType::Ratio,     WidestOfFormat),
    row(CellValueType::Flag,      WidestOfFormat),
    row(CellValueType::Count,     Characters(9)),
    row(CellValueType::Kind,      Characters(18)),
    row(CellValueType::Text,      Characters(18)),
];
// gnome.column.identifying-expands: Expand { least_characters: 12 }
```

The numbers 9, 18 and 12 are my choices, not GNOME's. 12 characters was the replica's setting.

### In the realiser

It only carries out the measurement, so `0001` D4 holds: which columns are measured, and how, is the plan's.

```rust
impl GnomeCellFormat {
    /// Texts of which one is as wide as any this format writes for `value`.
    /// `None`: there is no such text, and the plan must not ask for it.
    fn widest_samples(&self, value: CellValueType) -> Option<Vec<String>>;
}

#[derive(Debug)]
struct GnomeMeasuredColumn {
    column: gtk::ColumnViewColumn,
    /// What we set last. If `fixed-width` differs, a person has set it, and we leave it alone.
    set_by_us: Cell<i32>,
}
```

- **The sample set is small.** Sizes are `g_format_size`: "999 bytes" and "999.9" with each unit. Times are `%x %H:%M` or `%x %I:%M %p`: the 28th of each month at 22:58, morning and evening. Our cells already have the class `numeric`, which gives all digits one width, so the rows' values do not matter.
- **No scan of the archive.** The answer does not depend on the entries, so a hundred thousand and a million cost the same.
- **Measured when the font, the text scale or the clock format changes**, with a real cell so that its padding counts, and then set as `fixed-width`.
- **A person's width wins.** GTK writes `fixed-width` itself when someone drags a header's edge ([gtkcolumnview.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkcolumnview.c)), so `set_by_us` can tell the two apart.
- **The name's least width** is `width-chars` on its label. The scrolled window does the rest.

A year outside 1 to 9999, which we write as "@…", is the one time wider than the sample. It ends in "…".

## Where the proposition goes wrong

**1. GNOME: a wider window shows less of the name.** Its own numbers, with the widths that it leaves alone:

| Window | Shown | Left for the name |
|---|---|---|
| 449 | name | 449 |
| 450 | + Size (150) | 300 |
| 599 | name, Size | 449 |
| 600 | + Modified (250) | **200** |

Someone drags the window of `photos.zip` one pixel wider to read a long name, and the name loses 249 pixels. In mine the name grows with every pixel the window does.

**2. GNOME: the list is sorted by something that is not there.** Someone clicks "Modified" to find what changed last in `backup.zip`, then tiles the window to half of a 1024 pixel screen. That is under 600sp: the column goes, and with it the arrow that says why the rows are in this order, the header that would reverse it, and the dates they were comparing. The guidelines say that adaptive apps scale "while always providing the same functionality" (same page). The motion's question 4 exists only because of the proposition. In mine nothing is hidden, so there is nothing to answer.

**3. GNOME with large text: a column is hidden where there is room for it.** `sp` grows with the text ([AdwLengthUnit](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-length-unit.c)), but `Fixed(150)` and `Fixed(250)` do not. At 200% the condition is 1200 pixels, so a window of 1000 has no "Modified", although all three columns fit there with 590 for the name. This hits the people with large text, whom the unit was meant to help. And "Size", which is shown, is a little too narrow: its widest value needs 143 and it has 137. The two halves of the proposition's own column, `width` and `shown`, are in different units.

**4. GNOME, M3: the window's width is the wrong fact.** What matters is the room *the list* has, and that depends on what else is open. In a window of 900 with a detail pane, every column's condition holds and the list may have 600. It also depends on which columns are shown. The fuller definition (`crates/diogenes-ui-model/tests/archive_manager_sketch.rs`) has "Kind" by default and "Packed Size", "Ratio" and "Encrypted" on request. Someone who has put "Modified" away still loses "Size" at 449, though there is room; someone who adds two columns has every threshold wrong. The numbers 600 and 450 are sums of the default widths, worked out by hand and written where nobody can see what they were the sum of.

**5. All four platforms: the order of declaration would get a second meaning.** Point 2 of the proposition makes the last declared the first to go. In the fuller definition that is "Encrypted", then "Kind", then "Modified". Nobody who wrote that order was asked which matters most. An author who moves "Modified" for the sake of KDE or Windows would change what GNOME hides, without a word. That collapses two channels into one, which `CLAUDE.md` asks us not to do. If a priority is ever needed it should be a word of its own in the definition, and here it is not needed.

**6. Point 3 is not what the toolkit does.** A breakpoint's setter puts back "the original value" when the breakpoint ends ([adw-breakpoint.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-breakpoint.c)). For a person's choice to win "at every width" the realiser must keep a third state per column (by hand shown, by hand hidden, untouched) and use the signals instead. That can be built, but it is machinery for a problem that right widths do not have.

## What a ruling would say

1. **Nothing is hidden by width.** The widths were the fault.
2. **By which number, in what order:** falls away. A person hides a column in the header's menu. Today that menu lists only columns that start hidden (`offer_hidden_columns`); it should list all but the identifying one, which is M3.G's work anyway.
3. **The name** has at least 12 characters, and its ellipsis stays in the middle, where the realiser and Files both have it.
4. **A sort by a hidden column** can arise only if a person hides it. That is a question for M3.G, at every width, and not for this motion.
5. **The window** keeps libadwaita's least size (`0020`). The list is usable at 360, so nothing here stands in the way of a phone, but 360 is not a promise about the header bar or the dialogs.
6. **KDE, macOS and Windows** keep their rows. Nothing is added to the shared vocabulary, so nothing is owed by them.

**What goes first when M3 adds a location bar and a pane?** The parts around the list, by breakpoint, as Files' sidebar goes at 682sp (`docs/research/gnome.md` §12). The guidelines' own example is such a part: "a utility pane can be replaced with a bottom panel when a window is narrow". `GnomePlanCondition` is right for *parts* of a window, whose size the plan knows. It is wrong for columns.

**The format of the date need not change.** Relative dates save nothing in a column that holds still, since it must have room for the longest of them. Whether "Today, 13:08" reads better is a separate question.

## What I concede

- **At 460 the proposition gives the name more**: 310 pixels against my 235 or so. If the name were all that mattered, hiding would win. But 235 shows both ends of a long name, and Files makes the same trade.
- **With text at 200% in a window of 460 my list scrolls sideways**, by 178 pixels, and the proposition's does not. Scrolling sideways is a nuisance. It keeps the values within reach, and it begins only where the text is very large for the window. Whoever minds can hide a column.
- **`sp` is the right unit** for any condition on a window, and "a person has the last word" is right. I keep both.
- **Columns could be hidden *after* the widths are right.** If the ruling wants that, the condition should be that the name would fall below its least width, computed from the measured columns that are shown, and never a number for the window. I advise against it because of failure 2.
- **Not tested:** other locales, the real app, a real 12-hour clock, and Files itself while scrolling. A locale whose `%x` writes a width that my samples miss would show "…" at the end of a date. A test that formats every day of a year in the installed locales would find it.

## To falsify

Run `exp.py` with `fixed 1`, `files 1`, `relative 1`, `sampled 1` and `sampled 2` under `tools/headless-run --desktop gnome`. In this dev shell `GI_TYPELIB_PATH` must also have graphene's directory. If "Size" or "Modified" changes in the `sampled` runs between "top", "row 1505" and "row 2900", or the name is under 100 at 360, this brief is wrong.
