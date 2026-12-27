# Motion 40 — An app without archives: which part of a job's events and outcome is generic, and does the store take that app's rows and work?

(Raised by M3.I's gallery (`docs/milestones/m3/kde.md`, "The gallery"; `0012` amendments 19 and 20) and by the second reading of M3, which finds that a wire laid by `0012` has tripped.
It comes first of the motions of that reading: a ruled rule is broken in the tree today. Due before M5.A, which gives the archiver a second kind of long job and is the first to write one of the two fields in question.)

## Question
*The gallery "Shell Cabinet" knows nothing of archives. To end a job it needs a `JobCommitReport` with two archive facts in it; to start one it has to say `Extract`; to show a row it has to borrow a function that the store keeps for tests.
What of a job's events and outcome is generic and moves away from the archive's types, and does the store take rows and jobs from an app without archives now, or only when somebody wants a second real app?*

It needs lasting shape: the wire between app and worker, the store's messages, and what every later kind of job (add, delete, test) is written into.

## What the code does (read, at commit `ece0cca`)

### The wire that has tripped
`0012` C5.5: the gallery "has no edge to `diogenes-archive-model`. The day that test needs such an edge, **or needs `Default::default()` in a field of an archive-model type to compile**, the remedy is under 'Deferred' 1 and is not to add the edge."

- The gallery has no such edge (`crates/diogenes-kde-gallery/Cargo.toml`).
- It builds `JobCommitReport { entries_left_out: …, ..JobCommitReport::default() }` (`played_job.rs:230`), and `JobCommitReport::default()` for a cancelled job (`:108`).
- Of the fields filled that way, `archive` is an `Option<JobArchiveFingerprint>` and `own_headers` an `ArchiveOwnHeaders` (`crates/diogenes-job-proto/src/outcome.rs:71`, `:75`). Both types are of `diogenes-archive-model`.

`0012` amendment 19 says "C5.5 is built" and "no field of an archive type is written". The second is true and is not what the rule asks. That the default is asked of the whole and not of each field is a matter of spelling. **The wire has tripped.**
It has done what it was laid for: `own_headers` came with `6829fb1` on 2026-12-26, a day after the ruling, when `0037` put a new archive fact into the type that every app's job must carry.

### Who uses the two fields

| | Written by | Read by |
|---|---|---|
| `archive` | nobody yet: the ledger leaves it to `Default` (`pipeline/ledger.rs:119`). M5.A is to (`0008` A7) | nobody |
| `own_headers` | the ledger, for a listing and for whatever an extraction read | `hear_of_own_headers` in the store (`job_flow/listed.rs:120`), and the log |

Neither is read by a realiser.

### What else of the archive is in the way
- **The end:** `JobOutcome::Failed` holds a `JobError`, and `JobEnd::WorkerDied` an `Option<BackendCandidate>` and an `Option<EntryPath>`. The gallery goes round both with `JobEnd::NotStarted`, which `0012` calls "a small dodge" and permits.
- **The events:** of the twelve variants of `JobEvent`, five carry archive types (`Planned`, `Entries`, `Listed`, `OwnHeaders`, `BackendProbed`), and `Diagnostic` and `Finished` have some inside. `Hosted`, `StateChanged`, `Progress`, `PromptRaised`, `PromptWithdrawn` have none.
- **Work:** `JobWorkKind` is `List { reading: ArchiveReadingChoice }` or `Extract { entries, destination, conflicts }` (`crates/diogenes-store/src/application.rs:562`). The gallery lends by an `Extract` (`application.rs:59`). Of an `Extract` the store itself reads one field, the destination (`job_flow/mod.rs:159`).
- **Rows:** `DerivationRequest::Ingest` takes a `JobEntryBatch`, which is `Vec<EntryRecord>`. The gallery calls `diogenes_store::testing::entry_record` in its *program* (`cabinet.rs:16`, `:138`), and its shells have sizes and dates made up from their number, and a CRC-32.
- **What is inside is nearer to generic than its door.** `EntryListing::add` turns a record into an `EntryRow` of cells (`StoredCellValue`), a name, a parent and an optional archive address (`collection/listing.rs`, `collection/table.rs`). `archived: None` is allowed already. Snapshots, sorting, filtering and selection see cells alone.
- **Names only:** `JobWork::archive` and `StoreJobState::archive` are a `DocumentLocation`, which is not an archive's type.

### What `0051` left
- KDE's question about a taken name shows `archive:/…/periwinkle 2.jpg` as the source of a photograph (`crates/diogenes-realise-kde/src/prompt/job.rs:23`).
- `diogenes:` begins what KDE's realiser writes to stderr, whichever app it is (`wording.rs:84`, `collection/adapter.rs:152` and `:501`).
- `SemanticIcon` has eight members chosen for an archiver (`crates/diogenes-ui-hints/src/icon.rs`): "Throw Away" in the gallery has the icon of a package.

## What has been ruled
- **`0012` C5.5**, above. **C5.2:** one `JobEvent`, one FIFO. **C5.4:** "This record does not make the store archive-free and does not pretend to". **E3:** the store's three edges into the engine's data are allowed by name.
- **`0012` Deferred 1**, the ruled remedy: "if either needs an archive-model value to drive a job view, move 0008 §3's generic variants (`Hosted`, `StateChanged`, `Progress`, `PromptRaised`, `PromptWithdrawn`, `Finished`) and a generic outcome into `diogenes-job-model`, and make the archive variants a second typed enum in `diogenes-job-proto` (the opposition's `ArchiveJobReport`, typed, not erased)."
  "What the losing side got right" adds that a second app "cannot use the store's job plumbing without `diogenes-job-proto` in its closure … a real second domain would not want it".
- **`0012` "Why"** refused the opposition's mechanism: a `Box<dyn Any>` through the store and two FIFOs that must keep one order. **"Revisit if"**, last line: if the store becomes generic over the app's domain, C5's edges are to be re-read.
- **`0004` D7:** "A realiser feature the gallery cannot exercise with invented data is not app-independent." It is said of the realiser and not of the store.
- **`0003` A14, `0007` D5** give the store `EntryRef`, `EntryRecord`, the seal and the session's facts.
- **`0033`** put the account of a job into `diogenes-job-model`, "no proto and no archive type, so 0012 E5 holds". So the half of an outcome that a person hears of is generic already.
- **`0037`** wants the outcome of the comparison to be seen from the job's end, "for the log and for scripts".
- **`0041` item 1** ruled `archive` for a source that KDE has no worker for: "an English word and nobody's name". **`0002` D9** rules that icons are a closed enum. **`0051`** left all three of its leftovers to this ruling.
- **The owner**, in `VISION.md`: "What should this app actually *do*? It's not important, really, it's just a vector for this experiment." And of the abstraction library: "it should have its *own* abstraction library". `0019` says nothing on a second app.

## What the platforms do
Looked up on 2026-12-27; also in `docs/research/kde.md`, "What a job is to KDE's libraries".

| | |
|---|---|
| **A job is generic below, and the domain adds to it.** | KDE's `KJob` is in KCoreAddons and knows of units (`Bytes`, `Files`, `Directories`, `Items`), a description of a title and two labelled fields, an error number and a text, and no more ([kjob.h, 6.33.0](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.h#L122)). What a *copy* learns is in KIO's own classes on top. That is Deferred 1's cut |
| **The source of a taken name is a URL, whatever it is.** | `KIO::RenameDialog` shows `src.toDisplayString()` under "Source" ([renamedialog.cpp, 6.33.0](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp#L435)). A copy gives a file's own address |
| **Ark, with no worker for a type, writes its own name.** | `sourceUrl.setScheme(QStringLiteral("ark"))` ([queries.cpp, master](https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/queries.cpp)) |
| **Whose name a log line has.** | GLib: "it is recommended that they are the application or library name"; libraries should set one so that their messages "can be differentiated from messages from other libraries and application code" ([gmessages.c, main](https://gitlab.gnome.org/GNOME/glib/-/blob/main/glib/gmessages.c)). So the library's own name in a log *domain* is right |

macOS' `NSProgress` and Windows' progress interfaces were not looked up: not verified.

## The options

### (a) Mend the wire, and nothing else
The two fields leave `JobCommitReport`. **A trap:** they may not become a field of `JobOutcome` in its place, or the gallery has to fill that one. They go where an archive's job says things and another's does not:

```rust
// diogenes-job-proto/src/event.rs. At most once, before `Finished`.
JobEvent::ArchiveFindings(JobArchiveFindings)
pub struct JobArchiveFindings { pub archive: Option<JobArchiveFingerprint>, pub own_headers: ArchiveOwnHeaders }
```

`JobCommitReport` is then four numbers, and may move to `diogenes-job-model`.

- **Costs:** the ledger's two reports, the engine's end, `hear_of_own_headers`, what `diogenes-job --events json-lines` prints, the round-trip tests; `JobCommitReport` is named in 33 files, most of which use `Default` and do not change. The archiver's behaviour stays.
- **Gives:** the rule holds again, for the price of one event, before M5.A writes `archive`.
- **Strongest objection:** an end is now told in two pieces. A worker that dies between them leaves one, and `0037` wanted the comparison's outcome *in* the end so that a script reads one thing. And it is not the remedy that was ruled: the wire was to fetch Deferred 1, not to be laid again a little further off.

### (b) Deferred 1 whole, as ruled
`diogenes-job-model` gets the six generic variants and an outcome of its own (`Completed { report, account }`, `Cancelled`, `Failed(JobFailure)`); `diogenes-job-proto` keeps `ArchiveJobReport`, a second typed enum; the wire carries either, in one order.

- **Costs:** 57 Rust files name a variant of `JobEvent`, 39 of them tests. Store, host, engine and worker change together. The typed `JobError` has to arrive before the generic `Failed`, or the log loses it.
- **Gives:** the dodge with `NotStarted` goes, a second app needs no `diogenes-job-proto`, and what was ruled is done.
- **Strongest objection:** the store goes on matching both, for its edges stay (`0003` A14). So this moves names between crates for an app that nobody has asked for, while three milestones change the same files.

### (c) Open the store's two doors to an app of another kind
Beside the archive's, not in place of it, and with (a) or (b):

```rust
// diogenes-store
JobWorkKind::OfTheApp { writes_to: Option<JobWirePath> }        // the store keeps and shows it; the executor knows what it is
DerivationRequest::IngestRows { basis, listing: JobId, rows: Vec<CollectionRow> }
pub struct CollectionRow { pub path: String, pub is_folder: bool, pub cells: Vec<(ColumnId, StoredCellValue)> }
```

- **Costs:** an arm in `record_job` (`job_flow/mod.rs:159`), one wherever an app matches its own work, a second way into `EntryListing::add` that skips the record. Such a row has no `EntryRef`, so `DerivationWorkers::resolve` cannot give it to a job, and `EntryId` has to do.
- **Gives:** the gallery stops saying what is not so: a job that lends says that it is the app's, and a shell has the size that it has. `diogenes_store::testing` leaves a program. "The store is a library's" is then shown and not claimed.
- **Strongest objection:** two ways in for one thing, one of them used by a gallery alone. A row type guessed from invented shells will be wrong for the first real app, and will have been kept up until then.

### (d) A store that is generic over the app's records and work
`Store<A>` with `A::Record`, `A::Work`, `A::Report`. It is what `0012`'s last "Revisit if" speaks of, and the only one that takes the edge `store → archive-model` away.

- **Strongest objection:** `0001` D2.2 and amendment 16 keep realisers and plans free of the app's type; every realiser would have to be spared it by hand. The largest change of all, for no app.

### (e) Say that the wire was too tight
C5.5's sentence is changed to "names a type of `diogenes-archive-model`", and nothing else.

- **Strongest objection:** then `own_headers` was the first of many, and nobody can say what would trip it. A check is changed because it found something.

### The three leftovers of `0051`
They do not depend on (a) to (e), but for the first.

| | Choice |
|---|---|
| `archive:/…` | (i) as `0041` ruled, for everything; (ii) that word only where the document is an archive; for others the address of the document itself, or the name alone. The realiser may not know which, so KDE's plan has to say it, from the document's kind; (iii) the app's own `component`, as Ark does, which `0041` refused |
| `diogenes:` on stderr | **mend, no litigation:** the prefix is `AppDefinition::component`. The log *domain* on GNOME may stay the library's, by GLib's own advice |
| `SemanticIcon` | leave it to `0002` D9: a member is added when an app needs one, and four tables then do not compile until they answer. A ruling need only say so |

## Proposition (a strawman, written to be attacked)

**Options (a) and (c), now and before M5.A; (b) and (d) not until a real second app exists.** An archive's facts leave `JobCommitReport` and are said in an event of their own, so that every type an ending needs is made without a word about archives, and C5.5 stands as it is written, held by a check that the gallery's sources ask for no `Default` of a type that contains an archive's.
The store takes work and rows that are the app's own, by one variant and one request beside the archive's, and the gallery uses both, so that nothing in it pretends to be an extraction or a zip. The rest of Deferred 1 is a move of names that frees no edge, and stays deferred, with "a second app that ships" as the event that settles it.
`archive:/…` is kept for documents that are archives, and KDE's plan says so.

The advocate against may champion (b), as the remedy that was already ruled, or (a) alone, or (e), and has to say what the gallery then proves.

## What a ruling must decide
1. Whether C5.5's wire has tripped, and what amendment 19 is to say.
2. Where `archive` and `own_headers` go, and whether a script still learns from one thing how the comparison ended (`0037`).
3. Whether Deferred 1 is done, in part or whole; and if in part, what is left of it and which event settles that.
4. Whether `JobEnd::Failed` and `WorkerDied` stay archive-typed, with `NotStarted` as the gallery's way round.
5. Whether the store takes an app's own work and rows, by which types, and what then has no meaning for them (`EntryRef`, the seal, `list_again`, facts of a session).
6. If it does not: how the gallery gets its rows without the store's test module, or that it may use that; and what `ARCHITECTURE.md` then calls the store (known unknown 14 is about this).
7. How the wire is checked from now on: by a person who reads, or by `xtask layout --check`.
8. The three leftovers, a line each.
9. When, and against which packages: M5.A and M4.A touch the same files.

## Things the advocates should weigh
- A gallery was built to find just this, and found it. If it may be told that it does not count, what was it for? On the other hand, nobody will ever use it, and it can be made to need anything.
- "The app is the vector; the abstraction is the experiment." Does that ask for a store without archives, or for realisers without them? `0004` D7 says the second.
- `JobWorkKind` gets add, delete and test in M5.A in any case. Is a variant for "the app's own" cheaper before that, or after?
- What is the rule for the *next* archive fact that wants to be told at a job's end? Under (a) it has a place that no other app sees. What stops somebody from putting it into the report again?
- The store's other archive words (`session_facts`, `own_headers`, `contents_doubt`, `deadly_backends`) are asked and not demanded: an app without archives gets `None`. Is that good enough for good?

## Meanwhile
As built. Nobody sees a fault: no person uses the gallery and the archiver is served well. No new archive fact goes into `JobCommitReport`, `JobAccount` or `StoreJobEnding` until this is ruled. The sentence "so Deferred 1 was not needed" in amendment 19 is not to be relied on.

## Not checked
Nothing was built or run, and none of the types above was compiled. Whether anything outside this repository reads `diogenes-job`'s JSON lines is not known; none was found inside it. Whether `EntryListing` can take rows without a record at the cost claimed was read and not tried. The counts of files are `git grep` at `ece0cca`.
