# Decision 0070: A stopped job says how many finished things it left in place, and that stays until somebody closes it

## Status

Decided 2026-12-31; litigated (motion 67; briefs `briefs/67-for.md`, `briefs/67-against.md`). A synthesis, nearer to the brief against.
From the brief against: things are counted and not entries, "not known" is never 0, and it stays until it is closed. From the brief for: "at least" as a fact in the type, words that stay true later, a failure's sentence added in `JobEnd::failure`, and no box on KDE. The judge's: where the count is made, one set of words for cancelled and failed, and what happens on KDE without a page.
Amends `0033` sections 1 and 5, `0053` sections 2 and 3, `0058` sections 1 and 4. Sections 1 to 4 and 6 are built (M3.AN, 2027-01-01; the amendments at the end); section 5 is not (M8.Both-b).

| The motion asks | Ruling |
|---|---|
| 1. (a) to (d) | (b), but told as an end that needs attention and not as one that is `AsChosen`. The owner's "left behind" is read as both; in the types they stay two. (d) stays with motion 32 |
| 2. What is counted | things the job put there: files and links that got their final name, and folders that it made. Each once. Not entries |
| 3. The words | section 3 |
| 4. KDE without a page | no box. It is written down (`0053`), and the next window says it |
| 5. "Stop and Quit" | the same: written down, told by the next window |
| 6. Failed; killed | failed: yes, one sentence after its remedy. Killed: unchanged, it says already that it could not report. A worker that died: unchanged, see Deferred 1 |
| 7. The way there | "Open Folder" alone. No offer to remove |
| 8. Amendments | both, and `0053` |

## Decision

### 1. The rule

> **A job that was cancelled, or failed, says how many finished things it left in place, if it left any or if nobody can know. It is said in the quiet place, it never interrupts, and it stays until somebody closes it or its window.
> One that is known to have left nothing says nothing. Whole files are never called unfinished.**

### 2. The fact

It is made in the engine, which alone knows whether the job writes anywhere.

```rust
// diogenes-job-model/src/ending.rs

/// What a job put under its final name and what is there still. Not `JobCommitReport::entries`, which counts
/// entries dealt with: a folder that was there before is one of those, and a folder that no entry stands for is not.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobInPlace {
    /// Files and links that got their place, and folders that the job made, each once.
    pub things: u64,
    /// Threads of a job that writes were given up on. `things` is then what is certain, and 0 is not "nothing".
    pub may_be_more: bool,
}
impl JobInPlace { pub const fn is_nothing(self) -> bool; }     // things == 0 && !may_be_more

pub struct JobCommitReport { /* as now, and */ pub in_place: JobInPlace }

impl JobEnd {
    /// Of a job that reported and was cancelled or failed. `None` for every other end. No wildcard.
    pub fn in_place(&self) -> Option<JobInPlace>;
}

// diogenes-store/src/job_view.rs
StoreJobEnding::Cancelled {
    /// Whole, under their final names, and never removed by the app.
    in_place: JobInPlace,
    /// As now: what it could not remove of what it had only begun.
    left_behind: Option<String>,
}
impl StoreJobEnding {
    /// How loud an end is, for every ending. `forgetting.rs` and the realisers ask this and have no `match` of their own.
    pub fn standing(&self) -> JobEndStanding;
}
```

| Ending | `standing()` |
|---|---|
| `Completed` | the account's, as now |
| `Failed` | `NeedsAttention` |
| `Cancelled`, `left_behind: None` and `in_place.is_nothing()` | `Plain` |
| any other `Cancelled` | `NeedsAttention` |

**In the engine:**

- `JobLedger` gets one counter, raised where a file or a link has its place (`has_its_place`, and the links in `pipeline/extract/mod.rs`). `things` is that and `folders_there`.
- What replaces something that *this job* put there is not counted again. What replaces a stranger's file is.
- `StagedRoot` counts nothing before its one rename.
- `may_be_more` is set in `give_up` (`pipeline/control.rs`), only if the job has an output. So a listing or a test that is given up on never says that something may be there. `folders_there` is not known then and stays out of `things`; the files are certain and stay in.
- `entries`, `bytes` and `folders` keep their meaning.

`StoreJobEnding::Failed(JobFailure)` keeps its shape: `JobEnd::failure` adds the sentence after the remedy, before `of_left_behind`. So the box, the alert, the script and the written record have it without more.
The store writes `StoreDiagnostic::CancelledJobLeftInPlace { job, in_place }` for every cancelled job of which `in_place` is not nothing.

### 3. The words

Four messages in each plan, for a cancelled job:

| | English |
|---|---|
| `in_place_one` | "One item was finished before this stopped, and was not removed." |
| `in_place_many` | "{count} items were finished before this stopped, and were not removed." |
| `in_place_some` (`may_be_more`, `things > 0`) | "Some items were finished before this stopped, and were not removed." |
| `in_place_perhaps` (`may_be_more`, `things == 0`) | "Some items may have been finished before this stopped." |

- "Before this stopped" is true of a cancelled and of a failed job, so `diogenes-job-model/src/words.rs` has the same four sentences for `JobEnd::failure` and for `shortfall`. (Once `0060` is built, as `told!` texts.)
- They stay true if somebody has deleted the files since, and of a file that replaced another. They do not say that the other is gone.
- No total, no name of the folder, and no word for archives.
- `shortfall`: "This was cancelled." and then the sentence, and then `left_behind`. `status_word` and `all_done` do not change.

### 4. The places

| | Finished things alone | With `left_behind` |
|---|---|---|
| **GNOME**, a window active | a toast with the sentence and "Open Folder", **and** the row, with the sentence, "Open Folder" and its close button. No alert | `0058`'s alert and row; the sentence comes before that of the unfinished files |
| **GNOME**, none active | the notification, with the sentence as its body; the row waits as `0027` has it | as `0058` |
| **KDE**, the document has a page | the page's `KMessageWidget`, `Information`, with "Open Folder" and its close button | `0059`'s box and title, with the sentence before the other. The page's message does not say it too |
| **KDE**, no page | no box. The log, and section 5 | `0059`'s box, likewise |
| **macOS, Windows** | the row stays, with the sentence, the button that shows the folder, and close | the same row, both sentences |
| **A script** | `shortfall` | both sentences |

- The button shows `StoreJobState::destination`, in the words that the plan has already for showing a folder ("Open Folder", "Show in Finder", "Show in folder"). Without a destination there is none.
- It goes by its close button (`EndedJobPutAway`) or with its window, and **not** when another job of the document begins.
- GNOME takes the toast back when the row is put away (`0033` amendment 39).
- On KDE `newest_to_tell` in `job/message.rs`, which reads completed jobs alone today, takes these too, in the same order. The type is a field of its own in `KdeJobEndMessagePlan`: `if_things_were_left`.

`GnomeJobEndTold::KnownToWhoeverDidIt` is the answer to `Cancelled` with standing `Plain`, and to nothing else. Its comment: "It was cancelled and left nothing, finished or not." An end with finished things alone is `InAToast`. "Whatever `has_a_row` is told by a toast or an alert" still holds.

### 5. Without a window

`0053` section 2, condition 2, takes in a cancelled job whose `in_place` is not nothing. `JobUntoldEndWhat` gets `CancelledLeaving(JobInPlace)`. What is unfinished stays out of the record, since the journal has that.
The next window says it as `0053` section 7 has it, with "This was on {date}." and without "Open Folder": a record holds no path.
"Stop and Quit" needs no rule of its own. The documents close, the job ends, and macOS waits for the record already (`0053` section 4.3).

**Until M8.Both-b has built this**, KDE without a page and "Stop and Quit" leave the line in the log and nothing else. That is a known gap, not a ruling that nobody need hear.

### 6. Done when

One package, after M3.AG and M3.AH, before M3 closes. Section 5 is M8.Both-b's.

- **Engine**, in `taken_back.rs`: an entry for a folder that was there gives `things: 0`; `a_stopped_job_with_an_index_counts_what_is_there` gives 4 (two files, two folders) for `PerFile` and 0 for `StagedRoot`; the same archive stopped after "Replace" let the second `top/taken` take the place of the first gives no more; an unlisted folder with a file in it gives 2; the job that was given up on gives `things: 1, may_be_more: true`; a `Test` that was given up on gives nothing.
- **Store:** a table over every ending for `standing()`; `shortfall` for each of the four sentences, with and without `left_behind`; a failed job says its remedy, then this, then the unfinished files.
- **KDE:** cancel an extraction, begin another of the same document *while the first still cleans up*, and the message is there when both have ended.
- **GNOME:** `xtask verify gnome` cancels a `PerFile` extraction and finds the row with its sentence.
- **Looked at:** the toast at 890 and 360 pixels, and the page's message on KDE.

## Why

**Silence is not open.** The owner was asked about finished folders and said "Sure". Our app has moreover a reason that Ark and Dolphin do not have: the same "Extract Here" and the same "Cancel" leave nothing or everything, by whether the archive has an index, whether it has one top folder, and whether that name was free. "Whoever cancelled it knows" is true of the cancel and not of this.

**Entries are the wrong number, and the brief for fails on its own example.** `photos.zip` is extracted over a folder `photos` that is there. If the archive lists `photos/`, that entry is dealt with at once, so `entries` is 1 before any file is written. Cancelled there, it would say "One item was finished before the cancel and was not removed", and nothing was made. An update over an existing tree of 400 listed folders would say 400.
That breaks "one that left nothing says nothing", which both sides want.

**"As chosen" loses the message in the case where it is wanted most.** An obvious reason to cancel is the wrong folder, and the next act is to extract again. By `0033` an `AsChosen` message goes when another job of the document begins. In KDE's code it is told only if its job is the *last* of the document. So if the second extraction begins while the first still says "Cleaning up…", the message would never appear at all.
Nor is it what somebody chose. They chose to stop; the commit unit chose what stays. And a completed job that left out one file of 500 already has a row that stays.

**It is still quiet.** `NeedsAttention` in a window is a toast and a row, or a line in the page. The alert of `0058` and the box of `0059` stay with what is unfinished or failed. That is why KDE without a page gets no box: a window that comes up by itself, about files that are whole, after somebody asked for the thing to be over, is louder than the fact.
`0053` gives such an end a place that interrupts nobody, so silence and a box are not the only two choices.

**A floor is worth keeping.** The brief against drops to `NotKnown` when threads are given up on, although the files counted by then are certain. The brief for keeps the floor, but turns 0 into silence. With `may_be_more` beside the number neither is lost.

**The engine must say it.** Derived from `JobEnd` alone, "threads were given up on" is also true of a stuck listing or test, and those would claim that items may have been finished.

## What was checked

| Claim | Found |
|---|---|
| `entries` counts a folder that was there before | **True.** `every_entry_of_a_folder_that_was_taken_back_is_taken_back` asserts `(1, 0)` with only `theirs/` on the disk. `cargo test -p diogenes-job-engine --lib taken_back` was run: 7 passed |
| `entries` and `folders` overlap | **True.** `a_stopped_job_with_an_index_counts_what_is_there` has entries 4 and folders 2 for two files and two folders |
| Given up on: folders 0, files still counted | **True.** The test asserts `(1, 1, 0)`; `give_up` takes the ledger's report |
| "Extract Here" is `StagedRoot` only sometimes | **True**, and the motion's "as 'Extract Here' makes" is too wide. `new_top_folder` needs one top folder with a free name, and is asked only for an archive with an index |
| `AsChosen` goes when another job begins | **True.** `0033` section 5; `newest_to_tell` in `crates/diogenes-realise-kde/src/job/message.rs` compares with the last job of the document, running ones included (read, not run) |
| A name that the archive has twice | read: under "Replace" `has_its_place` runs for each, so a plain counter would count two. Hence the rule in section 2. How the engine recognises its own file there was not worked out |
| A toast lasts five seconds | **True**: the default is 5 ([Toast:timeout](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/property.Toast.timeout.html)) |
| GNOME: "individual events, as opposed to ongoing states" | **True** ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)). The page sends states to *banners*, which neither brief says. A row is our place for ended jobs by `0033`; a banner is not adopted |
| KDE: "Minimize unnecessary status messages"; an inline message for what should "get the user's attention but not interrupt their current task" | **True**, both on [status changes](https://develop.kde.org/hig/status_changes/) |
| Plasma drops a cancelled job without notice | **True** ([job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/job_p.cpp)) |
| Microsoft: Cancel or Stop | **True**, on a page that says it was written for Windows 7. It also allows the label to change in the middle: "You can change the button label from Cancel to Stop in the middle of the operation" ([progress bars](https://learn.microsoft.com/en-us/windows/win32/uxguide/progress-bars)). That weakens the motion's objection to (d), and is for motion 32 |

Nothing of the design was built, and no surface was seen. The runs of Ark, Dolphin and Files are those of the research files and were not repeated.

## What the losing side got right

- **It is louder than any first-party app that was run**, and somebody who cancels a merge on purpose has one more thing to close. On GNOME that row is behind the "•••" and easily forgotten.
- **`AsChosen` costs nobody a click.** If this proves a nuisance, `standing()` is the one line to change, but then a message must still be shown if a newer job has begun already.
- **A count without names is half an answer** where the folder was full before. Names would need an account for stopped jobs, which `0033` refused.
- **(From the brief against, not taken up:) a box on KDE** is the only thing that reaches somebody who cancels in Plasma's list with our window closed, *at that moment*. The next window may come days later.
- **What an extraction replaced is lost after a cancel too**, and nothing here says so.

## Consequences for other areas

- **`0033`:** section 1, "of a job that failed or was cancelled the log has the rest": still no account, but `JobInPlace` is told. Section 5, "A job that failed or was cancelled is told as today": replaced for finished things by section 4 here.
- **`0053`:** sections 2 and 3 as in section 5 above. M8.Both-b builds it, and its record format has the variant from the first record on.
- **`0058`:** a third line in section 1 for a cancelled job with finished things alone: a toast, and the row until closed. Section 4's comment and table test as above. M3.AG can be built as it is.
- **`0059`:** unchanged. Its title stays true, since the box comes only if something is unfinished. M3.AH can be built as it is.
- **M8.Mac-d, M8.Win-f:** the row, its sentence and its button.
- **M5 (adding to an archive):** a job that commits one archive as a whole reports `things: 0` when it is stopped.
- **Motion 32** keeps (d), with Microsoft's sentence above.
- **The wire** between host and worker gets one field; both are of one build.

## Deferred / open

1. **A worker that died** says that it was working on the archive, and not that finished things may be there. *Settled by* letting the host, which has the job's specification, say whether the job writes, and adding `in_place_perhaps` there. *Until then:* as now.
2. **What was replaced.** *Settled by* tracing whether the engine can tell a stranger's file from its own when it replaces, which section 2 needs in part. *Until then:* not told.
3. **An offer to take away what was made**, as Files has with Ctrl+Z. *Settled by* a design that keeps the list of what was made and touches nothing that was merged with. *Until then:* "Open Folder".
4. **Whether Orca reads the toast, and how the sentence is cut at 360 pixels.** *Settled by* the look in section 6. *Until then:* the row has the whole text.

## Revisit if

- People say that a cancelled job's row or message is in their way, or rows of cancelled jobs pile up.
- Somebody cancels from Plasma's list, finds the files later, and did not know.
- The engine comes to stage every extraction, or to take back what it made: then there is nothing to tell.
- Motion 32 puts "Stop" on the button, and that turns out to be enough.
- Files, Ark, Finder or Explorer begins to say what stayed: then its place and words are the ones to follow.

## Amendments

### 2027-01-01: as built by M3.AN

1. **Section 4, where a folder that cannot be shown is told in the small window for jobs. This fills a gap.** `0033` amendment 59 has a toast for it in the window where the button was pressed, and says that the small window needs nothing, since no row in there has the button. Now one has. So the rows of that window are in an `AdwToastOverlay`, and it says there what the other windows say, in the same words. *Against it, and seen:* the window is only as high as its one row, so for five seconds the toast lies over the row's button and the lower line of its sentence (`gnome-left-in-place-folder-moved.png`). The window does not grow for it, because a window that changes its size under the pointer is worse.
2. **Section 4, whether the row has "Open Folder" in the other cases. This fills a gap.** Of a *cancelled* job it has it whenever `in_place` is not nothing and there is a destination: also if something unfinished was left behind, and also if nobody can know whether anything is there, since then to look is all that a person can do. Of a *failed* job it has the sentence alone. `StoreJobEnding::Failed(JobFailure)` keeps its shape (section 2), so a realiser cannot know that there is anything to show, and would offer a folder in which nothing is. *For litigation:* whether a failure should offer the folder too, which needs `in_place` beside the `JobFailure`.
3. **Section 2, how the engine knows a file of its own when it replaces one. This fills a gap** ("was not worked out"). It counts *places* and not files: a name that something of this job's has got is remembered as a 64-bit hash, by the rules for names that were found out of the destination. What takes such a place is not one more, whoever was there in between.
   What is replaced at any other name is looked at, and is a stranger's if it changed last before the job made its first thing on that disk, by that disk's own clock (`st_ctime`, `ChangeTime`). Then it is one more.
   If it is not older, or cannot be looked at, nobody can know: it is the job's own by a spelling that the rules did not see (a folder that folds case by itself, a short name of Windows'), or somebody else's from just now. Then it is not counted, and `may_be_more` is set.
   - *Why not the file's number:* ext4 gives one that has become free to the next file, and on FAT and some network disks it is made up (`docs/research/commit-and-containment.md`, "Whose file is replaced").
   - *What it costs:* 0.3 s and 19 MB for a million names, one look for each file that is replaced, and one for each job.
   - *What is still wrong then:* the clock of the disk is set back while the job runs; somebody swaps the file between the look and the rename; two names of a job have one hash (one in 37 million for a job of a million names), which counts one too few.
   - A file that somebody made in the same tick of the disk's clock as the job began, a few milliseconds, is not seen to be older, and is told as "Some items".
4. **Section 2, when `may_be_more` is set. This departs from the ruling.** *In `give_up`* it is set only if the job had begun to put things into place, and not for every job that has an output. One that is stuck opening its archive has left nothing, and section 1 wants it to be silent. A `StagedRoot` begins with its one rename. *Besides `give_up`* it is set by amendment 3, and if a rename reports an error and the file is gone from the staging all the same, as on a network disk whose answer was lost.
   So "Threads of a job that writes were given up on" is no longer all that the field can mean, and its comment says so.
5. **Section 2, `things`.** The folder that is extracted into is not counted, also if the job made it: nobody asks whether it was finished, and the button leads there.
6. **Section 6, Deferred 4 is settled.** Orca 51.1 reads the toast: "A toast appeared: 2 items were finished before this stopped, and were not removed, has a button: Open Folder" (`gnome-left-in-place-orca.txt`; run without a voice, so nobody has heard it). At 360 pixels the toast is cut after "2 items were fini…", and the row has the whole sentence, in two lines.
7. **Deferred 2 is half settled.** The engine can tell now that it replaced a stranger's file, as a number that may be too low, by amendment 3. Nobody is told.
8. **Deferred 1 was seen and stays.** A worker that was killed while it took things back is told as "The part of the app that does this stopped unexpectedly", and two finished files were there of which nothing said a word, neither the alert nor the log.
9. **Section 3, "before this stopped", on KDE with a second job.** The message stays when the next extraction of the same document has begun, or is done, as section 6 wants it. It does not say which of the two it is about, and then "this" can be read as the second one. *For litigation,* with the words.
