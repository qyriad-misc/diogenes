# Brief for motion 64: one file is one document, and the disk is asked each time

**Position.** Two paths are one document if they are equal, or if the system says, *at the moment of asking*, that both lead to one file; so a link, `..`, other capitals, a bind mount and `/.nofollow/` all bring the open window forward, on all four platforms.
No identity is stored in a document: the asked paths and the open documents' paths are looked at together, off the UI thread, for at most a fifth of a second, and what is not answered by then counts as another file.
The document says *what* is meant and the path that somebody used says *where they stand*, so "Extract Here" on a link in Downloads extracts into Downloads.

## What I changed in the proposition

| Strawman | Here | Why |
|---|---|---|
| The identity "comes with the location" and is kept beside it | Nothing is kept. One **look** takes the asked paths and the open ones together | A kept identity goes stale by *our own* hand (below). This also settles points 4 and 7 of the motion |
| "The store never asks"; each opener brings it | The store holds the request and asks by one `Effect` | `0003` D2.6 forbids the store the disk, not the question; its `clippy.toml` says "ask for it as an Effect". Four realisers, scripts and the open panel would otherwise each need the same code |
| Every open pays for it | No look if the path is equal to an open one, or if nothing is open and one file was asked for | the commonest opens stay as they are |
| Hard links are one file | A file with **several names** (link count above 1) is compared by path only | committing an edit parts them (below) |
| "Beside" is the path first opened | For an operation, it is the path *this request* named | the person is standing there |

**Why nothing is kept.** `0008` commits an edited archive by "replace-rename of the staged archive over the original", by `rename` on Unix and `ReplaceFileW` on Windows. Run on ext4: `mv new a.zip` over `a.zip` turned inode 1572991 into 1573027. On NTFS, after `ReplaceFile`, "the file ID of the replacement file, not the replaced file, is retained" ([Microsoft](https://learn.microsoft.com/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information)). So a remembered identity would be wrong after our first edit.

The other direction is worse, because it brings the *wrong* archive forward. Also run on ext4: after deleting a file, the next one made got the same inode number (1573043 twice). And after `mv a.zip old.zip` with a new `a.zip` in its place, a document opened as `a.zip` would claim `old.zip`. Two looks at the same moment have neither fault: they compare what is there now.

## The design

```rust
// diogenes-store: values only. The store compares them and never makes one.
/// What tells one file from another *within one look*. Never kept, written down or compared
/// with one of another look: numbers are used again, and a file that is saved gets a new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileIdentityNow { pub volume: u64, pub file: u128 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileSighting {
    OneFile(FileIdentityNow),
    /// It has other names on its disk, and saving under one parts it from them.
    HasSeveralNames,
    NotKnown(FileNotSighted),        // NoAnswerInTime | NotThere | NoIdentityHere | Failed(String)
}

#[derive(Debug, Default)]
pub struct FileSightings { seen: BTreeMap<PathBuf, FileSighting> }
impl FileSightings {
    /// Equal paths, or both `OneFile` with one identity. Everything else: no.
    pub fn are_one_file(&self, a: &Path, b: &Path) -> bool;
}

pub enum Effect  { /* … */ LookAtFiles { look: FileLookId, paths: Vec<PathBuf>, patience: Duration } }
pub enum Message { /* … */ FilesSighted { look: FileLookId, sightings: FileSightings } }
pub struct StoreTuning { /* … */ pub file_look_patience: Duration }   // 200 ms: my number, adjustable

// 0044's type, amended: the path is not lost when the file turns out to be open.
pub enum OperationThing<'a> {
    Application,
    Document { document: DocumentId, named: Option<&'a Path> },
    File(&'a Path),
}
```

An intent that names files (`OpenRequested`, `OperationRequested`, the answer of our open panel) waits in one queue in the store. Looks are made one at a time and requests are served in the order they came, so that the second of two quick opens sees the first one's document. `open_document` and `thing_at` then ask one function, `document_for(location, &sightings)`: the equal path first, and otherwise the oldest document that is one file with it.

The look itself is one function outside the store, on worker threads:

| | What it asks | |
|---|---|---|
| **KDE, GNOME, macOS** | `std::fs::metadata`: `dev`, `ino`, `nlink` | follows links as opening does; one implementation. On macOS this is the "device and inode" that `macos-spikes.md` names as an alternative to the resource identifier |
| **Windows** | a handle with access 0, which can query metadata "even if `GENERIC_READ` access would have been denied" ([CreateFileW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew)); `FILE_ID_INFO`, or else the 64-bit index; `nNumberOfLinks` | see below for FAT |

A thread that a dead share holds is given up, not waited for. That path is not asked again until the thread comes back, so a dead share cannot use up the threads.

**Looking afresh also weakens the FAT objection.** The 64-bit index on FAT "can change over time": by defragmentation, or by renaming to a longer name. That is fatal to an identity that is kept, and nearly irrelevant to two taken together. I have not verified the index on exFAT; if there is none, the result is `NoIdentityHere`, and the path decides.

### What each case is

| | One document? |
|---|---|
| symbolic link, `..`, bind mount | yes |
| other capitals, where the disk does not mind; `/.nofollow/` | yes, by the system's answer; we fold no case and strip nothing |
| hard link | no |
| another file now at the same path | yes, as today: the path is equal, and that the contents changed is another ruling's matter |
| the old file, moved aside to another name | no |
| no answer in time, no identity | no, and a diagnostic says why (none where the file simply is not there) |

Run here, on ext4: a link, `sub/../a.zip` and a hard link all gave one device and inode; so did a bind mount, which `realpath` left as two paths. That is the case option (b) cannot do.

**Why hard links are apart.** While nobody edits, either answer is harmless. When somebody does, a rename replaces *one* name. If `b.zip` had brought `a.zip`'s window forward, deleting an entry there would change `a.zip` and leave the `b.zip` they opened as it was. Kate and `g_file_equal` keep hard links apart too (research file).

## Worked example 1: opened again by another way

`Photos.zip` is open. It is asked for again:

- **macOS**, by a Shortcut that hands us `/.nofollow/Users/q/Photos.zip`. This is the case that happens *every time*, and `0006` already requires it to be decided "by file identity, not by comparing path text". The paths differ, one look is made, and it is one file. The answer is `AlreadyOpen`; the path was passed on untouched. If it was opened from Shortcuts *first*, the document keeps that path for the disk, and the title, messages and recent documents show it without the prefix.
- **Windows**, by a script as `c:\users\q\photos.zip`. Today that is a second window over one file. With the look, the window comes forward. We could not get this right by comparing capitals ourselves: NTFS can be case-sensitive folder by folder ([Microsoft](https://learn.microsoft.com/windows/wsl/case-sensitivity)).
- **KDE**, by a link on the desktop. One window, as Kate does it.
- **GNOME**, by the same link. One window. Files and Text Editor would show a second, because `g_file_equal` "does no blocking I/O". GLib names `id::file` for whoever wants to know. Its limit is a constraint on that function, not a rule of GNOME's for people.

A script gets the same `AlreadyOpen(id)` from all four. This is why (d) is wrong: no person on any platform wants two windows whose listings go out of date against each other.

## Worked example 2: "Extract Here" on a link in Downloads

`~/Downloads/set.zip` is a link to `/mnt/share/set.zip`, which is open, by "Open Anyway". The file manager's verb sends `~/Downloads/set.zip`.

- **Today:** `thing_at` finds nothing, and so the job is refused again although the person has decided that question. `0044` amendment 6 records exactly this.
- **With identity and no `named`:** it is the open document, and the files land on the share, out of sight. The motion rightly fears this.
- **Here:** `Document { document, named: Some("~/Downloads/set.zip") }`. It is read as it is shown in the window, and extracted into `~/Downloads`.

The four platforms differ only in who sends it (Dolphin's or Files' menu, Finder's, Explorer's). In a window, where no path was named, "beside" stays the document's own folder, as `0042` has it.

If the share is dead, the look gives up after 200 ms, the link counts as a file that is not open, and the job fails in its own words. The window never froze.

## The other points of the motion

- **Meanwhile:** no window. Showing one and taking it back is a flicker that a screen reader announces, and a script would be told `created` of something that is then gone. A late answer is dropped: two windows, once open, are never merged.
- **`open` with a relative path:** that item is refused, `BadSubject`, as `extract` does it.
- **Titles, messages:** the path first opened, without `/.nofollow/`.
- **Tests:** `FileSightings` is plain values. Each row of the table above is a store test on any machine, the macOS and Windows ones included. Only the look needs each system, and it is one small function.

## What it costs

1. **A second step in some opens.** A request can wait while others are served. GNOME's `hold` for an open, now meant for "the turn that follows", must last until the request is served; quitting must refuse what is waiting. This is the real price. It is paid once, in the store.
2. **Up to 200 ms** when an open or asked path does not answer. Otherwise it is small: 1000 `stat`s of cached local files took 0.8 ms here. A network was not measured.
3. **Two windows are still possible**: slow shares, hard links, and a portal's path beside the file's own. The document portal hands out inode numbers of its own ([source](https://github.com/flatpak/xdg-desktop-portal/blob/main/document-portal/document-portal-fuse.c)). Every failure falls on the side that exists today, and none of these brings a wrong archive forward.
4. **`0044` is amended**: its `OperationThing`, its amendment 6, and the sentence in `OperationSubject::Files` that a file counts as open "only if it is named as its location is". I name this as a conflict; the ruling should say so.

## Objections

**"It is rare; write the path down (a)."** Links are rare. `/.nofollow/` is not, and it does not go away by being documented. The likely substitute, stripping it for comparison, is a text rule for one system that solves neither capitals nor links, and `0006` has already said that text will not do.

**"Resolving is simpler, and Kate does it (b)."** It asks the disk as well, so it has the same second step and the same dead share, which is why Kate exempts slow mounts. For that price it misses bind mounts, and a resolved path that is *kept* goes stale as an identity does.

**"The listing opens the file anyway; let it say."** By then the window is there and the script has its answer.

**"Somebody may want two windows."** Of one archive there is one listing and one selection in this design. A second view of a document is a feature to declare, not something to be had by knowing a second path.

**"A race: the file changes after the look."** Yes, for milliseconds. The result is a wrong window, not wrong data: a job still checks `JobArchiveFingerprint`.

## For whoever builds M5.A

`rename` onto a path that is a symbolic link replaces the *link*. A document opened by one must commit to what the link leads to, or the first edit turns the link into a second archive. I found no ruling on it. It is needed whatever is decided here.

## Not verified

Nothing was run on macOS or Windows: not whether `stat` gives one inode for a `/.nofollow/` path and the plain one, and not the FAT index. (The owner's Shortcuts check did call `std::fs::metadata` on such a path, `spikes/macos/s3-intents/src/main.rs:118`, and is recorded as having "worked"; the size it returned is not written down.) Both belong in the hosted runners' checks before M8. If `stat` fails there, `fileResourceIdentifierKey` replaces it inside the one function, and nothing above it changes.
