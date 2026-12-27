# Brief for motion 40: an archive's facts leave the report, and an app may say what is its own

**Position.** The wire of `0012` C5.5 has tripped, and the cure is to move `JobCommitReport` into `diogenes-job-model`, where the crate graph makes an archive field impossible, and to let archive jobs say what they learnt of their archive in an event of their own just before the end.
The store then takes an app's own work and rows, through one variant and one request beside the archive's, so that the gallery stops claiming to extract and stops borrowing from `testing`.
The rest of Deferred 1, and a generic store, wait for a second app that ships, because neither removes an edge of the store's or of the realisers' that has to go today.

I built this on a clone of `f8a9045`; "What was run" says what passed and what did not.

## What I changed in the proposition, and why

1. **`JobCommitReport` *moves*; it does not "may move".** This is the main change. `diogenes-archive-model` depends on `diogenes-job-model` (its `Cargo.toml`), so an archive type in a job-model struct would need a dependency cycle, which Cargo refuses.
   The question "what stops somebody from putting it into the report again?" then has an answer that is no convention.
2. **The check becomes smaller.** The strawman wanted a scan for `Default` of types that contain an archive's. The gallery names four things of `diogenes-job-proto`: `JobEnd`, `JobEvent`, `JobObserver`, `JobOutcome`. `xtask layout --check` should hold it to those four names. A fifth is a question for a ruling.
3. **A column can show "what the row says"** (`EntryFact::AsGiven`). The motion's sketch does not work without it; see "Found by building".
4. **Every archive job that gets as far as doing anything says its findings, also if there are none** (`NotCompared`). `0037` item 4.6 forbids a zero that stands for "not looked".

## The types

```rust
// diogenes-job-model/src/report.rs: four numbers. Moved, not re-exported (0012 E1).
pub struct JobCommitReport { pub entries: u64, pub bytes: u64, pub folders: u64, pub entries_left_out: u64 }

// diogenes-job-proto/src/event.rs. Once, before the last `Progress` and `Finished`.
JobEvent::ArchiveFindings(JobArchiveFindings)
pub struct JobArchiveFindings {
    pub archive: Option<JobArchiveFingerprint>,   // M5.A writes it
    pub own_headers: ArchiveOwnHeaders,
}

// diogenes-store
pub enum JobWorkKind {
    List { .. }, Extract { .. },                  // and M5.A's
    /// What only the app and its executor know. The store asks nothing of it but where it writes.
    OfTheApp { writes_to: Option<JobWirePath> },
}
DerivationRequest::IngestRows { basis: DerivationBasis, listing: JobId, rows: Vec<CollectionRow> }
pub struct CollectionRow { pub path: String, pub is_folder: bool, pub cells: Vec<(ColumnId, StoredCellValue)> }
EntryFact::AsGiven(CellValueType)                 // in EntryPresentation::facts
```

There are two doors and one room. Both requests end in the same function, which makes the folders, the limit on them and the table:

```rust
fn add(&mut self, path: &str, kind: EntryRowKind, cells: &[StoredCellValue],
       archived: Option<(u64, &EntryCheck)>) -> Result<(), TableFull>   // None: the app's own row
```

The gallery's lending becomes `kind: JobWorkKind::OfTheApp { writes_to: Some(folder) }`. Before, it was an `Extract` of all entries of a cabinet, with a conflict policy that nobody reads.

## Two examples from the archive manager

### 1. A zip that says two names for one entry (`cdlh.zip`) is listed

`Listed`, `OwnHeaders { compared, differ }`, then **`ArchiveFindings { own_headers: Compared { …, end: Finished } }`**, then `Finished`. The store keeps the findings with the job and applies them when the job ends, by the code that is there today.

| | What a person sees | What changes |
|---|---|---|
| KDE, GNOME | the notice over the rows, the mark on the row, the line in Properties | nothing: they read `StoreView::own_headers`, whose type and values stay |
| macOS, Windows | what their plans have for the same facts; no realiser shows them yet | nothing |
| A script | the store's `own_headers`, with its end | nothing. A reader of `diogenes-job --events json-lines` finds it on the line `ArchiveFindings`, not inside `Finished` |

If the worker dies while it ends, `WorkerDied` has no report, so today how the comparison ended is lost, and of an extraction all that it met. What was said in an event is kept. A test on the clone holds that (`what_was_found_outlives_the_worker`).

### 2. A file is added to an open archive (M5.A)

The engine replaces the archive, and says `ArchiveFindings { archive: Some(fingerprint) }` before the job ends.

| | What the fingerprint is for |
|---|---|
| macOS | `NSDocument.fileModificationDate`, which AppKit's saving "uses … to warn the user when the on-disk representation of an open document has been modified by something other than the current app" ([Apple](https://developer.apple.com/documentation/appkit/nsdocument/filemodificationdate)). `0008` amendment 17 already says that the realiser gets it "as document state in the store, not by reading `JobEnd`". The event comes first, so the state is there when the end is heard |
| Windows, KDE, GNOME | no such property in our plans. The store has the archive's new identity without asking the disk |
| The gallery, on KDE | it never says the event, and has no field to leave empty |

This is why it has to be ruled *before* M5.A: that package is the first to write `archive`, and it would write it into the type that every app must fill.

### The same cut on each platform

The motion left macOS and Windows unverified. I looked them up.

| | Generic | The domain's own |
|---|---|---|
| macOS | `NSProgress`: unit counts, cancel, pause, a description | `userInfo`, "a dictionary of arbitrary values", and separate properties for files ([Apple](https://developer.apple.com/documentation/foundation/progress)) |
| Windows | `IProgressDialog`: "a generic way to show a user how an operation is progressing", in "application-defined" values ([Microsoft](https://learn.microsoft.com/windows/win32/api/shlobj_core/nn-shlobj_core-iprogressdialog), [SetProgress64](https://learn.microsoft.com/windows/win32/api/shlobj_core/nf-shlobj_core-iprogressdialog-setprogress64)) | `IOperationsProgressDialog::SetOperation`, for the shell's operations ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ioperationsprogressdialog-setoperation)) |
| KDE | `KJob`; "Subclasses should define error codes starting at" `UserDefinedError` ([kjob.h](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.h)) | KIO's classes |

I found no counterpart to cite for GNOME. None of these is a reason by itself. They show that no platform's own surface for a job needs a domain's fact in the generic report.

## Found by building, and not by reading

The motion says of rows: "`archived: None` is allowed already". It is, and it is not enough:

- **The size column would be empty.** A column shown by `EntryFact::Size` is not read from the row's cells but from the archive's `EntryCheck` (`ColumnPlace::Size` in `collection/table.rs`). `EntryPresentation::assert_covers` panics if a column has no fact. So an app has to be able to say "as given".
- **The rows would not be counted.** `archived: None` means "a folder that no entry stands for". `ListedEntries` leaves such rows out, and `is_listed` is `false` for them. A row of the app's needs a mark of its own.

A person who opens the first real second app would have met both, with much more built on the store. That is the case for doing it now: *the store cannot be believed to be a library's until something that is no archive has gone through it.*

## The strongest objections

**"The ruling said: do Deferred 1."** It did, and this departs from the letter; the ruling should amend `0012` openly and not call it compliance. But Deferred 1's condition is an app that "needs an archive-model value to drive a job view". When the report has moved, the gallery needs none, not even by `Default`. The generic half of `Completed` (report and `JobAccount`) is then in `diogenes-job-model`, as Deferred 1 wanted.
What is left is to move six variants and add a second enum. 57 Rust files name a variant of `JobEvent`. The store would go on matching both enums, because `0003` A14 and `0012` E3 keep its edges. One gain is real: a second app would lose its edge to `diogenes-job-proto`. That is worth having when such an app ships.

**"An end told in two pieces."** Yes. The order is fixed by the one FIFO of C5.2, and the pieces say different things: what the job *did*, and what it *learnt of an archive*. A death between them loses less than today, since the first piece survives. The cost falls on whoever reads only `Finished` in the JSON lines. The motion found no such reader in the repository, and the format has no promise between builds (`diogenes-job-model`, crate documentation).

**"Rows guessed from invented shells will be wrong for a real app."** The parts are not guessed: a path, whether it is a folder, and cells of the types that columns are already declared with. What *would* be guessed is how such a row is given to a job, so I leave it out. `DerivationWorkers::resolve` gives no entry for these rows. The first app that needs it brings the case.

**"Nobody uses the gallery."** Nobody uses a test. `0004` D7 says that a feature "the gallery cannot exercise with invented data is not app-independent". It says so of realisers, but the reason is no different for a store that `0011` gives a trait for any application. `VISION.md` calls the abstraction the experiment and the archiver its vector.

**"(e): the wire was too tight."** `own_headers` arrived in every app's report one day after the wire was laid, and amendment 19 read the rule so that it was no breach. The wire found what it was laid for; to loosen it now is to change a check because it found something.

## What it costs

- 21 source files, +194 and −111 lines, and one new file of 35 lines; 11 test files, +89 and −49, two of them transcripts. More on top: the prototype re-exported the report from `diogenes-job-proto`, and `xtask layout --check` refuses that (`0012` E1), so the imports of up to 35 Rust files have to change as well.
- **The archiver gets two arms for a kind of work that it never states.** One is an `unreachable!`. That is a wart, and the smaller one: today the app without archives states an extraction.
- A row of the app's still occupies the archive's address columns in the table (32 bytes). For the gallery that is nothing. An app with a million rows may want them optional.
- `Failed` and `WorkerDied` stay archive-typed, and `NotStarted` stays the gallery's way round, as C5.5 permits.

## Answers to the motion's list

1. Tripped. Amendment 19 is to say so, and lose "so Deferred 1 was not needed".
2. In `JobEvent::ArchiveFindings`. A script in the store sees what it saw; `0037` items 4.6 and 5.4 are amended to name the event.
3. In part: the report moves. The variants, the second enum and a generic `Failed` stay deferred. **A second app that ships** settles them.
4. They stay.
5. Yes, by the types above. For such work and rows there is no `EntryRef`, no seal, no `list_again` and no session facts; the store answers `None`.
6. Falls away: no program uses `diogenes_store::testing`. `ARCHITECTURE.md` can say "takes an app's own rows and work; knows archives by three named edges".
7. Cargo for the report, `xtask layout --check` for the four names.
8. **`archive:/…`:** only where the document is an archive; otherwise the document's own address. The realiser cannot know which, so `KdeNameTakenPlan` has to say it. `DocumentKindDeclaration` has no field today that says "is an archive", so the definition or the KDE rules must gain one; I have not designed it. **`diogenes:`** becomes `AppDefinition::component`. **Icons:** `0002` D9 stands.
9. One package, before M5.A. M5.A then adds its kinds of work and writes `archive` where it belongs.

## What was run

On the clone, with `cargo test`: `diogenes-job-model`, `-job-proto`, `-job-engine`, `-job-host`, `-job` and `archiver-core` pass (511 tests), and `diogenes-store` passes. At first four tests failed, all of which list what the wire holds: the two "every type has a sample" tests and two transcripts. I brought those up to date.
In two tests of the host I dropped the assertion about own headers instead of moving it (`scale.rs`, `many_folders.rs`); the real package should move them.
The gallery's test program passes under `headless-run --desktop kde`, all eleven cases, with no `testing` and no `Extract` in it. One case failed first: it expects the order that the dates made by `testing` happen to give, so I gave the shells those dates.

**Not run:** `verify`, the archiver's KDE and GNOME programs, anything on macOS or Windows, and any measurement of speed or memory. `xtask layout --check` fails on the re-export named above. The patch is `/tmp/claude-0/s/696068242576/scratchpad/litigation/40for-prototype/prototype.patch`, and not in the repository.
