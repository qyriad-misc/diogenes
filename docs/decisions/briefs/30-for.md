# Brief for motion 30: a column says from which width on it is shown

**Summary.** On GNOME a column's plan should say how much room its list must have before the column is shown, because otherwise the name, the one column that says *which* file a row is, pays for all the others.
The numbers should not be chosen one by one: the resolver adds them up from the least width of the name and the widths of the columns before it, so that at half of a small screen nothing is hidden, and at 360 only "Modified" is.
The motion is right that our columns are too wide, and I would mend that first; but the widths alone do not carry the columns, the detail pane and the large text that M3 brings.

## The proposition, sharpened

| Strawman | Now | Why |
|---|---|---|
| widths stay 150 and 250 | "Size" 90sp, "Modified" 150sp, "Kind" 150sp | 250 is File Roller's number and not a need. This is half of the fault |
| fixed pixels | `sp` | text grows with the user's setting and pixels do not |
| "Modified" from 600, "Size" from 450, by hand | 440 and 290, **computed** | a chosen number is wrong as soon as a column is added |
| a condition on the *window* | on the *list* | from 682sp on a detail pane stands beside the list and takes its room |
| the last in the definition goes first | kept, and written into the contract of `columns` | today that says only "in reading order" |
| the person's hand has the last word | kept; **and sorting by a column is asking for it** | no list is then sorted by a column that this rule has hidden |

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomeColumnPlan {
    /* column, title, shows_icon, initially_visible, because: as now */
    pub width: GnomeColumnWidth,
    /// How much room the list must have for this column to be there, until the
    /// user shows it, hides it or sorts by it: then that holds, at every width.
    pub shown_when: GnomeListCondition,
}

pub enum GnomeColumnWidth {
    /// What the others leave (`expand`). The other columns' conditions keep it at least this wide.
    Expand { least_sp: u32 },
    /// As wide as this in scale-independent pixels, until the user drags it.
    Fixed { sp: u32 },
}

/// A condition on the *list*, not on the window: an `AdwBreakpoint` of an `AdwBreakpointBin` around it.
pub enum GnomeListCondition {
    Always,
    ListAtLeast { sp: u32 },
}

// diogenes-idiom-gnome/src/resolve/window.rs, in essence
let mut needed = self.rules.least_name_width_sp;          // 200, a row with its reason
for column in columns.iter_mut().filter(|column| column.initially_visible) {
    if let GnomeColumnWidth::Fixed { sp } = column.width {
        needed += sp;
        column.shown_when = GnomeListCondition::ListAtLeast { sp: needed };
    }
}
```

```text
- column: name,     width: Expand, at least 200sp,  shown: Always
- column: size,     width: 90sp,                    shown: ListAtLeast 290sp   [gnome.column.while-the-name-has-room]
- column: modified, width: 150sp,                   shown: ListAtLeast 440sp   [gnome.column.while-the-name-has-room]
- column: kind,     width: 150sp,                   shown: ListAtLeast 590sp   (if M3.C declares it)
```

The definition gets no width and no breakpoint, which `0002` D11 rules out. It has an order, and that order gains a meaning. The realiser decides nothing about idiom (`0001` D4): it executes a number that `xtask plan --explain` can account for. Author overrides work as for any other row.

## Evidence

**Run for this brief** on 2026-12-26: GTK 4.24.1 and libadwaita 1.10.0, a throwaway Python program under `tools/headless-run --desktop gnome`. Not run: our own app, Mutter, a pointer, a screen reader.

1. **Widths that follow the content move while one scrolls.** The motion asked. In a plain `GtkColumnView` with no fixed widths, 700 pixels wide and 20,000 rows long, whose later rows have longer sizes, scrolling to row 10,000 took "Size" from 51 to 118 pixels and the name from 359 to 292. Scrolling back undid it.
   GTK's source says why: a column without `fixed-width` measures its header and *the cells that exist*, which are those near the screen ([`gtk_column_view_column_measure`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c)).
   Files 50.5 sets no fixed width when it creates its columns ([nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-list-view.c)). I did not scroll Files itself. The guidelines: "Resizing the window should be smooth and glitch-free. For example widgets should not jump around" ([adaptive](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/guidelines/adaptive.rst)). That is about resizing, but a header that moves under the pointer during scrolling is no better.
   So "as wide as their content, as Files has them" is not a finished answer for a hundred thousand rows.

2. **The widths I propose hold what we write.** In Adwaita Sans at the normal size, a label with "999.9 MB" takes 68 pixels, "11/03/26 14:30" 101, "03.11.2026 14:30" 116, "11/03/26 02:30 PM" 131. A cell loses 13 pixels to padding, so 90 and 150 suffice for these.
   A four-digit year first with a 12-hour clock needs 149, and would lose 12 pixels until the column is dragged.

3. **Fixed pixels fail whoever has large text.** At a text scale of 1.5, "11/03/26 14:30" takes 152 pixels. A column of 150 *pixels* cuts it; one of 150sp is 225.

4. **The mechanism works, and coexists with the window's own breakpoint.** A detail pane (`AdwOverlaySplitView`) that collapses below 682sp, and all four columns:

   | Window | List | Condition on the window: name has | Condition on the list: shown, and the name has |
   |---|---|---|---|
   | 900 | 675 | 273 | all four, 273 |
   | 700 | 520 | **118** | without "Kind", 268 |
   | 682 | 502 | **100** | without "Kind", 250 |
   | 600, pane collapsed | 600 | 198 | all four, 198 |
   | 460 | 460 | 208 | "Size", "Modified", 208 |
   | 360 | 360 | 258 | "Size", 258 |

   (As allocated to the header; a column is about 12 pixels wider. For the condition on the window the program set the columns itself after each resize, by the same three numbers.) At 700 the *wider* window has the *smaller* list. A condition on the window cannot see that, which is why I changed the strawman.

5. **What a hand has set survives.** With `apply` and `unapply` handlers in place of setters, a column shown by hand at 360 was still there after going to 900 and back, and one hidden by hand at 900 was still hidden after going to 360 and back. A setter would not do: it resets a property "to the original value when it's unapplied" ([AdwBreakpoint](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.Breakpoint.html)) and would undo the user's choice.

## Why hide anything, if narrower columns mend 460?

With today's three columns, narrower ones do mend 460. I concede that fully: under my own numbers nothing is hidden there. Three things remain.

- **360 is a size our window can have now.** libadwaita's least size is 360×200 and `0020` item 5 left it so. Whether or not an archive manager is "appropriate for a phone", somebody can drag the window there, and it should be right at every size it accepts.
  Look at `docs/milestones/m2/files-360.png`: three *different* files all read "Quar… rd.txt". Files keeps their sizes and dates, and loses which is which. Without a date one can still pick a file; without a name one cannot.
- **More columns are coming.** The full sketch (`crates/diogenes-ui-model/tests/archive_manager_sketch.rs`) shows a fourth column, "Kind", by default. At my narrower widths the three then take 390 and leave the name 70 of 460: the present fault again. A rule about sums takes in a new column; a hand-tuned width does not.
- **Large text.** Half of a small screen at a text scale of 1.5 is about 307sp. "Size" and "Modified" would take 240 of them.

The principle: `Identifying` "says *which* item this is". A fact about an unidentified thing is worth nothing, so the facts give way, the least important first.

## Worked examples

### 1. `backup.zip` beside a text editor, on half of a small screen

- **GNOME, 460 wide.** Name 220, "Size" 90, "Modified" 150: all three. The name has some 25 letters, cut in the middle as now, where today it is "$… t".
  Dragged to 360, "Modified" goes and the name has 270. The menu of every column's header (M3.G) lists the optional columns; choosing "Modified" there brings it back and it stays.
- **KDE.** Unchanged. At 520 pixels "names are cut at their end, everything can be reached" (`docs/research/ui-side-looked-at.md`).
- **Windows.** Unchanged: 340, 100 and 150 in the plan. Microsoft's guide, which says of itself that it was made for Windows 7, wants columns sized to their data and "If necessary, use horizontal scrolling" ([List Views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views)). Hiding is not on its list.
- **macOS.** Unchanged: the name takes the extra width, the others are 90 and 180. I found no guideline that asks for hiding, and claim none.

So the noun is in GNOME's plan alone. The facts are shared: the order, and which column identifies. Nothing I found shows that the other three need the rule.

### 2. Finding the newest file, with the detail pane open

- **GNOME, 700 wide.** The pane leaves the list 520. "Kind" goes; name, size and date stay. A click on "Modified" sorts.
  The window is then dragged to 360. "Modified" **stays**, because sorting by it asked for it, and the name has 120. That is little, and it is what the person asked for: the dates are what they are reading. Once they sort by name again, "Modified" follows the width again.
  GTK would allow the other thing: in my run the view stayed sorted by a column that was no longer there, with no arrow anywhere. The rule exists to prevent that.
- **KDE, Windows, macOS.** The same click sorts and the arrow is in the header. No column leaves, so the question does not arise.

## Answers to the motion's six questions

1. The widths are at fault first, and hiding follows. Both.
2. The number is the sum, computed by GNOME's resolver; the order is the definition's, the last first.
3. The least name is 200sp, icon included, cut in the middle as now. **No source gives this number; it is our own choice**: about 22 letters, enough for a beginning and an ending.
4. A column that sorts is not hidden. What is hidden is in the header's menu, and in the detail pane for the selected file: the sketch lists size and modification among its facts.
5. 360 wide stays the least, and the list has to be right there. The guidelines want a height of 294 as well; that is for whoever fills the window, and I ask for no new noun.
6. GNOME only.

## What it costs

- **A noun, a changed one, and one more widget around the list.** libadwaita says of `AdwBreakpointBin` that "Most applications shouldn't need it" and, in the same paragraph, that it is for "limiting breakpoints to a single page". A list beside a pane is that case, and the table shows what goes wrong without it.
- **Only one breakpoint of a bin holds at a time**, the last that fits ([AdwBreakpointBin](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.BreakpointBin.html)). The realiser must make them cumulative and in order. That is a loop and a test.
- **`sp` widths must be set again when the text scale changes**, except for a column that the user has dragged.
- **The order in the definition now carries weight on GNOME.** An author who wants to *read* the date last and *lose* it last needs an override. Microsoft's guide orders columns from identifying through "most useful" to "less useful", so reading order and importance usually agree. If they part, a hint can be added later without changing the plan.
- **A hidden column is hidden from a screen reader too.** The row is named by its file name either way. The date is reached as for everybody: by the menu or the pane.

## The strongest objections

**"The guidelines want 'the same functionality' at every size."** They do, and that binds this design: hence the menu, the pane and the rule about sorting. They also say that breakpoints "can be used to switch between different UI layouts depending on the available space".

**"Widgets should not 'disappear without an animation', says the same page."** This is the best point against me. `GtkColumnView` offers no animation for a column that I know of, and at 440sp the name does jump by 150. It happens at two widths, while somebody is resizing. The alternative is a name that can be unreadable permanently.
GNOME's own file manager switches `show-view-controls` and `show-history-controls` off in a breakpoint at 682sp ([nautilus-window.blp](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-window.blp)).

**"Files hides nothing."** True, and `0041` was wrong to say otherwise. But Files' own result at 360 is three rows that read alike, and copying a first-party app is not a reason here: `0010` amendment 7 already declined to follow Files where it served its user badly.

**"Scroll sideways instead."** Then the name scrolls away from the size it belongs to, and the first screen still shows less than everything. It hides columns too, without saying which matter.

**"A two-line row."** It gives up the headers by which one sorts, and `0010` D4 fixes the `GtkColumnView`.

**"Just narrow the columns and wait."** That is the first half of this proposal and can be shipped by itself. But M3.D completes GNOME's tables and M3.C and M3.G add the columns and the pane. The sum is cheapest to state now, while there are two columns to test it on.
