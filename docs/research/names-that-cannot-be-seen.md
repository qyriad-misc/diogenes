# Names that cannot be seen

As of 2026-12-31, for motion 68. What programs show of a file's name that is blank, has something invisible in it, or looks like another's; and what Unicode says of showing such characters.

## 1. Run: Ark, Dolphin, Files, `ls`

Under `tools/headless-run`, from the nixpkgs that `flake.lock` names. A ZIP and a folder of the same 19 names, made with Python:
three blanks; ` leading`; `trailing ` and `trailing`; a tab; a line feed; `zero<U+200B>width` and `zerowidth`; `over<U+202E>txt.exe`; `no<U+00A0>break`; U+3164 (Hangul filler) alone; U+2800 (blank braille) alone; `café` in form C and in form D; `mark<U+200F>`; `two  blanks`; `<U+FEFF>first`; `soft<U+00AD>hyphen`; `esc<U+001B>[31m`.

| | Ark 26.12.0 | Dolphin 26.12.0 | Files 51.1 |
|---|---|---|---|
| three blanks, in the list | an empty cell | an empty row | an empty row |
| the same, where one thing is told of | the panel has nothing where the name goes, and then "6 B" | the panel's name is empty; the status bar says "(Plain text document, 6 B)" | the status bar says **"“   ” selected (6 bytes)"**: the quotation marks show it. Properties shows nothing in the name's place |
| its tool tip | none | none seen | not tried |
| its accessible name | the blanks themselves | not looked at | not looked at |
| a line feed | a row of two lines | `↵` | breaks the line |
| a tab | a gap | a gap | not noted |
| U+001B | `←` | a box | a box with its number |
| U+202E | obeyed: "overexe.txt" | not noted | obeyed |
| U+3164, U+2800 alone | not told apart from blanks | a box; empty | not noted |
| `trailing`, `zerowidth`, `café`, each twice | alike | alike | alike |

Captures: `ark-`, `dolphin-` and `files-names-that-cannot-be-seen.png`. In Archive Manager 44.7 the two `café` were alike; its row of blanks was not in the capture.

**`ls`** of coreutils 9.4, `LC_ALL=C.UTF-8`:

| Name | `-b` | `-Q` | on a terminal, by default |
|---|---|---|---|
| three blanks | `\ \ \ ` | `"   "` | `'   '` |
| `trailing ` | `trailing\ ` | `"trailing "` | `'trailing '` |
| a line feed | `line\nbreak` | `"line\nbreak"` | `'line'$'\n''break'` |
| U+001B | `esc\033[31m` | `"esc\033[31m"` | |

**In no style does it show** U+200B, U+00A0, U+202E, U+200F, U+00AD, U+FEFF, U+3164, U+2800, or which normal form a name has. In the C locale `-b` writes every byte beyond ASCII in octal, which shows all of them and also hides every "é".

*To falsify:* the same names, the same programs.

## 2. Qt loses a U+FEFF at the start

Dolphin showed `<U+FEFF>first` as "first" with a lock on its icon, and said on its standard error "The file or folder …/first does not exist." *Read:* `QString::fromUtf8` drops an initial byte order mark (`QUtf8::convertToUnicode`, "check if have to skip a BOM", [qstringconverter.cpp](https://github.com/qt/qtbase/blob/6.10/src/corelib/text/qstringconverter.cpp#L847), branch `6.10`).
So a string that our KDE toolkit lends to Qt loses it too, and **no sign that we leave to the character itself can show it there.** That is inferred from Qt's source and was not run with our app.

## 3. What Unicode says

- **[UTS #55](https://www.unicode.org/reports/tr55/), Unicode Source Code Handling, section 4.2 "Blank and Invisible Characters"** is the text about *showing* them. It is written for editors of source code. Editors often show blanks already; "It is recommended that editors also provide an option to make visible any default ignorable code points".
  "Even if these characters are made visible, their normal effect on the text should be retained, as this can otherwise lead to misleading rendering". What is shown "should be unobtrusive (similar to the use of ⋅ for space…)".
  - 4.2.1: joiners and variation selectors are not shown where they have the effect that is expected of them.
  - 4.2.2: marks and embeddings have signs or their abbreviations: "the code point number is not a very readable representation".
  - 4.2.3: blanks, default ignorables and "Highlight text not in Normalization Form C" are options apart from each other.
  - 4.3: letters that look like others are not solved by showing them.
- **[UTS #39](https://www.unicode.org/reports/tr39/), Security Mechanisms,** is about which identifiers to allow, and which can be confused. It has nothing about display.
- **[UTR #36](https://www.unicode.org/reports/tr36/), Security Considerations, is stabilized:** it "has not been maintained since 2014" and may mislead. Do not cite it.
- **The sets**, from the character database of 18.0.0:
  - `White_Space`: 0009–000D, 0020, 0085, 00A0, 1680, 2000–200A, 2028, 2029, 202F, 205F, 3000;
  - `Default_Ignorable_Code_Point`: 00AD, 034F, 061C, 115F–1160, 17B4–17B5, 180B–180F, 200B–200F, 202A–202E, 2060–206F, 3164, FE00–FE0F, FEFF, FFA0, FFF0–FFF8, 1BCA0–1BCA3, 1D173–1D17A, E0000–E0FFF.
  - **U+2800 is in neither**, though it is blank. U+001B and the other control characters are in neither.

## 4. Windows and macOS, read

- **Windows** saves a name without the ASCII spaces at its two ends and without a full stop at its end, but "All other trailing or leading whitespace characters are retained", and Explorer shows such files ([Microsoft](https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/file-folder-name-whitespace-characters)). So a name of spaces alone can be in an archive there and not on the disk (`destination-names.md` has what we do about it).
- **macOS:** Finder shows several files whose names look the same, and Terminal shows U+200B as a space, in 2020 ([The Eclectic Light Company](https://eclecticlight.co/2020/01/11/watch-that-space-more-fun-with-unicode-in-file-names/)).
- **Not verified:** what Explorer's Properties and details pane and Finder's Get Info show of such names; what Archive Utility does.

## 5. U+200B between the words of Thai, Burmese and Khmer

These scripts, and Lao, put no blank between words, and a line may still end only between two. *Read,* in [UAX #14](https://www.unicode.org/reports/tr14/): for them "a line break opportunity" is "contingent on additional, language-specific context analysis" (class SA, and the blocks of Thai, Lao, Myanmar and Khmer are named), and U+200B "is used to enable additional (invisible) break opportunities wherever SPACE cannot be used" (class ZW). So a writer can mark the places with U+200B where a program would not find them, and a name with one between two such letters is written as it should be. `spelled_text` lets it be (0071 section 2); between Latin letters it is hidden.

*Not run:* how many real file names have one. *To falsify:* a folder of Khmer names from an archive, of which a good part is spelled out.

## 6. What a hostile name costs

**The function,** the least of 50 runs in a release build, with what it shows made into a string (`spelled_text(name).map(to_string)`), on the machine of 2027-01-01:

| The name | a quarter | a half | all of the 65,535 bytes that a name in a ZIP can have |
|---|---|---|---|
| 21,845 × U+200F | 91 µs | 176 µs | **351 µs** |
| 16,383 × "a" and U+200F | 0.54 ms | 1.17 ms | 2.18 ms |
| "ا" and 16,383 × a blank and U+200F | 0.18 ms | 0.36 ms | 0.71 ms |
| 65,535 × "a" | 66 µs | 128 µs | 257 µs |

Twice as long takes twice as long. A build for tests takes hardly more. The test is `crates/diogenes-store/tests/spelling_a_long_name.rs`, with six such names.

**The toolkits are what it costs more,** and not because of what is hidden:

- **GTK 4 falls over at a tool tip of a long name.** Its own label there breaks no line inside a word, so that the surface is as wide as the name. "Gdk-CRITICAL: Unable to create Cairo image surface: invalid value (typically too big)" (`gdk/wayland/gdkshm.c:204`) is followed by a segmentation fault. Seen with 65,000 × "a" and a pointer at rest on the row, in Files' way of showing a name that is cut. Mended on our side (0071, amendment 3); nobody was told. On 2027-01-02 the heading of a search still did it, and was mended too.
- **Qt** shows all of 147,000 characters in a tool tip as high as it takes, and covers the screen. It stays alive. The value in KDE's panel, a `KSqueezedTextLabel`, still does that with its own tool tip.
- **The pane on GNOME** takes 4.6 to 6.4 seconds of the UI thread for a name of 65,000 characters. **That is so without anything hidden.** On 2027-01-02, in the same staged app and another run, it was far longer: more than 60 seconds twice, more than 200 once, in `gtk_label_measure` both times that a debugger looked. By length, one value put into a row, in a build for tests: 2,048 × "b" 0.36 s, 8,000 × "b" 6.6 s; 20,000 characters of words 0.33 s, 65,000 of words 2.0 s. Since then a value of more than 2,048 characters loses its middle there, and the app answers after 0.14 to 0.18 s (0071, the amendments of that day).

*To falsify:* the same names in a ZIP, `tools/headless/pointer.py` on the row.

## 7. The signs in the default fonts

`␣` (U+2423) and `⟨⟩` (U+27E8, U+27E9) were drawn as themselves with the fonts of the development shell: Adwaita's on GNOME and Noto Sans on KDE, at the size that each has by default, or a font that stands in for a sign that they have not. `␣` is 9 by 4 and 9 by 3 pixels. A row of the pane or the panel that has a sign from another font is up to 5 pixels higher. Enlarged: `docs/milestones/m3/gnome-name-spelled-signs-enlarged.png`, `kde-name-spelled-signs-enlarged.png`. Not seen: a distribution with other fonts.

In the lists, for comparison: U+3164 alone is a box in both, with its number on GNOME. U+2800 alone is empty in both.

## 8. What Orca says

*Run:* Orca 51.1 from the nixpkgs of `flake.lock`, `nix build --inputs-from . nixpkgs#orca`, in a headless session with `orca --debug-file FILE`. It needs no voice: the lines "SPEECH OUTPUT" have what it would hand to one. Down was pressed through the 19 names.

- It says a row's name and then its description: "report.pdf ", "Spelled out: report.pdf, 1 space". On KDE the other cells follow.
- For three blanks it says "3 spaces", on both, and nothing twice.
- It hands "character U+202E" on as it is, and the blanks and the U+FEFF *in the name itself* too. What a voice makes of those was not heard.
- It repeats the name of the list before every second row on GNOME, probably because the keyboard that types the keys comes and goes.

## 9. Not known

What VoiceOver and Narrator say of such a cell, and how a voice says "U+202E".

## 10. Noncharacters: U+FDD0 to U+FDEF, and the last two code points of every plane

As of 2027-01-01. Found by a name with U+FDD0, at which a line ended in KDE's panel.

**What Unicode says.** There are 66, "permanently reserved", and they "will never have characters assigned to them". They are valid in every encoding form, and for a program's use inside itself. Of one that comes from outside: "It is good practice … to recognize it as a noncharacter and to take appropriate action, such as replacing it with U+FFFD � REPLACEMENT CHARACTER, to indicate the problem in the text. It is not recommended to simply delete noncharacter code points from such text, because of the potential security issues" ([core specification 17.0, 23.7](https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-23/)). They are neither `White_Space` nor control characters nor `Default_Ignorable_Code_Point`.

**Run,** `x`, the code point and `yz`, with Qt 6.12.1 (Noto Sans 10, a headless KDE session) and GTK 4.24.1 with Pango 1.58.2 (a headless GNOME session), in the development shell. Tried: U+FDD0, FDD1, FDD2, FDEF, FFFE, FFFF, 1FFFE, 1FFFF, 2FFFF, EFFFE, EFFFF, FFFFE, 10FFFF.

| | U+FDD0, U+FDD1 | the eleven others |
|---|---|---|
| Qt, from UTF-8 and back | the same | the same |
| Qt, a list, and a `QLabel` that nobody can select in | a box, in one line | a box |
| Qt, a `QLabel` or `KSqueezedTextLabel` that can be selected in, and a `QTextEdit` | **two lines, and no box** | a box |
| Qt, `QTextDocument::toPlainText` | **U+000A in its place** | the same |
| Qt, `QTextCursor::selectedText` | **U+2029 in its place** | the same |
| GTK, a `GtkLabel`, of one line, or that can be selected in | a box with the number in it, in one line | the same; the box of one beyond U+FFFF has six digits |
| GTK, `gtk_label_get_text` | the same | the same |

- *Read:* `QTextCursor::insertText` begins a block at U+FDD0 and U+FDD1 as at a line feed ([qtextcursor.cpp, 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/gui/text/qtextcursor.cpp#L1448)), since those two are the document's own marks of a frame (`QTextBeginningOfFrame`, `QTextEndOfFrame`, [qtextdocument_p.h 55](https://github.com/qt/qtbase/blob/v6.12.1/src/gui/text/qtextdocument_p.h#L55)). A label that can be selected in is made of such a document, and a plain one is not.
- So by these a name that is copied from KDE's panel would have a line break where it has U+FDD0. Not tried.
- **For comparison,** U+FDCF and U+FDF0 on either side of the block are letters of Arabic and are drawn. U+0378, which has no character yet, is a box in both. U+FFF9 has a picture in Noto Sans and a box on GNOME. U+E000, of private use, has a picture in some font in both.

What we do with them is 0071, amendment 9. Not tried: AppKit and WinUI.

To falsify: a label with `x<U+FDD0>y` in it, with and without `Qt::TextSelectableByMouse`.
