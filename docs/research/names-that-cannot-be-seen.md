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

## 5. Not known

What Orca, VoiceOver and Narrator say of a cell that has blanks alone, or U+200B in a word.
