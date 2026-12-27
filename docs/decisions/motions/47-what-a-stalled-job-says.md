# Motion 47 — What does a job say that is making no progress?

Due before: M7.E

(Raised by M3.I, whose gallery played such a job (`docs/milestones/m3/kde.md`), and by reader C of the second reading of M3. Ruled by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*An archive is being extracted to a share, and the share stops answering. The engine knows within five seconds, and knows in which call and on which path. What does the person read?*

It needs lasting shape: whatever is said is a node in four plans, and M8 builds two realisers on them.

## What the code does today (read)
- `JobState::Stalled { site: JobSyscallSite, stalled_for }` (`crates/diogenes-job-model/src/state.rs:27`): "Not an error and not a timeout: if the device comes back, so does the job". Told once, after `JobTuning::stall_after`, 5 s (`pipeline/control.rs`, `look_for_a_stall`).
- **No plan has words for it.** GNOME's `line` (`crates/diogenes-realise-gnome/src/job/words.rs:96`) shows the last amounts. KDE's `waits_for` (`crates/diogenes-realise-kde/src/job/mod.rs:319`) knows an open question and a queue. The macOS and Windows plans have words for queued, cancelling and cleaning up only.
- **On KDE the toolkit says it for us, by reading.** The engine drops its speed when a job stalls (`control.rs:355`), so `KJob` hears no more of it, and five seconds after the last speed it was told it announces a speed of 0 by itself. KDE's trackers write "Stalled" for that (table below).
  So the finding "looks like one that runs" is half right there: our row shows the bar, with the label "Stalled" behind it until the bar is clicked, and `verify` knows that label (`xtask/src/verify/against_plan_kde.rs:221`). A *paused* job gets the same word. Not run with a real stall.
- `site.path` is what the call was made on. For a write that is the **staged** name, `.diogenes-staging-….part` (`extract/entry.rs:430`), which nobody should read. The job's destination and archive are known beside it.

## What has been ruled
- **`0008` §3, "Stall"**: the engine "invents no timeout of its own". The example in the record is "Write on /mnt/nas/…".
- **`0034` items 2 and 3, amendment 2**: a stalled job keeps its place on its device; a stalled *listing* does not hold up others. Deferred 3 leaves open whether 5 s is right, for M7.E.
- **`0034` item 6**: a queued job says why it waits. This is the same promise, for a job that has begun.
- **`0024` item 3**: a sentence names no backend. A name of a system call is as bad.
- The owner has said nothing of it.

## What the platforms do

| | What was read | What a copy without progress shows |
|---|---|---|
| **KDE, no Plasma** | [kwidgetjobtracker.cpp, 6.33.0](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L442), [kjob.cpp](https://github.com/KDE/kcoreaddons/blob/v6.33.0/src/lib/jobs/kjob.cpp#L376) | speed 0 is the word **"Stalled"** in the place of "%1/s (%2 remaining)". `KJob` sends the 0 when it has heard no speed for 5 s |
| **KDE, Plasma's list** | [JobDetails.qml, 6.8.0](https://github.com/KDE/plasma-workspace/blob/v6.8.0/applets/notifications/components/JobDetails.qml#L158), [SpeedChart.qml](https://github.com/KDE/plasma-workspace/blob/v6.8.0/applets/notifications/components/SpeedChart.qml#L204) | no word. The line with the speed goes; where there is a chart, its number is 0 |
| **GNOME, Files** | [nautilus-file-operations.c, 50.5](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L3541), [the row](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-progress-info-widget.c) | nothing. The line "%s / %s" and the time left are made when progress is reported, so they stand still. Its authors know: without regular updates "it looks like that it is hanged" (line 211) |
| **macOS** | [progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators): "If a process stalls for some reason, provide feedback that helps people understand the problem and what they can do about it." | Finder: **not verified** |
| **Windows** | [progress bars](https://learn.microsoft.com/windows/win32/uxguide/progress-bars) (written for Windows 7): "Clearly indicate lack of progress"; yellow for "a condition that is impeding progress", with "a message to explain the problem and recommend a solution" | Explorer: by [one account](https://techcommunity.microsoft.com/discussions/windows11/file-copy-speed-drops-to-zero-and-stays-there-mid-transfer/4555648) it "drops to 0 MB/s and just sits there"; its words not verified |

GNOME's page on [progress bars](https://developer.gnome.org/hig/patterns/feedback/progress-bars.html) and KDE's on status changes say nothing of a stall.

## The options
**(a) Name the place.** "“/mnt/nas” is not answering". A node `stalled` in each `<P>JobRowPlan` (KDE: beside `queued`), with `{place}`. The store works the place out: the destination if the path is under it, else the archive's folder.
*Gives* what one can act on: plug it in, wake the server, cancel. *Against:* the guess can be wrong. A write that waits for a virus scanner, or a disk that is only busy, is then blamed by name; and `site` is the *first* thread inside a call, not the guilty one.

**(b) Say that it waits, and for nothing in particular.** "Waiting for the disk", in the manner of "Waiting for another task on the same disk". One label for each platform, no new fact.
*Gives* a true sentence at little cost. *Against:* of two disks, which? Apple and Microsoft both ask for the problem *and* what to do.

**(c) Nothing of ours.** KDE's trackers say "Stalled" already, and Files says nothing.
*Gives* no words to be wrong. *Against:* two vendors' guidelines ask for it, `0008` made the state so that it can be told, and on GNOME, macOS and Windows a dead share is a bar that stands still for ever.

## Proposition (a strawman, written to be attacked)
**Option (a), on all four.** A stalled job's line names the place that does not answer, by the folder the person knows (the destination, or the folder of the archive) and never by the path of the call. It takes the place of the amounts, the bar stays where it is, and it goes as soon as anything moves. On KDE it is the job's `infoMessage` and our row's words, beside the "Stalled" that KDE writes by itself. No notification is sent for it.

## What a ruling must decide
1. (a), (b) or (c); the sentence for each platform, and whether it says what can be done.
2. Who works out the place, and what is said if the path is under neither the destination nor the archive.
3. Whether a stalled *listing* says it too: the window has no row then, only "Opening".
4. Which wins: a stall, an open question, "Cancelling…", "Making folders". The engine already puts a question before a stall.
5. Whether 5 s is the time to *say* it, or only to know it.
6. Without a window: whether anything reaches the person at all.

## Things the advocates should weigh
- A line that comes and goes every few seconds on a slow stick is worse than none. M7.E measures how often a stall is told on real storage; that number should decide point 5.
- What does somebody do with "Stalled" and nothing else? KDE has said just that for many years.
- After a cancel the threads may stay in the call (`0008` §3). Is that the same sentence?

## Meanwhile
As built: KDE's own word on KDE, and nothing elsewhere. No fault is hidden from the log.

## Not checked
Nothing was run. Finder's and Explorer's dialogs were seen on neither system. Whether the timer of `KJob` does with our jobs what is read above wants a FIFO as the archive and a look at the row.

## Added on 2026-12-27, after the review at the end of M3

Finding W3 of `docs/research/m3-rules-and-seams-read.md` (its author read, and ran nothing) says that KDE's plan has two reasons that are not so in our window. **Checked in the source for this section, and it is right.** Nothing was run here either.

**The two reasons**, as they stand in `crates/diogenes-idiom-kde/src/standard.rs`: `kde.job.leaves-a-pause-to-the-tracker`, "A job that stands still has no line of ours, for KDE's own trackers say that it does" (`Silent`), and `kde.job.leaves-a-stall-to-the-tracker`, "… for KDE's own trackers say “Stalled” …" (`PassedOver`). Both cite `kstatusbarjobtracker.cpp`. They are being mended to say what is built; what the row *should* say is this motion's.

**What the source says** ([kstatusbarjobtracker.cpp, kjobwidgets 6.33.0](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kstatusbarjobtracker.cpp#L188)):

- `speed(0)` writes " Stalled " into `label`, and nowhere else (237-244).
- `setMode` shows the label **or** the bar, never both, and its author says so: "TODO: we should make possible to show an informative label and the progress bar" (198-208). `LabelOnly` is the default; our row asks for `ProgressOnly` (`crates/diogenes-kde-toolkit/src/job.rs:240`).
- A left click on either changes to the other (255-269). So the word is one click away, and nothing on the screen says that.

So in our window a job that stalls, **and one that somebody has paused**, is its activity beside a bar that stands.

**The three surfaces of KDE, each of which says something else:**

| | Paused | Stalled |
|---|---|---|
| our row in the window | nothing | nothing |
| KDE's own window, without Plasma ([kwidgetjobtracker.cpp, 6.33.0](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L442)) | its button says "Resume"; after five seconds "Stalled" | "Stalled" |
| Plasma's list ([Summary.qml, 6.8.0](https://github.com/KDE/plasma-workspace/blob/v6.8.0/applets/notifications/components/Summary.qml#L36)) | **"%1 (Paused)"** as its heading, and "Resume" | no word |

The second line's "after five seconds" is by `KJob`'s timer, as in the table above.

**What it adds to the question:**

1. **The question is also about a pause.** No plan says it: GNOME's, macOS' and Windows' pass it over on purpose, "how far it has come stays in its line" (`gnome.job.keeps-its-amounts-while-paused`), and KDE's is silent because somebody else says it, which holds for two surfaces of three. Our row on KDE has the percentage in its bar and no word. A ruling must say what it has for `StandsStill` too.
2. **Option (c) is weaker than it was written.** "KDE's trackers say “Stalled” already" is so of `KWidgetJobTracker` alone. A person at our window, or at Plasma's list, reads nothing of a stall on any of the four platforms.
3. **The proposition's last sentence but one is false for the window**: our words would stand there alone and not "beside the “Stalled” that KDE writes by itself". Beside it they would stand in KDE's own window, whose `infoMessage` we set: "“/mnt/nas” is not answering" and "Stalled" together are no contradiction.
4. **The review's three answers for the row**, to be weighed with (a) to (c): our own line in the row, and silence towards the other surfaces; our own line everywhere; as now, with a true reason. The first needs the row's words and the job's `infoMessage` to be told apart; today both are one text (`crates/diogenes-realise-kde/src/job/mod.rs`, `job_line`), and so is `0054`'s order for it.
5. **Showing the label in place of the bar** (`LabelOnly`) is no way out: it takes the bar away for as long as the job runs, for it shows the speed then.
6. **A name in that text is a danger on KDE.** Option (a) puts a folder's name into the job's `infoMessage`, and "Plasma reads it as markup, always" (`crates/diogenes-kde-toolkit/src/job.rs:122`, read in our comment and not in Plasma again). So either the name is made harmless first, as the job's description is, or Plasma is told a sentence without one.
