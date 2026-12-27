# Motion 58, brief for: a box about what has ended is KDE's to title, and the report is titled for what is in it

**Summary.** On KDE the boxes for a failure, a refusal and a cancelled job's leftovers should have no title of ours, so that they say "Error" or "Information" as KDE's own job boxes do; the report behind "Details" should be titled "Details for torn.zip", as our Properties dialog is titled "Properties for torn.zip". Today three of the four are titled "Extracting", which is false at the moment it is shown, and is the only title among the options that says something untrue. The change is one plan field, one enum in place of an empty string, and one lookup fewer in the refusals.

## The proposition, and what I changed in it

> On KDE a box that tells of a failure, of a refusal, or of what a cancelled job left behind has KDE's own title for its kind. The report of what was not done as asked is titled "Details for {archive}". No box about a job that has ended, or that never began, is titled with what a running one is called.

| Changed | Why |
|---|---|
| "KDE's own title" is said **in code by a type**, `KdeNoticeTitle::OfItsKind`, and in the plan by documentation. No plan field for it | Question 2. Today the toolkit is handed `""`, and a comment explains it. A plan field that can hold only one value would tell a reader nothing |
| "Details", not "Details…" | The motion quotes the old label. `0033` amendment 50 took the ellipsis away, and the plan has "Details" (`plans/kde/outline.txt:210`) |
| Conformance requires `{archive}` in the title | It is why the title is worth having |

## Why

### 1. "Extracting" is false, and the other titles are not

A title is what is left of a window in the task bar and the window switcher. There "Extracting — Diogenes" says that a job is running. The reviewer read it so (`m3-kde-looked-at.md` R6). For a refusal it is worse: nothing was ever extracted. "Error" is uninformative and true. "Extracting" is informative and wrong. `0057` gave its ruling to GNOME alone, for GNOME's reasons, but the defect it names, an ending whose title cannot be told from a running job's, does not depend on the toolkit.

### 2. Three boxes are notices, and KDE titles those itself

KDE gives a message box a title from its kind if the caller has none. In 6.33.0, `KMessageDialog::setCaption` with an empty text sets "Error" or "Information" ([kmessagedialog.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagedialog.cpp#L207)). Its callers rely on that:

- `KDialogJobUiDelegate` shows a job's error with `KMessageBox::error(data->widget, data->msg)` and its warning with `KMessageBox::information(data->widget, data->msg)` ([source](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kdialogjobuidelegate.cpp#L63)). Those are our failure and our leftovers, kind for kind.
- Ark's failed extraction is `KMessageBox::error(widget(), job->errorString())` ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1254)).

That others do it is not my reason. This is: such a box is one or two sentences, read once and dismissed. Its text carries what happened, to which archive, and what to do. A title of ours would repeat the text or, as now, contradict it. And where we have nothing to add, the words should be the platform's: translated by KDE, and the same as in the box that KIO shows beside ours.

We already do this for failures ("Error — Diogenes", `docs/milestones/m3/kde-worker-gone.png`) and for refusals without a single operation. So the proposition removes an exception and adds none.

### 3. The report is not a notice, and there the guidelines decide

The report is a list of things with reasons, which somebody opens and works through. KDE's guidelines ([text and labels](https://develop.kde.org/hig/text_and_labels/), "Window titles") say:

> Give every window a distinctive title briefly describing its visible content.

> If the dialog was opened from a button or menu item, echo its label in the dialog title. … Good: Properties → Properties for [file name]

Button "Details", dialog "Details for torn.zip". It is the same pattern, and this project already follows it: `kde.window.properties-for-a-document` gives "Properties for {document}", citing this passage and Ark. GNOME's report was ruled the same way: "Details", with the archive's name under it (`0033` amendment 20).

"Information" would be the worst title for this box. The panel beside it is called "Information" too (both are visible in `docs/milestones/m3/kde-job-report.png`), and two reports of two archives would look alike in the task bar.

## What it takes

```rust
// diogenes-kde-toolkit/src/message_dialog.rs
/// What stands in the title bar of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeNoticeTitle<'a> {
    /// KDE's own for the notice's kind: "Error", "Information". `setCaption` with an empty text.
    OfItsKind,
    Ours(&'a str),
}
pub fn new_notice_dialog(ui, parent, kind: KdeNoticeKind, title: KdeNoticeTitle<'_>, text, list, read) -> …

// diogenes-plan/src/kde.rs
pub struct KdeJobReportPlan {
    /// Its title: `{archive}`. The report may come by itself, and two of them may be open at once.
    pub title: PlanLabel,
    /* as it is */
}

// diogenes-idiom-kde/src/standard.rs
report: KdeJobReportPlan { title: PlanLabel::platform("Details for {archive}"), /* … */ }
```

- **Realiser.** `ending.rs`: `put_report` fills `report.title` with the name it has already computed for the text; the two other boxes pass `OfItsKind`. `activity_of` has no caller left there. `refusal.rs`: `KdeRefusalWords::title` goes, and the search for a common operation with it.
- **The third caller**, the box about a name that was refused while a question is open (`prompt/job.rs:106`), keeps its title: "Name Cannot Be Used" is true.
- **Rule.** `kde.job.report-is-a-list-in-a-message-box` gains the guideline as a citation. An app that wants other words changes this row, as any other.
- **Checks.** `kde_every_end_of_a_job_is_told` requires `{archive}` in the title, beside its existing check of the report's text. `undeclared.rs` lists the label. `xtask`'s case "the title of a box about an error" learns "Information".
- **Documentation.** `KdeJobEndingsPlan`: "A box has KDE's own title for its kind, and the report its [`title`]." `KdeRefusalsPlan`: "Its title is KDE's own for an error."
- **Amendments.** `0033` no. 24 (it filled a gap and was not argued) and `0030` section 4, the clause on `KdeRefusalsPlan::title`. Nothing in `0051` or `0057` is touched; `0057`'s `act` stays unused on KDE.

## Two worked examples

The words for macOS and Windows are from the checked-in plans. Those realisers are not built yet, and nothing changes on the three other platforms.

### A. torn.zip: two entries are damaged; the person presses "Details"

| | What stands over the list |
|---|---|
| **KDE, now** | title "Extracting — Diogenes"; text "Not everything in “torn.zip” is as you asked." |
| **KDE, proposed** | title **"Details for torn.zip — Diogenes"**; the same text |
| **GNOME** | `AdwDialog`, "Details", with "torn.zip" under it |
| **macOS** | a sheet, which has no title: the heading "Not everything in “torn.zip” is as you asked." |
| **Windows** | an owned dialog with the heading "Not everything in “torn.zip” is as you asked" |

With KDE mended, all four name the archive and none claims to be at work. If the document has no window, KDE's report comes by itself (`kde-job-report-by-itself.png`), and in the task bar the title is all that is seen of it.

### B. photos-01.zip: only the archive was shared with the app; "Extract Here" is refused

| | What is said |
|---|---|
| **KDE, now** | title "Extracting"; error icon; "“photos-01.zip”: Only “photos-01.zip” itself was shared with this app, and not the folder it is in. Choose where to extract to." (`docs/milestones/m2/kde-refused-over-its-window.png`) |
| **KDE, proposed** | title **"Error"**; the same icon and text |
| **GNOME** | heading "Failed to Extract “photos-01.zip”", then the message |
| **macOS** | "Extracting “photos-01.zip” Has Failed", then the message |
| **Windows** | "Extracting “photos-01.zip” has failed", then the message |

The three others have a *heading inside the alert*, which is content. A KDE message box has no such heading, only a window title. That is why copying GNOME's words into it (option c) would be a likeness and not a translation.

## What it costs

1. **"Error" and "Information" are not distinctive**, against the guidelines' first sentence. I accept that for a notice of a sentence or two. It would be a poor bargain for the report, which is why the report is excepted.
2. **A refusal loses the one word that says what was asked for.** This is the real loss, so I read the messages. The archiver's own mostly name the act: "Select what is to be extracted", "An archive inside another archive cannot be opened yet", "Choose where to extract to". Some do not, or do so only in the remedy. The library's "What this is to be done to is not open any more. Open it again, and ask once more." names nothing, nor does the "mistake" text. Today's title would help there a little.
3. **Two reports about one archive share a title.** So they do today.

## Objections

**"Then a refusal should keep its operation's name."** The box answers a gesture made a moment ago, over the window it was made in. If a text is too vague by itself, the text is at fault: a script that is refused gets the message and never sees a title. Mending it helps on every platform; a title helps on one. The refusal that most needs a subject, "This app is quitting…", carries no operation, so it is titled "Error" already. And as of 2026-12-26 no gesture in the shipped app could bring this box up (`0030` amendment 12), so the change can be made before anybody depends on the word.

**"The guidelines want an imperative verb; 'Details for…' is none."** Nor is their own good example, "Properties for [file name]". The sentence that governs a dialog opened by a button is the one about echoing its label.

**"When the report comes by itself it echoes nothing."** True. Then the first sentence still holds: the title is distinctive and describes the visible content. No other option does that.

**"Use KDE's title for all four, and add no field" (a).** That saves one label and gives the longest-lived of the four boxes the name of the panel next to it.

**"'Failed to Extract', as GNOME" (c).** It is true, and better than what we have. But it needs three labels to say in the title bar what the text says below it, and it would make our failure box unlike the one that KIO shows for the same full disk.

**"It is too small to rule on."** The mend is small. But the plan's documentation says one thing and the realiser does another (W8), because the choice lives in an empty string. A named variant and a planned title end that.

## What I checked, and what I did not

Read on 2026-12-27: `kmessagedialog.cpp`, `kdialogjobuidelegate.cpp`, Ark's `part.cpp`, `batchextract.cpp` and `kerfuffle/propertiesdialog.cpp` at the tags named; the guidelines' page as served; our realiser, plans and rules; the captures named above. I corrected nothing in the motion's account of KDE.

**Not done:** nothing was compiled or run. The proposed titles were not seen on a screen, nor a long archive name in KWin's title bar. The review's other complaint, the width of the report, is not touched by this.
