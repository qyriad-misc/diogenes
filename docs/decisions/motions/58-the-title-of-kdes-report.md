# Motion 58 — On KDE, what is a box titled that says how a job ended?

(Raised by the review at the end of M3: `docs/research/m3-kde-looked-at.md` R6 and `docs/research/m3-rules-and-seams-read.md` W8. Facts read on 2026-12-27.)

**Recommendation: mend, no litigation.** KDE's convention is clear for three of the four boxes, and its guidelines have a rule that fits the fourth. What it takes is an amendment to `0033` and one to `0030`, which the directing session can make. The rest of this motion is there in case somebody disagrees.

## Question
*An extraction has ended, and two files could not be read. "Details…" shows a box titled "Extracting". Nothing is extracting any more. What should it say?*

It needs little lasting shape: words of one platform, and whether they are in the plan or left to KDE.

## What happens today

| The box | Its title | How it is known |
|---|---|---|
| the report of what was not done as asked | "Extracting — Diogenes" | **seen running**: the reviewer, and `docs/milestones/m3/kde-job-report.png` |
| cancelled, and something was left behind | the activity, "Extracting" | **read**: `crates/diogenes-realise-kde/src/job/ending.rs:24` |
| failed | none is given, and `KMessageDialog::setCaption` then puts KDE's own, "Error" | **read**: `ending.rs:26`; [kmessagedialog.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagedialog.cpp#L207), so the box is not without a title on the screen |
| refused before it began | "Extracting", on a box of the error kind | **read**: `crates/diogenes-realise-kde/src/refusal.rs:120` |

The plan has no field for any of them. Its documentation says "Each box is titled with the job's activity" (`crates/diogenes-plan/src/kde.rs:1916`), which is false of a failure; the mend list has that sentence already (A11).
So the box for what never began says "Extracting", the one for what was begun and failed says "Error", and the one for what is done says "Extracting" again.

## What has been ruled
- **`0033` amendment 24**, by whoever wrote KDE's plan: "a box is titled with the job's activity, as before. The report's text names the archive also over a window." It filled a gap; nobody argued it.
- **`0030` section 4**: `KdeRefusalsPlan` "has `title` (the operation's activity; without one, KDE's own "Error")".
- **`0057`** ruled GNOME alone, because GNOME's guidelines on headings, and the Shell, which cuts a notification's title, were its reasons. Neither exists on KDE. It says "no other words" for KDE's plan. Its thought, that a title which cannot be told from a running job's is a fault, holds anywhere.
- **`0033` amendment 20**: on GNOME the report's title is "Details", "as its button", with the archive's name under it.
- **The owner** has said nothing about it.

## What KDE does

| | | Source |
|---|---|---|
| **KDE's own library** | a message box without a title is "Error" or "Information". "The default title is i18n("Error")" | [kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h#L529), 6.33.0 |
| **Any job of KDE's** that fails or warns, KIO's among them | `KMessageBox::error(data->widget, data->msg)`, without a title | [kdialogjobuidelegate.cpp](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kdialogjobuidelegate.cpp#L63) |
| **Ark** 26.12.0, an extraction that failed | `KMessageBox::error(widget(), job->errorString())`, without a title. So are the others in the same file, but for two: "Test Results", and "Moving a folder into itself" | [part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1254), `slotExtractionDone` |
| **Ark**, several archives, some of which failed | `KMessageBox::informationList(nullptr, i18n("The following files could not be extracted:"), m_failedFiles)`, without a title, so "Information". It is the nearest thing to our report that KDE has | [batchextract.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/batchextract.cpp#L114) |
| **Ark**, an extraction that went well | no box and no notification: nothing in its sources uses `KNotification`. It can open the folder. Plasma's list says that the job has finished | searched in the whole repository at the tag |
| **KDE's guidelines** | "Give every window a distinctive title briefly describing its visible content." "For dialog titles, describe the action being performed starting with an imperative mood verb … If the dialog was opened from a button or menu item, echo its label in the dialog title." Good: "Properties → Properties for [file name]" | [text and labels](https://develop.kde.org/hig/text_and_labels/), "Window titles" |

"Extracting" follows none of these: it is no imperative, describes nothing that is in the box, and echoes no button.

## The options

**(a) KDE's own titles for all four.** Give no title: "Error" for a failure and a refusal, "Information" for the report and for what was left behind.
*Costs* nothing: three arguments become empty. *Gives* what every KDE app has. *Against:* "Information" is the least distinctive title there can be, against the guidelines' first sentence, and our panel is called "Information" as well.

**(b) KDE's own for the three that come by themselves; the report echoes its button.** "Details for torn.zip", as our plan has "Properties for {document}" already (`kde.window.fact-sheet`).
*Costs* one field, `KdeJobReportPlan::title`, with a `Because`. *Gives* the guidelines' rule to the letter. *Against:* the report also comes by itself, where the document has no window, and then it echoes nothing that anybody pressed.

**(c) As GNOME:** "Finished Extracting", "Failed to Extract", from `activity` and `act`.
*Costs* three labels in the plan; the words are declared. *Gives* one way to say it on both. *Against:* no KDE app titles a message box so, and KDE's boxes say what happened in their text, which ours do too, with the archive's name.

**(d) As it is.** *Against:* the reviewer took it for a job that still runs.

## Proposition (a strawman, written to be attacked)
**Option (b).** On KDE a box that tells of a failure, of a refusal, or of what a cancelled job left behind has no title of ours, so that KDE gives it its own, "Error" or "Information", as it does for every job of KDE's and of Ark's. The report of what was not done as asked is opened by "Details…" and is titled "Details for {archive}", as Properties is. No box about a job that has ended, or that never began, is titled with what a running one is called.

## What a ruling must decide
1. (a), (b), (c) or (d), for each of the four boxes; whether the refusals of `0030` go with it.
2. Whether "KDE's own title" is said by the plan (a field that says so) or by its documentation alone.
3. The amendments: `0033` no. 24, `0030` section 4, and the documentation of `KdeJobEndingsPlan` and `KdeRefusalsPlan`.

## Things the advocates should weigh
- With the title the refusal loses the only word that says *what* was refused. Its text names the archive and the reason ("…so nothing was extracted"); do all of them say it, a refused "Open" among them?
- Two reports of two archives at once are told apart in the task bar by (b) and not by (a).

## Meanwhile
As built, with the documentation made true (A11 of the mend list).

## Not checked
Nothing was run for this motion. That the title of a failure is "Error" on the screen is read from KDE's source; no capture of ours shows such a box. The report's size (R6 also says that it is wider than the window for a single item) is KDE's list in it, and is not asked here: it is a fault to be looked at.
