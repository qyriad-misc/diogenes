# Motion 71 — brief against the proposition

**Summary.** The proposition picks the right outcome in the common case and the wrong design for it: it makes a second answer to a key that Qt already answers, states it by the wrong direction, and has what follows be "as for a closing by the mouse", which leaves the row out of sight. I champion **(d): on the key that leads *out* of an open folder, the list goes to its beginning, Qt's own `moveCursor` answers, and the name is brought back into view, all in one turn and as part of what `KdeCurrentRowReveal::Name` already means.** No rule about Left is added to the plan, no folder is closed by our code, and Qt's condition is met and not overruled, because it was `0062` that broke it.

## What the proposition gets right

- **Option (a) does not hold as it is.** Ark's list is a `QTreeView` that hands every key on to Qt ([archiveview.cpp, v26.12.0](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp), `keyPressEvent`), and by the arrow keys it stays at its beginning sideways even where its column is wider than the window (`docs/research/kde-idiom-rules.md`, "With 40 levels": column 953, window 850). So in Ark, Left deep in a tree closes. In ours it does not. That is our doing.
- One meaning of the key at every depth is right, and it is Dolphin's too. In today's source: `setExpanded(index, false)` on Left, before any moving ([kitemlistcontroller.cpp, v26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistcontroller.cpp), lines 274 to 298).
- (c) undoes `0062` section 5. I do not defend it.

So the dispute is not whether the folder closes. It is who closes it, on which key, what is seen afterwards, and where that is said.

## Two facts that the motion has wrong or leaves out

**1. There is a key that closes a folder wherever the list stands: minus.** The motion says that one "must first scroll back, for which there is no key". `QTreeView::keyPressEvent` calls `collapse(current)` for `Key_Minus`, with no condition on the scroll bar ([qtreeview.cpp 6.12.1, line 2115](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2115); 6.11.3, line 2095). Run: scrolled by 374, minus closes "level-35" and the keyboard stays on it.
This lowers the urgency. It does not make (a) right, since few will guess it after Left has worked at the top.

**2. Qt's `MoveLeft` is not the key Left.** `moveCursor` exchanges the two in a view from right to left, before its `switch` ([line 2294](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2294)). Dolphin does the same (lines 260 to 272). The proposition says "Left on an open folder closes it". In Arabic or Hebrew, Left leads *into* the folder.

## Where the proposition goes wrong

All on KDE Plasma, which is the only platform that it touches. I ran a replica: PySide6 6.12.1, offscreen, Fusion, 40 nested folders, a view 400 wide, the name revealed after the current row changes as in `0062` section 5. **Not our app, not Breeze, no KWin.** "Proposition" is its text in the obvious form: an override of `moveCursor` that calls the public `collapse` for `MoveLeft` on an open row and returns the current index.

| Case | Qt as built | Proposition | (d) |
|---|---|---|---|
| Left, open "level-35", bar at 374 | goes to "level-34" | closes, name in view | closes, name in view |
| The same, person has scrolled to the dates, bar at 995 | goes to "level-34", **name in view** | closes "level-35", bar still at 995, **name out of view** | closes "level-35", bar at 374, **name in view** |
| Right to left, **Left** (inwards) on an open folder | goes in, to "level-36" | **closes it** | goes in, to "level-36" |
| Right to left, **Right** (outwards) on an open folder | goes to the parent | **goes to the parent: the fault is still there** | closes it |
| Does the window get the key as well? | no | **yes, each time** | no |

### Failure 1: an archive in an Arabic or Hebrew session

Somebody opens `project.zip` with the keyboard. Left is "further in" for them, in Qt and in Dolphin. On an open folder, Left should go to its first child. Under the proposition it shuts the folder that they were about to enter. They press Left again, it opens; again, it shuts. **They can no longer get in by Left at all**, also in a shallow tree that was never scrolled, where Qt is right today. And Right, which leads out for them, still has the fault that the motion is about.

A careful builder can mend this. But then the ruling's sentence is wrong and the code is right, and the next reader has to find out which was meant. Under (d) the sentence is about the direction that leads out, and *what* that direction does stays Qt's.

### Failure 2: a folder closed that nobody can see

Somebody is deep in a source archive in KDE's window. They scroll sideways with the touchpad to compare dates, so the names are off the edge. Then they press Left.

The proposition says that where the list stands afterwards "is as for a closing by the mouse". For the mouse that rule is right: whoever clicked on the branch was looking at it. For a key it is wrong: rows vanish under a list of dates, and nothing in view says which folder shut. `0062` section 5 promised the opposite for keys, and today's code keeps that promise only when the current row *changes* (`on_current_row_changed` in `crates/diogenes-realise-kde/src/collection/adapter.rs`). A closing in place changes none. `on_expansion_changed` there has the names measured and reveals nothing.

So a closing by key is a third case, neither a move nor a click. The proposition gives it to the wrong one of the two.

### Failure 3: a key that is answered and then passed on

After `moveCursor`, `QAbstractItemView::keyPressEvent` *ignores* an arrow key that did not change the current index, unless the private `moveCursorUpdatedView` was set ([qabstractitemview.cpp 6.12.1, lines 2470 to 2486 and 2545](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qabstractitemview.cpp#L2470)). Qt's own `MoveLeft` sets it. An override outside Qt cannot, and the public `collapse` does not. In the replica the main window got the key every time.

Today that is latent: I know of nothing in our window that answers a bare Left. But a key that closes a folder *and* arrives somewhere else is the kind of fault that is found a year later. The proposition's other mechanism, taking the key before the view, can swallow it. It then also has to repeat Qt's choice of the row, the direction, `itemsExpandable` and the modifiers.

## The alternative, (d)

**Qt's condition is a precondition that we broke, so restore it for the moment of the question.** By arrow keys a `QTreeView` stands at its beginning, as Ark's was seen to. `0062` moved it. Before the key that leads out of an open folder is answered, put the list where Qt expects it. Then ask Qt. Then bring the name into view, as after every key.

```rust
// diogenes-plan/src/kde.rs: no new type and no new field. The variant says all that it means.
pub enum KdeCurrentRowReveal {
    /// Qt's own: the beginning of the column, if that is wider than the view. Every key is then Qt's alone.
    StartOfColumn,
    /// The icon and the name, after every key that moves the current row or closes it.
    ///
    /// The list is then often scrolled sideways without anybody having asked for it, and Qt closes a folder by the arrow
    /// that leads out of it only from the list's beginning. So that arrow is answered from there.
    Name,
}
```

```rust
// diogenes-kde-toolkit/src/tree_view.rs: generic, and knows nothing of archives.
/// Has the arrow that leads out of an open folder (Left, or Right in a view from right to left) be answered by Qt as if the list
/// stood at its beginning sideways: `QTreeView::moveCursor` closes the folder only from there. `around` is given that answer to
/// run, and may scroll afterwards. Every other key, and that one on any other row, goes to Qt untouched.
fn answer_outward_from_the_beginning(
    &self,
    ui: KdeUiThread,
    around: impl Fn(KdeUiThread, &dyn Fn()) + 'static,
) -> Result<(), KdeQtObjectGone>;

unsafe extern "C" fn tree_view_moves_cursor(view: *mut sys::QTreeView, action: c_int, modifiers: c_int) -> *mut sys::QModelIndex {
    let outward = if sys::QWidget_IsRightToLeft(view.cast()) { MOVE_RIGHT } else { MOVE_LEFT };
    if action != outward || !current_row_is_expanded(view) {
        return sys::QTreeView_SuperMoveCursor(view, action, modifiers);
    }
    // in `around`: bar.setValue(bar.minimum()); answer = SuperMoveCursor(…)
    …
}
```

```rust
// diogenes-realise-kde/src/collection/adapter.rs, only if the plan has `Name`
view.answer_outward_from_the_beginning(ui, move |ui, qt_answers| {
    let Some(state) = weak.upgrade() else { return qt_answers() };
    state.sideways.set(Some(KdeSideways::ToTheName)); // for the turn that measures the names anew after the closing
    qt_answers();
    let _ = state.reveal_the_name(ui);                // now, so that the beginning is never painted
})?;
```

**The cost in the binding is small.** `QTreeView_SuperMoveCursor` is in `bindings.rs` (line 16490), and `QTreeView_OnMoveCursor` is in the vendored `libqtreeview.cpp` (line 812). Missing is the callback's declaration in `callback_signatures.rs`, as for `OnResizeEvent`. The proposition by `moveCursor` needs the same.

**The rule.** `kde.collection.keys-reveal-the-name` in `diogenes-idiom-kde/src/standard.rs` gains one sentence: "The arrow that leads out of an open folder closes it, as it does in a list that stands at its beginning", with `qtreeview.cpp` line 2309, and Ark and Dolphin as sources.

### The motion's questions, answered

1. **Neither (a), (b) nor (c), but (d).** An open folder closes.
2. **Where it is said:** in `reveals`, for it is a consequence of that choice. **Mechanism:** `moveCursor`, with Qt's answer and not ours. The arrow that leads in needs nothing.
3. **A closed folder at the top, list scrolled:** Qt's, untouched. It scrolls back by a step (run: 300 to 101). On a file or a closed folder further down it goes to the parent, as now.
4. **Who builds it:** one small KDE package. `0062` gets an amendment to section 5: "a closing by the keyboard reveals the name; one by the mouse scrolls nothing". A minus key should reveal it too, on the same ground.

The accessibility event needs no work: Qt emits `collapsed`, and our handler sends it "whoever closed it". Breeze's animation is Qt's as well. Tests: the five rows of my table, in our app, and a capture in KWin that no frame shows the beginning.

## Why this and not a field of its own

**`VISION.md`: the toolkit is "the source of every behaviour users expect without knowing they expect it".** Each part of that which we write again can be written wrongly. Direction, acceptance of the event and animation are three that the proposition must now get right by hand. (d) gets them by asking.

**It ages better.** If Qt drops its condition, (d) becomes a scroll to and fro without effect, and can be deleted. If Qt changes what the arrow does, (d) follows. An own answer hides both.

**Two fields would allow a plan that nobody wants.** `Name` with Qt's Left is exactly today's fault, offered as a setting. `StartOfColumn` with our Left differs from Qt only after somebody has scrolled by hand, in a list that has asked to be Qt's own. A caller who wants Qt's keys has them by `StartOfColumn`, whole.

**The proposition's `Because` names the wrong cause.** "Dolphin, and Qt's own behaviour at the beginning" does not say why we interfere at all. The reason is that *we* scroll. `CLAUDE.md` puts intent over correctness, and a later reader who changes `reveals` must see that the key hangs on it.

## What can be said against (d)

- **It scrolls twice in one turn.** So does `0062` section 5 today, after Qt's `scrollTo`. In the replica the bar came back to 374 exactly. Whether Breeze ever paints between was not seen and has to be looked at.
- **It relies on a condition inside Qt that is not documented.** So does the fault. A test that presses the key in a scrolled list catches a change in either.
- **Nobody can have the name followed *and* Qt's outward arrow.** True, and a real loss of a choice. If somebody asks for it, a field can be added then without touching the mechanism.
- **Where a person scrolled by hand, Ark would go to the parent and (d) closes.** I accept that. Otherwise the key would hang on who scrolled last, which nobody can see.

## Not checked

Our own app, Breeze, KWin, a screen reader. Ark was read and not run here. That Breeze's arrows go into children was read from `KStyle`, its parent class ([kstyle.cpp](https://invent.kde.org/frameworks/frameworkintegration/-/blob/v6.20.0/src/kstyle/kstyle.cpp), `SH_ItemView_ArrowKeysNavigateIntoChildren`: `true`), at 6.20 and not at today's version. The Rust above was not compiled.
