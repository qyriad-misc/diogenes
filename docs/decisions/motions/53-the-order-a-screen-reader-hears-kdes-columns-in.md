# Motion 53 — In which order does a screen reader hear KDE's columns?

Due before: M7.B. **Held until somebody has heard Orca over the list on KDE.**

(Raised by M3.Y as 0056 amendment 6 and by reader D of the short second reading of M3. Ruled by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*Somebody puts "Modified" in front of "Size", by keys or by dragging, and the list keeps it so. Whoever sees reads "Name, Modified, Size". Whoever listens hears "Name, Size, Modified". Is the list's model to take the order that somebody gave the columns, so that a screen reader reads them as they stand?*

It needs a little lasting shape: whether the order of the columns is the header's affair or the model's, in `crates/diogenes-realise-kde/src/collection/`.

## What the code does today (read)
- The model has the columns in the plan's order, and the header moves its sections: `KdeColumnsThere` says "in the plan's order, which is not the one in which somebody sees them" (`crates/diogenes-realise-kde/src/collection/columns.rs`). A drag does the same by itself.
- **A column that is put away is taken out of the model**, because Qt's accessibility tells a screen reader of a hidden column as if it were there (the same file). So for *which* columns there are the model already follows the person; for their *order* it does not.
- The first column holds the tree. Qt lets no other in front of it, and the keyboard's place is kept by it. All that follows is about the others.

## What has been ruled
- **`0056` section 4**: the order that somebody gave the columns is kept, and `put` finds a column's place by it. Which order the *model* has nobody ruled; amendment 6 says what was built, and that it departs from nothing.
- The owner has said nothing of it.

## What the platforms do

| | What a screen reader gets after a column was moved | Source |
|---|---|---|
| **Qt**, any `QTreeView` | the model's order: the accessible children go by logical index. Only their places on the screen say otherwise | by experiment (`docs/research/columns-by-keys.md`) |
| **KDE's apps** with such a view | the same, since nothing in Qt offers another way (inferred; none was listened to) | – |
| **GNOME** | the order on the screen: a `GtkColumnView` moves the column itself (inferred from our own list, which inserts it at its place) | `docs/research/columns-by-keys.md` |

**What Orca makes of it is not known.** Whether it reads a row whole, by the cell, or its name alone was not heard on KDE. On GNOME its log had the name only (M3.X).

## The options
**(a) No: the header alone moves**, as in every Qt app with such a view.
*Gives* what KDE's users who listen have everywhere, and no code. *Against:* somebody who asks for "the next column" is told of one that is not next; and whoever sits beside them sees another list.

**(b) Only for a view that begins with a kept order.** The model is made with its columns in that order, and nobody is dragging then. A drag shows in the next view.
*Gives* the order that somebody chose, in every list but the one where they chose it, with no change under Qt's hands. *Against:* the same list reads differently before and after it is opened again, which is hard to explain.

**(c) Also after each drag**, by moving the column in the model when the header says that a section was moved, and putting the section back.
*Gives* the same order for all, always. *Against:* it changes a model from within the header's own signal, and the header then has to forget what it just did. The selection, the sort arrow, the widths and the keyboard's place all go by the logical index, so each has a chance to come apart.

## Proposition (a strawman, written to be attacked)
**Option (b).** A view that begins with a kept order has its model in that order. `KdeColumnsThere` holds the columns in the person's order and not in the plan's, and no section needs to be moved at the start. A drag, and "Reset Columns", move sections as today, and the next view reads as they stand.

## What a ruling must decide
1. (a), (b) or (c).
2. If (b): what "Reset Columns" does in a view whose model has another order than the plan.
3. Whether the documentation of the plan has to say that KDE reads in one order and shows another, if (a) holds.

## Things the advocates should weigh
- Taking a hidden column out of the model has the same reason as (b): what a screen reader would be told. Is there a reason to stop at half of it?
- Whoever listens and moves a column does it by keys, in KDE's own way, if there is one at all: 0056 deferred 3 has it that nothing moves a column by keys on KDE. So the order was made by somebody who used a pointer. Do two people use one account?
- If Orca reads the name alone, all three options sound the same.

## Meanwhile
As built, option (a).

## Not checked
Nobody has listened. Before this is litigated: Orca over our list on KDE, with a moved column, a row read whole and by the cell; and the same over Dolphin's details view, which is no `QTreeView`.
