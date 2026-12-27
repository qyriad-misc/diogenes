# Motion 56 — On GNOME, how is a job that failed told in the window in front?

(Raised by the review at the end of M3: `docs/research/m3-gnome-looked-at.md` W4. `0033` section 5 rules it, in one line and without an argument. Facts read on 2026-12-27.)

## Question
*An archive is open and has been deleted meanwhile. Somebody presses "Extract Here". Nothing happens, except that a button with three dots appears in the header bar. Nothing was extracted. How do they find out?*

It needs lasting shape only in one respect: `0033` has to be amended, and which of a job's ends comes to a person by itself is a rule of the platform that every later operation (adding, deleting, testing) will use. The mend itself is small.

## What happens today

| | How it is known |
|---|---|
| A failed "Extract Here" in the window in front: only "•••" appears, and stays. The same dots stood there for a moment for one that went well | **seen running** by the reviewer: `docs/milestones/m3/review/gnome-failed-and-nothing-says-so.png`, `gnome-two-failures.png` |
| Behind the dots: "Failed to Extract “v.zip”", the reason, what can be done, "×" | **seen running**, the same; `docs/milestones/m3/gnome.md`, `gnome-heading-failed.png` |
| A success has a toast with "Open Folder"; a job that left one file out has one with "Details", and its row | **seen running**, `docs/milestones/m3/gnome.md` |
| `GnomeJobWords::toast` answers `None` for a failure and for a cancelling, and `GnomeJobToasts::tell` then does nothing | **read**: `crates/diogenes-realise-gnome/src/job/words.rs:72`, `job/toast.rs` |
| `tell_ends` sends a notification only if *no* window is active. So the same failure is told when nobody looks, and not when somebody does | **read**: `job/mod.rs`, `tell_ends` |
| A *refusal* of the very same command, before a job begins, is an alert with the heading "Failed to Extract “…”" | **seen running**, `gnome-refused-heading.png` |
| The plan says it of itself: "One that failed or was cancelled has its row, and no toast" | **read**: `GnomeJobToastPlan`, `crates/diogenes-plan/src/gnome.rs:1483` |

So the worse the end, the quieter it is; and whether a person hears that their extraction did not happen depends on whether it failed a moment before the job began or a moment after.

## What has been ruled
- **`0033` section 5**: "A job that failed or was cancelled is told as today, and its row has the close button too." The same section gives what *needs attention* a toast **and** a row, and `0033` itself has the sentence "a row in a popover is not seen". No brief argued that a failure should be quieter.
- **`0030` section 4**: a refusal that nobody waits for is an alert over the window it was asked for in. Its reason against a toast: a toast wants "a short and simple title", "and ours is a reason and a remedy". "A refusal is still not a toast" (`0033`, "Consequences").
- **`0057`** gives a failure one heading for notification, row and alert: "Failed to {act} “{archive}”". Its Deferred 1: a toast cuts the end of its title too, and the plan has no words in sentence style for one.
- **`0027`**: which surfaces there are with and without a window; amendment 42, what counts as a window in front.
- **`0020` item 5**: a listing that failed with nothing read is told by the document's own page. That stays as it is.
- **The owner** has said nothing about it.

## What the platforms do

| | An operation that failed, somebody looking | Source, read on 2026-12-27 |
|---|---|---|
| **GNOME's guidelines** | "Error dialogs should be avoided where possible, since they are disruptive. For simple non-critical errors, toasts can be a good alternative." An alert is right "when it is essential that the user sees and responds to a message". "Never pop up a dialog window unexpectedly. They should only ever be displayed in immediate response to a deliberate user action." | [dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html) |
| | Toasts are for "individual events, as opposed to ongoing states"; "a short and simple title"; a button "if it is directly relevant". Banners are not for "events, one-time messages, or short-lived states" | [toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html), [banners](https://developer.gnome.org/hig/patterns/feedback/banners.html) |
| | "Don't rely solely on notifications … The app window should independently communicate all the information contained in notifications" | [notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html) |
| **Files** 51.2 | an **alert** over the window, with the reason as its body, for a failed copy ("Error while copying to “%s”.") and a failed extraction ("There was an error while extracting “%s”."), also when there is nothing to decide but "Cancel". After a long operation the dialog does not take a press at once (`delay_interactivity`) | [nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c#L7742), `extract_job_on_error`, `show_skip_dialog`, `run_dialog` |
| **Archive Manager** 44.8 | an **alert** over the window: "An error occurred while extracting files.", with the details | [fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L2676), `_handle_archive_operation_error` |

So the page says "a toast, if it is simple and not critical", and both apps show a dialog. Neither says nothing, and neither opens a popover.

**The other three platforms have not this gap.**

- **KDE:** a failure is a `KMessageBox::error` with what happened and what can be done, over the document's window (`crates/diogenes-realise-kde/src/job/ending.rs`, `tell_ending`; read. The box for a changed archive was seen by KDE's reviewer). So does Ark (`Part::slotExtractionDone`). KDE's guidelines on errors: "Silent failure — Never ever ever" ([status changes](https://develop.kde.org/hig/status_changes/)).
- **macOS and Windows, planned and not built:** a job's row is in the window itself, "in a line under the toolbar" and in the status band, and not behind a button; a failed one stays there with a close button (`MacosJobRowPlan`, `WindowsJobRowPlan`; read). Whether a line at the right end of a status band is noticed is for whoever sees it first in M8.
  Microsoft has `InfoBar` with the severity "Error: An error or problem that has occurred" ([InfoBar](https://learn.microsoft.com/windows/apps/develop/ui/controls/infobar)); Apple asks to avoid alerts that are "informative, but not actionable" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)).

## The options

### (a) A toast with "Details", which opens the popover; the row stays
- *Types:* `GnomeJobToastPlan` gains `failed: PlanLabel`, "Failed to {act_in_a_sentence} “{archive}”" or a sentence without the verb ("“v.zip” was not extracted" would need one more declared word); the button is there already for the report and gets a second meaning. `GnomeJobsButton::open` exists.
- *Gives* one way for every end: a toast says how, and what is behind it stays. It is the page's own words for an error that asks for no decision.
- *Strongest objection:* it goes after five seconds, and the title may be cut so that only "Failed to extract “family-photos-…" is left. A toast is what one learns to overlook, since every success has one. And the reason is still two steps away.

### (b) The popover opens by itself, on the row
- *Types:* a field of `GnomeJobRowPlan`; no words.
- *Gives* reason and remedy at once, where they stay.
- *Strongest objection:* a popover takes the keyboard. Whoever is typing a search when a job fails types into nothing, or presses a button there. No app was found that does it, and one that comes in the first frame of a window hangs the app (`docs/research/gnome.md` §10).

### (c) An alert, as Files, Archive Manager and our own refusals
- *Types:* `GnomeRefusalsPlan`'s dialog is used for one more case; `GnomeJobPresentationPlan` says that it is. No new words: `0057` has made the heading the same.
- *Gives* the reason and the remedy in the one place where nobody misses them; the same command fails in the same way whether before or after the job begins.
- *Strongest objection:* a job may fail after ten minutes, in the middle of a word that somebody types into the search, which is the dialog that comes "unexpectedly". Files needs a delay against just that. And three archives that fail make three dialogs.

### (d) By how soon it fails
An alert if it fails while the person is still looking at what they pressed (Files' own measure for "quick" could be taken), else a toast.
- *Strongest objection:* two answers to one question, and a number that nobody can justify. It is noted since the guidelines' two sentences, taken together, ask for it.

## Proposition (a strawman, written to be attacked)
**Option (a), for a failure alone.** When a job fails and a window of the app is in front, a toast there says that it failed and of which archive, with "Details", which opens the popover at that job's row; the row stays until it is closed, as now. If no window is in front, the notification says it, as now. The toast of a failure does not go by itself (`timeout` 0) and comes before those that wait. A cancelling gets no toast, since whoever cancelled knows; unless it left something behind.
`0033` section 5's last line is amended for GNOME; KDE, macOS and Windows stay as they are.

## What a ruling must decide
1. (a), (b), (c) or (d); and what is said about why a refusal is an alert and a failure is not, if so.
2. If (a): the words in sentence style, and whether an operation has to declare another form of its verb for them (`0057` Deferred 1 meets this); how long the toast stays, and its priority. libadwaita has 5 seconds as its default and 0 for "until manually dismissed" ([adw-toast.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-toast.c)).
3. In which window, if the job's own is open and another is in front. Today a toast comes in the one in front.
4. What a cancelled job with something left behind does, and whether one that left what was done (the reviewer's first question; `0028`) says so. The second is with the owner.
5. What several failures at once do.
6. That it is a node of the plan with a `Because`, and which test holds that no end of a job is silent. C16 or `gnome_every_end_of_a_job_is_told` might have found this, and did not: why?

## Things the advocates should weigh
- The reviewer proposed (a). The two apps do (c). `0030` chose (c) for the neighbouring case, with the guidelines open in front of it, and its reason against a toast (a reason and a remedy do not fit) holds here word for word, unless "Details" answers it.
- Which failures are there? The archive has gone or was changed, the disk is full, the folder may not be written to, the worker died. Each means that nothing, or not all, was done. Are these "simple non-critical errors"?
- The dots are the same for a job that runs and for one that has failed. Should the button look different while it has something to tell? Files marks its own when an operation has ended and the popover is closed (`add_operations_button_attention_style`, read). That could go with any of the options.

## Meanwhile
As built. It is a silent failure, and should not wait for M4.

## Not checked
Files and Archive Manager were read and not run. What a screen reader says of a toast was not listened to. Whether a toast without an end is in the way of the last row of a list was not looked at. The words of (a) were not tried in a narrow window. macOS and Windows do not exist yet.
