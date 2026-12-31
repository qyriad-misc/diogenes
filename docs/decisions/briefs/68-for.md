# Brief for motion 68: the list shows the name, and the place that tells of one thing spells it

**Position.** The list goes on showing a name as `legible_text` makes it, and wherever one thing is told of (the pane's facts, the tool tip, what a screen reader hears of the row) a name that hides something is followed by its spelled form: `“report.pdf␣”`.
One pure function in the store decides both whether and how, by Unicode's properties and by whether an invisible character is doing its work there, and it gives nothing for nearly every name.
Normal forms are left out: the question they raise is about two names, and this function answers for one.

This is option (b), and it is what the owner sketched: "display as-is in the main contents list, but hover text or inspector windows show an escaped version". They added "or something", so it does not bind. It is still the only option of the four that does what the sentence says.

## What I changed in the strawman

| Strawman | Here | Why |
|---|---|---|
| "A name in form D is spelled only if another in the same folder would look the same" | **Struck** | It needs a name's neighbours, so the answer for one name would change when a sibling arrives. `é` in form D hides nothing: one sees an é. UTS #55 lists the normal form as an option independent of the other two |
| "Does what it is for" | Written out as five tests (below) | The motion rightly calls it "a rule of its own" |
| A line under the name, to be built in each realiser | **A fact**, `name-spelled`, after `name` in the sheet | A fact without a value is not shown, which both built realisers do already |
| The name stays the name for a screen reader | The same, **except** if nothing in it can be seen: then the words are the accessible name | A row named by three blanks has no name to say |
| A sign that is in the name itself: open | `␣` and `⟨` in a name that is spelled are given by number | Then a spelled form can be read back to exactly one name |
| Silent on `⏎` and `�` | A name with a control character or override is spelled too | `0020` made them one sign each. This is where one learns which |
| Silent on U+3000 | Treated as a space: silent alone between two characters | It is an ordinary space in Japanese text, and its width can be seen |

One correction to the motion: GNOME's pane is hidden at first too (`shown_at_first: false`, `plans/gnome/plan.rs:1671`), not only those of macOS and Windows. Only KDE's is there from the start.

## The design

```rust
// crates/diogenes-store/src/legible.rs (compiled and run as a prototype, not in the repository)

/// A name that hides something, taken apart. `Display` gives the form for the eye; a realiser makes the
/// one for the ear from the parts, with the words of its plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpelledText<'a> { parts: Vec<SpelledPart<'a>> }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpelledPart<'a> {
    /// Shows what it is.
    Text(&'a str),
    /// U+0020, so many of them. `␣` each.
    Spaces(usize),
    /// Anything else that cannot be seen, or one of our own signs. `⟨U+200B⟩`.
    ByNumber(char),
}

/// `None`: the name shows what it is. That is nearly every name.
pub fn spelled_text(name: &str) -> Option<SpelledText<'_>>;
```

**What cannot be seen:** `White_Space` (`char::is_whitespace`), control characters (`char::is_control`), `Default_Ignorable_Code_Point` (one table of 17 ranges from the [character database](https://www.unicode.org/Public/18.0.0/ucd/DerivedCoreProperties.txt); std has no function for it), and U+2800, which is in neither property. No new crate.

**When it is at work, and so not spelled:**

| Character | At work if |
|---|---|
| U+0020, U+3000 | it stands alone between two characters that can be seen |
| U+200C, U+200D (joiners) | the character before it, variation selectors skipped, is visible and at or above U+0590. Below that are Latin, Greek and Cyrillic, which do not join |
| variation selectors | it follows a visible character that is no ASCII letter |
| U+200E, U+200F, U+061C (direction marks) | the name has a right-to-left letter |
| tag characters U+E0020–E007F | they follow U+1F3F4, as in England's flag |

If one character in a name is not at work, the whole name is spelled, and those at work stay themselves in it.
UTS #55 asks for this: where a joiner or selector has its expected effect, "it is preferable to not indicate the presence of the invisible character at all" ([4.2.1](https://www.unicode.org/reports/tr55/)).

**Where it goes**

```rust
// apps/archiver/definition: one fact after `name` in the sheet, titled "Name, Spelled Out"
fact(FACT_NAME_SPELLED, PHRASE_NAME_SPELLED, CellValueType::Text),

// apps/archiver/core/src/facts.rs, fact_of_entry: absent for nearly every entry
FACT_NAME_SPELLED => spelled_text(name).map(|spelled| StoredCellValue::Text(format!("“{spelled}”"))),

// diogenes-plan, once per platform, beside `row_in_doubt`
pub struct GnomeSpelledNamePlan {
    pub tooltip: PlanMessage,  // “{spelled}”
    pub spoken: PlanMessage,   // Spelled out: {parts}
    pub spaces: PlanMessage,   // {count} space / {count} spaces
    pub by_number: PlanMessage,// character {number}
    pub because: Because,
}
```

The quotation marks in the fact are fixed in this sketch. If a language needs its own, the fact becomes a message with a slot, like the other said values of that file.

- **Pane:** the row of the name keeps the name, and what is copied from it is as today. The spelling is a row of its own.
- **Tool tip:** a line of its own, after the whole name if that is cut, and after the sentence of a row in doubt. On GNOME it must be asked for on the *cell*: since `0050` the label is only as wide as its text, and three blanks are a few pixels to aim at.
- **Screen reader:** the row's description gains "Spelled out: report.pdf, 1 space", after the sentence about a doubt.

## I ran the rule

`litigation/68for/spell.rs` in the session's scratch directory, rustc, release:

- **The research file's odd names** come out as `␣␣␣`, `trailing␣`, `line⟨U+000A⟩break`, `zero⟨U+200B⟩width`, `over⟨U+202E⟩txt.exe`, `⟨U+3164⟩`, `⟨U+2800⟩`, `⟨U+FEFF⟩first`. The `café` pair is not spelled, on purpose.
- **18 correct names stay unspelled:** Persian with U+200C, Sinhala with U+200D, Arabic and Hebrew with marks, Japanese with U+3000 and with a variation selector, joined emoji, a keycap, England's flag, `é` in both forms, plain names.
- **It can be read back.** Every name of one to six characters over an alphabet of twelve awkward ones (`␣`, `⟨`, U+200B and U+202E among them): 3,257,436 names, 3,054,958 spelled, and each spelling decodes to its name. So two different names that are both spelled are never spelled alike.
- **Cost:** 0.1 s for a million names, about 100 ns each. It is asked of one row at a time.

In GNOME's fonts, under `tools/headless-run`, a replica of the pane in Python (not our app) shows `␣` and `⟨⟩` plainly at the size of the value.

## Worked example 1: `report.pdf` and `report.pdf ` side by side

The list has two rows that look alike, on all four, as in every program that was run. Somebody wonders, and looks at one.

| | Pointer over the row | Pane | Heard on the row |
|---|---|---|---|
| **GNOME** | tool tip `“report.pdf␣”` | a row "Name, Spelled Out" under "Name", if the utility pane is open | the name, then the description |
| **KDE** | the same, from `ToolTipRole`, on a row that has none today | the same row in the information panel, **there from the start** | the same, from `AccessibleDescriptionRole` |
| **macOS** | the cell's [`toolTip`](https://developer.apple.com/documentation/appkit/nsview/tooltip) | in the inspector | in the cell's accessibility label, after the name, where the plan has the sentence of a row in doubt |
| **Windows** | the row's info tip (`LVN_GETINFOTIP`), where the plan has the sentence of a row in doubt | in the details pane | told to UI Automation, as that sentence is |

The other row, `report.pdf`, has no spelling anywhere, which is an answer as well.
On Windows this matters at extraction too: the two are one name on the disk there, since Windows drops an ASCII space at a name's end ([Microsoft](https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/file-folder-name-whitespace-characters)). The question that follows quotes the two names; this is where one sees how they differ.

macOS and Windows have no working realiser, so their columns are what a plan would say and not what was seen.

## Worked example 2: three blanks, and a name that lies

**Three blanks.** The list has an icon, no name, "6 B" and a date, as the owner has it.
- *KDE:* one click, and the panel says "Name, Spelled Out: “␣␣␣”". Ark's panel has an empty space there.
- *GNOME, macOS, Windows:* hovering says `“␣␣␣”`; so does the pane once it is opened, by its command and so from the keyboard.
- *A screen reader, on all four,* hears "3 spaces" as the row's **name**. That is no change to the file's name. An accessible name is the label that a person finds the row by, and blanks give none.

**`right-to-left-<U+202E>txt.exe`.** The list says `right-to-left-�txt.exe`, by `0020`. That says that something is odd, and not what. The spelled form says `⟨U+202E⟩`, which can be looked up.

**On KDE only a spelling can work for U+FEFF.** Qt drops one at the start of a string (research, section 2), so any answer that leaves the character in the text shows nothing. `⟨U+FEFF⟩first` arrives whole.

## Why this and not the others

- **(a), quotation marks alone,** answers "is something there" and not "what". Three blanks and three U+3000 read alike, and `zero<U+200B>width` gets no marks at all. It is no "escaped version".
- **(c), the sign in the list,** puts a character into a name that the name has not got, at the one place where names are read as names. `a␣` in the list could be either. `0020` accepted that price for characters that *deceive*; a blank at the end deceives nobody about what a file is. And it goes against what the owner said of the list.
- **(d), a mark and words,** spends the warning of `0024` on a slip of the keyboard. That sign means "the archive says two things about this". If it also means "a space", it means neither.

The project's own rule fits: "do not collapse channels that carry meaning". The name is one channel, and what it is made of is another. (b) alone keeps both.

## The costs

1. **It has to be looked for.** On three platforms the pane is hidden at first, and the tool tip needs a pointer. Somebody who never wonders is never told. I accept that: the empty row or the doubled name is itself what makes one wonder, and D20 asks for an answer there and not for an alarm.
2. **Four messages in each of four plans,** one fact, one table, five tests of "at work".
3. **Some ordinary names are spelled.** Recent macOS puts U+202F before "PM" in the names of screenshots, by users' reports ([WordPress #62995](https://core.trac.wordpress.org/ticket/62995)). Such a name gets a second line and a tool tip. It is right that it does: that report is of uploads that broke on a character nobody could see. But a folder of screenshots has it on every row, and a screen reader says it on each.
4. **What is at work is not told.** `می‌خواهم` with and without a joiner, or a stray joiner after a right-to-left letter, are not spelled. The rule errs towards silence, since the other error calls correct names odd.
5. **Look-alike letters and normal forms stay as they are.** So `legible_text`'s sentence "two names that differ must not look the same" is **not made true, and must be taken back**: "that something odd is in a name is worth seeing; what it is, says `spelled_text`. Two names can still look alike: other scripts' letters, normal forms, joiners at work."

## Objections

**"UTS #55 calls numbers not very readable."** It says so in 4.2.2 of the nine *explicit directional* characters, for signs inside running code, and recommends their abbreviations. I depart from it on purpose. This is one line, read once, by somebody who wants to know what the thing is. `RLO` means nothing to whoever does not know U+202E either, most characters here have no abbreviation in that text, and a number can be searched for, needs no translation, and is one kind of sign to learn.

**"UTS #55 wants the character's effect retained."** Yes, because in an editor the marked text is the only text. Here the name stands above, unspelled. In the spelling the effect must *go*: it is what hides the extension.

**"A blank-only name should show in the list; it is the one case the owner was asked about."** The strongest objection, since that row has no name at all. But they were asked just that, and sketched the list as it is. The exception would also make `␣␣␣` in a list ambiguous with a file called `␣␣␣`. If the owner looks at it and wants more, the function is there and one `if` adds it; taking a sign out of the list again is harder.

**"Your tests for joiners are home-made."** They are simpler than Unicode's rules for identifiers, which need tables of joining types. A mistake costs one superfluous or one missing line in a pane, never a changed name, a refused file or a warning. That does not pay for more tables.

**"Say it in the reports and questions too."** No. They name a thing so that one can find it, and must call it what the list calls it. "Replace “   ”?" shows its blanks by its quotation marks already.

## Answers to the motion's nine questions

1. (b), with no exception in the list. 2. By property, plus U+2800; a single space inside a name never, two together and U+00A0 always. 3. `␣` and `⟨U+…⟩`, the same on all platforms; signs in the name by number. 4. Pane and tool tip; no Properties for an entry on this account. 5. The description, and the name only if nothing in it can be seen. 6. Nothing. 7. No. 8. Taken back. 9. No search for it now.

## Not checked

- What Orca, VoiceOver and Narrator say of any of this, and how they read `U+200B`.
- Whether the info tip of a list view on Windows can be had from the keyboard. I assume that it cannot.
- The signs in the fonts of KDE, macOS and Windows.
- Our own app: the pane was a replica, and no tool tip was hovered over.
