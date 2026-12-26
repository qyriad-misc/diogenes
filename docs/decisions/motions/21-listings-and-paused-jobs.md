# Motion 21 — Do listings wait behind extractions, and does a job that stands still keep its place?

(Referred by `0032` "Referred to litigation" row 1; it touches `0008` §3 "Host
scheduling" with its amendments 43, 74 and 81. Due before M3, as the roadmap's
"Provisional choices" has it. No package of M3 owns `crates/diogenes-job-host`,
so the ruling must say who builds it.)

## Question
*A person double-clicks an archive while the app is busy, or has paused
something. When does the archive open? And what does a job that is not
working, because it is paused or waits for an answer, still take from the
others?*

`0008` §3: "At most 4 jobs run at once; at most 1 per destination device whose
seek penalty is `Yes` or `Unknown`; the rest are `Queued { reason }`." The code
(`crates/diogenes-job-host/src/scheduling.rs`) does that and nothing more. A
job has its place from its admission to its end; the scheduler hears of a
cancel, and never of a pause or a question.

Run on 2026-12-26, with the in-process host and the real engine:

| Situation | What happened |
|---|---|
| four paused jobs (listings, so that no device plays a part), then a fifth, a listing | `Queued { JobsAtOnce { limit: 4 } }` for as long as was watched (2 s); it began when one of the four was resumed |
| a disk taken for slow; one extraction paused; a second to the same disk | `Queued { JobsOnDestinationDevice { limit: 1 } }` until the first was resumed and had ended |
| the same, but the first is not paused: it asks about a taken name, and nobody answers | the same |
| a listing beside either of those | begins at once: it writes to no device |

So the case that `0032` describes is not the common one:

- **Four extractions at once** need a destination that says it does not seek,
  or four destinations. Where a disk says nothing (this machine's does not),
  one extraction runs, the others wait for it, and listings pass them.
- **There, one paused extraction is enough** to stop every later one to that
  disk. It does not take four.
- **An unanswered question does what a pause does.** Since `0028`, Escape on
  GNOME leaves a failed entry's question open for as long as the person likes.
  On GNOME nobody can pause: the row has "Cancel" and no other control. No plan
  has a word for pausing. What offers it today is KDE's own job window
  (`docs/milestones/m2/kde-job.png`) and, by what it is sent, Plasma's list.
- **Nobody is told.** `0032` says that the jobs "wait, and say so". They say it
  in an event. No plan and no realiser reads `JobState::Queued`: by the code, a
  queued listing is a row that says "Opening", like one that runs.

Fixed and not to be reargued: jobs run in workers (`0008` §1); a pause is
cooperative, and no process is suspended that holds file handles (`0008` §3);
limits live in `JobHostConfig` and can be overridden; starting a job costs the
UI thread nothing; `0032` item 20 (whom to believe about a disk).

## Proposition (a strawman, written to be attacked)
**A place is a right to work. Who does not work does not hold one, and looking
does not queue behind writing.**

```rust
pub struct JobHostConfig { /* … */
    pub jobs_at_once: NonZeroU32,        // 4: jobs that write, or test
    pub listings_at_once: NonZeroU32,    // 4 more, of their own
}
// JobQueueReason gains
ListingsAtOnce { limit: u32 },
```

1. `List` jobs have a number of their own, and never wait for a job that writes.
2. A job gives back both places, among the running and on its device, when it is
   `Paused` or `AwaitingDecision`. On `Resume`, or an answer, it is `Queued`
   until there is room, and goes before jobs that have not begun.
3. The host learns it from the `StateChanged` events that pass through it, so
   the engine does not change; `Resume` and `Answer` are held in the host until
   there is a place.
4. A queued job says so in its row: each plan gains the words.
5. Processes are bounded apart from places: at most 16 workers, whatever they do.

## What a ruling must decide
1. Whether listings have a limit of their own, none, or priority within one.
2. Whether a paused job gives its place back, and which: among the running, on
   the device, or both. The same for a job that waits for an answer.
3. What "Resume" promises if there is no room: at once, or a queue; and what
   the person sees between the click and the work.
4. What bounds the worker processes, open handles and staged files of jobs that
   stand still, once places no longer do.
5. The words for a job that waits, on all four platforms, or that there are none.
6. Which package builds it, with which tests.

## Things the advocates should weigh
- What the limits are for. `JobHostConfig` gives the reasons: each job is a
  process, its memory and "a share of everybody's speed"; two writers on a
  spinning disk are slower than one after the other. A paused job costs the
  first and not the second.
- A listing on a share that does not answer also holds a place. Four of those
  block the app today, and with item 1 they block listings only.
- `JobState::AwaitingDecision` is entered after 40 ms without work (`0008`
  amendment 56) and can be left again soon. Does the place go to and fro?
- `JobState::Queued` is documented as "Admitted by the host and not started".
  Item 2 has it mean a second thing.
- A listing reads the disk that an extraction writes to. Does it matter there?
  Nothing here was measured, and M7.E has the disks.
- What do Files, Dolphin, Finder and Explorer do with a paused copy and a new
  one to the same disk? Not looked up for this motion. Cite, do not recall.
- A script that opens an archive waits in the same queue. `0010` notes that
  ordinary D-Bus callers give up after 25 s.
