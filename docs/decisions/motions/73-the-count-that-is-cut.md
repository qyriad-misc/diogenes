# Motion 73 — On KDE, what says how much of a folder a search shows, when "1 of 12,357 files" does not fit its cell?

(Raised by the builder of M3.AK on 2027-01-01: `0061` amendment 27, "Seen, and not changed". Facts read on 2027-01-01.)

## Question
*A search on KDE shows a folder because one file in it was found. Whoever extracts that folder gets all of it (`0019` D22, as Ark). The row is to say so, with "1 of 2 files" in its "Size" cell. From ten files on the cell shows "1 of …files". The number that is cut is the one that says how much more comes out. What should stand there?*

It has lasting shape: the words of one platform, how wide a column is that holds two kinds of text, and where a cell is cut.

## What happens today

| | | How it is known |
|---|---|---|
| a folder on the way to a find, up to 9 files in it | "1 of 9 files" in "Size", whole | **seen**: `docs/milestones/m3/kde-folder-on-the-way-deep.png`, opened by the drafter |
| the same, 10 files or more | "1 of …files": cut in the middle, and the total is what goes | the same picture, three rows; `0061` amendment 27 |
| tool tip, accessible description | the whole words, at any number | M3.AK's report; its test `search`; the tree dump in `docs/milestones/m3/kde.md` |
| right to left | "of 3 files 1", English words in a mirrored list | `kde-folder-on-the-way-right-to-left.png`; no translation exists to try |
| "Size" at 10 points, Breeze | 77 pixels, which "1 of 9 files" just fits | amendment 27 |
| the side panel, such a folder selected | "Files: 2" while the list shows one under it; nothing joins the two | `kde-folder-on-the-way-panel.png`, by the builder's account |

## What has been ruled

- **`0061` section 7 and amendments 1 to 7, 22 to 27:** the words are "{files} of {total} files" (`KdePartlyShownPlan::text`), in the "Size" cell, "which is empty today and in which Dolphin counts a folder's items", in the tool tip, and once in the accessible description. "The rule and the words are built together, never the rule alone: the words are what says that more comes out than is shown." Its "Revisit if": ""1 of 2 files" is taken for a size, or is cut in most languages." That has come true in English.
- **`0067` and `0062`:** "Size" is `WidestOfFormat`: as wide as the widest text of a size, and no wider than its title needs. Only the names' column is measured from what is in it (`0062` section 3), and M3.AI measured what that costs. M3.AK's row: "the words are to make no column wider".
- **The plan** says where a cell is cut (`elides`, `setTextElideMode`), for the whole list: in the middle, so that a name keeps its ending.
- **`docs/research/m3-kde-looked-at.md`, item 3, open with the owner:** "A folder has no size in the list, though the panel knows it. Ark shows it in the column ("7.8 KiB"), Dolphin a number of items or a size."

## The options

**(a) As built.** The tool tip and the description carry the number.
*Costs* nothing. *Against:* a tool tip is found by a resting pointer, and the keyboard has none; the cell is the one place `0061` gave the words so that they are *seen*.

**(b) Shorter words in the cell, the whole ones in the tool tip:** "1 of 12,357", or "1/12,357".
*Gives* room for five more digits. *Against:* without "files" it reads even more like a size or a page number; it is cut again from "100 of 12,357" on.

**(c) The total alone in the cell:** "12,357 files". The tool tip and the description keep "1 of 12,357 files".
*Gives* the number that matters, in the form Dolphin has in that column for any folder; beside a row that shows one file under it, it says by itself that there is more. Fits up to six digits at the width of "1 of 9 files". *Against:* it no longer says "of": whoever does not compare it with the rows below reads a plain count; and it is said only of folders on the way, so a found folder, or any folder outside a search, still has an empty cell, which makes the count look like a mark of something.

**(d) The column grows for these words** while a search shows them: the measure of "Size" includes them.
*Gives* the ruled words whole. *Against:* a second measured column (`0062` measured one, at about 10 ms a measurement with 99,000 rows); the column changes its width with each letter of a search; `0067`'s rule for "Size" gets a second clause; and M3.AK's row said no.

**(e) Cut the cell elsewhere:** at its beginning, "…12,357 files".
*Gives* the total. *Against:* `elides` is for the whole list today, so the plan would need it by column or by kind of text; what is cut differs by language.

## Proposition (a strawman, written to be attacked)
**Option (c).** On KDE the "Size" cell of a folder on the way to a find has the number of files in the whole folder, "{total} files"; the tool tip and the accessible description say "{files} of {total} files", as now. The plan has both texts, each with its `Because`. No column is measured for them, and no cell is cut differently. If the owner later wants every folder's cell filled (the open item of the review), this is its first case and not a special one.

## What a ruling must decide
1. Which option, or which mixture, and the exact words, with a plural rule (one file).
2. Whether the cell's text and the tool tip's are two fields of `KdePartlyShownPlan` or one with two forms; what check C-numbered holds them to their placeholders (`0061` amendment 26 has one for "both numbers in the text").
3. What stands in the cell when the total does not fit either (a folder of a million files), so that what is cut is never the number alone.
4. What macOS's half says, which `0061` keeps as "what is shown of it" until M8: nothing changes there unless the ruling says so.
5. Which package builds it, and the amendment to `0061`.

## Things the advocates should weigh
- Look at what Dolphin and Ark show in "Size" for a folder today, at their current tags, and in a filtered list: the research quoted above is from the review and was not re-read for this motion.
- The sentence of `0061` that the words exist so "that more comes out than is shown" is *said*: does a bare total say it?
- Right to left and translation: "{files} of {total} files" has two numbers and an order; "{total} files" has one.
- A screen reader hears the description, not the cell, unless it reads the row cell by cell; then it hears both.
- The side panel says "Files: 2" for the same folder. Whether the cell and the panel should use one word for one number.
- Sorting: the row says the words are "not part of the sort". A cell that looks like a count invites a click on "Size".

## Meanwhile
As built: the cell is cut from ten files on, and the tool tip and the description have the words whole.

## Not checked
Dolphin and Ark were not run or read for this motion. No translation was tried. Fonts other than Breeze's at 10 points were not measured. No screen reader was heard.
