# Motion 67, against: a count nobody checked, in the place that forgets it first

**Summary.** The proposition is right that finished files must be told, and wrong in both of its details: `JobCommitReport` does not count what a job left on the disk, and the place it picks, that of an end "as somebody chose", is cleared by the very next extraction. I champion **what stays is a fact the engine states, `JobLeftInPlace { Nothing, Things { .. }, NotKnown }`, and it is told where our app already tells that not everything asked for was done (`NeedsAttention`): a row or message that stays until a person closes it**. It never interrupts a window, never calls whole files unfinished, and says "some may be there" when nobody knows, where the proposition says nothing.

*Checked 2026-12-31. Our code and rulings were read. One thing was run: `cargo test -p diogenes-job-engine --lib taken_back`, 7 passed. What the proposition "would" do is reasoned from the motion's text and today's code. No macOS or Windows machine was used.*

## What the proposition gets right

- **(a) is not open.** The owner said "Sure" to a question that came from 169 *finished* folders (`0019` D19).
- **Two facts, two fields.** Whole files are never called unfinished. I keep that, and with it the case against (c): no alert over a window for whole files.
- **A job that left nothing says nothing.**
- **"Open Folder" alone, and no offer to delete.** We do not know which files they are.
- **A failed job says it too,** where its failure is told.
- **(d) belongs to motion 32.** I do not champion it.

So we differ on three things: what is counted, what is said when it is not known, and how long it stays.

## 1. The number is not what is on the disk

The proposition takes `JobKept { entries, folders }` "from the `JobCommitReport` that the store has already". That report answers another question: how many *entries* are dealt with. Our own tests in `crates/diogenes-job-engine/src/pipeline/extract/tests/taken_back.rs` show three differences.

| Test | On the disk because of the job | The report |
|---|---|---|
| `every_entry_of_a_folder_that_was_taken_back_is_taken_back` | **nothing**: only `theirs/`, which was there before | `entries: 1, folders: 0` |
| `a_stopped_job_with_an_index_counts_what_is_there` (`PerFile`) | 2 files, 2 folders | `entries: 4, folders: 2`: the folders are in both |
| `a_job_that_was_given_up_on_while_it_cleaned_up_counts_no_folder` | `b/` and `b/1` (and `a/`, until the stuck thread comes back) | `entries: 1, folders: 0` |

None of these is a bug in the report. An entry for a folder that was there already *is* dealt with. But:

- The first row breaks the proposition's own rule, "one that left nothing says nothing". It would say "1 item was extracted before this was cancelled".
- The second means that the two fields may be neither shown together nor added.
- The reverse gap exists too. `folders` is documented as folders made "whether an entry stands for them or not", and an archive may list only its files. The strawman's sentence, which has one number, leaves those folders out.

The motion asks "what is counted" as a question of words. It is a question of the engine: no field that crosses the wire today is the number of things that the job added.

## 2. Silence where nobody knows

When threads are given up on, `folders` is 0 and folder entries are not counted (the documentation of `JobCommitReport`). So a job that has made only folders reports 0 and 0. By "nothing finished: nothing said", it is then silent, or at most speaks of unfinished files.

That is the reviewer's own case, 169 folders and no file, on a share that hangs. And a share that hangs is a good reason to press Cancel.

`0` here means "not known". The motion sees this (its point 3) and treats it as a matter of wording. No wording can mend it once the type says 0. The owner's rule is to "not collapse channels that carry meaning". "Nothing" and "nobody knows" are two channels.

## 3. The quiet place forgets it when it is needed

The motion says it "where an end is told that is `AsChosen`". What that means is ruled in `0033` section 5:

- **KDE, macOS, Windows:** it goes by its close button, or with its window, "*and* when another job of the document begins". On KDE this is built: `JobEndStanding::AsChosen => Some(id) == last` (`crates/diogenes-realise-kde/src/job/message.rs`).
- **GNOME:** a toast and no row. Five seconds is libadwaita's default ([Toast:timeout](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/property.Toast.timeout.html)) and what `0033` amendment 40 reckons with.

An obvious reason to cancel an extraction is that it goes to the wrong folder. The next thing that person does is to extract the same archive again, into the right one. That is "another job of the document".

**`AsChosen` is also the wrong class by its meaning.** It is for "One item that was there already was kept, as you chose". Whoever cancels chose to stop. Nobody asked them whether 169 folders should stay: the commit unit decided that, and the motion says "nobody who cancels knows that". And in our own scale, a job that ran to its end and left out one file of 500 is `NeedsAttention`, with a row that stays. One that left 331 of 500 out, and says so once, would be quieter than that.

GNOME's guidelines draw the same line: toasts are "best suited to communicating individual events, as opposed to ongoing states" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)). "It was cancelled" is an event. "169 folders are in Downloads" is a state.

## The alternative

### The fact, made where it is known

```rust
// diogenes-job-model/src/ending.rs

/// What a job that did not run to its end added to the disk, and that stays there under its final name.
/// Not JobCommitReport, which counts entries dealt with: a folder that was there before is one of those.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobLeftInPlace {
    /// Known, and not assumed: every thread came back, and nothing is there.
    Nothing,
    /// Files that got their places, and folders that the job made, whether listed or not.
    Things(JobThingsInPlace),
    /// Threads were given up on, or the worker was killed or died.
    NotKnown,
}

/// Each thing once, so the two may be added. Fields are private: `JobLeftInPlace::of(0, 0)` is `Nothing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobThingsInPlace { files: u64, folders: u64 }

impl JobEnd {
    /// Exhaustive over JobEnd and JobOutcome, no wildcard.
    /// Reported(Cancelled | Failed), nobody abandoned  => what the ledger counted
    /// Reported(Cancelled | Failed), some abandoned    => NotKnown
    /// Killed, WorkerDied                              => NotKnown
    /// NotStarted                                      => Nothing
    /// Reported(Completed)                             => None: its account speaks
    pub fn left_in_place(&self) -> Option<JobLeftInPlace>;
}
```

In the engine, `JobLedger` gets one counter: files that got their place, raised where a file is committed today. The folders are `folders_there`, which it has. A `StagedRoot` job counts neither until its one rename. A name that the archive has twice must count once.

### The store: one function says how loud

```rust
// diogenes-store/src/job_view.rs
StoreJobEnding::Cancelled { left_behind: Option<String>, in_place: JobLeftInPlace }
StoreJobEnding::Failed { failure: JobFailure, in_place: JobLeftInPlace }

impl StoreJobEnding {
    /// Completed: its account's, as today. Failed: NeedsAttention.
    /// Cancelled: Plain only if left_behind is None and in_place is Nothing; else NeedsAttention.
    pub fn standing(&self) -> JobEndStanding;
}
```

`forgetting.rs` asks this, in place of its own `match`. So does each realiser that decides whether there is a row.

### The words

A message each for one and for several, in each plan, naming no archive term, since the gallery is an app without archives:

| | English |
|---|---|
| `Things`, one or several | "One item was finished before this was cancelled, and is still there." / "{count} items were finished before this was cancelled, and are still there." |
| `NotKnown`, cancelled | "Some items may have been finished before this was cancelled." |

`{count}` is files and folders together. A failed job, or one whose worker died, has the same two with "before this failed". A *killed* one says already that it "could not report what it had finished", and gets no second sentence. The sentences do not name the folder; the button leads there. "Finished" is true of a file that replaced another.

### The places: `0033`'s own, for `NeedsAttention`

| | Finished things only | With unfinished files as well |
|---|---|---|
| **GNOME** | a toast **and the row that stays**, with "Open Folder" and its close button. No alert | `0058`'s alert and row; its text has one sentence more |
| **KDE, with a page** | the page's `KMessageWidget`, `Information`, until closed | the same, in place of a second message |
| **KDE, without a page** | our own box, not activated, "Items Kept from {archive}" | `0059`'s box and title, one sentence more |
| **macOS, Windows** | the row stays, with "Open Folder" and close | the same row |
| **A script** | in `shortfall`, after "This was cancelled." | both sentences |

- **It keeps `0058`'s invariant,** "whatever `has_a_row` is told by a toast or an alert". `KnownToWhoeverDidIt` becomes the answer to `left_behind: None` *and* `in_place: Nothing`. Then its reason is true.
- **KDE without a page has an answer.** Plasma drops a killed job "without notice", so the box is the only way that is ours. `ending.rs` shows one there already for unfinished files, and `0033` shows its report there for a completed job.
- **"Stop and Quit"** follows from `0053`'s rule: an end that needs attention and has no window is written to the disk, and the next window tells it. That is one more variant of `JobUntoldEndWhat`, `CancelledLeaving(JobLeftInPlace)`. The proposition's class is one that `0053` section 2 names as *not* written down.

## Where the proposition fails and this does not

**1. The wrong folder (KDE, macOS, Windows).** Somebody opens `photos.zip` in our app on Plasma, extracts it into Downloads, sees the mistake, cancels, and at once extracts into Pictures. *Proposition:* the page says "3,100 items were extracted before this was cancelled", and the second job takes that away as it begins. If the second one is a plain success, KDE's page says nothing at the end. Downloads has 3,100 things in it and the window says nothing of them. On macOS and Windows the row goes by the same rule. *Here:* the message is there when the second job is done, with its button.

**2. The toast nobody saw (GNOME).** The reviewer's job said "Cleaning up…" before its row went. The end comes when the cleaning up is over, not when Cancel is pressed. On a slow disk the person has turned to something else by then. *Proposition:* a toast for five seconds, then no trace, and the 169 folders are again found by accident. *Here:* the toast too, and the row behind the "•••" until it is closed.

**3. An update over a tree that is there (all four).** `release.zip` lists 400 folders, and all of them exist from the last version. The job deals with its folders first (`0008` §5), and the person cancels as the first file is being written. *Proposition:* "400 items were extracted before this was cancelled." Nothing was. *Here:* `Nothing`, and silence.

**4. A share that hangs (Windows, or a NAS on GNOME).** 169 folders are made, then the server stops answering. The person cancels, and the threads that do not come back are given up on after `cancel_grace`, 3 s. *Proposition:* 0 and 0, so it says nothing of them. *Here:* "Some items may have been finished before this was cancelled."

## The best objections

**"It is louder than the proposition."** Yes. A row that must be closed costs more than a toast, and this is the real price: every cancel that left something leaves one. It is paid only then. Extracting into one new folder leaves nothing and says nothing. KDE's "Minimize unnecessary status messages" ([status changes](https://develop.kde.org/hig/status_changes/)) is about unnecessary ones, and the owner has said that this one is wanted. If it proves too much, `standing()` is the one line to change.

**"A box on KDE after Plasma's cancel is an interruption."** It is, in that one case, though it does not take the focus. If the judge finds it too loud, let KDE without a page be silent *by name*, in the ruling. Do not take the rest down with it.

**"First-party apps say nothing."** True of those that were run, and of the proposition as well. Files does leave a way back: Ctrl+Z offers to delete the folder. We have none, which makes a message that lasts worth more here.

**"The engine must change."** By one enum, and one counter that must not count a name twice. The proposition is cheaper only because it takes a number that means something else.

**What I leave open.** What an extraction *replaced* is lost and neither side tells it. A count of it needs to tell a stranger's file from one that the job itself wrote a moment before. I have not traced that through the engine, so I list it as deferred and do not promise it.

## What a ruling for this side would say

1. (b)'s two facts, with the standing `NeedsAttention` and not `AsChosen`.
2. Counted are things that the job added: files placed and folders made, each once. Not entries.
3. "Not known" is said, and is never 0.
4. KDE without a page: a box of our own. "Stop and Quit": written down by `0053`.
5. A failed or dead job says it with its failure; a killed one does already.
6. "Open Folder" alone.
7. Amended: `0033` section 1 ("of a job that failed or was cancelled the log has the rest") and section 5, `0053` section 2, `0058` sections 1 and 4, `0059` section 1 (one title more). `0058` and `0059` can still be built as they are.

*Done when:* the three tests above also assert `left_in_place`; a table test covers `standing()` over every ending; a KDE test cancels a job, begins another of the same document, and still finds the message; and `xtask verify gnome` finds the row after a cancelled `PerFile` extraction.
