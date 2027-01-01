# Motion 71 — On KDE, does Left close an open folder wherever the list stands sideways?

(Raised by the builder of M3.AI on 2027-01-01: `docs/decisions/0062-kdes-name-column-in-a-deep-tree.md`, "Open, and not settled by M3.AI", after its amendment 14. Facts read on 2027-01-01.)

## Question
*Somebody is 38 folders deep in an archive, on an open folder, and presses Left. At the top of the tree that closes the folder. Here it goes to the folder above and closes nothing. Is that what a KDE list does, or a fault of ours?*

It has lasting shape: whether a key of Qt's own tree is answered by Qt or by us, and on what grounds we would take one over.

## What happens today

| Where | Left on an open folder | How it is known |
|---|---|---|
| the list stands at its beginning sideways | the folder closes, the keyboard stays on it | **seen running** by M3.AI's builder, Qt 6.12.1 and 6.11.3 |
| the list is scrolled sideways, by whatever amount | the keyboard goes to the folder above; both stay open | **seen running** by the same: "at the open "level-38", Left led to "level-37" and both stayed open" |

Since `0062` section 5 the list follows the *name* of the row the keyboard is on, so in a deep tree it is scrolled sideways by our own doing, and the second row is what somebody meets there. Before `0062` it stood at its beginning unless somebody had dragged the name's column wider than the window, so nearly everybody saw the first row, at any depth.

## Why Qt does it

`QTreeView::moveCursor`, `case MoveLeft` ([qtreeview.cpp, Qt 5.15.9, lines 2206 to 2241](https://codebrowser.dev/qt5/qtbase/src/widgets/itemviews/qtreeview.cpp.html); the page's include paths give the version, and 6.11 and 6.12 behaved the same when run):

```cpp
QScrollBar *sb = horizontalScrollBar();
if (vi < d->viewItems.count() && d->viewItems.at(vi).expanded && d->itemsExpandable && sb->value() == sb->minimum()) {
    d->collapse(vi, true);
    d->moveCursorUpdatedView = true;
} else {
    bool descend = style()->styleHint(QStyle::SH_ItemView_ArrowKeysNavigateIntoChildren, nullptr, this);
    if (descend) {
        QModelIndex par = current.parent();
        if (par.isValid() && par != rootIndex())
            return par;
        …
    }
    if (!descend) {
        …                                   // the column to the left, if cells are selected one by one
        sb->setValue(sb->value() - sb->singleStep());
    }
}
```

So: an open folder closes **only while the sideways scroll bar is at its minimum**. Otherwise, where the style says that arrow keys go into children (Breeze does, by what was seen), Left goes to the parent; where it does not, Left scrolls the list one step to the left. `case MoveRight` has no such condition: Right opens a closed folder wherever the list stands.

Nothing in Qt's documentation of `QTreeView` gives the condition or a reason for it. My reading, not sourced: without the style's hint, Left is also how a wide list is scrolled back by keys, and the folder closes only once there is nothing left to scroll. With the hint that reason is gone, and the condition stayed.

## What KDE's own apps do

| | | Source |
|---|---|---|
| **Ark** | its list is a `QTreeView` without a `moveCursor` of its own, so it does what Qt does, by the code above | not run for this motion; to be looked at in `part/archiveview.cpp` at Ark's current tag |
| **Dolphin**, details view, which is not a `QTreeView` | "Left closes an expanded folder, and Left on a collapsed item goes to the parent" (the fix of bug 300582, in `kitemlistcontroller.cpp`, KDE 4.8.4); since 2023 Left closes all selected open folders | [bug 300582](https://bugs.kde.org/show_bug.cgi?id=300582), [bug 196772](https://bugs.kde.org/show_bug.cgi?id=196772); the bug reports were read, not today's source |
| **KDE's guidelines** | nothing found on arrow keys in a tree | [develop.kde.org/hig](https://develop.kde.org/hig/), not searched page by page |

The owner's word on what KDE is: "For KDE, we think of Ark and Dolphin, primarily" (`0019`), and the idiom principle there: a convention may be left where it would confuse, if its spirit is kept.

## The options

**(a) Qt's, as it is.** Left closes at the list's beginning and goes up elsewhere.
*Costs* nothing. *Gives* what Ark's own list does in the same state, and what any `QTreeView` in Plasma does. *Against:* which of the two happens depends on where the list is scrolled to, which somebody at the keyboard neither chose nor sees as a state; and it is `0062`'s own scrolling that put them there. To close a deep folder by keys one must first scroll back, for which there is no key.

**(b) Left closes an open folder wherever the list stands.** Then, on a closed folder or a file, it goes up, as now.
*Costs* a key that we answer in place of Qt: `moveCursor` is virtual and protected, so either the binding gains that override, or the realiser takes Left before the view does. *Gives* one meaning of Left at every depth, the one Dolphin has and the one Qt itself has at the beginning of the list. *Against:* ours alone among `QTreeView`s; a later Qt that changes `moveCursor` meets our override; and whoever relies on Left to scroll a list that they dragged wide loses nothing only because Breeze's hint had taken that already.

**(c) After a rest, bring the list back to its beginning sideways,** so that Qt's condition holds more often.
*Against:* it undoes `0062` section 5, whose point is that the name is in view.

## Proposition (a strawman, written to be attacked)
**Option (b).** On KDE, Left on an open folder closes it, wherever the list is scrolled to sideways; on anything else Left does what Qt does. The rule is in KDE's plan with its `Because` (Dolphin, and Qt's own behaviour at the beginning of the list), so that a caller who wants Qt's can have it; the realiser holds no rule. What follows a closing (where the list stands sideways afterwards, what a screen reader is told) is as for a closing by the mouse.

## What a ruling must decide
1. (a), (b) or (c).
2. If (b): where the rule is said (a field of KDE's plan, with which values), and by which mechanism the key is taken (the binding's override of `moveCursor`, or a key taken before the view); whether Right needs anything (by the code it does not).
3. If (b): what "Left does what Qt does" is on a closed folder at the top of the tree with the list scrolled sideways, where Qt today scrolls or does nothing.
4. Which package builds it, and the amendment to `0062`.

## Things the advocates should weigh
- Whether Ark's list ever stands scrolled sideways in ordinary use. If its name column cannot be wider than the window, Ark's users never meet Qt's second row, and "as Ark" argues for (b) and not for (a).
- The accessibility event that M3.AI now sends when a folder closes (`70c7e2f`) has to be sent on this way too.
- With several rows selected, Dolphin closes them all. Qt closes the current one. Not asked here unless a ruling for (b) wants it.
- `0062` section 5 and amendments 9 and 10 say where the list stands sideways after rows change. A closing by Left changes rows.

## Meanwhile
Qt's, as built.

## Not checked
Ark was not run and its source not read for this motion. Dolphin's behaviour is from its bug reports. No style other than Breeze was asked for its hint. No real Plasma session.
