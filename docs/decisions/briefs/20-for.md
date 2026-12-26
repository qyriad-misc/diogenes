# Motion 20, brief FOR: stopping is an answer, a name is an answer, and Escape is the platform's

**Position.** A person asked a question by a running job can say "stop" and can say "call it this", so both belong among the answers, once each, in the types; Escape is a gesture and not an answer, so each plan says which answer it is, following that desktop's own file manager. `0002` D7.3 keeps its force if it is read as what it protects: a dismissal never writes over anything and never proceeds. I defend the proposition in a sharpened form, which puts "stop" where no engine code has to change, makes "one name for every file" impossible to write, and forbids an Escape that stops a job without a button on the screen that says so.

All sources were read on 2026-12-26. Nothing below was run.

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| `JobPromptAnswer::StopTheJob`, which the store turns into `Cancel` | `PromptAnswer::StopTheJob`, in `diogenes-store` | If the store always translates it, it never crosses the wire. As a wire variant the engine would have to match something it can never receive |
| `JobConflictChoice::KeepBothAs(String)` | `JobPromptAnswer::KeepBothAs { name }`, with no `scope` | One name cannot serve two files. `JobConflictChoice` is `Copy` and is also the *standing* answer (`standing_choice`), which a name can never be |
| "asks again if it cannot be used" | the question says why it is asked again | Otherwise the same dialog comes back and seems to have ignored the person |
| Escape may stop the job | …**and then a visible button does the same** | An invisible key that ends a job is a trap |
| "where the platform's own file manager does that" | the file manager, **or** the platform's published guidance, cited in the rule | Explorer's and Finder's Escape are not verified by anyone here |

## The types

```rust
// diogenes-store/src/prompt.rs. Never crosses the wire.
pub enum PromptAnswer {
    Gathered(..), Proceed, Job(JobPromptAnswer), Chose(ChoiceId), Dismissed,
    /// To `PromptQuestion::Job` only: end the job that asked. The store sends `JobCommand::Cancel`.
    StopTheJob,
}

// diogenes-job-model/src/prompt.rs
pub enum JobPromptAnswer {
    Conflict { choice: JobConflictChoice, scope: JobPromptScope },
    /// Keep both, the incoming file under this name. No scope: one name cannot serve two files.
    KeepBothAs { name: JobTypedName },
    Password { .. }, EntryFailed { .. },
    Dismissed,
}
/// What a person typed, unchecked. One file name and not a path. Not a `JobItemLabel`, which is for showing.
pub struct JobTypedName(pub String);

pub enum JobPromptQuestion {
    Conflict { existing: JobFileFacts, incoming: JobFileFacts, refused_name: Option<JobRefusedName> },
    // Password, EntryFailed: unchanged
}
/// The name typed last time, and why there can be no such file here. Worded in shared code (0012 C5.2).
pub struct JobRefusedName { pub typed: JobTypedName, pub because: JobFailure }
```

Each plan gains one field per question, in that platform's own noun. KDE has it already (`KdeJobQuestionCancel`). On GNOME it is `is_close` on a response, which exists too. On macOS and Windows it is the button that already carries `MacosAlertKey::Escape` or `is_cancel`. **No realiser learns a rule.**

### Stopping as an answer: the code already thinks so

`JobStageContext::ask` returns `Result<JobPromptAnswer, JobCancelled>` (`0008` §3): to the engine, a cancelled job is already the other outcome of having asked. The store's `control_job` already withdraws every open question of a job on `Cancel`, with the comment "no answer makes a difference any more". So ruling point 1's second half answers itself. Queued questions go, no later one is raised (`job_asks` drops a question that crossed with the cancel), and staged files are cleaned up as for any other cancel.

What is missing is only the *saying* of it. GNOME's realiser has had to invent `GnomeJobReply { Answer(..), StopJob }` and send two different intents for buttons in one dialog. KDE's plan has `KdeJobQuestionCancel { StopJob, Dismiss }`. Two realisers have built this type privately, and macOS and Windows would be the third and fourth. One variant replaces them, and `Intent::PromptAnswered` becomes the only thing a job dialog ever sends.

A `StopTheJob` given to a question that is not a job's is refused with a diagnostic, as `JobAnswerDoesNotFit` is today.

## Escape: what the platforms' own code does

| | Name taken | Entry failed | Password |
|---|---|---|---|
| **GNOME Files** | Escape closes the window; the response starts as `CANCEL` ("Treat closing window as cancel action") and leads to `abort_job` | `close-response` is Cancel, which leads to `abort_job` | Cancel is `close-response`; no passphrase leads to `abort_job` |
| **KIO** | `cancelPressed()` is `done(Result_Cancel)`; `CopyJob` then ends with `ERR_USER_CANCELED` | the same, `SkipDialog` | (not KIO's: `KPasswordDialog`) |

Sources: Files 50.5, [conflict dialog](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-conflict-dialog.c), [its layout](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-file-conflict-dialog.blp), [operations](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-operations.c), [failure alerts](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-dialog-utilities.c) (`add_dialog_responses`), [password dialog](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-operations-ui-manager-request-passphrase.blp). KIO 6.33.0, [`renamedialog.cpp`](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp), [`skipdialog.cpp`](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/skipdialog.cpp), [`copyjob.cpp`](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/copyjob.cpp) (`processFileRenameDialogResult`). The dialogs for a taken name are those of copying and moving; the password one is Files' own extraction.

So for a taken name both Linux desktops agree, and GNOME's plan disagrees with both. Our GNOME user presses the key that has always meant "enough", and gets the next of forty dialogs.

**Windows.** I could not verify what Explorer's Escape does. Microsoft's guidance is usable, with its own caveat that it was written for Windows 7 and "much of the guidance still applies in principle":

- For a dialog that comes out of a task: "If users need to both cancel the dialog box and the task, give commit buttons to do both" ([dialog boxes](https://learn.microsoft.com/en-us/windows/win32/uxguide/win-dialog-box)).
- **Stop**: "Stop a currently running task and close the window. Any work in progress or side effects are not discarded", and the key listed for it is **Esc** ([UI text](https://learn.microsoft.com/en-us/windows/win32/uxguide/text-ui)).

The second corrects `0018` Amendment 8 and `windows.md` §7.4, which avoid a stopping Escape on the ground that Escape would need a button named "Cancel". It does not: "Stop" is a documented label for Esc.

**macOS.** Finder's dialog has a "Stop" button by its users' reports; whether Escape presses it is not established, here or in `macos.md` §9.3. `NSAlert` gives Escape only to a button titled "Cancel" by default, and other keys can be assigned ([Apple](https://developer.apple.com/documentation/appkit/nsalert/addbutton(withtitle:))). I therefore do **not** ask for Escape to stop on macOS. The field stays "Skip", the rule says it is provisional, and one look at a Finder settles it by changing one rule. That is the case for making it a field.

## Which is less destructive

Neither skip nor stop writes over anything. They differ in what the person knows afterwards. After a stop, they know the extraction is unfinished, because they ended it. After a skip on Escape, the job ends "done, with 1 left out", and someone who meant "stop" has the other 39 dialogs to get through or an incomplete folder that looks finished. `0013` C11 makes the job report this; it does not make it what was meant.

Proposed text for `0002` D7.3, replacing the first clause:

> `Dismissed` never does the thing that was asked about: nothing is gathered, nothing is written over, nothing destructive proceeds, a declared question resolves to `if_dismissed`. To a job's question it means: skip this one (all locked entries, for a password), and go on.
> **Which answer a platform's Escape, close button or "Cancel" gives is a field of its plan.** It is `Dismissed`, or what a visible button of the same dialog answers. It is never an answer that overwrites.

And for `0008` §3: "A dismissed prompt is skipped. Escape need not be a dismissal (`0002` D7.3)."

Only a person's gesture counts. A dialog taken down by the program (its window closed, the question withdrawn) answers nothing: `0027` item 2 stands, and closing a window must not stop a job through this door.

## Worked example 1: `notes.txt` is already there, during a merge into an existing folder

| | Buttons | Escape | A name |
|---|---|---|---|
| **KDE** | `KIO::RenameDialog` as it is, now **without** `RenameDialog_NoRename`: Rename, Skip, Overwrite, Cancel | `StopTheJob` (cannot be told from Cancel, and need not be) | `Result_Rename` → `KeepBothAs`; `Result_AutoRename` → `Conflict { KeepBoth, AllOfThisKind }` |
| **GNOME** | Cancel, Skip, Replace; opening an expander for a new name turns Replace into Rename, as in Files | presses Cancel: `StopTheJob` | typed → `KeepBothAs`; left empty ("Chosen automatically") → `KeepBoth` |
| **Windows** | the three choices stacked in the prompt frame, and "Stop" as its commit button | presses Stop: `StopTheJob` | Keep both: the engine picks |
| **macOS** | Skip, Keep Both, Replace, as planned | presses Skip (provisional) | Keep Both: the engine picks |

**GNOME gains most.** The HIG allows an alert "between one and three buttons" and wants Esc to activate the cancel button "if there is one" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). Today Skip, Keep Both and Replace use up all three, so a taken name offers no way to stop (`0018` Amendment 5). Files' shape solves it: the name moves out of the button row, and a slot is free for Cancel. An `AdwAlertDialog` can relabel a response while it is shown (`adw_alert_dialog_set_response_label`). With "apply to all" checked, Files disables the name field; we would take KIO's rule instead (Rename then means automatic names), so that keeping both *for all* is not lost. That is a borrowing under `0019` D1.2, and the rule must cite it.

**KDE gets back a button** that its users have in Dolphin and that we had to switch off: "on KDE nobody can keep both until a job can be told a name" (`kde.md`).

## Worked example 2: the person types `nul.txt` or `a/b.txt`

A typed name is hostile input, and must not go through `destination_name` in the way an archive's name does. That function *repairs* (`nul.txt` gets a `_`) and *splits* (`a/b` makes a folder). Repair is right for a stranger's archive and wrong for a person, who is there and can be told. So the engine, which alone knows the destination's rules (a FAT stick on Linux has Windows'), does this:

1. More than one component, or empty: refused.
2. `destination_name` refuses it, or returns any `changes`: refused, and `because` names the change.
3. Otherwise the no-replace commit is tried. Taken, which includes case and normalisation because the disk decides: asked again, with `existing` now the file that has *that* name.

No check in a realiser, so no four versions of the rule. Asking again is what both file managers do: Files builds the new target and goes round its loop again; `CopyJob` sets the new destination and copies again.

- **Windows destination, `nul.txt`:** asked again: "“nul.txt” is a name Windows keeps for itself. Choose another." On macOS and Linux with an ordinary disk it is simply a name.
- **GNOME:** `because` goes in the dialog's body, the field keeps what was typed.
- **KDE:** a typed `/` never arrives, because KIO's `newDestUrl()` encodes it first. `RenameDialog` has no place for a reason, so a `KMessageBox::error` comes first and then the dialog. KIO does the same itself for a malformed URL (`renamePressed`).
- **macOS and Windows** never send a name under today's plans, so never see this.

The incoming file is staged throughout (`0008` §3), so a second question costs no second extraction, and the job goes on meanwhile.

## The remaining ruling points

- **Password.** Escape stays `Dismissed` everywhere: skip what is locked (`0008` Amendment 53). This knowingly departs from Files, which aborts. The reason, as `0019` D1.1 demands: here "I do not know it" has a useful result, since the unlocked entries can still be had. Its button says so ("Keep Locked"), so nobody is misled. Stopping is offered through the job's own Cancel.
- **Unattended and scripts.** Nothing changes. Such a job is never asked, so neither new answer can arise; a script that wants to stop a job has the control verb.
- **The wire.** `KeepBothAs` and `refused_name` cross it. Host and worker are one build, so this is a build-mismatch question only.
- **Conformance.** Per platform and question: (a) some button skips one; (b) stopping is a button in the dialog, or the job's own Cancel is one gesture away; (c) if Escape stops the job, a button in that dialog does too; (d) Escape never answers `Overwrite`.
- **Work.** M2.L: Files' layout and the expander, Escape on "Stop" for a failed entry, `GnomeJobReply` deleted. M2.M: drop `NoRename`, map two results. Store: one arm. Engine: the three steps above. M2.K's Windows plan: one button, and `is_cancel` moves to it.

## Costs

1. **Escape differs between desktops.** Yes, and it is written in four rules with citations. Muscle memory crosses the apps of one desktop much more than it crosses desktops, and the vision's test is that a long-time user of *each* platform cannot tell.
2. **Stopping can throw away work.** "What is done stays done" holds for a merge (`PerFile`). When a job makes one new folder (`StagedRoot`), `0008` §5 says "cancel = delete the staging directory", so Escape at a *failed entry* late in a big extraction loses the time spent. Nothing the person had is touched and the archive still has everything, but it is a real price, and it is the strongest point against me. I pay it because the button beside the key says so, and because that is what the key does elsewhere on the same desktop. A judge who will not pay it can keep `Dismissed` for `EntryFailed` on GNOME without disturbing the rest.
3. **`refused_name` puts state into a question.** The alternative is a dialog that comes back without a word.
4. **GNOME's automatic "Keep Both" is one step further away**, inside an expander, as Files' is.

## Objections

- *"One meaning for Escape everywhere is simpler."* For us, and for nobody at the keyboard. It could also not be built on KDE with KIO's own dialog, which returns 0 for both; the price would be a dialog of our own beside a perfectly good native one (`0004`).
- *"In the first dialog Escape may mean 'not this file'."* Then "Skip" is there, labelled. A mistaken stop is noticed at once; a mistaken skip when the file is missed.
- *"Leave `Cancel` beside the question; it works."* It works by each realiser knowing that one button of a dialog is not an answer. That is knowledge about meaning, and `0001` keeps it out of realisers.
- *"`KeepBothAs` serves two platforms of four."* So does "Keep Both" as a plain button. Each plan offers what its desktop offers; the vocabulary must be able to say all of it, or it dictates the idiom.
