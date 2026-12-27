# Brief 55, against: the whole archive, but the folder one is in comes first

**Position.** The proposition is right to search the whole archive and to show no folder on the way, but it throws away the one thing it knows about the person, the folder they are in, and as it stands its one list contains far more than was found. I champion **(D), nearest first**: one list of everything in the archive whose *own name* was found, what is below the folder one is in first, then the rest under the heading "Elsewhere in “linux.tar.xz”"; at the top of the archive there is no heading, and (D) is (C). In a tree a folder on the way goes on standing for what is shown of it, but the *row* says so before anybody acts, instead of a job afterwards.

Checked on 2026-12-27: our sources and the guidelines read; two throwaway experiments run (below). I did not run our app, and I compiled none of the types sketched here. The experiments are `count.py`, `k.rs` and `sec.py` in `litigation/55against/` of the session's scratch directory.

## What the proposition gets right

- **Coverage is the whole document on all four platforms.** The store has searched all of it already. (B) hides an answer in order to offer a button that brings it back.
- **No row for a folder on the way**, where one folder is shown at a time. Neither GNOME app has one (both seen running, `docs/research/gnome.md` §22).
- **A found folder is the whole folder**, as in Files.
- **What a search shows is the platform's**, with a `Because`.
- **In a tree, (i).** D6.3 binds, and I do not reargue it.

(D) keeps all five. We differ on order, on what counts as found, on how a person hears of a part, and on Windows.

## 1. (C) buries what the person was looking for

The motion calls this (C)'s strongest objection, and the proposition does not answer it. I counted, in this repository's own tree (2,700 entries without `target/`), standing in `crates/diogenes-store/src` (77 entries). Names compared without case, finds sorted by name as (C) would have them:

| Typed | Found in the archive | Found below this folder | Row of the first of those in (C) | in (D) |
|---|---|---|---|---|
| `m` | 1,249 | 13 | **362** | 1 |
| `mo` | 98 | 9 | **72** | 1 |
| `mod` | 81 | 8 | **65** | 1 |
| `sel` | 24 | 2 | 20 | 1 |

A 900×600 window shows 16 rows (`gnome.md` §8). In each of these cases nothing that is on the screen comes from the folder the person was looking at. They typed a letter to narrow a short list, and the short list went away.

The page of the guidelines that the proposition rests on has a second rule: "**Results should be ordered in a way that ensures that the most relevant items are displayed first**" ([search](https://developer.gnome.org/hig/patterns/nav/search.html)). The proposition takes "global" from it and leaves the order as question 8. The two rules belong together: global is bearable *because* the relevant comes first. The folder one has walked to is the only evidence of relevance that we have, and it is good evidence.

Apple's page has the same pair: "Default to a broader scope and let people refine it as they need" ([search fields](https://developer.apple.com/design/human-interface-guidelines/search-fields)). (C) has no refinement but typing a path, "which nobody is told", as the motion says.

**(D) also answers "does that read as a search?"** The person's own rows stay at the top and get fewer with each letter. What jumps to a hundred thousand and back is below them, under a heading.

It also makes the path bar true. By `0003` amendment 65 a filter does not leave the folder, so under (C) the bar says `src` over a list that has nothing to do with `src`. Under (D) it names what the first rows are from.

## 2. "What was found" is not what the proposition thinks it is

By `0003` amendment 63 an entry is found if its *path* contains the text. In a tree that is harmless: it only means that a found folder has its contents. In one list it is a disaster, and archives make it the ordinary case, because so many have one top folder named after the thing inside.

**Counted, in the same tree:** "diogenes" is in the names of 42 entries and in the paths of **2,700 of 2,700**. Whoever types the project's name into a source archive gets all of it, flat, and the 42 are lost in it.

The proposition says "a folder has a row only if its *own name* was found" and says nothing of files, though they are what floods the list. It leaves this as question 4. But that is not a detail: without an answer, (C) is worse than what is built.

**The answer needs no second search and does not contradict amendment 63.** Call an entry *found itself* if a match *ends* in its own part of the path (with the "/" before it).

- "docs" finds `docs` itself; the files in it are only *in* something found. A file `docs/docs-old.txt` is found itself as well.
- "docs/" finds what stands directly in `docs`. "deep/b" finds `docs/deep/b.txt`. So the path still counts as soon as somebody writes one, and nobody has to be told of a mode.
- What is found itself, together with what is in it, is **exactly** the set of amendment 63. The tree does not change by one row.

I ran that last claim: every text of up to 4 letters over `a`, `b`, `/` against every well-formed path of 9 letters, 1,509,120 entries. The matcher agreed with a direct search each time, and so did the two sets. The change is one state in the automaton of `filter.rs`: after a complete match it falls back as after any other, where today it stops.

## 3. The found folder that comes out empty

"Such a row is the whole folder, with everything in it." In a flat snapshot today's code gives the opposite. `everything_selected` (`crates/diogenes-store/src/collection/worker.rs:180`) takes a folder's contents from `snapshot.children_of(folder)`. If all finds hang under one parent, that is nothing: the job gets the folder's entry and no more. The motion says so of `SideBySide` and not of its own proposition. In (D) this is part of the type (below): a row in one list resolves through the *table*, by `EntryTable::everything_in`, which exists.

This does not break D6.3. "What cannot be seen is not selected" is about rows that a filter hides *inside a row that shows less*. A found folder is a folder, and its row says how much is in it.

## 4. In a tree, a remark afterwards is too late and too frequent

The proposition keeps (i) and adds: "an extraction that took part of a folder says that it did."

- **Too late.** The folder is on the disk already, incomplete.
- **Too frequent.** On KDE, search "b.txt", Ctrl+A, "Extract". The selection has `docs` and `deep` in it, both on the way. So a gesture the motion calls likely, which did exactly what was asked, ends with a remark that something is missing. After the third time nobody reads it, not even when it matters.
- **It asks a job to know about a search.** A job gets `EntryRef`s. That a list was narrowed when they were chosen is the store's knowledge.

**The row should say it, while one can still decide.** In our list a folder has no size (`apps/archiver/core/src/facts.rs:119`), so on KDE that cell is free. During a search, a folder on the way says "1 of 2 files" there. That works closed as well as open, so it meets the motion's own objection to (i), including the case of more than 50,000 finds, where KDE opens nothing. Ark shows the *whole* folder's size there and extracts the whole folder; we extract the part, so we say the part. In both, the row tells the truth about what comes out.

I concede that this departs from Ark, as (i) does. If the judge finds that "we think of Ark and Dolphin, primarily" outweighs D6.3, then D6.3 has to be amended openly; a remark at the end of a job does not settle it.

## 5. Windows is decided without having been looked at

The proposition gives Windows "GNOME's answer when it is built". The motion's own table says "not verified" twice for File Explorer. The one thing it has is Microsoft's advice "To find files stored inside a folder, search from a folder like Downloads" ([Microsoft](https://support.microsoft.com/en-us/help/4026289)): there, the folder one is in *does* matter to a search. (C) gives that habit nothing. "The four platforms are peers" (VISION.md) forbids inheriting an idiom by default.

I would rule only what is shared: coverage is the whole document, and the store offers the layouts. Which one Windows takes is M8.Win-c's, with a source. (D) leaves it a layout that respects the folder; (C) does not.

## The alternative, concretely

```rust
// diogenes-store/src/collection: beside `sort` and `filter` in DerivationBasis and CollectionSnapshot.
// Not in CollectionArrangement, which holds for every open document; `nearest_to` is one document's.
/// How the rows stand while there is a filter. Without one it does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundRowsLayout {
    /// Where they are, with the folders on the way to them. For trees.
    InTheirFolders,
    /// Every entry that was found itself, under one parent, `None`. No folder on the way.
    InOneList {
        /// What is below this folder stands first. `None`: nothing does, for the top of the document.
        nearest_to: Option<EntryId>,
    },
}

// filter.rs, in place of `shown: Vec<bool>`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FoundAs { Hidden, OnTheWay, InsideWhatWasFound, Itself }

impl CollectionSnapshot {
    /// How many rows of the one list are from below `nearest_to`; the rest are from elsewhere.
    pub fn nearest_rows(&self) -> Option<u32>;
    /// Of a folder on the way: the files shown below it, and all of them. `None`: it is whole.
    pub fn shown_part_of(&self, folder: EntryId) -> Option<ShownPart>;   // { files: u32, of: u32 }
}
```

`everything_selected` asks the layout: `InTheirFolders` goes through the snapshot, as now; `InOneList` through the table. Each entry comes out once, as now.

```rust
// diogenes-plan/src/gnome.rs: a field of GnomeColumnViewPlan
pub struct GnomeFoundRowsPlan {
    pub place: GnomeFoundPlace,             // UnderTheName: a second, dimmed line in the name's cell
    pub elsewhere: PlanMessage,             // "Elsewhere in “{archive}”"
    pub show_in_folder: ActionId,           // Files' "Open Item Location", Ctrl+Alt+O
    pub because: Because,                   // gnome.collection.found-nearest-first
}
```

**In GTK the heading is stock.** `GtkColumnView` has had `header-factory` since 4.12 ([docs](https://docs.gtk.org/gtk4/method.ColumnView.set_header_factory.html)); the model implements `GtkSectionModel` ([docs](https://docs.gtk.org/gtk4/iface.SectionModel.html)), and `gtk4` 0.11.5, which we use, has `SectionModelImpl` with the one method `section(position) -> (u32, u32)`. Our model answers from `nearest_rows()` in O(1). There is nothing custom-drawn.

**Run:** GTK 4.24.1, `tools/headless-run --desktop gnome`, a Python replica and *not our adapter*. Four near rows, then 99,996 others added below them in one signal, each row with its place on a second line. Painted after 98 and 151 ms (two runs), and GTK asked for 203 rows, not 100,000. The near rows stayed where they were.
One wrinkle: on that signal the view scrolled 42 pixels, so a heading over the *first* section went out of sight; setting the position to 0 brought it back. That is one reason why only the second section gets a heading. The path bar already names the first.

### The motion's questions

| | |
|---|---|
| 1, 2 | (D) for GNOME. Coverage is the same everywhere; layout is each platform's, and Windows' is M8.Win-c's |
| 3 | A found folder: whole. On the way, in a tree: what is shown, and the row says how much. "Select All" in one list takes the finds, with found folders whole |
| 4 | What was found itself (section 2). Amendment 63 stays true of trees |
| 5 | Under the name, as in Files. Archive Manager's "Location" is out of view at its own first width (seen running), and `0043` leaves no room for a column |
| 6 | The path bar stays. Escape ends the search in the folder one never left. Return on a found folder, and "Show in Folder", go there and end the search |
| 7 | "No Results Found" is now true of the whole archive, and needs no button. `gnome.part.filter` can cite its page truthfully |
| 8 | Near before far; within each, as the list was sorted. No score to explain |
| 9 | A type of its own. `EntryArrangement::SideBySide` stays what it is: a table without folders |

## Where the proposition goes wrong and (D) does not

1. **GNOME, a source archive.** Somebody in `crates/diogenes-store/src` types "mo". (C): 98 rows, theirs from row 72 on; they see none, and conclude that the file is not there, or go up and down by hand. (D): their nine, then "Elsewhere in “diogenes.zip”".
2. **GNOME, and Windows by inheritance: the project's name.** "diogenes" with paths compared, as ruled today: 2,700 rows of 2,700. (D): 42.
3. **KDE, Ctrl+A in a search, "Extract".** The proposition: exactly the found file comes out, and a remark says that folders were extracted in part. (D): no remark; `docs` said "1 of 2 files" before.
4. **GNOME, "deep", the folder selected, "Extract Here".** With a flat snapshot and today's resolver the promised whole folder is an empty one. (D) resolves through the table.

## What (D) costs, and what it does not settle

- **No archive manager has this heading.** Neither Files nor Archive Manager divides its finds so. I argue from the guidelines' two rules and not from precedent; whoever wants precedent alone has to choose between two GNOME apps that disagree.
- It costs more than (C): a partition after the sort, one interface on the model, one factory. The one list, the place, the command and the resolver (C) needs as well.
- "Select All" takes what is under "Elsewhere" too. (C) has the same reach and no heading to warn of it; the side pane's count is what remains.
- Not measured: a letter typed into 10⁶ entries with all finds in one list, in our store.
- **If this is too much for one package, W1 is mended first by section 2 and the resolver:** the list shows what was found itself, whole, with `nearest_to: None`. That is (C) done safely, and the heading is added without undoing anything.
