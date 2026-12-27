# Motion 37 — On GNOME, what happens when a window is told to close while a job's question is in it?

(Raised by `0028` amendment 24 and `0027` amendment 41, both of 2026-12-27. Amendment 24 says of itself that it "changes what was ruled … and wants a second reading". Ruled by nobody.
What is below about platforms was read or run on 2026-12-27; the entry with the ways to falsify it is `docs/research/gnome.md`, section 18.)

## Question
*An archive is being extracted, and a dialog over its window asks whether to replace a file. The window is told to close. Does the job stop, does the window go and the question stay, or does the window stay?*

## Why it matters
A wrong stop can cost everything that a job has done: a `StagedRoot` job keeps nothing (`0028`, "What was checked"). A wrong "goes on" leaves a job, and a window that asks, with somebody who may have thought they had ended both.
And the answer that is built rests on some 30 lines with `unsafe` that run before every close request of the process.

## What was ruled, in order

| | |
|---|---|
| `0027` item 2.3 | "A window that closes with such a question in it does **not** answer it; the realiser puts it again as item 4 says." For all four platforms |
| `0027` no. 25 | "Where the platform closes the dialog and leaves the window, as libadwaita does for a close request, no window has closed: it is Escape, and answers what Escape does" |
| `0028` item 1 | "Escape" is "every way a *person* closes the dialog without choosing: the key, ⌘., a title bar's close button". A dialog taken down by the program ("its window closed") says nothing |
| `0028` nos. 17, 23 | on GNOME the close button of the window that asks is such a one: a taken name, or "go ahead", stops the job. `0041` confirmed 17: "It is the one place where closing a window ends a job" |
| `0028` no. 24 | replaces 17 and 23: the window goes, the job goes on, the question is put again without a parent, "as after Quit, and as on KDE" |

Item 1 and item 2.3 do not contradict each other. They leave open which of them a close request is that libadwaita gives to the dialog.

## What is built today
`closing.rs` in `crates/diogenes-realise-gnome/src/` (since `213a16a`) adds an emission hook to `GtkWindow::close-request`. If a question of a job is in front, the hook takes it down unanswered (`GnomePrompts::make_way`). libadwaita then finds no dialog, our own
handler dispatches `CloseRequested`, and the question is put again in a window of its own. `cargo xtask verify gnome` holds it (`its_question_outlives_the_window`). No field of the plan says any of this. Escape presses "Cancel" as before.

## The facts

### 1. What libadwaita does
- `close_request_cb` in [adw-dialog-host.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-dialog-host.c#L200): if a dialog is open, `adw_dialog_close` on the one in front, and stop the signal. The same function in 1.5.0, where `AdwDialog` came, in 1.7.0, 1.10.0 and `main`.
  It is connected when the window is made, so before any handler of an app; a window class's own `close_request` runs later still, since the signal is `RUN_LAST`.
- An `AdwAlertDialog` that is closed so answers with its `close-response`. **There is no property to turn this off.** `can-close = false` keeps the dialog, emits `close-attempt`, and stops the request all the same.
- The documentation says of `close-response` that it is given "if the dialog was closed by pressing Escape or with a system action". So it is meant, and not an accident of the order of handlers.

### 2. How a person gets there
Run in our staged app with the question open: **the window's × does nothing, Ctrl+W does nothing, Ctrl+Q does nothing.** The host takes both pointer and keyboard from everything under a dialog. (With no question, the same click on × closes the window.)
A close request does arrive from the compositor: seen with sway's `kill`. By source, GNOME has two such ways: Alt+F4 ([schema](https://gitlab.gnome.org/GNOME/gsettings-desktop-schemas/-/blob/master/schemas/org.gnome.desktop.wm.keybindings.gschema.xml.in)), which goes to the
focused window, and the × in the overview. It also arrives from `win.close`, which is on the bus and is what `verify` uses.

So "a title bar's close button" of `0028` item 1 is not a case on GNOME. The motion is about Alt+F4, the overview, and programs.

### 3. What first-party apps do

| | Closed how | Seen or read |
|---|---|---|
| **Files, a copy runs, nothing is asked** | any | the window goes, the app is held, the copy goes on ([persistence handler](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-progress-persistence-handler.c)). Read |
| **Files, a taken name** | sway's `kill` on the main window | **nothing happens**: window and question stay, the copy waits. × does nothing either. Run, 51.1 |
| **Files, a file that cannot be read** | the same | **the dialog goes, the copy is stopped, the window stays.** Nothing was copied, though two of three files could be read. Run, 51.1 |
| **File Roller, busy** | any | the request is ignored ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c), `fr_window_close`: `activity_ref > 0`). Read |

The two answers of Files follow from two widgets, and not from two decisions that could be found. The conflict dialog is a modal `AdwWindow`, and GTK drops a close request for a window that another one of its group blocks
([gtkmain.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkmain.c#L1608), `GDK_DELETE`). The error is an `AdwAlertDialog` in the window, with `close-response` "cancel".
In the overview GNOME Shell closes attached dialogs first and their window after them ([windowPreview.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/windowPreview.js), `_deleteAll`: "starting from the bottom-most (most-modal) one"). By that, a taken name in Files would be cancelled there. Read, not run.

**No first-party app was found that closes the window and puts the question again.** Files, File Roller and libadwaita were looked at, no others.

### 4. What the guidelines say
On [dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html): "Dialogs should always have a parent window, to which they are modal." "Never pop up a dialog window unexpectedly." "Ensure that the Esc key activates the cancel button, if there is one."
On [windows](https://developer.gnome.org/hig/patterns/containers/windows.html), of secondary ones: "closing the primary also closes the secondary". On [progress](https://developer.gnome.org/hig/patterns/feedback/progress-bars.html): windows for it are not recommended, "since the consequence of closing the window can be unclear".
**Nothing was found on closing a window while an operation asks something.** A question without a parent departs from the first two sentences; `0027` item 4.5 accepted that for a job without a window.

### 5. "As on KDE"
Amendment 24 gives KDE as an example. **For a person it is not so.** Run in our staged KDE app: with the question open, a click on the title bar's × does nothing. Our dialogs are shown with `QDialog::open()`, which blocks their window, and Qt refuses the close
("a modal window is blocking this window, don't allow close events through, unless they originate from a call to QWindow::close",
[qguiapplication.cpp](https://code.qt.io/cgit/qt/qtbase.git/tree/src/gui/kernel/qguiapplication.cpp?h=6.10), `processCloseEvent`). Item 2.3 is reached there by a program's close: with `file_close` over the bus the window went and the question stood by itself.

On Windows the plan has the owner disabled while a prompt is up (`WindowsJobQuestionsPlan`), so its × takes no click. macOS: what a window's close button does under a sheet was not looked up. Neither platform has a realiser.

### 6. What the hook is, and what else would do
- `g_signal_add_emission_hook` is [documented](https://docs.gtk.org/gobject/func.signal_add_emission_hook.html) public API of GObject, not deprecated, for any signal without `G_SIGNAL_NO_HOOKS`. GTK's `close-request` does not have that flag, and does not promise not to get it; the hook would then fail with a critical message.
  Hooks run before all handlers of a `RUN_LAST` signal. It is called for every window of the process. `glib` 0.22 has no safe wrapper.
- **If libadwaita changes its handler**, the hook still runs first. It relies only on `visible-dialog` and `force_close`, both public, and on a dialog that was closed by force no longer being counted. A test holds the last.
- **The same can be had without a hook.** While libadwaita closes the dialog, the window's `close-request` is still being emitted, and `g_signal_get_invocation_hint(window)` says so. Our handler for `response` can ask it, and tell a window's close from Escape. Run in a sketch: `response` came with
  the hint "close-request" for a close, and with none for the dialog's own. With `can-close = false`, `close-attempt` has the same hint. This is one `unsafe` call that reads, in place of a callback with owned data. It relies on libadwaita answering *within* the emission; if that changes, a close is Escape again, in silence but for our test.
- **Or by another widget.** The same `AdwAlertDialog`, presented without a parent and then made transient for the window through its root (`set_transient_for`), needs neither. Not modal, the window goes and the question stays where it is (run). Modal, GTK refuses the close, as in Files (run). It is then a window beside ours and not a dialog in it, also at 360 pixels.

## The options

### (a) The close goes to the dialog, and "Cancel" stops the job (`0028` nos. 17, 23)
**What the person sees.** The question goes, the job stops, the window stays. A second request closes it.
**For it.** It is what libadwaita documents, what Files does for its errors, and what Alt+F4 does wherever the question is a window of its own: it closes the thing in front. That thing has a button "Cancel", and `0028` rests on a visible "Cancel" being what such a gesture presses. No code, no `unsafe`, no window without a parent.
**Against it.** Nobody pressed "Cancel"; in the overview the person pointed at a window. The window that they wanted gone is still there, and the work that they had is not. For "entry failed" the same gesture leaves the question (`SetsAside`), so what a close means depends on which question is up.
**Plan and realiser.** Nothing new: `is_close` says it already.
**The common rule.** Item 2.3 stands with no. 25's reading.

### (b) The window goes, the job goes on, the question is put again by itself (`0028` no. 24, as built)
**What the person sees.** One request closes the window. The question stands alone, over "Operations" if notifications do not last.
**For it.** It takes the person at their word: a window was to close, and it closes. Nothing is lost, and "Cancel" is one press away. It is the same as after Quit, and the same as when a job asks a second after its window went, which must be handled anyway.
**Against it.** No first-party app does it. The question that was closed is back at once, in a form that the guidelines advise against, and Alt+F4 has to be pressed again to be rid of it; that press is then "Cancel".
**Plan and realiser.** The rule is `0027`'s and common, so no platform's rule sits in the realiser; but it is stated nowhere in the plan, and `asked_to_close` alone knows that a job's question makes way and any other does not.
**The common rule.** Item 2.3 to the letter, for a person as for a program.
**Cost.** The hook as built; **or (b′), the same without it**, by the invocation hint or by a window that is not modal. (b′) by the hint has less `unsafe` and depends on more of libadwaita's behaviour.

### (c) The close goes to the dialog, but is no answer: the window stays, the question is set aside
**What the person sees.** The dialog goes, the window stays, the job's row says "Waiting for an answer" with "Answer…". A second request closes the window, and then the question is put by itself (`0028` item 3.3).
**For it.** Nothing is lost, libadwaita's order (dialog first, window next) is kept, and the mechanism exists: `JobQuestionSetAside`, "Answer…". It is what "entry failed" does already, so a close would mean one thing for every question.
**Against it.** For a taken name, Escape and the close would then do different things to the same dialog. The person asked for a window to go, and sees a dialog go, with a job that waits behind it; that is the case that `0028` named as its own greatest risk. No first-party app was found with it.
**Plan and realiser.** One field beside `GnomeJobQuestionLeft`: what a close of the window does. The realiser needs to tell the two apart, so the hint or the hook, or its own handling of Escape.
**The common rule.** Kept: no window has closed, and nothing was answered.

### (d) The window does not close while it asks
**What the person sees.** Nothing happens. The question stays in front.
**For it.** It is what Files does with this very question, what Qt does with ours on KDE, what the plan for Windows amounts to, and what × and Ctrl+W already do on GNOME today. Nothing is lost and nothing moves. `can-close = false` and `close-attempt`, both public, do the most of it.
**Against it.** An app that does not react to Alt+F4 or to the overview's × looks hung to whoever does not see the question; in the overview it is small. It holds the window for a question that may be about a job the person no longer cares about. And in Files it comes from GTK's grab and may never have been meant.
**Plan and realiser.** One field, as in (c). With `can-close = false` Escape and the buttons arrive as `close-attempt` too (`emit_response` calls `adw_dialog_close`), so the realiser closes the dialog itself after each, and must tell a close from Escape as in (c). A modal window in place of the dialog needs none of that.
**The common rule.** Kept, and then only a program's close (Quit, the bus) ever reaches item 2.3, on GNOME as on KDE. Whether `win.close` over the bus is a person's or a program's must be said: it is the same signal.

## Proposition (a strawman, written to be attacked)
Added by the directing session on 2026-12-27, since a litigation needs one side to stand on; the options above were written without one.

**What is built stands: option (b), `0028` amendment 24.** A close request that reaches a GNOME window with a job's question in front closes the window, leaves the job running, and the question is put again in a window of its own; one answer for all four questions; reached by the hook that is there.

The advocate for may sharpen it (for instance to the hookless form of fact 6). The advocate against champions one of (a), (c), (d), or a better one, and says what becomes of amendment 24 and of the code in `closing.rs`.

## What the judge is asked to rule
1. (a), (b), (c) or (d) for a close request that reaches a window with a job's question in front.
2. Whether it is one answer for all four questions (taken name, entry failed, go ahead, password), or by question.
3. If (b): by the hook as built, by the invocation hint, or by another widget; and what is to happen if the mechanism fails.
4. Whether a program's close (`win.close` over the bus) is the same case.
5. Whether the plan says it, and in which field.
6. The words "a title bar's close button" in `0028` item 1, which on GNOME and KDE name a button that takes no click then; and "as on KDE" in no. 24.
7. Whether item 2.3 of `0027` stays common to all four, or says for whom it is: for a person who closes, or for any close.

Fixed, and not to be reargued: Quit loses no job and leaves the question (`0027` items 4.5 and 5); Escape does what `0028` item 1's table says; a dialog that is no job's goes first, and the window with the next request.

## Not known
What GNOME Shell itself does was read and not run. No GNOME app but Files was run. macOS was not looked at. No source was found in which GNOME's designers speak of this case.

## Meanwhile
(b), by the hook. Nothing has been released.
