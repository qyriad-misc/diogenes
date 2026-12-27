# Motion 55, brief for: a search covers the whole archive everywhere, GNOME lists what was found, and no row there stands for less than it says

**Summary.** On GNOME a search should list what was found in the whole archive, each find with its place, and a folder only where the text ends in the folder's own name, in which case it is the whole folder (option C). In a tree, a folder on the way goes on standing for what the search shows of it (option i), and the extraction then says so. With one rule for what gets a row, "Select All" in a search extracts the same files in the list and in the tree. I built that rule in a scratch copy of the store and it held in 1500 random cases.

## The proposition, and what I changed in it

> **What a search covers is the same on all four platforms: the document. What it shows is each platform's, in its plan.** Where one folder is shown at a time, a search shows one list. An entry has a row there **if the text ends in its own name**. A folder that has a row is the whole folder. Finds in the folder one came from stand first. In a tree, amendment 63 of `0003` holds unchanged, and an extraction that took part of a folder says that it did.

| | Strawman | Here | Why |
|---|---|---|---|
| 1 | a folder has a row "if its own name was found"; path or name left open | "the text ends in its own name", for files and folders alike | Settles item 4 without a second kind of comparison, and keeps amendment 63's promise that the same entries are found |
| 2 | the whole archive, in one order | finds below the folder one was in come first, under a heading | Answers the strongest objection to (C) |
| 3 | "says that it did" | one more cause in the account of `0033` | A place for it exists already |
| 4 | Windows "gets GNOME's answer" | the layout and the cover; its words and where the place stands are M8.Win-c's | What Explorer shows is not verified |

**Change 2 can be struck out without harm to the rest.** It is the only part that neither GNOME app does.

## Why

### 1. It is the only option in which the fault cannot be stated

W1 is a row called `docs` that means "one of the two things in `docs`". (A) keeps that row and explains it, in the row, at the end of the job and on the empty page. (B) and (C) have no such row. That is worth more than a good explanation, because every later action on a row (delete, drag, copy, properties, scripts) would need the explanation again.

`0003` D6.3 says "what cannot be seen is not selected". In a tree the user can see what a folder on the way holds. In a list of one folder they cannot. So today's GNOME keeps the letter of amendment 63 and breaks its reason.

### 2. The guidelines ask for it, and the reason they give fits an archive

"Search should be global and return results from all views, as opposed to just returning results from the current view. This makes search more predictable and minimizes user error as a result" ([HIG, Search](https://developer.gnome.org/hig/patterns/nav/search.html)). W2 is such an error: "No Results Found", with the file one level up. `gnome.part.filter` cites this page already, and would then be true to it.

GNOME's own archive app does this: Archive Manager switches to `FR_WINDOW_LIST_MODE_FLAT` over the whole archive and hides its location bar meanwhile ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L4481), and line 1606). Both facts were also seen running (`docs/research/gnome.md` section 22).

Files begins at the folder one is in. Its button "Search Everywhere" is for a disk, where looking everywhere is another, slower search. In our store the whole document has been narrowed by the time any row is shown (`filter.rs`). Under (B) we would hide an answer that we have, and offer a button to reveal it.

### 3. One rule makes the platforms agree on what they act on

Take "docs". By amendment 63 everything under `docs/` is found, since the path contains the text. A tree shows that as a folder with its contents. A plain list of all that is found would have `docs` and every file under it. By the rule "the text ends in its own name" the list has `docs` alone, as Files does, and it is whole. "docs/a" finds `docs/a.txt`, because the text ends in that name. A folder's name counts with a "/" after it, so "docs/" gives the folder.

An entry is found by its path exactly if it, or a folder above it, has the text end in its name. So **the rows of the list, with what is in them, are the finds of the tree**, less the folders on the way.

*Run:* a throwaway change to a copy of `diogenes-store`, not our app and with no toolkit. "Select All", then `DerivationWorkers::resolve`:

| Text | Rows today | Rows in one list | Files extracted, both |
|---|---|---|---|
| "b.txt" | `docs` | `docs/deep/b.txt` | `docs/deep/b.txt` |
| "docs" | `docs`, `src` | `docs`, `src/docs.rs` | the two in `docs`, `src/docs.rs` |
| "s/deep" | `docs` | `docs/deep` | `docs/deep/b.txt` |
| "txt" | `docs`, `other`, `readme.txt` | the four files | the four files |

Over 1500 random archives and texts (990 found something) the files were the same every time. The archives listed files only: a tree also takes the entry of a listed folder on the way, which makes no difference to the files.

This answers item 2 of the motion. If the cover differed, the same letters and the same "Select All" would put different files on the disk. That is a difference of meaning and not of idiom.

### 4. The four rows of a folder become a hundred thousand, and back

They do, at the first letter. Files goes from a folder to all below it in the same way (read, not timed). The guidelines want search "live". What it costs, from the letter to the store's new rows, release build, one run on a busy machine:

| Shuffled names, in 1000 folders | 10⁵, today's layout | 10⁵, one list | 10⁶, today's | 10⁶, one list |
|---|---|---|---|---|
| the first search of a listing | 23 ms | **90 ms** | 176 ms | **905 ms** |
| one that finds a hundredth | 23 ms | 24 ms | 184 ms | 227 ms |
| one that finds everything | 22 ms | 31 ms | 235 ms | 369 ms |
| one that finds nothing | 21 ms | 19 ms | 144 ms | 150 ms |

- The first column of each pair has my extra pass in it too, so it is not the product's time.
- The 905 ms are, for 701 of them, one sort of all names across folders, done once and kept. With accents it is 1.6 s of 2.9 s. It is on the worker, and is given up for a newer letter. Sorting only what was found, unless that is most of the archive, would avoid it for longer texts. I did not build that.
- The interface pays for the rows in view: showing 10⁶ anew blocks it for 75–82 ms (`gnome.md` section 8, `Rebuilt`). Two-line rows were not measured.

## What it is in Rust

```rust
// diogenes-plan/src/gnome.rs. The Windows plan gets the same field.
GnomePartRealisation::SearchBar { /* as now */ found: GnomeFoundLayoutPlan }

/// What takes the place of the rows while something is searched for.
pub enum GnomeFoundLayoutPlan {
    /// The list as it is, narrowed. For a list without folders.
    Narrowed { because: Because },
    /// Everything that was found in the document, in one list.
    OneList {
        place: GnomeFoundPlace,                      // UnderTheName
        nearest_first: Option<GnomeFoundHeadings>,   // “In “{folder}””, “Elsewhere in This Archive”
        because: Because,
    },
}
GnomeCatalogAction::OpenItemLocation                 // Ctrl+Alt+O

// diogenes-store/src/collection/order.rs. A field of `DerivationBasis` and of the snapshot, beside `arrangement`.
pub enum FoundRowsLayout {
    #[default] InTheirFolders,
    /// The snapshot's root is what was found: every entry in whose own name the text ends. A folder among them has all its children.
    InOneList { nearest: Option<EntryId> },
}

// filter.rs: beside `shown`, one flag more for each entry
/// The text ends in this entry's own name, or in the `/` after it if it is a folder.
ends_here: Vec<bool>,
```

- **On the snapshot, not on `CollectionArrangement`.** That type is what somebody is used to, for every document (its own documentation). I put it there in the sketch, and it is the wrong place, since `nearest` is one document's.
- **The snapshot's calls stay.** In one list the root's children are the finds. `locate` answers for rows alone, so D6.3 holds: what is inside a found folder is not itself selected. `everything_selected` works as it stands, but for its branch for unlisted folders past the limit, which asks `locate` and has to ask the filter.
- **A step between the two layouts is `Rebuilt`.** Within one, a letter is `Spliced`, as now.
- **An invariant I had to find:** a found folder in a found folder must have its children laid down once. Otherwise "a" in `a/a/a/…` multiplies the rows with each level.
- **`EntryArrangement::SideBySide` stays** what it is: an app's choice of a table without folders.

## Worked example 1: "b.txt", select what is seen, "Extract Here"

`docs/a.txt`, `docs/deep/b.txt`, `other/c.txt`; somebody is in `other`.

| | Sees | Gets | Is told |
|---|---|---|---|
| **GNOME** | `b.txt`, and "docs/deep/" under it. Not "No Results Found" | `docs/deep/b.txt` | finished, and that is the truth |
| **Windows** | the same row; where the place stands is M8.Win-c's | the same | the same |
| **KDE** | `docs`, `deep`, `b.txt`, open. They select `docs` | the same file | finished, and "Of one folder, only what the search found was extracted." |
| **macOS** | the outline, as KDE | the same | the same, in its plan's words |

In GNOME, Open Item Location ends the search, goes to `docs/deep` and selects the file. Escape goes back to `other`, which was never left (amendment 65).

## Worked example 2: somebody in `src`, 100,000 entries, types "main"

- **GNOME, Windows:** first "In “src”" with `main.rs` and `deep/main.rs`, then "Elsewhere in This Archive". Each part is in the order of the list. The guidelines ask "that the most relevant items are displayed first", and the folder somebody went into is the one sign of relevance that we have. It is a partition, as "folders first" is.
- **KDE, macOS:** the tree, with `src` among the other folders that have finds. Nobody is "in" a folder there.
- **A folder `main`** among the finds is whole. Return on it ends the search and goes into it, so nobody stands in a folder that is secretly narrowed.

GTK has headings in a column view since 4.12 ([`set_header_factory`](https://docs.gtk.org/gtk4/method.ColumnView.set_header_factory.html)) for a model with [`GtkSectionModel`](https://docs.gtk.org/gtk4/iface.SectionModel.html), and gtk4-rs 0.11.5 lets our model implement it (`SectionModelImpl`). Read, not run.

## The tree: (i), said aloud

(ii) is Ark's, and was seen running: "Selected files only" on a found `docs` also gives `a.txt`. The owner thinks of Ark on KDE, so this is a real departure. I still ask for (i):

- Under (ii), selecting `docs` after typing "b.txt" acts on `a.txt`, which the search has just taken off the screen. For a later "Delete" that is the loss D6.3 exists to prevent, and a row should not mean one thing for one verb and another for the next.
- The mistakes are not equal. Under (i) somebody has too few files, is told, and extracts again. Under (ii) they have files that they did not see selected, and Ark gives no sign beyond a size in a row and a panel.

**Where it is told.** `0033` has an account with classes and words in each plan. This is a new cause, `FolderTakenInPart`, in a class of its own that amounts to `JobEndStanding::AsChosen`: known, not alarming. The resolver knows of each selected folder whether something in it was left behind, and passes that on with the entries.

**This alone mends W1**, if the rest is too much for one package, and it is not thrown away later: KDE and macOS need it.

## The other points of the motion

- **5, the place:** under the name, as Files (`files-search-from-the-parent.png`). Archive Manager's column was out of view at the 600 pixels its window opens with. At 360 the name keeps its sixteen characters. The place is cut in the middle, and is part of what a screen reader says of the row.
- **6, the path bar:** hidden while there is one list, since it would name a folder that the rows are not from.
- **7, words:** "No Results Found", "Try a different search" stays, and is true at last.
- **8, order:** as the list was sorted, within the two parts. Equal names go by their place.

## What it costs

- **A second shape of snapshot**, in the crate where mistakes are dearest. My sketch was some 70 dense lines, and the 35 tests in `filtering.rs` and `derivation.rs` pass with the layout off. The product also needs the scale session run with it on.
- **A wait at the first search of a very large archive,** above.
- **GNOME and KDE look different in a search.** They should: Ark shows a tree and Archive Manager a list.
- **Two-line rows** in a search, one more command, and headings that would be ours alone.

## Objections

**"Whoever is in `src` means `src`."** Often. They get `src` first, and lose nothing if they were wrong. Under (B) being wrong costs reading a page and pressing a button, and if something else in `src` matches they never learn of the rest. If the judge strikes the headings, the place under each name still tells them apart, but a common word in a large archive does then bury their finds.

**"Files is the app every GNOME user knows."** We take its row, its place under the name, its command and its whole folders. We leave one thing, the starting point, whose reason (a disk) we do not share, and there the guidelines and GNOME's archive app are both on the other side.

**"(A) is less work and one meaning everywhere."** The meaning is the same here too: the same files. (A) leaves the 100,000-entry case as the reviewer saw it, eight folders called `folder141` and the like to be opened one by one.

**"Windows is being decided unseen."** Only that it has no folder that stands for part of itself, and that the whole archive is covered. Microsoft says of Explorer that one searches *from* a folder ([support](https://support.microsoft.com/en-us/help/4026289)), which counts against us there. Explorer has the way back, though: "Open file location" on a result ([Microsoft](https://learn.microsoft.com/windows/win32/search/-search-federated-search-osdx-file)). If M8.Win-c finds that people expect the folder alone, it should come back here, since that changes the cover and not the look.

## Not checked

No GNOME window has shown this layout: no headings, no two-line rows, nothing at 360 pixels. Finder and Explorer were not seen. The nearest-first partition, the unlisted-folder branch and the new cause in the account were not built. The sketch is in the session's scratch directory, `litigation/55for/`.
