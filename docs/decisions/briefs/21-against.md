# Brief against motion 21: limits decide who may begin, and never who may go on

**Position.** The proposition is right that a job which stands still should not count as one at work, and wrong to make `Resume` and an answer stand in a queue: that turns one dialog into one wait for each question, and makes "Resume" untrue. I defend one alternative: **a limit is asked once, when a job begins; a job that stands still is not counted; a job that goes on goes on at once, even if that is one too many for a while.** Listings get limits of their own that writing never touches, and in which a listing on a dead share does not count.

## What the proposition gets right

- Listings need a number of their own.
- A paused job costs a process and not speed, so it should free both its places.
- The host can learn this from the `StateChanged` events that pass through `JobTelling::tell`, once for both hosts and with no change to the engine.
- A queued job must say so in its row, and processes need a bound of their own.

I keep all of these. The dispute is over the second half of its item 2, the sentence in item 3 about holding commands, and what its item 5 does to its item 1.

## Where it goes wrong

### 1. One conflict dialog becomes one wait for each question

A question of one kind is open at a time and the others queue behind it (`0008` amendment 55). When the rest of the job is done, every question therefore parks the job again. I ran this with the real engine and `InProcessJobHost`: a zip of 200 small files, 8 of whose names were taken, each question answered with "Skip" 300 ms after the job had parked.

```
asked 8, parked 8
parked again 3.0, 3.5, 63.8, 2.2, 3.4, 68.3, 7.4 ms after the answer
```

Between two questions lay **2 to 68 ms of work**, and 40 ms of the longer ones may be the engine's own `SURELY_PARKED`. The existing test `a_name_that_is_taken_is_asked_about_alike` shows the same shape: it answers only when the job is parked, up to six times in one job.

**Scenario A: GNOME or KDE, a destination that seeks or does not say** (a hard disk, a network share, this machine's disk). Job A merges into a folder and is down to its last eight conflicts. Job B, an hour long, waits for the same disk.

| | Proposition | Alternative |
|---|---|---|
| First question is put | A parks and gives up the disk. B begins, since nobody answers within 40 ms | A keeps the disk while somebody may be reading (10 s) |
| The person answers | the answer is held in the host until B has ended, an hour later | A goes on at once and asks the second question 3 ms later |
| Second question | comes after that hour. A gives the disk up again, to C if there is one | answered in the same sitting |

"Goes before jobs that have not begun" does not help: B *has* begun, and nothing takes its place away. With a queue behind it, A can wait up to eight times for eight clicks whose whole work is milliseconds. Today's behaviour, blocking B until A is answered, is better than that.

GNOME Files does the reverse. Around a dialog it calls `nautilus_progress_info_pause`, waits on a condition, and on the answer calls `nautilus_progress_info_resume` in the same thread and continues ([`nautilus-file-operations.c`, 50.5](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-operations.c)).

### 2. It breaks the conversation about a typed name

By `0028` item 6 *the engine* decides whether a typed name can be used, because only it knows the destination, and it asks again with `refused` filled. If the answer is held in the host, a person who types `a/b` on GNOME learns that this is no name when B has ended. The same will hold for a mistyped password once a backend reads locked entries. The host cannot check either without doing the engine's work. A dialog that is a conversation cannot have a batch queue in the middle.

### 3. "Resume" becomes untrue on KDE, where pausing exists

**Scenario B: Plasma.** A person pauses A at 43 % so that small B goes first, then changes their mind and presses Resume.

- `KJob::resume()` clears `suspended` and emits `resumed` as soon as `doResume()` returns true ([`kjob.cpp`, 6.33](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.cpp)), and our handler returns true at once (`diogenes-realise-kde/src/job/mod.rs`). `KJob` has no third state. So KDE shows a job that runs, and it stands still until B ends.
- The person presses Pause again. The engine never got the `Resume`, so it is paused already, and `tell_state` says only what has *changed*. No `Paused` ever comes, while the store waits for one to clear `control_pending` (`confirms`). The host would have to write `Paused` itself. "The engine does not change" is true, but a job's state would then have two authors.

An info message can explain the wait. It does not carry out the command.

Microsoft's own account of pausing in Explorer is the person deciding who gets the speed: "the speed of file transfer increases substantially when two of the copy jobs are paused" ([Building Windows 8](https://learn.microsoft.com/en-us/archive/blogs/b8/improving-our-file-management-basics-copy-move-rename-and-delete)). That needs a Resume that is as direct as the Pause. (It does not say what Resume does when others run, and I found nothing about Finder.)

### 4. Its items 1 and 5 contradict each other

"`List` jobs … never wait for a job that writes", but "at most 16 workers, whatever they do". Sixteen extractions that are paused or waiting for an answer fill the bound, and a double-clicked archive waits again, for as long as today. No `JobQueueReason` is given for it, so it cannot even be said.

Item 2 makes sixteen easy to reach. `JobHostConfig` itself says "One gesture can ask for hundreds". Twenty archives extracted into one folder with taken names: each job parks, gives up its place after 40 ms and lets the next one park.

### 5. A dead share still stops every listing

**Scenario C: any platform, an NFS or SMB server that has gone.** Four archives on it are double-clicked. Each listing holds a place in a call that may never return (`listing-job-scale.md`, "A call that never returns"). Under the proposition a fifth archive, on the local disk, does not open until one of the four is closed or cancelled. The motion notes this and the proposition leaves it. Yet the engine already says `JobState::Stalled` after 5 s (`JobTuning::stall_after`), in the same event stream that item 3 reads. A job inside a silent call is using nobody's speed either.

## The alternative

> **A limit is asked when a job begins, and at no other time.**

```rust
// diogenes-job-host/src/config.rs. `jobs_at_once` goes.
pub struct JobHostConfig { /* … */
    /// Every job but a listing. 4 at work, 8 unfinished.
    pub working_jobs: JobClassLimits,
    /// Listings. 4 at work, 32 unfinished. No job of the other class counts here.
    pub listings: JobClassLimits,
    /// 1, as today. Also asked only when a job begins.
    pub jobs_on_a_slow_device: NonZeroU32,
    /// How long a job that waits for an answer still counts as at work. 10 s:
    /// somebody may be reading, and the next question is milliseconds behind.
    pub answer_expected_within: Duration,
}
#[derive(Debug, Clone, Copy)]
pub struct JobClassLimits {
    /// No further one begins while so many are at work. What it bounds is speed.
    pub at_work: NonZeroU32,
    /// The same, standing still or not. What it bounds is processes, handles, staged files.
    pub unfinished: NonZeroU32,
}

// diogenes-job-model/src/state.rs. `Queued` keeps its meaning: admitted and not started.
pub enum JobQueueReason {
    JobsAtOnce { limit: u32 },
    JobsOnDestinationDevice { limit: u32 },
    /// Too many have begun and not ended; `standing` of them wait for a person or a device.
    JobsUnfinished { limit: u32, standing: u32 },
}

// diogenes-job-host/src/scheduling.rs. `running: u32` and `written_to` become one map.
#[derive(Debug)]
struct BegunJob { class: JobClass, device: Option<DestinationDevice>, activity: JobActivity }
#[derive(Debug, Clone, Copy)]
enum JobActivity { AtWork, Paused, AwaitingDecision { since: Instant }, Stalled }

impl BegunJob {
    fn counts_as_at_work(&self, patience: Duration) -> bool {
        match self.activity {
            JobActivity::AtWork => true,
            JobActivity::Paused | JobActivity::Stalled => false,
            JobActivity::AwaitingDecision { since } => since.elapsed() < patience,
        }
    }
    /// As above, but a silent device is no better for a second writer.
    fn counts_on_its_device(&self, patience: Duration) -> bool {
        matches!(self.activity, JobActivity::Stalled) || self.counts_as_at_work(patience)
    }
}
enum SchedulerMessage { /* Arrived, DeviceFound, Ended, and: */ Activity { job: JobId, activity: JobActivity } }
```

`JobTelling::tell` sends `Activity` when it passes on a `StateChanged`. `admit()` counts. Commands go straight to the worker, as today. **Nothing is held, no state is made up, and there is no second queue with a priority.**

There is also no race to close. Under the proposition the host must hold an answer *because* it has given the place away, so the gate and the scheduler must agree at every instant: an answer let through just before the host hears `AwaitingDecision` runs without a place. Here a message that comes late makes one count stale for a moment, and nothing depends on it.

### The six points a ruling must decide

1. **Listings** have limits of their own. No number of writing jobs, working or standing, delays one. One that has stalled stops counting after 5 s, so scenario C's fifth archive opens within about that time.
2. **A paused job** frees both places at once: the person has said "not this one now". **A job that asks** frees them after 10 s: the job has asked, and the person may be about to answer. That settles going to and fro after 40 ms, and still frees the disk when a question was set aside on GNOME (`0028` item 3) or somebody has gone to lunch.
3. **Resume** promises to go on at once, and so does an answer. Nothing has to be shown between the click and the work.
4. **What stands still** is bounded by `unfinished`, for each class. For eight extractions that is at most eight workers. The conflicts they hold staged are bounded by `max_staged_uncommitted` as now, 256 MiB each, so 2 GiB and not the 4 GiB of sixteen. (An extraction that makes one new folder also keeps its finished files in staging, under either design.)
5. **Words.** Each row's plan gains three `PlanLabel`s, and the realiser matches on the reason. KDE says them by `infoMessage`, as it does `while_unanswered`:

   | Reason | Words |
   |---|---|
   | `JobsAtOnce` | "Waiting for other tasks" |
   | `JobsOnDestinationDevice` | "Waiting for another task on this disk" |
   | `JobsUnfinished` | "Waiting: other tasks are paused or need an answer" |

   The third names what the person can do about it.
6. **Who builds it.** One package before M3's job surfaces, owning `crates/diogenes-job-host`, `JobQueueReason`, and one label group in each of the four plans, with the GNOME and KDE realisers. Tests in `tests/scheduling.rs`, under both hosts:
   - eight paused extractions, then a listing: it begins at once;
   - one paused extraction on a slow disk: the second begins, and on `Resume` the first moves while the second still runs;
   - eight conflicts with a job waiting for the disk, answered promptly: all eight are put before the other begins;
   - four listings on a FIFO, then one on a file: it begins after `stall_after`;
   - pause, resume, pause: `Paused`, `Running`, `Paused`, all from the engine.

## What it costs

- **Two jobs can write to one spinning disk at once**, after a Resume or a late answer. That is the state `0008` wanted to avoid, and I have no measurement of what it costs; M7.E has the disks. It is bounded: at most `unfinished` jobs, only those a person has just told to go on, and nobody new begins on that disk meanwhile. The limit protects throughput. A person who presses Resume has asked for this job now, and can pause the other.
- **Eight forgotten extractions stop a ninth.** Some bound must, and the proposition has one too. This one says so, says why, and never stops an archive from opening.
- **Opening one entry still waits.** Preview is an `Extract` to a temporary folder (`JobKind`), so it counts as a job that writes. The proposition has the same gap; neither closes it.
- **Ten seconds is a guess**, as 4, 16 and 40 ms are. It is a field, and a wrong value only moves the moment at which another job begins. Under the proposition the wrong moment costs somebody an hour.
- **Two more numbers than the proposition.** They pay for keeping speed and processes apart, and for keeping listings out of both.

A ruling that wants less can drop `answer_expected_within` and take 0. The rule still holds, because going on needs no permission: the disk is shared a little more often, and nobody who answers ever waits.

## What was checked

- **Run, 2026-12-26:** the experiment in 1, a throwaway crate under the litigation scratch directory against the crates as they are, in-process, on this machine's disk.
- **Read:** `scheduling.rs`, `hosting.rs`, `control.rs`, `questions.rs`, the KDE and GNOME job realisers, `job_flow/mod.rs`; Files 50.5; KCoreAddons 6.33.
- **Files and KDE have no such queue to copy.** Files hands each copy to a `GTask` of its own, and I saw no limit for each disk in that file. KDE's request for a queue of file operations, [bug 161017](https://bugs.kde.org/show_bug.cgi?id=161017), is still open. So neither is a precedent for limits at all, and I claim none.
- **Not run:** the proposition itself, which nobody has built. Scenarios A to C follow from its text and the code.
