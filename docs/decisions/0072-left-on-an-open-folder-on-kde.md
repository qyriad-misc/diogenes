# Decision 0072: On KDE, the arrow that leads out of an open folder closes it wherever the list stands sideways, with its name in view

## Status

Decided 2027-01-01; litigated (motion 71; briefs `71-for.md`, `71-against.md`). A synthesis: the folder is closed as the brief for has it, and where the list stands is as the brief against has it.
Settles the "Open" paragraph at the end of `0062` and adds to its section 5. Built on 2027-01-01 (M3.AP): "Amendments", 1 to 7.

| Question of the motion | Ruling |
|---|---|
| 1. (a), (b) or (c) | (b), sharpened: the key is the *outward* arrow, and the name is brought into view first |
| 2. Where it is said, and how the key is taken | a field of its own in `KdeTreeViewPlan`; the binding's override of `moveCursor`. Right needs nothing |
| 3. A closed folder at the top, list scrolled | Qt's: one step back towards the beginning, and nothing if it stands there |
| 4. Who builds it | a small package of its own, M3.AP, before M3.AK |

## Decision

### 1. What happens

The **outward arrow** is Left, and Right in a list that reads from right to left.

| The keyboard is on | The outward arrow |
|---|---|
| an open folder with something in it | first brings its icon and name into view, if the plan has `reveals: Name`; then closes it. The keyboard and the selection stay. The window does not get the key as well |
| anything else: a closed folder, a file, an empty folder | Qt's, untouched. Inside a folder it goes to that folder. At the top it scrolls back one step, or does nothing at the beginning |

It is the *current* row that closes, whichever column the keyboard is in, and no other selected row. The inward arrow, minus, plus and `*` stay Qt's. A click on the branch still scrolls nothing (`0062` section 5).

### 2. The plan

```rust
// diogenes-plan/src/kde.rs
/// What the arrow that leads out of an open folder does on it: Left, and Right in a list that reads from right to left.
/// On every other row that arrow is Qt's.
pub enum KdeOutwardArrowOnOpenFolder {
    /// It closes the folder, wherever the list is scrolled to sideways.
    ClosesIt,
    /// What Qt does. Up to 6.12 it closes the folder only while the list stands at its beginning sideways, and otherwise goes to the folder
    /// around it (QTBUG-118515).
    ToolkitsOwn,
}

pub struct KdeTreeViewPlan {
    // …
    pub reveals: KdeCurrentRowReveal,
    pub outward_arrow_on_open_folder: KdeOutwardArrowOnOpenFolder, // new
}
```

`KdeCurrentRowReveal::Name` says from now on: "The icon and the name. Also before the outward arrow closes a folder."
The toy plan, which has `StartOfColumn`, gets `ToolkitsOwn`. Our app's plan gets `ClosesIt`.

### 3. The rule

In `diogenes-idiom-kde/src/standard.rs`, beside `kde.collection.keys-reveal-the-name`, with a rule struct `KdeOutwardArrowRule { on_open_folder, rule }` like `KdeRevealRule`:

| Rule | Says | Source |
|---|---|---|
| `kde.collection.outward-arrow-closes-an-open-folder` | "The arrow that leads out of an open folder closes it, however far the list is scrolled sideways. We scroll it there ourselves, to show the name." | Dolphin v26.12.0 `kitemlistcontroller.cpp#L274`; <https://doc.qt.io/qt-6/qtreeview.html> (Key Bindings); QTBUG-118515; `0062` section 5 |

### 4. The mechanism

```rust
// diogenes-kde-toolkit/src/tree_view.rs: generic
/// Has the outward arrow close an open folder wherever the list is scrolled to sideways; Qt does it only from the beginning
/// (QTBUG-118515). `about_to_close` runs before, and may scroll.
fn close_open_folders_by_the_outward_arrow(&self, ui: KdeUiThread, about_to_close: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone>;
```

Two overrides, in outline:

```rust
// QTreeView::moveCursor
let outward = if QWidget_IsRightToLeft(view) { MOVE_RIGHT } else { MOVE_LEFT };
let folder = current.sibling_at_column(0);
if action == outward && folder.is_valid() && is_expanded(folder) && model.has_children(folder) {
    about_to_close(ui);
    if bar.value() != bar.minimum() {
        QTreeView_Collapse(view, folder);
        closed_by_us.set(true);
        return current;
    }
}
QTreeView_SuperMoveCursor(view, action, modifiers)   // at the beginning Qt closes it itself

// QTreeView::keyPressEvent
closed_by_us.set(false);
QTreeView_SuperKeyPressEvent(view, event);
if closed_by_us.take() { QEvent_Accept(event) }      // else the window gets a key that has been answered
```

- **The adapter** registers it only for `ClosesIt`, with `reveal_the_name` as `about_to_close`. That function does nothing for `StartOfColumn`, as now.
- **The name comes into view before the closing and not after.** Qt paints the rows that go away into a picture when the folder closes, and shows that picture while it animates. Scrolled afterwards, the picture would stand beside the rows that it belongs to.
- **`has_children` is asked** because after `expandAll`, which a search uses, Qt says of files too that they are open.
- **What follows needs no code:** `collapse` emits `collapsed`, and `on_expansion_changed` already tells the store, orders the measurement and sends the event for a screen reader.
- **Binding:** `QTreeView_OnMoveCursor` and `QTreeView_OnKeyPressEvent` are in the vendored `libqtreeview.cpp` and are to be declared in `callback_signatures.rs` and `wrappers.toml`. Everything else named here is in `bindings.rs`. No C++ is written.
- **`moveCursor`'s callback must always return an index from the heap:** the wrapper dereferences and deletes it. So where our part cannot run, it returns what `QTreeView_SuperMoveCursor` gives, and never null.

### 5. To be done with it

- **Tests in the realiser:** 40 levels by keys, then the outward arrow twice: the folder closes, the keyboard stays, then it goes to the folder around. The same from right to left, where Left on an open folder still goes *in*. The list scrolled by hand to the dates: closed, name in view. The keyboard in the second column. An open folder at the top, list scrolled. A file after `expand_all`, list scrolled: goes to its folder at the first press. `collapsed` comes once for each closing. The window does not get the key. With `ToolkitsOwn`, Qt's behaviour.
  The last pins Qt's condition: when it fails, Qt has changed it, and section 4 can be looked at again.
- **Look**, in KWin with Breeze and its animation on: deep in a tree with further rows *below* the folder, no frame shows the rows displaced sideways. `verify kde` has the 40 levels, and the accessibility tree afterwards has the rows that are there.
- **Our own search:** see "Deferred" 1.

## Why

**The folder should close: nobody disputes it.** The brief against gives up (a) as well. Qt's documentation promises it without a condition, Dolphin does it, and Ark does it for whoever goes down by keys, because its list then stays at its beginning. `0062` keeps Ark's code and moved the input on which that code depends. That is ours to repair.

**We close it, and do not have Qt do it from the beginning.** (d) of the brief against is the more modest idea: scroll to the beginning, ask Qt, scroll back. It does not survive Qt's animation. `QTreeViewPrivate::collapse` paints the rows that go away, and then those that come up, into two pictures *at that moment*, and shows them for as long as the animation lasts. With Breeze that is on by default. So everything below the folder stands at the list's beginning while everything above it stands at the name. It was seen: see "What was checked". `collapse(index)` is public, runs the same private function, animates the same way, and needs no scrolling.

**The brief against is right about what is seen afterwards.** Somebody who has scrolled to the dates and presses an arrow would see rows vanish and not which folder shut. Every other key brings the name into view there, and today even this one does, since it moves to another row. "As for a closing by the mouse" would take that away. Whoever clicks on a branch is looking at it; whoever presses a key need not be.

**The direction belongs into the name.** "Left closes" is wrong in Arabic and Hebrew, where it would shut the folder that somebody is about to enter. A reader should not have to find out whether the sentence or the code was meant.

**A field of its own, and not a part of `reveals`.** The two are separate facts: one is where the list scrolls, the other what an arrow means. Qt's condition is reported as a fault without any scrolling of ours, and a list that a person scrolled has it too, so `StartOfColumn` with `ClosesIt` is a sensible plan. `Name` with `ToolkitsOwn` is today's behaviour, which nobody should want, but an app that wants Qt's keys whole must not have to give up names in view for it. What is right in the objection, that a reader must see how the two hang together, is in the rule's own words.

**The second override is worth its few lines.** An answered key that travels on is harmless in our window today, and would be a riddle in the next app that uses this library.

## What was checked

On 2027-01-01.

**Run:** a replica in PySide6 6.12.1, offscreen, Fusion with KStyle's hint for the arrows; 40 folders, 400 wide; names revealed as in `0062` section 5. `litigation/71judge/j.py` in the session's scratch directory. **Not our app, not Breeze, no KWin.**

| At the open "level-35" | Qt | As ruled | (d) |
|---|---|---|---|
| Left, bar at 374 | goes to "level-34", both open | closes, bar 374, name in view | the same |
| scrolled to the dates, bar at 995, Left | goes to "level-34", name in view | closes, bar 720, name in view | closes, bar 374, name in view |
| bar at 0, name out of view, Left | closes, name out of view | closes, name in view | the same |
| right to left: Right | goes to "level-34" | closes | closes |
| right to left: Left | goes in, to "level-36" | the same | the same |
| a file after `expandAll`, list scrolled, Left | goes to its folder | the same | **stays: the first press seems to do nothing** |
| the window gets the key | no | no | no |

- **The animation**, 300 ms, looked at 30 ms after the key. As ruled, the rows below the closing folder stand where they stood. With (d) they are gone at once: the picture shows the empty space at the beginning of the list.
- **`collapsed`** came once each time.

**Read**

- [qtreeview.cpp 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2294): the exchange of the arrows, the condition (line 2309, also on `dev`), minus without one (2115), no condition for the inward arrow, `collapse`, `prepareAnimatedOperation`, `beginAnimatedOperation`. [Key Bindings](https://doc.qt.io/qt-6/qtreeview.html): "Left: Hides the children of the current item (if present) by collapsing a branch", "Minus: Same as Left".
- [qabstractitemview.cpp 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qabstractitemview.cpp#L2470): an arrow that changed no row is ignored, unless the private `moveCursorUpdatedView` is set.
- [QTBUG-118515](https://qt-project.atlassian.net/browse/QTBUG-118515): "Reported" since 2023-10-17, no fix version, quoted correctly by the brief for. [Qt Creator 18's workaround](https://github.com/qt-creator/qt-creator/blob/v18.0.0/src/libs/utils/navigationtreeview.cpp): an override of `moveCursor` with `collapse`.
- [Dolphin v26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistcontroller.cpp#L260): exchanges the arrows, then opens or closes, then moves.
- KStyle: the arrows go into children. Breeze: `SH_Widget_Animation_Duration` is above 0 unless the user has turned animations off.
- **The brief for's run of Ark** was not repeated. Its two accessibility dumps show what it says: the name's column goes from 881 to 861.
- **Our tree:** the accessors, the two vendored callbacks, who owns the index that `moveCursor` returns, and that no Rust of KDE's handles a bare arrow.

**Claims found wrong**

- **Motion:** there is a key that closes a folder anywhere: minus. (b) is not "ours alone among `QTreeView`s": Qt Creator has it. Qt's documentation does speak of the key, and against the condition.
- **For: "What follows a closing needs no new code", with the name in view.** True if it was in view before. After a scroll by hand it is not.
- **Against: an own answer must get the animation right "by hand", and (d) "gets them by asking".** It is the other way round. The public `collapse` animates as Qt's key does, and (d) spoils the animation.
- **Against: (d) leaves every other row to Qt "untouched".** Not a file after `expandAll`, since it asks only whether the row is expanded.
- **Against: failures 1 and 3** are those of the strawman in its plainest form. The brief for had mended the first on its own and named the second as a cost.

## What the losing side got right

- **Its three failures were real for the proposition as written,** and each has shaped the ruling: the direction, the name in view, the key that travels on.
- **The cause is ours.** The rule names `0062` for that reason.
- **Each part of Qt that is written again can be written wrongly, and a later Qt is hidden by it.** If this decision goes badly, it will be here. One test pins Qt's condition so that its repair is noticed.
- **If Qt did not animate, (d) would be the better mechanism.** It follows whatever Qt makes of the key.
- **(From both:) Where somebody scrolled by hand, Ark goes to the folder around and we close.** We side with Dolphin and the documentation there.

## Consequences for other areas

- **M3.AP**, new: plan, rule, resolver, `plans/kde/`, the baked test plans, the binding's two callbacks, `tree_view.rs`, `adapter.rs`, tests, `verify kde`. Plan and realiser in one change. Small; before M3.AK, which touches the same directory.
- **`0062`** gets an amendment. Section 5: "On an open folder the outward arrow brings the name into view and closes the folder, wherever the list stands (`0072`)." The paragraph "Open, and not settled by M3.AI" is settled.
- **`docs/research/kde-idiom-rules.md`** gets what Qt does with the arrows and minus, QTBUG-118515, when it paints its pictures for the animation, and that `expandAll` leaves files "expanded".
- **Any code that scrolls a `QTreeView` as a folder opens or closes** has to do it before.
- **GNOME and Windows** show one folder at a time and are not touched. **macOS** is AppKit's; M8.Mac-b looks whether `NSOutlineView` closes a folder by Left while it is scrolled sideways.

## Deferred / open

1. **A file in a search, list at its beginning: the first Left may seem to do nothing.** In the replica Qt "closes" the file that `expandAll` had marked as open, and goes to its folder only at the second press. This is Qt's, older than this record, and our searches use `expand_all`. *Settled by* M3.AP pressing Left on a find in our app. If it shows, it is mended in the same override: an outward arrow on an expanded row *without* children goes to the folder around it. *Until then:* Qt's.
2. **Whether minus, and the keys that open a folder, should bring the name into view too.** The same reason speaks for it, and neither brief argued the opening. *Settled by* somebody who loses their place, or a look in the app with the list scrolled to the dates. *Until then:* Qt's, and the next arrow up or down brings the name.
3. **Closing every selected folder, as Dolphin does.** *Settled by* a motion of its own if somebody asks. *Until then:* the current one.

## Revisit if

- The test of `ToolkitsOwn` fails because Qt has dropped its condition. Once our oldest supported Qt has that, the override goes and the plan has `ToolkitsOwn`.
- Somebody used the outward arrow to leave an open folder without closing it, and misses that.
- The list is seen to jump, or the rows below a closing folder to stand displaced, in KWin with Breeze.
- Ark or Dolphin change what the arrow does.

## Amendments

### 2027-01-01: by M3.AP, as built

How it looks and what was run is in `docs/milestones/m3/kde.md`, "The arrow out of an open folder". What Qt does by itself is in `docs/research/kde-idiom-rules.md`, "Run on 2027-01-01: the arrows, minus, and what Qt shows while a folder closes".

1. **Deferred 1 shows, and is mended as it says.** In our app, with "tide-table-01" searched for, the first Left left the keyboard on the file and measured the columns anew; the second led out. Now an outward arrow on a row that Qt has open and that has nothing in it goes to the folder around it, wherever the list stands. An *empty* folder is such a row too if it is marked as open, so in section 1's second row it is no longer Qt's word but leads out as a file does. At the top there is nothing around it, and the arrow is Qt's. This fills a gap.
2. **Section 4, "at the beginning Qt closes it itself", departs: we close it there too.** Qt's own branch calls `updateGeometries()` right after `collapse`. Near the end of a list that makes its scroll bar jump to the new end at once, so that the rows above the folder went up and the folder itself was gone behind the picture of the rows below, until the animation was over. Seen in KWin at "level-04". `collapse` by itself does it when the animation ends. What the key does is the same.
   *2027-01-01 (third reading):* **confirmed.** That Qt closes it there itself is true. What the ruling did not know is that its branch goes on from `collapse` to `updateGeometries()` in the same call ([qtreeview.cpp, 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2310), lines 2310 and 2339). "Revisit if" names the harm that was seen.
3. **What scrolls or lays out *after* the key has to wait as well** (`0062`, amendment 16). "What follows needs no code" was true of what follows, and not of when: the measurement that `collapsed` orders came one turn later, in the middle of the animation. It took the room from the names, and the rows above the folder went sideways against the picture. Older than this package: a click on a branch did it too.
4. **Whoever presses on while a folder is closing ends the animation.** The next row's name is brought into view then, and would stand beside the picture. Qt ends nothing by itself there. This fills a gap.
5. **Section 3, the rule's words** are one sentence, with "; we scroll it there ourselves" in place of a second: the crate's tests want one sentence of every rule.
   *2027-01-01 (third reading):* **confirmed.** The test that wants one sentence of fewer than 200 bytes from every rule was there before the ruling (`crates/diogenes-idiom-kde/tests/rules.rs`). The second sentence is the half after the semicolon, and nothing of it is lost.
6. **Section 4, the binding** has a unit more, `libqevent`, and more of the enums. `QEvent::accept` is in the sketch and was not in `bindings.rs`, and the test that the window does not get the key has to press one and ask. All generated; no C++ was written.
7. **What was seen of Deferred 2 and 3.** *2, minus with the list at the dates:* if the folder that closes held the deepest rows, the list gets shorter and its name comes into view by that alone. It would stay out of view if something as wide is open elsewhere; that, and the keys that open a folder, were not looked at with the list there. Left as it is. *3, several selected folders:* the one that the keyboard is on closes, and the others stay open and selected (in the tests). Left as it is.
