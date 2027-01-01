# Decision 0068: A job is called by the name it was asked for by, opens that same path, and is held to the place of its document

## Status

Decided 2026-12-31; litigated (motion 66; briefs `briefs/66-for.md`, `briefs/66-against.md`). A synthesis.
From the brief for: the name, one path in `JobWork`, and part 2. From the brief against: a job must not read another archive than the document it belongs to, and says so truthfully. How that is kept, by *holding* the one path to the document's place and not by choosing between two, is the judge's.
Amends `0065` section 1, `0066` sections 2, 4, 5 and 7, and `0060` "Consequences". Built on 2027-01-01 (M4.L): "Amendments", 5 to 7.

| The motion asks | Ruling |
|---|---|
| (a), (b) or (c) | (a), the name by which it was asked for. A request that named no path has the document's |
| Does the refusal follow the job? | they have the same name, as the refusal has today |
| May the shown path and the opened path be two? | No. But the opened one must still lead to the document's place, or the job stops |
| Part 2 | `{name}` in a refusal's `line` is C21's; `0060` gets a pointer |

## Decision

### 1. The name

> **A job, its failure and its refusal say the name by which the request named the archive. If the request named none, because it was made in the archive's window or serves the document itself, that is the document's own.**

- `JobWork::archive` and `StoreJobState::archive` stay one field each. No realiser chooses between names, and none gets a second one.
- The archiver's `archive_of` gives, for `Document { document, named: Some(path) }`: the document, `File(path)`, and no `DocumentReach`. For `named: None`: as now.
- A listing, also one that the store repeats, has the document's location, as now.

The documentation of `JobWork::archive`: "What it works on, by the path that the request named; the document's own if it named none. It is what the worker opens and what a person is told. In a plan's words this is `{worked_on}`. Which archive it *is* says `document`."

### 2. The job is held to the place

> **A job that belongs to an open document reads only what is at that document's place. If the path it was given leads elsewhere when the job opens it, the job stops before it reads an entry, and says that.**

This holds for *every* extraction with a document, by whichever name. A job from the window of a document that was itself opened by a link has the same hole.

**The app states nothing new.** The place is something that the executor adds, as it adds the seal:

```rust
// diogenes-store: open.rs, application.rs
impl DocumentPlace { pub fn as_path(&self) -> &Path; }
impl StoreView<'_> {
    /// `None`: still being asked for, or not found (0066).
    pub fn place(&self, document: DocumentId) -> Option<&DocumentPlace>;
}

// apps/archiver/core/src/job_preparation.rs: copied in `start`, in the same turn as `known`
pub place: Option<DocumentPlace>,

// diogenes-job-proto/src/spec.rs
Extract {
    archive: JobWirePath,
    fingerprint: Option<JobArchiveFingerprint>,
    /// Where `archive` led when the job was asked for, as the system resolves it (0066, 0068). Compared, never
    /// opened. `None`: it belongs to no open document, or that one's place is not known.
    held_to: Option<JobWireOsString>,
    /* selection, destination: as now */
}

// diogenes-job-proto/src/error.rs
/// The path leads to another file than the document that the job belongs to (0068). Nothing was read or written.
ArchiveLeadsElsewhere { archive: JobWirePath, held_to: JobWireOsString, found: JobWireOsString },
```

**In the engine** (`pipeline/extract/mod.rs`), in this order:

1. `LocalArchive::open`, as now. A path that is gone fails here, in the words there are.
2. If `held_to` is there: resolve `archive`, marked as a system call on it, as `commit/archive_place.rs` does. Another place: `ArchiveLeadsElsewhere`.
3. `is_as_listed`, as now. It keeps the case it is for: other bytes at the same place.

If the system does not resolve the path, though it opened it, the job goes on, with the diagnostic `GuaranteeDegraded`: "whether the archive is still the one that is open could not be found out". The fingerprint is then the guard, where there is one.

**The resolving function** of `0066` section 4 (with macOS' `/.nofollow` and its fallback) is written in `diogenes-job-engine` and is public. `FilePlaces` in `diogenes-job-host`, which has the threads and the patience, calls it. Both sides must resolve alike, or a job would stop for nothing.

**What is said** (`failure.rs`; if M8.Both-g was first, in `0060`'s form):

- `what`: "This name leads to another file now than to the one that was opened, so nothing was done with it."
- `to`: the archive, as in the other failures.
- `remedy`: "To use the file that it leads to now, open that and try once more."
- The two places go into the diagnosis for the log, and not to a person.

The job does **not** go on by the document's own path instead. That is Deferred 1.

### 3. An alert over a window with another name

Stays as it is: "Failed to Extract “latest.zip”" may stand over "backup-2026-12-27.zip". No sentence is added for it now (Deferred 2).

### 4. Part 2

C16 goes on asking that the four messages are there and say what was not done. That `{name}` is in `line` is asked by C21 as what the slot needs. No plan is judged differently.

### 5. Tests

- **Archiver core:** extract by a link while the target is open: the job's `archive` is the link, its `document` the open one, its `held_to` the place. The same with the two names exchanged. In the window: the document's location. A file that is not open: no `held_to`.
- **Names:** the job, its failure and its refusal say the link's name.
- **Engine:** a link moved before the job begins, *without* a fingerprint: `ArchiveLeadsElsewhere`, and nothing in the destination. The same *with* one: that error, and not `ArchiveChangedSinceListed`. Another file renamed over the same place: `ArchiveChangedSinceListed`, as now. No `held_to`: the link is followed.

### 6. The amendments, one dated entry each, appended

- **`0065`, section 1, `{worked_on}`:** "It is the name of the path that the request named, and the document's own if it named none (0066, `named`; 0068). So is `{name}` in the `line` of a refusal that is about a file. `{document}` is the document's own. The two may differ in one window."
- **`0066`, section 5:** "The job is called by the link and opens the link: `JobWork::archive` is the path that was named. It is held to the document's place, and stops if the link leads elsewhere by then (0068)." **Section 2:** "`DocumentPlace` is also given to a job, to be compared there, and is in the log if it differs." **Section 4:** "The resolving function itself is in `diogenes-job-engine` (0068)." **Section 7:** the tests above.
- **`0060`, "Consequences", `0045`:** "That `{name}` is in `line` is asked by C21 since 0065, as what its slot needs. C16 goes on asking for the four messages and for what they say."
- **`docs/roadmap.md`, M4.L:** "Not said there" goes; "0068" comes in, with `spec.rs`, `error.rs` and `failure.rs` of `diogenes-job-proto`, `job_preparation.rs` of the archiver, and `pipeline/extract/` of the engine under what it owns.

## Why

**The name was not in dispute.** Both briefs have the one that was asked for. It is what the person clicked, what a refusal of the same gesture says already, what the folder will be called, and in a notification or in Plasma's list it is all there is. Two names selected together are two jobs (`0044`), and only this tells them apart.

**What is opened was in dispute, and the brief against is right about the fault.** `0066` says that the open archive "is extracted as its window shows it". With the motion's amendment a link that moves while the job waits breaks that:

- *Listed to its end:* the fingerprint stops it, and then says that "the archive has been changed", over a window whose archive has not been, and advises closing and opening that one.
- *Still being listed:* there is no fingerprint, and another archive is extracted into the person's folder and reported as a success. The motion and the brief for both concede this. "Rare" does not carry it. The owner's rule is that errors are not swallowed, and here the app has established which file is meant and could know that it is reading another.

**Why not two paths.** The brief against would give the host both and take whichever still leads to the place. It works, but:

1. It covers only requests that came by a second name. A window opened by `latest.zip` and extracted from by its own button has one path and the same hole.
2. It needs a field in two public store types, a type for names, a type for the wire, and a rule for what is opened. Holding the path needs one optional value, which no app and no realiser sees.
3. With two, what the heading names and what the typed error names can differ. The brief for is right there.
4. It asks in the host and opens in the worker. The engine can ask right after it has opened, so what is left of the race is smaller, and a disk that hangs is dealt with as at the open itself.

**Why not simply always open the document's path.** It would be one line, and wrong. That path was looked at when the window was opened, perhaps yesterday; the one that was named was looked at for this request. If the window came by the link and the link has moved since, somebody who names the *file* would get the other archive without any queue at all.

**Why stop, and not go on.** For somebody who asked for `latest.zip` and whose `latest.zip` is a newer file by now, both are defensible. To stop is true, writes nothing, and leaves the choice to them.

**Why no sentence that ties the two names together.** The one proposed, "“latest.zip” is open here as “backup-2026-12-27.zip”", speaks of now, and would be false in the very case that the brief is about, once the link has moved. Whoever sees the alert made the gesture on that name. And waiting costs nothing: the realiser has both values already, the job's `archive` and the document's location, so it can be added without a change of type.

## What was checked

2026-12-31. macOS and Windows were not used; our app was not run.

**In our code** (read)

| Claim | Found |
|---|---|
| The job opens the path that is shown | yes: `wire_path(&work.archive)` in `job_preparation.rs`, then `LocalArchive::open` in the engine |
| Without a listing to its end there is no fingerprint, and nothing stops the job | yes: `archive_state` is `None` without a seal; `is_as_listed` returns `Ok` for `None` |
| It is opened after the queue; four at work, one on a slow device | yes: `scheduling.rs`, `config.rs` |
| The words that a moved link gets today | as the brief against quotes them (`failure.rs`) |
| A refusal of one of several files has the name asked for | yes: `asked_for` in `answering.rs` |
| A repeated listing has the document's location | yes: `relisting.rs` |
| C16's "one cause would have two names" | in GNOME, macOS and Windows, as the brief for says; not in KDE's |
| The engine resolves an archive already | yes: `commit/archive_place.rs`, before it replaces one |
| `0060` and `0002` amendment 58 on C16 and C21 | as the motion quotes them |

**By experiment** (Rust, ext4; `litigation/66judge/hold.rs` in the session's scratch directory: open, resolve, compare, on plain files)

| Tried | Seen |
|---|---|
| the link not moved | the document's file is read |
| moved, no seal, not held, as the motion has it | **the other file is read, and nothing says so** |
| moved, held | stopped |
| window opened by the link, link moved, request names the file | by the named path the right file; by the document's path the other one |
| another file renamed over the same place | not stopped by the place: the fingerprint's case |
| the link removed | "No such file", from the open |

**In sources** (fetched again)

- Files 50.5: "Extracting “%s”" and "There was an error while extracting “%s”." with `get_basename`, which asks for `standard::display-name` ([nautilus-file-operations.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L7742)). `gio info` for a link and its target gives each its own display name and one `id::file`, as the brief for found.
- Ark 26.12.0: "Extracting Files", "Source archive", with `url.toLocalFile()` as given ([batchextract.cpp](https://github.com/KDE/ark/blob/v26.12.0/app/batchextract.cpp#L102)).
- Kate 26.12.0: `openUrl` returns the document that is open ([katedocmanager.cpp](https://github.com/KDE/kate/blob/v26.12.0/apps/lib/katedocmanager.cpp#L146)).

None of the three has our case: an open window and a job by another name. Finder and Explorer are unknown still.

**Where the briefs were wrong**

- *For:* "The guard exists already." Only where the document was listed to its end; its own cost 2 says so.
- *Against:* that "to what" is wrong in today's failure. The heading names `latest.zip`, and that is what leads elsewhere. What happened and what to do are wrong.
- *Against:* that its alternative added later "would change a public type". So for its paths, not for its sentence.
- *Against:* its sentence is taken for safe because it does not say "is a link to". "Is open here as" is false after a move all the same.
- *Motion:* "No text says it in one sentence, and none says otherwise", so a mend. True of the name. For what is opened, `0066` section 5 does say otherwise.

## What the losing side got right

- **The brief against found the fault**, and its test is the one that matters: a job must not open another archive than the document it belongs to.
- **Its job goes on where ours stops.** After "Extract Here" on a link that has moved, the person gets a failure and not the files that the window shows. The same for a mapped drive that is gone while the share still answers. If that is met in practice, its two paths are the next step, and `held_to` is what they would be compared with.
- **Two names in one window with nothing between them is a real puzzle,** all the more when the alert is found an hour later.
- **The brief for: one path is one truth.** Heading, typed error and log speak of the same file.

## Consequences for other areas

- **M3.AL:** fills `{worked_on}` from the job, as planned. Nothing waits for this.
- **M4.L** builds sections 1, 2 and 5 with `0066`. It touches `diogenes-job-proto` and the engine now, so it is not to run beside a package that changes `JobKind` or `JobError`.
- **M5.A:** adding and deleting take `held_to` too. To *change* the wrong archive is worse than to read it. `0066`'s sentence that `JobArchiveFingerprint` catches a changed link is true only of an archive that was listed to its end.
- **M8.Mac, M8.Win:** the job's name comes from `StoreJobState::archive` and from nothing else. Whether both sides resolve alike is part of `0066` Deferred 1 and 2, now also between the app and its worker.
- **Scripts:** a new typed error, `ArchiveLeadsElsewhere`.
- **`diogenes-job` on the command line:** `held_to` is `None`; there is no document.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. Whether the job should go on by the document's own path** when the named one leads elsewhere or is gone | somebody who meets `ArchiveLeadsElsewhere`, or a drive letter that went away, and expected the files | it stops and says so |
| **2. Whether the alert needs a sentence for the other name** | M4.L's builder makes the folder unwritable, extracts by a link, and keeps the screenshots of GNOME's alert and KDE's box; the owner, or a reader who was not told, says which archive it is about | none. If one is added, it must stay true after the link has moved |
| **3. A listing whose path leads elsewhere by then** (the archive is listed again in a window that was opened by a link) shows another archive in that document | a motion of its own, before anything offers to list again by hand | as built |
| **4. What Finder and Explorer call it** | a look, on M8's machines | the rule above |

## Revisit if

- `ArchiveLeadsElsewhere` is seen where nobody moved a link: the two sides resolve differently. Then compare fresh identities of the two files instead.
- `GuaranteeDegraded` for this is common on some system: there the check does nothing.
- Somebody takes an alert to be about another archive than the one it is about.
- An app that is not an archiver has jobs on a document that are *meant* to follow a link.

## Amendments

Nothing above this heading was changed.

### 2026-12-31: by motion 70 (a mend, not litigated; built on 2027-01-01: M4.L)

Section 2 states its rule for "*every* extraction with a document" and gives `held_to: None` to a document whose place is not known, so that such a job would run unheld and nobody would hear of it. Motion 70 found that `0066` section 3 and this record's own sentence about a path that the system does not resolve decide the case. It was not litigated; whoever disagrees takes the motion up.

1. **Section 2, in place of `held_to: Option<JobWireOsString>`:**

   ```rust
   /// What `archive` has to lead to when the job opens it (0068).
   pub enum JobArchiveHold {
       /// It belongs to no open document.
       NoDocument,
       /// Where the document is, as the system resolves it. Compared, never opened.
       To(JobWireOsString),
       /// It belongs to a document whose place could not be found out, and why. The job goes on and says so.
       PlaceNotFound { because: String },
   }
   ```

   With `PlaceNotFound` the engine goes on after it has opened the archive, with the diagnostic `GuaranteeDegraded` that it has for a path that the system does not resolve, and the reason after it. `StoreView::place` gives which of the three it is, *still being asked for* among them, and not an `Option`. A specification is never made while the place is still being asked for (`0066` amendment 6).
2. **Section 2, "if M8.Both-g was first, in `0060`'s form":** the form of `JobFailure` is M8.Both-f's (`0060` section 6). Read "M8.Both-f".
3. **Section 5, more tests:** in the store, with `PlacesFound` given by hand: an extraction from the window while the place is asked for starts when it is in, and is held; with no answer it starts and has `PlaceNotFound`; a second request, for another document whose place is known, does not wait. In the engine: `PlaceNotFound` leaves one diagnostic, `NoDocument` none.
4. **Not decided here:** whether a person, and not the log alone, is told that a job was not held. The log is what `0068` gives the like case in its engine, and this mend goes no further.

### 2027-01-01: by M4.L, as built

5. **Section 2, what a job with `NoDocument` does (as ruled):** it follows the link and says nothing. The diagnostic for `PlaceNotFound` comes once, after the archive was opened.
6. **Section 1 (fills a gap):** if a document is read again because somebody opened it by another path, the listing goes by the document's own path. It serves the document and is called by its name.
7. **Deferred 2, the pictures:** `docs/milestones/m4/gnome-by-a-link-failed.png` and `kde-by-a-link-failed.png`. Both say "latest.zip" over a window that is called "backup.zip", and nothing on either says that they are one archive. Whether that needs a sentence is the owner's, or a reader's who was not told. No gesture in the app leads there yet: an extraction that names a file that is open comes from a script or a file manager's verb, and the pictures are of the example that `verify` has for refusals, which does as a verb will.
