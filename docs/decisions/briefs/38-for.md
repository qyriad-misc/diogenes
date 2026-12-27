# Brief for motion 38: on GNOME the mark stands after the name

**Summary.** On GNOME the sign should stand directly after the name, at 16 pixels and in the `warning` colour. It can be read there at 100 %, the file's icon stays whole, and it is where Files puts its marks.
`0024` item 3 should keep what it was ruled for (a mark, with words, never colour alone) and leave the place to each platform's rule; the four plans already use two different corners.
The proposition as written has a fault, which I found by running it: built naively, it makes the columns jump when a doubtful row scrolls in. The sharpened form cures that, at the price of about three letters of a long name in a narrow window, in doubtful rows only.

## The proposition, sharpened

| Strawman | Now | Why |
|---|---|---|
| "after the name" | 6 pixels after the last letter, not at the column's end | the sign belongs to the name. In a wide window the column's end is hundreds of pixels from it |
| nothing on what gives way | **the letters give way, and the column never moves.** The least room of `0043` (16 characters) belongs to the name *and its mark together* | see "What I ran" |
| "at the size the guidelines give" | 16 pixels, colour `warning`, **not dimmed** | Files dims because its emblems state ordinary facts. Ours is a warning |
| the place is in the documentation of the plan | the place is a field, `GnomeRowInDoubtPlan::place` | "The realiser decides nothing" (`0001`), and idiom rules "must be overridable by a caller who knows better" (`CLAUDE.md`) |
| order of words not named | name first, then the doubt | it follows from the order of the widgets |

`0024` item 3 would then read: *"A row is marked by `CollectionSnapshot::is_in_doubt(entry)`. It is shown as a mark on the row with an accessible description, never by colour alone. Where on the row, is each platform's rule."*

**One conflict with a ruling, which the judge should decide openly.** `0043` says that the name "keeps sixteen characters". A doubtful row in a narrow window would keep about thirteen. That needs an amendment to `0043`, and I ask for it here.

## What it looks like in code

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomeRowInDoubtPlan {
    pub icon: GnomeIconName,
    /// Where on the row it stands.
    pub place: GnomeRowMarkPlace,
    pub description: PlanMessage,
    pub because: Because,
}

/// Where a mark about a whole row stands, in the column that has the row's icon.
pub enum GnomeRowMarkPlace {
    /// Behind the last letter, 16 pixels large. If the name does not fit, its middle is cut and the mark stays whole.
    /// It takes its room from the name, never from the column: the column does not move when a marked row comes into view.
    AfterName,
    /// Over the lower trailing corner of the icon, 10 of its 16 pixels.
    OverIcon,
}

// diogenes-idiom-gnome/src/standard.rs
const ROW_IN_DOUBT: GnomeRule = GnomeRule::new(
    "gnome.collection.mark-if-in-doubt",
    "An item about which the archive says two things has a sign after its name, which says so in words as well.",
    "Files puts what it has to say of a file after the name: \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-name-cell.blp; \
     that there is a mark: docs/decisions/0024-contradictory-archives.md item 3",
);
```

`OverIcon` costs nothing, being built. If the judge wants no variant that no rule uses, the field can go; the place is the point and not the enum.

In the realiser the change is small. Today the cell is `Box[Overlay[icon, emblem], label]`. It becomes `Box[icon, Box[label, mark]]`, and the request for room moves from the label to the inner box:

```rust
// collection/cell.rs
let named = gtk::Box::builder().spacing(ICON_SPACING).hexpand(true).build();
named.append(&label);           // no `width-chars`, no `hexpand`: as wide as its text, and cut in the middle
named.append(&mark);            // visible only while the row is in doubt
// GnomeColumnRoom, for Expand { least_characters }: the measured width of a label with that
// `width-chars`, asked of `named`. Measured again on the signals that `measure_rooms` has already,
// and dropped while the person's own width holds.
named.set_size_request(room.least_pixels(), -1);
```

Nothing changes in the definition, the store, or the other three plans.

## What I ran

A throwaway `GtkColumnView` in Python (GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome`, scale 1), 3000 rows, with `0043`'s widths. Three rows in view became doubtful one second after the list stood, as `CellsChanged` has it. **It is a replica and not our app.** The program is `litigation/38for/exp.py` in the session's scratch directory. "Long name" is "Quarterly report 0005 for the board.txt".

| Built as | Window | Name's column before → after the doubts | List runs over by | Room of a long, doubtful name |
|---|---|---|---|---|
| over the icon | 360 | 166 → 166 | 37 → 37 | 144 |
| after the name, naively | 360 | **166 → 188** | **37 → 59** | 144 |
| **after the name, sharpened** | 360 | 166 → 166 | 37 → 37 | 122 |
| over the icon | 460 | 229 → 229 | 0 | 207 |
| **sharpened** | 460 | 229 → 229 | 0 | 185 |
| over the icon | 890 | 659 → 659 | 0 | 637 (needs 268) |
| **sharpened** | 890 | 659 → 659 | 0 | 268, nothing cut |

- **The naive form breaks `0043`.** At 360 its column goes back to 166 at row 1500 and to 188 again at row 50. GTK takes the greatest minimum of the existing cells
  ([gtkcolumnviewcolumn.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewcolumn.c), `gtk_column_view_column_measure`). The sharpened form stayed at 166 in all four places.
- **It has a second fault.** With `width-chars` on the label, "photo.jpg" is followed by a gap: its mark stands at x = 178 and not at 100.
- **What is lost at 360** is "Quarterly… board.txt" against "Quarter… oard.txt".
- **What is gained, at 100 %.** Of the sign, 105 pixels have its full colour after the name, and 26 over the icon; the rest is blurred edge. The "!" is clear in the first and a smear in the second. On the pictures for a photograph and a program, the sign over the icon merges with what is under it. This holds for the light and the dark style.
- **Contrast** of the sign with the list's background: 6.1 to 1 in light, 10.6 to 1 in dark. After the name that background is known (but for hover and selection, which I did not measure). Over an icon it is whatever the icon is.

## Why this is right for this project

**1. The mark has a job, and at 10 pixels it does half of it.** The banner says that something is wrong with the archive; only the mark says *which file*. A person has to notice it and then know it for a warning. Over the icon it can be noticed. That it is a warning has to be guessed from a brown blot, and the package that built it says of the "!" that it can be told "hardly" (`0024` no. 49).
GNOME's guidelines say why: symbolic icons "are drawn as 16×16px SVGs and can be used at 32×32px, 64×64px and 128×128px. Avoid other sizes to prevent fuzzy rendering" ([UI icons](https://developer.gnome.org/hig/guidelines/ui-icons.html)). At 16 pixels there is no room on a 16-pixel icon, so the size decides the place.

**2. It should not damage the other sign.** On GNOME the icon carries more than elsewhere in our app: the column "Type" is hidden there *because* "what kind of file a row is, its icon and the ending of its name say already" (`0043`, rule `gnome.column.kind-said-by-icon`). Covering a quarter of it on just the rows that ask for a closer look works against that ruling. This is "do not collapse channels that carry meaning", at the scale of 16 pixels.

**3. Files has made this choice for the same list.** Icon, name, size, date is Files' list and ours. Files keeps its emblems after the name at 16, 32 and 64 pixels of icon, where there would be room on the icon; in the grid it keeps a margin for them. Of the five apps in the motion none lays a mark over an icon. That is evidence of what a user of GNOME will take for "a remark about this file". It is not the reason by itself: reasons 1 and 2 hold without it.

**4. `0024` gave no reason for one place, and there is not one place now.** KDE's plan says lower *right*; the plans of macOS and Windows say lower *left*, where each has the arrow of an alias or shortcut. The ruled sentence already has two readings. What they share is the fact and the words, and those stay. "The central definition states *intent* … Each platform's adapter owns the *idiom*" (`VISION.md`).

## Two worked examples

**A. `holiday.zip`, 890 pixels wide. The directory calls an entry `photo.jpg`, its own header calls it `setup.exe`.** The store sets `is_in_doubt` and sends `CellsChanged`.

| | What the person sees |
|---|---|
| **GNOME** | `[picture] photo.jpg ⚠`. The coloured picture is whole, so it is plain that the list says "photo". The tooltip is on a target of 16 pixels, not 10. On the accessibility bus the cell is "photo.jpg This archive says two different things about this item", where today the sentence comes *before* the name |
| **KDE** | unchanged: `emblem-warning` over the icon's lower right corner, by `KIconUtils::addOverlays`. Breeze draws that emblem *for* 8 pixels, so reason 1 does not arise |
| **Windows** | unchanged: the list control's own overlay, lower left |
| **macOS** | unchanged: `exclamationmark.triangle.fill` over the lower leading corner |

**B. A backup of 100,000 entries, 360 pixels wide. While the list stands, forty rows far down turn out to be in doubt, one of them "Quarterly report 0005 for the board.txt".** The person scrolls there.

| | What happens |
|---|---|
| **GNOME** | No column moves. The row reads "Quarter… oard.txt ⚠", the others "Quarterly… board.txt". The mark is whole, as Files' is at 360 |
| **KDE, Windows, macOS** | the overlay appears on the icon, and no text moves. None of the three has `0043`'s least width |

## What it costs

1. **22 pixels of a long name, in doubtful rows of a narrow window.** Real, and the best argument against. But it falls on a handful of rows in rare archives. The full name is there if the window or column is made wider. Taking the 22 pixels from the *column* would charge every row, or move the list.
2. **The marks do not stand in one line.** At 890 mine stood at x = 100, 102 and 302; over the icon all at 12. See the first objection.
3. **Two pictures of one thing across platforms.** Nobody who uses GNOME sees the other three.
4. **Work:** the plan's field, the rule and its source, one cell, `GnomeColumnRoom` for `Expand`, the generated plan and the baked one, new captures, and an amendment each to `0024` and `0043`.

## Objections

**"Down the left edge one finds them faster."** For the eye's path that is right: one straight line against a ragged one. But the left edge is also the busiest column, full of small coloured pictures, and there the sign has a quarter as many solid pixels. After the name it stands alone in white space with a colour nothing else in the list has. I have no measurement of people, and neither side can claim one. In a hundred thousand rows neither place is a way to *find* doubtful rows; that would be a filter or a sort, which can be asked for by itself.

**"Then (b′): the end of the name's column gives one line *and* 16 pixels."** It is the best alternative. At 890 the name's column is 659 pixels wide, so `photo.jpg`, which ends at about 94, would have its mark more than 500 pixels to the right, beside "Size". The eye must carry the row across the gap, and the sign seems to speak of the size. At 360 the two are nearly the same for long names. (b′) is good where the column is narrow, and our default window is not.

**"Then (c), a column of its own."** It charges all rows for what nearly no archive has, or it appears while someone reads. `0043` refused columns that come and go.

**"Files' emblems are dimmed and say harmless things. Yours is something else in the same place."** True, and it is why I do not dim it. The *place* says "this is about this file"; the colour and shape say how serious. Dimming would copy Files where its reason does not apply.

**"At 200 % the overlay is clear."** So the motion found. A design that needs a dense screen fails those who have none, and the 16-pixel sign is clear at 100 % already.

**"Make the icon larger instead."** Files offers 32 and 64 and still does not overlay. It would also cost rows per screen for everyone.

## What I ask the judge to rule

1. (b), directly after the name.
2. `0024` item 3 leaves the place to each platform's rule.
3. 16 pixels, `warning`, not dimmed.
4. The letters give way; the column holds still. `0043` is amended: sixteen characters for name and mark together.
5. The place is a field.
6. Name, then doubt.

## Not known

Whether people notice it sooner. What a screen reader says aloud. The high-contrast style, 125 % and 150 %, a selected row, and a right-to-left language were not looked at; nor was our own app in this form. On Windows and macOS the overlay itself has not been seen (`0024` no. 48). I read the source of Files' name cell (51.1) and of File Roller's column myself. For Files' grid and its behaviour when run, and for Builder, Music and Dolphin, I rely on the motion and the research files.
