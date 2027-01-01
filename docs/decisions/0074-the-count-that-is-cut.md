# Decision 0074: On KDE the cell of a folder on the way to a find says how many files it has that the search does not show, "+12,356", and the whole sentence is said where there is room for it

## Status

Decided 2027-01-01; litigated (motion 73; briefs `briefs/73-for.md`, `briefs/73-against.md`). For the brief against, with a plural and a mended column width, each of which comes from what one of the briefs found.
Amends `0061` section 7 and its amendments 22, 26 and 27, and one sentence of `0062` section 3 (section 4 here). Built on 2027-01-01 (M3.AR), with the amendments at the end.

| The motion asks | Ruling |
|---|---|
| 1. Which option, which words | none of (a) to (e). The cell: "+12,356", the files that are not shown. Elsewhere: "1 of 12,357 files", as now, and "0 of 1 file" where there is one |
| 2. One field or two; the check | two. Amendment 26's check stays for the sentence, and the cell gets one of its own |
| 3. When it does not fit | it does, up to 999,999 files at 10 points, and to 9,999,999 once the column is mended. Beyond that it is cut, and the sentence has it |
| 4. macOS | nothing changes, and "+12,356" must not be copied there |
| 5. Who | a small package, **M3.AR**, after M3.AO and before M3.AL |

## Decision

### 1. What is said where

| Where | `docs` with 2 files, 1 shown | 12,357 files, 1 shown | 1 file, none shown |
|---|---|---|---|
| the "Size" cell, seen | "+1" | "+12,356" | "+1" |
| the same cell, to a screen reader (`Qt::AccessibleTextRole`) | "1 of 2 files" | "1 of 12,357 files" | "0 of 1 file" |
| tool tip of every cell of the row; accessible description of the cell with the icon | the same sentence | the same | the same |

- The number is `of - files` of `ShownPart`. The store does not change. Where `shown_part_of` is `None`, the cell is empty and nothing is said, as now.
- It is written with the locale's own sign: `QLocale::positiveSign()` and then the count as counts are written. The sign is not a "+" in our source, because Hebrew, Persian and Arabic have a mark of direction in front of it, without which it ends up on the wrong side of the number.
- There is no noun and no second form for narrow columns.
- It takes no part in sorting and makes no column wider. `elides` stays one setting for the list.

### 2. The plan

```rust
// diogenes-plan/src/kde.rs
pub struct KdePartlyShownPlan {
    /// What somebody gets who selects such a folder.
    pub stands_for: KdeFolderOnTheWay,
    /// The whole sentence: "{files} of {total} files". In the tool tip of every cell of the row, in the accessible description of the
    /// one that has the icon, and what a screen reader is told in place of the short form below.
    pub text: PlanMessage,
    /// The same where `{total}` is one: "{files} of {total} file". Then none is shown.
    pub text_of_one: PlanMessage,
    /// The short form, which is seen in the list. `None`: no list of the plan has such a column.
    pub in_a_cell: Option<KdeFilesNotShownCell>,
    pub because: Because,                  // kde.filter.folder-on-the-way-is-whole
}

/// How many files a folder brings along that the search does not show.
pub struct KdeFilesNotShownCell {
    /// That of a size, where a folder has nothing. It is not sorted by this, and gets no wider for it.
    pub column: ColumnId,
    /// "{more_files}": those that are not shown, written as an addition with the locale's own sign, "+12,356".
    pub text: PlanMessage,
    pub because: Because,                  // kde.filter.folder-on-the-way-brings-more
}
```

- `KdePartlyShownPlan::column` goes; it is `in_a_cell.column` now. `KdePartlyShownRule` is divided likewise; `in_the_column_of: CellValueType::ByteCount` moves into the cell's rule.
- The new `Because` says: "The cell has only the number of files that come along unseen, because it has to fit where a size fits, in every language." It cites this record and Klipper, and Merkuro once it is released (below).
- An app that wants other words changes `text`. `{files}` and `{total}` are filled there too.

**Conformance**, in place of amendment 26 for KDE:

1. `text` and `text_of_one` each have `{files}` and `{total}`. This is today's check.
2. `in_a_cell.text` has `{more_files}`, or else both `{files}` and `{total}`. The message: *"“{says}” in the cell of a folder that a search shows in part does not say how many files are not shown, so the folder looks like one that is shown whole"*.
3. `in_a_cell.column` is one that a list of the plan has.

With each, a test that breaks a plan. macOS keeps its plan and its check as they are.

### 3. The realiser

```rust
// diogenes-kde-toolkit/src/format.rs
impl KdeLocaleFormat { /// `QLocale::positiveSign()`, and the count after it.
    pub fn count_added(&self, count: u64) -> String; }

// diogenes-realise-kde/src/collection/rows.rs, `cell()`
DISPLAYROLE        of in_a_cell.column => the filled `in_a_cell.text`, else the cell's own text
ACCESSIBLETEXTROLE of in_a_cell.column => `how_much_is_shown(entry)`, else Unset
TOOLTIPROLE, ACCESSIBLEDESCRIPTIONROLE => as now
```

Qt takes `AccessibleTextRole` for a cell's name first, and the displayed text only where that is empty. So the accessibility tree stays as M3.AK dumped it, and `verify kde` goes on finding "2 of 3 files".
When M3.AL comes, `{more_files}` is one more `PlanArgument`, and an amount; what `verify` lets stand for it has to take the sign as well.

### 4. "Size" is too narrow for some sizes today, and is mended first

Found by the brief against, and **seen in our app** by me: a file of 1,023.9 KiB reads "1,02… KiB" in a column measured for "1,023.9 MiB". `width_of_widest_text` adds `2 * (PM_FocusFrameHMargin + 1)` = 6 pixels to the text. With Breeze a text may need up to 5 more, and which one does depends on fractions of a pixel, not on which is longer.

- `0062` section 3, "and the cell's margins (`2 * (PM_FocusFrameHMargin + 1)`)" becomes: "and what the style asks for around a text in a cell (`QStyle::sizeFromContents` with `CT_ItemViewItem`, which is also what `sizeHintForIndex` gives)". The builder may reach that number in another way.
- **The test is what is painted:** every one of `widest_samples` is whole in the planned column, for each kind of value, in Breeze at 10 and at 14 points.
- In the replica that makes "Size" 83 pixels at 10 points, where it is 77. That is the format's own widest text shown whole, as `0062` and `0067` rule it, and not a column made wider for the words of a search.
- A commit of its own, before the rest. It is a fault whether or not anybody searches.

### 5. The package

**M3.AR What a folder on the way brings along** (S). `crates/diogenes-plan/src/kde.rs`, `crates/diogenes-idiom-kde`, `plans/kde/`, the baked test plans; `crates/diogenes-kde-toolkit/src/{format,tree_columns}.rs`; `crates/diogenes-realise-kde/src/collection/{rows,adapter}.rs`. After M3.AO, which is being built in the same realiser, and before M3.AL, which goes through every argument.

**Done** means, looked at in the app:

- `deep.zip` of M3.AK, searched for "level-12": `project-root` says "+12,356", `migrations` "+1", `deepest-folder` nothing. At 10 and at 14 points.
- A closed folder on the way says the same as when it is open.
- `-reverse`, and a test of `count_added` for `he_IL` and `ar_EG`, whose first character is the mark.
- The tree dumped: the cell's name is the sentence. The pointer at rest: the tool tip is the sentence.
- A folder with one file and an empty folder in it, and a search that finds only the empty one: "+1" in the cell, "0 of 1 file" in the tool tip.
- The picture with 1,023.9 KiB, whole.

`0061` gets an amendment: section 7, "The words stand in the "Size" cell" becomes "The cell has the files that are not shown, as an addition; the words are in the tool tip, the accessible description, and what a screen reader is told of the cell (`0074`)"; amendments 26 and 27 point here.

## Why

**The cell is there to say that more comes out than is seen.** `0061` amendment 3 gives it that purpose, and the owner's choice of D22 made it necessary. A total does not say it. "100 files" over ninety-nine found ones is what the folder would say without a search, and the hundredth is the file nobody thinks of. In a closed folder there are no rows to compare with at all, and above 50,000 finds all folders stay closed. The fewer files are hidden, the less a total tells and the more "+1" does.

**The total is said already, the difference is not.** The panel says "Files: 12,357" as soon as the row is selected. What can be read nowhere without hovering or subtracting is how much of it is out of sight.

**It leaves the open question open.** Whether every folder should show a count or a size is with the owner (`m3-kde-looked-at.md`, question 3). If that is said yes, a bare total on the way to a find would look like that of any folder, and the sign that something is hidden would vanish without a test failing. `CLAUDE.md`: "Do not collapse channels that carry meaning."

**KDE writes it so.** Neither brief knew this, and the brief against counted its absence against itself. Klipper, which every Plasma has, shows "+%1", "Indicator that there are more urls in the clipboard than previews shown". Merkuro, KDE's calendar, has on its main branch a button "+%1" in a day without room for all its events, described to translators as "number of events that are not shown", and gives a screen reader the long form, "Show %1 more entries". That is the same meaning, the same form, and in Merkuro the same division between what is seen and what is spoken. Neither is a cell of a list, and that much is still new.

**It fits, without a rule for when it does not.** No noun is short enough in all languages: "2.357 Dateien" is cut at 10 points and "12,357 files" at 14. The brief for answers with a second form, chosen by measuring. Then the same column has "12,357" over "10 files"; and the function it would measure with is wrong by the very pixels of section 4, so it would call "1 of 10 files" whole where the app cuts it.

**Why not "12,356 more".** It reads better, and was my first thought for small numbers, with "+12,356" where it does not fit. It is cut from five digits on, so it needs the second form and the measuring, for the sake of a word that the tool tip has.

**Why the plural.** KDE's guidelines ask for it "for any text that refers to a number", and the case exists: a search that finds an empty folder beside one file gives `(0, 1)` in the store's own test.

## What was checked

| Claim | How | Found |
|---|---|---|
| Which texts are cut at 77 pixels (10 points) and 110 (14) | **run**: PySide6 6.12.0, Breeze 6.8.4, Noto Sans, offscreen, `QTreeWidget`, `ElideMiddle`; the ink of each cell compared with that of the uncut text | the table below |
| The replica is like our app | **run**: `archiver-kde` of 2027-01-01 in `tools/headless-run --desktop kde` with a ZIP of three sizes; and M3.AK's picture | the same in all four: "1 of 10 files" and "1,023.9 KiB" cut, "1 of 9 files" and "1,023.9 MiB" whole |
| Dolphin: "%1 items" in "Size"; a folder that only leads to a find stays; the count walks the disk | read at [v26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemlistwidget.cpp), [model](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemmodel.cpp), [counter](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/private/kdirectorycontentscounterworker.cpp) | as the brief for says |
| KDE apps with "+N" for what is not shown | searched the sources of six apps | [Merkuro](https://invent.kde.org/pim/merkuro/-/blob/master/src/calendar/qml/MainViews/DayGridViewForeground.qml) on its main branch, read 2027-01-01 (commit 3916fe8); **not in v26.12.0**, whose file of that name does not have it; [Klipper](https://invent.kde.org/plasma/plasma-workspace/-/blob/v6.6.6/klipper/declarative/qml/UrlItemDelegate.qml#L99), at v6.6.6 and v6.8.4. None in Dolphin or Ark |
| A cell's name is `AccessibleTextRole` first | read, [itemviews.cpp, 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/accessible/itemviews.cpp) | true |
| The guidelines: nothing important in a tool tip alone; room for 50 % more; plurals | read, [tooltips](https://develop.kde.org/hig/displaying_content/#inline-help-and-tooltips), [text](https://develop.kde.org/hig/text_and_labels/) | as quoted |
| `QLocale`'s sign | run, Qt 6.12 | "+" in English, German and French; U+200E before it in Hebrew and Persian, U+061C in Arabic. `QLocale_PositiveSign` is bound |

| Text | 10 points, 77 | 14 points, 110 | Whole at 10 points from |
|---|---|---|---|
| "1 of 10 files" | cut | whole | 81 |
| "1 of 12,357" | cut | whole | 79 |
| "12,357 files" | **whole** | cut | 75 |
| "100,000 files" | cut | cut | 88 |
| "12,356 more" | cut | cut | 88 |
| "+12,356" | whole | whole | 54 |
| "+999,999" | whole | whole | 67 |
| "+9,999,999" | cut | whole | 78 |

**Misstatements in the briefs**

- **For:** "12,357 files" is cut at 77 pixels and needs 81. It is whole from 75. The brief looked for the width at which the painted cell *changes*; below some width Breeze moves a whole text by a few pixels before it cuts it. I made the same mistake at first. So its second form would begin at a hundred thousand files, and not at ten thousand.
- **For:** `width_of_widest_text` tells whether a text fits. It does not, by up to 5 pixels (section 4).
- **For:** "no new binding … and no delegate" is true, but the rows that fill a cell have neither the view nor its columns, so the test of fit needs more than the few lines shown.
- **Against:** "I found no KDE app that does this". Klipper does, and Merkuro's next version, though neither in a list.
- **Against:** the sentence's "total is at least 2 when one file is shown". True, and it leaves out the folder of which none is shown.
- **The motion:** a total "fits up to six digits". Five at 10 points, four at 14. Both briefs say that it is wrong.

**Not checked:** our app with "+12,356"; a Plasma session; a screen reader by ear; a real translation; a font other than Noto Sans; a filtered Dolphin, which was read and not run.

## What the losing side got right

- **The cell should state what the row stands for.** The row is the whole folder, and a KDE user knows from Dolphin and Ark that "Size" of a folder is about all of it, with a filter or without. "+12,356" under "Size" is not that, and somebody may take it for a growth in size or ask what is added to what.
- **It holds still.** A total is the same while somebody types; the difference changes with each letter.
- **One number in two places.** With a total the cell and the panel's "Files: 12,357" agree at a glance. Now one has to add.
- **No form with a noun can be relied on,** and so a ruling has to say what happens when the noun does not fit. This is why there is none.
- **The rule of the row decides the words of the row.** On macOS a folder on the way is only what is shown of it, and a number of files that come along would be false there.
- **The plural**, which is taken over.

## Consequences for other areas

- **`0061`**: the amendment of section 5. Its "Revisit if", third bullet, is answered for KDE.
- **`0062` and `0067`**: `WidestOfFormat` means what it says only when section 4 is built. Dates are measured by the same function.
- **M3.AL (`0065`)**: `{more_files}`, `{files}` and `{total}` are arguments of these slots.
- **macOS (M8.Mac-b)**: `MacosPartlyShownPlan` stays. If M8 finds that such a folder is whole there too, this record is where to look for a short form; if not, never "+N".
- **GNOME and Windows**: nothing. They have no such row.
- **A count or size for every folder in KDE's list** (open with the owner): a folder on the way keeps "+N", or shows both; it must not show the bare total alone.
- **Actions that destroy (later)**: their question still gives the number of everything.
- **`docs/research/kde-idiom-rules.md`** should be given: "+%1" in Merkuro and Klipper; and that a right-aligned cell in Breeze is moved before it is cut, so that whether a text is whole has to be seen from its ink and not from a change in the picture.

## Deferred / open

1. **Whether people understand "+12,356" under "Size".** *Settled by* the owner, on Plasma, with `deep.zip` and without being told. Until then as ruled; `in_a_cell.text` is one line of the rule.
2. **What a screen reader says of the row.** The sentence is now in the name of one cell and the description of another, as before this ruling. *Settled by* Orca in M3's reading.
3. **More than 9,999,999 files unseen.** It is cut, with a "…" that can be seen, and the tool tip has it. *Settled by* an archive of that size turning up.
4. **Why Breeze needs up to 5 pixels more for some texts.** Seen and not explained. *Settled by* the builder, if the style's own size does not mend it.

## Revisit if

- Somebody takes "+12,356" for a size, or asks what it means and the tool tip does not answer it. First to try: "{more_files} more" in the cell with a fixed, wider "Size"; then the brief for's total.
- Somebody extracts such a folder and is surprised by files they did not see, although the cell said "+N".
- The owner wants every folder's cell filled.
- Dolphin or Ark begins to say in a filtered list how much of a folder is hidden.
- KDE's apps give up "+N".
- D22 of `0019` is changed, and a folder on the way is no longer the whole folder.

## Amendments

Nothing above this heading was changed but the last sentence of the first paragraph.

### 2027-01-01: as built (M3.AR)

What was run and seen is in `docs/milestones/m3/kde.md`, "What a folder on the way brings along".

1. **Section 4 is built by the style's own size,** and no other way was needed. "Size" is 83 pixels wide at 10 points, where it was 77, and 116 at 14, where it was 110; "Modified" 125 for 119, and 178 for 172. "Packed Size" stays 102 and 136, since its title is wider. In the app a *date* was cut too: at 14 points "12/28/26 10:58 AM" read "12/28/2…0:58 AM". The binding got one unit more for it, `QStyleOption` with `QStyleOptionViewItem`. This departs from nothing.
2. **Deferred 4 is settled.** Breeze takes the pixels that a cell lacks from its own margin, and works out how many the text can spare from a width that Qt has rounded to whole pixels. A text that was rounded down then lacks a part of a pixel and is cut (`docs/research/kde-idiom-rules.md`, "Why Breeze cuts a text that has room"). It is a fault of Breeze's, and a column as wide as the style asks for never meets it.
3. **Section 4, a column of `Characters(n)`** has the style's pixels around its characters too. It had the same margins, and the section says "a planned column width". This fills a gap.
4. **Section 1, on which side of the number the sign stands.** "Hebrew, Persian and Arabic have a mark of direction in front of it, without which it ends up on the wrong side of the number" holds as it is written for Hebrew and Persian: U+200E, and the sign is to the left. **Arabic has U+061C, a mark from right to left, and with it the sign is to the right of the number,** in a window from right to left and in one from left to right. So the mark is what puts it there, and not what keeps it from there. It is the locale's own way and was left so; no reader of Arabic was asked. This corrects a statement and changes nothing that was ruled.
   *2027-01-01 (third reading):* "Arabic has U+061C" is true of `ar_EG`, which was run, and not of Arabic. In Qt 6.12.1, whose locales are those of CLDR 48.2, U+061C is in the 21 Arabic locales that write Arabic-Indic digits, among them those of Egypt, Saudi Arabia, Iraq and Syria. The seven that write Latin digits, `ar_001`, `ar_AE`, `ar_DZ`, `ar_EH`, `ar_LY`, `ar_MA` and `ar_TN`, have U+200E as Hebrew does, and the sign to the left. The code asks the locale and is right for each. The list, and what was run: `docs/research/kde-idiom-rules.md`, ""+N" for what is not shown".
5. **English from right to left (`-reverse`) reads "12,356+",** as "11.7 KiB" reads "KiB 11.7" there. English has no mark. Nobody has that window who has not asked for it, and in the locales that are read so the sign is where the locale has it.
6. **Deferred 2 is settled as far as it can be without ears.** Orca 51.1 hands the voice, for each such row, "source-tree expanded", "1 of 11 files", "1 of 11 files": the description of the first cell and then the name of the second. Nothing of "+10". **So the sentence is said twice,** as it was before this record. Whether that is to be said once is open: the description is what is left if "Size" is hidden, and the name is what somebody gets who goes to that cell alone (`docs/milestones/m3/kde-brings-along-orca.txt`).
7. **Deferred 1 is open.** The picture to show without a word is `docs/milestones/m3/kde-brings-along-ordinary.png`.
