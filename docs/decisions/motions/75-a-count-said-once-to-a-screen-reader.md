# Motion 75 — On KDE, where is "1 of 11 files" said, so that a screen reader says it once?

(Raised by the third reading at the end of M3, share F, on 2027-01-02, from what M3.AR heard: `0074` amendment 6. **Held**: see "When".)

## Question
*A folder that a search shows in part says "1 of 11 files" to a screen reader twice: once as the description of its name's cell and once as the name of its "Size" cell. Orca reads both. Is that right, and if not, which one goes?*

## What happens today
- Orca 51.1, run without a voice and made to write what it would say (`docs/milestones/m3/kde-brings-along-orca.txt`): "source-tree expanded", "1 of 11 files", "1 of 11 files". It never says "+10", which is what the cell shows (`0074`).
- The sentence is the accessible description of the cell with the icon (`0061` section 7, amendment 24) and, since `0074`, the `AccessibleTextRole` of the "Size" cell, so that nobody hears "+10" without its meaning.
- It was twice before `0074` too: then as the description and as the cell's own text.

## What has been ruled
`0061` amendment 24: "the tool tip is on every cell, the description once". `0074` section 3: the cell's spoken name is the sentence. `0074` Deferred 2 left "what a screen reader says of the row" to a listener. `0071` amendment 1 orders what a row's description says: doubt, spelled form, count.

## The options
**(a) Twice, as now.** Whoever reads the row hears it twice; whoever goes to either cell alone hears it once.
**(b) The description has it only while the "Size" column is not shown.** The reader of the third reading leans to this. *Against:* what a row says then depends on which columns somebody has shown.
**(c) The description keeps it, and the cell is called what it shows, "+10".** *Against:* `0074` gave the cell the sentence because "+10" alone says little to the ear.

## Proposition (a strawman)
**(b).**

## When
Not before somebody has listened to Orca reading such a row in a real session, cell by cell and as a whole row, since how Orca reads a row of a tree (all cells, or the current one) decides how often the sentence is heard, and the log of one run is not that. Due before M7.C, which is KDE's collection for accessibility.

## Meanwhile
As built: twice.

## Not checked
Nobody has heard it. Orca's setting for reading a whole row or a cell was not looked at.
