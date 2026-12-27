# How a share is written, and what becomes of 0 % and 100 %

As of 2026-12-27, for motion 42. **Read, not run.** Ark and Filelight 26.12.0, File Roller 44.8, Files 51.1, Disk Usage Analyzer (Baobab) 50.0, 7-Zip `main`, CLDR `main`.

## What compression is called, and which way round

| | What it shows | Written |
|---|---|---|
| **Ark, list**, "Rate" | what was **saved**: `int(100 * (size - compressed) / size)`, cut off. "--" where the packed one is larger. Empty where either size is 0 ([archivemodel.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp#L88)) | `number + " %"` |
| **Ark, Properties**, "Compression ratio:" | unpacked **divided by** packed ([propertiesdialog.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/propertiesdialog.cpp)) | one decimal, no sign: "221.5" |
| **File Roller, Properties**, "Compression Ratio" | the same way round: unpacked divided by the archive file's size ([dlg-prop.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/dlg-prop.c#L146)) | `%0.2f` |
| **File Roller, list** | nothing of it | – |
| **Files** | nothing: "ratio" and "percent" are not in `nautilus-properties.c` nor `nautilus-file.c` | – |
| **7-Zip, progress** | what is **left**: `packSize * 100 / unpackSize`, cut off ([ProgressDialog2.cpp](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/FileManager/ProgressDialog2.cpp#L889)) | `number + "%"` |
| **Explorer**, a compressed folder's "Ratio" and Properties | **not verified.** No page of Microsoft's was found that says which way round it is or how it rounds | – |
| **Finder's Get Info, Archive Utility** | **not verified**; nothing found that says that either shows one | – |

So three meanings are in use: saved, left, and how many times smaller. 0 % in one is 100 % in another. **Ark has two of them in one app.** The same archive is "99 %" in its list and "221.5" in its Properties.

Cutting off has a fault of its own at the other end: in Ark a file that was made 0.4 % smaller has a rate of "0 %".

## Small shares elsewhere

- **Disk Usage Analyzer (GNOME)** writes a folder's part of its parent with two decimals always, `%6.2lf%%` ([baobab-progress-cell.vala](https://gitlab.gnome.org/GNOME/baobab/-/blob/50.0/src/baobab-progress-cell.vala#L148)).
- **Filelight (KDE)** cuts off, and where nothing is left it **leaves the share out**: `if (percent > 0)`, "%1 Files (%2%)", else "%1 Files" ([MapPage.qml](https://invent.kde.org/utilities/filelight/-/blob/v26.12.0/src/qml/MapPage.qml#L343)).
- No first-party app that writes "Less than 1 %" of a share was found. It was not searched for beyond these.

## The locale

- **CLDR's percent pattern has no decimals:** English `#,##0%`, German `#,##0 %` with a no-break space ([en.xml](https://github.com/unicode-org/cldr/blob/main/common/main/en.xml), [de.xml](https://github.com/unicode-org/cldr/blob/main/common/main/de.xml)). So a formatter that follows it and is told nothing else rounds to whole ones, too. It has no pattern for "less than"; `miscPatterns` has "at least" (`{0}+`).
- **Whether there is a space is the language's, and not the desktop's.** Ark writes one in every language, Filelight in none.
- Qt's `QLocale::percent()` gives the sign alone and no pattern. GLib has nothing.
- Windows has `PercentFormatter` (0015), Apple `NumberFormatter.Style.percent`. How either rounds was not looked up.

## When a share is 100 % and a little more

An encrypted entry that is stored is larger than its file by what the encryption adds: 12 bytes in ZIP's own encryption ([APPNOTE 6.1.3](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)). Of a file of a megabyte that is 100.001 %, so "100 %" is wrong there from above.

To falsify: a file of 100 MB of zeros, and one of random bytes with ten thousand zeros after them, in Explorer, Finder, Ark and File Roller.

## What a screen reader says for "<" and ">"

As of 2026-12-27, **run**, on Linux alone: Orca 51.1 and Speech Dispatcher 0.12.1 with espeak-ng, both from the nixpkgs of `flake.lock`. Nobody listened: these are what the programs write into their logs.

**Orca gives the text as it is shown.** The staged GNOME app in `tools/headless-run`, `orca --debug-file`, Properties of an archive with one encrypted, stored file, and of one that claims 4.3 GB for 2 bytes; Down from row to row. Orca said "Packed To", ">100%" and "Packed To", "<0.1%". In the *list* it speaks the cell with the focus alone, and that is the name; a share there is reached by its review of the screen, which was not tried.

**Speech Dispatcher makes words of the signs,** by its dictionary `locale/en/symbols.dic`, in which "<" is "less", ">" is "greater" and "%" is "percent", each from the level "some" on. `spd-say -l en -m <level>`, and what was sent to the synthesiser:

| Level | "<0.1%" | ">100%" |
|---|---|---|
| most (Orca's default) | "less 0 .1 percent" | "greater 100 percent" |
| some | the same | the same |
| none | "0 .1" | "100" |

- So the sign is not left out by default. Who has turned punctuation off hears "0 .1", and hears no "percent" either.
- "0.5%" comes to the synthesiser as "0 .5 percent" too: the space before the decimal mark is Speech Dispatcher's, and has nothing to do with the sign.
- With no language set (`spd-say` without `-l`, in the C locale) nothing is replaced, and the synthesiser gets "<0.1%" as it is.

To falsify: the same with another synthesiser, and with somebody listening. VoiceOver and Narrator are M8's.
