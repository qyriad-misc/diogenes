# Motion 38, brief against: on GNOME the mark stands in the icon's place

**Position.** A mark after the name is legible, but it is paid for with letters of the very name it warns about, it arrives late and changes that name under the reader, and it stands at a different place in every row. I champion a fifth option, **(d): while a row is in doubt, the warning sign is shown *instead of* the icon of its type**, 16 pixels wide, in the icon's place, with the same words as today. It is as legible as (b), moves and shortens nothing, puts all marks in one line at the left edge, and stops the row from showing a file type that was guessed from a name the archive may itself contradict.

## What the proposition gets right

- **The built state, (a), should go.** The guidelines say of symbolic icons: "Avoid other sizes to prevent fuzzy rendering" ([UI icons](https://developer.gnome.org/hig/guidelines/ui-icons.html)). Ours is drawn at 10. At 100 % the "!" is hardly there. I do not defend it.
- **16 pixels, not dimmed, in the colour `warning`** is right, and (d) takes it over.
- **`0024` item 3 should leave the place to each platform's rule.** Its reasons do not speak of the place. The other three platforms keep theirs.
- **Files, Builder and, nearly, File Roller put marks after the name.** True. It is evidence of habit, and I answer it below.
- **(b) keeps the file type visible, and (d) does not.** That is the real price of my option. It has a section of its own.

## What was run

A sketch in Python, not our app, with GTK 4.24.1 under `tools/headless-run --desktop gnome`, at 100 %: our three columns, sixteen characters as the least name, and doubts that arrive after the list stands. For (b) I took its best form, in which name and mark *share* the sixteen characters' room, so that the column holds still.
Script and captures: `/tmp/claude-0/s/696068242576/scratchpad/litigation/38against-b/` (`m.py`, `three.png`).

| At 360 pixels | (a) over the icon | (b) after the name | (d) in the icon's place |
|---|---|---|---|
| Name's column, before and after the doubts | 166, 166 | 166, 166 | 166, 166 |
| Room for a long name in a doubtful row | 144 | **122** | 144 |
| `IMG_20260412.jpg`, whole before the doubt | stays whole | **becomes "IMG_20… 412.jpg"** | stays whole |
| Left edge of the marks | 12 in each row | **75, 111, 156, 156** | 6 in each row |
| Width of the mark | 10 | 16 | 16 |

At 890 pixels no name is cut in any of them. The marks of (b) then begin at 75, 111, 165 and 302.

## Two failures of the proposition

### 1. The name changes while somebody reads it (GNOME, a narrow window, a slow share)

A ZIP on a network share is opened. By `0037` the rows are there at once and own headers are compared afterwards. That record's own trial had a comparison of 23 seconds, during which the list was scrolled and used. Doubts arrive as `CellsChanged`, a few times a second.

With (b), at 360 pixels, `IMG_20260412.jpg` stands there whole. Then the doubt arrives and the row reads "IMG_20… 412.jpg". The user is reading a run of photographs whose names differ only in their digits, and some of the digits have gone, in just the row that was found to be wrong.
`0037` amendment 16 says: "The marks on rows never move anything." With (b) they do.

This also meets `0043`, which rules that the name keeps **sixteen characters beside its icon** and that the column holds still. (b) has three ways out, and each has a cost:

| Way out | What it breaks |
|---|---|
| The mark comes on top of the sixteen | a doubtful row asks for 22 pixels more, so the column can grow when one scrolls in or a doubt arrives |
| The mark shares the room of the sixteen | a doubtful name has fewer than sixteen characters |
| Every row keeps 22 pixels free | all names pay for what nearly no archive has. That is (c)'s fault |

(d) needs none of them. The icon's 16 pixels are there in every row already.

### 2. A confident picture of a disputed fact (GNOME, any width)

The directory calls an entry `invoice.pdf`; its own header calls it `invoice.exe`. This is the case the mark exists for: another program may see another file.

Our icon comes from the name and nothing else. `collection/format.rs`, `content_type`, says "By name alone" and calls `content_type_guess` with no data. So with (b) the row opens with an intact picture of a PDF document and puts the correction at the far end of the name. The picture asserts one side of the contradiction.
With (d) the row does not claim a type by picture. It says that something is the matter, and the name stands beside it as what the directory claims.

I do not overstate this. Where only a size, a method or a checksum differs, the type is not in dispute, and there (d) withholds a picture that was sound.

### And: finding the marks

The motion says that the mark "has to be found while scrolling". In (b) its place depends on the length of each name, so the eye follows a ragged edge through the text. In (d) it looks down one line, in which a flat triangle replaces a coloured picture. That this is quicker is an argument from the layout; nobody measured people.

## Why the precedent does not decide it

**What Files marks is mostly a standing property of a healthy file:** a link, one that cannot be written. Its marks are dimmed because they may be overlooked. The proposition already has to drop the dimming, since ours must not be. So it takes Files' place without the reason that makes that place good enough. Files' sign for a file that cannot be read is the closest to ours, and it does stand after the name. I concede that one.

**GNOME Music has the case of an item with which something is wrong**, and shows it where (d) does. There is one image before the title. For the song that plays it is the "playing" sign. For one that failed validation, the same image gets the error icon
([songwidget.py](https://gitlab.gnome.org/GNOME/gnome-music/-/blob/main/gnomemusic/widgets/songwidget.py), `_on_validation_changed`). The likeness has a limit: that place is otherwise empty, and what is replaced there is a state and not a type.
No first-party list was found that replaces the icon of a *file type*. (d) rests on its reasons and not on a precedent.

**The guidelines** are silent on marks in lists. They do say "Keep list rows simple and regular. Most should only contain one or two elements each" ([lists](https://developer.gnome.org/hig/patterns/containers/list-column-views.html)). In (d) the name's cell has two elements in every row. In (b) it has three in some.

## The price: the type is not pictured

`0043` hides the column "Type" on GNOME because "its icon and the ending of its name say already". In a doubtful row (d) leaves only the ending.

- **A file with an ending** loses little: `invoice.pdf` still says it.
- **A folder loses most.** In my capture `scans` with the sign does not look like a folder. What is left is that its size is empty, and that it stands among the folders where folders are sorted first. A file without an ending loses its picture as well.
- **It concerns doubtful rows alone.** A folder is in doubt for its own header only, and not for what is in it (`0024` no. 43). "Type" can be switched on in the header's menu (`0043` section 5).

If the judge finds a doubtful folder without its picture unacceptable, the field below lets an app choose otherwise. I still hold (d) to be the better default: whoever meets a doubtful row needs first to know *that* and *which*, and the name answers "which" better than a picture guessed from it.

## The alternative, concretely

```rust
// diogenes-plan/src/gnome.rs

/// How a row says that the archive says two things about it (0024 item 3).
pub struct GnomeRowInDoubtPlan {
    pub icon: GnomeIconName,
    /// Where it stands, always at the 16 pixels that a symbolic icon is drawn for.
    pub place: GnomeDoubtMarkPlace,
    /// The mark's tooltip, and the row's accessible description.
    pub description: PlanMessage,
    pub because: Because,
}

pub enum GnomeDoubtMarkPlace {
    /// Instead of the icon of the item's type. That is guessed from a name which may be what is
    /// in doubt. No text moves when a doubt arrives.
    InPlaceOfTypeIcon,
    /// Behind the name, as Files' emblems. For an app whose rows must show their type.
    /// The mark shares the name's least room (0043), so a long name loses 22 pixels.
    AfterName,
}
```

```rust
// diogenes-idiom-gnome/src/standard.rs: the rule is renamed, since there is no emblem any more
const ROW_IN_DOUBT: GnomeRule = GnomeRule::new(
    "gnome.collection.doubt-in-place-of-icon",
    "An item about which the archive says two things has a warning sign instead of its icon, which says so in words as well.",
    "docs/decisions/<this ruling>; size: https://developer.gnome.org/hig/guidelines/ui-icons.html",
);
```

```rust
// diogenes-realise-gnome/src/collection/cell.rs, `read_again`, for `InPlaceOfTypeIcon`.
// The `GtkOverlay`, the second image and `EMBLEM_SIZE` go.
if snapshot.is_in_doubt(entry) {
    icon.set_icon_name(Some(&column.mark.icon));
    icon.add_css_class("warning");
    icon.set_tooltip_text(Some(&column.mark.meaning));
} else {
    // Cells are used again for other rows: all three have to be taken back.
    if let Some(kind) = snapshot.kind(entry) { icon.set_from_gicon(&format::icon(kind)); }
    icon.remove_css_class("warning");
    icon.set_tooltip_text(None);
}
```

**For a screen reader** the image keeps the role `Presentation` that it has now. The cell is then to be called "photo.jpg", and the row has the sentence as its description, which `row_factory` sets already. So the name comes first and the doubt is said once. That is from the code; I did not dump the tree of our app or run a screen reader.

## Answers to the judge's questions

1. **(d)**, for GNOME. Not (a), and not (b) as the default.
2. `0024` item 3 says that the row is marked, with words and never by colour alone, and leaves the place to each platform's rule.
3. 16 pixels, colour `warning`, not dimmed. The shape and the words carry the meaning without the colour.
4. Nothing gives way at 360 pixels. If (b) is ruled after all: the letters and not the column, and `0043` should then say that a doubtful name has less than sixteen.
5. A field, so that an app can override it.
6. The name, then the doubt, said once as the row's description.

## Not known

Whether people find these marks more quickly. Whether somebody takes the sign for the picture of a file type; the banner over the list, the tooltip and the colour speak against it. The dark and the high-contrast style, 125 % and 150 % were not looked at.

**What would prove me wrong:** people shown a list with a doubtful folder who do not see that it can be opened, or who miss the type more often than they would have missed the letters.
