# Motion 65, brief against the proposition

**Summary.** The proposition mends the wording of each record, but it leaves three things behind: a fault that only a log mentions, a number that changes what people see hidden in KDE's realiser, and an exception to "never" for widths whose relation is already known. My alternative: **the plan names Qt's default and can replace it; `plan --check` refuses a widest text that does not exist; and on macOS and Windows the four kinds of value that have a widest text get `WidestOfFormat` now, while the rest are called estimates by their type.** On points 4, 5 (nearly) and 6 the proposition is right, and I take its words.

*Checked 2026-12-27 and again 2026-12-31, both at `18f517c`. Our code was read and not run. Two small experiments, neither with our app, are described where they are used. The macOS and Windows realisers do not exist, so what is said of them follows from reading.*

## What the proposition gets right

- **1: the 16 goes from the realiser.** By `0064` it is a choice, and "as wide as its title" needs no number. GNOME's code would do it: with the arm at `cell.rs:137` gone, the next one gives a cut label a width of at most one character, and the title decides. I found no ordinary moment that needs the old arm either, since `measure_rooms` measures as soon as it is called.
- **3: 1000 is Qt's number**, and should not be written as if it were ours.
- **4:** its words for `narrowest_screen`.
- **6:** a crate without an item has nothing to check.
- **Not option (b)'s `otherwise_characters`:** every plan would carry a number for a fault.
- **Not option (c)'s fifth kind.**

## The alternative

```rust
// diogenes-plan/src/kde.rs: 0062 section 1, one field changed
Contents {
    /// How many rows are looked at, those in view first. It decides which names the column is wide enough for.
    rows_looked_at: KdeRowsLookedAt,
    least_characters: u32,
},
pub enum KdeRowsLookedAt {
    /// What `QHeaderView::resizeContentsPrecision` is when nobody sets it (1000 in Qt 6.12). The realiser sets nothing.
    ToolkitsDefault,
    /// `setResizeContentsPrecision(rows)`.
    AtMost { rows: u32 },
}

// diogenes-plan, shared
/// Whether a format can say what the widest text for such a value is. An exhaustive match, no `_`.
pub const fn has_a_widest_text(value: CellValueType) -> bool {
    match value {
        CellValueType::ByteCount | CellValueType::Timestamp | CellValueType::Ratio | CellValueType::Flag => true,
        CellValueType::Text | CellValueType::Kind | CellValueType::Count => false,
    }
}

// diogenes-plan/src/windows.rs; macos.rs has the same with `EstimatedPt`
pub enum WindowsColumnWidth {
    /// As on GNOME (0043) and KDE (0062).
    WidestOfFormat,
    /// A width nobody has seen in a window. M8.Win-c looks, and takes this variant out.
    EstimatedEpx(u32),
}
```

| Point | Ruling proposed |
|---|---|
| 1 | The proposition's fallback, **and** a conformance property (the next free number) in each idiom crate that has `WidestOfFormat`: *no column asks for a widest text that its value has not*. One test in each realiser: `widest_samples(v).is_some() == has_a_widest_text(v)` for every value |
| 2 | `ByteCount`, `Timestamp`, `Ratio`, `Flag`: `WidestOfFormat`. Text, kind, count and the name's first width: `Estimated…`, with today's numbers. `0064`'s sentence stays, with one addition: "`Estimated…` is the one exception; it goes with M8.Mac-b and M8.Win-c." |
| 3 | `ToolkitsDefault` in KDE's rule. If the gate of `0062` section 6 is missed, the *rule* says `AtMost { rows }` with its reason, as `0062` has it; not less than 200 |
| 4, 6 | the proposition's words |
| 5 | the motion's table is the classification. The 10 s stay mechanism: saying a number to a person does not make it a preference. The 1 of `job/window.rs:46` gets a mark. One addition below |

M3.AI builds point 3 and KDE's half of point 1. M3.AM builds the rest: it is already in all four idiom crates and `plans/` (for `SEEN`).

## Where the proposition goes wrong

### A. KDE: a number that a person sees, put where nobody can find it

The proposition says that how many rows are looked at is "in no plan", and that a smaller number, "if the gate asks for one, is mechanism and is marked".

It is not only a cost. I ran `QTreeView::sizeHintForColumn(0)` with Qt 6.12.1 in PySide6, offscreen, Fusion, DejaVu Sans at 9 pt: a flat list of photographs (`IMG_00000.jpg` …) with one name of 70 characters in row 600, scrolled to the top.

| Precision | Width asked, 2000 rows | 100,000 rows | Time, 100,000 rows |
|---|---|---|---|
| 200 | **118** | **118** | 0.8 ms |
| 1000 (default) | **456** | **456** | 3.7 ms |
| −1 (all) | 456 | 456 | 457 ms |

(Python's standard model, not ours. An earlier run with another font gave 113 and 436: other widths, the same finding. Script: `litigation/65against/p.py` in the session's scratch directory.)

`0062` section 3 makes the column `max(asked, left)`, and its own run had 381 as what is left at 10 pt, less than the 456 needed here at 9. So on Plasma the same archive opens with that name whole at 1000 and cut at 200. The floor for rows in view does not even this out: it promises sixteen characters, not the name.

Suppose the gate is missed, which `0062` foresees. By the proposition, a `// mechanism:` line in `columns.rs` then changes which names are whole in every app on this library. `plans/kde/` shows no difference, `--explain` says nothing, and no app can undo it. The gallery's lists may be short enough to look at every row; the archiver's are not. `CLAUDE.md`: "Expose real choices", and heuristics "must be overridable by a caller who knows better".

By `0064`'s own question it is not mechanism either. Kind 4 is "**only** that the program would misbehave". Take 200 in place of 1000 and somebody would rather have the other: kind 3, which comes first. So the proposition puts a chosen number into a realiser, in the record that is to say that a realiser has none. `0062`'s judge saw what is at stake: "Ours depends on which thousand rows were looked at."

`ToolkitsDefault` satisfies kind 2 as well as the proposition does: no number is written and Qt's name is in the documentation. It keeps the place where the other answer goes.

### B. GNOME and KDE: a wrong plan that ships

Under the proposition a plan that asks for a widest text that is not there "is reported". On GNOME that is `g_critical` (`cell.rs:107`), at run time, on the machine of whoever uses the app.

The motion says that `0043` has a test that no plan asks for this. `0043` asked for one. What I found is weaker:

- `format.rs:243` says that this "is held in `diogenes-idiom-gnome`". There, one test (`resolve_toy.rs`, from line 983) pins the widths that the *standard* table gives.
- GNOME's `conformance.rs` has no property about widths. So whatever does not come from the standard table is not looked at: an override in the app's own idiom crate (`GnomeAuthoredFragment::Part` replaces a whole list, columns and all), or another app's own `GnomeIdiomRules`, whose `column_widths` is a public field.

So: the archiver wants "Type" shown on GNOME after all, exactly as wide as it needs, and writes that list by hand in `apps/archiver/idiom/src/gnome.rs` with `WidestOfFormat` for the column of `Kind`. It reads well. The pinned test does not see it, since it resolves a toy with no overrides. `plan --check` does resolve it, and has nothing to say. The column is then as wide as the word "Type", and every value longer than that is cut. With today's code it would have had sixteen characters; the proposition makes the outcome worse and catches it no earlier.

With the property, `plan --check` is red before anything is built, and says which column, which value and what to write instead (`Characters(n)`). It checks the archiver only; another app gets the same answer where it calls `gnome_conformance` on its own plan. The proposition's fallback is then right, because it is only for a plan that nobody checked.

### C. Windows: an estimate that arithmetic already refutes

`Timestamp` is 150 epx, "estimated for 9 pt Segoe UI". I measured the text "12/28/2026 10:58 PM" in Selawik at 12 epx (Microsoft calls it "an open source replacement for Segoe UI", and says that its kerning is missing, [README](https://github.com/microsoft/Selawik)); margins not counted:

| Text size | 100 % | 125 % | 150 % | 200 % | 225 % |
|---|---|---|---|---|---|
| en-US date, epx | 114 | 142 | **170** | **227** | **256** |
| "28.12.2026 22:58" | 89 | 111 | 133 | **177** | **200** |

Windows offers 100 to 225 % ([Text scaling](https://learn.microsoft.com/windows/apps/develop/input/text-scaling)). The same page says that GDI does not scale text by itself, so our list has to do it. Once it does, at 150 % an American date as long as that one is cut (one with single digits may still fit), and at 200 % every German one is.

`0062` asks M8.Win-c to look: "are dates whole with larger text"? If not, `WidestOfFormat` is to be tried first. The answer does not need a screen: no fixed number holds a text that grows to 2.25 times its width. `0064` section 7 says it: "Relations can be stated now, since they are true unseen."

By the proposition, M8.Win-c writes a list that reads `width: u32`, sees cut dates, then changes the plan type, the rules, `plans/` and what it has just written. Now it is a type that no realiser reads.

**Why not all of option (b)?** For text, kind, count and the name, sixteen or nine characters on Windows would be a choice made without looking, which `0064` section 7 forbids. How the name's column behaves on macOS is open (`autoresizesOutlineColumn`). These stay as they are. But they say so in their type: the exception cannot spread to a fifth kind of value unnoticed, and it ends when somebody deletes a variant and the compiler names every place. The proposition's exception is a sentence in a record, and the field goes on being called `width: u32`.

macOS is the weaker half of this point. I know of no text size there that every app must follow, and I measured nothing. What remains is locale, which `0062` asks about as well, and one shape for four platforms.

### D. A smaller thing: one list and not two

For point 5 the proposition wants the package to append every number to `0064` in a dated table. `0064` section 5 already has that list, and it cannot go stale: the marks in the source, which `plan --report` prints. A second one in a record is wrong after the next commit. The package should mark, and bring back only what fits no kind.
It should also turn `PATIENCE_MS` into a `Duration`. Then the check sees it, instead of a record remembering that the check does not.

## What this costs, and where it is weak

- **One enum on KDE, one on each of macOS and Windows, one function, one property.** More than the proposition, whose first merit is that it is small. Most of it is in files that M3.AI and M3.AM have to open.
- **It amends `0062` in one more place:** "Until then their numbers stay" becomes true of three kinds of value and the name. That is a conflict with a ruling of the same day, and the judge should say so in as many words. The motion leaves it open (its question 2).
- **`ToolkitsDefault` may never be replaced.** If the gate is met and no app asks, the second variant is unused. I think that is cheaper than a number that nobody can find.
- **`has_a_widest_text` could differ by platform one day**, for instance if one of them writes a count with a widest form. Then it moves into the idiom crates. GNOME's code and `0062`'s list for KDE agree today.
- **`WidestOfFormat` on Windows has not been seen there.** Whether the relation looks right, with comctl32's margins, is still M8.Win-c's to look at. But a relation that is slightly off is mended in one place, for every font.

## Not checked

Our app on any desktop; how KDE's column looks with either precision in Breeze; real Segoe UI; `AtMost` against the 16 ms gate with our model; anything on macOS.
