# Decision 0016: Gaps in the archive traits — an attempt that says whether to go on, one function that keeps extraction inside, facts a plan can be made from

## Status

Decided 2026-12-25; ruled by a single neutral judge **without advocates**. The items are gaps
found while implementing rulings 0007, 0008 and 0012 (roadmap M0.3c): places where a ruling
names something without saying who does it, or where two sentences do not fit. Those rulings
were litigated, and nothing here reopens what they decided. The judge also reviewed the
crates; item 9 records what that review changed. One finding was too large to rule on this
way and is Deferred 1. Applied to the crates in the same series of commits.

| Item | What M0.3c had | Ruling |
|---|---|---|
| 1. What stops the chain | every outcome a `BackendRefusal`; the engine looks behind it | `BackendAttemptError`, which says |
| 2. Reading back what a self-test wrote | the backend, with itself | the engine, with another backend |
| 3. Staying inside the destination | nobody named | `DestinationRoot::enter`, and a corpus |
| 4. `JobPlanFacts` | three facts of the seven the table reads | all of them, as values |
| 5. libarchive on macOS | not linked | linked; App Store builds exclude it by rule |
| 6. Work nobody owned | — | M1.I, M2.A, M6.L, M6.M |
| 7. `stored_name_hash`; hazards | in the trait crate; nowhere | both in `diogenes-archive-model` |
| 8. "Reached through `run_job_among`" | cannot be shown yet | M1.I's |

## Decision

### 1. An attempt says whether to try the next candidate

```rust
// diogenes-archive, src/error.rs.  Debug + Clone + PartialEq + Eq + Serialize + Deserialize
pub enum BackendAttemptError {
    Refused(BackendRefusal),                        // the chain goes on
    Cancelled,                                      // these three stop it (0007 D4.2)
    Io { site: JobSyscallSite, error: String },
    PasswordRequired,                               // for the archive as a whole
}
impl From<BackendRefusal>, From<JobCancelled>, From<ArchiveError> for BackendAttemptError

fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext)
    -> Result<Box<dyn ArchiveSession>, BackendAttemptError>;
// likewise ArchiveBackend::create and ArchiveSession::begin_rewrite. `presence` and a
// delegate's `offers` open nothing and keep BackendRefusal.

// diogenes-archive-model: BackendRefusal gains one variant
Failed { what: String },                            // the candidate's own trouble, not the archive's
```

1. The engine believes what it is told. `Cancelled` ends the job as cancelled, `Io` as
   `JobError::Io`, `PasswordRequired` as `JobError::PasswordRequired { for_entry: None }`.
2. Whoever uses `local_path` does the I/O, so it marks its calls and reports `Io`. A facility
   that cannot say whether the file or the format was the trouble gets `Refused(Failed)`; the
   next candidate that reads through `open_seekable` meets the error and stops the chain.
3. A password given while opening is kept by the session and tried on locked entries while
   `ArchiveSecrets` is `NotAsked`.
4. `ArchiveError::from_read_error` never calls a bare error of the system's `Damaged`.

### 2. The engine tests writing, with two backends

`ArchiveBackend::self_test` covers reading only. A `ProbeBackends` job adds the other half for
every `create` offer:

```rust
// diogenes-job-engine, src/probe/ (M6.C), private to the crate
fn test_writing(written_by: &dyn ArchiveBackend, read_by: &dyn ArchiveBackend, format: &ArchiveFormat,
                scratch: &Path, cx: &JobStageContext) -> Result<(), String>;
```

`read_by` is another backend of the `ArchiveCandidateSet` whose offer reads the format: one of
`BackendCodeKind::Rust` if there is one, which is the floor, else any. If there is none the
writer reads its own work, which shows only that it agrees with itself. A failure is that
format's `BackendFormatSelfTest::failure` and begins with "writing:".

### 3. Names are judged as text; staying inside is one function's work

```rust
// diogenes-job-engine, src/destination_name.rs (M2.D). Pure.
pub struct DestinationName { pub components: Vec<OsString>, pub changes: Vec<DestinationNameChange> }  // was `name: OsString`
pub fn destination_name(entry: &EntryPath, rules: &DestinationNamingRules) -> Result<DestinationName, DestinationNameRefusal>;
pub fn destination_link_target(link: &DestinationName, target: &EntryPath, rules: &DestinationNamingRules)
    -> Result<PathBuf, DestinationNameRefusal>;
impl DestinationNameClaims { pub fn claim(&mut self, name: &DestinationName, is_folder: bool, ordinal: u64)
    -> Result<(), DestinationNameCollision>; }                       // { with_ordinal, only_because }

// diogenes-job-engine, src/destination_root.rs (M2.C)
impl DestinationRoot {
    pub fn open(directory: &Path, cx: &JobStageContext) -> Result<Self, DestinationError>;
    pub fn enter(&self, name: &DestinationName, cx: &JobStageContext) -> Result<DestinationSlot, DestinationError>;
    pub fn vet(&self, cx: &JobStageContext) -> Result<(), DestinationError>;       // a delegate's staged tree
}
// DestinationSlot: create_file, create_folder, create_link, create_hard_link, commit. None replaces.
pub enum DestinationError { Escapes { path, refusal: DestinationNameRefusal }, Taken { path }, Failed(ArchiveError) }
```

1. **`DestinationRoot::enter` is the function that guarantees that extraction does not write
   outside the destination.** Everything the engine makes, in staging and in the destination,
   is made through the `DestinationSlot` it returns. It goes from a held root one held folder
   at a time and passes no link, wherever that points and whoever made it. The guarantee is
   about the engine's writes. A test of M2.C's fails if any other module of the engine calls a
   function that creates, renames or links a file.
2. **On Windows** a link is a reparse point whose tag is a name surrogate. A OneDrive folder is
   a reparse point and not a link. Folders are held without `FILE_SHARE_DELETE`.
3. **`destination_name`** refuses `Absolute`, `ParentTraversal`, `DriveLetter` (Windows' rules
   only) and `Nul`. Under Windows' rules `\` separates. It never reports a collision,
   `SymlinkEscape` or `LongPathPrefixed`, because it cannot know.
4. **A link's target** must climb first and descend after, no further up than the link is deep.
   Anything else is `SymlinkEscape`.
5. **Two entries with one name** are found by `DestinationNameClaims`. The file system has the
   last word: a commit does not replace unasked.
6. **`LongPathPrefixed`** is reported by whoever forms the full path, `DestinationRoot`.
7. **A delegate** writes with its own code, which `enter` does not see. `vet` examines what it
   left in staging. What it may do elsewhere is tested before it ships, by point 8.
8. **The escape corpus**, `tests/corpus/escape/` (M2.C; a checked-in generator, like M1.H's).
   Each case runs with files beside the destination that must be unchanged afterwards, on
   every platform CI reaches, for the engine and for each delegate. At least: `../x`; `/x`;
   `C:\x`, `C:x`, `\\server\share\x`, `..\x`, `x:stream`; a link out, then an entry through
   it; the same with the link last; a chain of links that each look harmless (`z → .`, `x →
   z/z/z/..`); a hard link to a file outside; a hard link to a link; a link of the person's own
   already in the destination, met as a folder and as the last component; a junction; an entry
   whose name is a link made earlier; a link and a mode or attribute for it, so that an applier
   that follows links is caught.

### 4. A plan is a function of its facts

```rust
// diogenes-job-engine, src/plan.rs
pub struct JobPlanFacts { pub archive: Option<JobOpenedArchiveFacts>, pub entry_sizes: JobEntrySizeHistogram,
                          pub source: JobDeviceFacts, pub output: Option<JobOutputFacts>, pub machine: JobMachineFacts }
pub struct JobOpenedArchiveFacts { pub independence: EntryIndependence, pub indexed: bool }   // None: a new archive
pub struct JobOutputFacts { pub device: JobDeviceFacts, pub kind: JobOutputKind, pub can_stage: bool }
pub enum   JobOutputKind { NewFolder, ExistingFolder, NewArchive, ReplacedArchive }
pub struct JobMachineFacts { pub cores: NonZeroU32, pub closing_is_slow: bool }               // ::here()
```

`NewFolder` is what `StagedRoot` needs, the archive kinds are `WholeArchive`, and
`ReplacedArchive` is what `SyncOnCommit` is for. Fan-out needs `indexed` as well as independent
entries. The plan of a job that writes nothing says `PerFile` and `None`, and a reason says
that it writes nothing.

### 5. The libarchive backend is linked on macOS

`diogenes-archive-candidates` depends on `diogenes-backend-libarchive` for
`cfg(any(target_os = "linux", target_os = "macos"))`. An App Store build excludes the candidate
with a `BackendExclusion` of origin `Distribution`, as 0007 D4's first footnote has it. `gnome-autoar`
stays Linux-only.

### 6. Owners

| What | Package |
|---|---|
| `crates/diogenes-job-host/src/handle.rs` | M1.I, with `in_process.rs`; M2.A extends it for the worker host |
| `JobHostConfig`, in `crates/diogenes-job-host/src/config.rs` | M2.A |
| `macos-ditto` | M6.L (new) |
| `windows-tar-exe` | M6.M (new) |

### 7. What every backend must say alike lives with the data

```rust
// diogenes-archive-model
pub fn stored_name_hash(name: EntryNameUnits<'_>) -> u64;                 // src/identity.rs, moved
pub fn entry_path_hazards(decoded: &str) -> Vec<EntryPathHazard>;         // src/entry_path.rs, new, with its body
```

Hazards are found on `decoded`, take the wider reading on every platform, and are for showing.
No decision to write or not rests on them. Whoever decodes a name again recomputes them.
`ArchiveListingDigest` stays in `diogenes-archive`: only makers of listings need it.

### 8. M1.I shows the candidate set in use

M0.3c is done when a fake backend implements every trait and `run_job_among` accepts a set of
fakes. That a job *runs* on one is in M1.I's "done when": a `List` job among a set of toy
backends lists a toy archive.

### 9. From the review

1. `ArchiveSource` gains `fn modified(&self) -> Option<JobTimestamp>`, and a backend's seal is
   complete. The engine corrects nothing.
2. `ArchiveIndexedReader` gains `fn record(&mut self, entry: &EntryRef) -> Result<EntryRecord,
   ArchiveError>`, in constant time.
3. If `meta.size` is reported, whoever calls `ArchiveWriter::add` promises that `data` holds
   that many bytes or fails, also for a file that is changing meanwhile.
4. The engine counts bytes in both directions, in the readers it hands out. A backend never
   calls `add_bytes`; a delegate does if its terms say so.
5. `try_clone` is called only on a session whose `indexed` is `Some`.
6. A `DestinationApplier` never follows a link.
7. A delegate that is `KillOnly` cannot be paused either.
8. Confirmed as M0.3c shaped them: the format in `ArchiveSink`, `ArchiveSourceReader::reopen`,
   the three states of `ArchiveSecrets`, `ArchiveError` inside `io::Error`, and the digest's
   byte layout, which now has a test vector computed apart from the code.

## Why

**1.** The other way to keep 0007's signature was for the engine to watch its own readers and
prompts and overrule the answer. That works until a backend reads by path, and it asks every
backend to write "malformed: host is down" and trust that nobody shows it. A channel that says
two different things was collapsed into one; the owner's rule is not to. The error is flat and
not `Stopped(ArchiveError)`, so that a backend cannot stop the chain because *it* found damage.
`Failed` exists for the same reason: libarchive out of memory had only words that accuse the
archive.

**2.** 0007 wanted an independent reader, because writing and reading with one mistaken idea of
the format agree perfectly. 0012 forbids the edge that a backend would need. The engine holds
every backend and needs nothing but the traits, so no backend has to write the test at all.

**3.** A pure function was asked to report what only a disk knows. Text can be checked early and
on any platform, which is worth having for good messages. It cannot be the boundary: whether
`photos/x` is inside depends on whether `photos` is a link, and an archive can make it one with
the entry before. So the check is made where the file is made, on what is held, by the only
function that can hand out a place. Refusing *every* link in the way, also harmless ones, keeps
the answer independent of the order of entries. The rule for targets is stricter than "the text
stays inside" because that rule was tried and fails (below). Components and not a string, because
Windows' character rules and Linux's separator meet on a FAT stick.

**4.** 0008 §4's table reads cores and the platform, and §5's reads what is being written.
Left to "the planner's own value", they would be read from the machine inside a function whose
documentation says pure, and the plan for Windows could be tested on Windows only. Slow closing
is stated as an effect: the platform is only the reason. `indexed` came from the review: libarchive
opens a zip, whose entries *are* independent, and can only stream it.

**5.** 0007 litigated where libarchive is offered. 0009 D4.3's subject is that backends are
crates and not features, and its "on every Linux build" explains why KDE and GNOME share one
list; it gives no reason against macOS. A crate that loads its library at run time costs a build
nothing. Whether to *use* a private Apple library is a rule's question, and a rule answers it.

**7.** The store rebuilds an `EntryCheck` from its columns (0007 D5) and may not depend on the
trait crate (0012 E3). Hazards must not depend on which backend listed the archive. Both are pure
functions of data that lives there.

**9.** Each was a place where a real implementation had to say something untrue or hold too much.
Tar writes the size before the data, usually into a compressor, and cannot go back; the engine can
stop reading a growing file at the size it promised, once, for every writer.

## What was checked

Run 2026-12-25, rustc 1.97.0, Linux. Scratch files in
`/tmp/claude-0/s/696068242576/scratchpad/judge16/`; they will not persist.

- **A real ZIP backend for listing and indexed reading** (`zipback/`, central directory parsed by
  hand, `flate2`), first against the traits as landed, then as ruled. 10⁶ entries, 176 MB, warm
  cache, one run each:

  | | open | list | one record | one entry read |
  |---|---|---|---|---|
  | central directory only | 114 ms | 113 ms | 0.6 µs | 138 µs |
  | and every local header (for `LocalNameDisagrees`) | 496 ms | 171 ms | 0.4 µs | 50 µs |

  Peak memory 112 MB, all of it the backend's compact index. Nothing had to collect records.
  The time to list is why item 9.2 exists: 0008 Deferred 3 allows 150 ms for opening one entry.
- **A streaming `.tar.gz` session** ran, with duplicates found and unread data skipped. To fill
  in the facts truthfully `open` decoded everything, and `list` did it again: 61 ms and 61 ms for
  200 MB of incompressible data, which is the cheap case. See Deferred 1.
- **Sketches** of a `dlopen` libarchive reader, gnome-autoar's callbacks and a child-process
  delegate compile against the traits; the last ran with `cat` in `ditto`'s place. No real
  libarchive, autoar, `ditto` or `tar.exe` was called.
- **Item 3, `enter`** (`root/`): written for Linux (`openat`, `O_NOFOLLOW`, `renameat2`) and for
  Windows (held handles, reparse tags). Through the person's own link, through a link to `.`, onto
  a link and onto a taken name: refused on both, and the file outside is untouched. On Linux a
  folder swapped for a link after it was entered changes nothing. Windows ran under Wine 11.0
  only, where an ancestor of a held folder *could* be renamed; whether real Windows prevents it
  is not known. Not tried: macOS; a real junction; OneDrive.
- **Item 3.4** (`links.py`): 20 000 random trees of links for each rule, resolved by the kernel.
  With "the text never climbs above the root", 10 of 99 253 links pointed outside; the smallest
  case is in the corpus list. With the ruled form, none of 82 847.
- **Items 2 and 4** (`rest/`): `test_writing` works through the traits with two toys; a planner
  of 25 lines gives 0008's table for Windows with 64 cores on this 4-core Linux machine.
- **The workspace** type-checks the engine side for `aarch64-apple-darwin` and
  `x86_64-pc-windows-gnullvm`.

## Consequences for other areas

- **M1.H.** `open` reports by item 1; its hazards are item 7's. It gives `record`. Whether it reads
  every local header while opening is, until Deferred 1 is settled, yes: `cdlh.zip` is in its
  acceptance, and M1 has only `List` jobs.
- **M1.I.** Item 1.1; the engine's `ArchiveSource` wraps every error with its site and has
  `modified`. A `List` job among toys (item 8). `ToyArchive::locked_as_a_whole` tests the
  password that stops the chain.
- **M2.A.** `handle.rs`, `config.rs`. The worker leads a process group, so that a host that kills
  it ends its children too: a pid registered after spawning cannot carry `PR_SET_PDEATHSIG`.
- **M2.B, C, D.** Item 3's signatures are the seam between them. Item 9.3 is M5.A's reader.
- **M6.A.** The `tar` crate's `Entries` borrows its `Archive`, and `into_sequential` returns an
  owned reader, so parse headers with `tar::Header` over an owned decoder.
- **M6.B.** After a wrong passphrase, reopen and skip forward: no way to retry on the same handle
  is known. A callback cannot return a typed error; keep it beside the handle.
- **M6.C.** `src/probe/` of the engine is its (item 2).
- **M6.E, L, M.** The escape corpus, before a delegate ships.

## Deferred / open

1. **Which facts about an archive are known when it is opened** (*candidate for a litigated
   motion*). `ArchiveSessionFacts` is complete when `open` returns, and travels in `Planned`
   before the first entry (0007 D2; 0014 item 5). Three of its fields are about all entries:
   `anomalies`, `methods[].entries`, `apple_double`. For a compressed tar that means decoding
   everything before the first row can be shown, and again in *every* later job. For a zip,
   `LocalNameDisagrees` means one read per entry in every job, also when one file is opened from
   a million: 0.4 s here, and a seek each on a spinning disk or a network share. Separating what
   opening finds from what a finished listing finds touches the traits, `BackendResolution`,
   the commit report, the store's small state and rules with a facts predicate. *Needed by*
   M6.A, and by M2.E for the cost of opening one entry. *Until then:* `open` fills in all
   facts, truthfully.
2. **What a named attribute holds.** `EntryMetadata` has the *names* of extended attributes and
   NTFS streams, "values are read with the entry", and no trait method gives a value or takes
   one. So `UnixModeAndXattrApply` cannot apply an attribute from a tar, and no writer can store
   one. *Settled by* a short ruling before M6.G. *Until then:* names are reported, the applier
   answers `CouldNotApply`, and writers list `Xattrs` under `not_stored`.
3. **A password for each job.** An archive with encrypted headers asks in every job that opens it,
   because `JobSpec` has no place for one. *Settled by* the first backend that reads such an
   archive (M6.B or M6.H). *Until then* it asks each time.
4. **Whether held handles suffice on real Windows** (item 3.2). *Settled by* the escape corpus on
   the hosted runner, with a rename attempted from another thread; if not, M2.C opens relative to
   the parent's handle (`NtCreateFile`).

## Revisit if

- People complain that extraction refuses folders they linked elsewhere themselves. Following the
  person's own links could be offered as a choice of theirs, never as a default and never for
  links the job made.
- Ordinary archives are found with link targets like `lib/../x`: the rule refuses them loudly, and
  how often is not known.
- A candidate wants to stop the chain for a fourth reason.
- A planner wants to know the platform and not an effect of it.
- `Refused(Failed)` turns up where the file was the trouble: a facility's errors need translating
  better.

## Amendments

### 2026-12-25: by 0024

Appended after 0024 (contradictory archives) was decided. Nothing above was changed.

- **Item 1.** `BackendAttemptError` has a fourth variant that stops the chain, `Disputed(Box<ArchiveDispute>)`. The
  reason is not the one the other three share: another candidate would open the archive, by not looking. "Revisit
  if", its second point, is thereby answered.
- **Deferred 1.** The own headers are still read when an archive is opened, and three more points are compared
  while they are there. What they come to no longer grows with the number of entries.

### 2026-12-26: by M2.C

Appended by the package that wrote `DestinationRoot`. Nothing above was changed.

- **Item 3, "None replaces".** `DestinationSlot::replace` does, for when somebody has decided so about one conflict (0008 §3). It replaces a link and not what it leads to, and never a folder.
- **Item 3.1, what `enter` refuses** (gap): on Windows also a name with a `:`, which names a stream of another file or a drive, and one that ends in a dot or a space, which every function that takes a path drops; and everywhere a path
  longer than the system can open. The system would refuse that itself, but is given one name at a time and never sees the whole.
- **Item 3.2 and Deferred 4, whether held handles suffice.** On the hosted Windows runner (NTFS) neither a folder that is held nor the one it is in can be renamed from another thread; under Wine 11.0 the second can. So they would suffice there. The engine
  does not rest on it: everything is opened, made and renamed relative to the folder's handle (`NtCreateFile`, `NtSetInformationFile`), which holds on any file system and in Wine. Settled.
- **Item 3.6, `LongPathPrefixed`** is reported by nobody: no path is formed, so none needs the prefix. The variant stays for backends and delegates that work by path.
- **Item 3.1, `vet`** (gap) refuses pipes as it does devices and sockets, and says `SymlinkEscape` of all it refuses, there being no other word.
- **Item 3.8.** The engine passes the corpus by whole jobs, on `rust-zip` and on a toy backend that reads in both ways. Until a backend reads a tar, hard links are given to `DestinationRoot` by the test.

### 2026-12-26: by 0032

Appended after 0032 (gaps of the job side) was decided. Nothing above was changed.

- **Item 3, `DestinationSlot::replace`** is confirmed. It is a change and not a gap: 0008 §3 has `Overwrite`.
- **Item 3, `DestinationError`** gains `NoSuchName { path, error }`; there is `DestinationAccess`, and `create_file_for` takes it (0032 items 1, 19).
- **Item 3.1.** The staging directory is opened by its name in the folder that is held, too. It had been opened by its path, and could be swapped for a link before that.
- **Item 3.2.** A disk that is mounted in a folder of the destination is refused on Windows and written to on Unix: right as it is (0032 item 11).
- **Deferred 1** is referred to litigation with numbers (0032 "Referred", 2).

### 2026-12-26: by 0037

- **Deferred 1, which facts are known when an archive opens,** is settled: `ArchiveSessionFacts::contents` is `Known`, or `AfterAllEntries`, and then `list` says it at its end. A zip is opened from its directory, and entries' own headers are
  compared afterwards. Not built: roadmap M3.N.
