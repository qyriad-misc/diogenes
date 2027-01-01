# Decision 0028: Leaving a job's question is not an answer to it

## Status

Decided 2026-12-26; litigated (motion `20-answers-to-a-jobs-question.md`, briefs `20-for.md` and `20-against.md`).

A synthesis: the opposing brief's treatment of Escape, the proposing brief's shape for GNOME's "name taken" dialog, and what both
proposed for a typed name. Amends `0002` D7.3 and `0008` §3. Supersedes `0018` Amendments 4 and 7, Amendment 5 as to a taken name,
and settles Amendment 2. `0018` Amendment 1 stands.

## Decision

### 1. The rule

> **Escape presses the button called "Cancel" if the dialog shows one. Otherwise it leaves the question: the question stays open,
> unanswered, and the job goes on.** A password is the one exception: there Escape presses the button that says "I do not know it".

- Escape stops a job only through a visible "Cancel" in the same dialog.
- Escape never skips a file and never replaces one, and no checkbox ("Apply to All") widens what it does.
- "Escape" here is every way a *person* closes the dialog without choosing: the key, ⌘., a title bar's close button. A dialog taken down by the
  program (its window closed, the question withdrawn) says nothing to the store (`0027` item 2.3).

| | Name taken | Entry failed | Password |
|---|---|---|---|
| **GNOME** | presses "Cancel": stops the job | leaves the question | presses "Keep Locked" |
| **KDE** | KIO's "Cancel": stops the job (as built) | KIO's "Cancel": stops the job (as built) | "Cancel": `Dismissed` (as built) |
| **macOS** | leaves the question | leaves the question | presses "Keep Locked" (as planned) |
| **Windows** | leaves the question | leaves the question | presses "Keep locked" (as planned) |

### 2. Stopping stays a command

There is no `StopTheJob`, neither in `JobPromptAnswer` nor in `PromptAnswer`. A button that stops the job dispatches
`Intent::JobControlRequested { job, control: JobControl::Cancel }`, as built, and nothing else. The plans' own words for it
(`GnomeJobAnswer::StopJob` and its siblings, `KdeJobQuestionCancel::StopJob`) stay: that is where the plan says it. The job's other
questions are withdrawn, by the store and by the engine, as built.

### 3. Leaving a question

The store records it. The worker never hears of it, and no wire type changes for it.

```rust
// diogenes-store/src/input.rs
pub enum Intent {
    // …
    /// A person left a job's question without answering. It stays open and the job goes on.
    /// For `PromptQuestion::Job` alone; any other is refused with a diagnostic.
    JobQuestionSetAside { prompt: PromptId },
    /// "Answer…". Every question of this job that was set aside is put again.
    JobQuestionsBroughtBack { job: JobId },
}

// diogenes-store/src/prompt.rs
pub(crate) struct OpenPrompt { /* … */ pub is_set_aside: bool }

impl<'a> StoreView<'a> {
    // `prompts()` leaves out those set aside, so a realiser takes the dialog down as it does
    // for any that has gone, and puts it again when it is back, under the same `PromptId`.

    /// A question of it is open, set aside or not. What "Waiting for an answer" goes by.
    pub fn is_waiting_for_an_answer(&self, job: JobId) -> bool;
    /// What the button "Answer…" goes by.
    pub fn has_questions_set_aside(&self, job: JobId) -> bool;
}
```

1. A question that is set aside is withdrawn like any other when the job ends or is cancelled.
2. It is **not** brought back by a timer, or because the job has nothing else left to do: in a small extraction that would be at
   once, and Escape would seem broken.
3. When its document closes, the mark is cleared, and `0027` item 4.5 applies unchanged: the question is put in a window without a parent.
4. Later questions of the same kind queue behind it, in the worker, as built (`0008` Amendment 55). So one Escape ends a barrage. Another
   *kind* of question may still be put.
5. A realiser that worked out "waiting" from `prompts()` (GNOME's `waiting_jobs`) uses `is_waiting_for_an_answer` instead.
6. Neither intent is offered to scripts.

**"Answer…"** is a button in the job's row, beside its Cancel, shown while `has_questions_set_aside`. The label is a field of the row's plan
(`GnomeJobRowPlan`, `MacosJobRowPlan`, `WindowsJobRowPlan`: `answer: PlanLabel`). It is so on every surface that has rows: GNOME's
popover and `JobsWindow`, macOS' and Windows' progress windows and in-window lists. A notification leads there, as it does now. KDE's
plan never sets aside, so KDE has no such button.

### 4. The plan says which

Each question's plan on GNOME, macOS and Windows gains one field. KDE keeps `KdeJobQuestionCancel`.

```rust
// diogenes-plan/src/gnome.rs; Macos… and Windows… alike
/// What Escape does to a job's question.
pub enum GnomeJobQuestionLeft {
    /// The button that has the key: `is_close` here, `MacosAlertKey::Escape`, `is_cancel`.
    PressesItsButton,
    /// `Intent::JobQuestionSetAside`. No button has the key.
    SetsAside,
}
```

- **GNOME.** With `SetsAside` no response is `is_close`; the realiser's `None` becomes `JobQuestionSetAside` and no longer `Dismissed`.
- **macOS.** "Skip" loses `MacosAlertKey::Escape` in two alerts. The realiser catches the key and ends the sheet itself. This is unproved
  (Deferred 1). **If it cannot be done well, Escape does nothing in those two alerts. It must not go back to "Skip".**
- **Windows.** "Skip" loses `is_cancel` in two prompts and keeps `is_default`. Closing the prompt frame does what Escape does.

### 5. GNOME's dialog for a name that is taken

It takes the shape of Files' own.

1. Responses, in order: **"Cancel"** (`StopJob`, `is_close`), **"Skip"**, **"Replace"** (destructive). No default response. The initial focus
   is on **"Skip"**, not on the first response as today, or Return and Space would stop the job.
2. Under the two files, an expander "Keep Both", with an entry whose placeholder is "Chosen automatically". While it is open, the
   third response reads **"Keep Both"**, is not destructive, and answers so:

   | Entry | "Apply to everything" | Answer |
   |---|---|---|
   | empty | off | `Conflict { KeepBoth, ThisOne }` |
   | a name | off | `KeepBothAs { name }` |
   | (insensitive) | on | `Conflict { KeepBoth, AllOfThisKind }` |

   In the plan: `GnomeNameTakenPlan.keep_both: GnomeKeepBothPlan { expander, name, placeholder, response }`, all `PlanLabel`. The rule's
   `Because` says that Files calls it "Rename" and disables it under "apply to all", and that ours differs because it can keep both without a name.
3. **A guard against keys meant for something else.** For its first second this dialog takes no answer: its responses are
   disabled *and* `can-close` is false (disabling alone does not stop Escape). A field, `unanswerable_for_ms: 1000`. Files does the like for two
   seconds in a job that has run for more than two. We do it always, since our questions always come while something else goes on.

`entry_failed` keeps "Stop", "Skip", "Try Again". The button must not be called "Cancel".

### 6. A name that a person types

```rust
// diogenes-job-model/src/prompt.rs
pub enum JobPromptAnswer {
    // … as today, and:
    /// To a `Conflict`: keep both, the incoming one under this name, in the same folder.
    /// No scope: one name cannot serve two files.
    KeepBothAs { name: JobTypedName },
}

/// One file name as somebody typed it, unchecked. Used exactly or refused, never repaired. Not a
/// `JobItemLabel`, which is for showing.
pub struct JobTypedName(pub String);

pub enum JobPromptQuestion {
    /// `refused`: the name typed last time and why there can be no such file. `None` the first time.
    Conflict { existing: JobFileFacts, incoming: JobFileFacts, refused: Option<JobRefusedName> },
    // Password, EntryFailed: unchanged
}
pub struct JobRefusedName { pub typed: JobTypedName, pub because: JobFailure }
```

`JobConflictChoice` does not change: it is `Copy`, has a scope, and is also the standing answer.

**The engine decides**, since only it knows the destination's rules. No realiser checks a name.

1. The typed text goes through `destination_name` with the destination's rules. It is accepted only if the result is **exactly one component,
   equal to what was typed, with no `changes`**. That refuses the empty name, `.`, `..`, separators, `nul.txt` on Windows' rules, and
   everything else that an archive's name would be *repaired* for.
2. Refused: the same question again, with `refused` filled. `because` names the character or the reserved word, in shared words (`0012` C5.2).
3. Accepted: the last component of the entry's name is replaced, and the no-replace commit is tried. The disk decides about case and normalisation.
   If the system refuses the name itself (too long), that is item 2.
4. Taken: a new question about *that* name, `refused: None`, with `existing` the file that has it. From then on the conflict is about the new name:
   "Replace" replaces that file, and `KeepBoth` numbers from it.
5. A name that was given is remembered like one the engine chose (`given`), so that hard links find it.
6. Links, and the in-place route (`InPlaceBestEffort`, `ask_at_once`), do the same. The engine carries one internal type for what was decided, a
   `JobConflictChoice` or a checked name, where it now carries the choice alone (`ExtractionWork::decided`, `ask_about`, `settle_as`).
7. The two `answers()` functions (store, `control.rs`) accept `KeepBothAs` for a `Conflict` alone. The engine's `_ => Skip` arms in `questions.rs` become
   exhaustive, so that a new answer cannot be read as "skip".

**KDE** drops `RenameDialog_NoRename`. `Result_Rename` answers `KeepBothAs` with the file name of `newDestUrl()`; `Result_AutoRename` ("Apply to All")
answers `Conflict { KeepBoth, AllOfThisKind }`. `RenameDialog` has no place for a reason, so `refused` is said in a `KMessageBox::error` before the dialog is put again.
**GNOME** opens the expander, keeps what was typed, and puts `because` into the body. **macOS and Windows** offer no name now; "Keep Both" lets the engine choose. Their
realisers still have to show `refused` if an override ever offers one.

### 7. What the earlier rulings now say

`0002` D7.3 becomes:

> `Dismissed` is always the least destructive outcome: nothing is gathered, the destructive thing is not done, a declared question resolves to `if_dismissed`.
> **A person who leaves a running job's question has not dismissed it**: that is `Intent::JobQuestionSetAside`, or the button called "Cancel" if the dialog has one (0028).

`0008` §3, last point on prompts, becomes:

> `Dismissed` is said where nobody can answer, or by a button that means "I do not know it". It skips: one entry, or for a password all locked ones. Least destructive
> means that nothing is written over **and** no finished work is thrown away.

**"What is done stays done" holds for `PerFile` alone.** The motion listed it as fixed. For `StagedRoot`, which is every extraction that makes one new folder, `0008` §5
deletes the staging directory on cancel, and nothing remains. No rule and no text of the app may promise otherwise.

### 8. Password, scripts, the wire

- **Password.** `Dismissed` on every platform: all locked entries are skipped and reported (`0008` Amendment 53). On GNOME "Keep Locked" becomes `is_close`; the
  answer is the same as today. Stopping is not offered in the dialog. It is in the job's row once the dialog is answered.
- **Unattended jobs and scripts** see nothing new. They are never asked, and stopping is the control verb they have.
- **The wire.** `KeepBothAs` and `refused` cross it. Host and worker are one build (`0008` Amendment 41), so there is no compatibility to keep.

### 9. Conformance

On every platform, for every question of a job:

1. A button skips one (for a password: goes on without it).
2. Stopping is a button in the dialog, or the job's row has it once the dialog has been left or answered.
3. If Escape stops the job, a button labelled "Cancel" in that dialog does so and has the key.
4. In "name taken" and "entry failed", no button with `Skip`, `KeepBoth`, `Replace` or `TryAgain` has the key.
5. `SetsAside` if and only if no button has the key; and then the job's row has a non-empty `answer`.

C12 on macOS and Windows today demands exactly one button for Escape. That becomes: exactly one, or none with `SetsAside`. GNOME's list of required answers for a
taken name becomes `StopJob`, `Skip`, `Replace`, and `keep_both`. KDE's plan has no key to check: item 3 is a fact about KIO, cited in the rule.

### 10. Who does what

| | |
|---|---|
| Store | item 3, item 6.7 |
| Job model, engine | item 6, with tests: a refused name is asked again with its reason; a taken one is asked about under the new name; `Overwrite` then replaces the new name's file and not the first's; a hard link follows a typed name |
| M2.I / M2.L (GNOME) | items 4, 5, the button "Answer…". To be seen in a run: Escape on a failed entry, then "Answer…"; Escape within the first second does nothing; the relabelled response |
| M2.J / M2.M (KDE) | drop `NoRename`, map two results, the message box. Escape and Cancel stay |
| M2.K (macOS, Windows) | item 4's field, the key taken off "Skip", the label "Answer…". The realisers come with M8 |

## Why

**The two mistakes are not equal.** A question set aside can still be answered, skipped or stopped. A job stopped by mistake can cost everything it has done, and a file skipped by
mistake is noticed when it is missed. The motion asked which reading of "least destructive" holds, least written over or least left undone.
Leaving the question open satisfies both, so there is no need to choose. It is also the principle that `0027` item 2.3 already settled for a window that closes: closing is not answering.

**Why GNOME's two dialogs differ.** One rule covers both, and it is the one the guidelines give: Escape is the cancel button, "if there is one". What differs is whether there should be one.
- *Name taken:* yes. Files has it, in the same place in the same dialog, and a GNOME user who presses Escape there means "enough". If we left the question instead, the rest would go on being
  written behind somebody who believes they have stopped it. And stopping is cheap here, because a taken name nearly always means a merge into an existing folder, which is `PerFile`. The way for a job to
  meet one under `StagedRoot` is an archive that has a name twice.
- *Entry failed:* no. This is the question that comes late (a full disk, a drive that was pulled out), "Try Again" is there because the trouble can be removed, and the job may well be `StagedRoot`. Files stops
  here too; we depart from it under `0019` D1.1, because Files' copy leaves its finished files and ours may leave nothing.

**Why KDE stays as built.** Its dialogs show "Cancel", KDE users expect Escape to press it, and they are KDE's own. That "entry failed" can cost a `StagedRoot` job there is the price of a stock dialog that says "Cancel" on
the button. A subclass could tell the two apart, but then Escape would not do what the visible Cancel beside it does.

**Why macOS and Windows do not get a stop under Escape.** Nobody could establish what Finder and Explorer do. In that state the answer that loses nothing is right, and changing it later is one field. The planned
"Skip" was the worst candidate: with the box checked, one key skips every later file.

**Why stopping is not an answer.** The proposing brief's best form, a store-side variant that never crosses the wire, is sound. But it adds a second route to `Cancel` and removes nothing: each button already sends exactly one intent, and the
plan already says which. To the engine, a cancel is the *absence* of an answer (`ask` returns `Err(JobCancelled)`), and the types may say so.

**Why a typed name is not repaired.** `0007` D6 repairs an archive's names because their author is not there. This author is.

## What was checked

| Claim | Found |
|---|---|
| A cancelled `StagedRoot` job keeps nothing | **True.** Ran `cargo test -p diogenes-job-engine --lib a_cancelled_job_leaves_whole_files` in a scratch target directory: passes, and asserts `committed.entries == 0` for `StagedRoot`. The planner picks it for `JobOutputKind::NewFolder` (`default_planner.rs`, `leaving_staging`) |
| Files stops on Escape for a taken name | **True**, read at tag 50.5. The response starts as `CANCEL` ("Treat closing window as cancel action"), Escape is `window.close`, and the caller calls `abort_job`. The dialog has a visible Cancel ([dialog](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-conflict-dialog.c), [layout](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-file-conflict-dialog.blp), [operations](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-operations.c)) |
| Files stops on Escape for a failure and a password | **True**: `close-response` is `cancel` in both ([alerts](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-dialog-utilities.c), [password](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-operations-ui-manager-request-passphrase.blp)) |
| Files' copy waits for the dialog, and its buttons start disabled | **True**: `nautilus_progress_info_pause`, `invoke_main_context_sync`; 2 s, for jobs older than 2 s. That Escape still works meanwhile follows from the layout; not tried |
| Files' name field and "apply to all" exclude each other | **True**: each makes the other insensitive |
| GNOME's guidelines | "between one and three buttons"; "Ensure that the Esc key activates the cancel button, if there is one" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)) |
| `AdwAlertDialog` can do item 5 | `close-response` "doesn't have to correspond to any of the responses"; a response's label, appearance and sensitivity can be set while it is there; closing emits `close-response` without asking whether it is enabled, hence `can-close` ([alert dialog](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.9.0/src/adw-alert-dialog.c), [dialog](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.9.0/src/adw-dialog.c)). Read, not run |
| KIO returns the same for Escape and Cancel | **True** of the result: `cancelPressed()` is `done(Result_Cancel)` ([rename](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp), [skip](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/skipdialog.cpp)), and `CopyJob` ends with `ERR_USER_CANCELED` ([copyjob](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/copyjob.cpp)). The source agrees with the opposing brief that a subclass overriding `reject()` could tell them apart. Its experiment was not repeated, since nothing here rests on it |
| KIO's names | With "Apply to All", Rename gives `Result_AutoRename`. `newDestUrl()` turns a typed `/` into U+2044 (`KIO::encodeFileName`), so on KDE `a/b` becomes one name with a look-alike in it. That is KDE's convention, and visible |
| Windows' guidance | For "Stop", "Any work in progress or side effects are not discarded", and its key is Esc ([UI text](https://learn.microsoft.com/en-us/windows/win32/uxguide/text-ui)). For WinUI: "Every dialog should contain a safe, nondestructive action button", and Esc is that one ([ContentDialog](https://learn.microsoft.com/uwp/api/windows.ui.xaml.controls.contentdialog.closebuttontext)). The first describes a stop that keeps the work, which ours may not; the second favours an Escape that loses nothing |
| Finder's and Explorer's Escape | **Not found**, in one search each. Finder's buttons (Keep Both, Stop, Replace; Skip in place of Keep Both) are reported by its users ([thread](https://discussions.apple.com/thread/255040709)) |
| One intent or two | Each button already sends one (`diogenes-realise-gnome/src/prompt/mod.rs`) |

Misstatements found:
- **The motion** calls "what is done stays done when a job is stopped" fixed. It is false for `StagedRoot`. The proposition's item 3 rests on it. The proposing brief says so itself, under Costs.
- **`0018` Amendment 7** says that Escape as "Skip" costs what a dismissal costs, one file, and then that a checkbox makes it all. The second is the case that matters.
- **`0018` Amendment 8** avoids a stopping Escape on Windows because Escape "would then have to press" a button called Cancel. Microsoft lists Esc for "Stop" as well. Its conclusion stands for another reason, the cost.

## What the losing side got right

**The proposition:**
- *Muscle memory.* A GNOME user presses Escape to say "enough", and answering that with the next of forty questions is wrong. This won the "name taken" dialog, with Files' layout.
- *After a stop, people know where they stand.* A job that waits unseen is a cost, and somebody on GNOME who presses Escape on a failed entry may believe the job is over. If this ruling goes badly, it will be here.
- *A visible button must do whatever Escape does if it stops the job.* Adopted as conformance item 3.
- *One type in place of four.* Four plans each have a word for "stop". If a fifth place needs it, the store-side `PromptAnswer::StopTheJob` is the design to take.
- *`refused` in the question*, with the typed name in it. Adopted.

**The opposing brief, where it lost:**
- It would have left GNOME's "name taken" question open too, since Escape there also ends work that was not in question. True, and accepted because the button says so and the finished files stay.
- It would have left passwords open too. Rejected: an archive read in order parks behind a password, and somebody who does not know it would keep a job that can never end. "Keep Locked" is a full answer to that question.

## Consequences for other areas

- **`0027`:** the job's row, on every surface with rows, has a second button at times. "Waiting for an answer" is shown for a question that was set aside, also while the job still works.
- **`0008` §3:** a job can wait for as long as its person likes, holding its staged files (`max_staged_uncommitted`) and, under `0027`, the process. That was so for a dialog left standing, and it is visible and cancellable.
- **`0001`:** no realiser gains a rule. What Escape does is a field, on three platforms new and on KDE as it was.
- **Research files:** `gnome.md` §"A name is taken", `kde.md` ("on KDE nobody can keep both"), `macos.md` §9.3 and `windows.md` §7.4 describe the plans as they were. Whoever changes a plan changes its entry.
- **Any new question of a job** must say which button has Escape, or that it can be set aside.

## Deferred / open

1. **Ending an `NSAlert` sheet on Escape without a button.** Settled by a run on a hosted macOS runner: a sheet with no Escape button, the key caught, `endSheet:returnCode:` on the alert's window, the completion handler heard once, and VoiceOver's
   way out checked. Until then the plan says `SetsAside`, and the fallback is item 4's: the key does nothing.
2. **What Finder and Explorer do with Escape in their conflict dialogs.** Settled by a person, or a driven session, at each. If either stops, and shows a button that says so, give that platform's "name taken" dialog the same by changing its plan. "Entry failed" stays.
3. **Whether "Stop" should say what it costs.** Under `StagedRoot` it deletes everything done so far, and no dialog says so; the store would have to know the commit unit. Settled by whoever sees M2.L's dialog with a real full disk. Until then the label stays "Stop".
4. **Keys meant for something else, on Windows.** Enter there is "Skip", and the prompt may appear under somebody's hands. GNOME's guard (item 5.3) may be wanted there too. Settled when the Windows realiser runs.

## Revisit if

- People leave a question and later wonder why the extraction never finished, or take Escape on GNOME's failed entry for a stop.
- GNOME's guidelines or Files change what Escape does in these dialogs, or KIO's dialogs lose their Cancel.
- `StagedRoot` comes to keep what it has when it is cancelled. Then stopping is cheap everywhere, and the proposition's rule, "Escape is the platform's", is the better one.
- Deferred 1 fails, and an alert on which Escape does nothing proves to feel broken on macOS.
- An answer other than a name turns up that realisers must each translate for themselves.

## Amendments

### 2026-12-26: by the package that built the store's and the engine's half

Each fills a gap; none changes what was ruled.

1. **Item 3.6, "not offered to scripts".** `StoreInbox::request`, through which whoever waits for an answer comes, is refused both intents, with a diagnostic. `dispatch` from another thread is a person's, and is not.
2. **Item 3, an answer to a question that was set aside** is one: it was on its way. Setting aside twice, or bringing back what is not aside, does nothing and says nothing.
3. **Item 6.2, "the same question again".** The file that has the name is looked at anew. If it has gone meanwhile, nothing is left to decide, and the entry gets the name that was asked about.
4. **Item 6.3, "the last component is replaced".** By trying the name, and by nothing before that: a look first would be no answer, since another can take it in between.
5. **Item 6.4, "Skip"** after a typed name was taken leaves the entry out, as ever, and touches neither file.
6. **A standing answer** given in the meantime ("apply to everything", by another thread of the same job) holds for a typed name that is taken, too. It does not undo a name that was typed before it.
7. **Item 6.2, a name that the system refuses** is said to be too long or to have a character that the disk does not take. The systems give one error for both.
8. **A name is refused for what is wrong with it as a place first** (a separator), then for its characters, its end, and a device's name. One reason at a time.

### 2026-12-26: by the package that built the plans and the realisers for GNOME and KDE

Each fills a gap; none changes what was ruled. What was seen is in `docs/milestones/m2/gnome.md` and `kde.md`.

9. **Item 5.1, the focus** is a field, `focus`, so that no realiser has the rule. C12 wants it on a button that neither stops nor replaces.
10. **Item 5.3, "takes no answer"** holds for what is above the buttons too, as in Files, or a Space meant for something else would check the box for all. Nothing insensitive can have the focus, so
    it is given when the second is over.
11. **Item 5.2, the entry** has the focus once a person opens the expander, as in Files. Checking the box takes it away again, since the entry is insensitive then and the keyboard would be nowhere.
12. **Item 5, the shape.** The dialog has `prefer-wide-layout`. Else its three buttons are below each other, and in a window of the default height the two files have to scroll.
13. **Item 6, `refused` on GNOME.** The reason stands in the place of the body and not beside it, and the entry has the focus and not "Skip": who is asked again wants to put it right.
14. **Item 3, "Answer…"** closes the popover that it is in, which would otherwise keep the keyboard from the question.
15. **Item 6, `refused` on KDE.** The box has a title, `refused_title`. It and the dialog come one after the other and never together. If the question moves to another window after the box was read, it begins there with
    the box again. A `/` is not refused on KDE, as KIO has put a look-alike in its place; ".." and a name that is too long are.
16. **Item 9, two more in C12**: a button "Cancel" that Escape does not press fails, by item 1; and so do the words for keeping both if one of them is empty.
17. **Item 1, "a title bar's close button".** On GNOME that of the window which asks is one: libadwaita closes the dialog for it and leaves the window (0027 amendment 25). So while a taken name is asked about, it stops the job.

### 2026-12-26: by 0041

Appended after the second reader of what M2 shows had used both apps. 18 changes what was ruled.

18. **Item 5.1, "No default response".** While the expander is open "Keep Both" is the default, and the field activates it, as "Rename" is in Files. While it is closed there is none, as ruled (0041 item 3).
19. **Amendment 9, the focus,** goes to the list again when the dialog has gone, as before it. That was so already; after the list's *menu* it was not (0041 item 14).

### 2026-12-26: by 0036 and 0039

Appended after both were decided. Not built: roadmap M3.R; M8.Mac-g and M8.Mac-d.

20. **Item 1's table** gains a fourth question, "go ahead" (0036 section 4): Escape presses "Cancel" and stops the job, on all four platforms.
21. **Item 4, macOS, "Escape does nothing in those two alerts",** is no longer the fallback, and **Deferred 1** has a method: a local event monitor while the sheet is up. If that does not work, a window of ours is the sheet in place of
    the `NSAlert` (0039 item 4).
22. **Item 1, "a title bar's close button",** is on macOS that of the question's own window, too (0039 item 4).

### 2026-12-26: by M3.R

23. **Amendment 20 is built**: the question is in all four plans, and in both realisers. As with a taken name (17), closing the window on GNOME that has it closes the question first, and so stops the job. Quitting the app is no such thing: the question is put again in a window of its own.

### 2026-12-27: by M3.G, on GNOME

24. **Amendments 17 and 23 are replaced: closing a window on GNOME is no answer to the question in it,** and the job goes on. **This changes what was ruled**, by item 1's words ("a title bar's close button") as 17 read them and as 0041 confirmed them, and wants a second reading.
    The close button of item 1 is that of the *dialog*, and no question of a job has one on GNOME. What is closed is the window of the archive, and for that 0027 item 2.3 has the rule: "A window that closes with such a question in it does **not** answer it". The question is put again in a window without a parent, as after Quit, and as on KDE.
    That libadwaita closes the dialog in place of the window is how it is built, and says nothing of what the person wants: who closes an archive while it is extracted has not asked for the extraction to stop.
    Escape presses "Cancel" as before. Any other dialog over a window (Properties, Preferences, a report, a question of ours that is no job's) still goes first, and the window with the next request, as everywhere on GNOME.

### 2026-12-27: by 0049

The second reading that amendment 24 asked for. Built with roadmap M3.U.

25. **Amendment 24:** its first half stands, "closing a window on GNOME is no answer to the question in it, and the job goes on". **Its second half is replaced: the window stays too, unless a program closes it** (0049 items 1 and 4). "As on KDE" is right only for a program's close;
    a person's is refused there by Qt. Amendments 17 and 23 stay replaced.
26. **Item 1, "a title bar's close button",** is that of the question's **own** window, where it has one. The × of the window *under* a question is no such button on any platform.

### 2026-12-27: by the second reading of M3

27. **Item 3, "in the job's row, beside its Cancel",** is not so on GNOME: "Answer…" stands *below* the text of the row, since beside it there is no room for the text at 360 pixels (0033 amendment 42, which moved it and did not say so here). Confirmed, by the picture at that width. The other three platforms are as ruled.

### 2026-12-27: by M3.AC, after the review at the end of M3

28. **Item 5.1, the third response "Replace", and "Replace" in the dialogs of the other three: not where a folder has the name. This changes what was ruled, for that case alone.** A folder is never replaced, whatever is answered (`0008` amendment 60),
    so the button said what would not be done, and whoever pressed it got no file for it (`docs/research/m3-gnome-looked-at.md` W3, `m3-kde-looked-at.md` W4). The question says that it is a folder and that it stays, and offers to stop (GNOME, KDE), to skip, and to keep both.
    `JobFileFacts::kind` says what each of the two is; `name_taken_by_a_folder` in each plan is the dialog. What else has the name, a link or a device among it, is replaced as before.
    On **GNOME** "Keep Both" is the third button and not only the expander's; the expander is called "Choose a Name", and while it is open Return in its field keeps both, as amendment 18 has it. A standing answer "Replace", given for all, still fails for a folder, and the report says so.
    What the others do: KIO offers no "Overwrite" there ("We can't overwrite a dir with a file", `copyjob.cpp`, 6.33.0). Files does not ask: its copy fails with GIO's error (`nautilus-file-operations.c`, 51.2, 4958), and where a link meets a folder its "Replace" is disabled. For Finder and Explorer nothing was found.
    *2027-01-01 (third reading):* **confirmed.** The engine never replaces a folder by a file (`0008` amendment 60), so the button promised what nothing does. What is said of the others was read again in their sources: KIO 6.33.0 has no "Overwrite" where a file meets a folder ([copyjob.cpp](https://github.com/KDE/kio/blob/v6.33.0/src/core/copyjob.cpp#L3179)); Files 51.2 goes on without asking and leaves it to GIO to fail ([nautilus-file-operations.c](https://github.com/GNOME/nautilus/blob/51.2/src/nautilus-file-operations.c#L4956)), and turns "Replace" off where a link meets a folder ([nautilus-operations-ui-manager.c](https://github.com/GNOME/nautilus/blob/51.2/src/nautilus-operations-ui-manager.c#L340), `set_replace_button_label`). Neither was run for this. Of Finder and Explorer there is still no source.
29. **Item 5, the words.** Above the body stands which job asks, as `0051` section 2 has it for the other question (`about`), on GNOME, macOS and Windows; and the text names the folder that the job writes to. The question can stand alone on the screen, and there can be two jobs. KDE's dialog has both places whole; where a folder has the name it has that one alone,
    since KIO shows no source without "Overwrite".
