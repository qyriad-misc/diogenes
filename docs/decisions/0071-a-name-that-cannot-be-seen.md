# Decision 0071: The list shows a name as it is, and the pane, the tool tip and the screen reader spell out what is hidden in it

## Status

Decided 2026-12-31; litigated (motion 68; briefs `briefs/68-for.md`, `briefs/68-against.md`). A synthesis, nearer to the brief for.
From the brief for: the list stays, the spelling is a fact, it is made of parts, numbers and not abbreviations, no neighbours. From the brief against: a character counts only where it hides something, runs with a count, the two sentences of a description are joined. The judge's: which gaps are ordinary, word breaks in Thai, Lao, Burmese and Khmer, no quotation marks, and a limit on cost.
Fills in `0019` D20. Leaves `0020` item 6 as it is, and corrects one sentence in `legible.rs`. Built on 2027-01-01 (M3.AO), with the amendments at the end.

| The motion asks | Ruling |
|---|---|
| 1. (a) to (d) | (b), with no exception in the list for a name of blanks |
| 2. Which characters | by property, plus U+2800, and only where one hides something: section 2 |
| 3. Signs | `␣` for U+0020, `⟨U+200B⟩` for all others, the same on all platforms. `␣` and `⟨` of the name's own are given by number |
| 4. Where | a row of its own in the pane, and the tool tip. No Properties for an entry on this account |
| 5. Screen reader | the row's description; its *name* only if nothing in the name can be seen |
| 6. Normal forms | nothing |
| 7. Questions, reports, errors, titles | as today: `legible_text` |
| 8. "Two names that differ must not look the same" | taken back |
| 9. Search | nothing |

## Decision

### 1. The function

```rust
// crates/diogenes-store/src/spelled.rs, exported beside `legible_text`

/// A name in which something is hidden, taken apart. `Display` is the form for the eye. The one for the ear is
/// made from the parts, with the words of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpelledText<'a> { parts: Vec<SpelledPart<'a>> }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpelledPart<'a> {
    /// Shows what it is. What is at work in it (section 2) is still in it.
    Text(&'a str),
    /// One character that cannot be seen, so many times in a row.
    Unseen { character: char, count: NonZeroUsize },
    /// `␣` or `⟨`, which the name has itself. Given by number, so that a sign in a spelled form is always a sign.
    OwnSign(char),
}

impl<'a> SpelledText<'a> {
    pub fn parts(&self) -> &[SpelledPart<'a>];
    /// Every part is `Unseen`: the row shows no name at all.
    pub fn nothing_is_seen(&self) -> bool;
}

/// `None`: nothing is hidden. That is nearly every name.
pub fn spelled_text(name: &str) -> Option<SpelledText<'_>>;
```

`Display`:

| Part | Form |
|---|---|
| `Text` | itself |
| `Unseen`, U+0020 | `␣`, once for each |
| `Unseen`, any other | `⟨U+200B⟩`; several in a row `⟨U+200B×3⟩`. At least four digits, capitals |
| `OwnSign` | `⟨U+2423⟩`, `⟨U+27E8⟩` |

There are no quotation marks: the signs show where the name ends, and a fixed pair would be English.
It takes the true name, never the output of `legible_text`.

**It takes time linear in the name's length,** whatever is in it. A name can have 65,535 bytes and the caller is the UI thread. So whether the name has a right-to-left letter is found once, and what stands before and after is carried along and not searched for again. A test holds this with 21,845 × U+200F.

### 2. When a character is hidden

**It cannot be seen** if it is `White_Space` (`char::is_whitespace`), a control character (`char::is_control`), `Default_Ignorable_Code_Point` (one table of 17 ranges, with the version of the character database in its comment), or U+2800.

**It is then hidden, unless it is at work:**

| Character | At work if |
|---|---|
| the ordinary gaps U+0020, U+00A0, U+202F, U+3000 | one alone stands between two characters that can be seen. Neighbours that are at work by the rows below are skipped |
| U+200C, U+200D, U+180E | the nearest character before it that is no variation selector can be seen and is at or above U+0590 (below are Latin, Greek, Cyrillic, Armenian, which do not join) |
| variation selectors: U+180B–180D, 180F, FE00–FE0F, E0100–E01EF | the character just before can be seen and is no ASCII letter |
| U+200E, U+200F, U+061C | the name has a right-to-left letter (alphabetic, in 0590–08FF, FB1D–FDFF, FE70–FEFC, 10800–10FFF, 1E800–1EFFF) |
| U+200B | the characters on both sides are Thai or Lao (0E00–0EFF), Burmese (1000–109F) or Khmer (1780–17FF), which put it between words |
| tag characters U+E0020–E007F | they follow U+1F3F4 directly or through other tag characters: the flags of England, Scotland, Wales |

Everything else that cannot be seen is always hidden: the other spaces (U+200A is hardly a gap), U+00AD, U+2060, U+FEFF, the fillers, all control characters and overrides.
One hidden character makes `spelled_text` give `Some`. Those at work stay in `Text`.

These cases are the tests:

| Name | Spelled |
|---|---|
| three blanks | `␣␣␣` |
| `report.pdf ` | `report.pdf␣` |
| `two  blanks` | `two␣␣blanks` |
| three U+3000 | `⟨U+3000×3⟩` |
| `line<LF>break` | `line⟨U+000A⟩break` |
| `over<U+202E>txt.exe` | `over⟨U+202E⟩txt.exe` |
| `<U+FEFF>first`, `zero<U+200B>width`, `Up<U+200C>date`, `mark<U+200F>` | each by number |
| `a ␣ ` | `a ⟨U+2423⟩␣` |
| `a b.txt`; `a<U+00A0>b`; a macOS screenshot with U+202F; `報告書<U+3000>最終.pdf`; `é` in both forms; joined emoji, a keycap, England's flag; Persian with U+200C; Sinhala with U+200D; Arabic and Hebrew with marks; Thai and Khmer with U+200B; `␣␣␣`; `bad-�.txt` | `None` |

Another test decodes every spelled form of short names over an alphabet of awkward characters back to its name.

### 3. The pane: a fact

- `FACT_NAME_SPELLED = FactId("name-spelled")` and `PHRASE_NAME_SPELLED`, "Name, Spelled Out" / "Name, spelled out", in `SHEET_DETAILS` directly after `FACT_NAME`. Not in `SHEET_ARCHIVE`, which has no name.
- `apps/archiver/core/src/facts.rs`: `spelled_text(name).map(|spelled| StoredCellValue::Text(spelled.to_string()))`, for an entry and, from its file name, for the archive. Absent otherwise, and an absent fact has no row.
- The row "Name" keeps the name as today, and what is copied from it is as today.
- No realiser needs code for it. The four plans are generated again.

### 4. The tool tip and the screen reader: the plan and the realisers

One struct in `diogenes-plan` for each platform, `GnomeSpelledNamePlan`, `KdeSpelledNamePlan`, `MacosSpelledNamePlan`, `WindowsSpelledNamePlan`, in a field `spelled_name` beside `row_in_doubt`:

```rust
pub struct GnomeSpelledNamePlan {
    /// "Spelled out: {parts}"
    pub spoken: PlanLabel,
    /// "1 space"
    pub one_space: PlanLabel,
    /// "{count} spaces"
    pub several_spaces: PlanLabel,
    /// "character {number}": U+200B
    pub one_character: PlanLabel,
    /// "{count} times character {number}"
    pub several_characters: PlanLabel,
    pub because: Because,
}
```

`{parts}` is the parts in order with ", " between them, `Text` as itself and `OwnSign` as `one_character`: "Spelled out: report.pdf, 1 space".

**Only the column that names the row** has any of this. A realiser asks when a row is bound or a role is read, never for the whole list. The snapshot does not have it.

- **Tool tip:** lines, each only if it applies: the whole name if it is cut (where the platform does that today); the sentence of a row in doubt (where that is the row's tool tip and not the sign's); the spelled form by `Display`.
- **Accessible description:** the sentence of a row in doubt, then `spoken`. Between them is a space if the sentence's plan shows its final full stop, and ". " if not (`shows_final_full_stop`).
- **Accessible name:** as today, except if `nothing_is_seen()`. Then it is the parts alone, "3 spaces", and `spoken` is left out of the description.

| | Tool tip | Accessible name and description |
|---|---|---|
| **GNOME** | `query-tooltip` moves from the label to the cell (`GnomeCollectionCell`), since a label of three blanks is a few pixels wide. The sign of a row in doubt keeps its own, and GTK asks it first | the row, in `row_factory` |
| **KDE** | `ToolTipRole` of the cell with the icon | `AccessibleTextRole`, only if `nothing_is_seen()`; `AccessibleDescriptionRole` |
| **macOS** | the cell's `toolTip` | the cell's accessibility label, where the plan has the sentence on doubt |
| **Windows** | `LVN_GETINFOTIP`, item 0 | UI Automation, where the plan has the sentence on doubt |

### 5. `legible_text`

Its behaviour and its tests stay. In its documentation, "The sign is there and not nothing: … must not look the same." becomes:

> The sign is there and not nothing: that something odd is in a name is worth seeing. What it is, `spelled_text` says. Two names that differ can still look the same here: by a blank at the end, by the two forms of "é", by letters of another script.

### 6. How it is seen to be done

GNOME and KDE, with the research file's archive of 19 names: the pane for three blanks, `report.pdf `, U+FEFF first and U+202E; the tool tip with a real pointer; the accessibility tree for three blanks, for `report.pdf `, and for a row that is also in doubt. The screenshots go beside those of M3. If `␣` or `⟨⟩` is a box or too small in KDE's font, that comes back here.

## Why

**The list.** The owner was asked about a name of blanks and nothing else, and sketched the list as it is. The brief against is right that this is a "possibly". But a departure from the only sketch we have needs a stronger reason than there is: `␣␣␣` in the list is what a file called `␣␣␣` looks like, and the row still has an icon, a size and a date. Adding a sign later is one condition; taking one away again is a change that people see.

**Hiding, and not membership.** A fact on every row tells nothing. Screenshots of a Mac with a 12-hour clock have U+202F each, and a screen reader would say so 200 times. The brief for accepted that price, and it is too high: one sees a gap there, and there is one. The same holds for U+00A0, which French text puts before a colon. It does not hold for every `White_Space`, as the brief against had it: a hair space looks like none.
Latin letters do not join, so U+200C in `Up<U+200C>date` hides. The brief against would have been silent there; UTS #55 has it as an example of what to show.

**Parts, and not a string.** `␣` is for the eye. Nobody knows what Orca makes of it, so it gets words, and those cannot be had from a finished string. Parts say more than four sentences on "starts", "contains", "ends": the order says where, and only one list has to be right.

**Numbers.** UTS #55 calls them "not a very readable representation" where it speaks of the nine explicit directional characters in running code, and recommends abbreviations for those. Here it is one line that somebody reads who wants to know what the thing is. U+3000, U+3164 and U+2800 have no abbreviation, so there would be two systems and one more table, and a number can be looked up.

**A fact, and not a line that each realiser draws.** The definition says what is known of a thing. Both built realisers hide an absent fact, so the pane costs no platform code.

## What was checked

- **Unicode 18.0.0**, [DerivedCoreProperties](https://www.unicode.org/Public/18.0.0/ucd/DerivedCoreProperties.txt), [PropList](https://www.unicode.org/Public/18.0.0/ucd/PropList.txt), [NameAliases](https://www.unicode.org/Public/18.0.0/ucd/NameAliases.txt): the table of 17 ranges equals `Default_Ignorable_Code_Point` exactly (4,174 code points, compared by script). U+2800 is in neither set. U+3000, U+3164 and U+2800 have no abbreviation.
- **[UTS #55](https://www.unicode.org/reports/tr55/) 4.2–4.3:** both briefs quote it rightly. The sentence on numbers is in 4.2.2, on the explicit directional characters; the motion makes it general. But 4.2 also prefers "⋅ for space, rather than [U+0020]", which is why the space has a sign.
- **U+200B is ordinary in some scripts:** "intended to be used in languages that have no visible word spacing …, such as Thai, Myanmar, Khmer" ([core specification, chapter 23](https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-23/)). Neither brief had this. Lao is added by its likeness and not from that sentence.
- **Run:** the rule of section 2 as a throwaway program (`litigation/68judge/spell2.rs`, rustc, release). Hidden names come out as in section 2, and 24 ordinary names are left alone. All 3,257,436 names of one to six characters over twelve awkward ones: 3,054,958 are spelled and each decodes to its name. A million ordinary names take 0.42 s.
- **Run: the cost of a hostile name.** The judge's first version, built as the brief for has it, needed 17.9 s for one name of 21,845 × U+200F, and the brief's own prototype 0.76 s. In one pass it is 1.4 ms. Hence the limit in section 1.
- **macOS' screenshots** have U+202F before AM/PM: [WordPress #62995](https://core.trac.wordpress.org/ticket/62995), and [an account with the bytes](https://leighm.cc/posts/macos-screenshot-filenames-narrow-no-break-space/). Users' reports and not Apple's.
- **GTK** asks the innermost widget for a tool tip and goes to its parent if that has none (`gtk_tooltip_run_requery`, [gtktooltip.c](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtktooltip.c), read at 4.20.0). So the sign keeps its own, and the cell answers for the rest.
- **Windows:** the info tip is asked for only for subitem 0 ([LVN_GETINFOTIP](https://learn.microsoft.com/windows/win32/controls/lvn-getinfotip)). That page speaks of "a large icon view", so whether it comes in the details view has to be seen.
- **Our code:** the accessible name on GNOME is `legible_text(name)`, and the description is taken by the sentence on doubt. KDE has a tool tip only for a row in doubt. An absent fact is hidden by both. The pane is hidden at first on GNOME, macOS and Windows, and on Windows not there below 800 epx.

**Claims found wrong**

- *The brief against:* that a spelled form "cannot be spoken" and that U+3000, Arabic marks and England's flag would be called odd holds for the motion's strawman. The brief for had repaired each; of the four names only the screenshot was left.
- *The brief for:* its cost "about 100 ns each" is of ordinary names. It did not try a hostile one.
- *The motion:* that the pane is hidden at first on macOS and Windows alone. It is so on GNOME too, as the brief for says.

**Not checked:** our app in this form; a pointer; Orca, VoiceOver, Narrator; the signs in the fonts of KDE, macOS and Windows. The brief for has a replica of GNOME's pane in which they can be read.

## What the losing side got right

- **The empty row stays empty.** Somebody with a keyboard and a Windows window below 800 epx has no way to see what the name is. The screen reader says it and the pointer shows it, and they have neither. **This is the first thing to revisit.** The repair is small: `legible_text` gives `␣` for the characters of a name that is nothing but unseen, and every surface has it at once.
- **We are not consistent.** Three line feeds show as `⏎⏎⏎` in the list and three blanks as nothing.
- **It must be looked for.** Who does not wonder is not told.
- (Against the ruling, from the brief for:) **`a b` and `a<U+00A0>b` side by side are not told apart** anywhere, nor is a screenshot's U+202F, over which uploads have broken.

## Consequences for other areas

- **`0019` D20** is filled in; "Properties" in it gets nothing, as ours is about the archive and has no name on it.
- **`0020` item 6:** unchanged. Whoever wants to show something hidden adds to `spelled_text` and not to `legible_text`.
- **`0024` item 3 and `0050`:** the row's description can have two sentences now. The sign keeps its tool tip. On GNOME the tool tip of a cut name is the cell's.
- **One package** for GNOME and KDE: store, definition, core, four plans with their idiom crates and rules, two realisers. **M8.Mac and M8.Win** read `spelled_name` when they build their lists.
- **Scripts:** whatever hands out the facts of `SHEET_DETAILS` hands out `name-spelled` too. `name` stays the true name, and nothing takes a spelled form as input.
- **The research file** gets the U+200B of Thai, Burmese and Khmer, and the cost of a hostile name.

## Deferred / open

1. **Whether the owner wants a sign in the list for a name with nothing to see.** *Settled by* showing them the GNOME and KDE screenshots of section 6. *Until then:* the list is as it is.
2. **What the screen readers say** of "character U+202E" and of a description this long. *Settled by* Orca on both desktops, and by VoiceOver and Narrator when those front ends run. *Until then:* the words of section 4.
3. **Whether the info tip comes in the details view, and from the keyboard.** *Settled by* a run on a hosted Windows runner in M8. *Until then:* the pane and UI Automation are the ways there.
4. **A check for names in one folder that look the same,** with normal forms and letters of other scripts. It is about two names and belongs to a check of the archive. *Settled by* a motion of its own, if somebody asks. *Until then:* nothing.

## Revisit if

- The owner, or anybody, takes a row without a name for a fault.
- A name that is right in its language is spelled out, or whole folders are: then a row is missing in the table of section 2.
- A name is reported that hides something and is not spelled.
- Files, Dolphin, Finder or Explorer begins to show such names in its list.
- The pane comes to be shown at first everywhere, or can no longer be had on some platform.

## Amendments

Nothing above this heading was changed.

### 2027-01-01: as built (M3.AO)

1. **Section 4, the order of what a row says of itself. This fills a gap:** section 4 orders the whole name, the doubt and the spelled form, and did not know of the two sentences that 0061 had given a row meanwhile.

   | | Tool tip, a line each | Accessible description |
   |---|---|---|
   | **GNOME** | the whole name if it is cut, the spelled form. The sign of a doubt and the line with a find's place keep their own | **the place of a find, the doubt, the spelled form** |
   | **KDE**, and macOS when it is built | **the doubt, the spelled form, "{files} of {total} files"** | the same |
   | **Windows** | the whole name if it is cut, the doubt, the spelled form | the doubt, the spelled form |

   On GNOME the place stays first: two finds of one name are told apart by it, and who hears the row goes on to the next as soon as they know which it is (0061 section 6, M3.AF). On KDE the count stays last, for the reason of 0061 amendment 24: the doubt and the hidden characters are of the thing itself and hold without a search, and the count goes when the search does. That the doubt is before the spelled form is section 4's. A full stop is between two sentences if the first does not show its own. In the other cells of a row KDE has the count alone, as before.
   *2027-01-01 (third reading):* **confirmed.** Where a find is tells two rows of one name apart, so it comes first on GNOME; the count on KDE goes when the search does, so it comes last. Both realisers do so.
2. **Section 3, a long spelled form in KDE's side panel. This fills a gap:** the rule `kde.detail.values-in-lines-and-a-name-in-one` cuts the *name*, and a spelled name is another fact. **It is treated as the name is:** one line, cut in its middle, whole in its tool tip and in what is copied. The reason is the name's too: there is no place in it where a line could end, so in lines it would make the panel as wide as it is. To give it such places we would have to put characters without a width between its letters, and whoever copies it would copy them. So that the resolver knows it without knowing the archiver's ids, `FactDeclaration` has `another_form_of: Option<FactId>`, and the definition says `Some(FACT_NAME)`.

   **What it costs, and it is not little:** what is hidden is often in the middle, which is what is cut. With the panel as wide as it is at first, `over<U+202E>txt.exe` is "over....exe" in *both* rows, and its number is only in the tool tip, of the row in the list and of the value in the panel, and in a panel that somebody has made wider. `␣␣␣`, `report.pdf␣` and everything at an end can be seen. The label "Name, spelled out:" takes more than half of the panel. GNOME has all of it in lines. Captures: `docs/milestones/m3/kde-name-spelled-panel-*.png`. Whether the panel should rather have this one value below its label, over the whole width, was not decided here.
   *2027-01-01 (third reading):* replaced by no. 8 for the spelled form. What it says of `another_form_of` stands.
3. **Section 4, how long a tool tip may be. This fills a gap:** nothing said it, and it ended the app. GTK makes a surface as large as all of the text, Cairo cannot draw on one of more than 32,767 pixels, and GTK then runs into a segmentation fault. A name of 65,000 × "a", which hides nothing, did that before this package, by the tool tip of a name that is cut. Now no text in a tool tip has more than 2,048 characters; a longer one has lost its middle (`fit_for_a_tooltip` in the store, used on both desktops). **Every name that a disk can hold is whole in it:** 255 bytes are 2,040 characters at the longest when they are spelled out. On GNOME the tool tip is a label of ours, which breaks a line where GTK's does not, in the middle of a word, and has no more than 32 lines for each of its two texts.
   *2027-01-02 (third reading):* "Now no text in a tool tip has more than 2,048 characters" was not so, and is corrected. **On GNOME** the heading of a search kept GTK's own tool tip with the whole name of the folder: with 65,000 × "a" and the pointer at rest on it the app ended with the same segmentation fault. It has ours now, and no text from an archive goes into one of GTK's. **On KDE** the "Name" in the information panel has no limit: Qt shows all of it, over the whole screen, and the app lives on.
4. **Section 1: `character_number(char) -> String`,** "U+200B", is beside `spelled_text`. The form for the ear is made in the realisers, and the number is to be the same in both forms. This adds to the section and replaces nothing.
5. **Section 4, KDE: what a list says in a tool tip is never taken for markup.** Qt guesses whether a tool tip is HTML. Since a name can be in it now, `<b>bold<U+200B>` would have been shown in bold letters, without its tags. The toolkit crate escapes it. This follows from 0007 D6 and was not said here.
6. **Deferred 2 is settled for GNOME and KDE, as far as it can be without ears.** Orca 51.1 hands the voice "3 spaces" for three blanks, and for `report.pdf ` first the name and then "Spelled out: report.pdf, 1 space"; for a row in doubt "This item is described in two different ways. Spelled out: report.pdf, 1 space". "character U+202E" is handed on as it is. How a voice says it was not heard. `docs/milestones/m3/gnome-name-spelled-orca.txt` and `kde-name-spelled-orca.txt`.
7. **Section 6, the signs:** `␣` and `⟨⟩` are drawn as themselves in the default fonts of both desktops at the default size, and not as a box. `␣` is small, 9 by 4 pixels on GNOME and 9 by 3 on KDE, as it is in any font; one can see and count them. `gnome-name-spelled-signs-enlarged.png` and `kde-name-spelled-signs-enlarged.png`, six times as large.

### 2027-01-01: by 0075, as built (M3.AS)

8. **Amendment 2 is replaced for the spelled form. This departs from it.** In KDE's panel the spelled form stands below its label, over the whole width, in as many lines as it takes (0075). `over<U+202E>txt.exe` reads `over⟨U+202E⟩txt.exe` there at the first width. What amendment 2 says of `another_form_of` stands: it is how the resolver knows the fact.
   - **Its reason holds for a `QLabel` only.** "There is no place in it where a line could end" is true of a label. `QTextEdit` ends a line inside a word and puts nothing into the text for it.
   - **"Whole in what is copied" was wrong.** Tried in the app, with a click into the value, Ctrl+A and Ctrl+C: a `KSqueezedTextLabel` gives the text that it *shows*, so a cut name is copied cut, `photog…ar.jpg`. Only "Copy Full Text" in its context menu gives all of it. For the spelled form this has gone with the cut. **For the "Name" row it is so still** (0075 amendment 3).
   *2027-01-01 (third reading):* a `KSqueezedTextLabel` has three answers, and "Only 'Copy Full Text' … gives all of it" is not so. **Ctrl+C copies the text that is shown,** "…" and all, as said. **"Copy Full Text"** puts the whole on the clipboard. **A selection that is dragged with the mouse** puts what lies between its two ends in the *whole* text into the primary selection, which the middle button pastes: dragged over everything, that is the whole name. Ctrl+A and a double click put the cut text there. Run and read in KDE Frameworks 6.33.0: `docs/research/kde.md`, "What a `KSqueezedTextLabel` copies".

### 2027-01-01: by the third reading at the end of M3

9. **Section 2, the noncharacters. This fills a gap there, and it changes section 5 in one point.** Unicode gives 66 code points to no character, now or later: U+FDD0 to U+FDEF, and the last two of each of the 17 planes, U+FFFE and U+FFFF among them. They are valid in UTF-8, so an archive can have them in a name. Section 2 did not have them, and they are in none of its sets.
   - **`spelled_text` gives each by number, always:** `x⟨U+FDD0⟩y`. A control character is their nearest neighbour: it has no picture, a list shows a box for it, and it is never at work. What section 2 says of it holds for them. A gap beside one is hidden, as it is beside a control character.
   - **`legible_text` puts `�` in their place. This departs from section 5, "Its behaviour and its tests stay".** The fact that the ruling did not have: Qt's documents begin a frame with U+FDD0 and end it with U+FDD1, so wherever a text can be selected in KDE, as in the row "Name", a line ends there as at a line feed. To keep that out of a label is what `legible_text` is for. It is `�` and not `⏎`, since GTK ends no line there, and since Unicode advises U+FFFD for a noncharacter that comes from outside.
   - **All 66, and not the two that break a line.** The others do no harm in today's Qt and GTK. But they are kept for programs' own marks, so any program may take one for its own, and a sign that stands for two of a class says something false of the rest.
   - **What changes to look at:** in a list such a name has `�` where there was a box, on GNOME one with the number in it. The number is in the pane, the tool tip and what a screen reader is told.
   - **Left alone:** code points that have no character *yet*, those of private use, and U+FFF9 to U+FFFB. They are not hidden: they have a picture in some fonts, and a box in the others.

   What Qt and GTK do with each, and what Unicode says: `docs/research/names-that-cannot-be-seen.md`, section 10. Captures: `docs/milestones/m3/gnome-name-spelled-noncharacter.png` and `kde-name-spelled-noncharacter.png`.

### 2027-01-02: by the third reading at the end of M3

10. **How long a value in GNOME's pane may be. This fills a gap,** and is GNOME's counterpart of 0075 amendment 1. The values of the pane stand in as many lines as they take, and nothing said how many that may be. A name of 65,000 × "b" that was selected with the pane open held the window for more than a minute: twice no answer on the bus within 60 seconds, and once not within 200. (An earlier measurement had 4.6 to 6.4 seconds.) GTK looks for the ends of the lines again for every width that it tries, in letters between which there is no place to end one: 2,048 of them take 0.36 seconds in a build for tests, 8,000 take 6.6. Words are quicker, 2 seconds for 65,000 characters.
   - **A value of more than 2,048 characters has lost its middle** (`fit_for_a_tooltip`, as in a tool tip and in KDE's field). The window then answers after 0.14 to 0.18 seconds. That holds for every value, a comment too, and in "Properties": any of them can be one word.
   - **The plan says it:** `GnomeFactRowPlan::without_its_middle_if_longer_than_a_tooltip`, `true` by the rule `gnome.detail.values-longer-than-a-tooltip-lose-their-middle`. An app that would rather wait sets it otherwise.
   - **Nothing that a disk can hold is that long:** 2,040 characters at the most, spelled out (amendment 3).
   - **What it costs:** what stands in the middle of a longer one, a hidden character among it, can be read nowhere in the app; the same as 0075 amendment 1 says of KDE.
