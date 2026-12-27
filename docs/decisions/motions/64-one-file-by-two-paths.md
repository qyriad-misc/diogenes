# Motion 64 — Is the same file by two paths one document?

Due before: M4.A's `open`; and before M8.Mac-c, for which `0006` says already that a path will not do

(Raised by the review at the end of M3, `docs/research/m3-rules-and-seams-read.md`, question Q4; the reviewer read and ran nothing, and found no ruling. **There is an open debt in `0006`**, see below. Facts read on 2026-12-27.)

## Question
*An archive is open. Somebody opens it again, through a link on the desktop, or a script names it with other capitals on a Mac, or with `..` in the middle. Does its window come to the front, or does a second one open?*

It needs lasting shape: it says what a document *is* to the store, and `open` of a script answers `already open` or `created` by it.

## What the code does today (read)
- **Equality of the path.** `OpenLocations::at` (`crates/diogenes-store/src/document/mod.rs:169`) is a `HashMap<DocumentLocation, …>`; `DocumentLocation::File(PathBuf)` derives `Eq`. It is asked by `open_document` (`application.rs:1165`) and by an operation on a file, "the document, if that file is open" (`thing_at`, `invocation.rs:357`).
- **Written down, in documentation:** "Two locations are the same document only if they are equal: the store asks the disk nothing, so whoever reports a path reports it absolute and **in the form its platform's file manager would**" (`crates/diogenes-store/src/open.rs:14`). The core's says it plainly: "two ways to write one path would be two documents" (`apps/archiver/core/src/composition.rs:58`).
- **The realisers do the first half only**: `std::path::absolute` (GNOME `shell.rs:164`, KDE `arrivals.rs:34`), which keeps `..` and resolves no link.
- **What follows from two documents of one archive** (inferred): two windows, two listings, and each may start a job. No data is at risk: a job that finds the archive changed since *its* listing stops (`JobArchiveFingerprint`, `0008` §3). But from M5.A on, an edit in one makes the other out of date, and says "changed by something else" of what the same person did in the next window.
- A file that was moved over one that is open has the *same path and is another file*; the older document answers for the place then.

## What has been ruled
- **`0003` D2.6**: the store may not touch the file system; `canonicalize` is a refused call in `archiver-core` (`clippy.toml:36,57`). So whoever finds out does it elsewhere, as an `Effect` or before the intent.
- **`0013`**, "Dispositions": `already open` decides for `Browse`, "bring it forward". How that is known is not said.
- **`0006`, amendment by the owner's check of Shortcuts**: a path from Shortcuts begins with `/.nofollow/`. "Two things follow that **no ruling yet covers, and both need one** before the macOS realiser's open path is written: the path must be passed through untouched, and "is this archive already open?" must be decided by file identity, not by comparing path text."
- **`0021`** item 3.4: "An open that finds its file already open … gives nothing up." **`0020`** item 1.2: opening a document's file again lists it again if it had failed.
- **`0029`** Deferred 4: a relative path in a script's `open` is taken from *our* working folder. Settled for `extract` (refused, `BadSubject`); for `open` it is M4.A's.
- **`0042`** section 1: "beside the document" is the folder of the path that it was opened by.
- The owner has said nothing of it.

## What the platforms do
In `docs/research/one-file-by-two-paths.md`, with links. In short:

| | A link to a file that is open |
|---|---|
| **KDE**: Kate | the same document. Links are resolved, **but not on a slow network mount** |
| **KDE**: Dolphin; Ark | another tab; Ark knows of no other window at all |
| **GNOME**: Files, Text Editor | another: `g_file_equal`, which "does no blocking I/O" |
| **macOS**: AppKit | "whose URL matches". What that means for a link or for capitals: **not verified** |
| **Windows** | no service of the system's; by Microsoft's sample, the name. What Notepad or Photos do: **not verified** |

Each system has an identity to ask for: device and inode; `fileResourceIdentifierKey`; `FILE_ID_INFO`, which FAT and exFAT, and so most sticks, do not have.

## The options
**(a) The path, and written down.** The documentation of `open.rs` becomes the ruling; `..` is taken out by the realisers. macOS strips nothing and gets two windows for a file from Shortcuts.
*Gives* an answer without the disk, as GNOME's own apps have it. *Against:* `0006`'s finding stands unanswered, and on Windows and macOS "Photos.zip" and "photos.zip" are two documents of one file.

**(b) The resolved path.** Links, `..` and, where the system says how a name is really written, capitals. Asked off the thread of the interface, before the intent; `DocumentLocation` keeps the path as given for showing, and gains the resolved one for comparing.
*Gives* what Kate does. *Against:* hard links and bind mounts stay two; the disk is asked before a window can show, and a dead share answers never.

**(c) The same path, or the same identity.** A new `DocumentFileIdentity` (device and inode; resource identifier; file id and volume) beside the location. The path is compared at once, and if it is not known, the identity is asked for as an `Effect`. If the disk does not say within a short time, or has no identities, it is another document.
*Gives* the one answer that is right for all cases in the question. *Against:* a second step in every open; an identity can be used again after a file is deleted; a file that is saved by replacing it has a new one, so the path has to count as well.

**(d) Each platform its own**: the plan says `by_path` or `by_file`, with a `Because`. *Against:* two scripts would get two answers for a reason that no person sees.

## Proposition (a strawman, written to be attacked)
**Option (c), on all four platforms.** Two locations are one document if their paths are equal, or if the system says that they are one file. The store compares and never asks: the identity comes with the location, from whoever opens (off the interface's thread and with a limit), and is absent where it cannot be had. An open by another path brings the document forward and says "already open"; what is *shown*, and what is "beside" it, stays the path by which it was first opened. A relative path in a script's `open` is refused, as `extract` refuses it.

## What a ruling must decide
1. (a) to (d), and for each of: a symbolic link, a hard link, a bind mount, `..`, other capitals, `/.nofollow/`.
2. Where the identity is asked for, how long may be waited for it, and what is so meanwhile: no window, or one that may have to give way.
3. **What "beside" means for whoever came by the link**: "Extract Here" on a link in Downloads to an archive on a share (`thing_at` would make it the open document, whose folder is the share).
4. What a file that was replaced at the same path is, and one whose identity was used again.
5. What `open` answers to a script, and what it does with a relative path (`0029` Deferred 4).
6. Which path the title, the recent documents and messages have; `/.nofollow/` is never shown (`0006`).
7. What is remembered of an identity: nothing on the disk, since macOS' does not outlive a restart.
8. How it is tested without the other systems: the store takes identities as values.

## Things the advocates should weigh
- How often does this happen? A link to an archive is rare; capitals are typed only in scripts and terminals; Shortcuts gives `/.nofollow/` **each time**.
- Whoever opens a link may *want* a second window. Is there a way to ask for one?
- A listing opens the file anyway and could say its identity at no cost. Then the second window is there before it is known that it is one too many.
- Kate's exception for slow mounts was put there for a reason.

## Meanwhile
As built: the path. M4.A refuses a relative path in `open` or leaves it, as `0029` has it.

## Not checked
Nothing was run on any platform: not Kate with a link, not AppKit with capitals. Whether a portal's path in a Flatpak (`/run/user/…/doc/…`) and the file's own have one inode was not looked up; it decides how often this is met there.
