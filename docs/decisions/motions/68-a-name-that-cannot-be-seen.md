# Motion 68 — How is a name shown that cannot be seen?

Due before: M3 closes; the hostile names of the review. (Written on 2026-12-31. "Run" is Ark, Dolphin, Files and `ls` on that day; our own code was read.)

## Question
*An archive has a file whose name is three blanks. Its row is empty. Another has `report.pdf` and `report.pdf ` beside each other. Where does a person see what is there, in what form, and what does a screen reader say?*
The owner has answered that it is to be visible. The form becomes a function that every realiser on four platforms calls, and which characters it covers is asked again for each new one, so the rule has to be stated.

## What the code does today (read)
- **One function makes every name fit to be shown:** `legible_text` (`crates/diogenes-store/src/legible.rs`). A line break becomes `⏎`; any other control character, a tab among them, `�`; so do U+202A–U+202E and U+2066–U+2069. Everything else is itself. A test holds that `" "` and `"cafe\u{301}"` come out unchanged.
- **Its own documentation asks for more than it does:** "that something odd is in a name is worth seeing, and two names that differ must not look the same". That is not so of a blank at the end, U+200B, or the two forms of "é".
- **It is left out on purpose** for U+200E, U+200F, U+061C ("without which some names in Arabic and Hebrew are misread") and U+200D, which joins emoji.
- **Where one thing is told of**, there is a row for the name: GNOME's utility pane, KDE's information panel (`fact: name` in both plans), macOS' inspector, Windows' details pane. On the last two it is hidden at first. **Properties, and "Get Info", describe the archive and have no row for an entry's name.**
- **A tool tip on a name**: GNOME has one if the name is cut, with the same text (`collection/cell.rs:297`). KDE has none (`collection/rows.rs:231` has one for a name in doubt, with other words).
- A row's accessible name on GNOME is `legible_text(name)` (`collection/columns.rs:189`): of three blanks, three blanks.
- The snapshot has the true name. Sorting, the filter, scripts and jobs read that.

## What has been ruled
- **The owner, `0019` D20.** Asked "Should a name that is only blanks be made visible?":
  > Definitely in some way. Possibly display as-is in the main contents list, but hover text or inspector windows show an escaped version, or something

  D20 adds: "how is the owner's sketch and not their ruling".
- **`0020` item 6; `0007` amendment 32; `0003` amendment 44:** `legible_text`, on all four platforms, for every string from outside. "The snapshot keeps the true name."
- **`0035` section 4:** a selection by name is exact. The filter finds U+202E and a blank if they are typed (a test in `filter.rs`), and takes the two forms of "é" for one.
- The order of names (`docs/research/order-of-names.md`) and what can be written (`docs/research/destination-names.md`) are not touched.

## What the platforms do
`docs/research/names-that-cannot-be-seen.md` has the runs and the sources.

- **No program that was run shows it in its list,** and only one shows it anywhere: Files' status bar says "“   ” selected (6 bytes)". **It is the quotation marks that do it.** Ark's and Dolphin's panels have an empty space where the name goes.
- **`ls` quotes** (`'   '`) and escapes blanks and control characters. In no style does it show anything invisible beyond ASCII.
- **Two names that look alike are alike everywhere:** a blank at the end, U+200B, "é" in two forms.
- **Unicode** speaks of showing such characters in [UTS #55](https://www.unicode.org/reports/tr55/) section 4.2, for editors: an option "to make visible any default ignorable code points", "unobtrusive", with "their normal effect on the text" kept. Joiners and variation selectors are not shown where they do what they are for. A code point's number "is not a very readable representation". It treats blanks, ignorables and normal forms as three questions.
- UTS #39 has nothing about display, and UTR #36 is no longer maintained.
- Finder's Get Info and Explorer's Properties: not verified.

## The options
All keep the list as `legible_text` makes it, but for (c). All need one new function in the store, beside `legible_text`; what differs is what it gives.

**(a) Quotation marks where one thing is told of.** If a name begins or ends with something that cannot be seen, or is nothing else, its row in the pane says `“   ”`.
*Cost:* a function that says whether; the marks are the platform's, so a label in four plans. *Gives:* what the owner was asked about, with Files as its precedent.
*Against:* three blanks and three U+3000 are the same; nothing inside a name is shown; it says that there is something, not what. And it is no "escaped version".

**(b) A second, spelled form where one thing is told of.** `spelled_text(name) -> Option<String>`: `None` for a name that shows what it is, which is nearly every one. Otherwise the whole name in quotation marks with a sign for each character that cannot be seen. It is shown **as a line under the name** in the pane, and as the row's tool tip.

| Character | Spelled |
|---|---|
| a space at either end, beside another, or if there is nothing else | `␣` |
| any other `White_Space`, `Default_Ignorable_Code_Point` or control character, and U+2800 | its number: `⟨U+200B⟩` |
| a joiner or variation selector that does what it is for | itself |

*Cost:* the function, with two tables from the character database; one more line in two built realisers and two to come; the tool tip on KDE, and on GNOME beside the one for a cut name. *Gives:* "hover text or inspector windows show an escaped version" as sketched, and two names that differ in this can be told apart by looking at each.
*Against:* numbers are what UTS #55 calls not very readable. "Does what it is for" is a rule of its own. A tool tip is out of reach for the keyboard and for touch, and on macOS and Windows the pane is hidden at first.

**(c) The sign in the list itself.** `legible_text` gives `␣` for such a blank, and `�` for the invisible ones, as it does for an override.
*Cost:* the least: one function that every surface has already. *Gives:* nobody has to look anywhere: the empty row is gone, and so are two rows that look alike.
*Against:* the owner's sketch has the list as it is. A sign in the name's place can be taken for the name: `␣` is a character too, and can be in one. And `�` for a soft hyphen would mark names that are nobody's trick.

**(d) A mark on the row, and words.** The row has the quiet mark that `is_in_doubt` has, whose words say "This name has 3 blanks at its end".
*Gives:* it is seen in the list, and heard, without a changed name. *Cost:* messages in four plans for each kind, with numbers. *Against:* a warning for what is mostly a slip of somebody's keyboard, and it dulls the mark that says that a thing is not as listed.

## Proposition (a strawman, written to be attacked)
**The list shows the name as it is, and wherever one thing is told of, a name that hides something is followed by its spelled form.** That is (b): one function in the store, `None` for nearly every name, by a rule that is written with Unicode's two properties and not as a list of characters that somebody thought of. A screen reader hears the spelled form in words, as the row's *description*, and the name stays the name. Search is unchanged. A name in form D is spelled only if another in the same folder would look the same.

## What a ruling must decide
1. (a) to (d), or (b) in the pane with (c) for a name that is *nothing but* blanks: the one case that the owner was asked about, and the one where the list shows no name at all.
2. **Which characters.** By property, with U+2800 added by hand, or by a list. What of one space inside a name (never, or every name is spelled), two together, U+00A0.
3. The signs: `␣` or `·`; numbers, abbreviations (`ZWSP`) or names; and whether they may differ by platform. A sign that is itself in the name has to be told apart, `⏎` and `�` of `legible_text` among them.
4. Where: tool tip, pane, both. Whether "Properties" of an entry is wanted at all, since ours is about the archive. What macOS and Windows do, where the pane is hidden at first.
5. **What a screen reader hears.** Three blanks as an accessible name are nothing, or silence. Whether the words go into the name or the description.
6. **Normal forms:** nothing, a sign for form D, or only where two names meet. The last needs to know of a name's neighbours, which `legible_text` does not.
7. Whether questions, reports and errors quote a name in the spelled form. "Replace “   ”?" shows it by its quotation marks already.
8. Whether `legible_text`'s sentence "two names that differ must not look the same" is made true or taken back.
9. Search: whether something may find "has something invisible". The filter finds what is typed, and nobody can type U+200B.

## Things the advocates should weigh
- An attacker has better than blanks: letters of another script that look the same are not touched by any option (UTS #55 section 4.3). This is for names that confuse, not a defence.
- Names in form D are ordinary on macOS. To mark each would mark a whole archive.
- Joiners and direction marks are ordinary in Persian, Arabic, Hebrew and in Indic scripts. A form that shows them always is a form that says of correct names that they are odd.
- What is copied from the pane must be the name and not its spelling. KDE's values can be selected and copied.
- `U+FEFF` at the start of a string is lost when Qt reads it as UTF-8. On KDE only a spelled form can show it.
- The case is rare. Each option should cost a person nothing who never meets one.

## Meanwhile
`legible_text` stands. An empty row can be selected, and its other columns show that it is there.

## Not checked
What Orca, VoiceOver and Narrator say of blanks. Whether `␣` and `⟨⟩` are in the platforms' fonts. Explorer's Properties, Finder's Get Info, Archive Utility. Our own app was not run for this; what it shows is from the two reviews (`m3-gnome-looked-at.md`, `m3-kde-looked-at.md`) and from the code.
