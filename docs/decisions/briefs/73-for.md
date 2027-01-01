# Brief FOR motion 73: the cell says how many files the folder has, and a number is never cut

**Position.** On KDE the "Size" cell of a folder on the way to a find says what that row stands for, the number of files in the whole folder: "9,999 files", and where the noun does not fit, the number alone, "12,357". The tool tip and the accessible description keep both numbers, "1 of 12,357 files". The proposition as drafted does not survive measurement (its own example is cut), so I add one shorter form, which needs no new column measure, no new elision and no delegate.

## What I changed in the proposition

1. **A second, shorter form: the number alone.** The motion says that "{total} files" "fits up to six digits at the width of '1 of 9 files'". **That is wrong.** It fits up to four.
2. **A plural for both texts.** A total of 1 happens, and so does a shown count of 0.
3. **The check asks different things of the two texts.** As `0061` amendment 26 is written, it would refuse "{total} files".

Option (c) is otherwise kept: the total in the cell, both numbers elsewhere.

## What was measured

Qt 6.12.1 with the Breeze 6.8.4 style, offscreen, PySide6, Noto Sans at 10 points, a `QTreeView` with `ElideMiddle`. For each text I narrowed the column until the painted cell changed. "Size" is 77 pixels wide (`0061` amendment 27).

| Text | Narrowest column that shows it whole | At 77 |
|---|---|---|
| "1 of 9 files" / "1 of 10 files" | 74 / 82 | whole / cut, as amendment 27 saw in the app |
| "9,999 files" | 74 | whole |
| **"10,000 files", "12,357 files"** | **81** | **cut** |
| "999,999 files" | 89 | cut |
| "12.357" alone, as German groups it | 53 | whole |
| "9,999,999" alone | 71 | whole |
| "1 of 12,357" (option b) | 80 | cut |
| "1/12,357" (option b) | 65 | whole |
| "99 Dateien" / "12.357 Dateien" | 78 / 104 | cut / cut |
| "999 fichiers" | 82 | cut |

The first row reproduces what was seen in the app, which is my control for the others. Not checked: our app with these texts, other fonts, and the width of "Size" in a German or French locale; the 77 is from the English run.

Two things follow. The bare strawman moves the defect from ten files to ten thousand, and in German, if "Size" is about as wide there, to about a hundred. And **no wording that has a noun can be relied on in every language**, so the ruling has to say what happens when the noun does not fit. The motion's question 3 is the centre of the matter and not an edge case.

## What KDE's own apps show, read at v26.12.0

**Dolphin already answers this question, and its answer is the total.**

- Its "Size" shows "%1 items" for a folder ([`kfileitemlistwidget.cpp`, 66–79](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemlistwidget.cpp#L66)), and `ContentCount` is the default of `DirectorySizeMode` ([`dolphin_contentdisplaysettings.kcfg`](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/dolphin_contentdisplaysettings.kcfg#L9)).
- Dolphin has our very row. With a filter on, it keeps "an expanded folder that doesn't pass the filter but sees a filter-passing child just below" ([`kfileitemmodel.cpp`, 1184–1187](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemmodel.cpp#L1184)).
- That row's count comes from a walk of the directory on the disk, which is never given the filter ([`kdirectorycontentscounterworker.cpp`, from 27](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/private/kdirectorycontentscounterworker.cpp#L27)). So by its source a folder on the way, in a filtered Dolphin, shows the number of *everything* in it.

**Ark shows the total too, as a size.** Its model adds up everything in a folder ([`archivemodel.cpp`, `traverseAndComputeDirSizes`](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp#L821)). In our run of Ark, `docs` kept "1.5 KiB", "the size of all of it", during a search (`docs/research/kde-idiom-rules.md`).

Neither says "x of y". A KDE user has learnt that a folder's "Size" is about the whole folder, filtered or not.

*Against me:* Dolphin counts direct children, and "items"; we count files at any depth (`0061` amendment 23). I keep "files": our number is another one and should not borrow Dolphin's word. I read these sources and did not run a filtered Dolphin.

## Why it is right, apart from Dolphin

**The cell should state what the row stands for.** Since `0019` D22 this row *is* the whole folder. "What do I get if I extract this?" has one answer, 12,357 files. "1 of 12,357" answers another question, how far the search has hidden the folder, and spends its first and safest characters on the number that matters less. KDE's guidelines say "Front-load the most important information" ([Text and labels](https://develop.kde.org/hig/text_and_labels/)).

**As built, the important text is in the tool tip only.** KDE says: "Don't put any truly important text in a tooltip that appears on hover" ([Inline help and tooltips](https://develop.kde.org/hig/displaying_content/#inline-help-and-tooltips)). `0061` amendment 3 says that these words are "not an ornament on KDE". Together they exclude option (a). They do not forbid the tool tip as the place of the *fuller* wording, once the number is in view.

**One number, one place, two readings that agree.** The panel says "Files: 2" for the selected folder while the cell says "1 of 2 files". With this design the cell says "2 files", and the panel needs no change.

**It holds still.** While somebody types, "{files}" changes with each letter and "{total}" does not. Only the number that is a fact about the archive stays in the column.

## The design

```rust
// diogenes-plan/src/kde.rs
pub struct KdePartlyShownPlan {
    /// What somebody gets who selects such a folder.
    pub stands_for: KdeFolderOnTheWay,
    /// What its cell says, and in which column. `None`: no list of the plan has sizes.
    pub in_a_cell: Option<KdeWholeFolderCell>,
    /// Both numbers: the tool tip of every cell of the row, and the accessible description of the one with the icon.
    pub in_full: KdeCountWording,          // “{files} of {total} file”, “{files} of {total} files”
    pub because: Because,                  // kde.filter.folder-on-the-way-is-whole
}

/// How many files the folder has, shown or not: what comes out if it is extracted.
pub struct KdeWholeFolderCell {
    pub column: ColumnId,                  // size
    pub words: KdeCountWording,            // “{total} file”, “{total} files”
    /// Instead of `words`, where those are wider than the column is planned to be. A number that is cut is another number.
    pub where_the_words_do_not_fit: PlanMessage, // “{total}”
    pub because: Because,                  // kde.filter.folder-on-the-way-counts-all
}

/// The same as `WindowsCountWording`. Chosen by `{total}`.
pub struct KdeCountWording { pub one: PlanMessage, pub other: PlanMessage }
```

**Choosing the form needs no new binding.** `width_of_widest_text(ui, &[String])` exists in `tree_columns.rs` and gives the column a text needs, in the view's font and with the style's margins. "Size" is already planned with it.

```rust
// diogenes-realise-kde, when the text of such a cell is made
let words = fill(wording.for_count(total), …);
let fits = view.width_of_widest_text(ui, &[words.clone()])? <= planned_width_of_size;
if fits { words } else { fill(&cell.where_the_words_do_not_fit, …) }
```

- It compares with the **planned** width, not with one that somebody dragged. So the text does not change under the pointer. Who drags "Size" narrower than planned cuts this cell as they cut "11.7 KiB".
- It measures one short string, for cells that are painted and are folders on the way, and the answer can be kept by total until the font changes. It is not `0062`'s measurement over rows, and the column's width never depends on it. "No column wider" is kept to the letter.
- `elides` stays one setting for the whole list.

**Conformance**, in place of amendment 26 for KDE: `in_full` has `{files}` and `{total}`; each form of the cell has `{total}`; the column is one that a list has. The short form is *nothing but* `{total}`, so nothing can be added to it that would bring the cut back.

**The plural is needed.** The store's own test has the case: a search for "only" finds an empty folder in `x`, and `x` is `(0, 1)` (`crates/diogenes-store/tests/folders_on_the_way.rs`). Today that reads "0 of 1 files".

## Two worked examples

**1. `deep.zip`: twelve levels, 12,345 more files in the first. Search "level-12".**

| Row on KDE | Today | Ruled so | Tool tip and description |
|---|---|---|---|
| `project-root` | "1 of …files" | **"12,357"** | "1 of 12,357 files" |
| `main-module` (10 files) | "1 of …files" | "10 files" | "1 of 10 files" |
| `migrations` (2) | "1 of 2 files" | "2 files" | "1 of 2 files" |
| `deepest-folder` (nothing hidden) | empty | empty | none |

Selecting `project-root` shows "Files: 12,357" in the panel: the same number as in the cell.

- **GNOME:** one list of finds (`0061` section 1). `project-root` has no row, and nothing changes.
- **Windows:** the same. "No folder on the way" is ruled, so there is no cell to fill.
- **macOS:** a tree, but there the folder stands for `IsWhatIsShownOfIt`. Extracting `project-root` gives *one* file, so "12,357 files" would be a false promise, and "1 of 12,357 files" is the true statement. `MacosPartlyShownPlan` stays as it is until M8.Mac-b looks.

That difference is the best argument for the rule: **the cell says what the row stands for.** Where the rule of the row differs, the words should differ. One sentence for both hid that.

**2. `motion.zip`: `docs/a.txt`, `docs/deep/b.txt`. Search "b.txt", select `docs`, "Extract Here".**

- **KDE:** the cell says "2 files" above one visible file; two files arrive.
- **macOS:** "1 of 2 files"; one arrives.
- **GNOME and Windows:** only `b.txt` has a row; one arrives.

## Real costs

1. **A bare total does not say "and some are hidden".** It says how much there is; the hidden part is an inference from the rows below. In a closed folder or a long list nobody can count them. I accept this because what can surprise here is the *amount* that comes out (`0061` amendment 5), and the amount is what is now legible. The relation is one hover away, and is in the description for a screen reader.
2. **Two forms in one column:** "12,357" above "10 files". A bare number under "Size" is less clear than one with a noun. But every size in that column has a unit, down to "2 B", so no size looks like it. And a wrong reading of a whole number is better than "1 of …files", which has nothing to read.
3. **In languages with longer nouns the short form comes early,** in German perhaps from 99 files. That is the price of a column that may not grow. Every other wording with a noun meets the same wall sooner, and "1/12,357" has no noun in any row.
4. **The count is only on folders on the way.** A found folder's cell is empty. That was so before, and the owner's open item in `m3-kde-looked-at.md` could fill the rest later with this same plan type.
5. **It looks sortable and is not.** "1 of 9 files" had that flaw too. Dolphin does sort folders by this count; whether we should belongs with that open item.

## Objections

**"'1/12,357' fits, and keeps both numbers."** It does, and it is the best of the rest. But it is cut again as the shown count grows, and it has no word in any row, so "1/12" under a heading "Size", beside dates, has to be decoded everywhere and not only where space runs out.

**"Then keep '1 of 9 files' where it fits, and fall back only after that."** The same field could carry it. I advise against it: the first number of the cell would be the *shown* files in one row and *all* files in its parent, and a cell would change its meaning when a letter is typed. Both of my forms state one fact.

**"Cut at the beginning: '…12,357 files'."** That needs elision by column, which Qt's view does not offer (`setTextElideMode` is the whole view's). And where the noun comes first, as in many translations, it cuts the number.

**"`0061` chose 'of' so that the row says more comes out than is shown."** It chose it on the condition that it can be read. Its "Revisit if" names this failure, and it has happened in English. The full sentence survives in both places where there is room for it.

**"From right to left?"** One number and one noun cannot come out as "of 3 files 1". The short form has nothing to put in order.

## What the ruling would say

1. The cell: "{total} file" or "{total} files"; "{total}" where those are wider than the planned column.
2. `in_full` and `in_a_cell` are separate fields, each with its plural, held by the check above.
3. A total that does not fit: the noun goes, never a digit. Beyond 9,999,999 files the number itself would be cut at 77 pixels; that is ten times the largest archive our scale session has.
4. macOS: unchanged. GNOME and Windows: no such row.
5. A small KDE package of its own after M3.AK, and an amendment to `0061` section 7 and its amendments 22, 26 and 27. **Done** means seen at 9, 10, 9,999, 12,357 and 1,000,000 files, with a larger font, from right to left, and with the tree dumped.
