# Motion 57 — On KDE, what does the name's column do when the tree is deeper than it is wide, and in what unit does a plan give a width?

(Raised by the review at the end of M3: `docs/research/m3-kde-looked-at.md` W2 and R2. Facts read on 2026-12-27.)

## Question
*Somebody opens the ZIP of an ordinary Java project on KDE and goes down to `project/src/main/java/org/example/inventory/service/internal/`. The list shows three icons, and no name. Ark shows every name, and a scroll bar. What should our column do?
And somebody whose font is a little larger than usual sees no date whole: "12/20/…:05 PM". In what unit should a plan have said how wide that column is?*

It needs lasting shape: `KdeColumnWidth` is a plan type, macOS' and Windows' plans have pixels as well, and `0056` keeps widths in pixels for that very reason.

## What happens today

| | How it is known |
|---|---|
| In the window and with the panel as they come, "service" is "s…e", and the three files below `internal` have no name. In an archive 1000 folders deep the rows from the tenth on are empty | **seen running** by the reviewer, on Qt 6.12.1 and on the floor (6.11.3): `docs/milestones/m3/review/kde-deep-names.png` |
| Ark 26.12.0 with the same archive: every name, and a scroll bar below | **seen running**: `kde-deep-names-in-ark.png` |
| With a font of 14 points every date is cut, in the list and in the panel | **seen running**: `kde-font-of-14.png` |
| "Name" has what the others leave: 194 to 214 of 846 pixels, beside 100, 150, 150 for size, date and type, and 230 for the panel. Each level takes 20 of them | the reviewer, measured |
| `share_out` gives `Remaining` what is left of the viewport, and stops for good once somebody has dragged an edge. No least width; nothing knows of the depth | **read**: `crates/diogenes-realise-kde/src/collection/columns.rs:248` |
| `KdeColumnWidth { Remaining, Pixels(u32) }`; the panel's `width_at_first: 230` is in pixels as well | **read**: `crates/diogenes-plan/src/kde.rs:1113`, `crates/diogenes-idiom-kde/src/standard.rs:429` |

**Two rules say what does not come true.** `kde.column.identifying-takes-the-rest`: the name takes the rest "because it is the longest and the one that says which row this is". It is the first to go. `kde.column.width-by-value`: "enough for such values in Breeze's font".

**And one of them is mistaken about Ark.** It says that Ark's way "would have to look at every row", and the reviewer repeats it. Qt looks at 1000 rows by default, beginning with those in view, and `setResizeContentsPrecision(0)` has it look at the visible ones only
([qheaderview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview.cpp#L1323); `QTreeView::sizeHintForColumn`, [qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2947)). Ark sets no precision, so it has the 1000.

## What has been ruled
- **`0043`, for GNOME alone** ("KDE, macOS, Windows: unchanged"): a column is as wide as the widest text that its *format* writes, measured in the font; the name keeps sixteen characters; below that the list scrolls sideways. `Fixed(u32)` went, because "no number of pixels is right in every font, text size and locale". The widths do not follow the rows, since a column that follows them moves while one scrolls: "In a list of a hundred thousand that is a defect".
  GNOME has no tree, so nothing was said of depth.
- **`0056` section 4**: KDE's widths are kept, "written from the first drag of an edge on, for every column"; until then none is. In pixels (`size=120`). Its reason, in "Why": "KDE's, macOS' and Windows' plans are in pixels to begin with, so there nothing is lost by it." **If the unit changes, that reason falls,** though perhaps not the ruling.
- **`0056`, "What the losing side got right"**: "A width that somebody nudged on KDE stands in a maximised window too, with a narrow name, until they find “Reset Columns”."
- **The panel is there from the start** by `kde.detail.shown-at-first`, "as in Ark; in Dolphin it is not".
- **The owner**: "For KDE, we think of Ark and Dolphin, primarily" (`0019` D6). Nothing about widths or depth.

## What Ark, Dolphin and Qt do
Read in the sources of the tags; that Ark's names are all there was seen.

| | Widths | The name in a tree |
|---|---|---|
| **Ark** 26.12.0 | `header()->setSectionResizeMode(QHeaderView::ResizeToContents)` for all ([archiveview.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp#L32)). So the user cannot drag an edge: "The size cannot be changed by the user or programmatically" (Qt). The last one stretches, which is a tree view's default (`setStretchLastSection(true)`, `QTreeViewPrivate::initialize`) | as wide as the widest of the rows that are looked at, with its indentation (`widthHintForIndex` adds `indentationForItem`). What does not fit is scrolled to |
| **Dolphin** 26.12.0 | by **what is in them, measured in the font**, and never less than the title (`preferredColumnWidths`, [kitemlistview.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistview.cpp#L2673)). It looks at rows for 200 ms and then accepts "a possibly too small role-size in favour of having no blocking user interface". Once an edge is dragged all widths are the user's and are kept, **in pixels**, for the folder (`HeaderColumnWidths`); "Automatic Column Widths" is the way back | gets what is left over. If it is too little, the name is made *narrower* first, "to be able to show as much other columns as possible", down to `iconSize * 2 + 200` pixels, and then the view scrolls (`applyAutomaticColumnWidths`). **The least width does not grow with the depth** |

- With icons of 16 pixels, Dolphin's least is 232. That is hardly more than our 194 to 214, so in a narrow window with several columns Dolphin should lose deep names as well, some levels later (inferred, not seen). Its window has no panel at first and so more room.
- Ark's way does not come free of scrolling effects: with the default precision, up to 1000 rows around those in view are looked at. When Qt measures again was not traced for a scroll.
- **Beyond a depth, scrolling sideways does not help the keyboard.** `QTreeView::scrollTo` shows the *beginning of the column* if the cell is wider than the viewport ([qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp), `cellWidth > viewportWidth`). So with some thirty levels open, going down by the arrow keys leaves the deep names out of sight in Ark too (inferred).
- Microsoft's older guide, for whoever draws the consequence for Windows: "Choose default column widths appropriate for the longest data … If necessary, use horizontal scrolling" ([list views](https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views)). KDE's guidelines were not found to speak of columns.

## The options

### (a) The name grows with what is in view
`sizeHintForColumn(0)` with a precision of 0 whenever a row is opened or closed, and after a scroll; the list scrolls sideways.
- *Types:* `KdeColumnWidth::Contents { least_characters }`. The binding has `QTreeView_SizeHintForColumn` and `QHeaderView_SetResizeContentsPrecision`.
- *Gives* what Ark's users have, and no column wider than it must be.
- *Strongest objection:* `0043` threw this out for GNOME: the columns beside it move while one scrolls. Growing only, and never shrinking, moves them less often but leaves a wide column after one long name.

### (b) The name has a least width, and each open level adds to it
Sixteen characters, as on GNOME, and the icon, and the indentation of the *deepest open level*, which the adapter knows from what is expanded and need not measure. It takes what is left if that is more. Below that, the list scrolls sideways.
- *Types:* `KdeColumnWidth::Remaining { least_characters: u32 }`, with the documentation that a tree's indentation comes on top.
- *Gives* a list that holds still while one scrolls and changes only when a person opens a folder; and one number that is the same as `0043`'s.
- *Strongest objection:* one folder open at level 30 far below makes the column 600 pixels wide for rows that nobody sees; and a search, which opens everything, does so at once. The size and the date are then a scroll away for every row.

### (c) No change to the column, and more room at the start
"Type" on request, as in Ark, which has no such column, and as `0043` has it on GNOME; or the panel only on request, as in Dolphin.
- *Types:* none; one or two rows of the rule table.
- *Gives* 150 or 230 pixels: seven or eleven levels more.
- *Strongest objection:* it moves the depth and leaves the fault. The reviewer says so. It can go with (a) or (b).

### The unit, whichever it is
- **(u1)** as `0043`: `WidestOfFormat` for what has a widest text, `Characters(n)` for the rest, no pixels. *Costs* the samples for KDE's formatter and font metrics in the binding, which has `QFontMetrics` as a type and no width of a text yet. The panel's 230 becomes characters too.
- **(u2)** pixels at the font of 10 points, scaled by the font. *Costs* one factor. *Against:* it says nothing about a locale whose dates are longer.
- **(u3)** by what is in the column, as Dolphin. *Against:* as (a).

## Proposition (a strawman, written to be attacked)
**Option (b) with (u1).** The name's column on KDE is never narrower than its icon, sixteen characters, and the indentation of the deepest level that is open; it takes what is left if that is more, and otherwise the list scrolls sideways. Every other column is as wide as the widest text that its format writes, in the user's font, and the panel's first width is given in characters. No plan of any platform gives a width in pixels unless the platform's own unit follows the font.
What a person has dragged stays theirs, in pixels, and is kept as `0056` has it.

## What a ruling must decide
1. (a), (b) or (c), or (c) beside one of the others; and for (b) the number, and whether *open* levels count or those in view.
2. **The unit**: what `KdeColumnWidth` can say, whether `GnomeColumnWidth`'s words are taken over or shared, and whether the panel's width and other first widths follow.
3. **Whether macOS and Windows change with it** before M8. macOS' list is an outline too (`shows: Outline`, `width: 320, takes_extra_width`), and has the same depth. Windows shows one folder at a time. If their plans stay in points and effective pixels: with which reason.
4. **`0056`**: whether kept widths stay in pixels although the plan's are not, and what a kept width of the name means in a deeper tree than the one that it was dragged in. Does the indentation go on being added? What a larger font makes of kept widths.
5. **How deep is enough.** What happens in an archive with 1000 levels, all open after a search; and whether moving by keys has to bring the *name* into view, which Qt does not do by itself.
6. The two rules' texts, and the mistaken half-sentence about Ark.
7. What is to be measured: opening a folder and typing a search in 10⁵ entries must not cost more for it (W1 of the same review is about what closing a search costs).

## Things the advocates should weigh
- `0043`'s argument is about scrolling through a hundred thousand rows. How often does a list of that length have names of very different depth in one screen?
- The reviewer's Java project is about ten levels deep. With "Type" away the names would just be there; with (b) one scrolls for the date. What does somebody look for at that depth, the name or the date?
- A shape that no app has needs more reason than one that Ark's users see every day. (b) is ours.
- Right to left, the indentation is on the other side, and so is the scroll.

## Meanwhile
As built. Whoever drags the edge gets a scroll bar, and no key does it.

## Not checked
Dolphin with a deep tree was not run. No option was tried in the app or in a replica, and no width was measured for this motion. How often Qt calls `sizeHintForColumn` during a scroll in Ark was not found out. macOS and Windows are not built.

## Run on 2026-12-27, after this motion was written
Dolphin 26.12.0 and Ark 26.12.0 on Qt 6.12.1, the same tree of twelve levels, windows 850 wide with the Information panel. How, all widths, and captures: `docs/research/kde-idiom-rules.md`, "Run on 2026-12-27".

**Confirmed**, each of which was only read or inferred above:
- **Dolphin loses deep names as well.** "Some levels later" is true only of its smallest icons (16): shortened from the ninth folder on, no name for the file in the twelfth. As it comes, with large icons, it is *sooner* than ours: the third is shortened, and from the fifth on there is none.
- **Its name column does not grow with the depth:** 318 with one level open and with twelve (297 once there is a vertical scroll bar). Its least width is 232 with icons of 16, at windows of 760 and of 640. The view scrolls sideways only when the columns do not fit; for a deep name it never does.
- **Ark shows every name,** and its column grows with each level opened, 180 to 400 by 20, and shrinks when the folders are closed.
- **Ark's column is measured by neither what is in view nor all rows:** a long name in row 500 of 3000 widens it from the start, one in row 2500 does not.
- **With 40 levels open the arrow keys leave Ark's deep names out of sight.** The list stands at the beginning of the column.

**Contradicted, in part:**
- "Ark's way does not come free of scrolling effects": none was seen. The column kept its width through the wheel, End, Page Up and typing a name. The price is another: the long name in row 2500 is cut when one gets there. So the objection to (a), that columns move while one scrolls, is one to (a) as it is written here (a precision of 0, measured after a scroll), and not to what Ark does.
- Dolphin "has no panel at first and so more room": the Information panel is not there, but "Places" is, and takes 140. Without it all twelve levels fit, with small icons.

Neither app has a least width that grows with the depth, which is what (b) proposes. Not looked at: whether a tooltip has the whole name.
