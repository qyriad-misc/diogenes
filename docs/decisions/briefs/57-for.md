# Motion 57, brief FOR: the name keeps sixteen characters *beside its indentation*, and no list column's width is planned in pixels

On KDE the name's column should never be narrower than the indentation of the deepest open level, its icon and sixteen characters; it takes what is left if that is more, and otherwise the list scrolls sideways.
The other columns should be as wide as the widest text that their format writes, in the user's font and locale, because a number of pixels is right in one font only.
I sharpen the strawman in five places, the main ones being that "Type" waits until it is asked for, that a dragged name goes on following the depth, and that moving by keys brings the *name* into view.

## What I propose, and what I changed

| | Strawman | Here | Why |
|---|---|---|---|
| 1 | (b) alone | (b), **with (c)'s "Type" on request on KDE** | In the motion's own case nothing then has to scroll (run, below). Ark has no such column, and Dolphin came up with Name, Size and Modified (`kde-idiom-rules.md`, "Run on 2026-12-27") |
| 2 | "what a person has dragged stays theirs" | It does, and **the indentation goes on being added and taken away** | Otherwise a nudge of "Size" brings today's fault back, and `0056` keeps it for every later window |
| 3 | silent on keys | **the realiser scrolls to the name** when the column is wider than the viewport | Qt does not. Without it (b) fails beyond 22 levels in a list 616 wide |
| 4 | "no plan of any platform gives a width in pixels unless…" | **no plan gives a *list column's* width in pixels, points or effective pixels.** On macOS and Windows that is built with M8 | The strawman's sentence also catches window sizes, which nobody argued |
| 5 | says that no app does this | **AppKit does it**, by default | next section |

"Open" stays *open*, not *in view*: a level counts if every folder above it is open too.

## The shape is not ours alone

The motion says that "a shape that no app has needs more reason", and that neither Ark nor Dolphin has a *least width* that grows with depth. That is so. But the behaviour has two strong precedents.

- **`NSOutlineView.autoresizesOutlineColumn` is this rule, and is on by default.** Apple: "The outline column is resized based on how many indentation levels are exposed or hidden. For example, if expanding a row exposes a single indentation level, the outline column width is increased by one `indentationPerLevel`" ([documentation](https://developer.apple.com/documentation/appkit/nsoutlineview/autoresizesoutlinecolumn)). Levels *exposed*, not rows in view: option (b).
- **Ark does the same as far as depth goes.** Its column "grew by 20 with every level, to 400", and closing the top folder "made it 127 at once" (`kde-idiom-rules.md`, seen running). It gets there by measuring up to 1000 rows, where we would count levels.

So a user of Ark sees the column move when they expect it to: when they open a folder. What we add to Ark is Dolphin's habit of giving the name whatever is left over.

## Types

```rust
// diogenes-plan/src/kde.rs
/// How wide a section of the `QHeaderView` is until the user drags an edge (0057). No pixels: no number is right in every font and locale.
pub enum KdeColumnWidth {
    /// What the others leave, and never less than room for this many characters beside the icon.
    /// In a tree the indentation of the deepest open level comes on top. Below that the list scrolls sideways.
    Remaining { least_characters: u32 },
    /// The widest text that the column's format ordinarily writes, or the header if that is wider. It does not depend on the rows.
    WidestOfFormat,
    /// About this many characters, for values without a widest one.
    Characters(u32),
}
// KdeDetailPanelPlan: `width_at_first: u32` becomes `characters_at_first: u32`; 29 gives today's 230 at 10 points.

// diogenes-idiom-kde/src/standard.rs
/* ByteCount, Timestamp, Ratio, Flag */ WidestOfFormat
/* Count */ Characters(9)      /* Kind, Text */ Characters(16)      /* Identifying */ Remaining { least_characters: 16 }
// and one new row before the one for ShownByDefault, as GNOME has:
// "kde.column.kind-on-request": Ark has no such column; Dolphin's details begin with name, size and date.
```

The words are `0043`'s. I would keep two enums, not one shared type: `Remaining` promises something about a tree that `Expand` does not, and one name for both would hide that.

```rust
// diogenes-realise-kde/src/collection/columns.rs
/// How many levels are open below the top, counting a folder only if all above it are open too. From what is expanded; no row is measured.
struct KdeOpenDepth(Cell<u32>);

fn least_name(&self, ui: KdeUiThread, least_characters: u32) -> i32 {
    self.indentation(ui) * (self.open_depth.get() + 1)      // `QTreeView::indentation`; the +1 is `rootIsDecorated`
        + self.icon_and_margins(ui)
        + least_characters * self.average_char_width(ui)    // `QFontMetrics::averageCharWidth`
}
// share_out: Remaining => max(left, least_name)

// diogenes-realise-kde/src/collection/cells.rs
impl KdeCellFormat {
    /// As GNOME's: written by `text` itself, so that a sample cannot differ from a cell.
    fn widest_samples(&self, value: CellValueType) -> Option<Vec<String>>;
}
```

The binding gains `QFontMetrics::horizontalAdvance` and `averageCharWidth`. It has `QTreeView::indentation` and the horizontal scroll bar already (`bindings.rs`).

## What I ran

A replica in PySide6 6.12.1, offscreen, Fusion style, Noto Sans, columns laid out as above; the viewport 616 wide, which is what the panel leaves. **It is not our app and not Breeze.** Today's layout in it gives the name 216 pixels and shows three icons without names, which is the reviewer's finding, so it is a fair stand-in. Script (it needs PySide6) and captures: `/tmp/claude-0/s/696068242576/scratchpad/litigation/57for/` (`exp.py`, `shots/`).

The motion's Java project, nine folders, everything open, dates as "12/28/2026 10:58 PM":

| Font | Layout | Name | Size, Modified, Type | Runs over by | Deepest names |
|---|---|---|---|---|---|
| 10 pt | today | 216 | 100, 150, 150 | 0 | **none** |
| | (b), "Type" there | 354 | 74, 135, 134 | 81, all of it "Type" | "Inventory…Impl.java" |
| | **as proposed** | 407 | 74, 135 | **0** | **"InventoryServiceImpl.java", whole** |
| 14 pt | today | 216 | 100, 150, 150 | 0 | none |
| | **as proposed** | 402 | 105, 195 | 86 | "Inventor…mpl.java"; the date shows its day, and its time is a scroll away |

**Widths measured from the format take less room, not more:** 74 and 135 where the plan has 100 and 150. The date needs 195 at 14 points, which is why every date is cut today; and at 10 points it needs 94 in German and 135 in American English. No factor on the font (u2) finds that second difference.

**Forty levels, by the Down key:** with Qt alone the current row is an empty stripe. With one slot on `currentChanged` that scrolls to the row's own indentation, "last-file.txt" is there, in the same window.

## Worked examples

### 1. Down to `…/service/internal/`

- **KDE.** Each folder that is opened makes the least width 20 pixels larger. Until that is more than the space left over, nothing moves at all; in the table's window that is never. With a narrower window, or larger text, a scroll bar comes, and "Modified" goes off the edge before the name does.
- **GNOME.** No change. It has no tree in the list, so there is no indentation to add; `0043` stands.
- **macOS.** An outline as well, with the same depth. The plan's part is to leave `autoresizesOutlineColumn` on, and to say so with a `Because`, so that nobody turns it off by accident. The ruling makes KDE behave as AppKit does already.
- **Windows.** One folder at a time, so there is no indentation. The name has what it has.

### 2. A larger font, or another locale

- **KDE.** "Modified" is measured again on a change of font. Dates are whole at 14 points.
- **GNOME.** As built by M3.D.
- **macOS and Windows.** `width: 180` for a date on macOS is called an estimate by its own rule ("have to be looked at in a window"). A date's length changes with the locale there as here, whatever the unit does with the screen's scale. Both can measure a string; Windows' list has [`ListView_GetStringWidth`](https://learn.microsoft.com/windows/win32/api/commctrl/nf-commctrl-listview_getstringwidth) for it. So their plans take the same three words when M8 builds the lists. Neither list is built, so it costs nothing to say it now.

### 3. Somebody nudges "Size" by five pixels, and opens a deep archive tomorrow

Today `share_out` stops for good, and `0056` writes `name=214`. If the least width ended there too, that person would have empty rows in every deep archive until they found "Reset Columns", which is the price that `0056` recorded, made worse.

Instead, what a person sets is **the room for the name, without the indentation**. A drag to 414 with ten levels open is written as `name=214`; opening or closing a level adds or takes 20 pixels, as AppKit does. `0056`'s reason for stopping was that an edge must not move "from under the pointer"; nobody holds an edge while opening a folder. The format of what is kept does not change, only what the name's number means, which I would write into `0056` as an amendment.

The kept numbers stay in pixels. `0056`'s stated reason falls, and a better one takes its place: a drag *is* a distance on this screen, and Dolphin keeps it as one.

## The strongest objections

**"One folder at level 30, far below, makes the column wide for rows that nobody sees."** True, and the real cost: about 750 pixels, with size and date a scroll away. But a person opened that folder, and closing it, or the one above it, gives the room back at once. The alternative (a) ties the width to the scroll position, which `0043` rejected. Ark pays the same price for any deep row among those it measures.

**"A search opens everything."** Then the matches are what one looks at, and the name is how one tells them apart. The column goes back when the search is closed. In the archive with 1000 levels the column would be some 20,000 pixels wide: absurd, and still better than today, since the key slot shows each name. A cap would bring back rows without names, so I propose none.

**"Then do what Ark does, and measure the names."** Three reasons against it:
- `ResizeToContents` takes dragging away, which our plan promises and `0056` remembers.
- It ties the other columns to the longest name: a single name of 80 characters made Ark's column 583 wide in a flat list. Ours cuts it in the middle and leaves the size where it was.
- It looks at 1000 rows, so a long name in row 2500 was cut all the same.

**"Ark shows whole names, you show sixteen characters."** Only where there is no more room. This is a real loss against Ark for long names in a narrow window: two files that differ only in the middle look alike until the edge is dragged or double-clicked, which is Qt's own way to fit a column ([qtreeview.cpp, 303](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L303)). Sixteen is `0043`'s number, a beginning and an ending as long as ".tar.gz". It stands in the rule table and can be raised for KDE without touching a type.

**"(c) alone would do."** At 10 points it would, for this project. It gives 150 pixels, seven levels, and then the fault is back unchanged. It is worth having because it makes the scroll bar rare, not because it mends anything.

**"Hiding 'Type' takes something away."** One check mark brings it back, and it is then remembered. Icon and ending say most of it already, which is why `0043` did the same.

## Costs

- Samples for KDE's formatter, and two functions in the binding. My first run shows why the samples must come from the formatter: I had sampled a two-digit year, and every date was cut.
- Opening a folder has to find the depth again. It should be done over the *open folders*, once for each change and not once for each folder during a replay; for a search, once over the rows that `expand_all` visits anyway. **Not measured.** The ruling should set the gate: with 10⁵ entries, opening a folder and typing a search must not get measurably slower.
- An amendment to `0056`, and `plans/kde/` generated anew.
- Somebody who changes their font keeps the widths they once dragged, in the old pixels, until they reset them.

## Answers to the motion's list

1. (b) with 16, open levels, and "Type" on request.
2. `0043`'s three words, in KDE's own enum; the panel in characters.
3. macOS and Windows: the same words, built in M8; macOS states `autoresizesOutlineColumn`.
4. Pixels; the name's number is without the indentation, which goes on being added. A larger font does not change it.
5. No limit on depth. When the current row changes and the name's column is wider than the viewport, its icon and the beginning of its name are brought into view.
6. `kde.column.identifying-takes-the-rest`: "…takes the width that is left, and never less than sixteen characters beside the indentation of the deepest open folder." `kde.column.width-by-value`: "A column is as wide as the widest text its format writes." The half-sentence about Ark goes: Qt looks at 1000 rows and not at every one.
7. The gate above, and a look at the app at 10 and 14 points, with the panel, on the Java project and on 40 levels by keys.

## Not verified

Our app with any of this; Breeze's margins; right to left, where the scroll has to go the other way; a screen reader. On macOS, how AppKit's resizing meets a column that also takes the extra width, and whether the width that it saves includes the indentation, are for M8's runner.
