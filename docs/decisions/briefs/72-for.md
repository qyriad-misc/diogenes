# Brief FOR motion 72: on GNOME, the first find is selected until somebody chooses

**Position.** On GNOME a search selects its first row whenever nothing shown was chosen by a person, and it keeps that selection on the *first* row as the finds change; the moment a person selects something, the search never touches the selection again. Return in the search entry does what Return on that row does, and no command, label or button changes its meaning. This is what Files 51 does today, condition included, and in our store it is one remembered fact and one small function, which I built in a scratch copy and ran.

## What I changed in the proposition

1. **"None of them is selected" becomes "nothing shown was chosen by somebody".** The strawman's wording lets the search's own earlier guess block its next one. Files had that wording, and mended it as a bug (below).
2. **The selection remembers who made it.** That follows from 1, and answers the motion's item 4.
3. **Return answers to the text that is typed**, not to finds of an earlier letter.
4. **Return on a file falls back to today's behaviour while nothing can open a file**, which is so now.
5. **KDE's half now has a source.**

## What Files does, read in its source

The motion asks the advocates to read this first. I read the tags 50.0, 51.1 and 51.2, and ran none of them.

- **The condition exists in Files.** The motion holds against (c) that it is "a rule with a condition, which Files does not have". Files has it, twice, in [`nautilus-files-view.c` at 51.2](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c#L4386), lines 3782 and 4386:

  ```c
  if ((no_selection || !selection_source_is_intentional (view->selection_source)) &&
      !view->pending_selection && nautilus_files_view_is_searching (view))
      nautilus_files_view_select_first (view, NAUTILUS_SELECTION_SOURCE_IN_SEARCH);
  ```

  So the motion's (b), "with every change … the first row … alone", is not what Files does either: a selection made by hand is left alone.
- **Files tells a guessed selection from a chosen one.** [`NautilusSelectionSource`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-enums.h#L130) has `MANUAL`, `IN_SEARCH` ("Automatic selection of the first item during search"), `AFTER_SEARCH` and others. Only `MANUAL` and `AFTER_SEARCH` count as intentional ([commit f841eda5](https://gitlab.gnome.org/GNOME/nautilus/-/commit/f841eda59af013778689fce8fa77ccc01b6a7fef)).
- **Files had the strawman's wording, and repaired it.** At [50.0](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.0/src/nautilus-files-view.c#L4322) the test was `no_selection` alone. [Commit 7e689168](https://gitlab.gnome.org/GNOME/nautilus/-/commit/7e6891689e7b227b13e27b4eba1139f54ecb1c00) (2026-07-26, issue 4265, in 51.0) replaced it, because focus "would fail to move to the first result" once the system "had already automatically selected an earlier, less relevant search result".
- **Return in the entry activates the selection**: `query_editor_activated_callback` calls `nautilus_files_view_activate_selection` ([`nautilus-window-slot.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-window-slot.c#L358), line 358). **Down** moves the keyboard into the list (`nautilus-query-editor.c`, line 477).

**Against me:** Archive Manager 44.8 selects nothing in a search. Its entry connects only `search-changed` and `stop-search`, and its `navigate-to` needs one selected row ([`fr-window.c`](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L1060), lines 1060 and 4793). So GNOME's two apps differ. Files is the one with a stated reason, with Ctrl+Alt+O (which `0061` took from it), and with maintainers who looked at this again five months ago and strengthened it.

## Why it is right, apart from Files

**Ctrl+Alt+O is already ruled, and today its own path does not reach it.** `0061` section 6 gives the key to "exactly one row selected", in a search. But a search begins with the keyboard in an entry and nothing selected. A key whose condition is false in the state that leads to it is a promise not kept.

**A selection answers "what do you mean?", and a search is somebody saying it.** Who typed "b.txt" and sees one row has named it. Asking them to point at it as well collects the same answer twice.

**The harm feared is not reachable in GNOME's plan.** I read what the motion left open, in `plans/gnome/outline.txt` and `apps/archiver/definition/src/actions.rs`:

| Command | Takes | Where, on GNOME | With a first find selected |
|---|---|---|---|
| Extract All… | `Fixed(Everything)` | header, menu, Ctrl+E | no change: the whole archive, as its label says |
| Extract Here, Extract To… | `CurrentSelection` | **only the row's context menu; no key** | no change, see below |
| Open | `CurrentSelection` | the row's menu, activation | Return in the entry |
| Open Item Location | the one selected find | the row's menu, Ctrl+Alt+O | works at once |
| Properties | the archive | menu, Alt+Return | no change |

Somebody who types "txt" and wants "Extract Here" has to open the menu *on a row*. `context_menu/mod.rs` then selects that row alone unless it is selected already. On any other row the search's selection is replaced; on the first row they get the file they clicked. Both are what happens today. There is no menu on empty space. The one other route is `org.gtk.Actions`, where a script could invoke `extract-here` during a search and get the first find; `0010` calls that route UI scripting and a test surface.

## The design

```rust
// diogenes-store/src/collection/selection.rs
/// Who chose what is selected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionMadeBy {
    /// Somebody, or the store because of where they asked to go.
    #[default] Somebody,
    /// A search, so that keys have something to act on. Gives way to the next first find, and to anybody.
    TheSearch,
}
pub struct CollectionSelection { /* as now */ pub made_by: SelectionMadeBy }
// `edit` sets `Somebody`; `projected` carries it over.

// diogenes-store/src/collection/snapshot.rs
pub enum FoundRowsLayout {
    InTheirFolders { /* 0061 amendment 1 */ },
    InOneList { nearest_first: bool, first_find: FirstFind },
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FirstFind {
    #[default] IsNotSelected,
    IsSelectedUntilSomebodyChooses,
}

// diogenes-store/src/collection/state.rs, last branch of `install`
/// Whether that changed anything.
fn select_the_first_find(&mut self) -> bool {
    let first = SnapshotRow::new(0);
    let chosen = self.selection.made_by == SelectionMadeBy::Somebody && self.selection.summary.rows > 0;
    let is_it = self.selection.summary.rows == 1 && self.selection.contains(None, first);
    if chosen || is_it || self.snapshot.child_count(None) == 0 { return false; }
    self.select_only(Some((None, RowRanges::from_ranges([first..SnapshotRow::new(1)]))));
    self.selection.made_by = SelectionMadeBy::TheSearch;
    true                                      // → `selections_set_by_store`, which the adapter obeys already
}

// diogenes-plan/src/gnome.rs
pub struct GnomeFoundRowsPlan {
    /* as now */
    pub first_find: GnomeFirstFind,          // SelectedUntilSomebodyChooses
    pub first_find_because: Because,         // gnome.filter.first-find-selected: Files 51.2, and 0e704e21's reason
}
```

The rule is the plan's and whoever resolves a plan can turn it off. The store does the selecting, in the same turn as the rows, so no frame has the finds without it. The realiser translates one value, as it does for `nearest_first`.

**Return in the entry:**

- **The finds shown are not yet those of the text typed** (`filter_requested` differs from `snapshot().filter()`): it waits for them, and another letter drops it. At 10⁶ entries the first letter takes some 260 ms, long enough to open the wrong file.
- **One folder is selected:** go into it, which ends the search (`0061` section 5).
- **Otherwise:** the list's planned `activation`, on the selection.
- **That action is not available:** the keyboard goes to the selected row, as now. This is every file until M5.C, because `ENTRY_CAN_BE_OPENED` is always `false` today.
- **Down** goes into the list, as in Files, since Return no longer always does.

Ctrl+Alt+O needs the same first test.

**After the search nothing of `0061` changes.** On Escape, what is directly in the folder stays selected, and counts as chosen from then on. That is Files' `AFTER_SEARCH`.

**Run.** In a scratch copy of the workspace I added `SelectionMadeBy` and the function above, applied to every `InOneList` search, without the plan's switch. All existing tests of `diogenes-store` pass unchanged. A new one shows, with `one_list.rs`'s archive: "b.txt" selects `docs/deep/b.txt`; "/b.txt" leaves the selection's revision as it was; "txt" moves it to `docs/a.txt`; a row chosen by hand survives further letters; after the chosen row is hidden, the first find is selected again. The realiser, GTK and Return were **not** built or run.

## Two worked examples

**1. "b.txt", then where it is.** The archive has `docs/a.txt`, `docs/deep/b.txt`, `other/c.txt`.

- **GNOME:** Ctrl+F, "b.txt": one row, selected. Ctrl+Alt+O: the search ends in `docs/deep` with `b.txt` selected. Today an extra Return and arrow key are needed.
- **KDE:** unchanged. The finds stand in their folders, so there is nowhere to go to, and nothing is selected. Dolphin's filter bar sends the keyboard to the view on Return, which only takes the focus ([`filterbar.cpp`](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/filterbar/filterbar.cpp#L203), `DolphinViewContainer::requestFocus`). Ark's `searchEdited` filters and expands and does no more ([`part.cpp`](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1718)). Read, not run.
- **macOS:** a tree too (`0061`), so `FirstFind` does not exist there. Unchanged.
- **Windows:** will use `InOneList`. Its plan says `IsNotSelected` until M8.Win-c has looked at Explorer. I claim nothing about Explorer.

**2. A correction in the entry.** In the same archive somebody types "b.txt", then deletes back to "txt".

- **GNOME, as proposed:** the first find is now `docs/a.txt`, and it is selected. Return means the row at the top.
- **GNOME, as the strawman says:** `b.txt` is still shown and still selected, so the top row is not what Return opens. This is the kind of fault Files mended in July.
- **GNOME, if they had clicked `b.txt` themselves:** it stays selected in both.
- **KDE, macOS, Windows:** what somebody selected and can still see stays; nothing is added.

## Costs, and why they are worth paying

- **Ctrl+click on another row adds to the first find.** GTK's Ctrl+click adds without clearing the rest (`gtk_list_base_select_item`, [`gtklistbase.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtklistbase.c#L378)). Who wants finds 3 and 5 and holds Ctrl for both gets three files. This is the one real way to act on something nobody chose. The extra row is highlighted in the list, and a plain first click avoids it. It follows from GTK's rule that Files uses too. If it bites, `made_by` is what a repair would need.
- **Shift+click may have no anchor**, because GTK keeps its own and the store's selection does not set it. By the source the click then selects its row alone. The builder has to look.
- **The side pane, if open, follows the first find.** It is hidden at first, and showing what is selected is its purpose.
- **Return changes** for whoever learnt it in the days since M3.AF.
- **One more field in the selection**, and a reader has to know why.

## Objections

**"A selection should only ever be somebody's own act."** That is the best argument for (a), and `SelectionMadeBy` keeps what is valuable in it: the store always knows which it is, and a person's choice always wins. It is not an absolute here: `FoundEntryShownInFolder` already has the store select an entry. For a later command that destroys, `0061` demands a question that gives the number; such a command can also refuse a selection made by `TheSearch`. Under (b) or the strawman it could not know.

**"A screen reader hears a selection with every letter."** Only when the first find changes. Most further letters only take rows away and keep the order of the rest (a "/" can bring others, `0061` section 2), so the first find usually stays. While it does, the selection is not touched (the revision test above). Nobody has heard it, here or in Files; M3's reading with Orca should.

**"(d) does it without touching the selection."** It still needs Return first, and two notions of "what is meant" then exist at once, one of them shown only by a focus ring. Every command, menu item and enablement would have to know both.

**"GNOME's own archive app does (a)."** It does, and gives no reason I found. Its users press the same keys in Files every day.

## What I ask to be ruled

1. (c), as sharpened: **selected until somebody chooses**.
2. **When:** each time finds are shown, if the first row is not already the one selected by the search. That includes a re-sort, where I did not check that Files does the same.
3. **Return:** as above, with Down added.
4. **Extract Here and the header's button:** nothing changes. `SelectionMadeBy` tells the two apart.
5. **Where:** the value and its `Because` in GNOME's plan; the act in the store; default `IsNotSelected`.
6. **Who:** one small package over store, plan, idiom and realiser, and an amendment to `0061` sections 5 and 6. Done when it was seen on GNOME: example 1 by keys alone, example 2, Ctrl+click and Shift+click after a search, and the accessibility tree dumped while typing.
