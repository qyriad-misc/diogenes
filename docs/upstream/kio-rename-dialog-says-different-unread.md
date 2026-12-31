# KIO: the "File Already Exists" dialog says "The files are different" without having read them

Drafted 2026-12-31. **Not sent.**

## For the owner

**Where it would go.** <https://bugs.kde.org>, product `frameworks-kio`. Or, since the
mend is a few lines, a merge request at <https://invent.kde.org/frameworks/kio>
with the report as its description. KDE asks for one fault a report; this draft
has two that share a cause in one function, and the second is the weaker one, so
it is written to be cut (see "A second thing").

**What was run, and what was only read.**

- *Run, by us:* our second test app shows KIO's dialog for a source that is a
  `file:` address under which no file exists, with a size given in `sizeSrc`.
  KDE Frameworks 6.33.0, Qt 6.12.1, headless under KWin. The dialog shows no
  size for the source and says "The files are **different**."
  (`docs/milestones/m4/kde-gallery-job-asks-name.png`; with another scheme the
  same call showed the size: `docs/milestones/m3/kde-gallery-job-asks-name.png`.)
  That is our own program calling `KIO::RenameDialog`, not a KDE app.
- *Read, not run:* the source below, at tag `v6.33.0`, and compared byte for
  byte with `master` on 2026-12-31 (the file is the same).
- **Not run: the steps in the report itself.** They use only Dolphin and two
  files, and follow from the source, but nobody here has done them. *Do them, or
  ask for them to be done, before this is sent*: a report whose steps fail is
  worse than none. If they do not show it, the first fault can still be reported
  as "read in the source", and should say so.
- *Not checked:* whether it is already reported. A search found
  [bug 515997](https://bugs.kde.org/show_bug.cgi?id=515997), "Overwrite dialog
  doesn't any comparisons between both files", still open, which may be near or
  may be another matter; I could not read it from here. Look at it first. The
  comparison itself came with [bug 412662](https://bugs.kde.org/show_bug.cgi?id=412662).

**What we do meanwhile.** Nothing depends on an answer: the archive manager
never passes a `file:` source that is not there. A motion of ours is held on
it (`docs/decisions/motions/54-the-address-of-a-file-under-a-document-on-kde.md`).

**Names.** The report names no person and no project of ours. Add what you
want it to carry.

## The report

**Title:** "File Already Exists" says "The files are different" when one of them could not be opened

**Version:** KDE Frameworks 6.33.0 (KIO), Qt 6.12.1. The code is the same on `master` as of 2026-12-31.

### Summary

When both files are local and have the same size, the dialog compares their
contents and says one of "The files are identical", "The files seem identical"
or "The files are different". If either file cannot be opened, the comparison
is not made, a warning goes to the log, and the dialog says **"The files are
different."** That is a statement about contents which nothing was read to
support. Somebody deciding whether to overwrite is told that the two differ
when they may be the same.

### Steps

1. Make two files with the same contents and so the same size, in two folders:
   `a/report.txt` and `b/report.txt`.
2. Take away the right to read the one in `b`: `chmod 000 b/report.txt`.
   (As an ordinary user, not as root.)
3. In Dolphin, copy `a/report.txt` into `b`.

### What happens

The dialog "File Already Exists" says "The files are **different**." The log has
`Could not open file for comparison: "…/b/report.txt"`.

### What should happen

No sentence about the contents, or one that says they could not be compared.
The sizes and dates above it are still true and still shown.

### Where it comes from

[`src/widgets/renamedialog.cpp`, v6.33.0](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp#L112),
`compareFiles`, lines 112 to 130:

```cpp
    if (!f.open(QFile::ReadOnly)) {
        qCWarning(KIO_WIDGETS) << "Could not open file for comparison:" << f.fileName();
        return CompareFilesResult::Different;
    }
    if (!f2.open(QFile::ReadOnly)) {
        f.close();
        qCWarning(KIO_WIDGETS) << "Could not open file for comparison:" << f2.fileName();
        return CompareFilesResult::Different;
    }
```

"Could not open" and "different" are one result. The same holds a few lines
further down for a file that could not be read. The caller, at line 484, turns
`Different` into the sentence.

### A possible mend

A fourth result, say `CompareFilesResult::NotCompared`, returned where a file
cannot be opened or read, for which the dialog adds no sentence (or "The files
could not be compared"). The "Compare Files" button can stay as it is for that
case or go; it would fail in the same way.

### A second thing, in the same place (cut this if it muddies the report)

For a local source the dialog asks the disk about the file and does not use
what the caller gave: at
[lines 353 to 374](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp#L353),
`sizeSrc`, `ctimeSrc` and `mtimeSrc` are put into the item only when the source
is *not* local. That is right when the file is there. When a caller names a
local path at which there is no file yet (an item that is about to be written
there, or one inside a document that has a path of its own), the dialog shows
no size and no date for the source although the caller passed them, the size
reads as 0, and if the destination is empty too the comparison above runs,
cannot open the source, and says "different".

Whether a `file:` address for something that is not on the disk is a use that
KIO means to support, I do not know; if it is not, a sentence in the
documentation of `RenameDialog`'s constructor saying that a local source must
exist would be enough. If it is, using the given values where the disk has
none would mend it.
