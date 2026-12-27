# Decision 0041: What the second reader of what M2 shows found: whose name a place in an archive has, what Return may do, how a job that cleans up looks; and which of the packages' amendments stand

## Status

Decided 2026-12-26; ruled by **a single judge without advocates**, who was also the second reader of the four plans and of the realisers for GNOME and KDE, used both apps by hand beside Ark, and applied the rulings.
What has lasting shape and two good answers was not ruled: see "Referred to litigation".

| Item | Outcome |
|---|---|
| The four amendments that change a ruling: 0024 no. 26, 0010 no. 7, 0030 no. 6, 0027 no. 19 | confirmed, all; 0010's holds for KDE too now |
| The amendments that fill gaps | they do. 0028 no. 13 stands; what it leaves out is item 3 |
| **1. KDE: the source of a name that is taken** | ruled and built: Ark's address where KDE has one, `zip:/…`; else `archive:/…` |
| **2. KDE without Plasma shows a job twice** | ruled: it stays. It is KDE's own, and Ark does the same |
| **3. GNOME: Return in the field for a name** | ruled and built: it keeps both. This changes 0028 item 5.1 |
| **4. A name as markup in a notification** | ruled and built: escaped for a server that reads markup |
| 5. `headless-run` leaves `sway` behind | not seen in some sixty sessions; stays open |
| **6. `plan --explain` and what drops down** | ruled and built: it is a surface |
| 7. A folder dialog that says "Extract To" | ruled, for M3.A |
| 8, 9. What stands in the way of 0033, 0034, 0036, 0039 | said, not built |
| **10. A plan node that a realiser cannot do** | ruled and built: said when the app starts, so `verify` fails |
| 11. `Hidden` while disabled, in GNOME's header bar | confirmed |
| 12. Dialogs that nobody has seen | open: M6 for the password, M3.H for the others |
| **13. A cancelled job that cleans up** | ruled and built: "Cleaning up…", and nothing to press |
| **14. The keyboard after a menu and after "Stop"** | ruled and built: the list has it |
| **15. Which archive it was, when a job ends badly on KDE** | ruled and built: the box names it |
| A narrow window on GNOME; Finder's "Stop"; "Cancel" and "Stop" on Windows | **referred** (1, 2, 3) |

## Decision

### The amendments that change a ruling

| Amendment | | Why |
|---|---|---|
| 0024 no. 26, on KDE "Open Anyway" takes the place of "Open…" | confirmed | seen: the toolbar's "Open" is a finger's breadth above the message. Two more buttons called "Open…" side by side, of which one means another file, is what the owner found confusing in the menu (0019 D1) |
| 0010 no. 7, an untouched list stays at its beginning when sorted | confirmed, and KDE does it too | on KDE two clicks on "Size" showed the *smallest* files, the largest being out of sight above. Ark, run beside it, stays at the top |
| 0030 no. 6, C16 | confirmed | the type cannot see that a sentence asks |
| 0027 no. 19, Windows tells of an end only when no frame has | confirmed | Microsoft, read again: "Use either a progress dialog or an action success notification, but not both" |

### The amendments that fill gaps

All were read against the code and most were seen running. Those that somebody asked about:

- **0021 no. 29**, "Do not ask again" with "Close Current Tab": as in Dolphin, whose `closeEvent` keeps the check whichever button is pressed (26.12, `dolphinmainwindow.cpp`), and better, since Dolphin keeps it for Cancel as well. **No. 34** stands. **No. 37** is
  settled by 0040 item 10.
- **0027 nos. 10 and 11** are right on the screen: a failure stays where somebody can read it, and nothing else does.
- **0028 no. 17**, the window's close button answers as Escape: 0028 item 1 says so in as many words. It is the one place where closing a window ends a job.
- **`accept_label`** and **`quit_from_outside`** (0018 no. 12, 0021 no. 36) are choices about a platform and belong in the plan, where they are.

### 1. Where a file in an archive is, on KDE

Ark asks KDE by which scheme it goes into such an archive (`KProtocolManager::protocolForArchiveMimetype`, in `kerfuffle/queries.cpp`) and says "ark:" only if there is none. So a person who has `kio-extras`, which Plasma's file manager needs for the same thing,
sees `zip:/home/…/backup.zip/one.txt` in Ark, and in Dolphin's address bar. **We ask the same question**, and KDE then finds the file's date by itself. Where there is no worker the scheme is `archive`: it is an
English word and nobody's name. It is also that where the contents are in doubt (0024, 0031): KDE's worker may read another file under that name than the one that is asked about, and would show its date.

This replaces the first sentence of 0018 no. 10.

### 2. Two displays of one job

Without Plasma's list KDE opens a window of its own for a job, over whatever is there, and it takes the keyboard from a question that was asked in its first half second. Ark 26.12 was seen to do exactly that. With Plasma, or a stand-in for its list, neither happens. To hold a job back
from KDE's tracker while a question is open would hide it from Plasma's list too, which is where our users look. It stays.

### 3. Return in the field for a name

> While the expander is open, "Keep Both" is the dialog's default and the field activates it. While it is closed there is no default, as ruled.

0028 item 5.1 wanted no default so that no key that was meant for something else costs a file. That reason does not reach here: nothing is replaced by "Keep Both", the field has the keyboard because a person has just opened it, and the
dialog takes nothing in its first second. A field in which Return does nothing seems broken; in Files it renames. The words are in `GnomeKeepBothPlan`'s documentation, beside those that make the button not destructive.

### 4. Notifications

GLib sends the body as it is (`gfdonotificationbackend.c`, 2.88), and a server that says `body-markup` reads it as markup: seen with the stand-in, `<b>R&D<b>.zip` went out as it stands. It is escaped if the server says so and nobody has `org.gtk.Notifications`: if somebody
has, GLib talks to that and to nobody else, and GNOME Shell shows such a body as plain text. Titles are plain in both.

### 7. "Extract To"

"Extract To…" is the command's name, and as a button it is not English: Ark's says "Extract". The vocabulary needs a phrase for what an operation does, apart from the action's name (`extract`: "Extract"), and a dialog that gathers for an action whose name ends in a preposition uses that. M3.A, which changes the
vocabulary anyway. Until then the button says what the menu said, which is at least true.

### 8, 9. What later packages will meet

- **0033 on KDE.** `job/ending.rs` decides by itself which kind of box an ending has. That has to become the plan's, by `JobEndStanding`. The box says which archive it is now, so that much is done.
- **0033 on GNOME.** Rows have no close button, and `untold` keeps an ending for the next window only; a row that was put away needs the store's `put_away`.
- **0034.** Both realisers show the row of a queued job as one at work: GNOME's `line` knows no `JobState::Queued`, and KDE's row says the activity whatever the state. Neither is hard; `GnomeJobWords::stopping` is the place on GNOME.
- **0036.** "Extract Anyway" is a job's question of a fourth kind. Both realisers match on the kinds without a wildcard, so they stop compiling, which is right.
- **0039** is macOS' alone, which has no realiser. `NSAlert` gives its first button Return by itself, and in the alert for a taken name that is "Replace": `MacosAlertKey::None` says now that it has to be taken away.

### 10. What a realiser cannot do

Each realiser goes through the plan as it starts and says what it has no code for: a form, the settings, a menu of recent documents, what leaves a list by drag. Before, two of these were silent and the rest waited for somebody to come to them. `verify` fails for every line the
app prints, so a package that plans such a node is red until its realiser follows.

### 13. A job that takes back what it made

Run with 200 entries 1900 folders deep in memory. On **GNOME**, before: "Cancelling…" until the job confirmed it, which is at once, and then a row like any at work, with a Cancel that could be pressed. Now the line is "Cleaning up…" while the job is `CleaningUp`, cancelled or done, the
button cannot be pressed, and the bar moves without a share. "Cancelling…" holds for `Cancelling` too. The words are in the three plans that have rows (`cleaning_up`).

On **KDE** the row, KDE's window and Plasma's entry go in the moment of the cancel, and the folders are taken away in silence. A `KJob` that is killed is gone, and so it is with everything of KIO's. That stays: a row for a job
that KDE says is over would be ours alone. The process waits for it (0027 no. 29).

### 14. Where the keyboard is

A widget that goes takes the keyboard with it, and what is left then is the realiser's to say. Two were wrong. On GNOME no key reached the list after its menu had closed, whichever way. On KDE none did after "Stop". In both cases the list has it again. It is no field of a plan:
that something in a window has the keyboard is not a choice about a platform.

### 15. An ending without a name

"This does not look like an archive.", titled "Error", over a window whose tab may be another by then, or over none: the box has the refusals' form now, "“backup.zip”: …" (`KdeJobEndingsPlan::line`).

## Why

**Whose judgement "as Ark does" is.** Three times a claim about Ark decided, and each had been read and not run. Ark was in the Nix store all the time. Run beside ours, it agreed with the packages twice (item 2, 0021 no. 29 by its source) and not in items 1 and in the sorting. So:
what is said of an app that can be run is to be run.

**13, one word for two cases.** The store knows whether a job that cleans up was cancelled, and does not tell. Telling would let the row say "Cancelling…" to the end. But a job that is done can clean up for as long (0036 section 5.4), and there "Cancelling…" would be false and the bar at 100 % no better. "Cleaning up…" is true of both and needs nothing of the store.

## What was checked

2026-12-26. What was run, and what was seen: `docs/research/ui-side-looked-at.md`, `docs/milestones/m2/gnome.md` and `kde.md`.

- `cargo xtask verify gnome` and `verify kde` after all of it, with what is new in them: extracting twice with keys alone, a question while another window is in front, Return in the field, "Stop" with keys alone.
- The realisers were read whole against 0001. They decide little. What they do decide, beside item 8: how wide a row's text runs, how much room is between rows, that lists over 480 pixels scroll (GNOME). KDE's four switches on the tab widget are in the plan's documentation and not in a field. No string
  that a person reads is a realiser's own but "@" before a time that no calendar holds.
- No `Because` was found that cites a ruling which has changed. Fifteen say "no source found", and say whose habit they follow.
- **macOS and Windows** were read as plans. What the plans lean on most was looked up again: Apple on alerts, on toolbars and on `NSAlert`'s keys; Microsoft on progress dialogs and commit buttons.

**Not checked:** GNOME Shell, Mutter, Plasma, a Flatpak, a screen reader, a right-to-left language, the end of a session, release builds; the password dialog in the running app.

## Referred to litigation

| Question | Why it is not decided here | Meanwhile |
|---|---|---|
| **1. What goes first when a window on GNOME is narrow?** At 460 pixels, which is half of a small screen, "Size" and "Modified" keep their 400 and the name is "$… t". Files drops columns; the guidelines want an app to work at 360. Candidates: a column has a width from which on it is shown, by the plan (`GnomePlanCondition` exists, for the header bar); the name has a least width and the list scrolls sideways; one two-line row in place of columns | the form of a column in the plan, on GNOME at least, and what the definition says of a column's weight. Before M3.D | the name is unreadable there |
| **2. Must macOS' alert for a taken name have "Cancel" or "Stop"?** Apple: "If there's a destructive action, include a Cancel button to give people a clear, safe way to avoid the action." Ours has "Replace", "Keep Both", "Skip", and Escape leaves the question. Finder's has "Stop" by its users' accounts. With four buttons it breaks the rule of three | 0028 item 1 ruled it for want of knowledge of Finder (its Deferred 2). The sentence of Apple's was not before it. Before M8.Mac-d | "Skip" is the safe one, and does not say so |
| **3. "Cancel" or "Stop" on Windows?** Microsoft: "Label the button Cancel if canceling returns the environment to its previous state (leaving no side effects); otherwise, label the button Stop". An extraction that makes one folder leaves nothing; one into a folder that is there leaves what was done. The row says "Cancel" for both | the store would have to know the commit unit, which 0028 Deferred 3 left open for another reason. Before M8.Win-e | "Cancel" |

## Consequences for other areas

- **0028 item 5.1** has an amendment (item 3), **0018 no. 10** too (item 1), and **0004** one for the supplement's sixth function.
- **M3.C** has "Extract All" on an archive that could not be read, by 0040 item 8. Seen on both desktops: it asks for a folder and then says that this is no archive. The button is on the screen, and enabled, beside "Could not open archive".
- **M3.H** counts the toolkit anew by 0038.
- **"Extract Here" of everything** puts loose files loosely beside the archive, where Dolphin's command of nearly that name makes a folder. That is M5.B, and the first thing a KDE user will hold against it.
- **Ctrl+E** in Ark extracts what is selected, if something is. Ours extracts all. Whoever has Ark's in the fingers gets more than they wanted, after a dialog titled "Extract All". Not changed: with M3.A's phrase, or on the owner's word.

## Revisit if

- KDE's worker for archives and `rust-zip` are seen to differ on an archive that is not in doubt.
- Somebody presses Return in the field and did not mean it.
- "Cleaning up…" stands for minutes and people take the app for stuck: then the row can count what is gone (`JobProgressSnapshot::removed`).

## Amendments

Nothing above this heading was changed.

### 2026-12-26: whose item 7 is

1. **Item 7, "M3.A, which changes the vocabulary anyway".** In the roadmap M3.A is the store's derivations and changes no vocabulary. The phrase goes with **M3.C**, the definition. 0040 "Referred" 2 has put the same thing to litigation, as a part of
   what a definition may say without the app's code: motion 29. If that is ruled first, M3.C does what it says.
2. **"Referred", 1, "Files drops columns".** It does not. Files 51.1, run in its list view at 460 and at 360 pixels, keeps all three, as wide as what is in them, and cuts the name in its middle (motion 30; `docs/research/gnome.md`, §12).
3. **"Consequences", Ctrl+E.** The owner has answered: as in Ark (0019 D16). It is a rule of KDE's resolver alone.
4. **Item 7** is done, by M3.T and as 0042 section 5 rules it: the button says "Extract" for every named action that asks, whatever its name ends in.
5. **Item 1** holds for documents that are archives. Of any other kind the source is a `file:` address below the document's path (0052 section 5; built by M4.K).

### 2026-12-27: by 0064 (not built: roadmap M3.AM)

6. **"What was checked", what the realisers do decide:** how wide a row's text runs, how much room is between rows, that lists over 480 pixels scroll. That is no longer let pass. Each is in the plan, by 0064 section 3. The old text stands as history.
