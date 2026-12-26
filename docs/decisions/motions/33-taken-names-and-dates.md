# Motion 33 — May a taken name be answered by which file is older?

(Raised by M2.M; `docs/research/kde.md`, "The questions of a job". Ruled by nobody. It touches `0008` §3
(`JobConflictPolicy`), `0028` item 6 and `0032` item 27. Due before M4.B, which gives a script the
policy's values by `0040` item 9; on KDE before M3.E.)

## Question
*Somebody extracts today's backup over last month's and wants the newer of each pair. Is that an
answer a job understands?*

What the code does on 2026-12-26 (read):

- `JobConflictChoice` is `Skip`, `Overwrite` or `KeepBoth`; `JobConflictPolicy` has those and `Ask`
  (`crates/diogenes-job-model/src/prompt.rs`). Neither knows a date.
- Both files' times are in the question, `JobFileFacts::modified`, the incoming one as the archive has it (`0032` item 27).
- **KDE's dialog has the button and we do not get it.** `KIO::RenameDialog` adds "Overwrite older
  files" to its "Overwrite" if several items are at stake and *both* modification times are valid, and enables it with "Apply to
  All" checked ([renamedialog.cpp, 6.33](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp)). Our
  toolkit gives it four empty times (`new_rename_dialog` in `crates/diogenes-kde-toolkit/src/job_questions.rs`), because no answer of a job's would match
  `Result_OverwriteWhenOlder`. Seen on 2026-12-26: "Overwrite" has no menu.

What others do:

- **Dolphin's copies** have it: `CopyJob` remembers `Result_OverwriteWhenOlder` and compares each later pair
  ([copyjob.cpp, 6.33](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/copyjob.cpp)).
- **Ark** does not: it makes the same dialog without times (`OverwriteQuery` in
  [queries.cpp, 26.12](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/queries.cpp)).
- **Files** says of a folder that is there whether it is older or newer, and that is information and no button
  ([nautilus-operations-ui-manager.c, 50.5](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-operations-ui-manager.c)).
- **Explorer**, in 2011: "The adjectives were particularly problematic"; "newer" and "larger" were taken out of its dialog and the greater values made bold
  ([Microsoft](https://learn.microsoft.com/en-us/archive/blogs/b8/designing-the-windows-8-file-name-collision-experience)). A commenter there asks for "keep only newer files".
- **Finder**: not looked up.

Fixed and not to be reargued: Escape and stopping (`0028`); a script's default is "skip and report" (`0040` item 9); `incoming` has the archive's date (`0032` item 27).

## Proposition (a strawman, written to be attacked)
**The job learns it, and each platform shows it where its own dialogs do.**

```rust
pub enum JobConflictChoice { Skip, Overwrite, KeepBoth, /// The incoming one if it is newer, else the one that is there.
    OverwriteOlder }
pub enum JobConflictPolicy { Ask, Skip, Overwrite, KeepBoth, OverwriteOlder }
```

1. The engine decides for each pair. If a time is not known, or both are the same, it asks; an unattended job skips.
2. KDE gives the dialog both times, and its button comes by itself. GNOME, macOS and Windows show nothing new.
3. A script can ask for it (M4.B).

## What a ruling must decide
1. Whether there is such an answer, only such a policy, or neither.
2. What "older" means for times that are two seconds coarse, have no zone, or are in the future; and what happens if they are equal or missing.
3. Whether a file that was kept because it is newer counts as `KeptExistingAsChosen` in the account (`0033`).
4. Whether a platform that does not show it says so in its plan, with a reason.
5. Who builds it.

## Things the advocates should weigh
- **Nearly every zip has times without a zone** (`listed_time.rs` says so), read in the zone of whoever extracts. An archive made two zones away is wrong by two hours for every file, and an
  answer for all replaces or keeps all of them wrongly, in silence.
- **What we extract has the time of the extraction**, until the appliers set it (M6.G). So the second extraction over a first finds every file "newer" than the archive, and "overwrite older" replaces nothing.
  Whatever is ruled may have to wait for M6.G.
- Before M3.E or after: if the answer is no, KDE users miss something that Dolphin has and Ark has not.
- Given both times, KDE's dialog says more than the button: which of the two is older, in words. That may be worth having alone.
- An answer nobody can undo should rest on something the person can see. The dialog shows one pair, and the answer is for all.
