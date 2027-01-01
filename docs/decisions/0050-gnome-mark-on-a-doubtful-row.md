# Decision 0050: On GNOME the mark on a doubtful row stands after the name, 16 pixels large, and takes its room from the name and never from the column

## Status

Decided 2026-12-27; litigated (motion 38; briefs `38-for.md`, `38-against.md`). The brief for, as it sharpened the proposition, with the brief against's variant for the field.
Amends `0024` item 3, `0043` section 1 and `0037` amendment 16, all three for the reasons below. Built on 2026-12-27 with roadmap M3.V.

| Question of the motion | Ruling |
|---|---|
| 1. Where, on GNOME | (b): 6 pixels after the last letter of the name |
| 2. `0024` item 3 | leaves the place to each platform's rule. No exception is named |
| 3. Size and look | 16 pixels, style class `warning`, not dimmed |
| 4. What gives way when it is narrow | the letters. The column holds still. Sixteen characters are for the name *and its mark together* |
| 5. A field | yes, `GnomeRowInDoubtPlan::place`, with two values. "Over the icon" is not one of them |
| 6. Order | the name, then the doubt |

KDE, Windows and macOS keep their places.

## Decision

### 1. The plan

```rust
// diogenes-plan/src/gnome.rs
/// How a row says that the archive says two things about it (0024 item 3): `CollectionSnapshot::is_in_doubt`.
///
/// A sign, always at the 16 pixels that a symbolic icon is drawn for, with its colour from the style class `warning` and never the
/// colour alone: `description` is its tooltip, and is among what a screen reader says of the row.
pub struct GnomeRowInDoubtPlan {
    pub icon: GnomeIconName,
    /// Where on the row it stands.
    pub place: GnomeRowMarkPlace,
    pub description: PlanMessage,
    pub because: Because,
}

/// Where a mark about a whole row stands, in the column that has the row's icon.
pub enum GnomeRowMarkPlace {
    /// Behind the last letter of the name. Where both do not fit, the middle of the name is cut and the mark stays whole.
    /// Its room comes from the name and never from the column, so no column moves when a marked row comes into view.
    AfterName,
    /// Instead of the picture of the item's type. No letter gives way, and all marks stand in one line; but a marked
    /// folder no longer looks like one. For an app whose rows are all of one type, or whose names must not be cut.
    InPlaceOfTypeIcon,
}
```

It derives what its neighbours derive (`Debug`, `Clone`, `PartialEq`, `Eq`, `Bake`).

### 2. The rule

`gnome.collection.emblem-if-in-doubt` becomes:

```rust
const ROW_IN_DOUBT: GnomeRule = GnomeRule::new(
    "gnome.collection.mark-if-in-doubt",
    "An item about which the archive says two things has a warning sign after its name, which says so in words as well.",
    "the place, as in Files: https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-name-cell.blp; \
     the size: https://developer.gnome.org/hig/guidelines/ui-icons.html; \
     that there is a mark, and why it is not dimmed: docs/decisions/0050-gnome-mark-on-a-doubtful-row.md",
);
```

The node has `place: GnomeRowMarkPlace::AfterName`. Icon and sentence stay.

### 3. The realiser (`collection/cell.rs`)

The cell of the column with the icon is, in both places, `Box[icon, (mark), Box named[label, (mark)]]`, with a spacing of 6 in each box. The `GtkOverlay` and `EMBLEM_SIZE` go; `GnomeDoubtEmblem` becomes `GnomeDoubtMark` and gains the place.

- **The mark** is one `GtkImage` with `pixel_size` 16, the class `warning`, and the sentence as its tooltip. It is visible only while `is_in_doubt(entry)`.
  - `AfterName`: it is appended to `named`, after the label, and has the sentence as its accessible name.
  - `InPlaceOfTypeIcon`: it stands between `icon` and `named`, and `icon` is hidden while it is visible. It has the role `Presentation`, or its sentence would be said before the name. The row's description says it.
- **`named` has `hexpand`; the label in it has neither `hexpand` nor `width-chars`,** so that it is as wide as its text and the mark follows the last letter. The label keeps `Middle` as its ellipsis.
- **The least room moves from the label to `named`.** For `Expand { least_characters }`, `GnomeColumnRoom::measure` measures the *minimum* width of an empty label in the view that is cut in the middle and has that `width-chars`, and asks for it with `named.set_size_request(least, -1)`. It is measured again on the signals that `measure_rooms` has already, and dropped while the person's own width holds.
  `GnomeColumnRoom` so holds widgets and not only labels.
- **A name that is cut shows the whole of it as its tooltip,** by `query-tooltip` on the label, if its layout is ellipsized. Files does the same. It belongs to this ruling because the mark now cuts names, and holds for every row.
- **`row_factory` stays as it is:** the row has its name, and the sentence as its description.

### 4. The sentences of other records that change

- **`0024` item 3:** "**A row** is marked by `CollectionSnapshot::is_in_doubt(entry)`. It is shown as a mark on the row with an accessible description, never by colour alone. Where on the row, is each platform's rule."
- **`0043` section 1 and its title:** the least characters are for the name and, in a row that has one, its mark. In a doubtful row about thirteen are left to the name.
- **`0037` amendment 16,** "The marks on rows never move anything": they move no row and no column. On GNOME a mark that arrives can cut the name *in its own row* shorter, if name and mark do not fit together.

### 5. What must hold (tests)

1. With one doubtful row and none, and with it in view and out of view, the width of every column is the same at 360, 460 and 890.
2. At 360 the mark of a doubtful row with a long name is 16 pixels wide and lies within its cell.
3. The mark's left edge is 6 pixels after the label's right edge, for a name of three letters as well.
4. A cell that is used again for a row that is not in doubt shows its type's icon and no mark, in both places.
5. In the accessibility tree the name stands before the sentence.

## Why

**All agree that it cannot stay as built.** The mark is there to say *which* file. At 10 pixels it can be noticed and not read, and the guidelines say to avoid such sizes. On an icon of 16 there is no room for a sign of 16. So it stands beside the icon or instead of it; the real choice was between the brief for's place and the brief against's.

**A letter less costs less than the type.** After the name, the price is 22 pixels of names that are long, in doubtful rows, in a narrow window; and the whole name is a hover away.
In the icon's place the price is paid at every width by every doubtful row. For a folder it is high: in an archive, whether a row is a folder decides what opening it does. In the capture `scans` and `LICENSE` with the sign look alike. `0043` hides "Type" on GNOME *because* the icon says it; a rule that takes the icon away contradicts that one's reason.

**"A confident picture of a disputed fact" proves less than it seems.** The name beside the picture is the same claim by the same directory, and stays. The doubt may be about a size or a checksum, where the picture is sound. And for folders and links the picture does not come from the name at all, but from what kind of entry the archive says it is. The sign says that something is disputed; it does not need to take away what is claimed in order to say so.

**The place has a meaning on GNOME already.** After the name is where Files puts what it has to say of a file, in the same list of icon, name, size and date. That alone would be no reason. But a sign in the icon's place would be read by whoever knows Files as the picture of a type, and there a warning sign is a type of file nobody knows. After the name it can only be a remark.

**Not dimmed.** Files dims facts that may be overlooked. This one must not be. The place says "about this file", and the look says how serious.

**The column holds still, because `0043` was right about that.** Built naively, the mark widens the column from 166 to 188 when a doubtful row scrolls in. Of the three ways out, only this one charges nothing to rows without a doubt.

**That a name changes while it is read is true, and bearable.** It happens once in a row, below about 460 pixels, to names that fit without the mark and not with it, or are cut already. What it announces is that this very row is not what it seemed.

**Not (b′), and not (c).** In a window 890 wide, the end of the name's column is 500 pixels from a short name and next to the size. A column of its own charges all rows, or comes and goes.

**A field with two values and not three.** The rules must be open to "a caller who knows better". The brief against made a real case for the icon's place; nobody defended 10 pixels over the icon, and a value that no one would choose is only something to maintain.

## What was checked

**Run** on 2026-12-27: `litigation/38judge/exp.py` in the session's scratch directory, a `GtkColumnView` in Python with 2000 rows, built as section 3 says, GTK 4.24.1 and libadwaita 1.10.0 under `tools/headless-run --desktop gnome`, scale 1. **It is a replica and not our app.**

| Window | Name's column, before → after → with doubtful rows out of and in view | Runs over by | Room of the long name |
|---|---|---|---|
| 360 | 166 → 166 → 166 | 37, unchanged | 144 → 122 |
| 360, right to left | 166 → 166 → 166 | 37, unchanged | 144 → 122 |
| 460 | 229 → 229 → 229 | 0 | 207 → 185 |
| 460, text at 150 % | 246 → 246 → 246 | 113, unchanged | 224 → 202 |
| 890 | 659 → 659 → 659 | 0 | 268, whole |

- **Both briefs' numbers for this form are confirmed,** also that `IMG_20260412.jpg` is whole at 360 without the mark and cut with it. At 460 it stays whole.
- **What neither brief had looked at.** *Right to left:* the mark stands left of the name, as it should. *Selected row:* contrast of the sign 4.5 to 1 in light and 7.6 in dark; not selected 6.1 and 10.6, as the brief for says. *High contrast* (`ADW_DEBUG_HIGH_CONTRAST=1`): the sign is **black, and white in a selected row**. The class `warning` gives no colour there, so the shape alone carries it, and at 16 pixels it does.
- **The accessibility tree:** the cell is "scans This archive says two different things about this item"; the name comes first.
- **Read in the source:** Files 51.1 puts `emblems_box` after the label with a spacing of 6 and `dim-label`, makes the images without a name or a tooltip, and gives a cut name its whole text as a tooltip ([nautilus-name-cell.blp](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-name-cell.blp), [nautilus-name-cell.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-name-cell.c), `on_label_query_tooltip`).
  GTK takes the greatest minimum of the existing cells ([gtkcolumnviewcolumn.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c), `gtk_column_view_column_measure`). File Roller packs its emblem at the column's end, Builder has a suffix, and Music puts its error icon where the "playing" icon stands, as the briefs say.
- **The guidelines** say what both quote on [icons](https://developer.gnome.org/hig/guidelines/ui-icons.html) and [lists](https://developer.gnome.org/hig/patterns/containers/list-column-views.html).

**Misstatements in the briefs**

- **Against: "Our icon comes from the name and nothing else."** Only a file's does. `content_type` in `collection/format.rs` takes folders and links from the entry's kind. This weakens the argument just where its price is highest.
- **Against: the comparison of 23 seconds** is given as that of a share. `0037` says that the share was imitated by sleeping. That doubts arrive while one reads is true all the same.
- **For:** no error was found in what the outcome turns on.

**Not checked:** our own app in this form, a pointer (so neither tooltip), dragging an edge below the least width of a doubtful cell, 125 %, a screen reader, and whether people notice the sign.

## What the losing side got right

- **All marks in one line at the left edge** are easier to look down than marks at x = 75, 96, 165. After the name the eye has a ragged edge to follow. Nobody measured people, but the argument is sound, and it is the first thing to come back to.
- **Nothing moves and nothing is cut** in the icon's place, at any width. The place after the name needed three records amended; the icon's place would have needed one.
- **The name is what the row is identified by,** and the mark shortens it in just the row that needs a close look. The tooltip answers this only for a pointer.
- **Files' reason for its place is not ours.** Its marks may be overlooked. Precedent did not decide this, and should not be cited as if it had.
- **The variant is kept** as `InPlaceOfTypeIcon`, so that going over to it is a change of one word in the rule.

## Consequences for other areas

- **One small package, GNOME only:** `diogenes-plan/src/gnome.rs` and its toy plan; `diogenes-idiom-gnome` (`standard.rs`, tests, the baked toy plan); `plans/gnome/` generated again; `diogenes-realise-gnome/src/collection/{cell,columns,adapter}.rs` and its tests; `docs/milestones/m3/gnome-row-in-doubt.png` taken again, with others at 360, in the dark and in the high-contrast style. All in one change, or the crates do not build.
- **The same package appends** the three amendments of section 4 to `0024`, `0043` and `0037`, and to `docs/research/gnome-idiom-rules.md`, "Emblems", what the high-contrast style and a selected row do to `warning`, and Files' tooltip on a cut name.
- **The definition, the store and the other three plans** do not change. KDE's `KIconUtils::addOverlays` and the corners on Windows and macOS stand, each by its own platform's rule.
- **Whoever adds a second mark to a row on GNOME** (say, for an encrypted entry) puts it into `named` as well, out of the same least room, and must first say what two marks leave of a name at 360.

## Deferred / open

1. **Whether the marks are found while scrolling.** *Settled by* showing people a list with some doubtful rows, in both places; the field makes both easy to build. Until then: as ruled.
2. **Finding all doubtful rows among a hundred thousand.** No place of a mark does that; a filter or a sort would. It is a question of its own for the definition, and is not opened here.
3. **What a screen reader says aloud.** Row and cell both have the sentence, so it may be said twice. *Settled by* running Orca. If it is, the mark gets the role `Presentation`, and the row's description alone says it.
4. **An edge dragged so far in that a doubtful cell does not fit.** GTK gives a cell no less than its least width, so the mark could be cut off there. *Settled by* a drag in the real app. Until then nothing is built for it.

## Revisit if

- Somebody overlooks a doubtful row, or complains that names in a narrow window became unreadable. Then `InPlaceOfTypeIcon` is the first thing to try, with a way for a folder to stay known as one.
- GNOME's guidelines begin to speak of marks on list items, or Files moves its emblems.
- The list gets larger icons (32 pixels or more), on which a sign of 16 would have room.
- Doubtful rows turn out to be common, so that the cost to names is no longer rare.

## Amendments

### 2026-12-27: by M3.V, which built it

1. **Section 2, the rule's source** has the same three, each with its address first and what it is for behind it: a test wants every source to begin with something that can be looked up.
2. **"What was checked", the high-contrast style.** That the sign is black there, and white in a selected row, is so in GTK's own high-contrast theme, which the replica had. **In libadwaita's, which our app has, it keeps its colour** (light 6.1 to 1, dark 10.6; in a selected row, light, 4.2). Nothing follows from it: the shape
   carries the sign in either.
3. **"Deferred" 4, a dragged edge,** measured in a test window with more columns than fit, since GTK gives the name what is left over: down to a column of 84 pixels a cell gets the width that it needs, and the mark is whole. Below that the cell stays as wide and the column does not, so that the mark is cut from its right end, and at 60 lies outside. (By the widths; it was not looked at.) Nothing was built for it, as ruled.
4. **The tooltip of the sign is wider than a screen of 360 pixels** and loses its first letters there. ~~That is GTK's, which writes it in one line~~ (amendment 5); in a window of 360 on a larger screen it is whole.

### 2026-12-27: by the second reading of M3

5. **Amendment 4, the cause.** GTK does break the text of a tooltip, at 50 characters ([gtktooltipwindow.ui](https://github.com/GNOME/gtk/blob/4.24.1/gtk/ui/gtktooltipwindow.ui): `wrap`, `max-width-chars` 50). The sentence of that day had 54 and by its width just did not break. The one that 0051 rules has 45, so it may fit now.
   Whoever looks at a screen of 360 pixels next looks at this, and then closes amendment 4.

### 2026-12-31: by 0071 (built by M3.AO)

6. **Section 3, "A name that is cut shows the whole of it as its tooltip, by `query-tooltip` on the label":** the tool tip is the cell's (`GnomeCollectionCell`) and no longer the label's, since a label of three blanks is a few pixels wide. It has the whole name if that is cut, and the name spelled out if something is hidden in it, a line each. The sign keeps its own, and GTK asks it first. The old text stands as history.
7. **Section 3, "`row_factory` stays as it is: the row has its name, and the sentence as its description":** the description gets a second sentence if something is hidden in the name, and a name in which nothing can be seen is said by its parts, "3 spaces" (0071 section 4). The old text stands as history.
   *2027-01-01 (third reading):* it can be a third. Where a search found the row, the place of the find is the first, then the doubt, then the spelled form (`0071` amendment 1).
