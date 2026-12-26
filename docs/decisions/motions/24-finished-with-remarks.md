# Motion 24 — What is a person told of a job that finished, with remarks or without, and where?

(Referred by `0032` "Referred to litigation" row 4; its items 2 to 4 and 7 wait
for it. It rests on `0013` C11 and `0029`, which answered a script. Due before
M3's realiser packages M3.G and M3.H. The roadmap says "M3's job surfaces", but
no package of M3 has them in its row; the ruling must name one.)

## Question
*An extraction ends. It may have done everything; or left some entries out,
called others by another name, merged two folders into one, given a weaker
guarantee than usual. What does a person see, where, for how long, and how do
they make it go away?*

What there is, by the code, the plans and the captures of M2:

| The end | GNOME | KDE | macOS, Windows (plans only) |
|---|---|---|---|
| all done, our window in front | **nothing**: the button for jobs goes | nothing of ours: the row goes. KDE's own window for the job goes too | nothing: the row goes |
| all done, no window of ours active | a notification: "Extracting “backup.zip” Has Finished" | Plasma's notification says it. **Without Plasma, nothing** (`kde.md`) | a notification |
| entries left out | the row stays: "4 items were left out" (`gnome-left-out-without-a-window.png`) | a message box: "Not everything was done. Items left out: 5." (`kde-left-out-without-a-window.png`) | the row stays, with the same words as GNOME |
| which entries, and why | the log | the log | the log |
| a name was changed | the log | the log | the log |
| a guarantee was weakened | the log | the log | the log |
| an earlier run's debris that could not be removed | standard error, since the sweep's findings do not reach the store yet (ruled in `0032` item 7) | the same | — |

So three statements about today need care:

- `0032` says of all these diagnostics that "none has words or a place". Entries
  left out have both, as a number. The sweep's findings have words too, but for
  a log: "Unfinished files of the job 1f could not be removed: …".
- The silence after a plain success is not KDE's alone. On GNOME a person who
  keeps the window in front is told by a button that disappears.
- **On GNOME a row that tells of something cannot be put away** (`gnome.md`,
  finding 1). It stays until the window closes; in "Operations", the window for
  jobs without one, there is a close button. macOS' and Windows' plans have the
  row stay until the window closes "or another job of the document takes its
  place".

Two more, found while reading:

- `entries_left_out` counts what the *person* chose to skip (`0013` C11:
  "skipped or failed one by one"). Whoever pressed "Skip" once is told that "one
  item was left out", in the words used for a damaged file.
- KDE's box does not say *which* archive: its title is "Extracting".

Not built, though ruled: folders that differ by case merge, and
`DestinationNameChanged` is to say so once for each (`0032` item 2).

Fixed and not to be reargued: a job that left entries out is never shown as a
plain success (`0013` C11); a script's answer has the number, and which entries
is a paged query of M4's (`0029`, Deferred 3); the target of a link that was
changed need not be said (`0032` item 3); a sentence names no backend and no
offset (`0024` item 3); what `0030` rules about refusals; a realiser holds no
words of its own (`0001`).

## Proposition (a strawman, written to be attacked)
**The row says how many, one gesture says which, and each is in words that the
engine's crate writes once.**

1. `JobDiagnostic::in_words(&self) -> Option<JobRemark>`, beside `JobEnd::failure`.
   `None` is for the log. `JobRemark { about: Option<EntryPath>, what: String,
   remedy: Option<String>, kind: JobRemarkKind }`, with the kinds `LeftOut`,
   `Skipped` (by choice), `Renamed`, `Merged`, `Weakened`.
2. `StoreJobEnding::Completed` gains the count for each kind. The store keeps the
   remarks of the jobs it remembers.
3. The row, once ended, says the counts that need attention: "2 items could not be
   extracted, 3 were renamed". What was skipped by choice is not among them.
4. "Details…" in the row opens a report: a list of remarks, in the platform's own
   list. KDE's message box has the same button.
5. A row that has ended has a close button, on every platform.
6. A plain success is said once, in the window, where the platform has a transient
   way (a toast on GNOME); on KDE without Plasma as well.
7. `CouldNotRemove` and `GivenUp` of the sweep come as a remark without a job.

## What a ruling must decide
1. Which diagnostics a person hears, which only the log does: a table over
   `JobDiagnostic` and `JobSweepFinding`.
2. Whether a skip by choice counts as "left out" for a person, and whether the
   number a script gets changes with it.
3. The surface on each platform: the row alone, a report, or the log with a way to it.
4. How an ended row goes away, and when it goes by itself.
5. Whether a plain success is said when the person is looking, and how, on each.
6. Who writes the words, and where they are declared.
7. Where a sweep's findings appear, since they belong to no document and no job
   that the store knows.
8. What is built in M3 and by which package, and what waits.

## Things the advocates should weigh
- What is missed costs more than what is said twice: a file that is not there is
  noticed when it is needed. A renamed one is looked for under its old name.
- The engine sends at most 1000 remarks about single entries, and then a number
  (`0008` amendment 62). A report is incomplete in just the worst case.
- The store keeps the latest 64 ended jobs with something to tell. With a report,
  each holds up to 4 MiB of names, in the app.
- Each platform has rules for transient messages and for notifications; `0030`
  quotes GNOME's and Microsoft's, with sources. Finder, Files, Dolphin and
  Explorer: what do they say after a copy in which files were skipped? Cite it.
  This motion did not look.
- A report is a new surface on four platforms, two of them without a realiser.
  What does the cheapest answer, a sentence with a number and "Show Log", lose?
