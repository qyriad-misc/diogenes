# Brief for motion 71: on KDE, Left closes an open folder wherever the list stands

**Position.** Option (b): Left on an open folder closes it at every sideways position, and everything else stays Qt's. The present behaviour is not "what a KDE list does": Qt's documentation promises the opposite, it is reported as a Qt bug, Qt Creator already works around it with the very override we would write, and Ark, run on a tree 40 folders deep, closes the folder. It reaches our users because `0062` section 5 scrolls the list for them, so the repair belongs to us and is small.

## What I checked, and where it corrects the motion

On 2027-01-01. Sources are at the tags named.

| The motion | What I found |
|---|---|
| "Nothing in Qt's documentation of `QTreeView` gives the condition or a reason" | True, and it says more than that. The table "Key Bindings" promises, without a condition: **"Left: Hides the children of the current item (if present) by collapsing a branch. Minus: Same as Left."** ([QTreeView](https://doc.qt.io/qt-6/qtreeview.html)) |
| The reason is "not sourced" | **[QTBUG-118515](https://qt-project.atlassian.net/browse/QTBUG-118515)**, "Left key moves to parent instead of collapsing current item, if scroll position is not left-most", for 6.4.3 and 6.6.0. Eike Ziller, who also pushed Qt Creator's workaround, writes: "This seems to be a bug in Qt for styles that set `SH_ItemView_ArrowKeysNavigateIntoChildren`", and of the condition: "I have no idea why." It is open, status "Reported", so Qt has not confirmed it |
| (b) is "ours alone among `QTreeView`s" | **No. Qt Creator has it** ([navigationtreeview.cpp](https://github.com/qt-creator/qt-creator/blob/v18.0.0/src/libs/utils/navigationtreeview.cpp), v18.0.0), for the same reason as we would: its tree also overrides `scrollTo` to keep an item's text in view, so it too stands scrolled sideways |
| To close a deep folder by keys "there is no key" | **There is: Minus.** `QTreeView::keyPressEvent` calls `collapse(current)` with no condition ([qtreeview.cpp 2115](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2115)). This weakens the case for (b) a little, and shows that Qt's two "same" keys differ |
| Left "goes to the folder above" when scrolled | Only if there is one. On an open folder at the **top level** it scrolls back one step and the folder stays open |
| Ark "not run", its source not read | Both done; next section |
| The hint is Breeze's "by what was seen" | It is `KStyle`'s, which Breeze derives from: `return true` ([kstyle.cpp 378](https://invent.kde.org/frameworks/frameworkintegration/-/blob/v6.33.0/src/kstyle/kstyle.cpp#L378)) |

The condition is still there in Qt 6.12.1 (line 2309) and on `dev`. Against me: Qt's own test, `tst_QTreeView::keyboardNavigation`, asserts that Left has closed the row only `if (b->value() == b->minimum())` ([tst_qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/tests/auto/widgets/itemviews/qtreeview/tst_qtreeview.cpp#L1832)). So the behaviour is known to Qt's test. That shows that it is old, not that it is meant for a style like KDE's.

## The argument

### 1. "As Ark" argues for (b)

**Run:** Ark 26.12.0, Breeze, KWin under `tools/headless-run --desktop kde --size 900x800`; a ZIP of 40 nested folders; Right and Down 38 times, Right, then Left, by `keyboard.py`. Ark was then on "level-39", open, in a name column 881 wide in a view of about 415.

**Left closed it.** The keyboard stayed on "level-39" (the panel names it before and after), one row went, and the column shrank from 881 to 861.

It did because Ark's list stood at 0. `ArchiveView` has no `moveCursor`, and its `keyPressEvent` hands Left to Qt ([archiveview.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp)). Each move by keys runs Qt's `scrollTo`, and where the cell begins left of the view or is wider than it, that goes to *the beginning of the column*, which for the name is 0. In a PySide6 6.12.1 replica of Ark's setup the sideways value was 0 after every one of 38 steps down.

So somebody who walks through Ark by keys finds that Left closes, at any depth. Ark does show Qt's second behaviour once its list was scrolled with a wheel, a touchpad, the bar, or Right on a file. The keyboard may also be on another column after a click there. Those are deliberate or incidental scrolls by the person. Ours happens on the ordinary way down.

**Option (a) therefore does not give us Ark's behaviour. It keeps Ark's code and loses Ark's result,** because `0062` section 5 changed the input on which that code depends.

### 2. Dolphin, the other app the owner named

Today's source, and not only the bug report: [kitemlistcontroller.cpp 274 to 298](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistcontroller.cpp#L274) handles expansion *before* navigation. On an expandable item Left calls `setExpanded(index, false)`, and returns if something changed. Only otherwise does Left go to the parent (line 351). No scroll position is asked for. "For KDE, we think of Ark and Dolphin, primarily" (`0019`): here both agree, for whoever uses keys.

### 3. A key should depend on what one can see that it depends on

Whether a folder is open is drawn beside its name. That the scroll bar is not at its minimum is a fact about the view, and nothing suggests that it governs a key. The present rule also hides its failure: the keyboard goes up one row, which is what Left on a *closed* folder does, so it looks as if the folder had been closed already.

Pressing again makes it worse. In the replica, Left went from the open "level-38" to "level-37", which was open too, and both stayed open.

### 4. The condition protects nothing here

Qt's `else` branch scrolls only when `descend` is false or there is no parent. With `KStyle`'s hint, Left on a nested open folder does not scroll first and close later. It leaves. The one thing that (b) takes away is one step of scrolling at an open *top-level* folder.

## The proposition, sharpened

Three changes to the strawman:

1. **"Left" becomes "the key that points to where a line begins"**, since Qt swaps the two keys from right to left. There it is Right. Qt Creator's override misses this.
2. **We act only where Qt fails**: open, with something in it, *and* scrolled away from the minimum. At the minimum Qt's own code runs, as today. If Qt repairs its condition, ours does no more than Qt would.
3. **"With something in it" is asked of the model.** `isExpanded` alone is not enough: after `expandAll` Qt says it of files too. (Run: `isExpanded` was true for a file; with the guard, Left on it went to its folder.)

### The plan (`diogenes-plan/src/kde.rs`)

```rust
/// What the key that points to where a line begins does on an open folder: Left, and Right from right to left.
/// On everything else that key does what Qt does.
pub enum KdeBackKeyOnOpenFolder {
    /// It closes the folder, wherever the list is scrolled to sideways.
    ClosesIt,
    /// Qt's own: it closes it only while the list stands at its beginning, and else leads to the folder around it (QTBUG-118515).
    ClosesItAtTheBeginningOnly,
}

pub struct KdeTreeViewPlan {
    // …
    pub reveals: KdeCurrentRowReveal,
    pub back_key_on_open_folder: KdeBackKeyOnOpenFolder,   // new, beside the field that makes it necessary
}
```

```rust
// diogenes-idiom-kde/src/standard.rs: replaceable, like every rule
KdeRule::new(
    "kde.collection.back-key-closes-an-open-folder",
    "Left closes an open folder, however far the list is scrolled sideways.",
    "Dolphin v26.12.0 kitemlistcontroller.cpp#L274; https://doc.qt.io/qt-6/qtreeview.html (Key Bindings); QTBUG-118515",
)
```

It is a field of its own and not a consequence of `reveals: Name`. A caller may want either without the other, and a list that a person scrolled by hand has the same fault.

### The mechanism: `moveCursor`

```rust
// diogenes-kde-toolkit/src/tree_view.rs; "QTreeView_OnMoveCursor" joins `callbacks` in wrappers.toml
fn close_open_folders_wherever_scrolled(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone>;

// in the trampoline, in outline
let towards_the_beginning = if is_right_to_left { MoveRight } else { MoveLeft };
if action == towards_the_beginning && is_scrolled_sideways && folder.has_children() && folder.is_expanded() {
    sys::QTreeView_Collapse(view, folder);   // column 0 of the current row
    return current;                          // the keyboard stays
}
sys::QTreeView_SuperMoveCursor(view, action, modifiers)
```

- **The binding is nearly there.** The vendored libqt6c has `QTreeView_OnMoveCursor`, and `QTreeView_SuperMoveCursor` and `QTreeView_Collapse` are already in `bindings.rs`. Overriding a virtual and calling `Super…` is what `tree_view_resized` does today. No new C++ is written.
- **Better than taking the key before the view:** `moveCursor` receives a cursor action and not a key event, so we read no keys or modifiers. `bindings.rs` has no accessor for a `QKeyEvent`'s key.
- **What follows a closing needs no new code.** `collapse()` emits `collapsed`, on which the adapter already dispatches `ExpansionChanged`, orders the measurement and calls `say_that_the_rows_are_others` (`collection/adapter.rs`, `on_expansion_changed`). The screen reader's event of `70c7e2f` is thus sent this way too. (That the signal comes: run, in the replica. In our app: not run.)
- **Where the list stands afterwards:** as after the mouse. The column may become narrower, and Qt then limits the scroll value to the new maximum. The name keeps its distance from the column's beginning, so it stays in view if it fitted.
- **Right needs nothing:** `case MoveRight` has no scroll condition.

## Worked examples

**1. Going down by keys, and back.** `backup.zip`, 40 levels; at the open `level-38`, Left, then Left again.

| | What happens |
|---|---|
| **KDE, as proposed** | The first Left closes `level-38`, and the keyboard stays. The second goes to `level-37`. This is Ark's and Dolphin's sequence. Today the first goes to `level-37` and nothing closes |
| **macOS** (`shows: Outline`) | Nothing changes, and no rule is added. AppKit answers. Apple's list for Finder: "Left Arrow: Close the selected folder. This works only when in list view" ([support.apple.com](https://support.apple.com/en-us/102650)). Whether `NSOutlineView` has a condition of its own when scrolled was not checked; M8.Mac-b can look |
| **GNOME** (`shows: OneFolder`) | There is no open folder in the list, so the question does not arise |
| **Windows** (`shows: OneFolder`) | The same |

**2. Shutting a big folder at the top, with the list scrolled.** `project.zip`, `src/` open. Somebody scrolls sideways by touchpad to read the dates, then presses Left on `src/`.

| | What happens |
|---|---|
| **KDE, as proposed** | `src/` closes. Today the list jumps back a step, `src/` stays open, and a second Left is needed if that step reached the beginning (run in the replica: 200 to 0, still open) |
| **macOS** | AppKit's own, as above |
| **GNOME, Windows** | One folder at a time; no open folder |

The rule stays in KDE's plan. The shared definition says nothing of keys.

## What it costs

1. **We answer a key in place of Qt**, in one state. A later Qt that changes `moveCursor` meets our override. The override acts only where Qt's documentation is not kept, and can be deleted when QTBUG-118515 is closed and our lowest supported Qt has the repair.
2. **The key event is left "ignored".** Qt marks it as accepted through a private flag that an override cannot set. In the replica the folder closed and `isAccepted()` was false, so Qt offers the key to the widgets around the list. Qt Creator has the same. The package must show that nothing in our window acts on a stray Left. If something does, the other route is `keyPressEvent`, which costs one more binding.
3. **After a scroll by hand we differ from Ark**, where Left goes up. We differ towards Dolphin and the documentation.
4. **One plan field, one rule, one callback, and tests.**

## Objections

**"The native toolkit is the source of every behaviour; do not correct it."** `VISION.md` wants that because users expect those behaviours. Here the expectation is documented, and both reference apps meet it on the ordinary way. And we did not leave Qt alone: `0062` section 5 replaced its sideways scrolling. Having changed where the list stands, we answer for what depends on it.

**"Minus already closes it."** It does, and it stays. But somebody whose Left worked at the first five levels does not look for another key at the tenth. They see the keyboard leave.

**"Report it to Qt and wait."** It has been reported since October 2023, without a fix version. Qt Creator's authors did not wait.

**"(c), bring the list back after a rest."** It undoes `0062` section 5, and makes the key depend on how long one waited.

**"With another style, Left scrolls."** Without the hint, (b) takes the scrolling from an open folder only. On closed folders and files it stays, and keys bring the name into view by themselves.

**"Dolphin closes every selected folder."** That is a different question, about selections, and the same at every scroll position. Nobody has reported it here. I ask for no ruling on it.

## What I ask for

1. **(b)**, as sharpened.
2. The field, rule and mechanism above. Right needs nothing.
3. **Everything else is Qt's.** On a closed folder or a file inside another, Left goes to the folder around it. On a closed folder at the top, a list that is scrolled goes back one step, and one at its beginning does nothing. (Run in the replica: 200 to 0.) That is useful, and no reason to differ was found.
4. **M3.AK builds it**, in a commit of its own, as it is next in KDE's list. `0062` gets an amendment: its "Open" paragraph is settled by this ruling, and section 5 gains "On an open folder, Left closes it wherever the list stands."
5. **Tests:** in `verify kde`, 40 levels by keys, Left closes and the keyboard stays, and the rows behind are read right; in the realiser, the same from right to left, a file after `expandAll`, an open top-level folder after a scroll, and one `collapsed` for one key.

## Not checked

Our app was not run for this brief. The replica (PySide6 6.12.1, offscreen, Fusion with KStyle's hint; `litigation/71for/left.py`, `top.py`, `mc.py` in the session's scratch directory) is not our app and not Breeze. Dolphin's source was read and not run. Qt Creator was read and not run. No real Plasma session and no screen reader.
