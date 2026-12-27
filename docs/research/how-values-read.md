# How a yes-or-no and an empty value read in the platforms' lists

As of 2026-12-27, for motion 60. Everything is read in source or in a page; no file manager was run for it.

| | A yes-or-no | A value that is not there | Something that is neither file, folder nor link |
|---|---|---|---|
| **Ark 26.12.0** | no column. An encrypted entry is in *italics*, whatever the column ([archivemodel.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/archivemodel.cpp#L124), `Qt::FontRole`). Its panel has a row for it that is there or not ([infopanel.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/infopanel.cpp#L197)). Its Properties say "yes" and "no", in small letters, and "yes (%1)" with the method ([propertiesdialog.cpp](https://github.com/KDE/ark/blob/v26.12.0/kerfuffle/propertiesdialog.cpp#L49)) | empty: a folder's packed size and ratio (`QVariant()`). "--" for one case only, a ratio of what grew | not looked for |
| **Dolphin 26.12.0** | none. A link is in italics ([kfileitemlistwidget.cpp](https://github.com/KDE/dolphin/blob/v26.12.0/src/kitemviews/kfileitemlistwidget.cpp#L93)) | empty: the text begins as `QString text;` and is filled only if there is something | by the type database, next section |
| **Files 50.5** | one, "starred": a column without a title. It is a button and no text | **three ways**: "—" for a size, a creation date, an original place; "" for trashed on, recency, starred; "Unknown" for the rest, "Unknown type" for a type ([nautilus-file.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file.c#L6776), `nautilus_file_get_string_attribute_with_default_q`) | by the type database |
| **File Roller 44.8** | no column. An encrypted entry has the emblem `emblem-readonly` beside its name ([fr-window.c](https://github.com/GNOME/file-roller/blob/44.8/src/fr-window.c#L1383), `fr_file_data_get_emblem`) | not looked for | not looked for |
| **Explorer** | words. A property's `booleanFormat` is "YesNo" by default: "Formats the value as either "Yes" or "No"" ([Microsoft](https://learn.microsoft.com/windows/win32/properties/propdesc-schema-booleanformat)). In a zip on Windows 11 the column "Password protected" has "Yes" for each encrypted file ([a walkthrough of 2022 with a picture](https://www.askdavetaylor.com/?p=36855)) | **not verified** | **not verified** |
| **Finder** | **not verified** | "a pair of dashes (--)" for a folder's size ([MacRumors, 2025](https://www.macrumors.com/how-to/reveal-finder-folder-sizes-macos/)); no page of Apple's found | **not verified** |

**The type database has words for all four kinds of special file:** "Block device", "Character device", "Pipe", "Socket" (`inode/blockdevice`, `inode/chardevice`, `inode/fifo`, `inode/socket` in shared-mime-info's `freedesktop.org.xml`, read as installed on this machine). They are translated there. An app that knows *which* it has needs no words of its own on KDE or GNOME; ours does not know (`CellKind::Special`).

**To falsify:** put an encrypted entry and a named pipe into a tar or zip and open it in Ark and File Roller; add "Password protected" to a zip's columns in Explorer and look at a file that has no password.
