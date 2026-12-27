# Decision 0049: On GNOME a window stays while a job asks something in it; only a program closes it all the same

## Status

Decided 2026-12-27; litigated (motion `37-gnome-window-closed-under-a-question.md`, briefs `37-for.md` and `37-against.md`).

The brief against prevails: option (d), built without the emission hook. One detail of its mechanism is corrected here (Escape is caught in the bubble phase, item 3.2). Replaces `0028` amendment 24 in part
and `0027` amendment 41. **Not built:** until it is, (b) by the hook stands, and loses no job.

| Asked by the motion | Ruling |
|---|---|
| 1. Which option | (d): the window stays, nothing is answered, the bell sounds |
| 2. For which questions | all four, by one field |
| 3. By what mechanism | `can-close = false` for as long as the question is in a window; no hook, no hint, no `unsafe` |
| 4. `win.close` over the bus | another case: a program's close. The window goes, the job goes on, the question is put by itself |
| 5. The plan | `GnomeJobQuestionsPlan::window_asked_to_close` |
| 6. The words of `0028` | corrected in item 5 |
| 7. `0027` item 2.3 | stays common to all four, for any window that *closes*. Whether one can be closed under a question is the platform's to say |

## Decision

### 1. The rule

> **While a question of a job is in front in a GNOME window, a person's request to close that window closes nothing and answers nothing. The error bell sounds, and window, question, what was entered in it, and job stay as they are.**
> A program that closes the window closes it: the job goes on, and the question is put again without a parent (`0027` items 2.2, 2.3, 4.5).

1. "A person's request" is whatever reaches the window from the compositor: Alt+F4, the × in the overview, sway's `kill`. The window's own ×, Ctrl+W and Ctrl+Q reach nothing under a dialog; that is GTK's and libadwaita's doing and stays.
2. It is the same for a taken name, a password, a failed entry and "go ahead", and during the first second in which a taken name takes no answer.
3. Not changed: Escape (`0028` item 1); Quit over the bus (`0027` item 5); a question that is alone in a window of its own, whose closing is Escape; a dialog that is no job's, which goes first, and the window with the next request.
4. A question that was set aside is not in the window, so it does not keep it.

### 2. The plan

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomeJobQuestionsPlan {
    // name_taken, password, entry_failed, go_ahead: as today, and
    /// What becomes of a person's request to close a window while a job asks something in it. One for all
    /// four: what closing a *window* means does not vary with what is asked.
    pub window_asked_to_close: GnomeWindowAskedToClosePlan,
}

pub struct GnomeWindowAskedToClosePlan {
    pub does: GnomeWindowAskedToClose,
    pub because: Because,
}

pub enum GnomeWindowAskedToClose {
    /// Nothing closes and nothing is answered. The dialog sounds the error bell.
    StaysWithItsQuestion,
    /// The window goes, the job goes on, and the question is put again without a parent.
    GoesWithoutItsQuestion,
}
```

- In the rules: `GnomeJobQuestionRules::window_asked_to_close: GnomeNodeRule<GnomeWindowAskedToClosePlan>`, by default `StaysWithItsQuestion`, rule **`gnome.job.question-keeps-its-window`**. Its `because` cites this record, Files (which does nothing for a taken name) and
  libadwaita's `can-close`, and says that for a failed entry Files stops the copy and that we depart from it (`0019` D1.1, `0028`).
- `GoesWithoutItsQuestion` is a real choice for an override, and must work. It is what was built until now.
- No conformance check is added: both values are sound. `GnomeJobQuestionLeft`'s documentation gains: "Not the closing of the window under it: `window_asked_to_close`."

### 3. The realiser

All of it in `prompt/alert.rs`, and **only for a job's question that is put *in* a window**. One without a parent, and every dialog that is no job's, is built as today.

1. `can-close` is `false` from before `present` until the dialog is gone. The guard no longer touches it here; it does for a question without a parent.
2. **Escape** is a `gtk::ShortcutController` with one shortcut, on `dialog.child()`, in the **bubble** phase. It must not be in the capture phase: an input method that is composing in the "Keep Both" or the password field needs Escape for itself, and would lose it to "stop the job".
   libadwaita's own controller sits further out, so ours still comes before it. While the guard lasts it takes the key and does nothing. Afterwards it does what the plan's `left` says, once, and then `force_close()`.
3. **A button** comes as `response`. It is answered as today; then `force_close()`, since libadwaita no longer closes the dialog.
4. `is_answered` is set before `force_close()`, which emits `close-response` again. That flag swallows it today and must go on doing so.
5. **What is left is somebody who closes the window**: `close-attempt`. libadwaita emits it for a button as well, just before the `response`; so it is handled in an idle callback, and dropped if `is_answered` is set by then or the dialog has gone.
   - `StaysWithItsQuestion`: `dialog.error_bell()`.
   - `GoesWithoutItsQuestion`: `Intent::CloseRequested { documents: vec![document] }`. The window then goes the way that Quit's does (`forget`, `GnomePrompts::leave`), and `show` puts the question again.

**If a part of this fails, a dialog waits.** libadwaita cannot turn a close into an answer while `can-close` is false. That is the reason for this mechanism, for either value of the field.

### 4. A program's close

`win.close`, and an action with the effect `CloseWindow`, no longer call `window.close()` directly but one method of the shell:

```rust
// shell.rs
/// A command closes `window`. With a job's question in front no key and no click gets to a command, so it is a program that asks,
/// and a question does not hold up a program (0027 item 2.2).
pub(crate) fn close_by_command(&self, window: &adw::ApplicationWindow) {
    match self.scene_window(window).and_then(|ours| ours.document()) {
        Some(document) if self.prompts.a_job_asks_in_front_of(window) => self.store.dispatch(Intent::CloseRequested { documents: vec![document] }),
        _ => window.close(),
    }
}
```

It does not consult `window_asked_to_close`, which is about a person. If a key should ever reach it after all, a window closes and nothing is lost.

### 5. What is deleted, and what the records now say

- **Deleted:** `closing.rs` with its test and all its `unsafe`, its line and `mod` in `lib.rs`, `GnomeShell::asked_to_close`, and the registration in `start`. `GnomePrompts::make_way` becomes `a_job_asks_in_front_of(&self, window) -> bool`, the same test without taking anything down.
- **`0028` amendment 24:** the first half stands, "closing a window on GNOME is no answer to the question in it, and the job goes on". The second is replaced: the window stays too, unless a program closes it. **"As on KDE"** is right only for a program's close; a person's is refused there by Qt.
  Nos. 17 and 23 stay replaced.
- **`0028` item 1,** "a title bar's close button": that of the question's **own** window, where it has one. The × of the window *under* a question is no such button on any platform.
- **`0027` item 2.3** is unchanged and common. To be read with it: "This holds for whatever closes the window. Whether a window can be closed while a question is in it is the platform's to say."
- **`0027` amendment 41** is replaced by this record. **Amendment 25** holds for dialogs that are no job's; for a job's question the dialog is not closed either.

### 6. To be shown before it is done

| | |
|---|---|
| Tests in `prompt/` | for all four questions, in a window: `window.close()` twice leaves dialog and window, with no reply. A button and Escape each give exactly one reply, and the dialog goes. Escape in the first second gives none. A stand-in key controller that takes Escape in the entry keeps it from us. With `GoesWithoutItsQuestion`, one `CloseRequested`. Existing tests that use `dialog.close()` as Escape have to press Escape or run it on a question without a parent |
| `verify gnome` | `its_question_outlives_the_window` stays as it is: it closes by `win.close`. New beside it, `its_question_keeps_its_window`: type a name under "Keep Both", `swaymsg '[title="…"] kill'` twice; archive, question and typed name are there; "Skip"; `kill` again, and the window goes |
| By hand, once | Escape on a taken name stops the job; on a failed entry it sets aside, and the window then closes at the first `kill` |

## Why

**Nothing is lost, whatever is pressed and however often.** `0028` ranks the mistakes, and a job stopped by mistake is the dear one. (b) avoids it at the first request, and then puts up a window in which a second Alt+F4 *is* "Cancel". The brief for needs a second of deafness on all four questions to
soften that. (b) also drops what was typed: the name, the check box, the password live in the widgets alone. Under (d) there is no such sequence to guard.

**It is what the window already does.** The proposition's best argument is that a close should mean the same just before a question comes and just after. But in our app, as run for the motion, ×, Ctrl+W and Ctrl+Q do nothing once the question is up, under (b) too. (b) does not make closing independent of the question; it does so for the one
route that comes from outside, and makes the four disagree. A modal question changes what can be done with a window, visibly. That is what modality is for.

**It is the platform's.** With this very question Files does the same. A libadwaita dialog that may not be closed holds its window by that property's contract. No first-party app was found that takes the window away and puts its question elsewhere, and the guidelines advise against the
result twice (a dialog without a parent; one that nobody asked for). `0027` item 4.5 accepted that where there *is* no window. That is no reason to bring it about.

**It costs the person nothing over (b).** To be rid of both with the job going on takes two gestures either way, answer and close. Under (d) the question can be answered with the archive still beside it.

**Why not (a) or (c).** Nobody defended (a): it stops the job. (c) hides a question that the person did not leave, behind a button in a popover, which `0028` named as its own greatest risk.

**Why a bell.** The request was heard and refused, and the person should learn that. It goes through the desktop's own setting. Files is silent there; this is a small addition and no other behaviour.

**Why a program is different.** `0027` item 2.2 has it: an unattended close succeeds. Nobody at a bus call can see a bell or answer a question. By giving it a channel of its own, nothing has to be told apart from one signal afterwards.

## What was checked

**Run by the judge**, 2026-12-27: a sketch in Python of item 3's shape, GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome` (sway), with the virtual keyboard and sway's `kill` (`/tmp/claude-0/s/696068242576/scratchpad/litigation/judge37/run/exp.py`, `exp2.py`).

| Done | Seen |
|---|---|
| `kill`, twice | dialog in front, window there, the typed name kept, no answer; our "somebody closes the window" branch, once each |
| then a button, then `kill` | one answer; the window goes at once |
| Escape, with the focus on a button, in the entry, on the check box; at 700 and 360 pixels | one answer each, dialog gone, window there. libadwaita's second `response` arrives after it and has to be swallowed (item 3.4) |
| a button by Return and by its mnemonic | one answer, dialog gone, and no bell (item 3.5's idle callback) |
| the first second, everything insensitive: Escape, `kill` | nothing; and the bell. The focus is then on the dialog's `GtkScrolledWindow`, inside `child()`, so ours still gets the key |
| `GoesWithoutItsQuestion`: `kill` | the window goes at the first request (the sketch destroyed it itself; our store was not in it) |
| **Escape while something in the entry takes it, as an input method does** | with our handler in the **capture** phase, as in the brief against: the entry never sees it and the job would be **stopped**. In the **bubble** phase: the entry has it, and nothing is answered |

The bell was called, not heard. The input method was a stand-in, not IBus.

**Read by the judge:**
- libadwaita 1.10.0: the host's `close_request_cb` closes the dialog in front and stops the signal ([host](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-dialog-host.c)); with `can-close` false `adw_dialog_close` emits `close-attempt` and returns, and `force_close` "succeeds even if can-close is set to FALSE"
  ([dialog](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-dialog.c)); `emit_response` calls `adw_dialog_close` before it emits `response` ([alert](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-alert-dialog.c)); Escape is a shortcut on the sheet around the dialog's child
  ([sheet](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-floating-sheet.c)).
- GTK 4.24.1 drops `GDK_DELETE` for a window whose group has a grab elsewhere ([gtkmain.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkmain.c#L1608)): the source agrees with what the motion saw in Files. `gtk_widget_error_bell` obeys `gtk-error-bell` ([gtkwidget.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkwidget.c)).
- Qt 6.10 refuses a close event for a blocked window unless it comes from `QWindow::close` ([qguiapplication.cpp](https://github.com/qt/qtbase/blob/6.10/src/gui/kernel/qguiapplication.cpp#L2917)).
- The [guidelines](https://developer.gnome.org/hig/patterns/feedback/dialogs.html) have the two sentences on dialogs that both briefs quote.
- Files 51.1 keeps its parent window by a weak pointer, as the brief for says ([source](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-file-operations.c)).

**Taken over and not repeated:** the motion's runs of our app and of Files; the brief for's run in which Files asks without its window. Mutter and GNOME Shell were run by nobody.

**Statements found wrong or too strong:**
- *`0028` amendment 24:* "as on KDE", for a person. The motion found this itself.
- *The motion:* that with `can-close = false` one "must tell a close from Escape as in (c)", so by the hint or the hook. Catching Escape is enough.
- *The brief for:* that (b) "neither loses work nor refuses the request". It loses what was typed. And that under (b) alone closing means the same before and after: ×, Ctrl+W and Ctrl+Q change under (b) as well.
- *The brief against:* that Escape may be taken in the capture phase. It would stop a job when somebody cancels a composition.

## What the losing side got right

- **A question comes when the job gets there, not when the person does something.** Somebody who presses Alt+F4 a moment too late gets a bell in place of a closed window. That is a real unevenness and the first thing to look at if this goes badly. It costs a second press and never any work, which is why it was accepted.
- **"A person who closes a document has not said that `report.pdf` may be replaced, or skipped."** True, and kept: nothing is answered.
- **Files does ask alone** once its window has gone during a copy. A question without a parent is therefore not foreign to GNOME as a *state*. This supports `0027` item 4.5 and is new evidence for it.
- **Escape says "not now" to the question, a close says "I am done with this window".** They stay two gestures here.
- **The rule belongs in the plan, once for all four questions; and a mechanism has to say what happens when it fails.** Both adopted.
- **In the overview (d) is at its weakest:** the question is small there, and the bell may be off. The brief against concedes it.

If (b) is ever wanted, it is one value in the rules (`GoesWithoutItsQuestion`), which item 6 has tested, and without the hook.

## Consequences for other areas

- **`diogenes-plan`, `diogenes-idiom-gnome`:** item 2; also the baked toy plan, and the places that take `GnomeJobQuestionsPlan` apart (`conformance.rs`, `undeclared.rs`).
- **`diogenes-realise-gnome`, `xtask`:** items 3 to 6.
- **`docs/research/gnome.md`, section 18**, gains: Escape has to be caught in the bubble phase; `can-close = false` tells a close from Escape without hint or hook; Files asks without its window.
- **KDE:** no change, in code or plan. **Windows, macOS:** no change. The plan for Windows disables the owner. Whoever builds macOS looks up what a close button does under a sheet, and follows the platform.
- **`0030` (refusals):** a program's close is never refused because of a job's question. A person's is, and that is no refusal in `0030`'s sense: the question in front says why.
- **Any later question of a job on GNOME** gets this without a word in its own plan.

## Deferred / open

1. **Mutter and GNOME Shell.** *Settled by* one real GNOME session: a taken name is asked about; Alt+F4, then the × in the overview. Wanted: the question stays, no "not responding", and a bell is noticed. *Until then:* as ruled; sway's `kill` stands in.
2. **An input method.** *Settled by* a run with IBus composing in the "Keep Both" entry, then Escape: the composition goes, the question stays. *Until then:* the stand-in in the tests.
3. **Whether the overview needs more than a bell** (coming to the front, say). *Settled by* run 1. *Until then:* no.

## Revisit if

- People report that Diogenes cannot be closed or hangs on GNOME, and a question turns out to be in front.
- Files, or GNOME's guidelines, come to close a window and leave its operation's question standing.
- libadwaita gives dialogs a way to let their window close, or lets × and Ctrl+W through to a window under a dialog. The argument that all routes agree would then need another look.
- libadwaita changes the order or meaning of `close-attempt` and `response`. The tests of item 6 show it.
- A job is found to raise question after question so that its window can hardly ever be closed, although "Apply to everything" and "Cancel" are there.
