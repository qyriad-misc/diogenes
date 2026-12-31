# Motion 68, against: the list must not be empty, and the store must say what is there and not how it is spelled

The proposition leaves the owner's one named case, a row with no name, exactly as empty as it is today, and puts the answer in places that are hidden, absent from a narrow window, or out of a keyboard's reach. Its function returns a finished string, from which the words it promises to a screen reader cannot be made, and its table of characters says of ordinary names, every US-format macOS screenshot among them, that something is odd. I propose instead **"found, then spelled"**: a name that is *nothing but* unseen characters gets signs in the list; the store returns typed findings, from which the pane's spelled line and the spoken words are both made; and a character is a finding only where it hides something.

## What the proposition gets right

I keep all of this:

- a name of which any part is seen stays as it is in the list;
- a spelled form on hover and in the pane, which is the owner's sketch (`0019` D20);
- `None` for a name that hides nothing; Unicode's properties as the *starting* set, with U+2800 added by hand; search unchanged; the true name in the snapshot, and what is copied is the name;
- a spelled form is the only thing that can show an initial U+FEFF on KDE, since Qt drops the character (`names-that-cannot-be-seen.md` section 2, read there from Qt's source).

## Where it goes wrong

### 1. The empty row stays empty

The owner was asked "Should a name that is only blanks be made visible?" and said "**Definitely** in some way. **Possibly** display as-is in the main contents list". D20 records that visibility is settled and that the form "is the owner's sketch and not their ruling". The proposition holds to the "possibly" at the expense of the "definitely".

**Failure, Windows and macOS.** Somebody opens an archive with a file called `"   "`.

- On Windows the plan has the details pane as `shown_at_first: false` *and* `shown_when: FrameAtLeast { epx: 800 }` (`plans/windows/outline.txt`, line 112). In a narrower window the plan shows no pane to look in. What remains is a tool tip, which the motion itself calls "out of reach for the keyboard and for touch".
- On macOS the inspector is `shown_at_first: false` too (`plans/macos/outline.txt`, line 150).

So a person who uses the keyboard sees a row with a size and a date and no name, and nothing tells them that a pane elsewhere would explain it. A spelled form that has to be sought helps only somebody who already suspects.

**Our own list already does otherwise.** `legible_text("\n\n\n")` is `⏎⏎⏎`, by `0020` item 6. A name of three line feeds is visible in the list and a name of three blanks is not. The GNOME review saw this and said so: "A name of blanks could show them as the line break shows as '⏎'" (`m3-gnome-looked-at.md`, "Questions").

The objection to (c), that a sign can be taken for the name, is strong where there *is* a name to spoil. Here there is none. A file really called `␣␣␣` would look the same in the list, which I concede; the pane tells the two apart, since only the blanks get a second line.

### 2. `Option<String>` cannot be spoken

The proposition says "one function in the store" that gives `“report.pdf␣”`, and also that "a screen reader hears the spelled form **in words**". Those are two outputs. A realiser that holds only the string must parse the signs out again, or hand `␣` and `⟨U+200B⟩` to the screen reader and hope. Nobody has checked what Orca, VoiceOver or Narrator make of either (the motion, "Not checked").

The motion lists "messages in four plans for each kind, with numbers" as a cost of (d) alone. The proposition's "in words" needs such messages too, and does not say so.

**Failure, GNOME with Orca.** The row's accessible label is `legible_text(name)` (`diogenes-realise-gnome/src/collection/columns.rs:189`): three blanks. The proposition adds a description and rules that "the name stays the name", so the row's name is still nothing that can be spoken. That description is moreover *already taken*: the next line of the code sets it to the sentence about a row in doubt, or to `""`. A hostile archive can easily have a row that is both. The proposition does not say what then happens; typed findings can be joined to the other sentence.

### 3. The table calls correct names odd

"`None` for nearly every name" is the proposition's own test. I ran its table as written against the property files of Unicode 18.0.0 (a throwaway script; joiners and variation selectors were all given the benefit of the doubt):

| Name | The proposition's spelled form | Is anything hidden? |
|---|---|---|
| `Screenshot 2026-12-31 at 3.04.05<U+202F>PM.png` | `“Screenshot 2026-12-31 at 3.04.05⟨U+202F⟩PM.png”` | No. One sees a gap, and there is one |
| `報告書<U+3000>最終.pdf` | `“報告書⟨U+3000⟩最終.pdf”` | No. The ordinary wide space of Japanese |
| `تقرير<U+200F>.pdf` | `“تقرير⟨U+200F⟩.pdf”` | No. This name is in `legible_text`'s own test as one to leave alone |
| the flag of England, `.png` | `“🏴⟨U+E0067⟩⟨U+E0062⟩⟨U+E0065⟩⟨U+E006E⟩⟨U+E0067⟩⟨U+E007F⟩.png”` | No. It is [a standard emoji](https://www.unicode.org/Public/emoji/latest/emoji-sequences.txt) |

**Failure, all four platforms.** macOS writes U+202F between the time and AM/PM in the names of its screenshots ([WordPress #62995](https://core.trac.wordpress.org/ticket/62995), reported on macOS 15; [a second account with the bytes](https://leighm.cc/posts/macos-screenshot-filenames-narrow-no-break-space/)). Zip a folder of them on a Mac with a 12-hour clock and open it in Diogenes on KDE: *every* row has a tool tip and a second line with a code point in it. A sign on everything is read by nobody, and the one name with a U+200B in it is lost among them.

The cause is that the rule asks *what a character is* and not *whether it hides something here*. The exemption covers only "a joiner or variation selector", though the motion itself says that direction marks are ordinary in Arabic and Hebrew. [UTS #55](https://www.unicode.org/reports/tr55/) 4.2 warns of this: some of these characters "can be expected to occur frequently, or are part of the orthography of some languages".

### 4. Numbers where Unicode has short names

UTS #55 4.2.2 says, of the explicit directional characters, that "the code point number is not a very readable representation" and recommends abbreviations. The reason holds for the others, and Unicode publishes formal abbreviations for the common ones: `ZWSP`, `NBSP`, `NNBSP`, `SHY`, `WJ`, `LRM`, `RLM`, `BOM` ([NameAliases.txt](https://www.unicode.org/Public/18.0.0/ucd/NameAliases.txt), type `abbreviation`). They need not be invented.

### 5. The clause about form D is not in the function

"Spelled only if another in the same folder would look the same" cannot be answered by a function of one name. It needs an index of each folder by normal form, and in a listing that is still being read, a row's spelled form would appear when its twin arrives. The filter meanwhile treats the two forms as one on purpose (`0035` section 4). UTS #55 4.3 says of confusables that they are "global" and "cannot directly be addressed by fixing the display". This belongs in a check of the archive, if anywhere, and not in how a name is shown.

## The alternative: found, then spelled

### In the store

```rust
// diogenes-store/src/unseen.rs

/// A stretch of one character in a name that a person looking at the name would miss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnseenRun {
    pub character: char,
    pub count: NonZeroUsize,
    pub place: UnseenPlace,
    /// Where it begins in the true name, in bytes.
    pub at: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnseenPlace {
    /// The name is nothing else. This is the case in which `legible_text` puts signs.
    WholeName,
    Start,
    Inside,
    End,
}

/// Empty, and without an allocation, for a name that hides nothing.
pub fn unseen_in(name: &str) -> Vec<UnseenRun>;

/// `“report.pdf␣”`, `“zero⟨ZWSP⟩width”`. For the eye. The quotation marks are the plan's.
/// A `␣`, `⟨`, `⏎` or `�` that is itself in the name is given by its number, so that a sign
/// in a spelled form is always a sign.
/// (`QuotationMarks` is new: the opening and the closing mark.)
pub fn spelled(name: &str, runs: &[UnseenRun], quotes: &QuotationMarks) -> String;
```

Each plan has one group of messages, and the realiser fills them from the runs:

```rust
pub struct UnseenWordsPlan {
    pub only: PlanLabel,    // "Name is only {count} × {character}"
    pub starts: PlanLabel,  // "Starts with {count} × {character}"
    pub inside: PlanLabel,  // "Contains {count} × {character}"
    pub ends: PlanLabel,    // "Ends with {count} × {character}"
    pub space: PlanLabel,   // "space"; any other is its Unicode abbreviation, or its number
}
```

### Which characters: hiding, not membership

| Character | A finding when |
|---|---|
| `White_Space`, U+2800 | at an end, beside another unseen character, or the whole name. **A single one between things that are seen is not**: a gap is seen |
| joiner, variation selector | it follows nothing that is seen |
| U+200E, U+200F, U+061C | the name has no right-to-left letter |
| tag characters U+E0020–E007F | they do not follow U+1F3F4, the flag that carries them |
| every other `Default_Ignorable_Code_Point`, and every control character | always |

Whatever it is, it is a finding if the *whole* name is unseen. In the same script, all four names of section 3 come out with no finding, and `"   "`, `"report.pdf "`, three U+3000, `zero<U+200B>width`, `<U+FEFF>first`, two blanks together and `a<U+200F>.txt` each with the right ones. The rows for joiners and marks are deliberately simple: they err towards silence about scripts that need these characters.

### Where

| | The name is only unseen characters | Part of it is unseen |
|---|---|---|
| The list | signs, by `legible_text`: `␣` for `White_Space` and U+2800, `�` for the rest | as today |
| Questions, reports, titles | the same, since they all call `legible_text` | as today |
| Pane and inspector, second line; tool tip | the spelled form | the spelled form |
| Accessible **name** | the words: "Name is only 3 × space" | the name |
| Accessible **description** | as today | the words, joined to the sentence on doubt if there is one |

On GNOME the tool tip of a cut name gains the spelled form as its second line, so there is one tool tip and not two.

Normal forms get nothing. `legible_text`'s sentence "two names that differ must not look the same" is **taken back** and replaced by what is true: a name is never shown as nothing.

### What it costs, and what it changes

- `0020` item 6 says "everything else as itself". This needs an amendment for a text that is wholly unseen, and the test that holds `" "` unchanged changes with it. All four realisers get the list's signs from that one edit, because every surface already calls the function.
- The findings need two property tables, as the proposition does, a short table of abbreviations, and a test for right-to-left letters.
- Five messages per plan. The proposition owes such words as well.

## The same archive, both ways

| | Proposition | Alternative |
|---|---|---|
| `"   "`, Windows, window under 800 epx, keyboard only | an empty row, until the window is widened and the pane turned on | `␣␣␣` in the row |
| `"   "`, GNOME, Orca | an accessible name of three blanks; the words come only as a description | the name is said in words |
| A zip of 200 Mac screenshots, KDE | 200 spelled forms | none |
| `report.pdf` and `report.pdf `, pane open | told apart | told apart, in the same way |

## What I concede against my own side

- `report.pdf` and `report.pdf ` still look alike **in the list**, as they do under the proposition. Signs there would alter a name that can be read, against the owner's sketch, so I leave it.
- `a b` and `a<U+00A0>b` are told apart by the proposition and not by mine. I accept that loss: the price of closing it is every screenshot in the table above.
- That `␣` and `⟨⟩` are in each platform's fonts is unchecked, for both sides. So is what the screen readers say; my design gives them ordinary words, so that less depends on it.

## What to rule

1. (b) for the pane and the tool tip, and signs in the list for a name that is nothing but unseen characters.
2. The store returns `UnseenRun`s; the spelled form and the spoken words are both made from them.
3. A character is a finding by whether it hides something where it stands, by the table above.
4. `␣` for the space, Unicode's abbreviation for others, the number where there is none.
5. Nothing for normal forms, and the sentence in `legible.rs` is corrected.
