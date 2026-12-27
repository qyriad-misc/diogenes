# Motion 52 — Can somebody copy a report, one row or all of it?

Due before: M7

(Raised by M3.H as question 1 of `docs/research/kde-idiom-rules.md`, "What is not there", and by reader C of the second reading of M3. Ruled by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*An extraction left eleven files out, and the report lists each and why. The person wants to send that to whoever made the archive. What do they press?*

It needs a little lasting shape: a node in the plans, and a text that all four make alike. If the ruling is only "KDE's rows shall be selectable", it is a mend.

## What the code does today (read)

| | One row | All of it |
|---|---|---|
| **GNOME** | **yes, Ctrl+C** on the row that has the focus (`crates/diogenes-realise-gnome/src/job/report.rs`, `list_of`). Run in `verify`: "What was copied can be pasted" (`docs/milestones/m3/gnome.md`). Nothing on the screen says so, and a pointer cannot do it | no |
| **KDE** | **no.** `KMessageDialog::setListWidgetItems` sets `NoSelection`. The sentence above the list can be selected | no |
| **macOS**, planned | ⌘C, of the selected rows (`MacosJobReportPlan`) | by selecting all (inferred) |
| **Windows**, planned | Ctrl+C, of the selected items (`WindowsJobReportPlan`) | by selecting all (inferred) |

So GNOME's report is not as shut as KDE's: its rows are read-only and one can be copied. What no desktop has today is the whole.

## What has been ruled
- **`0033` section 5**: the report is "Read-only, and its text can be copied where the platform's list allows it." Amendment 20 made GNOME's Ctrl+C, "a `GtkListView` offers nothing by itself"; amendment 23 says that KDE's list allows it not.
- **`0033`, "Why a report"**: the names are kept in the account so that they outlive the archive. That is a reason to let them out of the window as well.
- `CLAUDE.md`: "Error and diagnostic messages are a feature."
- The owner has said nothing of it.

## What the platforms do

| | What can be copied of an error | Source |
|---|---|---|
| **KDE, Dolphin** | an error of a job is a `KMessageWidget`: its text can be selected, by pointer and by keys | [dolphinview.cpp](https://github.com/KDE/dolphin/blob/v26.12.0/src/views/dolphinview.cpp#L1728), [kmessagewidget.cpp, 6.33.0](https://github.com/KDE/kwidgetsaddons/blob/v6.33.0/src/kmessagewidget.cpp#L78) |
| **KDE, message boxes** | the text and the *details* can be selected; the list cannot. Details of 512 characters and more are in a `QTextBrowser` | [kmessagedialog.cpp, 6.33.0](https://github.com/KDE/kwidgetsaddons/blob/v6.33.0/src/kmessagedialog.cpp#L279), `setListWidgetItems`, `setDetails` |
| **KDE, KIO's question about a file that fails** (Skip, Retry) | nothing: a plain `QLabel` that nobody made selectable | [skipdialog.cpp, 6.33.0](https://github.com/KDE/kio/blob/v6.33.0/src/widgets/skipdialog.cpp#L28) |
| **GNOME, Files** | nothing: errors are an `AdwAlertDialog`, whose labels are not selectable in libadwaita 1.9.2, and Files does not change that. In *Properties* Files does make its values selectable | [nautilus-file-operations.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L790), [adw-alert-dialog.ui](https://github.com/GNOME/libadwaita/blob/1.9.2/src/adw-alert-dialog.ui), [the .blp](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-properties-widget.blp#L163) |
| **macOS, Finder** | **not verified** | – |
| **Windows** | a standard message box copies itself whole with Ctrl+C, title and buttons included; "apps that use non-standard message boxes will probably not have that feature" | [a Microsoft blog, 2005](https://learn.microsoft.com/en-us/archive/blogs/cumgranosalis/copy-ctrl-c-works-in-message-boxes). Explorer's own dialogs about a copy: **not verified** |

None of those read has a list of what was left out, and none has a button "Copy" on an error. So no first-party app answers the question; it is ours.

## The options
**(a) Leave it.** *Against:* eleven names are typed again by hand, or sent as a picture.

**(b) KDE only: the same text in `setDetails` in the place of the list.** One more function in the toolkit (it has `setListWidgetItems` alone). *Gives* what KDE's class can do, for one row and for all. *Against:* the details are folded away at first, so the report opens showing nothing of what it is for; and one line of text for each thing loses the rows, for a screen reader too.

**(c) A button "Copy" in the report, where the platform has no other way to all of it.** The whole report as plain text: the sentence, each heading, each thing with its reason. The text is made in one place for all four. On GNOME a button in the header bar, on KDE one beside "OK"; macOS and Windows let several rows be selected, and Ctrl+A with Ctrl+C is theirs.
*Gives* the whole in one press, that can be seen. *Against:* "a "Copy" of its own, which no KDE box has" (our own note); and it is a button for an errand that few have.

**(d) KDE's list made selectable after all**, by finding the `QListWidget` among the dialog's children and changing its mode. *Gives* rows as on the other three. *Against:* it reaches into a class that decided otherwise, and nothing holds it to the next version.

## Proposition (a strawman, written to be attacked)
**Option (c).** The store, or a function beside it, makes one plain text of a job's account from the plan's words, so that all four say the same. GNOME's and KDE's reports have a button "Copy" that puts it on the clipboard; macOS' and Windows' let all rows be selected and copied, which yields the same lines. GNOME keeps Ctrl+C for one row. What is copied begins with the archive's name.

## What a ruling must decide
1. (a) to (d), for each platform; whether one row *and* all are wanted, or all is enough.
2. Who makes the text, and in which form: with the headings, or names alone.
3. **Which name is copied:** the legible one on the screen (`legible_text` makes what cannot be seen visible), or the archive's own characters, which can turn a line round where they are pasted.
4. Whether what is "not named here" is said in the copied text. It must not look complete if it is not.
5. How GNOME tells that something was copied.
6. Whether a refusal (`0030`) and a failed job's message are to be copied as well. On GNOME they are `AdwAlertDialog`s.

## Things the advocates should weigh
- A report has names from somebody's disk in it. The person chooses to copy; nothing is sent.
- The log has the same facts. Is "copy it from the log" an answer for whoever got this archive by mail?

## Meanwhile
GNOME: one row with Ctrl+C. KDE: nothing but a picture of the screen.

## Not checked
Nothing was run for this motion. That KIO's dialog cannot be copied from is read from its code and from Qt's default for a `QLabel` ([`LinksAccessibleByMouse`](https://doc.qt.io/qt-6/qlabel.html#textInteractionFlags-prop)); it was not tried. Finder and Explorer were not seen.
