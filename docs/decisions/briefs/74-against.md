# Motion 74, brief against

**Position.** The proposition is half right: the value belongs below its label, over the panel's whole width. It should then not be cut at all, but stand in as many lines as it takes, broken by Qt in a read-only `QTextEdit`, which is the widget Dolphin's own information panel uses for a name. That removes the cut, and with it the new type of parts, the new way of cutting, the count of what was left out, and the dependence on a tool tip.

So I defend **(b)'s place with (d)'s lines**, and show that the objections to (d) hold for `QLabel` only.

## What the proposition gets right

- **The place.** At 10 points `over⟨U+202E⟩txt.exe` needs 123 pixels, and the panel at its first width has about 206 between its margins (measured on the motion's screenshot). Beside its label it has about 60. A long label in a row of its own also stops narrowing the other values, so that dates can have one line again.
- **The diagnosis.** A cut that removes the sign defeats the row. If there had to be a cut, sparing the signs would be better than cutting blindly.
- **The plan must say it, with a `Because`.** I keep that.

## The premise that is wrong

`0071` amendment 2 cuts the value because "there is no place in it where a line could end", and "to give it such places we would have to put characters without a width between its letters, and whoever copies it would copy them." The motion repeats it against (d): "`QLabel` breaks at words only, so the lines are ours to compute at every change of width".

Both are true of `QLabel`. Neither is true of Qt. Dolphin 26.12.0 makes the name in its information panel so ([informationpanelcontent.cpp, 75–91](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/panels/information/informationpanelcontent.cpp#L75)):

```cpp
m_nameLabel = new QTextEdit(parent);
m_nameLabel->setTextInteractionFlags(Qt::TextSelectableByMouse);
m_nameLabel->setFrameShape(QFrame::NoFrame);
m_nameLabel->setVerticalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
…
option.setWrapMode(QTextOption::WrapAnywhere);
```

and gives it the height of its document (line 473). That answers the motion's first "thing to weigh". Our own rule already records it: "Dolphin breaks a name anywhere, with a text editor for it (`InformationPanelContent`); a label cannot, so it has one line, as Ark's has" (`crates/diogenes-idiom-kde/src/standard.rs`, above `values:`). The cut followed from the widget we had, and not from what KDE does.

(In fairness: Dolphin also runs the text through `KStringHandler::preProcessWrap`, line 470, which is the practice amendment 2 objects to. We do not need it, as the next section shows.)

## What I ran

Qt 6.12.1, PySide6, Noto Sans, platform "offscreen", no Breeze. Scripts: `t.py` and `r.py` in `/tmp/claude-0/s/696068242576/scratchpad/litigation/74against/`. A `QTextEdit`, read-only, no frame, `WrapAtWordBoundaryOrAnywhere`. "Spared" is my own small version of the proposition's cut, which shares the room evenly among the pieces of text; another division gives other letters.

| The spelled form, 206 pixels, 10 points | Spared (proposition) | In lines |
|---|---|---|
| `over⟨U+202E⟩txt.exe` | whole | one line, whole |
| `Quarterly report EMEA 2026 draft⟨U+200B⟩ for review.pdf` | `Quarterly …⟨U+200B⟩…review.pdf` | `Quarterly report EMEA 2026 ` / `draft⟨U+200B⟩ for review.pdf` |
| `Quarterly report EMEA 2026 final⟨U+200B⟩ for review.pdf` | `Quarterly …⟨U+200B⟩…review.pdf` | `Quarterly report EMEA 2026 ` / `final⟨U+200B⟩ for review.pdf` |
| `photo⟨U+200B⟩graph⟨U+202E⟩gpj.exe` | `ph…⟨U+200B⟩gr…⟨U+202E⟩…xe` | `photo⟨U+200B⟩graph⟨U+202E⟩` / `gpj.exe` |

- **No sign was broken in two** in these, since Qt prefers a word boundary and breaks elsewhere only where it must. With plain `WrapAnywhere`, as in Dolphin, `⟨` and `U+200B⟩` were parted.
- **At 14 points** and 288 pixels (the same width in proportion) every form above took one or two lines.
- **What is copied** was the spelled form, character for character, in all of them. Lines that Qt breaks are not in the text.
- **When the width changes** the lines follow by themselves, and `documentSizeChanged` sets the height: 38 pixels at a width of 202, 19 at 398, 38 again.
- **The keyboard:** with `TextSelectableByKeyboard` and `setTabChangesFocus(true)`, Tab reached it, Ctrl+A and Ctrl+C copied it whole, Tab left it.
- **The hostile names:** 21,845 × U+200F is `⟨U+200F×21845⟩`, 14 characters and one line. The motion's "the hostile name would be hundreds of lines" is not so: runs are counted already (`0071` section 1). The bad case is U+200F and "a" in turn, 147,447 characters: 83 ms to set and lay out with the height free, 265 ms for the whole round in a window. The longest name that a disk can hold, spelled out, is about 70 lines and 1.6 ms.

## Where the proposition goes wrong

**1. KDE, two drafts side by side.** An archive has the two "Quarterly report" files above, each with a U+200B that a web page left in it. Somebody selects one, then the other. The list has the legible names, but the row that exists to say exactly what the name is says the same for both, and does not say after which word the character stands. "Something is hidden somewhere" is less than the row promises: *spelled out*. In lines, both are whole.

**2. KDE, a cut form that is another file's whole form.** The motion asks that "the result cannot be taken for the name itself". U+2026 "…" is an ordinary character in a file name, and `spelled_text` gives only `␣` and `⟨` by number (`SpelledPart::OwnSign`; `spelled.rs` tests `SPACE` and `OPENS` and nothing else). So a file really called `ov…<U+202E>…exe` is spelled `ov…⟨U+202E⟩…exe`, letter for letter what the motion gives as the cut form of `over<U+202E>txt.exe`. `0071` tests that every spelled form decodes to one name; this cut ends that on the screen. To repair it, "…" has to become a third `OwnSign`, which amends `0071` section 1 on all four platforms for the sake of one panel. The "number of those left out", said between two signs, is a further notation with the same problem. Without a cut there is nothing to mistake.

**3. KDE, several signs.** In `photo⟨U+200B⟩graph⟨U+202E⟩gpj.exe` the signs take the room and the letters pay: my version leaves `…xe`. For a direction override *the letters after it are the evidence*: the reader has to see `gpj.exe` to understand that it is no picture. A cut that ranks signs above letters has the wrong order exactly there, and any other fixed order is wrong for another name.

**4. KDE, no pointer.** Where the proposition cuts, the rest is again in a tool tip. KDE's guidelines: "Don't put any truly important text in a tooltip that appears on hover" ([Displaying content](https://develop.kde.org/hig/displaying_content/)), "Make sure no truly important text is only seen in a hover tooltip", and, for text size, "Increase the system-wide font size to 14 and verify that … text doesn't get cut off" ([Accessibility](https://develop.kde.org/hig/accessibility/)). The proposition makes this rarer. It does not answer item 5.

**It also costs more code than it looks.** `KSqueezedTextLabel` can only elide by `Qt::TextElideMode`: its `squeezeTextToLabel` calls `QFontMetrics::elidedText`, sets the tool tip, and offers "Copy Full Text" only while *it* has squeezed. When a selection is made with the mouse, it finds the cut by the *first* "…" in the selected text ([ksqueezedtextlabel.cpp, 6.33.0](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/ksqueezedtextlabel.cpp)). A cut with several "…" can use none of that. Measuring, resizing, the tool tip and copying would all be ours, for a kind of cut that, as the motion says, no KDE app has.

## The alternative, concretely

**The plan** says two things apart: where a value stands, and how its lines end.

```rust
// crates/diogenes-plan/src/kde.rs

pub enum KdeFactValueLines {
    OneLineCutInItsMiddle,
    AsManyAsItTakes,
    /// As many as it takes, and a line may end inside a word: a read-only `QTextEdit`, as Dolphin's panel has for a name.
    /// For a text of which nothing may be missing and which may have no place where a line could end.
    /// Nothing is put into the text for it, so what is copied is what was said.
    AsManyAsItTakesBrokenAnywhere {
        /// Higher than this it scrolls. It is never cut.
        most_lines_in_sight: u32,
    },
}

/// Where a value stands.
pub enum KdeFactValuePlace {
    BesideItsLabel,
    /// Over the whole width, in a row of the grid below that of its label.
    BelowItsLabel,
}

pub struct KdeFactPlan {
    pub fact: FactId,
    pub label: PlanLabel,
    pub value: Option<KdeFactValueLines>,
    pub place: KdeFactValuePlace,
}
```

(Each derives `Debug` and the rest as its neighbours do.)

**The rule,** beside `kde.detail.values-in-lines-and-a-name-in-one`, which goes on holding for the name:

```rust
name_spelled_out: KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight: 8 },
spelled_out: KdeRule::new(
    "kde.detail.a-name-spelled-out-is-never-cut",
    "A name spelled out is there to show what cannot be seen in it, so nothing is taken from it: it stands below its label in as many lines as it takes.",
    "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/panels/information/informationpanelcontent.cpp#L75",
),
```

The resolver chooses it by `is_a_form_of_one`, which it has already. An app that wants otherwise sets the rule. **A conformance check:** a fact with `another_form_of` may not be `OneLineCutInItsMiddle`. Eight lines is my number, and a default. At the first width that holds roughly 200 characters.

**The toolkit** gets one generic widget that knows nothing of names:

```rust
// crates/diogenes-kde-toolkit/src/text_in_lines.rs
pub fn new_text_in_lines(ui: KdeUiThread, most_lines_in_sight: u32) -> KdeQtOwned<qt::QTextEdit>;

pub trait KdeTextInLinesMethods {
    /// `setPlainText`: never taken for markup.
    fn set_text_in_lines(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone>;
}
```

`KdeFactValue` in `facts.rs` gets a third variant, `BrokenAnywhere`. The store, `SpelledText` and the facts stay as they are: no parts cross any seam.

**The cost,** stated plainly: `QTextEdit` is not among the units we vendor. It is in libqt6c at the commit we pin ([src/libqtextedit.cpp](https://github.com/rcalixte/libqt6c/blob/08f963ecdfe31729283c4bb1b340212706f5fac3/src/libqtextedit.cpp)), so it is an entry in `wrappers.toml`. The wrap mode, the document's margin and `documentSizeChanged` need either further units or one small function in the supplement. That is a generic shim, which `CLAUDE.md` names as the answer to a missing binding.

## What a ruling should say

1. **(b) with (d):** below its label, whole width, as many lines as it takes, never cut.
2. **In the plan, per fact:** `place` and `value`, filled by `another_form_of`. The label stays "Name, spelled out:", at the leading edge over both columns.
3. **No cut, so no parts, no "…" and no count.**
4. **The "Name" row, the list and the tool tips stay,** with amendment 3's limit. The value itself needs no tool tip. GNOME stays: it shows this in lines already, so the two desktops agree. For macOS and Windows one sentence: *a spelled form is not cut in a pane*; each finds its own widget when it is built.
5. **The keyboard gets there by Tab,** and most names need no key at all, since they are whole in sight.
6. **A small package after M3.AR,** in the same realiser. `0071` amendment 2 is replaced for the spelled form, and its reason corrected: a line can end inside a word in a `QTextEdit`. Done means, looked at in the app at 10 and 14 points: U+202E, the two drafts, the mixed hostile name, a dragged panel, a copy, Tab, and Orca.

## Against my own side

- **The panel's height changes** from one selected row to the next, by a line or two. It does already: the spelled row is only there where something is hidden, and types and dates break.
- **Above eight lines it scrolls inside a panel that scrolls.** That is awkward, and it is for spelled forms of roughly 200 characters and more.
- **265 ms on the UI thread** for the worst name an archive can carry. If that is too much, `fit_for_a_tooltip` before it brings the layout to about 1 ms and still leaves every name whole that a disk can hold. The plan would then have to say that longer ones lose their middle. I would take the quarter of a second; `names-that-cannot-be-seen.md` has GNOME at 4.6 to 6.4 seconds for a long name.
- **A screen reader** meets a read-only text field and not a label. Qt reported the role `EditableText`, the state read-only, and the whole text. What Orca says was not run.
- **Not run:** our app, Breeze, a real Plasma session, Dolphin itself (its source was read).
