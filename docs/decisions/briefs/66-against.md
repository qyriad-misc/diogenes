# Motion 66, against: the name that was asked for is not the path to open

**Summary.** The proposition gives the right *name* and draws the wrong conclusion from it: because the job is called by the link, "nothing new is stored", so the job also *opens* the link. `0066` rules that such a job extracts the open document "as its window shows it", and a link that has moved on while the job waited makes it extract another archive, or fail with a sentence that is not true. I champion **two values and one sentence**: the job keeps the document's own path and the path that was asked for, opens whichever still leads to the document's place, is called by the one that was asked for, and where its failure stands over a window with another name, one sentence says that the two are one.

*Checked 2026-12-27; code, quotations and the two links read again, and the experiment run again, on 2026-12-31. Our code was read. The only thing run is the experiment below. M4.L is not built, so what "would" happen is reasoned from the rulings and from today's code. No macOS or Windows machine was used.*

## What the proposition gets right

- **The heading has the name that was asked for.** I do not champion (b). `0065`'s reason for having `{worked_on}` at all, `0066` section 5 ("what is named after the archive is named after the link") and the folder "latest" that appears all speak for it.
- **A refusal and a failure of one gesture have one name** (`0030`). That stays.
- **Its platform evidence holds where I looked.** Files 50.5 fills "Extracting “%s”" with the display name of the file it was given ([source](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L7742)), and Ark's batch job shows its source archive ([source](https://github.com/KDE/ark/blob/v26.12.0/app/batchextract.cpp#L102)). But as the motion says, neither has the archive open in a window, so neither has our problem.
- **Part 2 is a pointer.** C21 asks for the argument, C16 for the four messages. I contest nothing there.
- **Opening the named path is not always worse.** If the *document* was opened by the link and the call names the file itself, the named path is the steadier one. So "always open the document's path" would be wrong as well, and my alternative does not say that.

## The question the motion passes over

It lists "whether the path that is *shown* and the path that the worker *opens* may be two" under what a ruling must decide, and its proposed amendment decides it in passing: "`JobWork::archive` is the path that was named … It is also the path that the worker opens."

The motion says that no text says otherwise. For the *name*, I agree. For what is *opened*, two do:

- `0066` section 5: the open archive "is extracted **as its window shows it**, so what the person decided there holds".
- `0044`: "A file that is open is extracted as it is shown there."

By `0066` section 1 a link that leads elsewhere is **another document**. A job that carries `document: Some(D)` and opens what is by then not D breaks that promise. And `0065` has the rule for it: "Two values that can differ have two names." The proposition keeps one field for "what do we call it" and "what do we read".

The time between the two is not short. The place is found when the request is served. The worker opens the file when the job *begins*, and by `JobHostConfig::default` that is after the queue: four jobs at work, and **one** at a time on a slow destination device (`crates/diogenes-job-host/src/config.rs`). Behind a large extraction to a USB disk it can be many minutes. A link called `latest.zip` exists to be moved.

## Where it goes wrong

### 1. A failure that is false, with a remedy that does nothing (GNOME, KDE)

`backup-26.zip` is open and listed to its end. In the file manager somebody uses "Extract Here" on `latest.zip`, which leads to it. The job waits behind another. The backup script points `latest.zip` at `backup-27.zip`. The job begins and opens `latest.zip`.

The fingerprint differs, so `is_as_listed` stops it (`crates/diogenes-job-engine/src/pipeline/extract/mod.rs`). The motion offers this as the safeguard. What the person then reads, over the window titled "backup-26.zip", is (`crates/diogenes-job-proto/src/failure.rs`):

> **Failed to Extract “latest.zip”**
> The archive has been changed by something else since it was opened, so nothing more was done with it. Close the archive, open it again, and try once more.

The archive in that window has **not** been changed. Closing and opening it does nothing for it. No window is called "latest.zip", so "the archive" that is to be closed cannot be found by its name. KDE puts the same two sentences into a box over the same window, as "“latest.zip”: …" (`job/ending.rs`, `put`). `CLAUDE.md`: "Say what happened, to what, and what the user can do." All three are wrong here.

Under my alternative the job extracts `backup-26.zip`, which is where `latest.zip` led when it was clicked and what the window shows, into a folder called "latest".

### 2. The wrong archive, reported as a success (all four; seen soonest on GNOME and KDE)

The same, but `backup-26.zip` is large and on a slow share, and is still being listed. "Everything" may be extracted then: `StoreView::archive_state` is `None` until the listing has ended, "though `All` still can be asked for". So `JobPreparation` has no seal and sends `fingerprint: None`, and `is_as_listed` returns `Ok` at once.

The worker extracts `backup-27.zip`. The job belongs to the document of `backup-26.zip`, its row stands in that window, and it ends as a plain success. No diagnostic is written.

The motion concedes this and says that the same holds "of any link to an archive that is not open". The hazard is the same, but the promise is not. There, nobody was shown anything, and the link is all that the person named. Here the app has *established* that the request means document D, has answered `AlreadyOpen`, and then reads something else.

### 3. A drive letter that goes away (Windows; inferred)

`\\nas\backup\a.zip` is open. A script names `Z:\a.zip`. `canonicalize` on Windows is `GetFinalPathNameByHandleW` (`0066`), and I expect one place for a mapped drive and its share; that was not run. The job waits, `Z:` is disconnected, and the job fails on a path that is gone, while the window beside it reads the same file by a path that works. With both paths known it goes on.

### 4. Two names in one window, and nothing that connects them (GNOME, KDE)

Leave the race aside. The folder cannot be written to, and the alert "Failed to Extract “latest.zip”" stands over "backup-2026-12-27.zip". `0058` chose that window because "that is where the person comes back to". Whoever comes back finds a failure of something that seems not to be open here. The motion calls this the nearest thing to an objection, and lets it stand.

It rejects (c) for "a second argument in every sentence about a job". It need not be in every sentence. It is needed in one place: where the end of a job is told over a window that is called something else.

## The alternative: two paths, one place, one sentence

### The types

```rust
// diogenes-store/src/application.rs
pub struct JobWork {
    /* operation, document, kind, prompts: as now */
    /// What it works on: the open document's own location, or the file's.
    pub archive: DocumentLocation,
    /// The request named the open document by another path (0066, `named`). `None` otherwise.
    /// The job is *called* by this one.
    pub asked_as: Option<PathBuf>,
}

// diogenes-store/src/job_view.rs
pub struct StoreJobState {
    /* … */
    pub archive: DocumentLocation,
    pub asked_as: Option<PathBuf>,
}
impl StoreJobState {
    /// In a plan's words this is `{worked_on}`. The one function that every realiser, and the
    /// refusal to quit, takes a job's name from.
    pub fn worked_on(&self) -> WorkedOnName<'_>;
}
/// By a path that was asked for, or by the location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkedOnName<'a> { AskedAs(&'a Path), Location(&'a DocumentLocation) }
```

The app has all of it already. `OperationThing::Document { document, named }` has both parts, and `archive_of` stops choosing between them.

### What is opened

```rust
// diogenes-job-proto/src/spec.rs, a new field of JobSpec. For the host; no worker is sent it.
/// This archive was known by two paths when the job was asked for.
pub by_two_paths: Option<JobArchiveByTwoPaths>,

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobArchiveByTwoPaths {
    /// As given, both: the document's own, then the one that was asked for.
    pub paths: [JobWirePath; 2],
    /// Where both led. Only compared, never opened (0066 section 2).
    pub place: PathBuf,
}
```

> **When the job begins, after the queue, the host resolves both paths and hands the worker the first that still leads to the place.**

- It is done in `HostedJob::host`, on the job's own thread, with M4.L's resolving function and its patience. `0032` item 12 already has the host resolve an archive that is a link before M5.A's jobs.
- **The place is always known here.** `named` is `Some` only because two *different* paths were found to have one place. So there is no case without it.
- **Neither leads there:** the job does not begin, and says what is true: "“latest.zip” leads to another file now, and “backup-26.zip” is not where it was. Nothing was extracted."
- **No answer in time:** the document's own path, with a diagnostic.
- `JobArchiveFingerprint` stays, for what it is for: other bytes *at the same place*. Then "has been changed" is true.
- Only paths as given are opened, so `0066` holds, on macOS too.

It narrows the race and does not end it. Between the look and the worker's open a link can still move. That is a moment, and no longer the length of the queue.

**Run** (Rust, ext4; `litigation/66against/p.rs` in the session's scratch directory): both paths resolved to one place; then the link was pointed at `backup-27.zip` by a rename over it.

| | Seen |
|---|---|
| the open window's file, size and time | unchanged |
| the named path | another size and time; it reads the new archive |
| document opened by the file, call names the link | `backup-26.zip` is chosen |
| document opened by the link, call names the file | `backup-26.zip` is chosen |
| the old file deleted as well | neither: told, not guessed |

### What is said

- Titles, rows, notifications, refusals: `{worked_on}`, the name that was asked for. **No sentence of theirs changes.**
- One new text for each platform, `known_here_as`, whose slot (`0065` section 2) needs `{worked_on}` and `{document}`:

> **Failed to Extract “latest.zip”**
> You do not have permission to write to this folder. … “latest.zip” is open here as “backup-2026-12-27.zip”.

It is added to the body when an end is told over the window of the job's document **and** the two *shown* names differ. So it does not appear for `/.nofollow/`, nor for the same name on `Z:` and on the share. It says "open here as" and not "is a link to", because other capitals and `..` also come this way. On GNOME that is the alert of `0058`; on KDE the box that `tell_ending` puts over a window. macOS and Windows get it with M8, whose realisers do not exist yet.

### Tests

In the store: `asked_as` is `None` for an equal path, and `worked_on()` is the link's name in the job, its failure and its refusal. In `diogenes-job-host`, with a job held in the queue: a link that is moved, both ways round; both paths gone; no answer. In each realiser: the sentence is there if the names differ, and not if they are equal.

## What it costs

A field in two store types, one in `JobSpec`, a look when such a job begins, and one text with its slot for each platform. Jobs with one path do nothing new. It belongs in M4.L, which writes `named` and the resolving function anyway. Added later, it would change a public type that two more realisers read by then.

It does not cover a link to an archive that is **not** open. The person named only the link there, and what it leads to when the job begins is a defensible reading. I leave that as it is.

## If the judge wants less

The two halves stand alone. The first matters more: **a job must not open another archive than the document it belongs to.** If only one thing is taken, strike "It is also the path that the worker opens" from the amendment to `0066` and put the rule above in its place. The amendments to `0065` and `0060` can stand as the motion words them.
