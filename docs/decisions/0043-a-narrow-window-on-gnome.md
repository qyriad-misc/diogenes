# Decision 0043: On GNOME a column is as wide as the widest thing its format writes, no column goes because the window is narrow, and the name keeps sixteen characters

## Status

Decided 2026-12-26; litigated (motion 30; briefs `30-for.md`, `30-against.md`). A synthesis, much nearer to the brief against.
Settles `0041` "Referred" 1. Replaces the widths of `gnome.column.width-by-value`. Not built.

| Question of the motion | Ruling |
|---|---|
| 1. Hide, or only mend the widths | the widths. The width of a window or a list hides no column |
| 2. By which number, in what order | falls away. The order of declaration keeps its one meaning, reading order |
| 3. The least name | 16 characters beside its icon, cut in the middle. Below that the list scrolls sideways |
| 4. Sorted by a hidden column | only a person can hide one. The list then goes back to its default sort (section 5) |
| 5. The least window | stays 360×200 (`0020`). The *list* has to be usable at 360. That is no promise about the rest of the window |
| 6. KDE, macOS, Windows | unchanged |

## Decision

### 1. The plan

```rust
// diogenes-plan/src/gnome.rs, in place of today's GnomeColumnWidth
/// How wide a column is until the user drags its edge.
pub enum GnomeColumnWidth {
    /// What the others leave (`expand`), and never less than this many characters beside the icon.
    /// Where there is not that much room, the list scrolls sideways.
    Expand { least_characters: u32 },
    /// The widest text that the column's format ordinarily writes, in the user's font and locale,
    /// or the header if that is wider. It does not depend on the rows, so it holds still.
    WidestOfFormat,
    /// About this many characters, for values without a widest one. Longer ones end in "…".
    Characters(u32),
}
```

`Fixed(u32)` goes: no number of pixels is right in every font, text size and locale. `GnomeColumnPlan` gets no condition.

### 2. The rules

```rust
// diogenes-idiom-gnome/src/standard.rs
const COLUMN_WIDTHS: &[GnomeColumnWidthRule] = &[
    /* ByteCount, Timestamp, Ratio, Flag */  WidestOfFormat,
    /* Count */                              Characters(9),
    /* Kind, Text */                         Characters(16),
];
```

- `GnomeColumnRule` gains `least_characters: u32`, which is read where `expands` is true: 16 for `gnome.column.identifying-expands`.
- `GnomeColumnRule` gains `value: Option<CellValueType>`, and the first row that fits the standing and the value is used. One new row stands before the general one for `ShownByDefault`:

  | Rule | Fits | Says |
  |---|---|---|
  | `gnome.column.kind-said-by-icon` | `ShownByDefault`, `Some(Kind)` | starts hidden, at every width. "What kind of file a row is, its icon and the ending of its name say already." Source: Files' `default-visible-columns` is name, size, date |

- `gnome.column.width-by-value` now says "A column is as wide as the widest text its format writes." Source: this record, and no longer File Roller.
- **9 and 16 are our own numbers.** 16 is eight characters of a beginning, the "…", and an ending as long as ".tar.gz". All of it is in the rule tables, and so can be replaced.

### 3. The realiser

It measures what the plan names and decides nothing (`0001` D4).

```rust
impl GnomeCellFormat {
    /// Texts one of which is as wide as any that this format ordinarily writes for `value`.
    /// `None`: there is no such text. A plan that asks for it is reported with `g_critical`,
    /// and the column is given `Characters(16)`.
    fn widest_samples(&self, value: CellValueType) -> Option<Vec<String>>;
}
```

| Value | Samples, always written by `GnomeCellFormat::text` itself |
|---|---|
| `ByteCount` | 999 bytes, and 999 999 of each unit up to PB (`999_999`, `999_999_999`, …), which GLib rounds to "1000.0 kB" and so on; and `u64::MAX` |
| `Timestamp` | the 22nd to the 28th of every month of one year, at 10:58 and at 22:58. Seven days, because many locales write the weekday |
| `Ratio` | 999 %. An archive may claim any ratio, and one above that ends in "…" |
| `Flag` | "Yes" |
| the others | `None` |

**The cells ask for the width; `fixed-width` is left alone.** Each label of a `WidestOfFormat` column gets `set_size_request(widest, -1)`, where `widest` is the greatest natural width of a label with the same CSS classes (`numeric`) in the same view.
A `Characters(n)` label has `width-chars` and `max-width-chars` of n. The name's label has `width-chars` of `least_characters`.
GTK then adds the padding, takes the header into account, and scrolls sideways when the sum does not fit. No constant for padding is needed.

- **`fixed-width` belongs to the person.** GTK writes it when an edge is dragged, and sets it to −1 on a double click there. On `notify::fixed-width` the column's cells, the name's too, drop their request if the value is not −1, and take it up again if it is. Without this a cell in a column that was dragged narrower is cut off without "…".
  So a double click on an edge gives back our width.
- **Measure again** on `notify::gtk-xft-dpi` and `notify::gtk-font-name` of `GtkSettings`, and when the clock format changes.
- The `GtkScrolledWindow` keeps its automatic horizontal policy.

### 4. What gives way when M3 adds more

**The parts around the list go before anything in the list does**, by `GnomePlanCondition` on the window, as in `0010` D1.3: the detail pane first collapses to an overlay. M3.D gives it 682sp, Files' number for its sidebar, unless looking at it says otherwise.

### 5. The header's menu

`offer_hidden_columns` becomes `offer_columns`: it lists **every** column but the one with the icon, in the plan's order, with a check mark. So whoever finds the list too wide can put a column away.
If the column that the list is sorted by is put away, the realiser sends `Intent::SortRequested` with the collection's `default_sort`, or, if that is the column in question, with the name ascending. So no list is sorted by a column that is hidden.

## Why

**The fault was 400 pixels for values that need about 200.** The numbers were File Roller's, taken over without its reason. With widths from the format the name has 229 pixels at 460 where it had 48, and nothing had to go. The brief for says so too: "narrower ones do mend 460".

**A width that hides makes new questions; a width that is right makes none.** By the proposition, sharpened or not, a window made one pixel wider can take 150 pixels from the name. A sort can lose its column, which then needs an exception. A hand's choice needs a third state, and signals in place of setters.
The order of declaration would silently mean importance on one platform, against "do not collapse channels". Each of these was answered by the brief for, and well. But they are answers to a problem that only hiding has.

**Scrolling sideways already puts the least important out of sight**, the last in reading order, while the name and its neighbours stay. And it is still there: a swipe brings it, and its header can be clicked. The guidelines ask for "the same functionality" at every size, and that widgets do not "jump around or disappear without an animation".

**Files' own way was not good enough either.** Its columns follow the cells near the screen. Both briefs found independently that such a column moves while one scrolls. In a list of a hundred thousand that is a defect, so we measure the format and not the rows.

**"Kind" was the brief for's best argument, and it is answered without a width.** With "Kind" shown, the four columns run over by 112 pixels at 460. But that column is the wrong thing to have by default on GNOME at 890 too: Files does not. A rule that says so for every width is easier to understand than one that says so for some.

**Sixteen and not twelve.** At twelve, 360 would fit almost exactly, and names would read "Quar… rd.txt" as in Files, which the brief for rightly calls useless. At sixteen the list runs over by 37 pixels there and the minutes of a date are off the edge. The name is worth more than the minutes.
No number can promise that two names differ in what is left of them.

## What was checked

On 2026-12-26 with GTK 4.24.1 and libadwaita 1.10.0, a throwaway program (`litigation/30judge/exp.py` in the session's scratch directory) under `tools/headless-run --desktop gnome`, 20 000 rows, built as section 3 says. **It is a replica in Python and not our app.** Widths are the headers' titles, about 13 less than the column. Dates were eight digits long ("11/03/26 14:30").

| Columns | Text | Window | Name | Size | Modified | Kind (18 characters) | Runs over by |
|---|---|---|---|---|---|---|---|
| three | 100 % | 890 | 659 | 79 | 114 | – | 0 |
| | | 460 | **229** | 79 | 114 | – | 0 |
| | | 360 | **166** | 79 | 114 | – | 37 |
| | 150 % | 460 | 246 | 118 | 171 | – | 113 |
| four | 100 % | 520 | 166 | 79 | 114 | 162 | 52 |
| | | 460 | 166 | 79 | 114 | 162 | 112 |

- **Seen**, at 460: "Quarterly repo… the board.txt", with size and date whole. At 360: "Quarterly… board.txt", the size whole, the date to its hour.
- **It holds still.** At rows 0, 1505 (where the sizes are long) and 9000 the widths are the same (run with 20 characters).
- **A person's width.** `fixed-width` set to 60 gave a narrower column and gave the name the rest; −1 restored ours. This was set from the program: nobody dragged with a pointer. GTK's source says that a drag and a double click do just this ([gtkcolumnview.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkcolumnview.c), `header_drag_begin`, `header_pressed`).
- **Focus on another row does not scroll sideways** (offset 248 before and after).
- **Why the cells drop their request:** GTK allocates a cell's child `MAX (min, width)` ([gtkcolumnviewcellwidget.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcellwidget.c)).
- **Whose widths Files has:** the header's and the existing cells' ([gtkcolumnviewcolumn.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c), `gtk_column_view_column_measure`; no width is set in [nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-list-view.c)). This was the motion's "not found out".
- **Files' default columns** are `[ 'name', 'size', 'date_modified' ]` ([org.gnome.nautilus.gschema.xml](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/data/org.gnome.nautilus.gschema.xml)).
- **The guidelines** say what both briefs quote ([adaptive.rst](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/guidelines/adaptive.rst)), and nothing there about columns or about scrolling sideways.

**Misstatements in the briefs**

- **Against: "999.9" is the widest size.** It is not. `g_format_size(999999999)` is "1000.0 MB" (run). The same slip makes the brief for's 90sp for "Size" about 2 pixels too narrow.
- **Against: the 28th of each month is enough.** Not for locales whose `%x` has a weekday, such as en_HK ("Saturday, November 28, 2026"). All 318 UTF-8 locales of glibc 2.44 were run over days 1 to 28 of each month of 2026, counting characters: with the 28ths alone 20 fail. With days 22 to 28 six are left, which differ only in a day padded with U+2007, which is made as wide as a digit.
- **Against: a ratio is bounded.** Our own test has "1844674407370955161500%".
- **Against: `set_by_us` tells a person's width from ours.** A double click sets −1, which it would have taken for a person's width, and the column would have begun to move with its cells.
- **For:** beside that, no error was found in what the outcome turns on.

**Not checked:** our app, a pointer, Mutter, a right-to-left language, a touch screen, a screen reader, the time that measuring some 170 dates takes.

## What the losing side got right

- **The name comes first.** "A fact about an unidentified thing is worth nothing." The least name is there for that reason, and is larger than the brief against wanted.
- **At 360, or with large text, hiding shows a tidier list.** At 460 and 150 % ours runs over by 113 pixels. The proposition's would fit, with one column fewer. This is the real price of the ruling.
- **If columns are ever hidden, the brief for has the design:** a condition on the *list* and not on the window (an `AdwBreakpointBin`), since at 700 with a pane the list is smaller than at 600 without; a number *computed* from the least name and the columns before it; `apply` and `unapply` handlers, since a setter would undo a person's choice; and sorting by a column counts as asking for it. All of that was run.
- **Copying Files is no argument**, neither for what it shows at 360 nor for how it measures.

## Consequences for other areas

- **M3.D** builds sections 1, 2 and 4, regenerates `plans/gnome/` and the baked test plans, and turns `Expand` into a variant with a field. The realiser's section 3 has to come in the same change, or the crates do not build. It can be done now, ahead of M3.C.
- **M3.G** builds section 5, and looks at the real app at 890, 460 and 360, at 100 % and 150 %, with the pane open and closed. A test calls `widest_samples` for every `CellValueType` and checks that a plan never asks for one that is `None`.
- **M3.C** may declare "Kind" `ShownByDefault` for the sake of the others; GNOME hides it by its rule. The order of columns is reading order and nothing else.
- **`0002`** is untouched: no width, priority or breakpoint enters the definition.
- **KDE, macOS, Windows** owe nothing.
- **`docs/research/gnome.md` §12** should be given what "What was checked" found: whose widths Files' columns have, that they move, and what `%x` looks like in the locales.

## Deferred / open

1. **The date in locales whose `%x` is long.** "Saturday, November 28, 2026 10:58 PM" makes "Modified" very wide. That is the format's fault: Files uses ICU's `yMd`, which GLib does not offer. *Settled by* whoever takes up translation (`0012` Deferred 2). Until then the column is that wide and the list scrolls.
2. **"Today, 13:08".** Relative dates save no width in a column that holds still. Whether they read better is a question of its own, and `format.rs` says why not. Nothing changes.
3. **Is a sideways scroll noticed?** GNOME's scroll bars are overlays, and at 360 only a cut date tells of it. *Settled by* looking at the app in M3.G. Until then: as ruled.
4. **Whether a width that a person has set is remembered** after the window closes. Not ruled here, for M3.G with the settings.

## Revisit if

- In the real app the three default columns run over at 460 with text at 100 % in English or German.
- GNOME's guidelines, or Files, begin to drop columns by width, or GTK gives a column an animation for coming and going.
- Somebody reports that they did not find a column that was off the edge.
- An app on this library needs more than about four columns by default on GNOME: then the brief for's computed condition on the list is the first thing to try.
- GTK changes how a column measures its cells, so that a request in a cell no longer sets the width.

## Amendments

### 2026-12-26: by M3.C

1. **"Consequences", M3.C.** "Type", the column of `Kind`, is declared `ShownByDefault`. On GNOME it is not offered until `gnome.column.kind-said-by-icon` is there (M3.D): it would take 150 pixels from the names. Whoever builds that rule offers it there (`WHERE_THE_KIND_HAS_A_COLUMN`).

### 2026-12-27: sections 1 to 3, as built by M3.D

What was seen is in `docs/milestones/m3/gnome.md`, "A narrow window". Items 3 to 5 fill gaps; none changes what was ruled.

2. **Amendment 1.** The rule is there, "Type" is offered on GNOME and hidden, and `WHERE_THE_KIND_HAS_A_COLUMN` is gone.
3. **Section 3, a text wider than every sample.** A label's request is only its least width. A longer text (a ratio above 999 %) would have asked for more, and the column would have moved with its rows. So such a label also has `max-width-chars` 1, which the request overrules.
4. **Section 3, a person's width, and the name.** While a window has room left over, GTK gives it to the column that expands, whatever `fixed-width` that has. So a name that somebody drags narrower gets narrower only where nothing is left. That is GTK's, and so in Files.
5. **Section 3, what it costs**, "not checked": 16 ms for a window with four such columns in a debug build, once, and again for a change of font, size of text or clock.
6. **Section 5** is M3.G's as before. Until then the header's menu lists the hidden columns alone, "Type" now among them.

### 2026-12-27: section 5, and "Deferred" 3, by M3.G

7. **Section 5 is built.** A column that is brought back does not take the sort back with it.
8. **"Deferred" 3, looked at in the app at 360.** The date is cut after its hour and nothing else says that there is more: as ruled, and nothing was built. Files has the same three columns there and cuts none, because its name gives way to "Quar… rd.txt" (`docs/milestones/m2/files-360.png`), which this record has ruled out. The question stays open.

### 2026-12-27: by 0050

Built with roadmap M3.V.

9. **Section 1 and the title, "the name keeps sixteen characters":** the least characters are for the name and, in a row that has one, its mark. In a doubtful row about thirteen are left to the name. So the column is as wide with a mark as without, and what asks for the room is no longer the label but the box with the name and the mark in it.

### 2026-12-27: by the second reading of M3

10. **Amendment 8, "nothing was built": there is a cheap cue** that nobody had looked at. libadwaita's style classes `.undershoot-start` and `.undershoot-end` on a `GtkScrolledWindow` draw a shadow at an edge beyond which there is more
    ([style classes](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/style-classes.html#undershoot-indicators)). They move nothing and hide nothing, so nothing ruled here is touched. To be tried, and looked at at 360 pixels and at 890, where there must be none; if it looks wrong over a list, Deferred 3 stays open. Not done yet.
11. **The 37 pixels by which the list runs over at 360** are of a session in the C locale, whose dates have a year of two digits. glibc's `en_US` writes four (`d_fmt` is `%m/%d/%Y`), so there the column is about two digits wider, and the list runs over by as much more. Not measured.

### 2026-12-27: by 0055, as built by M3.X

12. **Section 3, the row `Ratio`** has three samples: 999 of 100, 9999 of 10,000 (">99.9%") and 1004 of 1000 ("100.4%"). That a share above 999 % ends in "…" stays. In English the title of the column is wider than any of them.

### 2026-12-27: the cue of amendment 10, by M3.AA

13. **Amendment 10 is tried and built:** the list has both style classes. Looked at with libadwaita 1.10.0, light: at 360 pixels there is a grey line of one pixel at the right edge, with a gradient of three beside it, from under the titles down; scrolled to the end it is at the left edge and gone from the right; at 890 there is none, to the pixel.
    It does not look wrong over a list. **It is faint** (233 of 255 on white), as libadwaita draws it everywhere, and somebody who does not look for it may miss it. So "Deferred" 3 is answered as far as the platform has an answer, and whether people notice is still to be seen in use. In the high contrast style the line has the colour of the text, by the style sheet; not looked at.

### 2026-12-27: the word mends that went with M3.Z

14. **Section 1, the small window for jobs** without a window of a document was 400 pixels wide by plan, and cannot be made smaller, so that on a screen of 360 its close button was over the edge. It is 360. The rule had no reason for 400.
    *2026-12-27, by the short second reading (M3.AB):* **this is not section 1,** which plans the widths of columns, and this record does not speak of that window. It is 0027's (items 3 and 4), which has it for a GNOME without lasting notifications, and its width stands in GNOME's rule table (`GnomeJobsWindowPlan`, `crates/diogenes-idiom-gnome/src/standard.rs`). What was done to it stands.

### 2026-12-27: by 0056, as built by M3.Y

15. **"Deferred" 4 is closed:** no width is remembered on GNOME. Which columns there are and in what order is.
16. **Section 5, what a list is sorted by when that column goes,** is the same whichever way it goes: by the menu of the header, by the dialog "Visible Columns", or by "Reset Columns".

### 2026-12-27: by the short second reading at the end of M3

17. **Amendment 14 holds, and cites the wrong section** (the line under it). 12, 13, 15 and 16 hold. (Reader D.)

### 2026-12-27: by 0063 (built on 2027-01-01 by M3.AJ)

18. **Section 5, its last paragraph,** no longer holds: putting a column away does not change the order, and "no list is sorted by a column that is hidden" is not promised any more. Amendments 7 and 16 are true of `PlannedSortOffer::ShownColumns` alone, which no platform's own rule has. The old text stands as history.

### 2026-12-31: by 0067 (C22 on KDE built by M3.AI; the rest not: roadmap M3.AM)

19. **Section 3, the documentation of `widest_samples`:** "A plan that asks for it is reported with `g_critical`, and the column is given `Characters(16)`" gives way to: "`None`: there is no such text. C22 refuses a plan that asks for it. If one is run all the same, it is reported and the column is as wide as its title. A realiser has no number of its own (`0064`, `0067`)."
    The 16 of section 2, for `Kind` and `Text` and for the least of a name, stand: they are in the plan. The old text stands as history.
