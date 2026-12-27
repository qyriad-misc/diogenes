# Motion 65 — Which record gives way where the ruling on measures meets those on columns?

Due before: M3.AI (KDE's name column), which writes `rows_looked_at`; and M3.AM (measures), which writes the check

(Found on 2026-12-27 by the agent that put `0064` into the roadmap. `0043` is of the day before, `0062` and `0064` of the same day, and `0064` says of `0043` and `0062`: "unchanged". Read in the code on 2026-12-27; nothing was run.)

## Question
*`0064` says that a realiser has no number that somebody chose, and that a width of text is never in pixels. `0043` and `0062` give realisers such a number, and leave such widths. Whose text changes?*

It needs lasting shape, since M3.AI and M3.AM would each build one of two texts. **Most of it is a mend.** Points 2 and 3 have a real alternative; 1, 4, 5 and 6 have been given words below that a judge can confirm without a brief.

## The six points: what is ruled, and what the code has (read)

**1. The fallback of 16 characters.** `0043` section 3 and `0062` section 3: a plan that asks for `WidestOfFormat` where a format has no widest text "is reported", and the column gets `Characters(16)`. The realiser does that.
- GNOME: `WITHOUT_A_WIDEST`, `crates/diogenes-realise-gnome/src/collection/cell.rs:157`, used in 137 and in the message in 109. KDE: not built.
- By `0064` section 1 it is a choice (kind 3), and "a realiser has neither".
- **`0064`'s check would not catch it on GNOME.** It gets to `set_width_chars` (line 144) through a variable, which section 5 says the check cannot see. So nothing forces an answer, which is a reason to rule it.
- `0062` section 2 has a second `Characters(16)`, given by the *resolver* where the table has no row. That one is in a plan, and is no part of this.

**2. Column widths on macOS and Windows.** Numbers in points and effective pixels: `COLUMN_WIDTHS` in `crates/diogenes-idiom-macos/src/standard.rs:1532` and `crates/diogenes-idiom-windows/src/standard.rs:1389`; `width: u32` in both column plans (`macos.rs:724`, `windows.rs:612`).
- `0062` "Consequences": M8.Mac-b and M8.Win-c look; "Until then their numbers stay … and are called estimates."
- `0064` section 2, of `_pt` and `_epx`: "**Never how wide text runs**".
- `0064` section 7 also has: "Relations can be stated now, since they are true unseen."

**3. `rows_looked_at: 1000`.** A field of `KdeColumnWidth::Contents` (`0062` section 1). Its gate lowers it in the rule table if one measurement takes more than 16 ms.
- By `0064` section 1, "a cost" is mechanism and stays in the realiser. But "the first that fits is taken", and kind 2 comes before kind 4: **the toolkit has this number under a name.** It is `QHeaderView::resizeContentsPrecision`, 1000 unless somebody sets it.

**4. `narrowest_screen`, 360 × 294.** `0064` section 2 documents it as "The smallest screen that everything has to fit."
- `0043`, ruling 5: "The *list* has to be usable at 360. That is no promise about the rest of the window." And the list does not *fit* there: it runs over by 37 pixels, on purpose.

**5. What `0064`'s table left out.** The table speaks of "12 and 6 on GNOME", so by kind it does cover `SPACING` in `cell.rs` and `ROW_MARGIN`; it names no places, though. What it has not at all is `MARK_SIZE` and the waits. Every number that lays out or waits in the two realisers and that its table does not name one by one, without tests:

| Number | Where | Kind by `0064` section 1 |
|---|---|---|
| `SPACING` 6 | GNOME `collection/cell.rs:312`; used in 203, 212 | 3, `related_px` |
| `ROW_MARGIN` 12, and half of it | GNOME `job/report.rs:105`; used in 113 | 3, `groups_px` and `related_px` |
| `SPACING` 12, and half of it | GNOME `prompt/job.rs:270`; used in 112, 138 | 3, the same two |
| 12, written out | GNOME `facts.rs:108-111`, `window.rs:528`, `column_commands.rs:124-127, 134` | 3, `groups_px`. `window.rs` stands between two buttons: `groups_px` by the number, `related_px` by the definition |
| `MARK_SIZE` 16 | GNOME `collection/cell.rs:310`; used in 285 | **2**: `gtk::IconSize::Normal`, which libadwaita's style sheet makes 16 pixels |
| a least height of 1 | GNOME `job/window.rs:46` | 4: an `AdwWindow` asks for 200 otherwise. **The check refuses it**, for it allows only 0 and −1 |
| columns are written after 500 ms of quiet | GNOME `setting_storage.rs:83`; KDE `column_commands.rs:85` | 4, a cost; ruled in `0056` section 4 |
| 10 s for settings, at the end | GNOME `setting_storage.rs:35`; KDE `settings/storage.rs:24` | 4: without an end, a storage that hangs holds the process for ever; ruled in `0045` section 1. KDE says the number to a person, by `{seconds}` (`storage.rs:205`) |
| `PATIENCE_MS` 2000 | GNOME `job/notification.rs:79`; used in 141, 173 | 4, `0064`'s own "a silent bus". **No `Duration`, so the check does not see it** |
| 60 frames until a report's list has the focus | GNOME `job/report.rs:94` | 4. Not seen either: it is a count |
| 1000 rows; 100,000 rows; 1024 objects | KDE `collection/adapter.rs:26`; GNOME `collection/adapter.rs:29`, `collection/model.rs:80` | 4, costs. Counts, not seen by the check |

The other waits are in the table already (KDE's 500 ms in `job/row.rs:13`, 200 ms in `job/mod.rs:46`) or come from a plan (`prompt/job.rs:127`).
`facts.rs` and `window.rs` are in motion 61's table and in neither `0064`'s nor M3.AM's row of the roadmap. `cell.rs:203` sets its spacing by `property("spacing", …)`, a call that is not in `0064`'s list.

**6. Realisers that are stubs.** `0064` section 5: "A realiser crate without a list fails the check." Section 7 has M8.Win-a and Mac-a *begin* those two lists. `crates/diogenes-realise-{macos,windows}/src/lib.rs` exist, 16 lines each: documentation and a `#![cfg]`, no item. So `plan --check` would be red from M3.AM until M8.

The owner has said nothing of any of the six.

## What the platforms do
Little, since these are questions between our rulings.
- **Qt** 6.12.1: `resizeContentsPrecision(1000)` ([qheaderview_p.h](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview_p.h#L88)). `QTreeView::sizeHintForColumn` reads it with the comment "To avoid this to take forever" ([qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2959)): Qt too has it for the cost.
- **libadwaita** 1.10.0: `.normal-icons { -gtk-icon-size: 16px; }` ([_common.scss](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss#L34)).
- **Microsoft**, as our Windows rule quotes it: "Choose default column widths appropriate for the longest data." That is a relation. Our macOS rule says of its own numbers: "no source found; … estimated and have to be looked at in a window" (`standard.rs:302`).

## The options
**(a) The smallest amendments.** 1: no number at all; the column is as wide as its title. 2: `0064` makes an exception until M8 has looked. 3: the field goes, and Qt's default holds. 4: the documentation says less. *Costs* amendments to three records, and one field less. *Against:* an exception to "never" on the day it was ruled; and under a wrong plan the values are cut to the width of the title, where they had sixteen characters.

**(b) `0064` to the letter.** 1: the plan has it, `WidestOfFormat { otherwise_characters: 16 }`, on both. 2: macOS' and Windows' plans get `WidestOfFormat` and `Characters(n)` now, before anybody has seen them. 3: as in (a).
*Gives* one unit of width on four platforms before two realisers are written against the other. *Against:* every plan carries a number for a case that is a fault, and it overrules what `0062` ruled for M8 with nobody having looked; on macOS the name's column may behave otherwise altogether (`autoresizesOutlineColumn`).

**(c) `0043` and `0062` as they are, `0064` with a fifth kind:** "what is done when a plan is wrong", marked in the realiser. `rows_looked_at` stays, since *which rows count* changes what a person sees. *Gives* no change to anything built. *Against:* a fifth kind is where the next chosen number will go.

## Proposition (a strawman, written to be attacked)
**Option (a). Where a record gives a realiser a number, the number goes; where `0064` says more than was looked at, `0064` gives way.** A column whose format has no widest text is as wide as its title, and the fault is reported. How many rows Qt looks at is Qt's default and in no plan; a smaller number, if the gate asks for one, is mechanism and is marked. The widths on macOS and Windows stay as estimates until M8.Mac-b and M8.Win-c have looked. `narrowest_screen` promises only what says that it fits it.

The amendments, in words:

- **`0043` section 3 and `0062` section 3** (1): "`None`: there is no such text. A plan that asks for it is reported, and the column is as wide as its title. `Characters(16)` is not given any more: a realiser has no number of its own (0064)."
  In GNOME's code the arm in line 137 goes with the constant, and the arm below it does the rest. On KDE it is `0062`'s own formula without samples: the header's `sectionSizeHint`.
- **`0064` section 2** (2), to the row of `_px`, `_pt`, `_epx`: "The widths of columns on macOS and Windows are the one exception. They stay as `0062` leaves them, as estimates, until M8.Mac-b and M8.Win-c have looked. No other is added."
- **`0062` sections 1, 2 and 6** (3): "`rows_looked_at` goes. Qt's default for `resizeContentsPrecision` holds, and `Contents`' documentation names it. If the gate of section 6 is not met, the realiser sets a smaller number, marked `// mechanism:`, and not less than 200."
- **`0064` section 2** (4), the documentation: "The smallest screen we measure by. What says that it fits it (`FitsNarrowestScreen`, the window for jobs) does so whole. The list of a document is usable there and may scroll sideways (0043); of the rest nothing is promised."
- **`0064` section 3** (5): "The table is of what motion 61 had found. The package that builds the check goes through every number in both realisers, puts each under one of the four kinds, and appends them here in *one* dated table. A number for which no kind fits, or a choice that `0064` has no field for, comes back as a question." The table above is its beginning, with `facts.rs`, `window.rs` and `property("spacing", …)` in the package.
- **`0064` section 5** (6): "A realiser crate that has an item of code and no list fails. One without an item is printed as having nothing to look at yet." So the first line of Mac-a and of Win-a needs its list.
- **`0064` "Consequences"**: "`0043`, `0062`: unchanged" is no longer true, and points here.

## What a ruling must decide
1. For each of 1 to 4: which record gives way, and the words.
2. Whether 2 is an exception with an end, or the two plans change now.
3. What of 3 a person sees: whether "which rows were looked at" is a cost or part of what the column promises, and whether an app may set it.
4. Whether the 10 s stay mechanism although KDE says them to a person.
5. Who classifies what the table left out, and by one amendment or several.
6. What an empty realiser crate has until M8; whether the check allows the 1 of `job/window.rs:46` or that line has a mark.

## Things the advocates should weigh
- **Whether anybody can meet point 1.** `0043` has a test that no plan asks for a widest text that is not there. If it cannot happen, how good the column then looks is worth little; and then a number for it is worth little too.
- `0062` "What the losing side got right" says of its own ruling: "Ours depends on which thousand rows were looked at." That speaks for the plan having it.
- `0062` "Revisit if" already sets 200 as the least. A number in a condition of a record is not a number in a plan.
- M3.AI is built before M3.AM. So its `least_characters`, `characters_at_first` and `Characters(n)` are plain `u32` without a reason of their own, and `characters_at_first` does not end in its unit, as `0064` section 2 wants. `0064` lets that be: "when somebody next touches them, and not in one sweep".

## Meanwhile
As built. M3.AI waits for 1 and 3. Of M3.AM only the clamp in GNOME's popover goes ahead, which touches none of this.

## Not checked
Nothing was run. How GNOME's column looks without the 16, and whether its cells are ever shown before they are measured (line 137 serves that moment too). That `IconSize::Normal` draws the mark exactly as today. The numbers inside `diogenes-kde-toolkit`, which `0064`'s check does not read ("the realisers' source"): `tree_view.rs:192` has Dolphin's 1.3 and 0.5 for the label over an empty list.
