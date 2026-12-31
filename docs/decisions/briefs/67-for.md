# Brief for motion 67: a cancelled job says how much of it stayed, once and quietly

**Position.** A cancelled job that left finished things says how many, once, in the place where the platform already tells of an end that is as somebody chose, with a way to the folder; a job that left nothing says nothing.
The reason is not that a cancel is news, but that the same "Cancel" under the same command keeps everything or nothing, by a choice that the app made and showed to nobody.
The engine counts it, the store drops it, and all four platforms have a ruled quiet place for it (`0033` section 5), so what is missing is a field, a few sentences and one button on KDE.

## What I changed in the proposition

| Strawman | Here | Why |
|---|---|---|
| `kept: JobKept { entries, folders }` | `kept: Option<JobKept>`, of *items* only, `Counted` or `AtLeast` | Two numbers overlap: `entries` includes entries that stand for folders (`ending.rs:98`). "Item" is what "2 items were left out" counts already. And "at least" becomes a fact in the type instead of a note in a comment |
| "said where an end is told that is `AsChosen`" | it *is* `AsChosen`: one function gives the standing of every ending | The surfaces and the rule for going away then follow from `0033` |
| "169 items were extracted before this was cancelled" | "169 items were finished before the cancel and were not removed." | Another job may not extract. And it stays true later, if somebody has deleted them since |
| A failed job says the same | the same, added where `JobEnd::failure` adds `debris` | That place exists. `StoreJobEnding::Failed(JobFailure)` keeps its shape |

**Two statements in the motion need correcting.**

- *"`StagedRoot`: one new folder, as 'Extract Here' makes."* Not in general. `extract/mod.rs:184–187` and `new_top_folder` choose it only if the archive can be read by index, everything in it lies in **one** top folder, and that name is **free** in the destination. Otherwise "Extract Here" is `PerFile`. This is my main argument, below.
- *"The reviewer's 169 were folders and no file."* The review says only that "169 of 500 folders were there" (`m3-gnome-looked-at.md:110`). Today a stopped job takes back every folder that nothing came into (`0036` section 5 and amendment 32), so a folder that stays has something in it. (Read; I did not repeat the run.)

## Why

**1. One button does two things, and only the app knows which.** Take an archive with one top folder, `photos/`. "Extract Here", then Cancel: nothing is left. Now let a folder `photos` be there already, from last week. The same command and the same button leave every finished file, mixed with last week's. Nothing on the screen differed. `0058` says "whoever cancelled it knows"; they know *that* they cancelled. They cannot know what it left, because it depends on the archive's shape, on its format, and on a look at the disk that our engine took.

**2. The owner was asked about this case, and said "Sure"** (`0019` D19). `0019` notes that the scope of "left behind" is open, so I do not claim that the answer settles it. But the question put to them was about folders the job had finished, not about unfinished files, and those are told already. Under (a), the case that raised the question stays exactly as it was.

**3. The two facts call for different things.** Unfinished files are the app's debt: it will try to remove them, and nobody should rely on them. Finished files are the person's: whole, theirs to keep or delete. The app will *never* clean them up, and no journal has them (`0053` section 2). So the end of the job is the last moment at which anything knows the number.

**4. The guidelines do not forbid it.**

- **KDE:** "Minimize unnecessary status messages. Indicate success by visually changing something on the screen related to the task that succeeded, not by sending a message saying “Task completed.”" ([status changes](https://develop.kde.org/hig/status_changes/)). That is about success that can be seen. Here nothing visible changes: our window shows the archive and not the destination. The same page has a place for ours: "messages that should get the user's attention but not interrupt their current task", an inline message, in the header.
- **GNOME:** "Typically they are shown in response to a user action", and they are "best suited to communicating individual events, as opposed to ongoing states" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)). A cancel is a user action, and its result an event.
- **Apple:** feedback should help people "understand the results of actions", and "it often works well to display status information in a passive way" ([feedback](https://developer.apple.com/design/human-interface-guidelines/feedback)). A row is passive.
- **Microsoft** holds that the difference between leaving something and leaving nothing is worth a different word on the button ([progress bars](https://learn.microsoft.com/en-us/windows/win32/uxguide/progress-bars), written for Windows 7). It says nothing of telling it afterwards. I take from it only that the distinction matters.

## The design

```rust
// diogenes-job-model/src/ending.rs. No archive type, no operation (0012 E5, 0052).
/// What a job that did not run to its end had finished, and what therefore stays.
/// Items are entries, as in "2 items were left out". One that stands for a folder counts if the folder is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKept {
    Counted(NonZeroU64),
    /// Threads were given up on, so there may be more (0036 amendment 34).
    AtLeast(NonZeroU64),
}
impl JobEnd {
    /// `None` if nothing is known to have stayed, and for a job that completed.
    pub fn kept(&self) -> Option<JobKept>;   // from `committed.entries`; `AtLeast` if `abandoned` is not empty
}

// diogenes-store/src/job_view.rs
StoreJobEnding::Cancelled {
    /// Whole, under their final names, and never removed by the app. Not a fault.
    kept: Option<JobKept>,
    /// As now: what it could not remove of what it had only begun.
    left_behind: Option<String>,
}
impl StoreJobEnding {
    /// How loud an end is, for every ending. Of a completed one, `JobAccountCounts::standing` still decides.
    pub fn standing(&self) -> JobEndStanding;
}
```

| Ending | `standing()` |
|---|---|
| `Completed` | the account's, unchanged |
| `Failed`; `Cancelled { left_behind: Some, .. }` | `NeedsAttention` |
| `Cancelled { kept: Some, left_behind: None }` | `AsChosen` |
| `Cancelled { kept: None, left_behind: None }` | `Plain` |

`forgetting.rs` needs no new rule: it keeps apart only what `NeedsAttention`, and an `AsChosen` end already goes with the plain ones. I compiled `kept` and `standing` as a sketch with stand-in types and ran them over five cases (nothing; finished; given up on; both; unfinished only). Nothing was built in the tree.

**The words**, three messages in each plan:

| | |
|---|---|
| `kept_one` | "One item was finished before the cancel and was not removed." |
| `kept_many` | "{count} items were finished before the cancel and were not removed." |
| `kept_some` (`AtLeast`) | "Some items were finished before the cancel and were not removed." |

They are true of a file that replaced another: the new one was finished and is there. They do not say that the old one is gone. That is so after a completed job as well, and it was asked about or chosen beforehand.

**Where**

| | `kept` alone | with `left_behind` |
|---|---|---|
| GNOME, a window active | a toast, "Open Folder". No row | `0058`'s alert and row, one sentence more |
| GNOME, none active | the notification of the cancel, with the sentence as its body | as `0058` |
| KDE, the document has a page | `KMessageWidget`, `Information`, "Open Folder", close button | `0059`'s box, one sentence more. Its title is still true: the box *is* about unfinished files |
| KDE, no page | nothing on the screen; one line in the log (a new `StoreDiagnostic::CancelledJobKeptItems`, written for every such end) | `0059`'s box |
| macOS | the row stays, "Show in Finder" | the row, both sentences |
| Windows | the row stays, "Show in folder" | the row, both sentences |
| A script | `shortfall`: "This was cancelled. 169 items were finished before that and were not removed." With `AtLeast`: "At least 169 items …" | then the text of `left_behind` |

It goes as every `AsChosen` end goes: by its close button, with its window, or when another job of the document begins. The button is there only if `StoreJobState::destination` is.

## Two worked examples

**A. `letters.zip`, 500 files with no common folder. "Extract Here", cancelled after 169.** The unit is `PerFile`; `committed.entries` is 169, `debris` is empty. The store has `Cancelled { kept: Some(Counted(169)), left_behind: None }`.

- *GNOME:* "Cleaning up…", the row goes, and a toast: "169 items were finished before the cancel and were not removed." [Open Folder]. No alert, and nothing to close.
- *KDE:* the page's header says it, with "Open Folder". It stays until closed or until the next job. If the window had been closed and the cancel came from Plasma's list: nothing.
- *macOS:* the row "Extracting “letters.zip” Was Cancelled" stays, with the sentence as its line, "Show in Finder", and the button that puts it away.
- *Windows:* the row "Extracting “letters.zip” was cancelled", likewise with "Show in folder".

**B. `photos.zip`, everything in `photos/`, cancelled at the same point.**

- *First time, no `photos` there:* `StagedRoot`. Staging is removed, `entries` is 0, `kept` is `None`. On all four platforms: nothing, as today. `KnownToWhoeverDidIt` is right here, because it now means "left nothing, finished or not".
- *A second time, with a folder `photos` there:* `PerFile`. The four surfaces of example A, with the new number.

Under (a), A and both halves of B look the same. This is the pair I would show to somebody who doubts that there is anything to tell.

## The motion's questions

1. **(b).** "Left behind" in the owner's question means both; in the types they stay two.
2. **Items**, that is `entries`. `folders` is not told. An unlisted folder stays only if something came into it.
3. The words above. No "of 500": the total is not always known, and a sentence that changes its form by format is a worse one.
4. **KDE without a page: nothing**, recorded as a limit. Plasma drops a killed job without notice (`kde-idiom-rules.md`, 2026-12-31), and a box would be louder than the fact.
5. **"Stop and Quit": not told**, and one line in the log. `0053` section 2 already leaves out ends that are only as somebody chose. If something should be said there, it is in the question *before* the quit, which belongs with motion 32.
6. **Failed: yes**, as a sentence after the remedy ("before it failed" in place of "before the cancel"). **`Killed`: no change.** It says that it "could not report what it had finished", which is the truth.
7. **"Open Folder" alone.** An offer to remove needs the list of files, and must not touch what the job merged with. Files' undo shows that it is worth having; it is another feature.
8. **Both amended.** `0058` section 1: a third line for `Cancelled { kept: Some, left_behind: None }`, a toast. Section 4: the comment of `KnownToWhoeverDidIt` reads "left nothing, finished or not". `0033` section 1 stands (still no *account*), with a pointer that a cancelled job has a count.

## What it costs

- **A changed variant that seventeen files name**, nine of them tests or examples. A compile error at each is the point: whoever ignores `kept` writes so.
- **Twelve strings** (three in four plans), a rule for each plan, a line in each plan's list of labels, and a button on KDE's message, which today has only "Details".
- **A message that some people will not want.** Whoever cancels a merge on purpose and knows our app reads something they knew. It costs them no key and no click.
- **It goes beyond the first-party apps.** Of those that were run, none says what stayed. A long-time user could notice that ours does. What they would notice is one more fact, in the place and form that their platform has for such things.
- **It is not complete.** On KDE without a page, after "Stop and Quit", and on GNOME with neither a window nor a server for notifications, nobody hears it. If threads were given up on before any entry was counted, `kept` is `None` although a late rename may still land; the unfinished files are told then, where there are any.

## Objections

**"Whoever cancelled it knows."** Answered by example B. It is right for `StagedRoot`, and there we stay silent.

**"No platform's own app says it."** True, and I do not hide behind it. But Ark, Dolphin and Files are not silent about a *difference*: in the runs of 2026-12-31 each kept what was finished. We have two behaviours under one button, so we owe a sentence that they do not. Files, besides, offers to take the files away with Ctrl+Z, and we have nothing like it.

**"A toast is gone in seconds, and the files stay."** Then (c) seems to follow, and it does not: an alert must be answered, about files that are whole and where they were sent, right after somebody asked for the thing to be over. `0033` leaves what was "kept, as you chose" to a toast too. A missed toast here loses a number, not a file.

**"Then say it before, on the button" (d).** It is the better moment to *decide*, and I would welcome it from motion 32. It does not replace this: the button can say *that* something stays, and not how much or where, and a script presses no button.

**"A count without names is half an answer."** Yes. It answers "is there something?" and "a handful or thousands?", and the folder answers "which?", at least where it was empty before. For a merge into a full folder it does not, and names would need an account for cancelled jobs, which `0033` refused. I do not ask for that.

## Not checked

No surface was built or seen. Whether Orca reads a toast after a cancel, whether the sentence fits a toast at 360 pixels, and what Finder, Archive Utility and File Explorer say after a cancel: open, as in the motion. A search for File Explorer's behaviour found no page of Microsoft's on it.
