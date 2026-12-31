# Motion 67 — What does a cancelled job say of what it left on the disk?

Due before: M3 closes. (Written on 2026-12-31. "Run" is Ark, Dolphin and Files under `tools/headless-run` on that day; our own code was read, not run.)

## Question
*Somebody cancels an extraction. A part of it is on the disk: files and folders that were finished before the cancel, and perhaps a file that could not be taken away. What is said of each, and where?*
The owner has answered that something is said. What, where, and of which of the two, was not asked. It fixes the shape of `StoreJobEnding::Cancelled`, which every surface and every script reads.

## What the code does today (read)
| What is left | Who knows it | Who says it |
|---|---|---|
| **Unfinished**: a file or staging folder that the job could not remove | `JobOutcome::Cancelled::debris`, and the journal | `JobEnd::left_behind` (`crates/diogenes-job-model/src/ending.rs:83`): "Unfinished files were left in “…”. The app will try to remove them when it next starts." |
| **Finished**: whole files, and folders with something in them | `JobOutcome::Cancelled::committed`, a `JobCommitReport { entries, bytes, folders, .. }` | **nobody** |

- **The number reaches the store and is dropped there.** `StoreJobEnding::Cancelled { left_behind: end.left_behind() }` (`crates/diogenes-store/src/job_flow/mod.rs:315`) takes `debris` and leaves `committed`. `JobOutcome::Failed::committed` goes the same way, one line above.
- With `left_behind: None` the job counts as an end with nothing to tell (`job_flow/forgetting.rs:57`). So the row goes and nothing stands in its place. That is what the reviewer saw.
- A script hears "This was cancelled.", and `left_behind` if there is one (`job_view.rs:196`).
- KDE: `Cancelled { left_behind: None } => return` (`crates/diogenes-realise-kde/src/job/ending.rs:22`).

**When anything finished is left** depends on how the job wrote, and nobody who cancels knows that:

| Commit unit | After a cancel |
|---|---|
| `StagedRoot`: one new folder, as "Extract Here" makes | nothing; the staging goes |
| `PerFile`, `InPlaceBestEffort`: into a folder that is there | every finished file, whole |

## What has been ruled
- **The owner, `0019` D19.** Asked "Should a cancelled job say what it left behind?": "Sure". The question came from finished folders: the reviewer "had cancelled an extraction, found 169 folders that it had already made, and nothing that said so". Nothing more was said.
- **What is done stays done** where files go to their places one by one; "A cancelled `StagedRoot` job keeps nothing, and no text may promise otherwise" (`0008` amendment 84, `0028` item 7). A stopped job takes back the folders that nothing came into (`0036` section 5).
- **`0033` section 1:** "Only `Completed` carries an account; of a job that failed or was cancelled the log has the rest". Section 5 puts what a cancelled job left behind in the quiet place, as `Information`.
- **`0058` section 1, GNOME alone:** `Cancelled { left_behind: Some }` is told in the alert, and by a row behind it. `None`: "nothing: whoever cancelled it knows". Section 4 has `KnownToWhoeverDidIt`: "It was cancelled and left nothing. Nothing else may be this." Not built (M3.AG).
- **`0059`, KDE:** the box about it is titled "Unfinished Files from {archive}". Not built (M3.AH).
- **`0053` section 2:** `left_behind` is not written down for the next start, since the journal has it. *No journal has finished files.*
- **`0052` section 1; `0029` amendment 6:** every endpoint says `shortfall`, not words of its own.
- **`0027`:** a cancel is not always somebody's click on the row. "Stop and Quit" is one, and on KDE so is Plasma's list of jobs.

**What is covered and what is left**

| | Unfinished files | Finished files |
|---|---|---|
| GNOME | `0058`: alert and row | nothing. **`0058`'s reason is not true of it:** the person knows that they cancelled, not that 169 folders are there |
| KDE | `0059`: a box, "Unfinished Files from …" | nothing, and **that title would be false** of files that are whole |
| macOS, Windows | `0033` section 5: the row stays | nothing |
| A script | `shortfall` | nothing |

So `left_behind` is settled and is not reopened here. The rest is finished files, on all four.

## What the platforms do
| | Left | Said |
|---|---|---|
| **Ark** 26.12.0 (run) | 34,787 whole files of 120,000 | nothing |
| **Dolphin** 26.12.0, a copy (run) | 7,168 whole files, and all 200 folders | nothing |
| **Files** 51.1 (run) | 96,288 whole files of 240,000 | "Cancelled" in the operation's row. No count, and not that anything stayed. **Ctrl+Z then offers to delete the folder** |
| **Archive Manager** 44.8 (read, not run) | what was written | nothing |
| **Finder** (one third-party page) | since macOS 12 a "ghosted version" of what was being copied | shown on the thing itself, with an offer to finish |
| **Archive Utility, File Explorer** | not verified | not verified |

`docs/research/kde-idiom-rules.md` and `gnome.md` section 23 have the runs; `macos-idiom-rules.md` and `windows-idiom-rules.md` the reading, all of 2026-12-31.

The guidelines:
- **Microsoft** says it beforehand, on the button: "Label the button Cancel if canceling returns the environment to its previous state (leaving no side effects), otherwise label the button Stop to indicate that it leaves the partially completed operation intact" ([progress bars](https://learn.microsoft.com/en-us/windows/win32/uxguide/progress-bars), written for Windows 7).
- **Apple:** "Let people know when halting a process has a negative consequence" ([progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators)).
- **GNOME** and **KDE** say nothing of it that was found. KDE would have us "Minimize unnecessary status messages" ([status changes](https://develop.kde.org/hig/status_changes/)).

**No first-party app that was run says what stayed.** The owner's answer goes beyond them.

**A limit on KDE.** Plasma removes a job that ends as killed "without notice", with whatever it was told before. So nothing can be said there through the `KJob`.

## The options
**(a) As it is: only what is unfinished.**
*Cost:* none. *Gives:* the platforms' own silence.
*Against:* it answers "Sure" with no. The case that the question was asked about stays as it was.

**(b) Say how much is there, quietly, and offer the folder.** `StoreJobEnding::Cancelled { kept: JobKept { entries, folders }, left_behind }`, from the `JobCommitReport` that the store has already. It is said where an end is told that is `AsChosen`:

| | Where |
|---|---|
| GNOME | the toast, with "Open Folder"; without a window the notification |
| KDE | the page's `KMessageWidget`, `Information`, with its button; without a page nothing (see "must decide") |
| macOS, Windows | the row stays, with the words as its more |
| A script | in `shortfall` |

Nothing finished: nothing said, as now. Unfinished files keep the alert and the box; if there are both, that text has one sentence more.
*Cost:* the type; two messages in four plans (one item, several) and a check that they are there; both realisers; `forgetting.rs`. *Gives:* what the owner was asked about, and `KnownToWhoeverDidIt` stays true.
*Against:* a message after every cancelled `PerFile` job, which is the message that KDE's guideline would have us leave out. And a toast is gone in seconds, while the files stay.

**(c) Say it as loudly as the unfinished files.** One end, one place: `left_behind` counts both, in GNOME's alert and KDE's box.
*Cost:* the least new: `left_behind` gets a second sentence; `0059`'s title has to change. *Gives:* nobody can miss it.
*Against:* an alert that has to be answered, straight after a person asked for the thing to be over, about files that are whole and where they were sent. `0033` keeps what interrupts for what needs attention.

**(d) Say it before, on the button.** "Stop" where finished files stay, "Cancel" where nothing does.
*Cost:* the commit unit is chosen by the engine and has to reach the row; the words change in four plans. *Gives:* the only one that helps a person to decide. It is Microsoft's rule.
*Against:* it says *that*, not *how much*, and only to somebody who knows the convention. The unit is known only after the job has begun, so the button would change under the pointer. Motion 32 has this question for Windows, and `0028` Deferred 3 touches it.

## Proposition (a strawman, written to be attacked)
**A cancelled job that left finished things says how many, once, in the platform's quiet place, with a way to the folder; one that left nothing says nothing.** That is (b). Finished and unfinished are two facts and stay two fields: files that are whole are never called unfinished, and never interrupt. A job that *failed* says the same count, as one more sentence where its failure is told already. (d) is left to motion 32.

## What a ruling must decide
1. (a) to (d), and whether "left behind" in the owner's question means both.
2. **What is counted:** entries, files, or files and folders. The reviewer's 169 were folders and no file.
3. The words. A strawman: "169 items were extracted before this was cancelled." They must be true where a file replaced one that was there, and where the number is "at least": of a job whose threads were given up on, `JobCommitReport::entries` counts only what cannot be taken back, and `folders` is 0.
4. **KDE without a page of ours** (Plasma's own "cancel", or the window is closed): nothing, a box, or a notification of our own.
5. Whether a cancel by "Stop and Quit" says it, and to whom: the app is going. `0053` would have to write it down.
6. Whether a failed job says it too, and `JobEnd::Killed`, which "could not report what it had finished".
7. The way to the folder: "Open Folder" alone, or also an offer to remove what was made. Files has the second, as undo. We have no undo for jobs, and the count does not say which files they are.
8. Whether `0058` section 4's `KnownToWhoeverDidIt` is then "left nothing, finished or not", and `0033` section 1's sentence is amended.

## Things the advocates should weigh
- **"Whoever cancelled it knows"** is the strongest sentence against this motion, and the review is a case where it was not so.
- `StagedRoot` keeps nothing and `PerFile` keeps everything, by a choice that the app made. That is a reason to say it: the same button did two things.
- What an extraction *replaced* is gone after a cancel as well. A count of what was made does not say that.
- "169 of 500" says more than "169", but the total is not always known.

## Meanwhile
Nothing changes. `0058` (M3.AG) and `0059` (M3.AH) can be built as they are: a finished-files message is beside theirs and not in place of them.

## Not checked
Archive Utility, and File Explorer after a cancelled copy or "Extract all". Archive Manager was read only. Finder's ghosted copy rests on one third-party page. How long Files keeps its "Cancelled" row. Whether a toast after a cancel is read by Orca.
