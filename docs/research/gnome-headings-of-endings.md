# What GNOME says of an operation that has ended

As of 2026-12-27, for motion 45. **Read, not run:** the guidelines as served that day (and their source, `main`), Files 51.1, and the English strings (`po/de.po`, `msgid`) of the `main` branches of Software, Settings, Web, Boxes, Image Viewer (Loupe), Document Viewer (Papers), Disks, Text Editor and File Roller (`master`) as of 2026-12-26 or -27. Console and Disk Usage Analyzer were asked for and could not be had. The strings were searched for "failed", "cancelled", "finished", "complete", "could not", "unable", "cannot", under 75 characters.

## The guidelines

- **Headings:** "Headings follow a standard form and do not form complete sentences. In this form, auxillary verbs (such as “have” and “is”) and articles … are omitted. For example, a heading would typically be written as “Three Documents Updated”, as opposed to “Three Documents Have Been Updated”." (sic; [writing style](https://developer.gnome.org/hig/guidelines/writing-style.html), "Heading Style")
- **Or informal:** "In some cases, a heading can be given a more informal style by expressing it as a regular sentence. … Write the heading as a sentence, including auxillary verbs and articles. Use sentence capitalization." "File has changed on disk".
- **The page is not of one mind:** its example of header capitals is "Document **Cannot Be** Found".
- **The title of a notification** is "written in header capitalization", and "should be understandable from the title alone" ([notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)). So the informal form is not open for it.
- **Toasts** "should use the informal heading style" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)).
- **Error dialogs** "should be avoided where possible"; of their headings the page says nothing ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)).

## What the apps write

| Form | Examples |
|---|---|
| **A heading in capitals, no auxiliary** | "Software Updates Failed", "System Upgrade Complete" (Software, titles of notifications: `gs-update-monitor.c`); "Security Checks Failed", "Operation Cancelled" (Settings) |
| **A heading in capitals, "Failed to" or "Unable to"** | "Failed to Edit Image", "Failed to Save Image" (Loupe); "Failed to Print Document", "Unable to Open Document" (Papers) |
| **A heading in capitals, "Could Not"** | "Could Not Display “%s”" (Files, `nautilus-mime-actions.c`); "Could Not Open File" (Text Editor) |
| **Sentence capitals, no auxiliary** | "Connection to “%s” failed", "“%s” download complete" (Boxes); "Repair failed", "Disk image copying complete" (Disks) |
| **A whole sentence** | "There was an error while extracting “%s”." (Files); "The update was cancelled." (Software: the *body* under a title); "An error occurred while extracting files." (File Roller) |
| **A gerund with its object, and then "failed"** | "Installing the web application ‘%s’ (%s) failed: %s" (Web, `ephy-webapp-provider.c`; an error's text and no heading). The nearest to ours, and without "has" |
| **"… Has Failed", "… Was Cancelled", "… Has Finished" in capitals** | **none found** |
| **A gerund with its object and "Failed", in capitals** | "Reclaiming Free Space Failed" (Pika Backup, GNOME Circle, the main text of an error message: [execution.rs](https://gitlab.gnome.org/World/pika-backup/-/blob/main/src/widget/detail/backup/execution.rs)). It has no quoted name, and the same app has "Failed to Mount" and five more of that form. Found later than the rest, by the judge of 0057 |
| **An ending, and then a gerund** | "Finished downloading %s" (Web, the *body* of a notification whose title is "Download finished": [ephy-download.c](https://gitlab.gnome.org/GNOME/epiphany/-/blob/main/embed/ephy-download.c)); "Stopped Receiving Updates" (Software). "Cancelled …ing" was found nowhere |

**Files on extracting, word for word** (`nautilus-file-operations.c`): while it runs "Extracting “%s”"; done, "Extracted “%s”" and "Extracted “%s” to “%s”"; failed, in the list of operations "Error extracting “%s”", and in the dialog "There was an error while extracting “%s”."; cancelled, "Cancelled" on the line below (`nautilus-progress-info.c`). Its notification at the end has the title "File Operations" and the body "All file operations have been completed" (`nautilus-progress-persistence-handler.c`).

**That dialog has been changed since, on `main`:** its heading is "Failed to Extract “%s”", by a commit of 2026-10-30 whose reason is the guidelines on headings ([ef962e0e](https://gitlab.gnome.org/GNOME/nautilus/-/commit/ef962e0e5f362d730e56137418f662ab7a4b953e), "Follow HIG writing style in dialog headings"). It is in no release: 51.1 and 51.2 have the sentence above.

"Extraction not performed" and "Extraction completed successfully" are File Roller's (`fr-window.c`, 44.8).

**The mixture of the two forms exists, though not for an ending.** The same catalogues were searched for "Has", "Was", "Have", "Is", "Are", "Were" and "Been" before a capital (under 90 characters), and four strings were found: "File Has Changed on Disk" (Text Editor), "System Has Reached End of Life" (Software), "Secure Boot Has Problems" (Settings, where "has" is no auxiliary) and "Disable While a Mouse Is Connected" (Settings).
The first is the guidelines' own example of the *informal* form, "File has changed on disk", in the other form's capitals.

To falsify: the same search in the apps that were not looked at.

## A title that is cut

**GNOME Shell shows the title of a notification on one line and cuts its end,** at 51.0 and `main`: a plain `St.Label` ([messageList.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/messageList.js)) with `PANGO_ELLIPSIZE_END` ([st-label.c](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/st/st-label.c)). The expander opens the body and not the title, so that of a notification without a body nothing else can be had. The banner is 34 em wide ([_notifications.scss](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/data/theme/gnome-shell-sass/widgets/_notifications.scss)), which leaves about 425 pixels for the title (reckoned, not measured).

With a name of 50 characters, "Extracting “…”" in Inter Bold is 486 pixels wide, so whatever comes after the name is not seen. **Seen in a replica** (GTK 4.24.1, one line of 425 pixels), not in GNOME Shell. To falsify: the notification of a long name in a real shell.
