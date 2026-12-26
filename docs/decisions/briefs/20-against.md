# Motion 20, brief against the proposition

**Position.** The proposition lets one unlabelled key stop a job because "what is done stays done". For the
commonest extraction, one that makes a new folder, that is false: a stopped job keeps nothing.
I champion **"leaving a question is not an answer to it"**: Escape presses "Cancel" where the dialog shows one (KDE, as
built), and otherwise **sets the question aside**, open and unanswered, while the job goes on. Stopping stays the command it
already is, and a name typed by a person becomes an answer of its own, which is refused if it cannot be used and never altered.

Sources were read and experiments run on 2026-12-26. What is inferred or untested is marked.

## What the proposition gets right

- Escape on GNOME should not silently skip a file. Nobody chose that, and M2.I's plan departs from Files with it.
- KDE's dialogs should stay KDE's, with Cancel stopping the job.
- A person on KDE must be able to give a name. `KIO::RenameDialog` exists for that.
- `KeepBoth` must stay beside it, and every question needs a way to skip and a way to stop (item 4).

## The faults

### 1. Stopping is not harmless: a `StagedRoot` job keeps nothing

Item 3 rests on "what is done stays done". 0008 §5 has two behaviours:

| `JobCommitUnit` | when | on cancel |
|---|---|---|
| `PerFile` | merging into an existing tree | committed files stay |
| `StagedRoot` | "job creates one new top-level folder" | "**delete the staging directory**" |

The planner picks `StagedRoot` whenever everything lies in one folder that does not exist yet and staging is possible
(`plan/default_planner.rs`, `leaving_staging`), so an archive with one top folder gets it the first time it is extracted somewhere. The
engine's test says what a cancel leaves (`pipeline/extract/tests/stopping.rs`,
`a_cancelled_job_leaves_whole_files_and_nothing_else`):

```rust
JobCommitUnit::StagedRoot => assert_eq!(committed.entries, 0),
```

I ran it: it passes. The motion lists "what is done stays done" as fixed. For this unit it conflicts with 0008 §5,
which binds. The ruling should say so whichever side wins.

**Failure A: GNOME, a full disk.** Somebody extracts a 60 GB `photos.zip`, whose one folder `photos/` is new. After forty
minutes the disk is full, and the job asks about one entry, with "Stop", "Skip" and "Try Again". The last is there
because "the disk has been emptied, the drive plugged back in" (`JobEntryFailedChoice::Retry`). They press Escape to get
the dialog out of the way, so that they can look at what else is in the window.

- *Proposition:* Escape is `StopTheJob`. The staging directory is deleted, and forty minutes of work with it. No button
  said that Escape would do this.
- *Mine:* the question is set aside. They empty the trash, choose "Answer…" in the jobs popover, and press "Try Again".

M2.I saw the danger. Its comment on "Stop" is: "Not 'Cancel', which Escape would have to choose: this may cost what is done"
(`diogenes-idiom-gnome/src/standard.rs`).

### 2. "Follow Files" copies the key without what makes it bearable

In Files, Escape and its meaning fit together for three reasons, none of which holds here:

1. **The dialog shows a "Cancel"**
   ([blueprint](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-file-conflict-dialog.blp)).
   Our three GNOME dialogs show none. The guidelines say: "Ensure that the Esc key activates the cancel button, *if there
   is one*" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). For a taken name we have no
   button that stops at all, so under item 3 the only way to stop from that dialog would be a key that nothing mentions.
2. **The copy waits for the dialog.** Files pauses the progress and blocks the copying thread
   (`nautilus_progress_info_pause`, `invoke_main_context_sync` in
   [nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c) and
   [nautilus-operations-ui-manager.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-operations-ui-manager.c)).
   Escape there refuses to go on. Our job never stopped: a conflict gates one commit (0008 §3), and Escape would kill
   work that was not in question.
3. **Files' dialog is about the whole halted operation.** Ours is about one entry, and up to three can be open at once, one
   of each kind (0008 Amendment 55). Escape on the question of a name would also withdraw an open one for a password.

Files itself knows that such a dialog may arrive under somebody's hands: for a job longer than two seconds it makes the
buttons, Cancel included, insensitive at first (`should_start_inactive = is_long_job (job)`). Escape is a separate shortcut
to `window.close`, which that does not cover (inferred from the source, not tried). Our questions come later and more
often unasked, because the job went on.

**Failure B: GNOME, a dialog that arrives while somebody types.** An extraction into an existing folder
runs, and the person is typing in the same window. They press Escape to leave the field, just as "Replace
'notes.txt'?" appears. *Proposition:* the extraction is stopped. *Today:* a file is skipped. *Mine:* nothing is lost, and
"Waiting for an answer" shows in the jobs popover.

### 3. The rule cannot be evaluated on two of four platforms

Item 3 allows a stop "where the platform's own file manager does that with the same key in the same dialog". For Finder
our research has "not found; 'Stop', from memory" (`macos.md` §9.3), and for Explorer nothing primary. The proposition
therefore leaves "Skip" under Escape on both, where with "Apply to All" checked one Escape **skips every later file**
(0018 Amendment 7). The motion calls that problem out, and the proposition does not touch it.

### 4. `StopTheJob` is an answer that must never be given

The proposition says the variant saves "a second message". There is none today. GNOME's realiser sends exactly one intent
(`diogenes-realise-gnome/src/prompt/mod.rs`):

```rust
GnomeJobReply::Answer(answer) => Intent::PromptAnswered { prompt, answer: PromptAnswer::Job(answer) },
GnomeJobReply::StopJob        => Intent::JobControlRequested { job, control: JobControl::Cancel },
```

The plan already says it in one place too (`GnomeJobAnswer::StopJob`, `KdeJobQuestionCancel::StopJob`), and the store
withdraws the job's questions. The proposal adds to a *wire* type a variant that the store must translate before the wire.
If it slips through, the worker's `_ => JobConflictChoice::Skip` (`questions.rs`) reads "stop" as "skip this one and go on".
It would be a second route to Cancel, with a worse failure than the first.

### 5. `KeepBothAs(String)` in `JobConflictChoice` is in the wrong place, and its rules are the wrong ones

- Every `JobConflictChoice` is paired with a `JobPromptScope`, so "call *all* of them `report-old.txt`" can be written.
  The type is also `Copy` and kept as `standing_choice: Option<JobConflictChoice>`. A `String` ends the first and makes no
  sense in the second.
- "Through the destination-name rules like any name from an archive" means that it is **changed**. 0007 D6 repairs an
  archive's names, because their author is not there to ask: `NUL.txt` gets a `_` prefix, and `< > : " | ? *` become `_`.
  Its few refusals do not cover these. A slash is a separator there, so a name with one makes a folder.

**Failure C: Windows, if its plan offers a name.** The person types `Q3 "final".xlsx`. *Proposition:* the file appears
as `Q3 _final_.xlsx`, with a line in the diagnostics. The same happens on **KDE** if the destination is a stick that takes
Windows' names only. *Mine:* the question comes back and says which character cannot be used. The person is
there, so ask them.

## The alternative

### A. Setting a question aside

A person who leaves a dialog has said one thing: not now. The store records that, and the worker never hears of it.

```rust
// diogenes-store/src/input.rs
pub enum Intent {
    // …
    /// Left without an answer. The question stays open and the job goes on (0008 §3).
    /// For `PromptQuestion::Job` alone; any other is refused with a diagnostic.
    JobQuestionSetAside { prompt: PromptId },
    /// "Answer…", from wherever the job shows. Its questions are put again.
    JobQuestionsBroughtBack { job: JobId },
}

// diogenes-store/src/prompt.rs
pub(crate) struct OpenPrompt { /* … */ pub is_set_aside: bool }

// StoreView: `prompts()` leaves out those set aside, so a realiser takes the dialog down
// as it does for any prompt that has gone. The job's row asks:
pub fn has_questions_set_aside(&self, job: JobId) -> bool;
```

No wire type changes for this. What makes it cheap is already ruled or built:

- **The job goes on.** It parks only at 256 MiB or 10,000 staged entries (`max_staged_uncommitted`). A dialog that is
  merely left standing costs the same today.
- **One question of a kind is open at a time** (Amendment 55). So Escape in the *fortieth* conflict dialog ends the
  barrage: the later ones queue behind the one set aside. In the *first*, it loses nothing. The motion's two people need
  no different rule.
- **There is somewhere to come back to.** All four plans have the words "Waiting for an answer", and 0027 item 4.5 puts them
  on the job's surface. The new part is one button, "Answer…", beside the Cancel that every surface leads to.
- **It is 0027's principle.** "A window that closes with such a question in it does **not** answer it" (item 2.3). A
  dialog that closes should not either. If the document's window closes, the mark is cleared and item 4.5 applies unchanged.

It is the least destructive under *both* readings in "What a ruling must decide" 2: nothing is written over and nothing is
left undone.

### B. What Escape does, as a field of each plan

```rust
// diogenes-plan, one per platform; GNOME's shown
pub enum GnomeJobQuestionLeft {
    /// Escape presses the button that is called "Cancel", and there is one.
    PressesCancel,
    /// `Intent::JobQuestionSetAside`.
    SetsAside,
}
```

| | taken name, failed entry | password |
|---|---|---|
| GNOME | sets aside | sets aside; "Keep Locked" is the button for "I do not know it" |
| KDE | presses "Cancel", which stops the job (as built) | presses "Cancel", which is `Dismissed` (as built) |
| macOS, Windows | sets aside; "Skip" loses the key | sets aside; "Keep Locked" loses the key |

- **KDE differs for a reason that can be seen.** Its dialog shows "Cancel", and a KDE user expects Escape to press it. A
  `KJob` in Plasma's view also has no place for our "Answer…".
- **It is not forced to differ.** M2.J is right that the result code cannot tell the two apart. But `QDialog::reject()` is
  virtual, and KIO's Cancel calls `done()` directly. I compiled a subclass that overrides `reject()` against KF 6.33.0 and Qt
  6.12.1 and ran it offscreen, for `RenameDialog` and for `SkipDialog`: Escape and closing reached `reject()`, the button did
  not, and all returned 0. If the judge wants one meaning everywhere, that is KDE's own dialog and a few lines of generic shim.
- **Windows:** our prompts are frames of our own with Esc wired by us (0005 D6.2), so nothing in the toolkit objects.
- **macOS:** not tried. An `NSAlert` ends by a button, so the realiser would have to catch Escape and end the sheet itself.
  If that proves wrong, Escape does nothing there. It must not press "Skip" with a checkbox that reaches every file.

### C. A name

```rust
// diogenes-job-model/src/prompt.rs
pub enum JobPromptAnswer {
    // … as today, and:
    /// To a `Conflict`: keep both, and call the incoming one this. No scope: one name serves one file.
    KeepAs { name: JobChosenName },
}
/// One file name as somebody typed it. Used as it is or refused; never repaired (0007 D6 is for archives' names).
pub struct JobChosenName(pub String);

pub enum JobPromptQuestion {
    /// `refused`: why the last name could not be used, in shared words. `None` the first time.
    Conflict { existing: JobFileFacts, incoming: JobFileFacts, refused: Option<JobFailure> },
    // …
}
```

The engine decides, because only it knows the destination's rules. It refuses a name that is empty, `.` or `..`, that has a
separator, or for which `destination_name` would report *any* change. A name that is taken comes back as a conflict with
*that* file, from the no-replace commit, so there is no race. KDE drops `RenameDialog_NoRename`: `Result_Rename` answers
`KeepAs`, and `Result_AutoRename` ("Apply to All") answers `KeepBoth` for all, which is what KDE means by it.

### D. What the rulings then say

- **0008 §3**: "A question that a person leaves is not answered; it stays open. `Dismissed` is what is said where nobody can
  answer, or by a button that means 'I do not know it', and it is the least destructive answer: skip."
- **0002 D7.3** stands. One sentence is added: leaving a *job's* question is `JobQuestionSetAside`, not `Dismissed`.
- **0018**, Amendments 4 and 7, are superseded. Amendment 1 stands, and 2 is settled by `KeepAs`.
- **Unattended jobs and scripts** see nothing new: they are never asked, and no command to set aside is exposed.
- **Conformance**, on every platform: (a) each question has a button that skips one; (b) stopping is a button in the question
  or on the job's surface; (c) **Escape never stops or skips unless it presses a visible button called "Cancel"**; (d) a plan
  that sets aside has "Answer…" on every surface where the job can show.
- **M2.L** changes one mapping in `prompt/job.rs` and adds a button to the job's row. **M2.M** keeps its Cancel and gains Rename.

## What it costs

- A job can wait for a long time with a question set aside, and it keeps its staged files and, under 0027, the process. That
  is visible and cancellable. A dialog left on another workspace does the same today, less visibly.
- GNOME users who know that Escape ends a copy in Files will find the job still there. They are one click from Cancel,
  and have lost nothing. The opposite mistake, under the proposition, can cost the whole extraction.
- One more state in the store, one button on three platforms, and the macOS mechanism to be proved.

The two mistakes are not equal. A question set aside can still be answered, skipped or stopped. A stopped `StagedRoot`
job can only be done again from the beginning.
