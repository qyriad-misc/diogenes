# Motion 38 — On GNOME, where does the mark on a doubtful row stand?

(Raised by `0024` amendments 44 and 49. Ruled by nobody. What is below about platforms was read or run on 2026-12-27; the entry with the ways to falsify it is the last section of `docs/research/gnome-idiom-rules.md`, "Emblems".)

## Question
*An archive says two different things about one of its items. The row has a mark. Is it drawn over the file's icon, after the name, or in a place of its own?*

## Why it matters
The mark says that another program may see another file under this name. A banner says so of the archive; only the mark says *which*. It has to be found while scrolling, and to be told from the picture of a file type.

## What was ruled, and what was said against it
- `0024` item 3: "It is shown as an emblem on the kind's icon with an accessible description, never by colour alone." One sentence for all four platforms. Its reasons do not speak of the place.
- No. 44, by the package that wrote GNOME's rules: "**Files puts its emblems after the name**, dimmed and in a row …, and never on an icon: at 16 pixels there is hardly room for one on another. Built as ruled. M3.G should look at both, and whoever confirms this may prefer Files' place."
- No. 49, by the package that built it: "It can be seen at a glance and hides about a quarter of the icon; what it is, a triangle, can be told, and the mark in it hardly. Built as ruled. Whether Files' place after the name is better is for whoever confirms item 44."
- `docs/research/gnome-idiom-rules.md`: "Emblems stand after the name, dimmed, and not on the icon."
- The session that directs the work looked at the capture and found the mark hard to read.

## What is built today
`GnomePlan::row_in_doubt` has an icon and a description, and its documentation the place: "over the lower trailing corner of the row's icon". The rule `gnome.collection.emblem-if-in-doubt` cites `0024` and nothing of GNOME's.
The realiser puts `dialog-warning-symbolic`, 10 pixels wide, over the 16-pixel icon with a `GtkOverlay` (`collection/cell.rs`, `EMBLEM_SIZE`). It has the style class `warning`, a tooltip and an accessible name. Capture: `docs/milestones/m3/gnome-row-in-doubt.png`.

## The facts

### 1. What first-party apps do

| | Where | Size, look | Told to a screen reader |
|---|---|---|---|
| **Files**, list | after the name, 6 pixels from it, in the name's column ([nautilus-name-cell.blp](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-name-cell.blp), `emblems_box`). Run, 51.1 | symbolic, 16 pixels, dimmed: a link, a file that cannot be read, one that cannot be written | nothing: images without a name or a tooltip (`update_emblems`). Read |
| **Files**, grid | in a margin of 18 pixels beside the icon, at the top, and not on it ([nautilus-grid-cell.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-grid-cell.c), `EMBLEMS_BOX_WIDTH`). Run | the same, one below the other | the same |
| **File Roller**, an encrypted item | at the end of the name's column, after the name's whole room (`gtk_tree_view_column_pack_end`, [fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c), "emblem"). Read | `emblem-readonly` | not looked at |
| **Builder**, a changed file in the project's tree | after the name, as the row's "suffix" ([ide-tree.c](https://gitlab.gnome.org/GNOME/gnome-builder/-/blob/main/src/libide/tree/ide-tree.c), `flags_to_icon`). Read | symbolic | not looked at |
| **Music**, a song that cannot be played | in a place of its own before the title, which has the "playing" sign otherwise, and the title is dimmed ([songwidget.py](https://gitlab.gnome.org/GNOME/gnome-music/-/blob/main/gnomemusic/widgets/songwidget.py)). Read | symbolic | not looked at |

**None of the five lays a mark over an icon.** The sizes in the list view go up to 64 pixels, and the place does not change with them.

### 2. What the guidelines say
**They do not mention emblems or badges on list items** (searched: the pages on lists, grids, icons, styling and accessibility, commit `97028eac`). What bears on it:
- [UI icons](https://developer.gnome.org/hig/guidelines/ui-icons.html): symbolic icons "are drawn as 16×16px SVGs and can be used at 32×32px, 64×64px and 128×128px. Avoid other sizes to prevent fuzzy rendering." **Ours is drawn at 10.**
- [Lists](https://developer.gnome.org/hig/patterns/containers/list-column-views.html): "Keep list rows simple and regular. Most should only contain one or two elements each."
- [Styling](https://developer.gnome.org/hig/guidelines/ui-styling.html): colour must not be "the only means to distinguish items of information".

### 3. What 16 pixels can carry
Our staged app, and a sketch in GTK with the three places side by side, both at 100 % and 200 % and magnified:
- **At 100 %, 10 pixels:** a brown triangle. The "!" in it is a lighter smear. On the picture of a photograph, which is itself red and brown, the triangle's edge is hard to find; on the grey page of a text file it is plain.
- **At 200 %, 20 device pixels:** triangle and "!" are both clear, on both.
- **At 16 pixels after the name,** the "!" is clear at 100 % already.
- **The icon under it** loses its lower right quarter. Of a page with lines enough is left to know it by. The picture for images is less high than that, so more of it goes.

### 4. At 360 pixels
The name is cut in its middle there (`0043`). In the sketch, with the same columns, a long name had about 144 pixels with the mark over the icon, 122 with it after the name, and 115 with a column of its own. The first two concern doubtful rows alone, the third every row, whether or not any is in doubt.
In Files at 360 pixels the emblem stays whole behind the cut name (run). In our app the list scrolls sideways at 360 and the name keeps at least 16 characters, so a mark after the name would take 22 pixels from the letters or add them to the column. Which of these must be said: a column that grows when a doubtful row scrolls in would move, which `0043` section 3 avoids.

### 5. What a screen reader is told
In all options the row itself keeps its name and has the sentence as its description (`row_factory`), so what is said of the row does not depend on the place. From the accessibility tree:
- **Today** the first cell is called "This archive says two different things about this item photo.jpg": the mark comes first in the widget tree, and before the name. The row says it once more.
- **After the name:** "photo.jpg This archive says two different things about this item".
- **In a column of its own** the name's cell is "photo.jpg", and another cell has the sentence.

No screen reader was run. That the mark is said before the name today is a fault of the order and not of the place: it could be mended in (a) too, by leaving the mark out of the cell's name.

### 6. The other three platforms
Each has its own `row_in_doubt` node, and the question is GNOME's alone:
- **KDE:** over the lower right of the icon, by `KIconUtils::addOverlays`. KDE's guidelines have emblems "typically overlaid on icons", Breeze draws `emblem-warning` for 8 pixels, and Dolphin puts it there. Looked at (no. 50); no. 45: "The doubt of item 44 is not one here."
- **Windows:** the list control's own overlay at the lower left, where a shortcut has its arrow. **macOS:** over the lower leading corner, where Finder has the arrow of an alias. Seen on neither (no. 48). Both systems have an API for marks that others lay on a file's icon
  ([Windows](https://learn.microsoft.com/windows/win32/shell/how-to-implement-icon-overlay-handlers), [macOS](https://developer.apple.com/documentation/findersync)), so the place has a precedent on each.

## The options

### (a) Over the icon, as ruled
**For it.** One rule, one picture of the thing on four platforms. No room is taken from the name, which is what is scarce at 360 pixels, and no row is different in its layout. All marks stand in one line at the left edge, so a doubtful row is found by looking down one column. The mark is on the thing that is in doubt: which file is this? At 200 % it is clear.
**Against it.** No GNOME app that was looked at does it. The size is one that the guidelines say to avoid, and at 100 % the sign cannot be read, only guessed from its shape and colour. It hides part of the icon. A pointer has a target of 10 pixels for the tooltip.
**Cost.** None; or the order of the accessible name.

### (b) After the name, as in Files
**For it.** It is where whoever uses GNOME looks for such a thing, and Files, Builder and, nearly, File Roller agree. The sign has the size it was drawn for. The icon stays whole. The sentence is read after the name.
**Against it.** The marks stand at a different place in each row, as names have different lengths, so they are found less quickly by looking down. A long name loses 22 pixels at the narrow end, just where it is cut already. Files' marks are dimmed and say what a file is or allows (its strongest is a cross for one that cannot be read); ours is a warning about the archive. If it is to be found, it must not be dimmed, and then it is not quite Files' either.
**Cost.** The plan's documentation, or a field for the place; the rule, with a citation of GNOME's own at last; the name's cell; the pictures.
**A variant, (b′),** is File Roller's: at the end of the name's column. The marks then stand in one line, and the name's column is as wide as before. In a wide window they are far from the name.

### (c) A column of its own
**For it.** The marks stand in one line, whole, at 16 pixels, and it can be sorted by, so that all doubtful rows come together. Nothing else that was named can do that in an archive of a hundred thousand.
**Against it.** It takes room from every row for something that nearly no archive has, unless it comes only when a row is in doubt; and doubts arrive while the list stands (`CellsChanged`), so it would then move the columns under the reader. A column needs a title, or has an empty header. It would be in the definition or in the plan as something that no declared column is.
No first-party list was found that gives a warning a column; Music's place before the title comes nearest.
**Cost.** The most: a kind of column that the plan does not have, and its part in `0043`'s widths.

## Proposition (a strawman, written to be attacked)
Added by the directing session on 2026-12-27, since a litigation needs one side to stand on; the options above were written without one.

**On GNOME the mark stands after the name, as in Files: option (b),** drawn at the size the guidelines give for a symbolic icon, and `0024` item 3 leaves the place of the mark to each platform's rule. The other three platforms keep theirs.

The advocate for may sharpen it. The advocate against champions one of (a), (b′), (c), or a better one.

## What the judge is asked to rule
1. (a), (b), (b′) or (c), for GNOME.
2. Whether `0024` item 3 then says "on the kind's icon" for all platforms with an exception, or leaves the place to each platform's rule.
3. The size, and whether the mark is dimmed as Files' are or has the colour `warning`.
4. In (b): what gives way at 360 pixels, the letters of the name or the width of the column.
5. Whether the place is a field of `GnomeRowInDoubtPlan`, so that an app can override it, or fixed by the node.
6. In which order the cell says name and doubt.

Fixed, and not to be reargued: that there is a mark; that it has words and is never colour alone; which rows are in doubt (`0024` no. 43); the banner over the list.

## Not known
Whether people see the mark where it is: nobody but those who built it and those who direct the work has looked. What a screen reader says aloud. How it looks in the high-contrast style, in the dark one, and at 125 % or 150 %. File Roller was not run, nor Builder nor Music.

## Meanwhile
(a), as built. Nothing has been released.
