# Motion 20 — What a person can answer to a job's question

(Raised by the two idiom packages of M2, which answered it differently on the
same day: `0018` Amendments 1–2, by M2.J on KDE, and 4–5, by M2.I on GNOME.
It touches the seam `diogenes-job-model` (`JobPromptAnswer`,
`JobConflictChoice`), `0008` §3 and `0002` D7.3. Due before the M2 review
closes, because M2.L and M2.M are building dialogs on the two answers now.)

## Question
*A job asks: this name is taken; this entry failed; a password is needed.
Which answers exist, on every platform, and what do the two gestures that
are not a choice among them mean: Escape (or closing the dialog), and a
button that the platform's own dialog calls "Cancel"?*

Today the answers are, in `crates/diogenes-job-model/src/prompt.rs`:

```rust
pub enum JobPromptAnswer {
    Conflict { choice: JobConflictChoice, scope: JobPromptScope },      // Skip | Overwrite | KeepBoth
    Password { password: JobPassword, scope: JobPromptScope },
    EntryFailed { choice: JobEntryFailedChoice, scope: JobPromptScope }, // Skip | Retry
    Dismissed,                                                           // "always the least destructive answer, which is to skip"
}
```

Stopping the job is not an answer: it is `JobCommand::Cancel`, sent beside
the question. `0008` §3: "A dismissed prompt is the least destructive answer:
skip." `0002` D7.3: "`Dismissed` is always the least destructive outcome".
`0008` Amendment 53: a dismissed password stands for all locked entries.

What the two packages did with that, each by its platform's own dialogs
(these are their claims, in the amendments named; an advocate who leans on
one checks it against the source):

| | GNOME (M2.I) | KDE (M2.J) |
|---|---|---|
| Escape, name taken | `Dismissed`: skips this one, asks about the next | stops the whole job |
| Escape, entry failed | `Dismissed`: skips | stops the whole job |
| Escape, password | `Dismissed` | `Dismissed` |
| A "Cancel" button | none in any of the three (the guidelines want Escape to press a button that is there, and no button means "skip one") | `KIO::RenameDialog` and `KIO::SkipDialog` have one beside "Skip"; it stops the job. They return the same for Escape and for Cancel |
| Stop the job from the question | after a failure, "Stop"; for a taken name, no (three buttons allowed: Skip, Keep Both, Replace) | "Cancel" |
| Keep both | offered; the engine picks the name | not offered: KDE's dialog asks the person for a name, and `JobConflictChoice` cannot carry one |
| What the platform's file manager does | Files: Escape in the same dialog ends the whole operation (M2.I's reading) | Dolphin, through KIO: Cancel and Escape end it |

Added after M2.K reported, the same day (`0018` Amendments 7–9): on macOS
and Windows the plans have Escape **press "Skip"** (for a password, "Keep
Locked"), which is a third answer: with "Apply to All" checked it skips for
all, where `Dismissed` never reaches past one question. M2.K's sources for
Finder's and Explorer's own dialogs are third-party reports or memory, and
are marked so in `docs/research/macos.md` §9 and `windows.md` §7.

So the same key, in the same situation, loses the rest of an extraction on
one desktop, skips one file on another, and may skip every file on two more; and on GNOME it does what
GNOME's own file manager does not.

Fixed and not to be reargued: the realiser holds no rules, and what a button
answers is a field of the plan (`0001`, `0018` item 4); an unattended job is
never asked (`0008` §3, `0012` C8); a conflict gates the commit and the job
goes on meanwhile (`0008` §3); what is done stays done when a job is stopped,
and stopping leaves no partial file (`0008` §5); platforms may differ where
the platform's convention differs, and a convention may be broken where it
would confuse, the spirit kept (`0019`, the owner's idiom principle).

## Proposition (a strawman, written to be attacked)
**Stopping is an answer, a name is an answer, and Escape is the platform's.**

1. `JobPromptAnswer` gains `StopTheJob`. It is what a button that stops the
   job answers, and the store turns it into the `JobCommand::Cancel` it would
   otherwise have needed a second message for. `Dismissed` keeps its meaning
   and its rule: nobody chose, and nothing is lost that was not already lost.
2. `JobConflictChoice` gains `KeepBothAs(String)` (a new type for the name, not `JobItemLabel`, which is for showing): the person's own name
   for the incoming file. The engine passes it through the destination-name
   rules (`0007` D6) like any name from an archive, and asks again if it is
   taken or cannot be used. `KeepBoth` stays, for platforms whose dialog does
   not ask (the engine picks the name).
3. **What Escape answers is a field of the plan, per question, and it may be
   `StopTheJob`**, where the platform's own file manager does that with the
   same key in the same dialog. `0002` D7.3 is amended to say what it
   protects: a dismissal never *does* the destructive thing (never
   overwrites, never proceeds). Stopping a job does nothing destructive in
   that sense, since what is done stays done and nothing partial remains.
   So GNOME's Escape follows Files and stops the job; KDE's stays as built.
4. A conformance check: on every platform, every job question has a way to
   skip one, and a way to stop the job that is visible in the question or one
   gesture from it.

## What a ruling must decide
1. Whether stopping the job is an answer to a question (one message, one
   place where the plan says it) or stays a command beside it; and if an
   answer, what the worker does with the questions still queued behind it.
2. What Escape, closing the dialog, and a platform's "Cancel" mean: one
   meaning for every platform, or the platform's own; and what `0002` D7.3 and
   `0008` §3 are amended to say, exactly. "Least destructive" has two
   readings here: least is *written over* (both skip and stop qualify), or
   least is *left undone* (only skip qualifies).
3. Whether a person can name the file to keep: the variant, who validates the
   name and when, what is asked again, and whether `scope` can be
   `AllOfThisKind` with it (one name cannot serve two files).
4. For a password: whether Escape means "skip the locked entries" (as
   Amendment 53 has it) on every platform, and whether stopping is offered.
5. What the unattended route and a script see of the new answers, if any.
6. What M2.L and M2.M change, and what the conformance check says.

## Things the advocates should weigh
- A person who presses Escape in the fortieth conflict dialog of a large
  extraction: what did they mean? And one who presses it in the first?
- Skipping silently is its own loss: the extraction ends "done" with files
  missing. `0013` C11 already forbids showing that as a plain success. Does
  that make skip-on-Escape safe enough, or merely reported?
- Stopping is recoverable (extract again; what is done stays done, and the
  conflict answers will be asked again); a skip under "apply to all" is not
  noticed until someone looks for the file. Which is the less destructive?
- Muscle memory crosses apps on one desktop far more than it crosses
  desktops. The owner's idiom principle says break a convention only where
  it would confuse. Does following Files confuse anybody?
- The realiser cannot tell Escape from Cancel in KIO's dialogs (M2.J's
  claim). If the ruling wants them to differ on KDE, is that a dialog of our
  own, and is that still KDE-assed (`0004`)?
- `KeepBothAs`: a name typed by a person is hostile input like any other
  (reserved names on Windows, a slash, a name that normalises onto its
  neighbour: `docs/research/destination-names.md`). Who says no, in whose
  words?
- macOS and Windows have no realiser yet, and M2.K is resolving their plans
  today from documentation. What do Finder's and File Explorer's conflict
  dialogs do with Escape and with a name? (Look it up; nothing in this
  motion asserts it.)
- The wire: `JobPromptAnswer` crosses a process boundary (`0008` §2). A new
  variant is a build-mismatch question only, since host and worker are one
  build; say so or say why not.
