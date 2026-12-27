# Brief 58, against: a box that nobody asked for says in its title what came of what

**Position.** The proposition is right to stop calling an ended job "Extracting", and right that a report opened by "Details" is "Details for {archive}"; but it gives the boxes that come by themselves *less* to say, and those are the boxes that need a title most. I champion a form of (c) in KDE's own words, not GNOME's: "Could Not Extract backup.zip" for a failure and a refusal, "Unfinished Files from backup.zip" for what a cancelled job left, "Finished Extracting torn.zip" for a report that comes unasked, and "Details for torn.zip" for one that was asked for. KDE's "Error" stays for the refusals that have no single operation, where it is all that can truthfully be said.

Checked on 2026-12-27 by reading sources and the pictures in `docs/milestones/m3/`. I did not run the app, and I compiled nothing.

## What the proposition gets right

- "Extracting" on a box about a job that is over is a fault, and option (d) is dead.
- Over a window, where "Details" was pressed, the guidelines' rule applies as written, and "Details for {archive}" follows "Properties for [file name]". I keep it.
- `KMessageBox` without a title is common in KDE, and is what `KDialogJobUiDelegate` and Ark do for a failed extraction.
- It costs one field. Mine costs more (below).

## 1. The motion's objection to (c) is false

It says of (c): "no KDE app titles a message box so". These do, all at the tags of 26.12.0:

| App | The box's title | Source |
|---|---|---|
| Partition Manager | "Could Not Mount File System.", "Could Not Unmount File System.", "Could Not Save Report." | [partitionmanagerwidget.cpp](https://invent.kde.org/system/partitionmanager/-/blob/v26.12.0/src/gui/partitionmanagerwidget.cpp#L426), 426 and 429; [applyprogressdialog.cpp](https://invent.kde.org/system/partitionmanager/-/blob/v26.12.0/src/gui/applyprogressdialog.cpp#L423), 423 |
| Gwenview | "Import Finished" | [importdialog.cpp](https://invent.kde.org/graphics/gwenview/-/blob/v26.12.0/importer/importdialog.cpp#L123), 123 |
| KMail | "Sending Message Failed" | [kmcomposerwin.cpp](https://invent.kde.org/pim/kmail/-/blob/v26.12.0/src/editor/kmcomposerwin.cpp#L2142), 2142 |
| Kate | "Export Failed" | [template.cpp](https://invent.kde.org/utilities/kate/-/blob/v26.12.0/addons/template/template.cpp#L697), 697 |
| Okular | "LaTeX rendering failed" | [annotwindow.cpp](https://invent.kde.org/graphics/okular/-/blob/v26.12.0/part/annotwindow.cpp#L562), 562 |

Partition Manager's and KMail's are marked `@title:window`, so they are titles on purpose. In Partition Manager the box over a failed mount is an error box with the reason in its text: our case, with another verb.

**Gwenview's is close to our report.** It is a box about a job that is done, and its text goes on to say how many documents "have been skipped" and how many were renamed (lines 91–107). It is called "Import Finished", not "Information". It also asks a question, which ours does not.

So KDE has two habits, and "as every KDE app" cannot choose between them. A reason must.

## 2. The reason: "Error" is enough where the text says what failed. Ours does not

`KDialogJobUiDelegate` queues a widget, a kind and a string, and nothing else ([kdialogjobuidelegate.cpp](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kdialogjobuidelegate.cpp#L63)). It serves every job there is and is handed no name for the operation. "Error" is the title of code that does not know. We know.

Ark can afford it, because **Ark's texts name the act**: "Extraction failed because the disk is full.", "Extraction failed: Incorrect password" ([cliinterface.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/cliinterface.cpp#L836), 836 and 843), "There was an error while extracting *file*" ([batchextract.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/batchextract.cpp#L137), 137–148).

Ours are written the other way round. They count on a heading:

- The box in `docs/milestones/m3/kde-worker-gone.png`, titled "Error — Diogenes", reads: "“backup.zip”: The part of the app that **does this** stopped unexpectedly (signal 9). It was working on the archive." Does *what*? Nothing in the box says. The sentence is in `crates/diogenes-job-proto/src/failure.rs`, in shared code.
- "This app is quitting. Open it again when it has, and **ask once more**." (`crates/diogenes-store/src/job_flow/quitting.rs:30`.) Ask what?
- "**This is done to** what is selected, and there is nothing to select from here." and "What **this** is to be done to is not open any more." (`crates/diogenes-store/src/invocation.rs`, `expect_operation` and what follows it.) These are refusals of a named operation.
- `apps/archiver/core/src/application.rs:343` leans on the heading for the archive too: "the heading over it says which archive it is about".

That answers the motion's own question, whether all refusals say what was refused. **They do not.** Today a refusal has at least the title "Extracting": wrong in form, and the only word for the act. The proposition removes that word and puts nothing in its place.

The alternative repair is to rewrite the shared sentences so that each names its act. That is worse. They are shown on four platforms, and GNOME puts them under "Failed to Extract “a.zip”", so there the act would be said twice; and the store's are about whatever operation was asked for. `0051` already ruled that such headings are composed by the platform.

CLAUDE.md: "Say what happened, to what, and what the user can do." The title "Error" says neither of the first two.

## 3. The proposition uses the guidelines once and drops them three times

"Give **every** window a distinctive title briefly describing its visible content" ([window titles](https://develop.kde.org/hig/text_and_labels/)). The motion turns this against (a): "Information" is "the least distinctive title there can be", and is our panel's title as well. The proposition then gives that very title to the box about what a cancelled job left behind, and "Error" to two more.

The rule about echoing is conditional: "**If** the dialog was opened from a button or menu item". Nobody opened the report that comes by itself, as the motion admits. The first sentence is then the rule that is left, and "Details for torn.zip" does not meet it well: details of what? The box is not a fact sheet on an archive. It is the news that a job is over.

I concede that "describe the action being performed starting with an imperative mood verb" fits none of these boxes, mine included. No action is performed in them; their one button is "OK".

## Where it goes wrong

**A. KDE Plasma: two archives, no window.** Somebody starts two extractions and closes the windows. Both fail. Each box has no parent and is opened *without activating* (`ending.rs`, `put`), so it may lie under whatever they are working in. A list of windows is then how it is found, and it has "Error — Diogenes" twice. The motion counts this against (a) for reports ("told apart in the task bar by (b) and not by (a)"); for failures (b) *is* (a).
*Mine:* "Could Not Extract photos.zip — Diogenes" and "Could Not Extract backup.zip — Diogenes".

**B. KDE Plasma: the worker dies.** This is the picture above, and it can be produced today. The person has opened, searched and extracted in this window. The box says that "the part of the app that does this" stopped, under "Error". They are told to "try again" and not what.
*Mine:* the title is what "this" refers to: "Could Not Extract backup.zip".

**C. KDE Plasma: the report comes by itself** (`kde-job-report-by-itself.png`). (b) calls it "Details for torn.zip", echoing a button that was never on the screen. The person last saw a job run, and the title does not say that it has ended.
*Mine:* "Finished Extracting torn.zip", with "Not everything in “torn.zip” is as you asked." right below. The title alone does not say that something is missing; neither does (b)'s, nor Gwenview's.

## The alternative

| The box | Title | If not |
|---|---|---|
| failed | "Could Not {act} {archive}" | |
| refused, one thing | the same | no name to show: "Could Not {act}". No operation: KDE's own |
| refused, several of one operation | "Could Not {act}" | a mixture, or settings: KDE's own |
| cancelled, something left behind | "Unfinished Files from {archive}" | |
| report, opened by "Details" | "Details for {archive}" | |
| report, by itself | "Finished {activity} {archive}" | |

A failure and a refusal share one title for one cause of concern, as `0030` has it on GNOME.

**"Could Not", not GNOME's "Failed to".** It is Partition Manager's form, and our KDE plan speaks so already: "Could not open archive" stands over an unreadable archive (`kde-refused-nothing-to-extract.png`). `0057` is not copied; it is the platform's own idiom from the same declared word. The name has no quotation marks, as in the guidelines' "Properties for [file name]".

**The ending comes first**, so it survives being cut. Breeze elides a title in its middle ([breezedecoration.cpp](https://invent.kde.org/plasma/breeze/-/blob/v6.6.0/kdecoration/breezedecoration.cpp#L702), `Qt::ElideMiddle`).

```rust
// diogenes-plan/src/kde.rs

/// What a message box is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KdeNoticeTitle {
    /// Words of ours. `{archive}` is a name from outside: through `legible_text`, and with `[*]` made harmless as in any window's title.
    Words(PlanLabel),
    /// None is given, and `KMessageDialog::setCaption` puts the kind's own: "Error", "Information".
    /// For a box of which nothing truer can be said.
    KdesOwn,
}

pub struct KdeJobPlan {
    pub activity: PlanLabel,   // as it is
    /// The same act as a bare verb: "Extract". For "Could Not {act} {archive}".
    pub act: PlanLabel,
    // …
}

/// One for each way in which a box about an ended job comes to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeJobEndingTitles {
    pub failed: KdeNoticeTitle,          // Words("Could Not {act} {archive}")
    pub left_behind: KdeNoticeTitle,     // Words("Unfinished Files from {archive}")
    pub report_asked_for: KdeNoticeTitle, // Words("Details for {archive}")
    pub report_by_itself: KdeNoticeTitle, // Words("Finished {activity} {archive}")
    pub because: Because,                // kde.job.box-says-what-came-of-it
}
// KdeJobEndingsPlan gains `titles: KdeJobEndingTitles`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeRefusalTitles {
    pub one: KdeNoticeTitle,             // Words("Could Not {act} {archive}")
    pub same_operation: KdeNoticeTitle,  // Words("Could Not {act}")
    pub other: KdeNoticeTitle,           // KdesOwn
}
// KdeRefusalsPlan gains `titles: KdeRefusalTitles`.
```

In the realiser, the report's two origins are already two callers of `put_report`: `open_report` (the button) and `tell_what_is_not_as_asked` (by itself). Each passes its title. `activity_of` no longer titles any box.

This also settles the motion's point 2. **The plan says it.** Titles that live in the realiser are how the plan came to say "each box is titled with the job's activity" while the realiser did otherwise (W8), and nobody can override a title that is not in the plan. `KdesOwn` makes leaving it to KDE a statement and not an empty string with a comment.

**A check of structure, not of English:** `failed`, `left_behind`, and both reports contain `{archive}`, and what stands before it differs from the bare `{activity}`, so no ended job is again called what a running one is.

**What it does to rulings.**
- `0057` section 3 says that the other plans "get no field and no other words", and in the same breath: "The word is in the definition for the day that a rule of theirs wants it." This is that day. No definition changes: `act` is declared by every job already (`crates/diogenes-ui-model/src/operation.rs:116`). The archiver's notes to translators say "after \"Failed to\"" and gain "or \"Could Not\"".
- `0033` amendment 24 and `0030` section 4 are amended, as under the proposition.

## What it costs

- Six templates and a word in `KdeJobPlan`, against one field.
- The archive is named in the title and again in the text, by `line`. I would keep both: `line` is also what each item of a list of refusals says, and a title may be cut.
- For a plain failure we depart from Ark, whose box says "Error". A Plasma user who has both sees two habits, as they do between Ark and Partition Manager.
- "Could Not {act}" is a composed phrase, with the open question of translation that `0057` has.

**If the judge wants less:** `failed` and `refusals.one` are the part that matters. "Unfinished Files from {archive}" could fall back to "Information" with little lost, for that text says what it is about. "Error" over "the part of the app that does this" could not.
