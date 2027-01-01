# Decision 0075: In KDE's panel a spelled-out name stands below its label, over the whole width, in as many lines as it takes, and is never cut

## Status

Decided 2027-01-01; litigated (motion 74; briefs `briefs/74-for.md`, `briefs/74-against.md`). For the brief against: option (b)'s place with (d)'s lines. The judge's: twelve lines and not eight, what is copied, Ctrl and the wheel, and that a sign can be parted by a line's end.
Replaces `0071` amendment 2 for the spelled form. Narrows the rule `kde.detail.values-in-lines-and-a-name-in-one` (`0025` amendment 60) to the name itself. Not built.

| The motion asks | Ruling |
|---|---|
| 1. Which option | (b) and (d). Not (c): nothing is cut |
| 2. How the plan says it | per fact: `KdeFactPlan::place`, and a third `KdeFactValueLines`. The resolver sets both by `another_form_of`. The label keeps its words and its colon |
| 3. What a cut spares | falls away, with its parts, its "…" and its count |
| 4. Anything else | the "Name" row, the tool tips and GNOME stay. macOS and Windows: one sentence, section 5 |
| 5. The keyboard | Tab reaches the value |
| 6. Who | a small package, **M3.AS**, after M3.AR and before M3.AL |

## Decision

### 1. The plan

```rust
// diogenes-plan/src/kde.rs
pub enum KdeFactValueLines {
    OneLineCutInItsMiddle,
    AsManyAsItTakes,
    /// As many as it takes, and one may end inside a word: a `QTextEdit` to be read, as Dolphin's panel has for a name.
    /// For a text of which nothing may be missing, and which may have no place where a line could end.
    /// Nothing is put into the text for it.
    AsManyAsItTakesBrokenAnywhere {
        /// With more it scrolls. It is never cut.
        most_lines_in_sight: u32,
    },
}

/// Where the value of a fact stands.
pub enum KdeFactValuePlace {
    /// In the column of the values.
    BesideItsLabel,
    /// In a row of its own under that of its label. Each of the two has the whole width, and so the label makes no other value narrower.
    BelowItsLabel,
}

pub struct KdeFactPlan {
    pub fact: FactId,
    pub label: PlanLabel,
    pub value: Option<KdeFactValueLines>,
    pub place: KdeFactValuePlace,
}
```

The derives are those of the neighbours.

### 2. The rule

`KdePanelRule` gets a field beside `name`, which from now on is for the fact that is called as the identifying column is, and for that one only:

```rust
// diogenes-idiom-kde/src/rules.rs
/// How a fact stands that is another form of the name.
pub other_form_of_the_name: KdeOtherFormRule,

pub struct KdeOtherFormRule {
    pub value: KdeFactValueLines,
    pub place: KdeFactValuePlace,
    pub rule: KdeRule,
}

// standard.rs
other_form_of_the_name: KdeOtherFormRule {
    // Our own number. At the first width a name of 255 Latin letters, the longest that a disk can hold, with one number in it has ten or eleven.
    value: KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight: 12 },
    place: KdeFactValuePlace::BelowItsLabel,
    rule: KdeRule::new(
        "kde.detail.another-form-of-a-name-is-whole",
        "Another form of a name is there to show what the name does not, so nothing is taken from it: it stands below its label in as many lines as it takes.",
        "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/panels/information/informationpanelcontent.cpp#L75 (a name in a `QTextEdit`, over the \
         whole width); https://develop.kde.org/hig/displaying_content/ (nothing important in a tool tip); docs/decisions/0075-a-spelled-name-that-is-cut.md",
    ),
},
```

- The resolver has the test already (`is_a_form_of_one`, `resolve/window.rs`). It records the rule at the part, as it does `lines`, if the sheet has such a fact. All other facts, and those of `FormRows`, are `BesideItsLabel`.
- The sentence of `kde.detail.values-in-lines-and-a-name-in-one` becomes: "In the panel a name has one line and is cut in its middle, and every other value has as many lines as it takes." The comment above it in `standard.rs` is corrected.
- An app that wants otherwise sets the rule.

**Conformance:** in an `InfoPanel`, a fact that is declared with `another_form_of` does not have `OneLineCutInItsMiddle`, by itself or by the part's `values`. The message: *"the fact `{fact}` is another form of `{other}` and is cut in its middle, so the two can read the same and what sets them apart is not seen"*. With a test that breaks a plan.

### 3. The toolkit

One widget that knows nothing of names:

```rust
// diogenes-kde-toolkit/src/text_in_lines.rs
/// `new QTextEdit()`, empty and to be read: its lines end anywhere if they have to, and it is as high as they are, up to so many.
pub fn new_text_in_lines(ui: KdeUiThread, most_lines_in_sight: u32) -> KdeQtOwned<sys::QTextEdit>;

pub trait KdeTextInLinesMethods: KdeQtHandle<Class = sys::QTextEdit> {
    /// `setPlainText`: never markup.
    fn set_text_in_lines(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone>;
}
```

It sets, each for a reason:

| | Why |
|---|---|
| read-only; `TextSelectableByMouse \| TextSelectableByKeyboard`; `setTabChangesFocus(true)` | it is read and copied, and Tab goes on from it |
| `WrapAtWordBoundaryOrAnywhere` | with Dolphin's `WrapAnywhere` more signs are parted |
| no frame, document margin 0, `viewport()->setAutoFillBackground(false)` | it looks like the labels around it. The last is Dolphin's; without it the field has the colour of a text field |
| no horizontal scroll bar; the vertical one as needed; size policy `Ignored`, `Fixed` | it never makes the panel wider |
| at each `documentSizeChanged` of its layout: `setFixedHeight(min(height, most_lines_in_sight × line spacing))`, the spacing asked for anew each time | the height follows the width and the font |
| `createMimeDataFromSelection`: plain text only, from `QTextCursor::selectedText()` | Qt's own turns every U+00A0 into a space, and a spelled form can have one that is at work |
| `wheelEvent` with Ctrl is ignored and not handed on to the class | `QTextEdit` would enlarge its letters by it, when it is read-only |

There is no tool tip. The accessible name comes from the label, whose buddy it is, as with the other facts.

`KdeFactRowsMethods` gets `add_fact_below`, beside `add_fact`: the label at the leading edge over both columns, the value over both in the next row, by `QGridLayout_AddWidget3`. Both are hidden while the fact is absent. The space between them is the layout's own.

**The binding:** five units more, all in libqt6c at the pinned commit: `libqtextedit`, `libqtextdocument`, `libqabstracttextdocumentlayout`, `libqtextcursor`, `libqmimedata`. That makes 110 if nobody else adds any; the limit of `0038` is 150. The callbacks are `QTextEdit_OnCreateMimeDataFromSelection`, `QTextEdit_OnWheelEvent` and `QAbstractTextDocumentLayout_Connect_DocumentSizeChanged`. The supplement does not grow.

### 4. The realiser

`KdeFactValue` in `facts.rs` gets `BrokenAnywhere(KdeQtParented<qt::QTextEdit>)`, and `KdeFactRow::add` reads `place`. The store, `SpelledText`, `FACT_NAME_SPELLED` and the facts stay as they are.

### 5. macOS and Windows

**A spelled form is not cut where the facts are shown.** Each finds its own widget when its front end is built; M8.Both-c plans it with the rows. GNOME does this today.

### 6. Done means

`plan --check` and the tests, and **in the app**, at 10 and at 14 points, at the first width:

1. `over<U+202E>txt.exe`, whole, and a date beside its label in one line again;
2. a name without a place to break and with a sign at the line's end;
3. 255 Latin letters with one hidden character, whole without scrolling;
4. 16,383 × "a" and U+200F: the panel is no wider, the field scrolls, and the time is written down;
5. the panel dragged wider and narrower, and the system's font changed while it is open;
6. `a<U+00A0>b<U+202E>c` copied by Ctrl+C, and its bytes looked at;
7. Tab to it and away, with the accessibility tree and what Orca says;
8. selecting one file after another, with and without the row: the focus stays in the list.

## Why

**The row has one job,** and both briefs say so. "Name" says what a file is called. "Name, spelled out" is there only if something is hidden, to say what and where. Any cut takes from that. A cut that spares the signs takes less, but still something: for a direction override, the letters behind the sign are the evidence.

**The reason for the cut was a mistake.** `0071` amendment 2 cut the value because it has no place where a line could end, and giving it one would put characters into what is copied. That is true of `QLabel`. Qt has a widget that breaks a line inside a word without touching the text, KDE's own file manager uses it for just this, a name in the same panel, and our own `standard.rs` said so. With the reason the cut goes.

**No cut means nothing to mistake.** `0071` has a test that every spelled form stands for one name. U+2026 is an ordinary character in names, and is not among those given by number. So a file called `ov…<U+202E>…exe` is spelled exactly as the cut form of `over<U+202E>txt.exe` would be. The brief for grants it and points to the tool tip, which is what the row was to do without.

**It is less to own.** The sparing cut needs a new kind of value through every `match`, a search by width, a notation for what is left out, and our own copying. The lines need one widget, which is generic, and five units of a binding that is there.

**Below its label,** because both briefs measured that there is no room beside it, and because the widest label sets the width of all values. In the replica the date has one line again.

**Twelve lines and not eight.** The number should mean something: a Latin name that a disk can hold is whole without scrolling. Eight would not do that. Without a limit, a hostile name would push every other fact out of sight.

## What was checked

*Run:* PySide6 on Qt 6.12.1, Breeze, Noto Sans, offscreen; a `QGridLayout` in a scrolled panel, with the value 212 pixels wide at 10 points and 294 at 14, near the app's room as the brief against measured it (206 and 288). **A replica and not our app.** Scripts: `litigation/74judge/j.py`, `w.py` in the scratchpad.

| | 10 points | 14 points |
|---|---|---|
| `over⟨U+202E⟩txt.exe` | one line | one |
| `quarterly-report-2026-final⟨U+202E⟩fdp.exe` | two, broken at a hyphen | two |
| `Quarterlyreportnorthwind2026⟨U+202E⟩fdp.exe` | two, **the sign parted**: `…⟨U+` / `202E⟩…` | two, parted |
| 249 Latin letters, one sign, `.pdf` | 10 lines | 10, and 11 without blanks |
| 254 control characters, each by number | 85 lines, scrolls | 85 |
| 16,383 × "a" and U+200F | 5,461 lines, 362 ms with the panel | 8,192, 258 ms |

- The height followed the width: 38, 19, 38 pixels. The smallest width of the panel's contents was 162 pixels at 10 points and 233 at 14, the same with every one of these names.
- **Copying:** `a<U+00A0>b…` came out with a space from `QTextEdit` and from `QLabel`. `QTextDocument::toPlainText` replaces it ([qtextdocument.cpp, 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/gui/text/qtextdocument.cpp)). With section 3's override it was right, and the clipboard had `text/plain` only.
- **The wheel** over a field that does not scroll moves the panel. With Ctrl it changed the field's font from 10 to 9 points, and with the override it did not.
- **Dolphin 26.12.0** ([source](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/panels/information/informationpanelcontent.cpp#L75)): a `QTextEdit`, `WrapAnywhere`, the height of its document, and `KStringHandler::preProcessWrap` on the text. `WrapAtWordBoundaryOrAnywhere` stands in `setNameLabelText` in a variable that nothing uses.
- **KDE's guidelines** have the sentences that both briefs quote ([Displaying content](https://develop.kde.org/hig/displaying_content/), [Accessibility](https://develop.kde.org/hig/accessibility/)).
- **libqt6c** at `08f963e`: the functions and callbacks of section 3 are there, read in the sources.
- **Our code:** the panel is scrolled already (`new_scrolled`), `spelled.rs` gives only `␣` and `⟨` by number, `wrappers.toml` has 105 units.

**Claims found wrong**

- *The brief against:* that the sparing cut makes the drafts "…draft⟨U+200B⟩…" and "…final⟨U+200B⟩…" alike. That is its own small version, which keeps the beginning of a text. By the rule of the brief for they are `Quart…draft⟨U+200B⟩ for …w.pdf` and `Quart…final⟨U+200B⟩ for …w.pdf` (run). This argument has no part in the ruling.
- *The brief against:* that `KSqueezedTextLabel` offers "Copy Full Text" only while *it* has squeezed, so that our cut could not use it. `isSqueezed()` compares the full text with the one that is shown, so it would.
- *The brief against:* that what is copied is the spelled form "character for character". Not with a U+00A0 at work. And "no sign was broken in two" holds for its examples only. It also leaves out the background and Ctrl with the wheel.
- *The brief for:* that Dolphin's editor has `WrapAtWordBoundaryOrAnywhere`. See above.
- *The brief for:* that (d) without (c) takes the signs out again for a hostile name, because a cap is a cut. A field that scrolls has a cap and cuts nothing.
- *`0071` amendment 2:* that the value is "whole … in what is copied". That is so for the context menu. `KSqueezedTextLabel` has no handler for keys, and a `QLabel` copies what it shows. Read, and run by the brief for on a `QLabel`; not tried in our app. It concerns "Name" too: Deferred 1.

**Not checked:** our app; a real Plasma session; Orca; a dark colour scheme; touch.

## What the losing side got right

- **Finding the sign.** In ten lines of letters the one sign has to be looked for, and it can be parted by a line's end. `quarter…6-final⟨U+202E⟩fdp.exe` shows it at once, in one line. **This is the first thing to revisit.** The rule is worked out in the brief for: at most *k* characters of each text, those nearest the sign among them; it needs "…" as a third `OwnSign` before it can be used.
- **The panel keeps its height** with one line, and jumps with several when one goes through a list with the arrow keys.
- **The hostile name costs 4 to 31 µs** there and a third of a second here.
- **One notation is enough for both.** Who can read `⟨U+200F×21845⟩` can read `⟨…×16381⟩`.
- **A text field among labels** is another thing to a screen reader than its neighbours.

## Consequences for other areas

- **`0071`** gets an amendment from the package: its amendment 2 is replaced for the spelled form; its reason holds for `QLabel` only; and "in what is copied" is corrected as above. Sections 1 to 5 stand. `fit_for_a_tooltip` is not used here.
- **`0025` amendment 60 and `0054` amendment 11:** the rule's sentence no longer covers the spelled form; the place is a second thing that a fact can say.
- **M3.AS** writes in `crates/diogenes-plan/src/kde.rs`, `crates/diogenes-idiom-kde`, `plans/kde/` and the baked test plans, `crates/diogenes-kde-qt6c-sys`, `crates/diogenes-kde-toolkit`, `crates/diogenes-realise-kde/src/facts.rs`. AR writes in the same crates, so they do not run side by side. The roadmap needs its row.
- **M3.AM** (`0064`) finds one more number of our own, `most_lines_in_sight`, with its reason at the number.
- **M8.Both-c** plans this row so that nothing is cut.
- **Research:** `docs/research/kde.md` gets what Qt does to U+00A0 when it copies, and a read-only `QTextEdit` under Ctrl and the wheel.

## Deferred / open

1. **What Ctrl+C copies from the cut "Name".** *Settled by* M3.AS trying it in the app. If it is the cut text, that is a fault against `0071` and is mended by a package of its own, for every `KSqueezedTextLabel` of ours. *Until then:* the context menu has the whole.
2. **Whether a parted sign is misread.** *Settled by* showing the owner example 2 of section 6. *Until then:* it stays, since both halves are in sight. No character is put into the text to prevent it.
3. **What Orca says of the field.** *Settled by* section 6, item 7. *Until then:* the row in the list says the spelled form to a screen reader (`0071` section 4), so nobody depends on the field.
4. **The third of a second for the worst name.** *Settled by* the time in the app. If it is over half a second, the text goes through `fit_for_a_tooltip` first, which leaves every name whole that a disk can hold, and the plan says so. *Until then:* whole.

## Revisit if

- Somebody looks at the row and does not find what is hidden.
- The changing height disturbs whoever goes through a list with the keyboard.
- Names of more than twelve lines turn up in archives that are not made to attack.
- A second fact wants this place, or another platform has room for one line only: then the cut of the brief for is the one to take up.
- Dolphin gives its name another widget.
