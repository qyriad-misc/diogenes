# Motion 73, brief against: say how many more, not how many there are

**Summary.** The cell exists because on KDE more comes out of such a folder than the list shows, and "12,357 files" does not say that: it is the ordinary count of a folder, and it stays one even where nobody can compare it with the rows. It also fails the motion's own test, since its number is cut from 100,000 files in English, from 2,357 in German, and at 12,357 in a font of 14. I propose that the cell says the one thing that matters in the form that needs no words, **"+12,356"**, while the tool tip, the description and the cell's *spoken* name keep "1 of 12,357 files".

## What the proposition gets right

- The whole sentence does not fit, and a cell and a tool tip may have different texts. I keep both points.
- One number is better than two in a narrow cell, for cutting and for translation.
- No second measured column, and no cutting rule for one column. I agree, for the motion's reasons.
- The total is useful, and a bare total is more familiar than my form. I come back to that below.

## 1. A total does not say that something is missing

`0061` amendment 3 says what the cell is for: a folder on the way "hides files that will be extracted, and the 'Size' cell, the tool tip and the accessible description … is what says so". Amendment 26 turned it into a check, whose message ends "so nobody learns how much of it is hidden".

"12,357 files" is true of the folder with the search and without it. The motion answers that it stands "beside a row that shows one file under it". That asks somebody to count rows and compare, and it works only when the folder is open, short, and nearly empty.

It is also not "the form Dolphin has in that column for any folder". Dolphin writes "%1 items" ([kfileitemlistwidget.cpp, 26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemlistwidget.cpp#L74)), and its setting calls it the "content count". Ours counts files only, at every depth (amendment 23). A Dolphin user gets a familiar look with another meaning.

### Failure 1: KDE, most of a folder is found

`scans/` has 100 files, and 99 have "page" in their names. Search "page", select `scans`, "Extract Here". The hundredth is `notes-private.txt`.

| | The cell says | What one learns |
|---|---|---|
| Proposition | "100 files" | nothing, unless one counts 99 rows |
| Mine | "+1" | one comes along that is not in the list |

The fewer files are hidden, the less the total says, and the likelier it is that nobody thinks of them.

### Failure 2: KDE, a large archive, the folders closed

A search opens folders only up to 50,000 rows (`opens_folders_up_to`, `crates/diogenes-idiom-kde/src/standard.rs`). Above that they stay closed. The M3 review met this: in an archive of a million, "12" finds more than 50,000 rows and "the folders are not opened" (`m3-kde-looked-at.md`, W1). The list is then closed folders, each saying "1,000 files". There is no row underneath to compare with. Anyone can also close a folder by hand, with the same result. "+950" says it with the folder closed.

### Failure 3: the proposition's own future

It says that if every folder's cell is filled later, "this is its first case and not a special one". That is the worst case. `docs` with everything shown would say "5 files", and `src`, which brings 12,356 unseen files, would say "12,357 files", in one form. The warning would be gone and no test would fail. The owner's rule is "do not collapse channels that carry meaning". Until then it is odd the other way round: a folder *without* hidden files has an empty cell, and the one that hides some looks like the normal one.

With mine, a later "12,357 files" or "7.8 KiB" in every folder is a separate ruling, and "+" still means something.

## 2. It is cut as well

The motion says that (c) "fits up to six digits at the width of '1 of 9 files'". It does not.

**Run:** PySide6 6.12.0 on Qt 6.12.1, Breeze 6.8.4, Noto Sans, offscreen, a `QTreeWidget` with `ElideMiddle`. "Size" was made as wide as "1,023.9 MiB" and 6 pixels of margin: 77 at 10 points, as in our app, and 110 at 14. **This is not our app**, but it gives the cell of our picture, "1 of …files" from ten files on. The German and French words are my own. Script and pictures: `litigation/73against/` in the session's scratch directory (`w.py`, `w10.png`, `w14.png`, `w10r.png`).

| Text | 10 points | 14 points |
|---|---|---|
| "12,357 files" | whole | **"12,35…files"** |
| "100,000 files" | **"100,0…files"** | **"100,0…files"** |
| "1,000,000 files" | **"1,000…files"** | **"1,000…files"** |
| "2.357 Dateien" | **"2.35…eien"** | **"2.35…eien"** |
| "2 357 fichiers" | **"2 35…iers"** | **"2 35…iers"** |
| "1 of 12,357", option (b) | **"1 of…,357"** | whole |
| "12,356 more" | **"12,3…more"** | **"12,3…more"** |
| **"+12,356"** | whole | whole |
| **"+999,999"** | whole | whole |
| "+1,000,000" | "+1,0…,000" | whole |

- "1,000…files" for a million is worse than today's "1 of …files". Today's is visibly without a number. This one looks like a thousand.
- A hundred thousand entries is the size that `VISION.md` names.
- KDE's guidelines: "Leave enough room for strings to become 50% longer or more when translated" ([text and labels](https://develop.kde.org/hig/text_and_labels/)). "12,357 files" has no room left at 10 points. So any form with a word in it fails, my own first choice, "12,356 more", included.
- The same page asks for whole words "unless space is extremely limited (e.g. graph legends, table views)", and to make text "as short as possible without losing meaning". "+12,356" drops a word. "12,357 files" drops the meaning.

## 3. The alternative

| Where | Text |
|---|---|
| the "Size" cell, seen | "+12,356": the files in the folder that the search does not show |
| the same cell, spoken (`Qt::AccessibleTextRole`) | "1 of 12,357 files" |
| tool tip of the row; description of the name's cell | "1 of 12,357 files", as now |

```rust
// diogenes-plan/src/kde.rs
pub struct KdePartlyShownPlan {
    /// What somebody gets who selects such a folder.
    pub stands_for: KdeFolderOnTheWay,
    /// The whole sentence: "{files} of {total} files". In the tool tip, in the accessible description,
    /// and as what a screen reader says for the cell below.
    pub text: PlanMessage,
    /// The short form that is seen in the list. `None`: the list has no column of sizes.
    pub in_a_cell: Option<KdeFilesNotShownCell>,
    pub because: Because,
}

/// How many files a folder brings along that a search does not show: "+12,356".
pub struct KdeFilesNotShownCell {
    /// That of a size, where a folder has nothing. Not sorted by this, and no wider for it.
    pub column: ColumnId,
    /// "{not_shown}", written as an addition: with the locale's own plus sign.
    pub text: PlanMessage,
    /// Why it is a number without a noun: it has to fit where a size fits, in every language.
    pub because: Because,
}
```

```rust
// diogenes-realise-kde/src/collection/rows.rs
fn files_not_shown(&self, entry: EntryId) -> Option<String> {
    let ShownPart { files, of } = self.state.borrow().describing(entry).shown_part_of(entry)?;
    // `shown_part_of` answers only where files < of.
    Some(self.format.count_added(of - files))   // QLocale::positiveSign() + count
}
// cell(): DISPLAYROLE of that column        => the filled `in_a_cell.text`
//         ACCESSIBLETEXTROLE of that column => how_much_is_shown(entry), today's sentence
```

The store does not change: `ShownPart { files, of }` has both numbers. `QLocale::positiveSign` is in `crates/diogenes-kde-qt6c-sys` already.

**Screen readers** lose nothing. For a cell's name Qt takes `AccessibleTextRole` first and the displayed text only if that is empty ([itemviews.cpp, 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/accessible/itemviews.cpp#L1322)). So the tree should go on saying what M3.AK's dump has. The proposition would have the cell say "12,357 files" and its row "1 of 12,357 files".

**Right to left.** The sign belongs to the locale: CLDR gives Hebrew and Persian a left-to-right mark before the plus, and Arabic its own, and `QLocale` returns them (run). With the mark the cell reads "+12,356" in a mirrored list. Without it, English under `-reverse` reads "12,356+", the same known fault as "B 2".

## 4. What a ruling must decide

1. **Words:** "+{n}" in the cell, the sentence elsewhere. The cell needs no plural rule in any language. The sentence does, and that is a question for translation, as today: its total is at least 2 when one file is shown.
2. **Plan and check:** two fields, as above. Amendment 26's check stays as it is for `text`. Added: `in_a_cell.text` has `{not_shown}`, and its column is one that a list of the plan has. The proposition has to *weaken* that check for the cell, since its text no longer has both numbers.
3. **When it does not fit:** it holds to 999,999 hidden files at 10 points, which covers every search that finds something in an archive of a million, our largest measured size. Beyond that it is cut with a visible "…", and the sentence has it whole. I do not claim to solve that case. A person can widen the column.
4. **macOS:** nothing changes, and "+N" must not be copied there. A folder on the way `IsWhatIsShownOfIt` on macOS, so the hidden files do *not* come out.
5. **Who:** one small package after M3.AK: the two fields, the role, `count_added`, a test for the closed folder, and a picture at 10 and 14 points. The amendment to `0061` section 7 says: "the cell has the files not shown, as an addition".

## 5. What can be said against mine

- **"+12,356" in a column called "Size" is terse.** Somebody may wonder what is added. But the wondering is useful: it marks the row as unusual, and the tool tip on every cell of the row answers it. "12,357 files" raises no question and is misunderstood in silence. I found no KDE app that does this, and nobody has tried it on a person.
- **The total is gone from the cell.** It is in the panel ("Files: 12,357") as soon as the row is selected, which anybody does before extracting it. What no other visible place says without arithmetic is the difference.
- **The keyboard has no tool tip.** True of both. It has the cell, so the cell should carry the message and not the background fact.

If the judge finds the sign too terse, the next best is "12,356 more" in a "Size" column with a *fixed* wider width, not the proposition. It costs an amendment to `0061` and `0067`, but it says the right thing.

## Found on the way, for another row

In the same replica, **"1,023.9 KiB" is cut ("1,02… KiB") in a column of 77**, though the column is measured for "1,023.9 MiB". Breeze's own size for an item was 12 to 13 pixels more than the text, and `0062` section 3 adds 6. If our app does the same, a correct `WidestOfFormat` is some pixels wider. That would not save the proposition in German, or at 100,000 files.

## Not checked

Our app with either text; a Plasma session; a screen reader by ear; real translations; other fonts. Ark was read and not run: its model gives a folder a size in this column ([archivemodel.cpp, 26.12.0](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp#L73)), and by our own research it says nothing of a search there.
