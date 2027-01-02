# Decision 0062: On KDE the name's column is as wide as the names, measured when somebody changes the rows and not while they scroll; no width of a list there is planned in pixels

## Status

Decided 2026-12-27; litigated (motion 57; briefs `57-for.md`, `57-against.md`). A synthesis, nearer to the brief against. Built on 2026-12-31 (M3.AI): "Amendments", 6 to 14.
Amends `0056` section 4 (KDE's widths). Answers W2 and R2 of `docs/research/m3-kde-looked-at.md`.

| Question of the motion | Ruling |
|---|---|
| 1. (a), (b) or (c) | Ark's form of (a), and (c)'s "Type" on request. The sixteen characters of (b) hold for the rows in view (section 3) |
| 2. The unit | `0043`'s `WidestOfFormat` and `Characters(n)`, in KDE's own enum. The panel in characters |
| 3. macOS and Windows | unchanged now. One question each for M8 ("Consequences") |
| 4. `0056` | kept widths stay in pixels, but a drag makes *that* column the person's and no other (section 4) |
| 5. How deep | no limit of ours. Keys bring the *name* into view (section 5) |
| 6. The rules | section 2 |
| 7. What to measure | section 6 |

## Decision

### 1. The plan

```rust
// diogenes-plan/src/kde.rs, in place of today's KdeColumnWidth
/// How wide a section of the `QHeaderView` is until the user drags its edge. Never in pixels: no number is right in every font and locale (0043).
pub enum KdeColumnWidth {
    /// As wide as the names that are there, with icon and indentation, and at least what the others leave.
    /// Where that does not fit, the list scrolls sideways. Measured when somebody changes which rows there are, and not by scrolling.
    Contents {
        /// `QHeaderView::setResizeContentsPrecision`: how many rows are looked at, those in view first.
        rows_looked_at: u32,
        /// No row in view is left with less of its name than this, once scrolling has come to rest.
        least_characters: u32,
    },
    /// The widest text that the column's format ordinarily writes, or the title if that is wider. It does not depend on the rows.
    WidestOfFormat,
    /// About this many characters, for values without a widest one. Longer ones are cut.
    Characters(u32),
}

/// What is scrolled to sideways when the current row changes by other means than the pointer. A field `reveals` of the tree view's plan.
pub enum KdeCurrentRowReveal {
    /// Qt's own: the beginning of the column, if that is wider than the view.
    StartOfColumn,
    /// The icon and the name.
    Name,
}
```

`Pixels` and `Remaining` go. In `KdePartRealisation::InfoPanel` and its rule, `width_at_first: u32` becomes `characters_at_first: u32`.
The enum is not shared with GNOME: `GnomeColumnWidth` has no `Contents` and is not to get one.

### 2. The rules

```rust
// diogenes-idiom-kde/src/standard.rs
/* the identifying column */             Contents { rows_looked_at: 1000, least_characters: 16 },
/* ByteCount, Timestamp, Ratio, Flag */  WidestOfFormat,
/* Count */                              Characters(9),
/* Kind, Text */                         Characters(16),
/* the panel */                          characters_at_first: 29,
```

- 1000 is Qt's default, and so Ark's. 16 and 9 are `0043`'s, 29 is today's 230 at 10 points. All are in the tables and can be replaced.
- `KdeColumnRule` gains `value: Option<CellValueType>`; the first row that fits the standing and the value is used, as in `0043` section 2. In place of `takes_the_rest: bool` it has `width: Option<KdeColumnWidth>`; `None` means by value. Where the table of widths has no row, the plan has `Characters(16)`, and the fault is reported as today.

| Rule | Says | Source |
|---|---|---|
| `kde.column.kind-on-request` (new, before `kde.column.shown`; `ShownByDefault`, `Some(Kind)`, not there at first) | "What kind of file a row is, its icon and the ending of its name say already." | Ark's `archivemodel.cpp` has no such column; Dolphin came up with Name, Size, Modified |
| `kde.column.as-wide-as-the-names` (in place of `…identifying-takes-the-rest`) | "The column that says which item a row is comes with the icon, is as wide as the names in it, and takes the width that is left." | Ark's `archiveview.cpp`, seen running. That it takes the rest is Dolphin's |
| `kde.column.width-by-value` | "A column is as wide as the widest text its format writes." | this record and `0043`. The half-sentence that Ark's way "would have to look at every row" goes; it is false |
| `kde.collection.keys-reveal-the-name` (new) | "Moving by keys brings the name of the row into view." | this record: neither Ark nor Qt does it |

### 3. How wide the name is

`header` stays `Interactive` for every section; `ResizeToContents` is not used, since it forbids dragging. The realiser calls `QTreeView::sizeHintForColumn(0)`, which has the indentation in it, and remembers the answer as `asked`.

**The width of the name is `max(asked, left)`**, where `left` is the viewport less the other columns that are there. What changes `asked`:

| What happened | `asked` becomes |
|---|---|
| the first rows are there; the listing has ended; **a folder is closed**; a search is closed; a column is put away or brought back; "Reset Columns"; the font, its size or the locale changes | what is measured now |
| **a folder is opened**; the rows for what was typed in the search are there and its folders are open; the sort changes | the greater of what is measured now and what it was |
| **scrolling up or down has come to rest** (150 ms without a change), and a row in view needs more than the column has | the same. Otherwise nothing is even measured |
| the window or the panel changes its width | unchanged. Only `left` is new |

- "Needs", for one row: its indentation, the icon and its margins, and the lesser of its whole name and `least_characters` × `QFontMetrics::averageCharWidth`. A name that is merely long never moves the column during or after a scroll.
- **Once for each change, and not once for each folder:** while `replaying`, `expansion_changed` measures nothing; it is done at the end of the turn, after `open_folders`.

```rust
// diogenes-realise-kde/src/collection/columns.rs
enum KdeNamesMeasured { Anew, OnlyWider }

fn measure_names(&self, ui: KdeUiThread, how: KdeNamesMeasured) -> Result<(), KdeQtObjectGone>; // sets `asked`, then `lay_out`
fn scrolling_has_come_to_rest(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone>;           // looks at the rows in view only
fn lay_out(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone>;                               // `share_out`'s place; measures nothing
```

**The other columns.** `KdeCellFormat::widest_samples(&self, value: CellValueType) -> Option<Vec<String>>`, as `0043` section 3 has GNOME's, every sample written by `text` itself:
bytes: 1023, 1023.9 of each binary unit, and `u64::MAX`; dates: the 22nd to the 28th of every month of one year, at 10:58 and 22:58; shares: `0043` amendment 12's three; a flag: `true`. The others: `None`, and a plan that asks for one is reported and gets `Characters(16)`.
The width is the greatest `QFontMetrics::horizontalAdvance` in the view's font and the cell's margins (`2 * (PM_FocusFrameHMargin + 1)`), or the header's `sectionSizeHint` if that is more. Measured again when the font or the locale changes, and so is the panel, if nobody has dragged it.

### 4. What a person has dragged (amends `0056` section 4)

`widths_are_the_plans: Cell<bool>` becomes one `Option<u32>` for each column.

- **A drag makes that column the person's.** Only its width is written (`size=105`; the others `name`, `created`). The form of what is kept does not change, nor its unit: a drag is a distance on this screen. A larger font does not change it.
- **Nothing moves under the pointer.** A person's resize lays nothing out, and while the button is still down after one, nothing else does. The next event of section 3's table does.
  So whoever nudges "Size" has a name that goes on being measured, and goes on filling a window that is maximised later.
- **A name that was itself dragged** is `max(dragged, the greatest need of a row in view)`, looked at on the same events in place of measuring the names. In "need" the characters are then the lesser of `least_characters` and what the drag leaves to a row of the top level. So in a flat list the dragged width stands exactly, however narrow; in a deep tree the column grows by the indentation, and goes back to the dragged width when the folders are closed.
  What is written is the dragged width, and never the grown one.
- **A double click on an edge gives that column back to the plan** (`sectionHandleDoubleClicked`, after Qt's own `resizeColumnToContents`), and its width is no longer written. "Reset Columns" does it for all.

### 5. Keys

With `Name`: when the current row has changed and no mouse button is down (`QGuiApplication::mouseButtons`), after Qt's `scrollTo` and in the same turn, the list is scrolled sideways by as little as brings the icon and the name into view. If they are wider than the view, their beginning is. `visualRect` of column 0 leaves the indentation out, so it is the rectangle to use. Right to left, the same from the other side.
This holds for arrows, Page Up and Down, Home, End, typing a name, and a place that is returned to. A click scrolls nothing, as in Qt.

### 6. To be done with it

- **Gate:** with 100,000 entries, opening a folder and typing a letter of a search hold the window up no longer than before by more than one measurement; and one measurement, in a release build with our model, takes no more than 16 ms. If it does, `rows_looked_at` is lowered in the rule table until it does not.
- **Tests:** a counter shows one measurement for a search that opens 1000 folders. The width is the same after End, Page Up and the wheel in a list with one long name in row 2500. "Size" dragged, a folder opened: the name has grown, and only `size=` is written.
- **Look**, at 10 and at 14 points, with the panel, in KWin with Breeze: the Java project; 40 levels by keys, down and up again, also right to left, for a flicker between Qt's scroll and ours; a branch 30 levels deep behind 5000 rows; dates whole in the list *and* the panel.
- **Binding:** `QFontMetrics::horizontalAdvance` and `averageCharWidth`, and `QStyle::pixelMetric` for the margins, are not in `bindings.rs`. `sizeHintForColumn`, `visualRect`, `indentation`, `mouseButtons`, the sideways scroll bar and `sectionSizeHint` are. The connection to `sectionHandleDoubleClicked` has to be declared in `callback_signatures.rs`, beside `sectionResized`'s.

## Why

**The column says which row this is, so it has to let one tell two rows apart.** Sixteen characters do not. Four tests in one Java package, `Inventory…ServiceTest.java`, are three times the same text under the proposition, in a window that has no scroll bar because everything "fits". Nobody would learn that something is missing. Measured, all four are whole, and what is off the edge is most of the date.

**`0043` took a number because its source of a better one moved.** GTK measures the rows near the screen all the time. Qt measures when it is asked. Ark was seen to hold still through the wheel, End and typing. So `0043`'s reason, that a column must not move under somebody who scrolls, is kept here and does not decide against the names.

**A person pays for what is there and not for what is open somewhere.** One branch 30 levels deep, behind 5000 rows of `docs/`, made the proposition's column 758 wide in a view of 616 for rows with short names. Measured, it stays at what is left until somebody goes there, and then grows once.

**The proposition's sixteen has its place, for the rows in view.** Without it the ruling would have Ark's fault: beyond the first 1000 rows a deep name could have no room at all, which is what was reported. It moves the column after a scroll, but only where the alternative is a row without a name.

**Opening only widens, closing measures anew.** Otherwise the width would jump both ways with each folder and each letter. After a closing, room given back is what one expects.

**A drag of one column is about that column.** `0056` let it freeze all, so that no edge would move under the pointer. That needs only that nothing moves *while* the pointer has it. Freezing the name for every later window because "Size" was nudged is the price which that record itself regretted, and with deep trees it would bring W2 back.

**From the brief for: a dragged name goes on following the depth.** The brief against would let it stand until the reset, and so bring the empty rows back for whoever once touched that edge. The for's way was to write the width without its indentation. That needs a number of levels at the moment of the drag which nobody sees; a floor for the rows in view does the same and leaves the number what the hand gave.

**"Type" on request:** both briefs, both of KDE's apps, and `0043` agree. It gives 150 pixels back and is one check mark away.

**The unit:** neither brief defends pixels. The date is the case: at 14 points every one is cut today, and by the brief for's figures it needs 94 pixels in German and 135 in American English at the same size, which a factor on the font would miss.

## What was checked

On 2026-12-27.

**Run**: a replica of sections 3 to 5 in PySide6 6.12.1, offscreen, Fusion, DejaVu Sans, a view of 616 (what the panel leaves), Name, Size, Modified. **Not our app, not Breeze, no KWin.** `litigation/57judge/exp.py` in the session's scratch directory.

| | Font | Proposition | As ruled |
|---|---|---|---|
| `…/service/internal/` with `InventoryReservation…`, `…Replenishment…`, `…Reconciliation…`, `…ValuationServiceTest.java` | 10 pt | 381; "InventoryR…eTest.java" three times, "InventoryV…eTest.java" | 493; all four whole; the columns run over by 112 |
| | 14 pt | 386; "Invento…st.java" four times | 614; all whole; over by 329 |
| the top folder closed again | 10 pt | – | 381, nothing runs over |

- **Folder by folder** the column stayed at 381 while the first eight were opened and went to 493 with the ninth, which has the files. So in an ordinary window nothing moves until there is a reason.
- **The name dragged to 150**: 330 in the deep folder, "Invent…t.java"; 150 again once it was closed.
- **5000 rows, then 30 levels**, all open: 381 at the top and on the way; 694 once rest came on the deep rows, with the name whole.
- **Keys**, 40 levels, down and up: 29 of 80 rows not whole in view with Qt alone, 0 with section 5; the same right to left.
- **One measurement with 100,000 rows open:** 8 ms, with Python's standard model. Ours has other costs.
- **A flat list with one name of 80 characters:** 663, and the columns run over by 282. That is the price; see below.

**Read**

- [qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2947) 6.12.1: `sizeHintForColumn` begins with the rows in view, then goes up and down by turns until the precision is reached.
- [qabstractitemview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qabstractitemview.cpp): a press of the mouse sets the current row with `autoScroll` off, so a click does not scroll.
- Ark 26.12.0: [archiveview.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp#L32), `ResizeToContents`; [archivemodel.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp), no title for a type.
- Apple, [`autoresizesOutlineColumn`](https://developer.apple.com/documentation/appkit/nsoutlineview/autoresizesoutlinecolumn): on by default, one `indentationPerLevel` for a level exposed. As the brief for says.
- `docs/research/kde-idiom-rules.md`, "Run on 2026-12-27", for what Ark and Dolphin do. Not run again.

**Misstatements in the briefs**

- **Against: under the proposition the four names are "four times the same", at 366.** That run gave size and date today's 100 and 150 pixels, though the brief accepts widths from the format. With those it is 381, and three of four. At 14 points it is four. The argument stands.
- **For: "in the motion's own case nothing then has to scroll", names whole.** True of the motion's three files, whose longest name has 25 characters, and no longer with names of 34 to 39, which are as ordinary.
- **For: the alternative "ties the width to the scroll position".** That is (a) as the motion wrote it, and not Ark's way, which the motion's own appendix had seen to hold still.
- **Against: the proposition "has to say how somebody without a pointer gets there".** The brief for does; the strawman did not.

**Not checked:** our app, Breeze's margins, animation of opened folders, a screen reader, whether 29 characters hold the panel's date in every locale, Dolphin's tooltips.

## What the losing side got right

- **A flat list is the common one, and here the ruling can make it worse.** One name of some fifty characters or more takes the size and the date of every row partly off the edge, in a window with the panel. The proposition cuts that one name and keeps the others' facts in sight. Ark has the same price, and here the edge can be dragged. If this decision goes badly, it will be here.
- **Its width can be explained in one sentence and does not depend on where one was.** Ours depends on which thousand rows were looked at.
- **It is cheaper**, and needs no look at rows after a scroll.
- **AppKit does it by default**, so the shape is not ours alone, as the motion thought. On macOS it is the native answer.
- **Sixteen characters are the right floor**, and a dragged name must not lose it. Both are in the ruling.

## Consequences for other areas

- **One package before M3 closes**, with the next free letter: plan types, rules, `plans/kde/`, the baked test plans, `columns.rs`, `cells.rs`, `facts.rs`, the binding. Plan and realiser in one change, or the crates do not build. It should come after W1's mend, which touches the same `replay` and `open_folders`.
- **`0056`** gets an amendment: section 4's "for every column" and "A view that begins with widths begins in that state" are replaced by section 4 here. Of its reason "KDE's … plans are in pixels to begin with" nothing is left for KDE; section 4 has the new one. Of the last item under "What the losing side got right" there, only a dragged name is left.
- **`0043`** stands for GNOME, untouched.
- **M8.Mac-b** is asked: leave `autoresizesOutlineColumn` on, which is its default, and see on the runner how it meets a column that takes the extra width, and whether the width that is saved has the indentation in it. **M8.Win-c** and Mac-b are asked: are dates whole with larger text (Windows' text size) and in American English? If not, `WidestOfFormat` and `Characters` are the first thing to try. Until then their numbers stay, in points and effective pixels, and are called estimates.
- **Motion 59** (a sorted column that is put away) and **motion 53** (the order for a screen reader) are not touched.
- **`docs/research/kde-idiom-rules.md`** should be given what "Run" found of Qt's keys and of `sizeHintForColumn`.

## Deferred / open

1. **Whether one long name may take the size and the date off the edge in a flat list.** *Settled by* use, and by looking at ordinary archives (container images with 64 hexadecimal digits, downloads, photographs). Until then: as ruled, without a cap. The first thing to try is a greatest number of characters that a name may ask for, beside its indentation, as one more field of `Contents`.
2. **A thousand levels.** The column is then some 20,000 pixels wide, as Ark's would be. Keys reach every name; with the pointer the size is far away. *Settled by* somebody who has such an archive and is not testing.
3. **macOS and Windows.** *Settled by* M8, as above.

## Revisit if

- Somebody reports that size or date "are gone" in a list that is not deep.
- In the real app the column is seen to move while one scrolls, or somebody loses their place when it grows after a rest.
- One measurement cannot be kept under 16 ms with at least 200 rows looked at.
- Ark or Dolphin change how wide their names are, or Qt when it measures.
- M8 finds that AppKit's rule reads better in the same archives: then the proposition's is tried on KDE as well.

## Amendments

Nothing above this heading was changed.

### 2026-12-31: by 0067 (1 to 4 built by M3.AI; 5 is M3.AM's and not built)

1. **Section 1, `KdeColumnWidth::Contents`:** `rows_looked_at: u32` is `rows_looked_at: KdeRowsLookedAt`, which is `ToolkitsDefault` or `AtMost { rows }` (0067 section 3). It stays in the plan, since it decides which names out of sight are whole, and an app may set it. The old text stands as history.
2. **Section 2, the rule for the identifying column:** "`Contents { rows_looked_at: 1000, least_characters: 16 }`" is `Contents { rows_looked_at: KdeRowsLookedAt::ToolkitsDefault, least_characters: 16 }`. "1000 is Qt's default, and so Ark's" stays true, and the realiser sets nothing. The `Characters(16)` that the resolver gives where the table of widths has no row stands.
3. **Section 3, `widest_samples`:** "The others: `None`, and a plan that asks for one is reported and gets `Characters(16)`" gives way to: "`None`: there is no such text. C22 refuses a plan that asks for it. If one is run all the same, it is reported and the column is as wide as its title. A realiser has no number of its own (`0064`, `0067`)." That width is the header's `sectionSizeHint` alone.
4. **Section 6, the gate:** "If it does, `rows_looked_at` is lowered in the rule table until it does not" reads: the rule becomes `AtMost { rows }`, with the reason and the time that was measured, and not less than 200. Below 200 the line under "Revisit if" holds. It is never a marked number in the realiser.
5. **"Consequences", M8, is overruled in one sentence.** "Until then their numbers stay, in points and effective pixels, and are called estimates", with the question before it whether dates are whole, is replaced by: "The four kinds with a widest text are `WidestOfFormat` (`0067`). M8.Win-c and M8.Mac-b look whether that is right with the control's own margins, and replace every `Estimated…` by what holds there, `Characters(n)` or what the toolkit does by itself. Neither is done while the variant exists."
   So "3. macOS and Windows: unchanged now" in the table under "Status" no longer holds either. The question about `autoresizesOutlineColumn` stands. The old text stands as history.

### 2026-12-31: by M3.AI, as built

How it looks and what was run is in `docs/milestones/m3/kde.md`, "How wide the names are". What Qt does by itself is in `docs/research/kde-idiom-rules.md`, "Run on 2026-12-31: what Qt measures, and what it leaves out".

6. **Section 6, the gate, holds in the ordinary case, so the rule stays `ToolkitsDefault`.** Release build, 99,000 files in 1000 folders, the store's own model: one measurement has a median of 10 to 11 ms, and 9 of 144 took more than 16, the longest 20.9. The code before this scatters as much on the same machine (its 95th percentile is 1.9 times its own best, ours 2.0), so those are taken for the machine's. It would not have held as section 3 is written: with the right icons a measurement took 15 to 19 ms, two thirds of it in the MIME database. **While Qt measures, every row has the same icon**, since all are as wide. This fills a gap.
   *2027-01-01 (third reading):* **confirmed, and it changes section 6, which this did not say.** The gate there is "no more than 16 ms" for one measurement, and `rows_looked_at` is lowered if it takes more; by the letter 9 of 144 broke it. **It is held on the median now.** The tail was: 95 of 100 within 16.4 ms, 9 of 144 over 16, the longest 20.9 (`docs/milestones/m3/kde.md`, "How wide the names are"). The fact that it rests on: the ruling set a hard limit without having seen how this machine scatters, and the code before it scatters as much, so fewer rows would leave names unmeasured and not make 16 a limit that holds. That the nine are the machine's is inferred and not shown. M7.C measures again.
7. **Section 3, no column is narrower than its title,** also one of `Characters(n)` and the names. The section says it of `WidestOfFormat` alone. This fills a gap.
8. **Section 3, Qt's hint and the rows in view, whichever is more.** `sizeHintForColumn` leaves the last row out if the list is longer than what it looks at and stands at its end, so after End the name that one had gone to could be cut. The rows in view are asked beside it. This fills a gap.
9. **Section 5, after a rest too.** If the column has grown for the row that the keyboard is on, the name is brought into view then, since it could not be before. And if the columns do not fit any more, Qt puts a scroll bar over the last row: if the keyboard is on that one, the list goes up by it. This fills a gap.
10. **Section 5, when rows change.** Another search, another order, and a current row that is another bring its name into view. Rows that a listing brings leave the list where it was scrolled to sideways; Qt by itself goes back to the beginning of a wide column when it brings a row back to its height. This fills a gap.
11. **Section 3, somebody's own opening and closing is measured at the end of the turn that follows,** as a search's is. With `*` Qt opens many folders one after the other and says so of each. This fills a gap.
    *2027-01-01 (third reading):* for a closing this is replaced by no. 16: it is measured once it has been shown.
12. **Section 3, "the font or the locale": the locale departs.** Qt on Linux reads it once, and no event tells a running program of another. So it holds from the next start.
    *2027-01-01 (third reading):* **confirmed.** The ruling supposed that a running program hears of another locale. On Unix Qt takes it from the environment of its own process, `LC_ALL`, `LC_NUMERIC`, `LC_TIME` and the others, and reads that again only if it is told `LocaleChanged` ([qlocale_unix.cpp, 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/corelib/text/qlocale_unix.cpp#L47), lines 47 and 143). Nobody changes the environment of a program that runs.
13. **Section 3, the panel, "if nobody has dragged it", departs in one case.** While the app runs it is known, and a panel that was not dragged follows the font. Between two runs `KMainWindow` keeps the width without saying whose it was, so after a font that changed meanwhile the panel is as wide as it was, until its edge is dragged.
    *2027-01-01 (third reading):* **confirmed.** "If nobody has dragged it" cannot be read from what `KMainWindow` keeps, which is a width and no more. It is not impossible, only not kept: our group `[Panels]` has a note of each panel already, whether it is there, and whose width it was could be noted beside that. Nobody has decided to.
14. **Sections 3 and 6, `QFontMetricsF` in place of `QFontMetrics`, departs in the letter.** The latter rounds, and a text can then lack a part of a pixel, for which Qt cuts it. The sum is rounded up. And the binding needed two units and five callbacks, not three calls and one signal: section 3's occasions have to be heard.
    *2027-01-01 (third reading):* **confirmed.** `QFontMetrics` answers in whole pixels, and a text that lacks a part of one is cut. `0074` amendment 2 found the same in Breeze by another way.

**Settled on 2027-01-01 by `0072`, see below; what follows is kept as it was asked.** Open, and not settled by M3.AI: Left on an open folder. Qt closes it only while the list is at its beginning sideways, and otherwise goes to the folder that this one is in. Section 5 has the list follow the name, so deep in a tree Left leads out and closes nothing. Before this record it closed there, unless somebody had dragged the column wide. *Settled by* a ruling: have Left close an open folder wherever the list stands, which would be ours alone, or leave it as Qt has it. Until then: Qt's.

### 2027-01-01: by 0072 (litigated, motion 71; built the same day, M3.AP)

15. **Section 5, one more sentence:** "On an open folder the outward arrow brings the name into view and closes the folder, wherever the list stands (`0072`)." The outward arrow is Left, and Right in a list that reads from right to left. On every other row the arrow is Qt's, and a click on a branch still scrolls nothing. `KdeCurrentRowReveal::Name` says from now on: "The icon and the name. Also before the outward arrow closes a folder." The paragraph above, "Open, and not settled by M3.AI", is settled by it.

### 2027-01-01: by M3.AP

16. **Section 3, a closing is measured once it has been shown,** and not at the end of the turn that follows; this amends no. 11. With Breeze Qt shows for 250 ms how a folder closes, and has everything below it in two pictures meanwhile. Room that is given back then takes the rows above the folder sideways and not the pictures (seen in KWin; `0072`, amendment 3). So while the view animates the measurement waits, and so does the one after a rest. What a listing or a search brings is measured at once, as before: Qt lays such rows out anew anyway. Without animations nothing waits. This fills a gap.
    *2027-01-01 (third reading):* it holds for closings only. "While the view animates the measurement waits" says more than the code does: what waits is a measurement that is made anew, which a closing asks for (`adapter.rs`, `apply`), and the one after a rest. **An opening is measured at once, while Qt shows it.** Looked at in KWin with Breeze on 2027-01-01, a folder opened by Right whose longest name widens the column: the header and the rows down to that folder have the new width from the first picture on, and everything below has the old one until the animation is over. There the long name was still cut with its "…" and "Size" and "Modified" were in sight, for some 250 ms, while above they had gone off the edge. Names do not move, in either part; then the lower part changes in one step. The test is of a closing only. Whether an opening should wait as well is not decided.

### 2027-01-01: by 0074 (litigated, motion 73; built the same day, M3.AR)

17. **Section 3, what is around a text.** "and the cell's margins (`2 * (PM_FocusFrameHMargin + 1)`)" becomes: "and what the style asks for around a text in a cell (`QStyle::sizeFromContents` with `CT_ItemViewItem`, which is also what `sizeHintForIndex` gives)" (`0074` section 4). With Breeze a text may need up to 5 pixels more than the margins give, and a file of 1,023.9 KiB reads "1,02… KiB" today. The test is what is painted: every one of `widest_samples` is whole in the planned column, for each kind of value, in Breeze at 10 and at 14 points.

### 2027-01-01: by M3.AR

18. **Section 3, `Characters(n)`** gets what the style asks for around a text too, and not `QCommonStyle`'s margins alone, as no. 17 has it for the widest text (`0074`, amendment 3). "What is painted" is a test of its own: each of `widest_samples`, in the first, a middle and the last column, has to be painted as it is with room to spare. This fills a gap.
