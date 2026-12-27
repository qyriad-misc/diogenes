# Motion 37, brief against: the window stays, and its question with it

**Position.** While a job's question is in a GNOME window, a request to close that window should close nothing and answer nothing: option (d), one answer for all four questions, with a bell so that the refusal is heard.
A *program's* close (`win.close` over the bus) still closes the window and leaves the question standing by itself, exactly as `0027` item 2.3 says, and can be told from a person's without looking at any signal.
Both can be built with libadwaita's documented `can-close` and no `unsafe`; `closing.rs` goes, and with it the present arrangement in which a broken mechanism *stops the job*.

## What the proposition gets right

- **A close is not "Cancel".** Option (a) can cost everything a `StagedRoot` job has done (`0028`, "What was checked"). I do not defend it, although libadwaita's default is (a) and its documentation means it.
- **Item 2.3 is right for a window that has closed.** I keep it, and the parentless question it needs after Quit and over the bus.
- **One request, one visible effect** is a real virtue. Under (d) somebody who presses Alt+F4 must first press a button. That is the price, and I return to it below.
- As built it works, and is tested.

## 1. The premise of amendment 24 did not survive the motion's own experiments

Amendment 24 gives three reasons. Fact 2 and fact 5 of the motion remove two of them.

- *"What is closed is the window of the archive … who closes an archive while it is extracted has not asked for the extraction to stop."* The gestures that say "close this archive" are the window's × and Ctrl+W. **With the question open, neither does anything on GNOME**, and nor does Ctrl+Q. What is left is Alt+F4 and the overview.
- *"As on KDE."* **On KDE a person's × does nothing either** (fact 5). Only a program's close reaches item 2.3 there.
- *"As after Quit."* True, but Quit is a different request: it names every window, and by `0027` item 5 no question may hold it up on GNOME ("Nothing asks; the job goes on").

So the choice is not between "closing works" and "closing is blocked". It is already blocked by the toolkit, for the pointer and for the application's keys. The proposition makes one gesture, delivered by another route, do what three plainer ones for the same wish cannot:

| With a taken name asked in the window | × | Ctrl+W | Ctrl+Q | Alt+F4, overview |
|---|---|---|---|---|
| Built now (b) | nothing | nothing | nothing | window goes; question comes back elsewhere |
| **This brief (d)** | nothing | nothing | nothing | **nothing, and a bell** |
| Files 51.1, the same question (fact 3) | nothing | not tried | not tried | nothing (seen with sway's `kill`) |

A modal question means "this first". (d) says so by every route. (b) says so by three and contradicts it by the fourth.

## 2. The proposition does not free the person from the question

Its best line is that it "takes the person at their word". Count what the person must do to be rid of both window and question while the job goes on:

- **(b):** close; the question is back, by itself; answer it. Two gestures.
- **(d):** answer it; close. Two gestures.

The same two, in the other order. What (b) adds is what happens between them:

1. **The question loses its place for good.** The document leaves the store with the window. Opening the archive again gives another document, so the question cannot come back into its window. The person must decide "Replace?" with the archive's listing gone.
2. **What they had entered is lost.** `make_way` drops the dialog and `show` later builds a new one from the job's question (`prompt/mod.rs`). A half-typed "Keep Both" name, a ticked "Apply to everything" and a typed password are held only by the widgets (`GnomeJobEntered` is read from them when a response comes).
3. **It is a dialog without a parent, and nobody asked for it.** GNOME's guidelines say: "Dialogs should always have a parent window, to which they are modal", and "Never pop up a dialog window unexpectedly. They should only ever be displayed in immediate response to a deliberate user action" ([dialogs](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/dialogs.rst)). `0027` item 4.5 accepted that where *there is no window*. Here there was one, and we took it away.

The motion found no first-party app that does this.

## 3. Failure scenarios

**A. GNOME, extracting into an existing folder; a taken name; Alt+F4.** The person has typed `report-old.pdf` under "Keep Both", changes their mind and presses Alt+F4 at the thing in front.
*(b):* the archive's window vanishes, which they did not have in mind. The same question reappears by itself, the typed name gone, and takes no answer for its first second (`unanswerable_for_ms`). By `0027` item 4.5 it does "not ask for the focus", so where a second, impatient Alt+F4 lands is Mutter's choice. Nobody has run that; it may be another app's window. If it does land on the question, it is "Cancel" and stops the job.
*(d):* a bell; the window, the question and the typed name are where they were. Escape or "Cancel" stops the job by a button that says so. No number of presses of Alt+F4 loses anything.

**B. GNOME, an encrypted archive; the password question; the × in the overview.**
*(b), by the source and not seen:* the window's preview goes, and a small window that asks for a password takes its place, belonging to nothing on the screen. A password prompt that arrives by itself just after its app's window was closed is one that people are rightly taught to distrust.
*(d):* the password is only ever asked for in the window of the archive that needs it, for as long as a person is the one closing windows.

**C. GNOME, any day on which the mechanism fails.** The hook's guard is a lookup and a registration. If the lookup fails, `closing.rs` logs, in its own words, that "a window that is closed while a job asks something in it **stops that job**". The return value of `g_signal_add_emission_hook` is not looked at; if GTK ever gives the signal `G_SIGNAL_NO_HOOKS`, the outcome is the same. The hookless form by invocation hint fails the same way: "a close is Escape again, in silence but for our test" (fact 6). `0028` ranks the mistakes: a stopped job is the expensive one. **Both forms of the proposition fail into it.**
*(d)* fails the other way. With `can-close` false, libadwaita *cannot* turn a close into a response. That is the property's documented contract: "the close button, shortcuts and `adw_dialog_close()` will result in `close-attempt` being emitted instead" ([adw-dialog.c, 1.10.0](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-dialog.c)). If our part breaks, a dialog waits.

## 4. The alternative, concretely

### The plan says it

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomeJobQuestionsPlan {
    // … the four questions, as today, and:
    /// What becomes of a person's request to close a window while a job asks something in it.
    /// One field for all four: what a window's close means may not depend on which question is up.
    pub window_asked_to_close: GnomeWindowAskedToClose,
}

pub enum GnomeWindowAskedToClose {
    /// Nothing closes and nothing is answered; the dialog sounds the error bell. The standard rule,
    /// `gnome.job-question.keeps-its-window`.
    StaysWithItsQuestion,
    /// The window goes, and the question is put by itself (0027 items 2.3, 4.5). For a caller who wants it.
    GoesWithoutItsQuestion,
}
```

At present "no field of the plan says any of this", so a rule about idiom sits in `asked_to_close`, against `0001`. The second variant keeps the built behaviour as a real choice.

### The realiser, without `unsafe`

The motion says that with `can-close = false` Escape, the buttons and a window's close all arrive as `close-attempt`, so that one "must tell a close from Escape as in (c)", by the hint or a hook. **It need not.** Take Escape ourselves, before libadwaita, and recognise a button by its `response`. What remains is somebody closing the window.

```rust
// prompt/alert.rs, only for a job's question put *in* a window. By itself, it stays as it is today.
dialog.set_can_close(false);                       // and `guard` no longer has to toggle it

let keys = gtk::EventControllerKey::new();
keys.set_propagation_phase(gtk::PropagationPhase::Capture);
keys.connect_key_pressed(/* Escape, once the guard is over: what the plan's `left` says */);
dialog.add_controller(keys);

dialog.connect_response(None, /* a button: answer as today, then dialog.force_close() */);

dialog.connect_close_attempt(/* in an idle callback, unless answered meanwhile (libadwaita announces a
    button's close *before* its `response`): match plan.window_asked_to_close {
        StaysWithItsQuestion   => dialog.error_bell(),
        GoesWithoutItsQuestion => store.dispatch(Intent::CloseRequested { documents: vec![document] }),
    } */);
```

**I ran this**, as a sketch in Python (libadwaita 1.10.0, GTK 4.24.1, `tools/headless-run`, sway), with a virtual keyboard and sway's `kill`:

| Done | Heard |
|---|---|
| `kill`, twice | close refused each time; the dialog still in front, the window still mapped, no response |
| Escape | our handler, once, as "cancel"; the dialog went. libadwaita then also emitted `close-response`, which the `already` flag in `alert.rs` swallows today |
| Return on the focused button | `response` with that button; the bell's branch not taken |
| `kill` on the next question | refused again |

The `CloseRequested` branch was not run. It is the dispatch that `asked_to_close` makes now. The bell was called, but not heard: a headless session has nobody to ring it. It is `gtk_widget_error_bell`, which has a safe binding, and goes through the desktop's own bell and its settings.

If the judge prefers (b) after all, **this is still the way to build it**: the same few lines, the other variant, no hook, no hint, and a failure that loses nothing.

### A program's close needs no detective work

`win.close` is our own `GAction`. With a question in front, Ctrl+W does not reach it (fact 2), so what activates it then is the bus. It does not have to go through `close-request` at all:

```rust
// window.rs, carry_out_catalog; and the same for GnomeActionEffect::CloseWindow
GnomeCatalogAction::CloseWindow => match self.document_asked_about_in(window) {
    // Nobody at the keyboard gets here: the dialog has the keys. A script's close is not held up by a question.
    Some(document) => self.store.dispatch(Intent::CloseRequested { documents: vec![document] }),
    None => window.close(),
}
```

That is what `close_every_window` does for Quit, and what KDE's `file_close` does in effect. Two requests that mean different things then travel by two channels, instead of being merged into one signal and told apart afterwards.

### What changes

| | |
|---|---|
| `closing.rs`, `make_way`, `asked_to_close` | deleted, with every `unsafe` block in that file |
| `its_question_outlives_the_window` in `verify` | stays as it is: it closes by `win.close`. Beside it, a new one: `kill` leaves window, question and job |
| `0028` no. 24 | replaced. Its first half stands ("closing a window is no answer to the question in it, and the job goes on"); its second is now "and the window stays, unless a program closes it". Nos. 17 and 23 stay dead |
| `0028` item 1, "a title bar's close button" | "that of the question's *own* window, where it has one" |
| `0027` item 2.3 | unchanged and common: it speaks of a window that *closes*. No. 25 becomes: "no window has closed, and nothing was answered" |
| Escape, Quit, dialogs that are no job's | unchanged |

## 5. The case against (d), answered

**"It looks hung."** In front of the person is a modal question with the rest of the window dimmed, and the bell answers the key. The honest weak spot is the overview, where the question is small and a bell may be off. I concede that one place. Leaving the overview shows why.

**"It holds the window for a job the person no longer cares about."** Then "Cancel" or "Skip" is in front of them, one press away, and (b) makes them press it as well (section 2). For "entry failed" Escape sets the question aside (`0028` item 3), and the window then closes at the first request. The question is then put by itself, by item 3.3, but after the person has seen it and left it, and not in place of a window that they pointed at.

**"`0027` says that closing never asks because of a job."** Nothing is asked because of the close. The question was there first.

**"In Files it comes from GTK's grab and may never have been meant."** Perhaps. I do not rest on Files' intention but on the principle that modality states: a window that waits for an answer is not finished with. GTK's rule for modal windows and Qt's `processCloseEvent` both state it, and Qt gives it in words. That Files' users already meet this with this very question means only that they will not be surprised.

**Why not (c)?** It also loses nothing. But it takes away a question that the person did not leave, and hides a waiting job behind a button in a popover, which is the outcome that `0028` named as its own greatest risk.

## What I could not show

Mutter and GNOME Shell were not run, by me or for the motion. That Alt+F4 and the overview reach the app as sway's `kill` does is read from source. If GNOME's designers are found to want a window to close under its question, the plan's field is the one thing to change.
