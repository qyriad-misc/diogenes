# Decision 0032: What the second reader of the job side found: what an archive keeps private, whose date a question shows, when an old file may go; and which of the packages' amendments stand

## Status

Decided 2026-12-26; ruled by **a single judge without advocates**, who was also the reviewer of M2.A to M2.F, broke
their code on purpose, and applied the rulings. Six packages wrote the job side on one day and changed or filled in what 0007, 0008, 0009, 0016
and 0024 say; this record says which of that stands. What has lasting shape and two good answers was not ruled: see "Referred to
litigation". Item numbers are those of the list the packages left; 27 to 29 were added during the review.

| Item | Outcome |
|---|---|
| The nine amendments that change a ruling | confirmed, all; one is narrowed by item 20 |
| The amendments that fill gaps | they do, but for two: 0016 on `replace` is a change, and right; 0007 no. 47 invents a language, and is referred |
| 1. Names that no rule can fix | ruled and built: the entry is left out, is said, and is never asked about |
| 2, 3, 4. Folders that merge by case; a link's changed target; no words for a changed name | ruled: the first is to be said, the second not; the words go with (4) under "Referred" |
| 5. Listings among "4 at once" | **referred** (1) |
| 6. Code that host and worker share | ruled: as it is; removing staging is the engine's, once for all |
| 7. Findings of the sweep | ruled: to the store's log; a person hears what they can act on. For whoever builds (4) |
| 8, 9. One lane at a time; writers behind one decoder | ruled: they stay until M7.E has measured real disks |
| 10. The race on Windows | it proves something now |
| 11. A disk mounted in the destination | ruled: refused on Windows, written to on Unix, as built |
| 12, 13. An archive that is a link; attributes of a replaced archive | ruled, for M5.A |
| 14. A portal's debris | ruled: not promised |
| 15. Deflate64 | ruled: a matter for the roadmap; a pure Rust decoder may join the floor |
| 16. `open` reads every header | **referred** (2) |
| 17. The two claims about a damaged entry | ruled and built: `EntryFailed::diagnosis` |
| 18. Fuzz targets | ruled and built: `tools/fuzz` |
| **19. A private file becomes everybody's** | ruled and built: nothing is made that is open to more people than the archive says |
| **20. What a disk is like, and which jobs wait** | ruled and built: the host asks the engine's probe |
| 21. Two lists of forbidden libraries | ruled and built: one |
| 22. "(os error 2)" | ruled and built: for the log |
| 23. A job whose specification could not be prepared | ruled, for whoever next changes the archiver |
| 24, 25. A test that failed once; `Queued` for a moment | the first was most likely a race in the engine, which is mended; the second stays |
| 26. "What is done stays done" | one comment, in `diogenes-plan` |
| **27. The date of the incoming file** | ruled and built: the archive's |
| **28. When the old file goes** | ruled and built: when the new one is complete |
| 29. Folders by the hundred thousand | **referred** (3) |

## Decision

### The amendments that change a ruling

| Amendment | | Why |
|---|---|---|
| 0007 no. 40, `CONIN$` and `CONOUT$` | confirmed | a fact: `CreateFileW` opens the console by them (Microsoft, "Consoles"). The ruled list was Microsoft's list of names and not of devices |
| 0007 no. 41, Windows 10's rules where 11 is laxer | confirmed | the ruling has "bare or before any extension", which is Windows 10's rule. Microsoft still says to avoid them, and a folder is copied to other machines |
| 0008 no. 34, shared locks by app and worker; no pid | confirmed | as written, a second app takes the staging of a worker that is still cleaning up after a dead one. A pid cannot be written "before a worker exists". Tried: 24 kills of either or both, with a sweep after each |
| 0008 no. 42, stuck threads counted over all devices | confirmed | which device a path is on cannot be asked of one that does not answer. What was ruled is kept in effect: only a job whose own path is silent is refused |
| 0008 no. 46, the lane has two threads | confirmed | `open_entry` gives decoded data, so there is nothing between reading and decoding to put a thread at |
| 0008 no. 53, a dismissed password stands for all locked entries | confirmed | 0028 item 7 says the same since |
| 0008 no. 64, `NtSetInformationFile` for `MoveFileExW` | confirmed | a path is resolved anew, through whatever is a junction by then; the same operation, relative to a folder that is held, is what 0016 item 3.1 asks for |
| 0024 no. 27, no diagnostic for one entry whose own header disagrees | confirmed | `OwnHeadersDisagree` in the job's `Planned` is a diagnostic, with the number; the flags on the records say which. A third statement would be a partial one, as 0024 says of the first eight ordinals |
| 0009 no. 18, `shell32` and `ole32` in the worker | confirmed | the ruling is about toolkits and windows. `user32` and all that draws stay forbidden by name |

0008 no. 43 ("until the host can use that, every device counts as `Unknown`") has ended: item 20.

### The amendments that fill gaps

All were read. They fill gaps, with two exceptions.

- **0016, `DestinationSlot::replace`** is a change: the listing says "None replaces". 0008 §3 has `Overwrite`, so something must. Confirmed.
- **0007 no. 47, what a glob may say.** It defines a small language, in a type that travels, with no way to write a `*` that is one.
  Nothing sends it yet. Referred (5), before scripts can.

### 1. Names that no rule can fix

`DestinationError::NoSuchName`: a name or a path that is too long, or a character that the disk does not know. The entry is left out and that is said, with
what can be done (a shorter path, another disk). It is never asked about: the name is as long the next time. No name is shortened, as 0007 no. 44 has it.

### 2 to 4. Changes that are not said

- Folders that differ by case merge, and no question is asked: folders merge. But 0007 D6 has every change reported, and `docs/b` that ends as
  `Docs/b` is one: `DestinationNameChanged` with `CaseFoldCollision`, once for each folder.
- A changed target of a link need not be said. It is the change of the entry it names, and is said there; if it names none, the link leads nowhere either way.
- What is said reaches the log and no person. Building either is of use only with words, and those are part of (4) under "Referred".

### 6, 7. Between host, worker and engine

- The files of `diogenes-job-host/src/shared/` stay shared by path. A crate for them would be 250 lines that 0012 has no layer for.
- **`diogenes_job_engine::remove_staged`** is the one way of removing what a job staged. The host's own used the standard library, which cannot remove what an archive can
  make (see "What was checked").
- The sweep's findings go to the store's log, as 0030's refusals do; standard error is where nobody looks. A person is told of `CouldNotRemove` and `GivenUp`,
  which they can act on.

### 8, 9. The numbers of 0008 §4

They are "initial defaults; to be measured". One virtual disk under load is not that measurement, though what it says is plain: on a disk that does not seek, several
large entries at once are nearly twice as fast. `JobPlanOverrides::stream_threshold` gives it to whoever wants it. M7.E decides, with a slow decoder for the writers.

### 11. A disk mounted in a folder of the destination

On Windows it has the same tag as a junction, and an archive's reach is not to depend on telling two kinds of junction apart. On Unix it is no link, nothing in an archive can make
one, and refusing it would refuse a home folder's own `/mnt`. The difference is the systems', and each is said.

### 12, 13. For M5.A

- The host resolves an archive that is a link before it names the staging, so that both are on one disk. It asks as it asks devices, on a thread that nobody waits for longer
  than 2 s: the job has no worker yet that could be ended. Without an answer it is as today, `ReplaceLeftOriginal`.
- A replaced archive on Unix keeps its extended attributes and access lists, or a `GuaranteeDegraded` says that it did not. Losing an access list can open a file or close it.

### 14. A portal's debris

What a document portal calls an unfinished file on the host cannot be seen from inside the sandbox, so the journal cannot name it. 0008 §5 gains it under "Not promised". M9 looks whether the
portal removes it by itself.

### 15. Deflate64

`rust-zip` reads it before the Windows app ships, since on Windows nobody else in the chain can. That needs no litigation: 0007 Deferred 1 and 0009 D12.2 admit a
decoder in pure Rust. The bound of 0024 item 5 has 1032 for deflate and needs its own number for this.

### 17. Why an entry failed

`JobDiagnostic::EntryFailed { entry, error, diagnosis: Option<String> }`: `error` for a person, `diagnosis` for the log, as `JobEnd` has both. A question has the first alone.

### 18. Fuzz targets

`tools/fuzz`, which is outside the workspace: `libfuzzer-sys` compiles C++. Three targets: `zip`, `wire`, and `extract`, a whole job. Nothing runs them by itself. Whoever changes
one of those parsers runs its target and writes down for how long.

### 19. What an archive keeps to its owner

```rust
// diogenes-job-engine, src/destination_root.rs
/// Who but its owner may use something that a job makes, at the most.
pub struct DestinationAccess { /* the six bits of a Unix mode for the group and everybody */ }
impl DestinationAccess { pub const AS_USUAL: Self; pub const OWNER_ALONE: Self; pub fn listed(entry: &EntryMetadata) -> Self; }
```

1. **On Unix no file or folder is made with more for the group or for everybody than its entry has**, from the moment it is there. The `umask` takes more away and gives nothing.
2. **What the owner may do is not limited.** A job has to write the file, and an applier to change it. That it is read-only, or can be run, are attributes, and M6.G's.
   The bits for a changed user or group are never set.
3. An entry that says nothing is made as any program makes a file. A folder with several entries has what all of them allow.
4. A folder that was there keeps its access. One that this job made before the archive said whose it is, which only a stream can bring about, is closed when it does.
5. A copy to another disk, and an archive that is staged to replace another, are the owner's alone until they are complete.
6. **macOS** as Linux. **Windows** has no such modes: a file is for whoever its folder is for. Nothing is translated, and nothing is said, since nothing was weakened.

M6.G sets the exact modes, and may only narrow the access or give what the entry says.

### 20. The host asks what a disk is like

0008 §2 becomes: "`diogenes-job-host`: proto; the engine for `InProcessJobHost`, **for what a device says of itself (`device_facts`), and for removing what was staged
(`remove_staged`)**." The scheduling of 0008 §3 is then as ruled: one job at a time where the seek penalty is `Yes` or `Unknown`, and as many as run at all where it is `No`.
`JobHostConfig::believe_fast_devices` is for a disk that calls itself fast and is not.

### 22, 23. Sentences

- The number that the standard library puts after an error's words is for the log (`JobEnd::diagnosis`) and the typed error.
- `JobStartError` gains `NotPrepared { error: String }`, "The job could not be prepared: …", for a specification that its app could not make. It is not
  `WorkerDied`, which accuses a backend and would count as its strike. It was not added without its user: whoever next changes `apps/archiver/core` does both.

### 24. What a job was told before it began

It holds from its first step. The control thread obeys what is there before it starts another.

### 27. The incoming file's date

**`incoming` is what the archive says of the entry**, and not what the staged file has: `modified` is the entry's time, or `None` if it has none. A time without a zone is read as the list
reads it. The size is the listed one by construction (0008 no. 48), and `path` is still the staged file, for whoever shows a preview. This replaces two sentences of 0012 C5.2 ("`incoming` is
the staged file … after the appliers ran"; "It fills `JobFileFacts` from the staged file"), and holds after M6.G as well: an applier can fail, and then the staged file's time is false again.

### 28. The old file goes when the new one is complete

Whoever answers "Replace" gives up one file for another. Where that cannot be one rename out of staging (nothing can be staged; another disk is mounted there) the new one is written beside the
old, as `.diogenes-replacing-<number>`, and renamed over it. A crash can leave one of those, and never takes the old file. G1 is weaker there than elsewhere only in that.

## Why

**19.** Three ways were open. *Leave it to the appliers*: until M6.G each private key in a backup is readable by everyone with an account, and an applier that runs afterwards leaves a moment in which
it is; whoever opens it then keeps it open. *Create everything for the owner alone and widen it later*: with no applier yet, ordinary files would be unreadable to a web server or a colleague, and that would be
the next complaint. *Create it with what the entry says*, narrowed: nothing is ever wider than it should be, and what remains for the appliers cannot leak. Limiting the owner as well was the literal
reading of "no more permissive"; it protects nobody, since the owner can undo it, and would stop the job itself.

The folder counts as much as the file. `0700` around files of `0644` is how `~/.gnupg` and mail are kept.

**20.** The rule in 0008 §2 is there so that a host does not come to do a job's work in the app. Asking a disk what it is, on a thread that nobody waits for, is not that; the host already asks which disk it is. The edge
between the crates exists. The other way was a second probe in the host, and then the plan says "two workers, unknown" and the scheduler "fast" of one disk.

**27.** 0012 was right about its aim: a person sees what the destination will hold. It took the appliers for granted. What decides between "Replace" and "Skip" is which *version* is newer, and
the moment of the extraction is newer than everything. The shown date can now differ from the one the file gets, until M6.G; that is the lesser untruth, and ends.

**28.** The plan's remark was "if the job is ended by force, one can be left incomplete". It was not by force: a damaged entry was enough.

## What was checked

2026-12-26, rustc 1.97.0, Linux 6.18, 4 cores. How, and with what numbers: `docs/research/job-side-attacked.md`.

- **The path was read** from the specification to the sweep, but for the listing, the sniffing, the device probes and `rust-zip`'s `end.rs` and `times.rs`, and tried at its seams. Faults found and mended, each with a test that failed before:

| Where two packages meet | What was wrong |
|---|---|
| host → destination | the staging directory was made in a held folder and opened by its path. Swapped for a link in between, the job staged outside its destination. 3889 swaps in three seconds, with files outside |
| pipeline ↔ commit | a first stage that failed cleaned up, and told the end, while its writers went on making files; in the app they waited for ever |
| pipeline ↔ commit | "Replace" removed the old file first in two places (item 28) |
| engine ↔ host, sweep | an entry 1900 folders deep made staging that neither host, worker nor any later launch could remove: "Too many open files" |
| host ↔ engine | a job paused or cancelled in the queue could be over before it noticed |
| specification ↔ journal | a relative destination was journalled as it was, and looked for elsewhere at the next launch |
| listing ↔ question | item 27 |
| archive ↔ disk | item 19 |

- **Windows and macOS** by the hosted runners, whose results are in the research file.

**Not checked:** a network share, a real spinning disk, a full disk (but by a refused call), FAT, a portal, Windows 10, an app in a sandbox, a virus scanner. Item 20 on a disk that says it is fast: this machine's says nothing.

## Referred to litigation

| Question | Why it is not decided here | Meanwhile |
|---|---|---|
| **1. Does opening an archive wait for four extractions?** 0008 §3 has "at most 4 jobs run at once", and a listing is a job. So with four long extractions under way a double-clicked archive shows nothing until one ends, and four *paused* ones block everything until somebody resumes them. Candidates: listings have a number of their own; a paused job gives its place back and waits for one when it is resumed; what a person looks at goes first | two rulings' numbers, and what "paused" promises. Before M3 | they wait, and say so |
| **2. Which facts are known when an archive opens?** 0016 Deferred 1, now with numbers: `rust-zip` reads each entry's own header, in every job, also one that extracts a single file: 0.3 s for 10⁶ entries in memory, 1 s for 20 000 that are not cached, minutes by reckoning on a disk that seeks. Candidates: the headers are read by the listing alone and the facts end with it; a later job trusts the seal; `open` reads them only of the entries that are asked for | the traits, `BackendResolution`, the store. Before M3's preview, which opens one entry | every job pays |
| **3. How many folders may a small archive make?** 0024 item 5 bounds what data unpacks to. A name of 4 KB makes 2000 folders: 1.5 MB of zip made 380 000, which on ext4 is 1.5 GB, and one bound does not see the other. Candidates: a bound like deflate's, on folders for each byte of names; counted against the listed bytes; a question from some number on; nothing, since it can be cancelled and removed | what is refused of an archive that may be honest | nothing bounds it. It can be cancelled |
| **4. What is a person told of a job that was done with remarks?** Names that were changed, entries left out, weaker guarantees, what a sweep found: all are diagnostics, all are typed, and none has words or a place. 0029 answers a script. Candidates: `JobDiagnostic::in_words` beside `JobEnd::failure`, and a report that the job's row opens; a sentence with a number in the row and the rest in the log; per platform | words for some twenty things, and a new surface on four platforms. Before M3's job surfaces | the log |
| **5. What may an `EntryPredicate` say?** 0007 no. 47 has `?`, `*` and `**`, letters in their own case, and no way to write a `*` that is meant. Scripts will be written against it. Candidates: as it is, with an escape; the shell's rules, brackets included; a list of prefixes and endings, and no language | what automation can never take back. Before M4.B | nothing sends one |

## Consequences for other areas

- **0031.** `open` costs what (2) says for each reading it tries, and at most four are tried, so a disputed archive on a cold disk costs up to five times one open. `tools/fuzz`' target `zip` opens
  every reading by `At` and accepts a refusal; whoever builds 0031 has it accept none, and look for `Refused` after a dispute. No edit here touches `rust-zip`.
- **0028 item 6.** The asking path takes an `AskedAbout`, and `StagedEntry` has a `modified`. Nothing else of it was changed.
- **M6.A, M6.B.** A stream that fails halfway is safe now (the second row of the table above). It is the first thing to try with a real tar.
- **M6.G.** Item 19: it narrows, or gives what the entry says. It also makes the staged file's time what `incoming` says already.
- **M5.A.** Items 12, 13; the access of an archive that is being replaced is taken care of.
- **`crates/diogenes-plan/src/kde.rs`**, on `KdeJobQuestionCancel::StopJob`: "What is done stays done" is false for a folder that is committed as one (0028 item 7). The store, the engine and `failure.rs` promise nothing of the kind.
- **0009 D7.4.** `stage` and the closure check have one list, in `xtask/src/closure/`.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| A worker that is killed leaves the *empty* folders it had made among the person's | nobody has asked. The journal could name them, before each is made | they stay |
| Somebody who may write to the destination can put a *folder of their own* in the place of the staging directory, and so read what is staged | comparing its owner after opening it; worth it if a shared destination turns out to be usual | they need the right to write there, and see what they would see a moment later unless item 19 forbids it |
| A folder that somebody removes while the job runs is made again on the way to a file, with the usual access and not the listed one | `enter` would have to know what every folder is to be | only if somebody interferes |
| In place, a hard link to an entry that was kept beside another (`x (2)`) finds nothing | the first backend that gives hard links, M6.A | that entry fails, and says so |

## Revisit if

- Somebody extracts for a group on purpose and finds files closed that the archive's author had closed by a strict `umask`: then a choice, never a default.
- Two extractions to a disk that says it is fast are slower together than one after the other.
- An applier needs more than its owner's access to finish a file.
- Item 27's date and the date of the file it became still differ after M6.G.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: what became of what was referred

| "Referred" | Settled by | Built by |
|---|---|---|
| 1. Listings and paused jobs | 0034 | roadmap M3.L |
| 2. Which facts are known when an archive opens | 0037 | M3.N |
| 3. How many folders a small archive may make | 0036 | its section 5 on the same day; the rest M3.O and M3.R |
| 4. What a person is told of a job that was done with remarks | 0033 | M3.M, then M3.D to M3.H |
| 5. What an `EntryPredicate` may say | 0035 | M4.I |

- **Item 2, folders that merge by case,** has its words and its place by 0033 section 1, `FoldersMerged`. **Item 7**, what a sweep finds, by 0033 section 6.
- **"Deferred", the last row,** a hard link to an entry that was kept as `x (2)`: it is found now (0008 amendment 86, confirmed by 0040).

### 2026-12-26: as built by M3.M

- **Item 2** is built: `DestinationNameChanged` with `CaseFoldCollision`, or `NormalisationCollision`, once for each folder of the archive that lies in another, when something has its place there. What it does not see is in 0033 amendment 6. **Item 7** is built: 0033 amendment 11.
