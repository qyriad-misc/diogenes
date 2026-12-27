# Motion 37, brief for: the window goes, and its question stays

**A close request that reaches a GNOME window with a job's question in it should close the window, leave the job running, and put the question again by itself; this is option (b), for all four questions and for every sender of the request.**
It is the only option under which closing a window means the same thing one second before a question appears and one second after, and the only one that neither loses work nor refuses the request.
Files, run today, already does the half of this that was said to have no first-party example: it lets its window go during a copy and then asks about a taken name in a window with no parent.

## What I changed in the proposition

| | Strawman | Here | Why |
|---|---|---|---|
| Plan | says nothing | one field, `window_closes`, for all four questions | the rule now sits in `asked_to_close` alone, where neither an override nor a reader of the plan finds it |
| Mechanism | the hook as built | the hook, with its return value checked and a fallback that loses nothing | today a refused hook silently brings back "a close stops the job" |
| A second Alt+F4 | not mentioned | a question that is put *again* takes no answer for its first second, whichever of the four it is | today only "name taken" has that guard |
| "As on KDE" | taken over from no. 24 | corrected: on KDE only for a program's close | the motion's fact 5 is right and no. 24 is wrong |

## A new fact: Files asks without its window

The motion says that no first-party app was found that closes the window and puts the question again. That is still literally true. But the end state it treats as foreign to GNOME, a job's question standing alone after its window was closed, is what Files does.

*Read, 51.1.* A file operation holds its window by a weak pointer (`g_object_add_weak_pointer` in `init_common`), and passes whatever that is by then to the conflict dialog (`copy_move_conflict_ask_user_action (job->parent_window, …)`), which makes it `transient-for`:
[nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-file-operations.c), [nautilus-file-conflict-dialog.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-file-conflict-dialog.c).

*Run, 2026-12-27.* Files 51.1 under `tools/headless-run --desktop gnome`, as uid 1000 in a user namespace. I copied `a-big` (60 MB) and `z-taken` into a folder that has a `z-taken`. An `LD_PRELOAD` shim delayed `splice` and refused `copy_file_range`, so that the copy took long enough.
While `a-big` was being copied, sway's `kill` went to both of Files' windows. Both went and the copy continued. When it reached `z-taken`, the only window in sway's tree was "File Conflict", asking "Replace file “z-taken”?" with Cancel, Replace and Skip.

So GNOME's own file manager accepts the parentless question where the alternative is to lose the operation. What it does *not* do is reach that state when the question came first. There the request does nothing for a taken name and stops the copy for an error (the motion's table).
The motion found no decision behind that difference, only two widgets. I do not claim Files as a precedent for the transition, only for the state it ends in.

## The argument

**1. What a close means may not depend on a race.** A question of a job comes when the job reaches the file, not when a person does something. Take somebody who presses Alt+F4 during an extraction:

| | (a) | (b) | (c) | (d) |
|---|---|---|---|---|
| a moment **before** the question comes (`0027`, fixed) | window goes, job goes on, question alone | the same | the same | the same |
| a moment **after** | window stays, **job stopped** | **the same as before** | window stays, question put away | nothing happens |

The first row is settled law (`0027` items 2.1, 2.3 and 4.5), and is what Files does. Only (b) makes the second row equal to it. Under (a) the outcome of one gesture, meant one way, flips from "goes on" to "stopped" at a moment that the person did not choose and may not have seen.

**2. The state costs nothing new.** The parentless question must exist anyway, for Quit and for a question that comes after the window went. (c) also ends there, one request later. (b) adds no state, no surface and no intent. It only adds a second way into a state already ruled on, built and tested.

**3. The two mistakes are not equal.** This is `0028`'s own first reason: "A question set aside can still be answered, skipped or stopped. A job stopped by mistake can cost everything it has done." After (b), stopping is one press on a visible "Cancel". After (a), nothing brings the job back.

I should not oversell this. `0028` found that a taken name nearly always means a merge (`PerFile`), where finished files stay, and that under (a) "entry failed" would be set aside and lose nothing. What (a) really costs is the rest of a merge, a `StagedRoot` job whose archive has a name twice, a "go ahead", and one that is easy to overlook: for a **password** a close would press "Keep Locked", and the extraction would then finish *without the locked files*, though nobody decided that.

**4. libadwaita's default describes the dialog, not the wish.** `close-response` is given on "Escape or with a system action" ([source](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-alert-dialog.c#L1044)), so the default is deliberate. For most dialogs it is right, and it stays: they belong to what the person was doing in that window.
A job's question does not. It belongs to a job that `0027` declares to serve "the person, wherever they look", and it is in this window only because the window was there.

**5. No sender has to be told apart.** Alt+F4, the overview's × and `win.close` over the bus all arrive as `close-request`. (d) has to decide whether a script's close is refused too, and has nothing in the signal to decide by. Under (b) the question does not arise.

## What it looks like in code

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomeJobQuestionsPlan {
    pub name_taken: GnomeNameTakenPlan,
    // … password, entry_failed, go_ahead as today; then, once for all four:
    /// What becomes of a question when the window that it is in is told to close, by whomever.
    pub window_closes: GnomeWindowClosedOverQuestion,
}

/// Not `GnomeJobQuestionLeft`: that is about the dialog, and this about the window under it.
pub enum GnomeWindowClosedOverQuestion {
    /// The window goes and the job goes on. The question is put again without a parent (0027
    /// items 2.3, 4.5), and takes no answer at first: the second press of a hurried Alt+F4
    /// would be one.
    PutAgainByItself { unanswerable_for_ms: u32 },
    /// libadwaita's own order: the dialog closes and the window stays. It answers what Escape does.
    LikeEscape,
}
```

One field and not four, because the meaning of closing a *window* does not vary with what is asked in it. `LikeEscape` is there because `CLAUDE.md` wants real choices exposed. To the realiser it costs an early return in `asked_to_close`.

```rust
// diogenes-realise-gnome/src/closing.rs
/// `Err`: GObject took no hook, and nobody hears of a close before libadwaita does.
pub(crate) fn before_a_window_closes(heard: impl Fn(&gtk::Window) -> glib::ControlFlow + 'static) -> Result<(), NoCloseHook>;

// prompt/mod.rs, where a job's question chooses its window
let window = shell.hears_of_closing().then(|| shell.window_of(document)).flatten();
```

**If the mechanism fails.** `g_signal_add_emission_hook` returns 0 and logs a critical message if a signal has `G_SIGNAL_NO_HOOKS` ([gsignal.c](https://gitlab.gnome.org/GNOME/glib/-/blob/2.90.1/gobject/gsignal.c#L996)). `closing.rs` ignores that return value, and then a close stops the job after all.
In its place: record a diagnostic and put jobs' questions without a parent from the start. That is an existing path (`put(None, …)`). The window is then not blocked and closes normally. It is less good to look at and loses nothing.

**Why the hook and not the invocation hint.** The hint needs less `unsafe`: one read in place of a callback with owned data. I still prefer the hook, for three reasons:

- It acts *before* libadwaita, through public API: `visible-dialog`, and `force_close`, which "succeeds even if can-close is set to FALSE" ([adw-dialog.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-dialog.c#L1968)). The hint interprets what libadwaita did *afterwards*, and relies on its doing so within the emission.
- It has one path. The hint needs two, `response` and, during the guard's second, `close-attempt`.
- It can report its own failure, as above. The hint fails in silence into the outcome that loses work.

If the judge weighs `unsafe` more heavily, the hint gives the person the same (b). The ruling on behaviour does not depend on this.

## Worked example 1: a taken name

`photos.zip` is being extracted into a folder that has `report.pdf`. "Replace “report.pdf”?" is up, and the person wants the window gone.

- **GNOME.** Alt+F4 closes the window at once. The question stands alone. A second, hurried Alt+F4 does nothing for one second. "Skip" lets the job finish and the process ends. "Cancel" or Escape stops it, because now they closed the *question*. `cargo xtask verify gnome` has a scenario for this (`its_question_outlives_the_window`).
- **KDE.** The title bar's × does nothing: `QDialog::open()` blocks the window, and Qt refuses the close unless it comes "from a call to QWindow::close" ([qguiapplication.cpp](https://github.com/qt/qtbase/blob/6.10/src/gui/kernel/qguiapplication.cpp#L2917)). `file_close` over D-Bus closes the window and the question stands alone (the motion, fact 5). No change.
- **Windows** (planned). The owner is disabled while the prompt is up, and "a disabled window receives no keyboard or mouse input from the user, but it can receive messages from other windows, from other applications, and from the system" ([Microsoft](https://learn.microsoft.com/windows/win32/winmsg/window-features#disabled-windows)). If a close arrives, the plan's documentation already says that the question is "put again without one". No change.
- **macOS** (planned). The question is a sheet. What the close button does under a sheet was not looked up, by the motion or by me. If the window closes, `0039` gives the question an `NSWindow` of its own.

The rule common to all four is about a window that *closes*. Whether one *can* be closed under a question is the toolkit's to say. GTK with an `AdwDialog` passes the request on, and Qt does not. That is a difference of idiom and no contradiction in the rule.

## Worked example 2: the disk is full, late in a job

Extraction into a new folder (`StagedRoot`), nearly done. "Problem With “video.mkv”" is up: Stop, Skip, Try Again.

- **GNOME.** Alt+F4 closes the window and the question stands alone. The person frees some space and presses "Try Again". Files does worse with its own error dialog: seen with a file that cannot be read, the same request stops the whole copy (the motion's table). Under (c) the dialog would go, the window that was to go would stay, and the job would wait behind a row in a popover, which `0028` named as its own greatest risk.
- **KDE.** × is refused, as above. KIO's dialog keeps its Cancel. No change.
- **Windows, macOS.** As in example 1. Escape sets the question aside, and a window that closes puts it again.

Here (b) also keeps two gestures apart that mean different things: Escape says "not now" to the *question*, and a close says "I am done with this *window*".

## What it costs

1. **Somebody who meant "stop everything" needs a second step.** They close the window and the question is still there. This is real, and it is the better error: the question names the file and has a "Cancel".
2. **A question without a parent departs from the guidelines**: "Dialogs should always have a parent window" and "Never pop up a dialog window unexpectedly" ([HIG](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). `0027` item 4.5 accepted this for a job without a window, and Files does the same. Here it is also the least unexpected case, since the person was looking at this very question a moment before.
3. **Some 30 lines with `unsafe`, run before each close request of the process.** They are in one file, use documented API and are held by a test. `asked_to_close` returns at once for a window that is not ours.
4. **Mutter was not run.** The overview's × and the placing of the new window are known from source only. That holds for every option here.

## Objections

**"Alt+F4 closes the thing in front, and that is the dialog."** On GNOME the dialog is no window. The shell cannot close it, and in the overview the person points at the thumbnail of the *archive's* window. When the question is a window of its own, after the first close, Alt+F4 does close it, and means Cancel.

**"Files does (d) with this very question."** It does so by GTK's grab ([gtkmain.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkmain.c#L1608)), because its dialog is a modal *window*, and does the opposite with its `AdwAlertDialog`. Two outcomes by accident of widget are no idiom to copy. (d) also gives no sign that the request was heard.

**"KDE and Windows refuse, so refuse here too."** Then GNOME would be made to imitate Qt's modality against what its own toolkit does. The platforms are peers, and none is the model for another.

**"The question comes straight back, so nothing was closed."** The window was closed, which is what was asked. A person who closes a document has not said that `report.pdf` may be replaced, or skipped, or that the other files are unwanted. Somebody still has to say.

## What I ask the judge to rule

1. **(b)**, for all four questions, and for a person's close and a program's alike.
2. By the hook, its return value checked, with parentless questions as the fallback. The test in `closing.rs` and the scenario in `verify` stay.
3. The plan says it: `GnomeJobQuestionsPlan::window_closes`, by default `PutAgainByItself { unanswerable_for_ms: 1000 }`.
4. `0028` no. 24 stands, but its "as on KDE" becomes "as on KDE when a program closes the window; a person's close is refused there by Qt".
5. `0028` item 1: "a title bar's close button" becomes "the close button of the question's own window, where it has one". Windows' prompt frame has one.
6. `0027` item 2.3 stays common to all four, with one sentence more: "This holds whoever closes the window. Whether a window can be closed while a question is in it is the platform's to say." No. 25 stands for dialogs that are no job's.

## What was run, and what was not

Run by me: Files as described above (screenshot: `/tmp/claude-0/s/696068242576/scratchpad/litigation/files-asks-by-itself.png`). Read by me: the sources linked here. Taken from the motion and not repeated: the runs of our own app on GNOME and KDE.
Proposed and not built: the field, the fallback, and the guard on the three other questions. An attempt to build the realiser's tests failed for want of the dev shell. It left build files in the repository's `target/`, and nothing else.
