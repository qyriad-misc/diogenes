# Decision 0007: Archive backends — three roles, an ordered chain resolved by opening the archive, the listing's backend pinned, declared offers as an upper bound

## Status

Decided 2026-12-24; litigated (briefs: `briefs/07-for.md`, `briefs/07-against.md`).
Outcome: **synthesis**. The spine is the opposition's: selection is an ordered,
overridable candidate chain resolved by *opening this archive* in the worker; the backend
that produced a listing is pinned to every entry-addressed job on it; platform facilities
are typed by role. From the proposition's brief come the declared per-format capability
table (kept, as an upper bound), the self-test and health ledger, the carry-over rewriter,
and the rule that a conformance fixture stands behind every claim. The motion's "scored
preference" was defended by neither side and is rejected.

Decisions 0003, 0006 and 0008 bind and are not contradicted. Four additive refinements
are asked of 0008's contract; they are listed under "Consequences". Decisions 0001 and
0005 landed while this was being judged; neither says anything about backends.

## Decision

Names are provisional on motion 09; shapes and dependency rules are not. Every type is
`Debug`; every type that is not a trait object is also `Clone + Serialize + Deserialize`.

### D1. Three roles, not one `Backend`

| Role | What it is | v1 members |
|---|---|---|
| **`ArchiveBackend`** (entry-level) | opens an archive into a session that can list and read entries; may create and rewrite | floor, compiled in everywhere: `rust-zip`, `rust-tar` (then `rust-7z`). Discovered: `libarchive` (dlopen; Linux, and macOS outside the App Store), `kde-kio-archive` (read-only) |
| **`ArchiveOperationDelegate`** | a platform facility that performs a whole verb and cannot be asked about entries | `gnome-autoar` (dlopen), `macos-ditto` (subprocess), `windows-tar-exe` (subprocess; extract-all only) |
| **`DestinationApplier`** | platform semantics applied to staged files, whoever decoded them | `MacosAppleDoubleMerge`, `MacosQuarantinePropagation`, `WindowsZoneIdentifierPropagation`, `UnixModeAndXattrApply` |

Not built: a KArchive backend (same decoder as the KIO workers, no capability gain, and it
mishandles two of the four disagreement fixtures: see "What was checked"); GVfs `archive://`
(deprecated, off by default); File Roller over D-Bus and `IFileOperation` (both bring their
own UI and leave the job's kill-able process tree).

### D2. Capability vocabulary: declared offers bound, session facts decide

Two layers, deliberately different types, because they answer different questions.

```rust
// ---- data crate (serde + std only) -----------------------------------------
pub struct BackendId(pub String);                 // 0008's name. "rust-zip", "libarchive", "kde-kio-archive", …
pub struct ArchiveDelegateId(pub String);         // "gnome-autoar", "macos-ditto", "windows-tar-exe"
pub enum   BackendCandidate { Backend(BackendId), Delegate(ArchiveDelegateId) }
pub struct BackendBuildIdentity { pub version: String, pub loaded_from: Option<JobWirePath>, pub codecs: Vec<String> }
                                                  // Rust backends: the app build id. libarchive: archive_version_details() + path

pub struct ArchiveFormat { pub container: ArchiveContainer, pub filters: Vec<ArchiveStreamFilter> }   // Tar + [Zstd]
pub enum ArchiveContainer { Zip, Tar, SevenZ, Rar, Cpio, Ar, Iso9660, Cab, Xar, Lha, AppleArchive, RawStream, Other(String) }
pub enum ArchiveStreamFilter { Gzip, Bzip2, Xz, Lzma, Zstd, Lz4, Lzip, Compress, Other(String) }
pub enum ArchiveVerb { List, ReadEntries, ExtractAll, Create, Rewrite, Test }

/// DECLARED, per backend build and format, without touching an archive. An UPPER BOUND:
/// `false`/`None` is a promise that it cannot; `true`/`Some` means "may: ask the session".
pub struct BackendFormatOffer {
    pub format: ArchiveFormat,
    pub list: bool,
    pub read: BackendReadOffer,                   // None | SequentialOnly | IndexedPossible
    pub create: Option<BackendCreateOffer>,       // { methods, levels, zip64, encryption_write: Vec<ArchiveEncryptionScheme> }
    pub rewrite_carrying_over: bool,              // unchanged entries copied without re-encoding them
    pub encryption_read: Vec<ArchiveEncryptionScheme>,   // ZipCrypto, WinZipAes, SevenZAes, Rar5Aes, EncryptedHeaders, …
    pub stored_names: BackendStoredNameOffer,     // Raw | DecodedOnly
    pub name_encoding_override: bool,             // can be told "names are Shift-JIS" at open
    pub reports: EntryMetadataSurface,            // facets it can report
    pub stores:  EntryMetadataSurface,            // facets its writer can store
}
pub struct EntryMetadataSurface(pub Vec<EntryMetadataFacet>);
pub enum EntryMetadataFacet { UnixMode, UnixOwner, Symlink, Hardlink, SpecialFile, Xattrs, AppleDouble, NtfsStreams,
                              DosAttributes, ModifiedTime, CreatedTime, AccessedTime, SubSecondTime, Comment, Checksum }

/// OBSERVED, about one opened archive. Travels in the job's resolution record; feeds 0008's JobPlanFacts.
pub struct ArchiveSessionFacts {
    pub format: ArchiveFormat,
    pub independence: EntryIndependence,          // 0008's enum, stated per ARCHIVE (a 7z is solid or it is not)
    pub modifiability: ArchiveModifiability,      // CarryOverRewrite | None { because: String }
    pub encryption: ArchiveReported<ArchiveEncryptionExtent>,   // NoEntries | SomeEntries | Headers
    pub methods: Vec<ArchiveMethodUse>,           // { method, entries: u64, readable_here: bool }
    pub anomalies: Vec<ArchiveAnomaly>,           // DuplicateNames { count }, LocalNameDisagrees { ordinal },
                                                  // PrependedData { bytes }, OpenedLeniently { refused_by, text }
    pub apple_double: ArchiveAppleDoublePresence, // None | Sequestered | Inline   (from the model's classifier, D6)
    pub reports: EntryMetadataSurface,            // what THIS session reports
}
```

Uses of the declared offer, and only these: (1) skip a candidate that promises it cannot do
the verb, with `BackendRefusal::NotOffered` recorded; (2) choose a writer when creating,
where there is no archive to open; (3) static artifacts: a format is `Editor` in the macOS
`Info.plist` (0006) iff some *floor* backend declares `rewrite_carrying_over` for it;
(4) the "backends" page. Everything about an existing archive (what is enabled on the
document, the execution plan, "opening an entry costs a full pass") comes from
`ArchiveSessionFacts`, which the store holds as small state after the `List` job.

"Preserves X" is three facts and only one is the backend's: the format can store it; the
session reports it (`reports`); a `DestinationApplier` can apply it on this destination.

### D3. Traits (blocking; run inside `run_job`)

```rust
pub trait ArchiveBackend: Debug + Send + Sync {
    fn id(&self) -> BackendId;
    /// Finds and loads the facility. Reads no archive bytes. Under the job host (0008).
    fn presence(&self) -> Result<BackendPresence, BackendRefusal>;   // { build, offers: Vec<BackendFormatOffer>, code: Rust | Foreign }
    /// The probe that counts: evidence about THIS file.
    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext)
        -> Result<Box<dyn ArchiveSession>, BackendRefusal>;
    fn create(&self, sink: &ArchiveSink, options: &ArchiveCreateOptions, cx: &JobStageContext)
        -> Result<Box<dyn ArchiveWriter>, BackendRefusal>;           // default: Err(NotOffered)
    /// Embedded fixtures per offered format: open, list, read one entry, compare; for `create`
    /// offers, write then read back with a floor backend.
    fn self_test(&self, cx: &JobStageContext) -> BackendSelfTestReport;
}

pub trait ArchiveSession: Debug + Send {
    fn facts(&self) -> &ArchiveSessionFacts;
    /// Every record of the archive, in this backend's order, exactly once. No folding, hiding or synthesis.
    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext)
        -> Result<ArchiveListingSeal, ArchiveError>;
    /// Any entry, any order, repeatedly. `None`: this session, on this file, cannot.
    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader>;
    /// A second handle for 0008's PerEntryFanOut (one per worker thread).
    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError>;
    /// One forward pass in archive order. Every session can do this; it uses the session up.
    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError>;
    /// A writer into `sink` that can copy this session's entries without re-encoding them.
    fn begin_rewrite<'s>(&'s mut self, sink: &ArchiveSink, options: &ArchiveCreateOptions, cx: &JobStageContext)
        -> Result<Box<dyn ArchiveRewriter + 's>, BackendRefusal>;    // default: Err(NotOffered)
}
pub trait ArchiveIndexedReader: Debug + Send {
    fn open_entry(&mut self, entry: &EntryRef, secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, ArchiveError>;
}
pub trait ArchiveSequentialReader: Debug + Send {
    /// The previous entry's data becomes unreadable when this is called. That is the format, stated in the signature.
    fn next_entry(&mut self, secrets: &ArchiveSecrets) -> Result<Option<(EntryRecord, &mut dyn Read)>, ArchiveError>;
}
pub trait ArchiveWriter: Debug + Send {
    fn add(&mut self, meta: &EntryMetadata, data: &mut dyn Read, cx: &JobStageContext) -> Result<EntryWritten, ArchiveError>;
    fn finish(self: Box<Self>) -> Result<ArchiveWriteReport, ArchiveError>;   // both reports name every facet NOT stored
}
pub trait ArchiveRewriter: ArchiveWriter {
    fn carry_over(&mut self, entry: &EntryRef) -> Result<(), ArchiveError>;
}

pub trait ArchiveOperationDelegate: Debug + Send + Sync {
    fn id(&self) -> ArchiveDelegateId;
    fn presence(&self) -> Result<ArchiveDelegatePresence, BackendRefusal>;
    fn offers(&self, verb: &ArchiveWholeVerb) -> Result<ArchiveDelegateTerms, BackendRefusal>;
    /// Writes only inside 0008's staging directory. The engine, never the facility, commits.
    fn run(&self, verb: &ArchiveWholeVerb, staging: &JobStagingPlan, cx: &JobStageContext)
        -> Result<ArchiveDelegateReport, ArchiveError>;
}
pub enum   ArchiveWholeVerb { ExtractAll { archive: JobWirePath, format: ArchiveFormat },
                              Compress { inputs: Vec<JobWirePath>, format: ArchiveFormat, options: ArchiveCreateOptions } }
/// What the job contract gives up by delegating. Emitted as a JobDiagnostic, never implied.
pub struct ArchiveDelegateTerms { pub progress: ArchiveDelegateProgress,   // Bytes | Entries | Indeterminate
                                  pub cancel:   ArchiveDelegateCancel,     // Cooperative | KillOnly
                                  pub prompts:  ArchiveDelegatePrompts }   // Routed | OwnUi | Unavailable

pub trait DestinationApplier: Debug + Send + Sync {
    fn id(&self) -> DestinationApplierId;
    /// Once per job: read what the SOURCE archive carries (quarantine xattr, Zone.Identifier).
    fn prepare(&self, archive: &JobWirePath, cx: &JobStageContext) -> Result<DestinationApplierPlan, ArchiveError>;
    /// Per staged file, before commit. Returns what was applied and what could not be.
    fn apply(&self, plan: &DestinationApplierPlan, staged: &Path, entry: &EntryMetadata,
             companions: &mut dyn DestinationCompanionSource) -> Result<Vec<DestinationApplied>, ArchiveError>;
}
```

- Sequential is the universal shape and indexed the optional richer one: a tar.zst session
  returns `indexed() == None`; a solid 7z returns `Some` with `independence: SolidBlocks`,
  and 0008's planner picks `SequentialDecode` from the fact.
- **No in-place editor trait in v1.** 0008 makes Add and Delete "always `WholeArchive`":
  they are `open` (pinned) → `begin_rewrite` into the staged archive → `carry_over` /
  `add` → `finish` → the engine's replace-rename. A document whose session reports
  `modifiability: None` has Add/Delete disabled, with the `because` shown. Decode-and-
  recompress through a different backend's writer is not offered in v1.
- `ArchiveSource` is a trait (`open_seekable()`, `local_path() -> Option<&Path>`, `len()`);
  v1 has only local files. A candidate needing a path refuses with `NeedsLocalPath`.
- `ArchiveSecrets` has a redacting hand-written `Debug`.
- **`rust-zip` must list every central-directory record.** `zip` 9.10.1's `ZipArchive`
  keeps one entry per name (verified), so the backend walks the central directory itself
  (or is its own container reader over codec crates). Acceptance: `dup.zip` lists 2
  entries with `DuplicateNames`; `cdlh.zip` reports `LocalNameDisagrees`.
- libarchive is always opened with explicit options, including `zip:mac-ext` **off**, so
  the entry set is the archive's own on every platform; AppleDouble is the applier's job.

### D4. Selection: an ordered chain, resolved by attempt, recorded

```rust
pub struct BackendRule {
    pub id: BackendRuleId,                        // "linux.rar.read", "macos.zip-appledouble.extract-all"
    pub when: BackendRuleScope,                   // platform / format / verb / facts-predicate, each optional
    pub order: Vec<BackendCandidate>,             // total order; the first that opens wins
    pub because: String,                          // mandatory; shown verbatim
    pub origin: BackendRuleOrigin,                // ShippedDefault < UserSetting < Automation < JobOverride
}
pub struct BackendExclusion { pub candidate: BackendCandidate, pub scope: BackendRuleScope,
                              pub because: String, pub origin: BackendExclusionOrigin }  // Rule(BackendRuleOrigin) | HealthLedger | Distribution

/// 0008's `JobSpec.backend`. Built WITHOUT touching the archive; executed in the worker during `Planning`.
pub enum BackendChoice {
    Chain    { rule: BackendRule, exclusions: Vec<BackendExclusion> },
    Pinned   { seal: ArchiveListingSeal, hand_off: Option<BackendRule>, exclusions: Vec<BackendExclusion> },
    Delegate { delegate: ArchiveDelegateId, rule: BackendRule, otherwise: Box<BackendChoice> },
}

/// The answer to "why was this backend used?".
pub struct BackendResolution {
    pub chosen: BackendCandidate,
    pub build: BackendBuildIdentity,
    pub facts: Option<ArchiveSessionFacts>,       // None for a delegate with no session
    pub passed_over: Vec<(BackendCandidate, BackendRefusal)>,   // in order, with the candidate's own text
    pub governed_by: BackendRule,
    pub hand_off: Option<BackendHandOff>,         // { from: ArchiveListingSeal, why: BackendRefusal, verified: u64 }
}
pub enum BackendRefusal {                         // candidate-level: the chain continues
    Absent { looked_for: String, error: String }, NotOffered { verb: ArchiveVerb, format: ArchiveFormat },
    NotThisFormat, Malformed { what: String, at: Option<u64> }, Unsupported(ArchiveFeature),
    SelfTestFailed { format: ArchiveFormat, failure: String }, Quarantined(BackendStrike),
    Excluded(BackendExclusion), NeedsWorkerIsolation, NeedsLocalPath,
    TermsUnacceptable { terms: ArchiveDelegateTerms, why: String },
}

/// Pure, no I/O, in the data crate: the UI process and automation call it to fill JobSpec.backend.
pub fn choose_backend(request: &BackendChoiceRequest, rules: &[BackendRule], exclusions: &[BackendExclusion],
                      known: Option<&ArchiveDocumentBackendState>) -> BackendChoice;
```

1. **One rule governs a resolution.** Highest `origin` wins; within an origin the most
   specific scope; then file order. Orders are never merged, so the explanation is always
   "this rule, this order, because …". Forbidding is a separate `BackendExclusion`.
2. **Resolution is attempt, in order, in the worker.** Sniff the format (magic first,
   extension as a hint); for each candidate: skip with a recorded refusal if excluded or
   `NotOffered`; otherwise emit `JobDiagnostic::BackendAttempting { candidate }` (flushed
   *before* the call, so the host can name the culprit in `WorkerDied`) and `open`. The
   chain continues on any `BackendRefusal`; it stops on an I/O error on the source, on
   cancellation, and on a password prompt. A later candidate accepting what an earlier one
   called `Malformed` adds `ArchiveAnomaly::OpenedLeniently`. If none opens, the error *is*
   the `passed_over` list.
3. **Pinning.** Every job that addresses entries of a listed document carries
   `BackendChoice::Pinned { seal }` and runs on the sealing backend. "Listing by one backend
   and extracting by another" is not something a rule can ask for.
4. **Hand-off is the one sanctioned mix, and it is verified.** If the pinned backend
   refuses the job (`Unsupported(method)`, build identity changed, quarantined, excluded by
   a `JobOverride`), the next candidate of `hand_off` may serve it, provided the selection
   is `EntrySelection::Refs` and every ref matches **exactly one** of the new session's
   entries on `EntryCheck` (D5). Otherwise the job fails with both views in the error.
5. **Delegates** are chosen by `choose_backend` from rules (whose `facts` predicate reads
   the document's known `ArchiveSessionFacts`), only for whole verbs. Terms with
   `prompts: OwnUi` are refused under `JobPromptRoute::Unattended`. A delegate that fails
   or refuses falls to `otherwise`, recorded. When a listing exists, the staged tree is
   reconciled against it before commit (expected relative paths and sizes, after applier
   claims); a difference is a prompt (interactive) or a failure (unattended), never a
   silent commit. Everything a delegate stages is vetted by the engine like any other
   staged tree (D6).
6. **Health.** The ledger lives with the host side, keyed by `(candidate, build)`:
   self-test reports and strikes. A `WorkerDied` after `BackendAttempting` is a strike
   against `(candidate, build, archive fingerprint)`: that archive is quarantined for that
   candidate at once; strikes on 2 distinct archives of one format quarantine
   `(candidate, build, format)`. A changed build identity or the user clears it. The UI
   side turns ledger state into `BackendExclusion { origin: HealthLedger }` in the spec; the
   worker does not read the ledger. A failed self-test excludes that candidate for that
   format; **an untested candidate is tried**: no open ever waits for a self-test. After a
   worker death a `List` job is re-requested automatically with the dead candidate
   excluded (bounded by the chain's length, each retry a diagnostic); other job kinds are
   not retried automatically.
7. **`JobKind::ProbeBackends`** runs `presence` + `self_test` for every registered
   candidate under the job host: once after the first window is up, and again when a
   recorded build identity no longer matches. It feeds the ledger, the "backends" page and
   automation; `diogenes-job --probe-backends --events json-lines` prints it.
8. **Foreign code needs the worker.** A candidate whose presence says `code: Foreign`
   refuses with `NeedsWorkerIsolation` when the job is hosted `InProcess`, unless a
   `JobOverride` rule names it.
9. **Inspectable and overridable.** `BackendResolution` is in every job's event stream and
   in the document's small state; automation exposes it on document and job objects and
   accepts a per-job override (`JobOverride` rule or exclusion). User rules are a data file
   in the config directory. Shipped defaults are one reviewed data file per platform.

Shipped default orders (v1). Reasons, as written in the rule files: *floor first* "raw
stored names, entry-independent access with a handle per worker, carry-over rewrite, the
same behaviour on four platforms, a memory-safe parser of untrusted input"; *libarchive
next* "reads formats the floor lacks; streaming, cannot carry over"; *kde-kio-archive
last* "decoded names only, one entry per name, each read re-opens through a KIO worker".

| Format | GNOME | KDE | macOS | Windows |
|---|---|---|---|---|
| zip | `rust-zip`, `libarchive` | `rust-zip`, `libarchive`, `kde-kio-archive` | `rust-zip`, `libarchive`¹ | `rust-zip` |
| tar, tar + floor codecs | `rust-tar`, `libarchive` | `rust-tar`, `libarchive`, `kde-kio-archive` | `rust-tar`, `libarchive`¹ | `rust-tar` |
| 7z | `rust-7z`², `libarchive` | `rust-7z`², `libarchive`, `kde-kio-archive` | `rust-7z`², `libarchive`¹ | `rust-7z`² |
| rar, cab, cpio, iso, lha, xar, tar + other codecs | `libarchive` | `libarchive` | `libarchive`¹ | none; offer *Extract all* via `windows-tar-exe` |

¹ excluded with `origin: Distribution` ("system libarchive ships no headers; treated as
private API") in App Store builds. ² once it passes the corpus.

Delegate rules shipped: macOS, `ExtractAll`, zip, `apple_double != None` → `macos-ditto`,
*until* `MacosAppleDoubleMerge` has matched `ditto`'s output on the corpus on a real Mac
(recorded in `docs/research/macos.md`); then the rule is deleted and `ditto` stays
selectable. Same for macOS `Compress` to zip with Mac metadata requested. `gnome-autoar`
and `windows-tar-exe` are selectable (and the latter is the offered action for formats
with no entry-level backend on Windows); no shipped rule prefers them.

### D5. Entry identity: backend-relative, sealed, checked

```rust
pub struct ArchiveListingSeal { pub backend: BackendId, pub build: BackendBuildIdentity, pub options: ArchiveOpenOptions,
                                pub archive: JobArchiveFingerprint, pub entries: u64, pub digest: u64 }
pub struct EntryRecord { pub ordinal: u64, pub metadata: EntryMetadata, pub check: EntryCheck }   // JobEntryBatch = Vec<EntryRecord>
pub struct EntryRef    { pub ordinal: u64, pub check: EntryCheck }          // ordinal in the SEALING backend's order
pub struct EntryCheck  { pub stored_name_hash: u64, pub size: ArchiveReported<u64>,
                         pub checksum: ArchiveReported<EntryChecksum>, pub data_offset: ArchiveReported<u64> }
pub enum EntrySelection { All, Refs(Vec<EntryRef>), OrdinalRanges(Vec<EntryOrdinalRange>),   // { first: EntryRef, last: EntryRef }
                          Predicate(EntryPredicate) }                                        // glob set, evaluated in the worker
```

- `stored_name_hash` and `digest` are FNV-1a 64 (a fixed function, never `DefaultHasher`):
  the hash over the stored name bytes (UTF-16LE bytes for wide names; the decoded string's
  UTF-8 when the backend gave only a string); the digest over each record's
  `(ordinal, check)` in listing order.
- The same backend build, on the same bytes, with the same `ArchiveOpenOptions`, must
  reproduce the same ordinals (corpus test per backend). This satisfies 0008's "identity
  must survive re-opening an unchanged archive". The worker verifies each `Refs` check and
  both ends of each range; a mismatch is `ListingNoLongerMatches`, never a guess.
- 0003's `EntryTable` maps `EntryId → EntryRef`; it may rebuild `check` from its columns.
- A cross-backend identity is not defined. Nothing in the design needs one except
  hand-off, which proves a bijection on `EntryCheck` for exactly the entries requested.

### D6. Names, metadata, destination names

```rust
/// `NotStored`: the archive holds no such fact for this entry (the format has no place for it, or this
/// entry omits it). `NotReportedByBackend`: it may be there; this backend did not say. Only the second is
/// a reason to prefer another backend. Neither is ever replaced by a default.
pub enum ArchiveReported<T> { Reported(T), NotStored, NotReportedByBackend }

pub struct EntryPath {                            // 0008's name (progress samples, WorkerDied.last_entry)
    pub stored: ArchiveReported<EntryStoredName>, // exactly as archived
    pub alternates: Vec<EntryAlternateName>,      // zip 0x7075 Unicode Path, pax `path`: { source, stored, used }
    pub decoded: String,                          // display and matching; '/'-separated; NEVER fed back to a backend
    pub decoding: EntryNameDecoding,              // { encoding, basis, lossy: bool }
    pub hazards: Vec<EntryPathHazard>,            // Absolute, ParentRef, Backslash, DriveLetter, Nul, EmptyComponent
}
pub enum EntryStoredName { Bytes(Vec<u8>), Wide(Vec<u16>), Utf8SameAsDecoded }   // 7z stores UTF-16LE; the third is a lossless shorthand
pub enum EntryNameDecodingBasis { FormatMandates, FlagSaysUtf8, ExtraField, ValidUtf8, Guessed { confidence: u8 },
                                  UserOverride, DecodedByBackend }

pub struct EntryMetadata {
    pub path: EntryPath,
    pub kind: ArchiveReported<EntryKind>,         // File | Directory | Symlink { target: EntryPath } | Hardlink { target: EntryPath } | Special(..)
    pub size: ArchiveReported<u64>,               pub packed_size: ArchiveReported<u64>,
    pub modified: ArchiveReported<EntryTimestamp>, pub created: ArchiveReported<EntryTimestamp>, pub accessed: ArchiveReported<EntryTimestamp>,
    pub unix: ArchiveReported<EntryUnixAttributes>,   // mode, uid/gid, owner/group names, each itself optional
    pub dos_attributes: ArchiveReported<u32>,
    pub method: ArchiveReported<EntryCompressionMethod>, pub encryption: ArchiveReported<EntryEncryption>,
    pub checksum: ArchiveReported<EntryChecksum>,
    pub xattr_names: ArchiveReported<Vec<String>>,    pub ntfs_stream_names: ArchiveReported<Vec<String>>,
    pub comment: ArchiveReported<String>,
}
pub struct EntryTimestamp { pub seconds: i64, pub nanos: u32,
                            pub precision: EntryTimestampPrecision,   // TwoSeconds | Second | Micros | HundredNanos | Nanos
                            pub zone: EntryTimestampZone }            // Utc | LocalUnspecified   (DOS time: 2 s, no zone)
```

- **Decoding is one shared function**, not each backend's habit:
  `decode_entry_name(stored, declared, override) -> (String, EntryNameDecoding)`. Default
  order for a zip name: a valid 0x7075 field; the UTF-8 flag; bytes that are valid
  non-ASCII UTF-8; an archive-wide detector guess; CP437 (APPNOTE D.2). Overridable per
  open (`ArchiveOpenOptions.name_encoding`). "Reopen names as…" re-decodes in the store
  from `stored` with no I/O; when `stored` is `NotReportedByBackend` it needs a re-list
  with a backend offering `name_encoding_override`, or is unavailable with the reason.
- **Companions are classified, not hidden**: `classify_entry_companion(&EntryPath) ->
  EntryCompanionRole` (`None | AppleDoubleSequestered | AppleDoubleInline | DsStore`) is a
  pure function in the data crate, used by the store (presentation: macOS does not show
  `__MACOSX/` as content) and by `MacosAppleDoubleMerge`. Backends never fold.
- **The entry path is not the destination name.** One pure function in the engine,
  `destination_name(&EntryPath, &DestinationNamingRules) -> Result<DestinationName,
  DestinationNameRefusal>`, with rules chosen from the *destination's* facts (platform
  default, refined by the device probe), so Windows and macOS rules are tested on Linux.

  ```rust
  pub struct DestinationName { pub name: OsString, pub changes: Vec<DestinationNameChange> }
  // ReservedDeviceName, TrailingDotOrSpace, ReservedCharacter(char), ControlCharacter, InvalidUtf8Replaced,
  // CaseFoldCollision, NormalisationCollision, LongPathPrefixed, StoredBytesUsedVerbatim
  pub enum DestinationNameRefusal { Absolute, ParentTraversal, DriveLetter, Nul, SymlinkEscape }   // never "fixed"
  ```

  Windows rules: `CON PRN AUX NUL COM1-9 COM¹²³ LPT1-9 LPT¹²³`, bare or before any
  extension, get a `_` prefix; `< > : " | ? *` and 1–31 become `_`; a trailing dot or
  space gets `_` appended; `\\?\` is used whenever the full path needs it. macOS rules:
  invalid UTF-8 is replaced (APFS refuses it); collisions are computed case- and
  normalisation-insensitively. Unix rules: the UTF-8 of `decoded`, unless decoding was
  lossy, in which case the stored bytes verbatim. Every change is a `JobDiagnostic`. Two
  entries mapping to one destination name is a conflict under `JobConflictPolicy`, naming
  both entries.
- **Appliers run on staged files before commit**, in a fixed order, for every backend and
  every delegate. Failure to propagate a security marker (quarantine, Zone.Identifier)
  fails that entry by default; a job override may accept unmarked output, loudly.

### D7. Isolation

Decided by 0008 and adopted whole: backends and delegates are blocking code inside
`run_job`, in the worker by default. How a candidate reaches its facility is its own
business, within these limits:

- **dlopen in the worker** (libarchive, gnome-autoar): hand-written bindings to the dozen
  functions needed; no link-time dependency, so absence is `BackendRefusal::Absent` and
  cross-compilation is unaffected.
- **The facility's own CLI as a child of the worker** (`ditto`, `tar.exe`): permitted.
  Payload flows facility → staging directory; no protocol of ours carries it, which is
  what 0008 forbids. The child must die with the worker and on cancel.
- **KIO** from the worker (QtCore/KIO core only), behind a blocking stage that owns its
  event loop on its own thread (0008 §1.1).
- **Not permitted in v1**: delegating to a D-Bus service that does the work in a process
  outside the job's tree.

### D8. Build order

M1: data crate, traits, `rust-zip`, `rust-tar`, chain with one candidate, seal and refs,
`destination_name`, the corpus. M2: `libarchive` on Linux, ledger and `ProbeBackends`,
hand-off, the "why" surfaces. M3: `gnome-autoar`, `kde-kio-archive`, `macos-ditto`,
`windows-tar-exe`, appliers, `rust-7z`. **Corpus rule:** every `true` in a
`BackendFormatOffer` maps to a fixture that backend must pass on every platform it exists
on; the four disagreement fixtures (`dup.tar`, `dup.zip`, `cdlh.zip`, `rev.zip`) are in
the corpus with the expected result *per backend* written down.

## Why

1. **Backends do not agree on what an archive contains, so a listing belongs to the
   parser that made it.** Reproduced independently (below): for one small zip, the `zip`
   crate, libarchive and KArchive disagree on the entry *count*, the *name*, and the
   *order*. A planner free to list with one and extract with another hands the user bytes
   other than the row they chose, with no error. This is the decisive fact, and the
   proposition's brief found it too; its remedy (a path-plus-occurrence locator) does not
   survive the fixtures.
2. **The questions that matter are about the file, not the format.** Solid or not,
   which encryption scheme, which methods: only an open session knows. 0008 needs
   `EntryIndependence` and already has a `Planning` state inside the worker. Opening the
   archive there is the cheapest honest probe, and its refusal text is the explanation.
3. **A declared table is still required**, which is why this is not simply the
   opposition's design: creating has no file to open; 0006 needs a build-time answer to
   "can this format be modified"; and not asking KIO to write should not cost an attempt.
   Stated as an upper bound, the table cannot lie in the direction that hurts.
4. **The facilities that beat the floor are mostly not readers or writers.** gnome-autoar,
   `ditto` and Windows' `tar.exe` do whole verbs; quarantine, AppleDouble and
   Zone.Identifier are semantics applied after decoding, for every backend. One `Backend`
   trait would make them lie or leave them out.
5. **CLAUDE.md, applied.** "Expose real choices": rules and exclusions are data with four
   origins. "Never swallow an error into a fallback": `passed_over` carries each refusal's
   own text. "Intent over correctness": a rule's `because` and a refusal say more than a
   score. "Windows is first-class": destination naming is a pure function with its own
   type, tested on every platform.
6. **Buildability.** Agents can run GNOME and KDE: the first platform backend
   (`libarchive`) and the first delegate (`gnome-autoar`) are exactly the ones they can
   see. Everything macOS- and Windows-specific that can be a pure function is one; where
   it cannot (AppleDouble), the platform's own tool is the default until a real Mac says
   our code matches it.

## What was checked

Run today under `/tmp/claude-0/s/696068242576/scratchpad/litigation/m07-judge/` (fixtures
built by my own script; will not persist). Readers: `zip` 9.10.1 and `tar` 0.4.47;
libarchive 3.8.10 (`bsdtar`, and the library through `ctypes`) and 3.7.2; KArchive 6.33.0
(the opposition's lister binary, on my fixtures).

| Fixture | `zip` / `tar` crates | libarchive 3.8.10 | KArchive 6.33.0 |
|---|---|---|---|
| `dup.tar` (two `notes.txt`) | 2 entries, header positions 0 and 1024 | 2 entries; extraction leaves `new` | 1 entry: `old` |
| `dup.zip` (two `notes.txt`) | `ZipArchive::len()` = 1 (`new`, offset 43); streaming reader: 2 | 2 entries | refuses: "inconsistent Local Header Offset in Central Directory at 86" |
| `cdlh.zip` (CD `safe.txt`, local `evil.txt`) | `safe.txt` → payload; streaming reader: `evil.txt` | `evil.txt` (seekable and streamable readers); `bsdtar -x` writes `evil.txt` | `safe.txt` → 8 bytes of local header |
| `rev.zip` (CD reversed; `__MACOSX/._a.txt`; Shift-JIS name, no flag) | CD order; 4 entries; name CP437-decoded, `name_raw` = bytes | local-offset order; 4 entries, **3 with `zip:mac-ext=1`**; raw bytes, `pathname_utf8` NULL, correct with `hdrcharset=SHIFT_JIS` | 4 entries; `QString` only (the Shift-JIS name arrives already mis-decoded) |

- Both briefs' experiments reproduce. Consequence for the proposition's locator:
  `("notes.txt", occurrence 0)` taken from the `zip` crate's listing of `dup.zip` names the
  entry at offset 43 (`new`); resolved by libarchive it is the entry at offset 0 (`old`).
  And libarchive's `archive_read_header_position` in the seekable reader returned 0, 35,
  83, 149 for local headers at 0, 37, 109, 151, so an offset anchor cannot be resolved
  through it either. The opposition's `EntryCheck` does discriminate here (the CRCs
  differ) and finds exactly one match.
- `zip` 9.10.1 is current (crates.io, updated 2026-12-22); its index is
  `IndexMap<Box<[u8]>, ZipFileData>` keyed by name (`src/types.rs`), which is why
  duplicates collapse. `name_raw`: "The encoding of this data is currently undefined".
  `raw_copy_file`, `new_append`, `hide_file`, `header_start` exist. `sevenz-rust2` 0.30.0
  (2026-12-22) describes itself as pure Rust; not evaluated further.
- libarchive `master` (`archive.h`, 3.9.0dev): `archive_read_format_capabilities(struct
  archive *)` and `archive_read_has_encrypted_entries(struct archive *)` take an opened
  handle. `archive_read_support_format_zip.c`: `cmp_node` orders by `local_header_offset`;
  `process_mac_extensions = 1` under `HAVE_COPYFILE_H`. `libarchive-formats.5`: the two
  zip readers differ on archives "modified in-place".
  <https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive.h>,
  <https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive_read_support_format_zip.c>,
  <https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/libarchive-formats.5>
- KArchive `KArchiveDirectory::addEntryV2` deletes a same-named newcomer and returns false:
  <https://invent.kde.org/frameworks/karchive/-/raw/master/src/karchive.cpp>. Ark: "Use the
  first valid plugin, according to the priority sorting":
  <https://invent.kde.org/utilities/ark/-/raw/master/kerfuffle/archive_kerfuffle.cpp>.
- 7z names are `wchar_t Names[NameSize]`:
  <https://raw.githubusercontent.com/ip7z/7zip/main/DOC/7zFormat.txt>. APPNOTE is 6.3.11,
  revised 2026-11-06; D.2 and 4.6.9 (0x7075) read as cited:
  <https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT>.
- CVE records exist and say what the briefs say: CVE-2025-5914 (libarchive RAR double
  free), CVE-2026-14164 (libarchive RAR5 double free), CVE-2024-20696 / -20697 ("Windows
  libarchive Remote Code Execution"), CVE-2025-0411 (7-Zip Mark-of-the-Web bypass):
  <https://cveawg.mitre.org/api/cve/CVE-2026-14164> and siblings.
- USENIX Security 2025, "My ZIP isn't your ZIP": 50 parsers, 19 languages, "almost all
  pairs of parsers are vulnerable to certain parsing ambiguities":
  <https://www.usenix.org/conference/usenixsecurity25/presentation/you>.
- Windows reserved names including `COM¹`, `NUL.txt`, trailing dot or space:
  <https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file>.
- 0008's text: "The UI process parses no archive bytes by default"; `JobSpec.backend` is
  filled before a worker exists; "must not add a second, per-backend helper protocol that
  carries payload".

Misstatements found:

- *For*, Types: "`(raw path bytes, nth occurrence in local-offset order)` is resolvable by
  every lister". It is not: the `zip` crate's index and KArchive hold one entry per name,
  and the brief's own table shows libarchive not reporting local-header offsets.
- *Against*, §2.2: `evil.txt` "seekable or piped". Seekable reproduced, and the streamable
  reader gives `evil.txt` through the API; but `cat x.zip | bsdtar -tf -` failed here with
  `bsdtar: (null)` even on a well-formed zip, so the piped `bsdtar` run did not reproduce.
  Nothing turns on it.

Not verified by me: that Apple's or Microsoft's `bsdtar` builds read RAR5; `ditto`'s
progress and containment behaviour; anything on real macOS or Windows.

## What the losing side got right

From the proposition (not adopted, or adopted only in part):

- **Per-operation choice has real value that pinning forgoes.** A backend that lists
  cheaply is not always the one that extracts best (fidelity, speed, a format feature).
  Today the entry-level column holds two or three candidates and they disagree about the
  bytes; if that changes, this is the first thing to reopen.
- **A self-test is the only evidence for write paths** and for "this build lacks liblzma"
  before the user meets it. Kept, and allowed to exclude; the opposition wanted it purely
  advisory.
- **`Untested` is not `Healthy`.** The ledger keeps the distinction even though untested
  candidates are tried.
- **Composable rule effects** (`PreferOver`, `Require`, `Forbid`) express a user's intent
  more directly than replacing a whole order. One governing rule was chosen because it is
  explainable in one sentence; if users end up copying whole orders to change one
  position, revisit.
- **True in-place mutation** (zip append, hide) exists in the floor crate and is cheap.
  0008 closed that door for now, not this ruling.

From the opposition (not adopted):

- **Self-tests certify the fixture, not the file.** True, which is why an open is still
  the probe that counts and an untested candidate is never skipped.
- **Quarantine the whole build on one crash.** Simpler and safer than graduated strikes; a
  hostile archive that kills libarchive once says something about libarchive. Chosen
  against because one bad download should not remove RAR support.
- **No declared matrix at all.** It can drift from what sessions actually do. The corpus
  rule is the answer; if it is not kept, the opposition was right.

## Consequences for other areas

- **Decision 0008 (job engine): four additive refinements, no contradiction.**
  (1) `JobKind` gains `ProbeBackends`. (2) `JobEvent::Planned` gains `resolution:
  BackendResolution`; `backend: BackendId` stays and names the chosen candidate.
  (3) `JobPlanFacts.independence` is taken from `ArchiveSessionFacts`, per archive.
  (4) `JobDiagnostic` gains `BackendAttempting`, `BackendPassedOver`, `BackendHandedOff`,
  `DelegateTerms`, `DestinationNameChanged`, `ApplierResult`. Also required of the engine:
  an apply stage between staged write and commit; vetting of every staged tree
  (delegates' included) for traversal and symlink escape before commit;
  `JobStageContext` must let a stage register a child process so that cancel and worker
  death kill it (process group / `PR_SET_PDEATHSIG` on Unix, a kill-on-close job object on
  Windows), which pulls part of 0008's deferred item 7 forward for subprocess delegates;
  and 0008's Add row (parallel compressors → one writer) needs an optional
  `ArchiveWriter` pre-compression hook (see Deferred 4).
- **0008's crate rules.** The data types here cross the boundary, so they live in a
  data-only crate (`serde` + std, no I/O, no threads) that `diogenes-job-proto` depends
  on, or inside proto itself: motion 09 chooses. `choose_backend`, `decode_entry_name`,
  `classify_entry_companion` are pure and live there too. Traits and resolution live in
  an archive crate the engine depends on; each backend is its own crate or feature so a
  platform closure links only its own.
- **Decision 0003 (store).** `EntryTable` maps `EntryId → EntryRef`. The store keeps
  `ArchiveSessionFacts`, the seal and the last `BackendResolution` per document as small
  state; enablement predicates read them (`modifiability`, `independence`, `encryption`).
  It owns the health ledger's use: building exclusions, re-requesting a `List` after a
  worker death. Contiguous selections become `OrdinalRanges`; anything that may be handed
  off must be `Refs`. Hiding companions is a derived presentation, per platform.
- **Decision 0006 (macOS).** `CFBundleTypeRole` comes from the floor's declared offers at
  generation time. In a sandboxed build jobs run `InProcess`, so `libarchive` refuses with
  `NeedsWorkerIsolation`; App Store builds exclude it by `Distribution`.
- **Frontends (04, 05, 06, GNOME).** Each must show, in its own idiom: which backend a
  document is open with and why; the passed-over list when nothing opens (with *Extract
  all with …* when a delegate offers); delegate terms (an indeterminate bar has a stated
  reason); name-decoding guesses and "Reopen names as…"; a "backends" page from the probe
  report with enable, order and clear-quarantine. KIO as an extraction *destination*
  (remote URLs) is a job-destination transport for the KDE motion and 0008, not a backend.
- **Motions 01 / 02 (definition, vocabulary).** "Backend", "backend rule" and "name
  encoding" are settings and automation nouns generated from the central definition; a
  per-job backend override is a parameter of the scriptable verbs.
- **Motion 09 (build).** No link-time dependency on libarchive, gnome-autoar or KArchive.
  The KDE worker may link QtCore/KIO core for `kde-kio-archive`. Shipped rule files are
  embedded. The corpus runs on every platform CI can reach, including under Wine.
- **Research.** This record could not write elsewhere. The fixture table above, the
  `zip` crate's duplicate collapse, and libarchive's `mac-ext` default belong in a
  `docs/research/archive-backends.md`, dated.

## Deferred / open

1. **Which codecs join the floor** (xz, zstd, bzip2). Settled by motion 09: whether
   vendored C codec crates are acceptable in the four cross-compiled closures, or only
   pure-Rust codecs. Until then the floor is zip (stored, deflate) and tar (plain, gzip)
   with pure-Rust codecs; other tar filters come from `libarchive` where discovered.
2. **Browsing non-floor formats on Windows.** Settled by an experiment on Windows 11
   (already called for in `windows.md` §5): does the Shell namespace expose 7z/rar/tar to
   third-party callers, and what does `tar -tvf` emit for non-ASCII names. Until then
   `windows-tar-exe` is an extract-all delegate only.
3. **`MacosAppleDoubleMerge` versus `ditto`.** Settled by extracting the AppleDouble
   fixtures both ways on a real Mac and comparing xattrs, resource forks and Finder info.
   Until then the shipped macOS rule prefers `macos-ditto` for whole-archive zip
   extraction and Mac-metadata compression.
4. **Parallel compression for Add.** Settled by 0008's item 4 measurements. Until then
   `ArchiveWriter::add` compresses inline and Add uses one compressor; the hook is an
   optional `fn entry_compressor(&self) -> Option<Box<dyn ArchiveEntryCompressor>>`.
5. **The name-encoding detector** (which crate, what confidence scale). Settled by running
   candidates over a corpus of legacy-encoded zips (Shift-JIS, GBK, CP866, CP1252). Until
   then: valid-UTF-8 test, else CP437, basis recorded.
6. **In-place editing** (append, hide). Reopens only with 0008's `InPlaceBestEffort`.
7. **`kde-kio-archive` cost on large archives** (each read re-opens through a KIO
   worker): unmeasured. It ships last in the order; measure before any rule promotes it.
8. **Sandboxing the worker** now that foreign parsers run in it: 0008's deferred item 6.

## Revisit if

- A corpus run shows a backend's ordinals are *not* reproducible across re-opens of the
  same bytes with the same build and options: the seal is unsound and identity must be
  redesigned.
- Hand-off verification fails often in normal use (entries that match zero or several
  candidates on `EntryCheck`): either the check needs another field or hand-off should go.
- Users or rules routinely want "list with A, extract with B" for fidelity or speed, and a
  third or fourth entry-level backend with overlapping partial capabilities exists: the
  proposition's per-operation planner over `ArchiveSessionFacts` can be added without
  changing a trait.
- A declared `BackendFormatOffer` is caught claiming something its sessions refuse, more
  than once: drop the table to the three static uses and derive the rest from the probe.
- The floor is passed over for a format it claims, in ordinary archives (it refuses what
  libarchive opens): the "floor first" default is wrong for that format.
- A delegate writes outside its staging directory, or `ditto`'s terms make whole-archive
  extraction on macOS feel unlike Finder (no progress on a large zip): flip the macOS
  rule to the pinned backend plus applier without waiting for Deferred 3.
- 0008 changes isolation (a sandboxed worker, a D-Bus service, a warm per-document
  worker): D7 and the `NeedsWorkerIsolation` rule follow it.
- Any platform frontend finds it cannot explain a backend choice in one sentence from
  `BackendResolution`. That is the test the design is meant to pass.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. Each item says what changed and names the ruling
and section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **Names (0009 D4, "Consequences", 0007).** "The data crate" is
   `diogenes-archive-model` (serde + std). "An archive crate the engine depends on"
   (traits and resolution) is `diogenes-archive`. Each backend is a **crate**, not a
   feature, named `diogenes-backend-<id>` with this record's id verbatim (`-rust-zip`,
   `-rust-tar`, `-libarchive`, `-kde-kio-archive`, `-gnome-autoar`, `-macos-ditto`,
   `-windows-tar-exe`; `-rust-7z` by the same rule when it is added).
2. **Which closure links which backend (0009 D4.3).** `diogenes-job` takes the macOS and
   Windows backends as `cfg(target_os)` dependencies, the `dlopen` backends on every
   Linux build (this record's per-platform candidate table, not the link, decides whether
   they are consulted), and has exactly one Cargo feature, `kde-kio-archive`.
   `diogenes-backend-kde-kio-archive` links `diogenes-kde-qt6c-sys` with its `core`
   feature only (0004 D2.8).
3. **Deferred 1 (which codecs join the floor) is settled.** The floor's codecs are pure
   Rust. A crate that compiles C is admitted when a recorded run shows it building in
   the Linux → Windows and Linux → macOS rows with no input beyond those targets' pins;
   until such a record exists, none is (0009 D12.2).
4. **Targets must account for candidates.** `xtask check` fails when a candidate declared
   for a platform names a facility that a target of that platform neither `provides` nor
   lists under `absent_by_decision` with a reason. In particular the GNOME Flatpak target
   must say whether `gnome-autoar` is bundled as a module or absent by decision: it is
   not in the GNOME SDK (0009 D5.4, "Consequences", 0007).
5. **"Consequences", Frontends: the "backends" page.** Not expressible in the vocabulary
   yet (0002 Deferred 8). Until the decision that designs that page: backend order and
   enablement are stored settings of type `Text`, reachable through automation and the
   CLI, and no page shows them. The other things every frontend must show (which backend
   and why, the passed-over list, delegate terms, name-decoding guesses) are unaffected.
6. **"Consequences", Motions 01 / 02.** Met in kind: "backend", "backend rule" and "name
   encoding" are `SettingDeclaration`s and automation properties; a per-job backend
   override is a `ParamDeclaration` of type `Text(Identifier)` on the scriptable
   operations, validated against the probe report at run time
   (0002 "Consequences", 0007).
7. **Capability reaches the UI as observables.** Per-archive capability (can it be
   modified, does it carry a comment) is declared `Observable<bool>`s that actions are
   `enabled` by and notices are `shown_when` (0002 "Consequences", Backends and the UI).
8. **The corpus and the host-equivalence suite** run under `cargo xtask verify` wherever
   a target can be launched, including under Wine (0009 "Consequences", 0008).
9. **The four refinements this record asked of 0008** are recorded in 0008's amendments.

### Notes (not rulings)

- **D8's "M1", "M2", "M3"** are this record's own build order. `docs/roadmap.md` keeps the
  order and spreads it over its own milestones.

### Provisional, pending a ruling

- **C1.** D2, D3 and D5 put `JobWirePath` and `JobArchiveFingerprint` inside types of the
  data crate; 0008 §3 declares both in `diogenes-job-proto`; 0009 has
  `diogenes-job-proto` depend on `diogenes-archive-model`. That is a cycle. The path and
  fingerprint types (and `EntryIndependence`) are treated as declared in
  `diogenes-archive-model` under their ruled names and re-exported by
  `diogenes-job-proto`.
- **C2.** D3's traits take `&JobStageContext`; 0008 §3 lists `JobStageContext` under
  `diogenes-job-engine`, which depends on the trait crate. That is a second cycle.
  `JobStageContext` is treated as declared in `diogenes-archive`, which depends on
  `diogenes-job-proto` for the data it mentions.
- **C3.** "Every registered candidate" (D4.7) has no registration mechanism, and 0008's
  `run_job(spec, link)` has nowhere to receive one.
- **Where `DestinationApplier` implementations live**, and where the health ledger's
  storage sits between "the host side" (D4.6) and the store that uses it, are not ruled.

### Owed to research

`docs/research/archive-backends.md` does not exist yet; the fixture table, the `zip`
crate's duplicate collapse and libarchive's `mac-ext` default belong in it.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

10. **D2, "the data crate"** (item 1: serde + std) is serde + std + `diogenes-job-model`,
    where `JobWirePath`, `JobWireOsString` and `JobAccessGrant` are declared.
    `JobArchiveFingerprint` and `EntryIndependence` are declared here; nothing is re-exported
    (0012 C1, E1). This settles **C1**.
11. **D3, `JobStageContext`** is declared in `diogenes-archive`, with the trait
    `JobStageControl` that the engine implements; `register_child` returns a guard
    (0012 C2). This settles **C2**.
12. **D4, `BackendRefusal`** gains `NotInThisBuild { because: String }`. `Absent` keeps its
    meaning: looked for on this machine and not found (0012 C3).
13. **D4.7, "every registered candidate"** is every row of the `ArchiveCandidateSet`; the
    set a build carries is `linked_archive_candidates()`, and D6's appliers are in it, in
    D6's order (0012 C3). This settles **C3**. Which crate *implements* each
    `DestinationApplier` is still not ruled.
14. **Item 2, which closure links which backend.** The `cfg` rows and the feature
    `kde-kio-archive` move from `diogenes-job` to `diogenes-archive-candidates`; the
    worker's one feature forwards (0012 C3, "Consequences", 0009 D4.3).
15. **D6, progress samples** carry a `JobItemLabel` taken from `EntryPath.decoded`;
    `WorkerDied.last_entry` is still an `EntryPath` (0012 C5.2, "Consequences").

### 2026-12-25: by 0014

Appended after 0014 (gaps in the archive and job data) was decided. Numbering continues.

16. **D3, `BackendPresence`, `ArchiveDelegatePresence`, `BackendSelfTestReport`** are data
    types of `diogenes-archive-model`, with the shapes 0014 item 1 gives.
17. **D4, `BackendChoice::Chain`** is `{ rules: Vec<BackendRule>, exclusions }`: every rule
    that could still govern, in D4.1's precedence. The worker takes the one that does with
    `governing_rule`, once it has sniffed the format (D4.2). D4.1 is unchanged: one rule
    governs (0014 item 4).
18. **D4, `BackendResolution.governed_by`** is `Option<BackendRule>`; `None` when the
    listing's own backend serves a pinned job (0014 item 4).
19. **D4, `BackendRefusal::Quarantined`** holds its strike in a `Box`. Neither encoding
    changes (0014, "What was checked").
20. **D4.7, how probe results travel:** as `JobEvent::BackendProbed`, one per candidate, as
    soon as each is known (0014 item 1).
21. **D6, `decode_entry_name`** takes `EntryNameUnits`, not an `EntryStoredName`, whose
    shorthand refers to this function's own result; `declared` is an `EntryNameDeclaration`
    (0014 item 3).
22. **"Consequences", 0008 (2): "`backend: BackendId` stays and names the chosen candidate".**
    It does not stay: `resolution.chosen` names it (0014 item 2).

### 2026-12-25: by 0015

Appended after 0015 (gaps in the vocabulary) was decided. Numbering continues.

23. **"Consequences", backend settings as automation nouns.** They are settings,
    reached through properties of the application's class, which scripts can also set. Those
    no page can show yet (order and enablement) are declared in
    `SettingsDeclaration::without_page` (0015 D3).

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

24. **Item 4, `gnome-autoar` in the GNOME Flatpak,** is `absent_by_decision` in
    `gnome-flatpak-*`: it is not in the runtime, works only on whole archives, and no shipped
    rule prefers it. It remains a selectable delegate where the host has it. Every other
    facility this record names for GNOME is checked against the runtime when that target is
    written (0010 D7.4, "Consequences").

### 2026-12-25: by 0016

Appended after 0016 (gaps in the archive traits) was decided. Numbering continues.

25. **D3, what `open`, `create` and `begin_rewrite` return as an error** is
    `BackendAttemptError`: `Refused(BackendRefusal)`, or one of D4.2's three things that stop
    the chain. `BackendRefusal` gains `Failed { what }` (0016 item 1).
26. **D3, `self_test`, "then read back with a floor backend".** The engine does it, in a
    `ProbeBackends` job, through the traits. A backend tests reading only (0016 item 2).
27. **D3, additions:** `ArchiveSource::modified`; `ArchiveIndexedReader::record` (0016 item 9).
28. **D5, `stored_name_hash`** is computed by a function of that name in
    `diogenes-archive-model`; **D6, `hazards`** by `entry_path_hazards`, there too (0016
    item 7).
29. **D6, `DestinationName`** has `components: Vec<OsString>` in place of `name: OsString`.
    `destination_name` never answers `SymlinkEscape`, a collision or `LongPathPrefixed`; 0016
    item 3 says who does. What keeps a job inside its destination is `DestinationRoot::enter`.
30. **D1, `libarchive` on macOS** is linked there (0016 item 5). Item 2 above ("the `dlopen`
    backends on every Linux build") is true of `gnome-autoar` only.
31. **D2, `ArchiveSessionFacts`.** Which of its fields can be known when an archive is opened is
    open, and a candidate for a motion (0016 Deferred 1). **D6, `xattr_names`:** there is no
    way yet to read or store the values (0016 Deferred 2).

### 2026-12-25: by 0020

Appended after 0020 (gaps found by the first realiser) was decided. Nothing above was changed.

32. **D6, `EntryPath::decoded`, "display and matching"** is shown through `legible_text`, which puts a
    sign for a control character or a bidirectional override. The name itself is not changed (0020 item 6).

### 2026-12-25: by 0022

Appended after 0022 (gaps found by the second reader of the zip backend and the list job) was
decided. Nothing above was changed.

33. **D4.2, when `BackendAttempting` is emitted:** before the first call to a candidate, which is
    `presence`, and so before `NotOffered` can be known. Excluded candidates and those this build
    does not carry are not announced (0022 item 4).
34. **D3, `rust-zip`** also refuses an archive whose entries share more bytes than the file has, one
    with two directories or two zip64 end records, and one with entries after its directory's
    signature (0022 items 1 and 2).
35. **D4.8, foreign code in process** is refused only after `presence` has loaded it. Referred to
    litigation (0022 "Referred", 4).

### 2026-12-25: by 0024

Appended after 0024 (contradictory archives) was decided. Nothing above was changed.

36. **D3, `rust-zip`** refuses an archive that leads to two directories, and not one whose end records merely
    disagree: that is opened, and each false statement is an `EndRecordWrong` (0024 item 1). So item 34 holds
    for two directories, and for two zip64 end records only if they lead to two.
37. **D4.2, what stops the chain:** a fourth thing, `Disputed` (0024 item 2.5). `Malformed` goes on as before and is
    recorded as `OpenedLeniently`.
38. **D2, `ArchiveAnomaly`.** `LocalNameDisagrees { ordinal }` is gone; `OwnHeadersDisagree` has counts, and each
    `EntryRecord` says on which points. New: `Disputed`, `EndRecordWrong`, `TrailingData`; and
    `ArchiveSessionFacts::compares_descriptions` (0024 item 2).
39. **D4.2, "If none opens, the error *is* the list".** It is, in the typed error and in the log. A person is
    told what the refusals come to, without the names (0024 item 3).

### 2026-12-26: by M2.D

Appended by the package that wrote `destination_name`. Items 40 and 41 add to a list the ruling gives; the others
fill gaps. What the platforms do is in `docs/research/destination-names.md`.

40. **D6, Windows' device names** also are `CONIN$` and `CONOUT$`: Microsoft's list lacks them, but opening them opens the console.
41. **D6, "bare or before any extension"** includes spaces between: `NUL .txt` is `NUL` to Windows 10 and before. The rules
    are those of Windows 10 also where Windows 11 is laxer, because folders are copied to other machines.
42. **D6, order.** Characters are replaced first, then the end is mended, then a device's name is looked for in what came of it:
    `NUL:` becomes `NUL_` and `NUL ` becomes `NUL _`, with one change each. A name with several faults is refused for the first of `Absolute`, `DriveLetter`,
    `ParentTraversal`, `Nul`. `./C:/x` is a `DriveLetter`. Each kind of change is reported once for a name.
43. **D6, a lossy name without stored bytes** (stored as UTF-16, or not reported) keeps the U+FFFD of decoding on Unix too, and at Windows' destinations
    always. It is reported as `InvalidUtf8Replaced`, there being no other word for it.
44. **D6, what no rule changes:** a name longer than the file system takes, and on macOS one with a character its Unicode does not know. No change is
    named for either, so the system refuses, and the entry fails with its error.
45. **D6, collisions.** Two names that differ in case *and* normalisation are a `CaseFoldCollision`. Folders never collide with each other, so `Docs/a` and
    `docs/b` end in one folder, and nothing reports that one of them is spelt otherwise.
46. **0016 item 3.4, a link's target** that stays inside but has a NUL is `Nul`. An empty one stays empty, and the system refuses it. The changes made to a target's parts are not reported: the function
    returns a path alone. They are the ones reported for the entry it names, if there is one.

### 2026-12-26: by M2.B

Appended by the package that wrote the extraction. Both fill gaps.

47. **D5, what a glob of `EntryPredicate` may say.** `?` is one character and `*` any number of them, neither a `/`; `**` is any number of any characters.
    Everything else is itself, letters in their own case, and the whole of `EntryPath::decoded` has to match, without the `/` that ends a folder's name.
    There is no way yet to write a `*` that is meant as one.
48. **D5, `Refs` are looked up** (`ArchiveIndexedReader::record`) and the archive is not listed for them. Every other selection lists it. The same entry named twice
    is one entry, and named with two different checks it is `ListingNoLongerMatches`.

### 2026-12-26: by M2.G

Appended by the package that wrote the store's share of item 6. Both fill gaps.

49. **D4.6, who lists again.** The store, in the `update` that hears of the death, and after the application has been told: if that
    has started a listing itself, or the document has closed, or somebody had told the job to stop, nothing more is started. "Bounded by the chain's length" is
    kept without knowing the chain: a candidate that has killed a worker is left out, and if a worker dies of it all the same, that was the last attempt.
    What an archive's workers have died of is in the document's small state, and an executor adds it to its exclusions for every job of that document
    (`StoreView::deadly_backends`). A listing that the *application* starts forgets it: somebody asked, and is told what is so now. The ledger over all archives stays M6.C's.
50. **D4.6, what is said when nothing is left to try:** that the part of the app that could do this is not used for this archive, because it stopped
    unexpectedly. "Turned off" is said only of what somebody forbade.

### 2026-12-26: by M2.H

Both fill gaps.

51. **D5, which form of `EntrySelection` the app sends.** `All`, if everything was asked for or as many entries were selected as the seal counts: said as one word it
    costs nothing on its way, and only a whole archive can go to a delegate (D4.5). Otherwise `Refs`, however long, because each is checked. The app sends no
    `OrdinalRanges`: only their ends are checked, only `Refs` may be handed off (D4.4), and a message has had no limit that matters since M2.A.
52. **D4.3, a job on a document whose listing has not ended**, or was stopped or failed. Nothing pins it (0014 item 5). A selection is
    refused, and what acts on one is disabled. "Everything" is not refused: the archive is opened as one that nobody listed.

### 2026-12-26: by M2.E

Appended by the package that wrote `rust-zip`'s reading. It fills a gap.

53. **D3, `into_sequential`, "in archive order"**, is for a zip the directory's order, which is the listing's, and not that of the data. The reader goes to each
    entry's place, so an entry that is passed over costs nothing.

### 2026-12-26: by 0032

Appended after 0032 (gaps of the job side) was decided. Nothing above was changed.

54. **Items 40 and 41** are confirmed. **Item 47** is a language and not a gap: referred to litigation (0032 "Referred", 5), before scripts can write one.
55. **Item 44, what no rule changes,** is `DestinationError::NoSuchName`: said, with what can be done, and never asked about (0032 item 1).
56. **Item 45, folders that differ by case,** merge without a question, and that one of them is spelt otherwise is to be said once for each folder (0032 item 2). Not built: nobody would see it yet.
57. **Deferred 1, the floor's codecs.** `rust-zip` gains Deflate64 before the Windows app ships (0032 item 15).

### 2026-12-26: by 0031

58. **D4.6 and amendment 49** hold for a listing that is `Undisputed`. One that was to open a certain reading, or the preferred one, is not started again when its worker dies, and what it died of is not added to `deadly` (0031 item 2.2).

### 2026-12-26: by 0035 and 0037

Appended after both were decided. Neither is built: roadmap M4.I and M3.N.

59. **Amendment 47, what a glob may say,** is replaced by 0035 sections 2 to 4: a list of items, which are names with nothing special in them, and a list of patterns with `*`, `?` and `**`. **D5, `EntrySelection::Predicate`,** has the shape of 0035 section 1.
    What an item or a pattern does not find fails the job (0035 section 5).
60. **D5, `EntryCheck::data_offset`** becomes `entry_offset`, the place that the archive's index gives (0037 item 1). **D4.4**, a hand-off, compares that.
61. **D5, the seal** is known when the listing has sent `Listed`, before its job ends. From then on a selection can be acted on, so amendment 52's "whose listing has not ended" means "has no seal yet" (0037 item 4.1).
