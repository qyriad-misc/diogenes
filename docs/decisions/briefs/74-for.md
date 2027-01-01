# Motion 74, brief FOR: below its label, and a cut that spares the signs

**Position.** In KDE's panel the spelled-out name should stand below its label over the panel's whole width, in one line, and where it does not fit, what is cut must come from the letters and not from the signs. The two halves need each other: I measured that the room alone still cuts through the sign, and that the sparing cut alone has, at 10 points, no room for even one sign. Together they put at least the first and the last hidden character on the panel's face for every name I tried at the first width, at the cost of one new cut, a second row of height, and a copy command that we must look after ourselves.

## What I changed in the strawman

1. **The label spans the width too**, above the value. It is the widest label (114 px against 91 for "Unpacked size:"), and is what narrowed the other values. Out of the label column, it stops doing that.
2. **Left-out signs are written `⟨…×16381⟩`.** The strawman says only "the number of those left out". The name's own `⟨` is always given by number (`0071` section 1), so a group that begins with `⟨` is always ours.
3. **When the signs do not all fit, the ends of the name still get what room is left.** The strawman kept signs only.
4. **More than eight blanks in a row** are written `⟨U+0020×65535⟩` in the cut form. The test decoder of `spelled.rs` reads that already. The whole form stays as `0071` has it.
5. **The fact carries the name, and the store takes it apart**, so nobody parses a finished string.
6. **Ctrl+C is ruled on.** It probably does not do today what `0071` amendment 2 says (below).

## Why: the row has one job

"Name" says what the file is called. "Name, spelled out" exists only when something is hidden, to say *what* and *where*. A cut that treats `⟨U+202E⟩` as eight ordinary letters removes the row's message and keeps what the row above already says. At the first width today the two rows are the same string. That is worse than no second row: it claims to have spelled something out.

KDE's guidelines say: "Don't put any truly important text in a tooltip that appears on hover" ([Displaying content](https://develop.kde.org/hig/displaying_content/)). Today the message is nowhere else in the panel, and Qt shows tool tips for the pointer.

## Measured

A replica: PySide6 on Qt 6.12.1, Breeze 6.8.4, Noto Sans, offscreen, a `QGridLayout` in a widget 29 average characters wide, as `characters_at_first` has it. **It is not our app**; its margins may differ by some pixels. Scripts: `litigation/74for/p.py`, `m.py`, `cut.rs` in the scratchpad.

At 10 points the value has 77 px beside its label and 198 below it.

| Name | Beside, cut as now | Beside, signs spared | Below, cut as now | **Below, signs spared** |
|---|---|---|---|---|
| `over<202E>txt.exe` | `over⟨…t.exe` | `⟨…×1⟩` | whole | **whole** |
| `quarterly-report-2026-final<202E>fdp.exe` | `quart…p.exe` | `⟨…×1⟩` | `quarterly-repo…U+202E⟩fdp.exe` | **`quarter…6-final⟨U+202E⟩fdp.exe`** |
| `Meeting-notes-from-the-board-of-directors<200B>-2026.docx` | `Meet…docx` | `⟨…×1⟩` | `Meeting-notes-…00B⟩-2026.docx` | **`Meeti…tors⟨U+200B⟩-2026.docx`** |
| 21,845 × U+200F | `⟨U+2…845⟩` | `⟨…×1⟩`¹ | whole | **whole: `⟨U+200F×21845⟩`** |

¹ The Python prototype counted signs there and not characters; the Rust one below says `⟨…×21845⟩`.

- **(b) alone is not enough.** `…00B⟩` is a broken number. It looks like a number, and is not one.
- **(c) alone is not enough.** `…⟨U+202E⟩…` is 77.1 px wide, in a room of 77.
- At 14 points (125 px beside, 299 below) the right-hand column is the same but for a letter or two. There (c) alone shows the bare `…⟨U+202E⟩…` and nothing of the name.
- **Where it gives way:** `invoice<200B>-march<202E>fdp<200F>.exe`, with three signs, does not fit at the first width. It becomes `i…⟨U+200B⟩⟨…×1⟩⟨U+200F⟩.…` (the Rust prototype, 198 units). One sign and the ending are lost there; the tool tip and a wider panel have them.
- The replica has a few pixels more beside the label than the app, where the first row reads "over....exe".

## The design

### The store says what may go; the realiser says what fits

```rust
// diogenes-store/src/value.rs: the fact's value. `CellValue` gets the borrowed twin.
pub enum StoredCellValue {
    // …
    /// A name in which something is hidden, to be shown as `spelled_text` has it. This is the name itself.
    SpelledOut(String),
}

// diogenes-store/src/spelled.rs
impl SpelledText<'_> {
    /// The form for the eye where there is no room for all of it. What is hidden is the last thing to go.
    /// `fits` is asked O(log n) times, and never of more than 512 characters. `None`: the whole fits.
    pub fn cut_to_fit(&self, fits: impl Fn(&str) -> bool) -> Option<SpelledCut>;
}

/// For a label and nothing else: it is no name and no spelled form, and is not copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpelledCut { pub shown: String, pub spares: SpelledCutSpares }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpelledCutSpares {
    /// Every sign for something hidden. Letters are missing.
    EverySign,
    /// The first and the last. Between them `⟨…×N⟩`: so many hidden characters are not shown.
    FirstAndLast { left_out: usize },
    /// None fits: `⟨…×N⟩` alone. Only in a panel dragged narrow, or a very large font.
    HowManyAlone { hidden: usize },
}
```

**The rule.** Each `Text` keeps at most *k* characters, half from its beginning and half from its end, with "…" between; *k* is the largest that fits. So short texts survive whole, above all the ending `fdp.exe`, and what stands *directly beside* the sign stays, which is where the hidden thing acts. An `OwnSign` counts as text: it can be seen in the name.

**The time.** The text given to `fits` is bounded by its length before it is measured. A Rust prototype with a stand-in for the font's measures, best of 50, 198 units of room:

| Name | Shown | Time |
|---|---|---|
| 21,845 × U+200F | whole | 0.2 µs |
| 32,000 letters, U+202E, 32,000 letters | `aaaa…aaaa⟨U+202E⟩bbbb…bbbb`, 9 measures | 4 µs |
| 16,383 × "a" and U+200F | `a⟨U+200F⟩⟨…×16381⟩⟨U+200F⟩`, 11 measures | 31 µs |

Taking the name apart comes before that, and is linear already (`0071`). It can be kept while the panel is dragged.

### The plan

```rust
// diogenes-plan/src/kde.rs
pub struct KdeFactPlan {
    pub fact: FactId,
    pub label: PlanLabel,
    /// How its value stands, if not as the part has it.
    pub value: Option<KdeFactValueLines>,
    /// `None`: beside its label.
    pub below_its_label: Option<KdeFactBelowItsLabel>,
}
pub enum KdeFactValueLines {
    OneLineCutInItsMiddle,
    /// One. What is cut comes from the letters, and the signs for what is hidden stay as long as they fit.
    OneLineSparingWhatIsHidden,
    AsManyAsItTakes,
}
/// Label and value each have the whole width, one under the other.
pub struct KdeFactBelowItsLabel { pub because: Because }   // kde.detail.spelled-name-below-its-label
```

The resolver sets both where `another_form_of` names a name, a test it has already (`is_a_form_of_one`, `resolve/window.rs`). `OneLineSparingWhatIsHidden` gets its own rule, `kde.detail.a-cut-spares-what-is-hidden`. Conformance: it may stand only on a fact whose value is `SpelledOut`. Both are plan data, so an app that disagrees changes a line.

### The realiser needs no new widget

It stays a `KSqueezedTextLabel`. In [its source](https://github.com/KDE/kwidgetsaddons/blob/master/src/ksqueezedtextlabel.cpp), `squeezeTextToLabel` runs at each resize, sets its cut text and *then* calls `setToolTip(fullText)`. Qt sends `ToolTipChange` at [every such call](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/kernel/qwidget.cpp#L11736). Our toolkit already filters that event on these labels (`page.rs`, `show_tool_tip_as_it_is`). There it puts our cut in with `QLabel::setText`. `fullText()`, the tool tip, "Copy Full Text" and our accessible name stay whole. `QGridLayout_AddWidget3`, for cells that span, is bound. This is read and not run.

## Two worked examples

**1. `quarterly-report-2026-final<U+202E>fdp.exe`, selected.**

| | What is seen |
|---|---|
| **KDE** | "Name:" cut in its middle as now. Below it "Name, spelled out:", and below that `quarter…6-final⟨U+202E⟩fdp.exe`. One sees an override, that the file is an `.exe`, and what the override turned round. Wider: whole |
| **GNOME** | as now: whole, in lines broken anywhere. `cut_to_fit` is not called |
| **Windows, macOS** | nothing is decided here. The fact is in their sheets and no front end shows it yet. Each finds its own layout in M8, and if its idiom is one line, the store's cut is there |

**2. A hostile entry: 16,383 × "a" and U+200F.**

| | What is seen |
|---|---|
| **KDE** | `a⟨U+200F⟩⟨…×16381⟩⟨U+200F⟩`. The panel gets no wider and no higher, and one knows that the name is an attack |
| **GNOME** | as now. Its slowness there has nothing to do with hidden characters (research file, section 6) and is not this motion's |
| **Windows, macOS** | the bound holds wherever the function is called |

## The six questions

1. (b) and (c), as sharpened.
2. Per fact in `KdeFactPlan`, set by `another_form_of`. The label keeps its words and its colon, and spans the width.
3. As above. It cannot be taken for the name: it stands under a label that says "spelled out", and `⟨` is always ours. **A "…" can still be the name's own**, as in every cut text in every KDE app; the tool tip settles it.
4. The "Name" row's rule does not change, but it has more room: 100 px in the replica where it had 77, and the legible `over�txt.exe` needs 81. GNOME does not change, nor does `fit_for_a_tooltip`. This value's own tool tip, which has no limit today, should get that one.
5. The keyboard needs no tool tip for the message any more, because it is on the panel. I ask for no Tab stop at a label.
6. A small package after M3.AR, with an amendment to `0071` (section 3's value type; amendment 2).

## Costs

- **A cut that no KDE app I know of has.** True, and I know of no KDE app with a spelled-out row either. The principle is KDE's own: middle elision exists because the ends matter more. Here we know exactly what matters more.
- **One fact is laid out unlike its neighbours.** It is also read unlike them: a string without blanks, looked at sign by sign. And the whole width is what KDE's own panels give a name: Dolphin's ([informationpanelcontent.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/panels/information/informationpanelcontent.cpp#L465)) and Ark's ([infopanel.ui](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/infopanel.ui#L37)). There it is a heading and not a labelled fact, so this is the same reason and not a precedent for the form.
- **A new value kind** in every `match` on `CellValue`. The compiler finds them, and each other realiser writes `to_string()`.
- **Copying is ours.** The label has no key handler of its own, and a `QLabel` copies what it shows: in the replica Ctrl+C on a cut text gave the cut text. So amendment 2's "whole … in what is copied" holds for the context menu, but probably not for Ctrl+C, today and for "Name" too. (Not tried in our app.) With this cut it matters more, so Copy on a selection that holds a cut should give the whole text. That needs a key filter and one more binding, `QClipboard::setText`. Selecting *part* of a text with two cuts can also give X11's primary selection a wrong piece, since the class looks for one "…".
- **Combining marks.** My prototype cuts between code points. The real one should not part a letter from its mark.

## Objections

**"Break it in lines, as Dolphin does" (d).** The strongest alternative, and easier than the motion says: Dolphin uses a `QTextEdit` with `WrapAtWordBoundaryOrAnywhere`, so no line breaks need computing. But it needs a text editor that is not in our binding, for one label. It answers "what is hidden?" with five lines of letters to search through. And the hostile name needs a cap, and a cap is a cut: without (c) it takes the signs out again. So (c) is needed either way. If the judge wants lines, this type carries over and only the number of lines changes.

**"It is rare; the tool tip has it" (a).** The row is *only* there in the rare case. An override in the middle, before a false ending, is the very case that deceives, and the one where the row fails.

**"Show the spelled form in 'Name'" (e).** `0071` section 3 rules two facts.

**"People will not understand `⟨…×16381⟩`."** They are reading `⟨U+200F×21845⟩` in the same place. It is the same grammar, and appears only where more signs are hidden than fit.

## Not checked

Our app with any of this; a real Plasma session; the `ToolTipChange` route; right-to-left names cut in this way; whether anybody notices. To falsify the core claim: build it, select the first example at the first width at 10 and at 14 points, and look for a whole `⟨U+202E⟩`.
