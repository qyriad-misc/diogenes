# Decision 0066: A document is a place: the path as the system resolves it, found out off the UI thread before an open is decided

## Status

Decided 2026-12-27; litigated (motion 64; briefs `briefs/64-for.md`, `briefs/64-against.md`). A synthesis, nearer to the brief against: its *resolved place* is what is compared.
From the brief for: the store asks by an `Effect`, most first opens do not wait, and an operation on a file hears both which document it is and by which path it was named.
Amends `0006` (D4 row 1, and "by file identity" in the owner's check), `0044` (`OperationThing`, section 3.3, amendment 6) and the documentation of `DocumentLocation`. Settles `0029` Deferred 4 for `open`. Built on 2027-01-01 (M4.L): "Amendments", 9 to 18.

| The motion asks | Ruling |
|---|---|
| 1. Which option | (b), completed; on all four platforms alike. The table in section 1 |
| 2. Who asks, how long, and meanwhile | the store, by an `Effect`; 1 s at most; no window meanwhile. Not asked first if there is nothing to compare with |
| 3. "Beside", for whoever came by the link | the folder of the path that *this request* named |
| 4. Replaced at the same place; an identity used again | the same document, as now; cannot happen, since no identity is kept |
| 5. What `open` answers | `AlreadyOpen` or `Created`, by place. A relative path is that item's `BadSubject` |
| 6. What is shown | the path as given, without `/.nofollow` |
| 7. What is remembered | nothing on disk |
| 8. Tests | places are values; section 7 |

## Decision

### 1. The rule

> **Two files are one document if the system resolves both paths to one place. If it did not say for either of them, they are one if the paths as given are equal. Otherwise they are two.**

| Opened again by | |
|---|---|
| a symbolic link, `..`, `/.nofollow/`, other capitals where the disk does not mind them | the same document |
| the same path, and another file is there now (saved by us or by others) | the same document; its listing is out of date, as now |
| the same link, which leads elsewhere now | **another** document. Today it is the old one |
| a hard link | another, on purpose: an edit replaces one of the names |
| a bind mount, or a share mounted twice | another; a limitation |
| a portal's path and the file's own (Flatpak) | another; a limitation |
| a path that is not answered for in time | as given: at worst a second window, with a diagnostic |

If several documents fit, the oldest answers. Two that are open are never merged. There is no way to ask for a second window on one place; that would be a feature to declare.

### 2. The types, in `diogenes-store`

```rust
// open.rs. `DocumentLocation::File(PathBuf)` stays the path as given: it is what is opened, shown, and has a folder beside it.

/// Where a file is, as its system resolves and spells it: no link, no `..`, the stored capitals (0066).
/// For comparing only. Never opened, never shown, never written down, and nothing is put beside it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentPlace(PathBuf);
impl DocumentPlace { pub fn as_resolved_by_the_system(path: PathBuf) -> Self; }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceNotFound {
    /// Nothing is there. No diagnostic: whoever opens it says so.
    NothingThere,
    /// The disk did not say within the patience, or too many others are still being waited for.
    NoAnswerInTime,
    /// The system refused, in its words.
    Refused(String),
}

pub enum Effect { /* … */
    /// Post exactly one `PlacesFound` for it, within `patience`, whatever the disk does.
    FindPlaces { search: PlaceSearchId, files: Vec<PathBuf>, patience: Duration },
}
pub enum Message { /* … */
    /// In the order of `files`.
    PlacesFound { search: PlaceSearchId, places: Vec<Result<DocumentPlace, PlaceNotFound>> },
}
pub enum StorePlatformRequest { /* … */
    /// An `OpenRequested` that had to wait has been served, or refused (`NotOpen`), item by item.
    OpenServed { items: Vec<(DocumentLocation, OpenedDocument)> },
}
pub struct StoreTuning { /* … */ /// 1 s, a number of this ruling's.
    pub place_patience: Duration }

// application.rs; 0044's type, amended.
pub enum OperationThing<'a> {
    Application,
    Document {
        document: DocumentId,
        /// The path by which this request named it, if that is not the document's own. What is put
        /// beside it, or named after it, goes by this one.
        named: Option<&'a Path>,
    },
    File(&'a Path),
}
```

`DocumentState` gains its place: still being asked, found, or not found. `OpenLocations` keeps files by place and by given path, and `Nested` as now.
**One function**, `document_for(given, place)`, applies section 1; `open_document` and `thing_at` both call it. `StoreView::document_at(location)` stays an equality of what is given, and its documentation says that it does not answer "is this open already?".

### 3. When the store asks, and what waits

1. **An `OpenRequested` for one file while no file is open** is served at once. The document's place is asked for afterwards. So is any request for `Nested` alone.
2. **Any other `OpenRequested`** waits for the places of all its files. An equal path is no reason not to ask, since a link may lead elsewhere now.
3. **`OperationRequested` with `Files`**, and an action that performs one, waits likewise when it is about to be performed, unless no file is open. The question that "Extract To…" asks first (`0044` section 4) does not wait: its beginning folder comes from the path alone.
4. A request is also held until the places of open documents that are *still being asked for* are in, so that two quick double clicks make one window. Each of those has its own limit already.
5. **Requests do not wait for one another.** One on a dead share holds up no other. When a request is served, it is compared with what is open then; within it, items go in order, so a file and a link to it in one request are one document.
6. A waiting request keeps its origin, its `beside` and its `ReplySlot`. Quitting refuses it with `refused_while_quitting`. If the document it was asked beside has closed, that is as now.
7. A place is asked for again only after `DocumentFileEvent::MovedTo`. **Not after a save**: the place is the same.
8. `NoAnswerInTime` and `Refused` write a diagnostic that names the file and says that it may be shown in a second window.
9. **A relative path** in an `OpenRequested`, from whomever, is that item's `BadSubject`, "Give the whole path", before anything is asked.

### 4. Who finds out: `diogenes-job-host`, new module `places`

`FilePlaces::find(files, patience, answered)`, wired to the effect in `archiver-core`. It is built like `DeviceQuestions` in `device.rs`: threads that nobody waits for beyond the patience, at most four that have not come back, and a path that is still stuck is not asked again but answered `NoAnswerInTime`. M5.A uses the same resolving function for `0032` item 12.

| | How a path is resolved |
|---|---|
| GNOME, KDE | `std::fs::canonicalize` |
| Windows | `std::fs::canonicalize`, that is `CreateFileW` without access and `GetFinalPathNameByHandleW`. Its `\\?\` form is only ever compared |
| macOS | **for the key only**, the leading `/.nofollow` is taken off, then `std::fs::canonicalize`. If that is refused, open the path exactly as given and ask `fcntl(F_GETPATH)`. The file itself is always opened by the path as given |

We fold no capitals ourselves on any system. Kate's exception for mounts marked slow is not taken over: Kate asks where its window waits, and here nobody does.

### 5. "Extract Here" on a link to an archive that is open

`~/Downloads/set.zip` leads to `/mnt/share/set.zip`, which is open by "Open Anyway". The verb sends the link. The app gets `Document { document, named: Some("~/Downloads/set.zip") }`:

- it is extracted **as its window shows it**, so what the person decided there holds;
- the files go **into `~/Downloads`**, and what is named after the archive is named after the link;
- the document's `DocumentReach` is about its own folder, so with `named` the app calls `folder_beside(None)`;
- the item answers `AlreadyOpen`, the same as `open` would say of that path.

With the window closed the destination is the same. In a window nothing was named, and "beside" is the folder of the path the document was opened by (`0042`).

### 6. The realisers

- **What is shown** (title, messages, recents) is the path as given. On macOS one function makes the shown form, without `/.nofollow`.
- **GNOME:** `opening`, the application's hold, lasts until the store has created the document or said `OpenServed`. KDE likewise does not end the program while an open waits.
- **macOS, `0006` D4 row 1:** the read-back after `dispatch` may find nothing *yet*. The override keeps the completion handler and calls it on `OpenServed`: `Created`, go on to `super`; `AlreadyOpen`, complete with that `NSDocument` and "was already open", without `super`; `NotOpen`, `NSUserCancelledError` as now. It does not rely on `NSDocumentController`'s own matching of URLs.

### 7. Tests

In the store, on any machine, with `PlacesFound` given by hand: a link; a link after its target was replaced; a link that leads elsewhere now; other capitals; a hard link; no answer, by the same path and by another; two files of one request that are one place; two quick requests; a stuck request that does not hold up the next; quitting while one waits; a first open that does not wait; an extraction by a link while the target is open, and closed; a relative path.
In `places`, on each system's CI: `..`, a link (where one can be made), a file that is not there; capitals on Windows and macOS; a stuck path and the limit of four, with a resolver that never answers.

## Why

**What the app does with a location is about a place.** The title names it, files go beside it, and M5.A will replace *what is there*. Two paths should be one document exactly when an edit by either changes the same thing. An inode answers a different question, "are these the same bytes now?".

**Most of the brief against does not touch the brief for.** Used-again and stale numbers are fatal to the strawman, which keeps an identity. The brief for keeps none and compares two fresh looks. That is a sound design, and four things decide against it:

1. **It cannot see that a link leads elsewhere now.** It keeps only the path, and takes equal paths for one file. Opening "latest.zip" would show yesterday's archive. That is the wrong archive, not one window too many.
2. **Every look asks about every open document.** One of them on a share that died makes opens of local files wait. A place is known once, and an open asks only about what was named.
3. **It has to serve requests one at a time**, since a look depends on what is open. With places a request depends on its own files, so a stuck one stands alone.
4. **It works on formats that have no identity**, or an unsteady one.

What it does better is the bind mount. That is one rare second window.

**Why the store asks, and not whoever opens.** The brief against has the places come with the request. Then four realisers, the panel, drops and scripts must each remember to; one that forgets gives a second window and says nothing. `0003` forbids the store the disk and tells it to ask by an `Effect`.

**Why `named`, and not "leave `0044` amendment 6 alone".** Else `open` says of a path "already open" and `extract` says of the same path "not open", and a person who chose "Open Anyway" is refused in Downloads. The fear behind leaving it alone, files on a share out of sight, is met by saying the path.

**Why 1 s.** Most opens wait microseconds. A disk that has to wake may take longer than the 200 ms of the brief for; at the 2 s of `0032`, where no one is watching, a double click would seem lost. It is adjustable.

## What was checked

2026-12-27.

**By experiment**, ext4, in a scratch directory:

| Tried | Seen |
|---|---|
| create, delete, create | the inode was used again 100 times in 100 |
| a link, `sub/../a.zip`, a hard link | one device and inode for all; `realpath` makes one of the first two and keeps the hard link apart |
| a bind mount | one device and inode, two paths by `realpath` |
| another file renamed over `a.zip` | the inode changed, also through the link; the hard link kept the old one; the resolved path stayed |
| `std::fs::canonicalize`: a link pointed elsewhere; a file replaced; a missing file | another place; the same place; an error |
| 1000 of them on one cached local link | 2.1 ms |

**In sources** (fetched):

- Rust's `canonicalize` is `realpath` on Unix, and on Windows an open with no access and `GetFinalPathNameByHandleW` ([unix.rs](https://github.com/rust-lang/rust/blob/main/library/std/src/sys/fs/unix.rs), [windows.rs](https://github.com/rust-lang/rust/blob/main/library/std/src/sys/fs/windows.rs)).
- `GetFinalPathNameByHandleW` returns the path "when a path is fully resolved". On SMB it asks for each component, and fails with `ERROR_ACCESS_DENIED` if one may not be read ([Microsoft](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew)). That is a `Refused` here.
- "The file ID of the replacement file, not the replaced file, is retained"; file IDs may be used again, and on FAT they can change ([Microsoft](https://learn.microsoft.com/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information)).
- Apple's `realpath` goes component by component and puts in each one's stored name, "matters on case-insensitive filesystems" ([realpath.c](https://github.com/apple-oss-distributions/Libc/blob/main/stdlib/FreeBSD/realpath.c)). The kernel takes `/.nofollow` off only at the head of a whole path ([vfs_lookup.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_lookup.c), `lookup_check_for_resolve_prefix`). So plain `realpath` should fail on such a path, as the brief against infers.
- For a file with hard links the kernel's cached name "may be stale", and it asks the file system for one ([vfs_cache.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_cache.c), `build_path`). So `F_GETPATH` may name another link than the one opened. Hence it is second here, and not first as in the brief against.
- The document portal's inode numbers are a hash of the backing file *and* the document's and app's ids; `user.document-portal.host-path` exists ([document-portal-fuse.c](https://github.com/flatpak/xdg-desktop-portal/blob/main/document-portal/document-portal-fuse.c)). It answers the motion's open question: neither inode nor `realpath` unites the two paths.
- Kate resolves with `canonicalFilePath`, except on mounts marked slow ([ktexteditor_utils.cpp](https://github.com/KDE/kate/blob/v26.12.0/apps/lib/ktexteditor_utils.cpp#L363)).

**In our records:** `0008` amendment 69 and `0032` item 12 say what the brief against says of them.

**Not run:** anything on macOS or Windows; Kate or any other app; a network share; a portal; the types above in the store.

**Misstatements and gaps.**

- The brief for: "I found no ruling" on committing to an archive that is a link. `0008` amendment 69 rules it: what it leads to is replaced and the link stays.
- The brief for: an open "race" has only milliseconds. That is so of a file, but its rule that equal paths need no look also hides a link that was changed at any time since the open.
- The brief against: "`open_document` keeps its signature, so no app changes". An app's code may not change, but the intents gain a field, and every caller of them does.
- The brief against rests capitals on a stick on the resolved name, and says itself that this was not run on exFAT. Microsoft's page does not promise it either: Deferred 2.

## What the losing side got right

- **The question belongs to the store, as an `Effect`**, with a queue and a first open that does not wait. Adopted, less the queue's order.
- **`named`.** Adopted whole; it is the best answer to the motion's point 3.
- **Two looks at one moment have no memory to go wrong.** A place is remembered, and is wrong when a *folder above* the file is renamed and nobody tells us. Then a second window opens. If places turn out to go stale often, its design is the one to take.
- **Only an identity unites a bind mount**, and one share mounted twice.
- **Hard links apart**, for the reason that both briefs found by themselves.

## Consequences for other areas

- **`0006`, the owner's check:** "by file identity, not by comparing path text" now reads "by the place the system resolves it to". Its finding stands: the text that a caller gives does not decide, and the path is passed through untouched. D4 row 1 as in section 6.
- **`0044`:** amendment 6 is void. In section 3.3, "Then `document_at`" is `document_for`. The documentation of `OperationSubject::Files` loses "only if it is named as its location is". The archiver's small function that turns `about` into a location and a reach learns `named`.
- **Documentation** to correct: `DocumentLocation`, `ArchiverComposition`.
- **Who builds it:** one package in the store, `diogenes-job-host` and `archiver-core`, with the two Linux realisers, before M4.A's `open`. Done when section 7's store tests pass, and `verify gnome` and `verify kde` open an archive and then a link to it and see one window.
- **M4.A:** a remote `open` or `extract` may wait up to 1 s before anything is done.
- **M5.A:** resolves with the same function, commits as `0008` amendment 69 says, and need not tell the store of a new identity. A link that was changed since the open is caught by `JobArchiveFingerprint`.
- **M8.Mac-c:** the kept completion handler. **M8, both:** the checks below.
- **M9 (Flatpak):** a file from the portal and the same from a script are two documents, unless Deferred 3 is taken up.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. macOS: does the key come out the same** for `/.nofollow/Users/…/A.zip`, `/Users/…/a.zip` and a link; may a file from Shortcuts be resolved without its prefix; what does `F_GETPATH` give | a test on the hosted runner; the Shortcuts part by the owner's check, before M8.Mac-c | section 4, with its fallback |
| **2. Windows: stored capitals on exFAT and FAT32**, and on a share | a test on the hosted runner with a formatted virtual disk, before M8 opens files | `canonicalize`. If it keeps the caller's capitals there, each component's stored name is read from its folder, inside the same function |
| **3. Uniting a portal's path with the file's own** by `user.document-portal.host-path` | M9, in a real Flatpak: can the app read it, and what does a script hand us there | two documents |
| **4. Whether 1 s is right** | a share that is slow and one that is dead, with somebody watching | 1 s |

## Revisit if

- People meet two windows of one file through bind mounts, double mounts or renamed folders. Then compare fresh identities as well, as the brief for has it.
- Deferred 1 fails both ways. Then macOS compares `fileResourceIdentifierKey` inside `places`, for paths with the prefix.
- A second view of one document is wanted.
- Diagnostics of `NoAnswerInTime` are common on disks that are well.

## Amendments

Nothing above this heading was changed.

### 2026-12-31: by 0068 (built on 2027-01-01: M4.L)

1. **Section 2, `DocumentPlace`,** "For comparing only. Never opened, never shown, never written down": it is also given to a job, to be compared there, and is in the log if it differs (0068 section 2). For that it has `as_path`, and `StoreView` has `place`. It is still never opened and never shown.
2. **Section 4, who finds out:** the resolving function itself, with macOS' `/.nofollow` and its fallback, is in `diogenes-job-engine` and is public (0068 section 2). `FilePlaces` in `diogenes-job-host` calls it, with its threads and its patience as ruled. App and worker must resolve alike, so Deferred 1 and 2 are now also about the two of them.
3. **Section 5, one more bullet:** "The job is called by the link and opens the link: `JobWork::archive` is the path that was named. It is held to the document's place, and stops if the link leads elsewhere by then (0068)."
4. **Section 7** has the tests of 0068 section 5 as well: in the archiver's core, of the names, and in the engine.
5. **"Consequences", M5.A,** "A link that was changed since the open is caught by `JobArchiveFingerprint`", is true only of an archive that was listed to its end. Adding and deleting take `held_to` too (0068, "Consequences"). The old text stands as history.

### 2026-12-31: by motion 70 (a mend, not litigated; built on 2027-01-01: M4.L)

`0068` holds a job to its document's place and did not say what happens when that place is not known. Motion 70 found that this record and `0068` decide it between them. It was not litigated; whoever disagrees takes the motion up.

6. **Section 3, item 3, one more sentence:** "An action about an open document that starts a job which is held to its place (0068) waits for *that* document's place, if it is still being asked for, when it is about to be performed. It has the limit of item 4 and waits for no other. The question that "Extract To…" asks first does not wait."
7. **Section 3, item 8, one more sentence:** "It says as well that the jobs of that document cannot be held to its place."
8. **Left as it is, and named so that nobody takes it for decided:** item 7, "only after `MovedTo`". Asking for a place once more when a job needs it would be a change and not a mend (motion 70, "Things the advocates should weigh").

### 2027-01-01: by M4.L, as built

What was run, how long a request waits and what a dead share looks like is in `docs/milestones/m4/one-document.md`. What the three systems say of a path is in `docs/research/one-file-by-two-paths.md`.

9. **Section 2, `StoreView::place` (fills a gap):** it gives `Option<&DocumentPlaceKnown>`, with `BeingAskedFor`, `Found(DocumentPlace)` and `NotFound(PlaceNotFound)`, the three that `0068` amendment 1 asks for. `None` is a document that is not open, or one inside another archive, which has no path.
10. **Section 6, the realisers (departs in the means, not in what is ruled):** both ask `StoreView::is_a_request_waiting` and not for `OpenServed`. That is said only of an `OpenRequested` that waited, and the hold is needed too when the last window closes while something else waits. KDE's program ends with its last window, so it holds a `QEventLoopLocker` (`KdeApplication::hold` in the toolkit, which the row does not name). It also shows no empty window while the files that it was started with are looked for. Asked to end from outside, `quit` on the session bus, KDE's app lets go: a window that came a second after everything was closed would be nobody's wish.
    *2027-01-01 (third reading):* **the means are confirmed.** `OpenServed` is said of an `OpenRequested` that waited, and the program has to be held for whatever else waits too; it stays for macOS, whose completion handler waits for it. The reason that its last sentence gives holds for every way to quit and is not carried through yet: whoever quits while something waits may still get its window (section 3, item 6).
    *2027-01-02 (third reading):* carried through by amendment 20.
11. **Section 3, items 2 and 3 (fills a gap):** an operation that takes its files in a parameter and answers for each of them, as our `open` does, waits as an `OpenRequested` does. Other parameters that are files are not asked about.
12. **Section 3, item 3 with amendment 6 (fills a gap):** the store cannot know whether the app will hold a job to a place. So every operation on a document that is declared to answer with a job waits for that document's place. If the document closes meanwhile the request is refused as one on a closed document is.
13. **Section 3, item 9 (fills a gap):** a path that is not whole is that item's `BadSubject` in the operation `open` too, where the archiver says it. The ruling has it for `OpenRequested`.
14. **Section 2, `OpenServed` (fills a gap):** a file that the app opens without the request having named it is compared by its path as it is given, and its place is asked for afterwards.
15. **Section 2, `PlacesFound` (fills a gap):** an answer that does not have one place for each file leaves the diagnostic `PlacesDoNotFit`, and whoever is missing counts as `NoAnswerInTime`. Else a mistake in an executor would have a request wait for ever.
16. **Section 4 (fills a gap):** a path that another thread is out for is given up at once only if that one has been out for longer than the patience; before that the second waits with the first. With all four out for so long, every further file is answered `NoAnswerInTime` at once, a local one too. So with four paths stuck on dead shares nothing is united until one of them comes back, and each such open says so in the log.
17. **Section 3, item 7, as amendment 8 left it:** a place that was not found is never asked for again. A document that was opened while nothing was there, and is read again once the file has come, keeps `NotFound`: another path to it opens a second window, and its jobs are not held, which the log says each time. Built so; a question for whoever takes motion 70's "asking once more" up.
18. **Section 7 for the realisers:** `verify gnome` and `verify kde` have the runs `by-a-link-is-one-window` and `by-a-link-fails`.

**Deferred 4, whether 1 s is right:** still open. Measured: on a local disk a request waits half a millisecond, on a share whose server has gone one second, and during that nothing on the screen says that something was asked for.

### 2027-01-01: by the third reading at the end of M3

19. **"What was checked", "So plain `realpath` should fail on such a path": it does not (corrects it).** On the hosted macOS runner `realpath` *kept* the prefix: of `/.nofollow/private/var/…/Set.zip` it says the same (`docs/research/one-file-by-two-paths.md`). So without a step of our own the path would be another document, and not one without a place. The step that takes the prefix off is needed either way, and section 4 stands.

### 2027-01-02: by the third reading, as built

20. **Section 3, item 6, where quitting only closes the windows (fills a gap):** the item says that quitting refuses what waits, and the store did so for `QuitRequested` alone, which no desktop sends. GNOME's Quit, and `quit` on the session bus of KDE, sent a `CloseRequested`; what waited was then opened when the disk answered. On GNOME a window came back 0.8 seconds after Quit, and stayed. **There is an intent for it now, `CloseEverythingRequested`:** it refuses what waits, as item 6 has it, and closes every document; jobs that outlive windows go on, and what is asked for afterwards is done as ever. It is for Windows' Exit as well (0027 item 5).
    - **Who is told:** whoever called, through the reply, and the log. Not the person: who quits closes everything that could say it, and a notification that something was not opened would answer a question that nobody has.
    - **KDE's first window:** if the app was started with a file that still waits and is then asked to end, it opens no empty window in place of the one that will not come.
    - **Where it does not hold:** if a plan for KDE has `asks_before_closing_several` for `quit` from outside, which no rule of ours has, the windows ask first and nothing is refused, since a person may still say no. Then the app lets go of what waits, as amendment 10 has it.
