# Decision 0034: A limit is asked when a job begins, and never when it goes on

## Status

Decided 2026-12-26; litigated (motion `21-listings-and-paused-jobs.md`, briefs `21-for.md` and `21-against.md`).

A synthesis, nearer to the opposing brief: its rule and its shape, with the proposing brief's patience for a question that is open. Changes `0008` §3
"Host scheduling" and settles its Amendment 81 and `0032` "Referred", 1.

## Decision

### 1. The rule

> **The host's limits decide whether a job may begin. A job that has begun is never made to wait for a place again: "Resume" and an answer take effect at once,
> even if that makes one too many for a while. A job that stands still does not count as one at work. Opening an archive never waits for a job of another kind.**

### 2. The limits

```rust
// diogenes-job-host/src/config.rs. `jobs_at_once` goes; the other fields stay.
pub struct JobHostConfig { /* … */
    /// Listings: 4 at work, 32 unfinished. No other job counts here.
    pub listings: JobClassLimits,
    /// Every other kind (it extracts, adds, deletes, tests, probes): 4 at work, 8 unfinished.
    pub other_jobs: JobClassLimits,
    /// 1, as today, and asked only when a job begins.
    pub jobs_on_a_slow_device: NonZeroU32,
    /// How long a job that waits for an answer still counts as at work. 30 s: somebody may be reading,
    /// and the next question is milliseconds behind.
    pub answer_expected_within: Duration,
}

/// How many jobs of one class there may be before no further one begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobClassLimits {
    /// Those at work. What it bounds is everybody's speed.
    pub at_work: NonZeroU32,
    /// Those that have begun and not ended, standing still or not. What it bounds is processes, handles, staged files.
    pub unfinished: NonZeroU32,
}

// diogenes-job-model/src/state.rs. `Queued` keeps its meaning: admitted by the host and not started.
pub enum JobQueueReason {
    /// As many jobs of its class as may be are at work.
    JobsAtOnce { limit: u32 },
    JobsOnDestinationDevice { limit: u32 },
    /// As many of its class as may be have begun and not ended, and some of them stand still.
    JobsUnfinished { limit: u32 },
}
```

A new job begins if fewer than `at_work` of its class are at work, *and* fewer than `unfinished` of its class have begun and not ended, *and* its device
is free, asked as today (`believe_fast_devices` and `0032` item 20 unchanged). If several fail, the reason told is the first in the order `JobsAtOnce`, `JobsUnfinished`,
`JobsOnDestinationDevice`. Those that wait begin oldest first, and one that waits holds up nobody who could begin, as built.

All five numbers are judgements. None is a measurement, and each is a field.

### 3. Who counts

| The job is | counts as at work | counts on its device | counts as unfinished |
|---|---|---|---|
| `Paused` | no, from that moment | no, from that moment | yes |
| `AwaitingDecision` | for its first 30 s | for its first 30 s | yes |
| `Stalled` | no | **yes**: a silent device is no better for a second writer | yes |
| in any other state, `Cancelling` among them | yes | yes | yes |

- The 30 s run from the last `AwaitingDecision`, so each new question starts them again.
- The host does not hear that a question was set aside (`0028` item 3), and need not. It counts for the rest of the 30 s.
- A question that is open while the job has other work leaves it `Running`, and it counts.
- `Stalled` applies to every class. Four listings on a dead share stop a fifth for `JobTuning::stall_after` (5 s) and no longer.

### 4. How it is built

`BegunJob`, `JobClass`, `JobActivity` and the two `counts_…` functions of `21-against.md` are the design, all private to `scheduling.rs`:

```rust
enum JobClass { Listing, Other }                 // from `JobKind`: `List`, and the rest
enum JobActivity { AtWork, Paused, AwaitingDecision { since: Instant }, Stalled }
struct BegunJob { class: JobClass, device: Option<DestinationDevice>, activity: JobActivity }
enum SchedulerMessage { /* Arrived, DeviceFound */ Activity { arrival: u64, activity: JobActivity }, Ended { arrival: u64 } }
```

1. `begun: BTreeMap<u64, BegunJob>`, by arrival, replaces `running` and `written_to`. All counts are taken from it when they are needed.
2. `JobTelling::tell` sends `Activity` for each `StateChanged`, by an exhaustive `match` on `JobState`. That is one place for both hosts. The engine does not change.
3. **No command is held, looked at or reordered on its way to the job. The host makes up no state of a job that has begun.** An `Activity` that comes late makes one count stale for a moment, and nothing else.
4. The 20 ms tick, which runs while somebody waits, notices that 30 s are over.

### 5. What "Resume" and an answer promise

At once. Two jobs can then write to one slow disk. Until the count is below the limit again, no new job begins there. Nothing is shown about it: the row shows a job that runs, which is
true. A person who wants one of them first can pause the other where the platform offers that.

### 6. What a person sees of a job that waits

It has not begun, so it has no progress. Its line says why it waits, by reason:

| Reason | Words |
|---|---|
| `JobsAtOnce` | "Waiting for other tasks" |
| `JobsOnDestinationDevice` | "Waiting for another task on the same disk" (Windows: "drive") |
| `JobsUnfinished` | "Waiting for tasks that are paused or need attention" |

- Each plan gains one group of three `PlanLabel`s, `at_once`, `same_device` and `unfinished`: `GnomeJobQueuedWords`, `MacosJobQueuedWords`, `WindowsJobQueuedWords` as the field `queued`
  of the platform's `…JobRowPlan`, and `KdeJobQueuedWords` as the field `queued` of `KdePlan`, since it is the same for every operation. Conformance (C12): none of the three is empty.
- The line says the first that holds of: cancelling, waiting for an answer, queued, amounts. The realiser matches on `JobState::Queued { reason }`, and shows the line although there is no progress yet.
- KDE says it by `KJob::infoMessage` and in the window's row, as it does `while_unanswered`, and takes it back when the job begins.
- The numbers are for the log and for scripts, and not in the words.
- Cancel is beside it as for any job, and works at once, as built. No platform gains a control for pausing.

### 7. Who builds it

**A new package, M3.L "Host places"**, size S, needing only M2. It goes *before* M3.D, E and F, which own the same plan files.
It owns `crates/diogenes-job-host/src/{config,scheduling,hosting,lib}.rs` and that crate's tests; `JobQueueReason`; the words in the four `crates/diogenes-plan/src/<p>.rs` and idiom crates;
`crates/diogenes-realise-gnome/src/job/words.rs`; `crates/diogenes-realise-kde/src/job/mod.rs`.

Tests, each under both hosts:

1. Eight paused extractions, then a listing: it ends while they stand. A ninth extraction says `JobsUnfinished { limit: 8 }`.
2. A slow disk, one extraction paused: the second begins. On `Resume` the first is `Running` and both amounts grow. A third says `JobsOnDestinationDevice`.
3. Eight taken names, a job waiting for the same disk, prompt answers: all eight are asked before the other begins.
4. The same with a short `answer_expected_within` and a late first answer: the other has begun, and every answer still takes effect at once.
5. Pause, resume, pause beside a job that took the place: `Paused`, `Running`, `Paused`, and the engine said each.
6. Four listings of a FIFO, then one of a file: it ends soon after `stall_after`. An extraction that is `Stalled` keeps its device.

Of the tests that exist: those that use listings to fill the four places set `listings.at_work`, and the job in front in `equivalence.rs` becomes a `Test`.

Then a look, on GNOME and KDE, at the row of an extraction that waits for the disk, and at an archive opened beside four paused extractions.

## Why

**The limits protect throughput, and a person's word outranks throughput.** `JobHostConfig` gives the reasons for its limits: a process and its memory, a share of everybody's speed, two writers on a spinning
disk. The host may weigh those for jobs that nobody has singled out, as with a gesture that starts hundreds. When somebody presses "Resume" on one job, or answers it, they have said which one they want. Making
that wait protects a speed they did not ask about, at the price of the thing they did ask for.

**Speed and processes are two costs, so they are two numbers.** A paused job costs the second and not the first. Both briefs agree. One number for both is today's fault.

**A question is a conversation, and a queue does not belong in it.** An answer is followed by the next question some 13 to 34 ms later (below). A typed name is refused by the engine and by nobody else (`0028` item 6). Under
the proposing brief, somebody who answers after 31 s with a name that cannot be used learns that when the other job has ended.

**One author for a job's state.** Holding commands forces the host to say `Paused` itself for a job that is paused again while it waits, or the store's `control_pending` never clears. The proposing brief found this in its prototype and wrote the rule.
It also has to take a command and lend a place under one lock. The design here needs neither, because a wrong count only moves the moment at which another job begins.

**KDE's "Resume" stays true.** `KJob::resume()` clears `suspended` and says `resumed` as soon as `doResume()` returns true. There is no third state for "going on, once there is room".

**30 s, and not 10.** Either is a guess, so what counts is the cost of a wrong one. Too long: another job begins 20 s later. Too short: it begins under somebody who is comparing two files, and both then write to one disk until one is done.

**8 unfinished, and not 16 standing still.** Since everything that stands may go on at once, this number is also the most that can ever be at work. It bounds the questions that one gesture can put, too: twenty archives into a folder of taken names stop at eight.

**Three sentences.** The third is the only one that a person can do something about, and it says what. One sentence for all three would hide that.

## What was checked

A prototype of this ruling was built in a scratch copy of the workspace, about 130 changed lines in `diogenes-job-host/src`, and run on Linux in a debug build with the real engine and worker, on this machine's disk taken for slow. The engine was not changed.

| Checked | Found |
|---|---|
| A listing beside eight paused extractions | done in 1 to 3 ms in process, 5 to 10 ms in a worker. The ninth extraction says `JobsUnfinished` |
| Resume beside another on the same disk | `Running` after 16 to 19 ms in process, 37 to 40 ms in a worker; both amounts grow; a third waits; pausing again brings the engine's own `Paused` |
| Eight taken names, answered after 150 ms each, a job waiting | the next question 13 to 34 ms after each answer; the other job had not begun |
| The same, first answer late | the other had begun; the next question 7 to 34 ms after each answer |
| Four listings of a FIFO, then a real one | done after 5.02 to 5.05 s |
| The crate's own tests | pass, host equivalence and host death included, after the edits named in item 7 |
| Files goes on in the same operation after a dialog | **True**, 50.5: `nautilus_progress_info_pause`, a wait on a condition, `nautilus_progress_info_resume`. Each copy, extraction and compression is a `g_task_run_in_thread` ([source](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-operations.c)) |
| `KJob::resume()` | as the opposing brief says ([6.33](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.cpp)) |
| KDE has no queue for copies | the requests are open: [161017](https://bugs.kde.org/show_bug.cgi?id=161017) and [296109](https://bugs.kde.org/show_bug.cgi?id=296109), both `CONFIRMED` |
| Explorer, 2011 | both quotations are in [Microsoft's post](https://learn.microsoft.com/en-us/archive/blogs/b8/improving-our-file-management-basics-copy-move-rename-and-delete). It describes copies that all run, and does not say what Resume does when others are at work |

**Not checked:** two writers on a disk that spins; a dead network share (a FIFO stood for it); macOS and Windows; the words in any realiser; the proposing brief's own timings and memory figures, which are taken from it.

**Misstatements found.** None that decides anything.
- The opposing brief's scenario A, up to eight waits for eight answers, is true of the strawman. It is not true of the proposing brief, whose 30 s let a person answer all eight in one sitting. What remains there is one long wait after each late answer.
- The opposing brief says that nobody has built the proposition. The proposing brief had, unknown to it.

## What the losing side got right

- **Listings apart; both places given up by a pause; a grace for questions; `Stalled` listings do not count; a bound of its own for what stands still.** The brief arrived at all of these independently, and all are in the ruling. Its 30 s are, too.
- **Two writers on one spinning disk are slower, and here nobody is told why.** This is the strongest point against the ruling. `0008` avoided that state by default, and one late answer can now bring it about for an hour. If M7.E finds the loss to be severe, start here.
- **It works.** The brief's prototype shows that a queue for resumed jobs can be built under both hosts without touching the engine, and names the rules it needs. If a queue is ever wanted, that is the design: `Wanted` before new jobs, `Paused` repeated by the host, command and place under one lock.
- **One sentence may be enough.** If the third proves too long for a row, its single "Waiting for other tasks" is the fallback.

## Consequences for other areas

- **`0008` §3 "Host scheduling"** now reads: *At most 4 listings and 4 other jobs are at work at once, and at most 1 that writes to a device whose seek penalty is `Yes` or `Unknown`; at most 32 and 8 have begun and not ended. This is asked when a job begins and never again. A paused
  job is not at work, nor one that stalls, nor one that has waited 30 s for an answer. The rest are `Queued { reason }`.* To be appended there as an amendment; Amendment 81 is settled.
- **Memory and disk.** In ordinary use there are up to 12 workers at work or standing, and never more than 40. A paused extraction keeps its memory (about 10 MB resident for a small archive, by the proposing brief; `extraction-throughput.md` has 401 MB at the peak for a million files)
  and at most `max_staged_uncommitted` (256 MiB) of staged files, times 8, but for a job that makes one new folder, whose finished files stay in staging as before.
- **Store.** Nothing changes. `confirms` stays as it is, because every state it sees of a begun job is the engine's.
- **`0010`, scripts.** Opening an archive does not wait for an extraction, so it cannot spend its caller's 25 s in line behind one. It can still be slow by itself.
- **Roadmap.** M3.L is added before M3.D–F, and the row "Whether opening an archive waits for four extractions" leaves the provisional choices.
- **M3.D–F, M8.** The three labels exist when they begin. The macOS and Windows realisers show them when they come.
- **Whoever adds a `JobKind` or a `JobState`** decides in the two exhaustive matches what class it is and whether it counts.

## Deferred / open

1. **Opening one entry (preview, open in place) is an `Extract`, so it waits like one**, also for the slow disk that its temporary folder may be on. By this ruling's reasoning it should not: somebody is waiting for it. The host cannot tell it from the kind, so `JobSpec` would have to say. Settled by
   the package that brings the preview, with a field that names the class. Until then it waits and says so.
2. **What two writers cost on a disk that seeks, and a listing beside a writer.** Settled by M7.E, on real disks: two extractions at once against one after the other. Until then the default stays 1 for beginning.
3. **Whether 5 s of `Stalled` is short enough on a dead share.** Settled by a real SMB or NFS mount whose server has gone. Until then a fifth archive waits up to 5 s.

## Revisit if

- M7.E finds that two writers together take more than about twice as long as one after the other. Then ask first whether to *tell* the person, and only then whether to queue.
- People complain that an extraction became slow after they answered a question in another.
- "Waiting for tasks that are paused or need attention" is seen in ordinary use. Then 8 is too few.
- Many jobs come to be resumed by one gesture ("Resume All"). That is not one person choosing one job, and the reason for item 5 falls.
- A platform's job surface gains a state for "will go on when there is room".

## Amendments

Nothing above this heading was changed.

### 2026-12-26: the roadmap's letter, and by 0037

1. **M3.L** is this record's package in the roadmap, too. (0033 calls another one so, which is M3.M there.)
2. **Item 3, the table.** A listing that has sent `Listed` and is comparing headers counts as unfinished, and not as at work. `JobActivity` gains `ComparingHeaders`, set when the host passes `Listed` on (0037 item 6). So M3.L comes after M3.N, which brings that event.

### 2026-12-26: as built by M3.L

Everything in "Decision" is built, with the tests of item 7 under both hosts (`crates/diogenes-job-host/tests/places.rs`). Each of these fills a gap; none changes what was ruled.

3. **Item 4, where a job says what it does.** `JobPlace`, in `scheduling.rs`, is what a job has while it is hosted: `JobTelling::tell` passes it each event before the observer hears it, so whoever is told that a job is paused
   can start another at once, and when it is dropped the job has ended, also by a panic. The match on `JobState` is there.
4. **Amendment 2, after `Listed`.** A listing that has said it is never at work again, whatever state it says afterwards. It can stall over a header and go on, and `Running` would have given it back a place that somebody else may have by then. `Cancelling` after `Listed`
   does not count either: 0037 item 6 makes no exception, and the last row of the table in item 3 gives way to it.
5. **What amendment 2 costs.** A listing that compares headers is still a process, so a gesture that opens a hundred archives can have more than four of them at once for a few milliseconds each, and at most 32. The test that counted processes of listings (`scheduling.rs`) counts tests of archives now.
6. **Item 6, the bar.** GNOME's row has one, and a bar without an amount moves with every change that the store sees. While the job is queued it is empty and still.
7. **Item 6, what goes first on KDE.** A cancelled job has no row there (0041 item 13), so there the order is: an open question, the reason it waits, the activity.
8. **"Deferred", the third sentence, or item 6's fallback.** "Waiting for tasks that are paused or need attention" stays. In GNOME's popover it is one line, exactly as wide as the popover becomes for it, and wraps where there
   is less room; in KDE's row it takes 310 of 846 pixels, and the bar keeps as many (`docs/milestones/m3/`).
9. **Item 6 without Plasma.** KDE's own window of a job hides `KJob::infoMessage` behind its arrow (`docs/research/kde.md`), so there only our row says why a job waits. That is so of "Waiting for an answer", too.

### 2026-12-26: by 0047, the second reading of these

10. **Amendment 5** is true of a disk of one's own. On a share a comparison can take 25 s, and up to 32 can run side by side there while somebody waits for the next listing. M7.E measures it with 0037 Deferred 1. If it hurts, comparisons wait for each other, and never a listing (0047).
