# Brief FOR motion 21: a place is a right to work

**Summary.** A limit on concurrent work should count work: a job that is paused, or has been left with a question, should not
stop another, and a listing should never stand in line behind a job that writes. Resuming a job, or answering one that was left alone
for a while, asks for a place again, ahead of jobs that have not begun; if there is none the job says that it waits, in its row, on all four platforms.
A prototype does this in `diogenes-job-host` alone, with both hosts and the real engine and no change to the engine, and passes that crate's
test suite after three kinds of edit to tests that had listings standing in for jobs that write.

## What I changed in the proposition

| Strawman | Here | Why |
|---|---|---|
| A place is given back on `Paused` or `AwaitingDecision` | It may be **lent** from then on, and is taken only if somebody waits for it | Pausing and resuming with nobody waiting never shows a queue |
| Both states alike | A pause lends at once. A question keeps its place for 30 s (`a_question_keeps_its_place_for`) | `AwaitingDecision` comes after 40 ms (`0008` A56). Without this, a queued job would start while the person is still reading the dialog |
| At most 16 workers, whatever they do | At most 16 jobs stand still **without a place**; the next one keeps its own | A cap on workers would let 16 paused jobs block a listing, which is the fault being mended |
| Nothing about `Stalled` | A listing that is `Stalled` lends its place too | Otherwise four dead shares block all opening |
| Item 3 holds `Resume` and `Answer` | The same, and `Cancel` and `Pause` always pass | Nobody should queue to stop something |

The 30 s and the 16 are judgements, not measurements. Both are in `JobHostConfig`.

## What the limits are for

`JobHostConfig` gives the reasons in its own comments. `jobs_at_once`: each job is "a process, its memory and a share of everybody's
speed". `jobs_on_a_slow_device`: "two that write to one spinning disk take longer than one after the other". A paused job writes nothing and takes
no share of anybody's speed. It fails both reasons for being counted, and keeps only the cost of its process, which deserves a bound of its own.

I measured that cost. Twelve paused extraction workers (debug build, Linux) had 9.5 to 9.8 MB resident each, of which 2.9 MB was anonymous, with 8 threads and
10 descriptors. Sixteen are about 46 MB of anonymous memory. That was one archive with one entry. A paused extraction of a million files holds far more:
`extraction-throughput.md` has 401 MB at the peak. This is why there is a bound, and why it is not hundreds.

Today the device limit does the most harm. Where a disk does not say whether it seeks, **one** paused extraction stops every later one to that
disk, for as long as the person likes. Since `0028`, Escape on GNOME leaves a question open, and GNOME's row has no pause or resume. Someone there can
block the disk without having paused anything.

## What the platforms' own file managers do

- **Windows.** Microsoft's account of Explorer's copy dialog says that it added "the ability to pause, resume, and stop each copy operation
  currently underway. This gives you control over which copy jobs will complete first", and shows "how the speed of file transfer
  increases substantially when two of the copy jobs are paused"
  ([Building Windows 8, 2011](https://learn.microsoft.com/en-us/archive/blogs/b8/improving-our-file-management-basics-copy-move-rename-and-delete)).
  There, pausing *is* the way to let another job go first. Here it does the opposite. The post is from 2011; I did not test Windows 11.
- **KDE.** KIO has no queue for copies: the requests for one are open
  ([161017](https://bugs.kde.org/show_bug.cgi?id=161017), since 2008; [296109](https://bugs.kde.org/show_bug.cgi?id=296109), since 2012). So a suspended copy
  has no line to hold up. The same reports show that people want one job at a time per disk, which our device limit gives them.
- **GNOME.** Files starts each copy, extraction and compression with `g_task_run_in_thread`, and I found no scheduling by device in
  [`nautilus-file-operations.c`](https://github.com/GNOME/nautilus/blob/main/src/nautilus-file-operations.c). While its dialog waits for an answer, that
  operation's own thread waits on a condition. GLib's thread pool has limits that I did not examine.
- **macOS.** I found no Apple documentation of what the Finder does with a second copy, and claim nothing.

None of these was seen to make a new copy wait for a paused one. `0008` chose a queue, for good reasons. A queue then owes the person that a job standing still does not hold it up.

## The design

```rust
// diogenes-job-host/src/config.rs
pub struct JobHostConfig { /* … */
    pub jobs_at_once: NonZeroU32,                  // 4: every kind but List
    pub listings_at_once: NonZeroU32,              // 4
    pub jobs_on_a_slow_device: NonZeroU32,         // 1, as now
    pub standing_still_at_once: u32,               // 16: without a place; the next keeps its own
    pub a_question_keeps_its_place_for: Duration,  // 30 s
}

// diogenes-job-model/src/state.rs
pub enum JobQueueReason { JobsAtOnce { limit: u32 }, ListingsAtOnce { limit: u32 }, JobsOnDestinationDevice { limit: u32 } }
/// `Queued`: "The host has no place for it now. It has not begun, or it stood still and was told to go on."

// diogenes-job-host/src/scheduling.rs (private)
enum Standing {
    Working,
    Idle { since: Instant, keeps_for: Duration },  // has its place; may lose it
    Lent,                                          // somebody else may have it
    Wanted { since: Instant, reason: Option<JobQueueReason>, told: Option<JobQueueReason> },
}
struct JobPlace { standing: Arc<Mutex<Standing>>, is_listing: bool, device: Option<KnownDevice>, /* … */ }
```

There are two points of contact, and both exist already. `JobTelling::tell` sees every `StateChanged`. The two hosts each fetch commands
through one call, `take_command`, which becomes `next_command` and holds back `Resume` and `Answer` while the place is lent. The scheduler
lends, then gives places back in the order they were asked for, then admits new jobs.

Rules that the prototype showed to be needed:

- **Pausing a job that waits to go on** withdraws the wait, and the host repeats `Paused`. The engine never left that state and would not say it again, so
  the store's `control_pending` would never clear.
- **A job that goes on by itself**, because a share came back or it is being cancelled, is counted again at once, over the limit if need be. No
  new job is let in until the count is below it.
- **Taking a command and lending a place** happen under one lock, so a place cannot be lent to another in the moment its owner resumes.

### What was run

In a scratch copy of the workspace: about 260 changed lines in `diogenes-job-host/src`, one variant in `diogenes-job-model`, none in the engine. Linux, debug
build, both hosts, real worker. The diff is `/tmp/claude-0/s/696068242576/scratchpad/litigation/m21-for/prototype.diff`, which will not persist.

| | in process | worker |
|---|---|---|
| first extraction paused, second to the same "slow" disk: until the second ran and had itself been paused | 2.7 ms | 5.6 ms |
| first resumed while the second works | `Queued`; runs 41 ms after the second is told to cancel | the same, 81 ms |
| four paused extractions that keep their places, then a listing of a small zip: start to end | 1.3 ms | 6.3 ms |
| a question parked, grace set to 0.7 s, a second job waiting | lent after 0.72 s; the answer is then `Queued`, and carried out | the same |

The crate's whole suite passes, host equivalence and host death included. The three kinds of edit: listings used as stand-ins now set
`listings_at_once`, one expected reason is `ListingsAtOnce`, and the job in front in `equivalence.rs` is a `Test`. **Not run:** a stalled listing
lending its place, a real spinning disk, macOS, Windows, and any realiser.

## Example 1: a double-click while four extractions are going

Four extractions to a disk that does not seek, or to four disks. The person opens `photos.zip`. Today the listing is `Queued { JobsAtOnce }` until one
of the four ends, and the row says "Opening".

With this, the listing starts at once on all four platforms, because it competes only with listings:

- **GNOME, macOS:** the window fills as it does when nothing else runs.
- **KDE, Windows:** the same in a new tab, where the archive opens in one.
- **A script:** it does not spend its 25 s D-Bus timeout (`0010`) in line behind somebody's backup. It can still time out on a slow archive.

If four listings are already at work, the fifth says "Waiting for other tasks". That is a true sentence and rarely a long one: a million entries list in 1.1 to 1.5 s in a worker, from a tmpfs (`worker-process.md`).

## Example 2: a question that was left, and another extraction to the same disk

`a.zip` is being extracted to a USB disk and asks about a taken name. The person leaves it, then extracts `b.zip` to the same disk. Today `b` waits for as long as `a`
does, and nothing says so.

With this, `b` begins once `a` has been parked for 30 s, or at once if it already has been. The person then answers `a` while `b` is working:

| | What the person sees of `a` |
|---|---|
| **GNOME** | They pressed Escape earlier. The row has "Answer…". After the answer the row's line is "Waiting for other tasks", with Cancel beside it, then "{done} of {total}" |
| **KDE** | The same words by `KJob::infoMessage`, where "Waiting for an answer" goes today, so in Plasma's list as well. If `a` was *paused* there, Resume un-suspends the `KJob` at once: `is_to_stand_still` is true only for `Paused` |
| **macOS** | The small line under the bar in the document's window, or in "Activity" if that window has closed |
| **Windows** | The line in the row, or in the progress frame |

The words are one new `PlanLabel`, `queued`, in each platform's row plan. The order is: cancelling, waiting for an answer, queued, amounts. One sentence is enough
for all three reasons. The numbers are for the log and for scripts.

## The costs

1. **"Resume" no longer always means "now".** It means "as soon as there is room, before anything that has not begun". This is the real price. It is paid only if another job took the place meanwhile, and the
   row says so. The alternative is two writers on one spinning disk, which `0008` rules out by default.
2. **An answer can wait, and so can the next question.** If `a` has a second conflict, it is asked only when `a` works again, perhaps an hour later. The grace period
   confines this to questions left for more than 30 s while another job wanted the disk. A person who knows their disk can raise `jobs_on_a_slow_device`.
3. **A second meaning for `Queued`.** Its documentation changes. Its meaning to a reader, "the host has no place for it", does not.
4. **Up to 24 workers** in ordinary use: 4 + 4 + 16. Jobs that go on by themselves are already among the 16.
5. **More states in the scheduler**, in the one module that already owns this decision.

## Objections

**"Raise the limit to 8 and be done."** Eight paused jobs then block, and the device limit, where *one* is enough, is untouched.

**"Give listings priority within one limit."** Priority decides who gets the next free place. With four long extractions there is none. It would need
preemption, or a reserved place, which is a number of their own under another name.

**"Let resumed jobs run at once, over the limit."** It is simpler, and a person resumes one job at a time. But on a disk that seeks it slows both jobs, and nobody is told why.
If the judge prefers it, items 1, 2, 4 and 5 stand without item 3.

**"Listings will slow the extraction on a spinning disk."** Possibly. Nothing here measured it. But today a listing already passes an extraction whenever fewer than four
jobs run, which is the usual case. This changes only the case of four. M7.E has the disks, and `listings_at_once` can be set to 1.

**"`Paused` is said before every thread has stopped."** True: a thread stops at its next checkpoint, between chunks of at most 1 MiB or between entries. The overlap is that one step, unless a call is stuck. Then the
second job may stall on the same device, and says so by `Stalled`.

**"Resumed jobs could starve new ones."** They are at most 16 besides those that stand still with a place, and each asks only because a person resumed or answered it.

## What the ruling should say

1. Listings have a limit of their own, 4, and no job that writes counts towards it.
2. A paused job may lose both places at once. One with an open question may lose both after 30 s. Only if somebody waits.
3. "Resume" and an answer promise the next free place before jobs that have not begun, and `Queued { reason }` until then. Cancel and Pause never wait.
4. At most 16 jobs stand still without a place. Staged files are not bounded further: each job has its `max_staged_uncommitted`, and its journal.
5. One label, `queued`, in four plans: "Waiting for other tasks".
6. **One new package of M3** owns `diogenes-job-host/src/{scheduling,config,handle,hosting}.rs`, the variant, the label in the four idiom crates and the two realisers that exist. Tests, each
   under both hosts: the four rows of the table above; a pause while waiting to go on; cancel while waiting; the bound at 0 and at 16; a stalled listing. Then a look at the
   row on GNOME and KDE, as `CLAUDE.md` asks.

No ruling is contradicted. `0008` §3's "at most 4 jobs run at once" is narrowed to jobs that are not listings, and "run" is taken at its word.
