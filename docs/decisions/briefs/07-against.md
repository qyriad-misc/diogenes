# Motion 07 — brief AGAINST: choose by opening the file, pin the backend to its listing, type platform facilities by role

**Summary.** The proposition selects a backend per *operation* by scoring a
per-*format* capability matrix that backends declare about themselves, and so
decides before it has any evidence about the file in hand, lets one parser
list an archive and another extract it, and has no honest type for the
platform facilities that are actually better than the Rust floor (most of
which are not readers, writers or editors at all).
I champion a synthesis of the motion's "no planner" alternative with the
proposition's narrow traits: **an ordered, overridable candidate chain
resolved by actually opening this archive; the backend that produced a
listing is pinned to every entry-addressed operation on it; and platform
facilities are typed by role** (entry-level backend, whole-operation
delegate, metadata applier) instead of all being one `Backend`.
"Mixing" then means composition along the pipeline's seams plus a verified
cross-backend hand-off, not a planner's free choice between parsers that do
not agree on what the archive contains.

Web sources fetched 2026-12-24. Experiments ran on Linux 6.18 under
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m07-against/` (will not
persist; §2.2 says what was run).

## 1. What the proposition gets right

- Native Rust is the floor and always compiled in (VISION says so).
- Narrow traits so a streaming tar reader and a random-access zip reader are
  each honest. I keep all three, hung off an opened session (§3).
- "Not reported, never a default." I keep it and split it in two (§5).
- Choices and fallbacks are data, recorded, overridable, explainable.
- A backend that crashes or hangs is demoted, and must not take the app down.
  Decision 0008 has already ruled how: backends run inside `run_job`, in the
  worker, and "motion 07 must not add a second, per-backend helper protocol
  that carries payload". The proposition's "dlopen / D-Bus / helper process"
  isolation clause is to that extent already decided; I do not reargue it.

## 2. Where it goes wrong

### 2.1 A per-format capability matrix answers a question nobody asks

"Can backend B random-access 7z?" has no answer: a 7z is solid or it is not,
per archive. "Can B read encrypted zip?" depends on which scheme this file
uses. libarchive itself answers such questions only about an *opened*
archive: `archive_read_format_capabilities(struct archive *)` and
`archive_read_has_encrypted_entries(struct archive *)` both take the handle
(read in the 3.8.10 header; upstream:
<https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive.h>).
`docs/research/gnome.md` §4.5 already says a presence probe "will lie";
a self-test on a fixture lies one level up: it certifies the fixture.

Two rulings sharpen this. 0008's execution planner needs
`EntryIndependence (Independent | SolidBlocks | Sequential)`, which for 7z
only an open session can state. And 0008 says "the UI process parses no
archive bytes by default" and that self-tests loading non-Rust code "run
under the job host", yet `JobSpec.backend: BackendChoice` is filled in
before the worker exists. So the proposition's planner either runs in the UI
process on declared flags alone, or runs in the worker, in which case it can
simply try the file. The second is my design.

### 2.2 Per-operation mixing breaks entry identity (verified by experiment)

"Listing may use one backend and extraction another" presumes backends agree
on what the entries *are*. They do not. Three fixtures: `dup.tar` (GNU tar
1.35, `tar -cf` then `tar -rf` of `notes.txt` with contents `old` then
`new`); `dup.zip` (CPython 3.13 `zipfile`, two `writestr("notes.txt", …)`);
`cdlh.zip` (122 bytes, one entry, name `safe.txt` in the central directory,
patched to `evil.txt` in the local header). Readers: the floor crates, bsdtar
from libarchive 3.8.10, and a small C++ lister over KArchive 6.33.0
(`KTar`/`KZip`): the three candidate backends the research files name. The
last column is reference tools.

| | `zip` 9.10.1 / `tar` 0.4.47 | libarchive 3.8.10 | KArchive 6.33.0 | Info-ZIP 6.00 / GNU tar / CPython |
|---|---|---|---|---|
| `dup.tar` | 2 entries (`old` @0, `new` @1024) | 2 entries; extraction leaves `new` | **1 entry, `old`** | 2 entries; extraction leaves `new` |
| `dup.zip` | `ZipArchive::len()` = **1** (`new`); its streaming reader yields 2 | 2 entries | **refuses to open**: "Invalid ZIP file, inconsistent Local Header Offset in Central Directory at 86" | 2 entries |
| `cdlh.zip` | `safe.txt` → `payload` (streaming reader: `evil.txt`) | **`evil.txt`**, listed and extracted, seekable or piped | `safe.txt` → 8 bytes `PK\3\4\x14\0\0\0` (the local header, not the payload) | `unzip`: `safe.txt` with a warning; `zipfile`: lists `safe.txt`, refuses to read |

The KTar row is by construction: `KArchiveDirectory::addEntryV2` logs "has
entry … already", deletes the newcomer and returns false
(<https://invent.kde.org/frameworks/karchive/-/raw/master/src/karchive.cpp>).
This is not an exotic corner: a USENIX Security 2025 study of "50 ZIP
parsers across 19 programming languages" found that "almost all pairs of
parsers are vulnerable to certain parsing ambiguities"
(<https://www.usenix.org/conference/usenixsecurity25/presentation/you>), and
libarchive documents that its own two zip readers differ on archives
"modified in-place"
(<https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/libarchive-formats.5>).

A path is therefore not an entry identity, and nothing else is shared across
backends. 0008 requires that "entry identity must survive re-opening an
unchanged archive" and 0003 that the `EntryTable` map an `EntryId` to the
reference a `JobSpec` carries. Both are cheap and exact if the same backend
re-opens, and unsound if a planner may pick another.

### 2.3 The platform facilities worth using are mostly not readers, writers or editors

From the research files, by what each facility can do:

| Platform | Entry-level (list, read one entry) | Whole-operation only | Applies platform semantics |
|---|---|---|---|
| KDE | KArchive ("nothing a user would notice" over Rust, kde.md §5.1); KIO workers (read-only); libarchive | Ark `--batch` | KIO as a *destination* (§5.5: "regardless of who decodes") |
| GNOME | libarchive | gnome-autoar (no list, no selection), File Roller D-Bus (own UI) | — |
| macOS | none public for zip/tar/7z (system libarchive ships no headers: macos.md §6.1, medium); Apple Archive for `.aar` only | `ditto`, `NSFileCoordinator` | AppleDouble merge, quarantine ("applies to **every** backend", macos.md §6.2) |
| Windows | Shell namespace (zip; other formats unknown: windows.md §5); `tar.exe` (bsdtar, as a subprocess) | `IFileOperation` (Explorer's UI) | Zone.Identifier propagation (its omission for nested archives was 7-Zip's CVE-2025-0411: <https://cveawg.mitre.org/api/cve/CVE-2025-0411>) |

Where a platform facility beats the floor, it is libarchive reading a format
the floor lacks (RAR), a delegate that does a whole verb the way Files or
Finder would, or a semantic applied *after* decoding. The proposition's
trait set has no place for the last two: gnome-autoar can
implement none of reader/writer/editor. Meanwhile the entry-level column, the
only one its planner can score, holds at most two or three candidates per
format, usually the floor and libarchive in some guise. A scoring engine over
a wide capability vocabulary is machinery for a choice that barely exists.

### 2.4 Scores hide the reason

A weighted sum must price "preserves xattrs" against "random access" in one
currency. The honest answer depends on the verb and the file, which a rule
scoped by format and verb states directly, with its reason in words. "Passed
over KArchive: refused, *inconsistent Local Header Offset…*" is an
explanation; "61 < 73" is not, and a user overriding weights must predict a
sum. Ark is an existence proof that ordered-plus-attempt suffices: "Use the
first valid plugin, according to the priority sorting"
(<https://invent.kde.org/utilities/ark/-/raw/master/kerfuffle/archive_kerfuffle.cpp>),
with a settings page to reorder.

## 3. The alternative

```rust
// ---- diogenes-archive: blocking, no toolkit, runs inside run_job (0008) ----
// Every type here is Debug; everything that crosses the job boundary is also Clone + Serialize + Deserialize.

pub trait ArchiveBackend: Debug + Send + Sync {
    fn id(&self) -> ArchiveBackendId;                     // "rust-zip", "libarchive", "karchive"
    fn build(&self) -> ArchiveBackendBuildIdentity;       // version details + load path: the ledger's key
    /// Cheap, reads no archive bytes: is the library here, which formats and codecs does this build claim?
    fn presence(&self) -> Result<ArchiveBackendPresence, ArchiveBackendRefusal>;
    /// The probe that counts: evidence about THIS file.
    fn open(&self, source: &mut dyn ArchiveSource, ctx: &JobStageContext)
        -> Result<Box<dyn ArchiveSession>, ArchiveBackendRefusal>;
    fn create(&self, request: &ArchiveCreateRequest, ctx: &JobStageContext)
        -> Result<Box<dyn ArchiveWriter>, ArchiveBackendRefusal>;
}

pub trait ArchiveSession: Debug {
    fn facts(&self) -> &ArchiveSessionFacts;
    fn list(&mut self, sink: &mut dyn ArchiveEntrySink, ctx: &JobStageContext) -> Result<ArchiveListingSeal, ArchiveError>;
    // The proposition's narrow traits, OBTAINED rather than declared.
    // None means: this session, on this file, cannot.
    fn random_access(&mut self) -> Option<&mut dyn ArchiveRandomAccessReader>;
    fn sequential(&mut self)    -> Option<&mut dyn ArchiveSequentialReader>;
    fn editor(&mut self)        -> Option<&mut dyn ArchiveEditor>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveSessionFacts {                          // travels in JobEvent::Planned; feeds JobPlanFacts
    pub format: ArchiveFormat,
    pub independence: EntryIndependence,                  // 0008's fact, stated per archive
    pub encryption: ArchiveReported<ArchiveEncryptionExtent>,   // NoEntries | SomeEntries | Headers
    pub methods: Vec<ArchiveMethodUse>,                   // deflate x9120; ppmd x3 (unsupported here)
    pub anomalies: Vec<ArchiveAnomaly>,                   // DuplicateNames { count }, LocalNameDisagrees { .. }, PrependedData { bytes }
    pub surfaces: ArchiveMetadataSurface,                 // which fields this session can report at all
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchiveBackendRefusal {                          // every one is recorded, in order
    Absent { looked_for: String, error: String },
    NotThisFormat,
    Malformed { what: String, at: Option<u64> },
    Unsupported(ArchiveFeature),                          // method, encryption scheme, multi-volume
    Quarantined(ArchiveLedgerEntry),                      // this build killed a worker (JobEnd::WorkerDied)
    ExcludedByCaller,
}

// ---- selection: data, shipped as one reviewed file per platform ----
pub struct ArchiveBackendRule {
    pub when: ArchiveBackendRuleScope,                    // format / verb / platform, each optional
    pub order: Vec<ArchiveBackendId>,                     // total order; the first that opens wins
    pub because: String,                                  // the reasoning, written down
    pub origin: ArchivePreferenceOrigin,                  // ShippedDefault | User | Automation | JobOverride
}

/// 0008's `JobSpec.backend`. Built without touching the archive; resolved in the worker during `Planning`.
pub enum BackendChoice {
    Chain    { rule: ArchiveBackendRule },
    Pinned   { seal: ArchiveListingSeal },                // every entry-addressed job on a listed document
    Delegate { delegate: ArchiveDelegateId, because: String, otherwise: Box<BackendChoice> },
}

/// The answer to "why was this backend used?".
pub struct ArchiveBackendResolution {
    pub chosen: ArchiveBackendId,
    pub facts: ArchiveSessionFacts,
    pub passed_over: Vec<(ArchiveBackendId, ArchiveBackendRefusal)>,
    pub rule: ArchiveBackendRule,
}

// ---- identity: backend-relative on purpose ----
pub struct ArchiveListingSeal { pub backend: ArchiveBackendId, pub build: ArchiveBackendBuildIdentity,
                                pub archive: JobArchiveFingerprint, pub entries: u64, pub digest: u64 }
pub struct ArchiveEntryRef    { pub ordinal: u64, pub check: ArchiveEntryCheck }      // ordinal in the sealing backend's order
pub struct ArchiveEntryCheck  { pub stored_name_hash: u64, pub size: ArchiveReported<u64>,
                                pub crc32: ArchiveReported<u32>, pub data_offset: ArchiveReported<u64> }

// ---- the other two roles ----
/// A facility that performs a whole verb and cannot be asked about entries.
pub trait ArchiveOperationDelegate: Debug + Send + Sync {  // gnome-autoar, macos-ditto, windows-shell-file-operation
    fn offers(&self, verb: &ArchiveWholeVerb) -> Result<ArchiveDelegateTerms, ArchiveBackendRefusal>;
    fn run(&self, verb: &ArchiveWholeVerb, staging: &JobStagingPlan, ctx: &JobStageContext)
        -> Result<ArchiveDelegateReport, ArchiveError>;
}
/// What the job contract gives up by delegating; emitted as a JobDiagnostic, never implied.
pub struct ArchiveDelegateTerms { pub progress: ArchiveDelegateProgress,   // Bytes | Entries | Indeterminate
                                  pub cancel: ArchiveDelegateCancel,       // Cooperative | KillOnly
                                  pub prompts: ArchiveDelegatePrompts }    // Routed | OwnUi | Unavailable

/// Platform semantics applied to entries whoever decoded them.
pub trait ArchiveMetadataApplier: Debug + Send + Sync { /* MacosAppleDoubleMerge, MacosQuarantinePropagation,
                                                           WindowsZoneIdentifierPropagation, UnixXattrApply */ }
```

Rules that come with the types:

1. **Resolution is attempt, in order, in the worker.** Each refusal is
   recorded with its text. If the worker dies inside a candidate, the host
   retries the chain without it and the ledger quarantines that *build* until
   its identity changes or the user clears it.
2. **Pinning.** A job carrying `ArchiveEntryRef`s runs on the backend named
   in the seal. Re-opening an unchanged archive with the same build
   reproduces the ordinals, and each `check` is verified; a mismatch is
   `ListingNoLongerMatches`, never a guess.
3. **Hand-off is allowed and verified.** If the pinned session cannot serve
   an entry (`Unsupported(method)`), the next candidate may, provided every
   requested ref matches exactly one of its entries on `check`. Otherwise the
   job fails with both views in the diagnostic. This is the "mix", made
   safe.
4. **Delegates** run for whole-archive verbs when a rule names them (the
   platform idiom "Extract Here like Files"), write into 0008's staging
   directory so G1 still holds, and when a listing exists the staged tree is
   reconciled against it before commit.
5. **Self-test survives as a diagnostic**: `diogenes-job --probe-backends`
   runs presence plus a canary under the job host and feeds the "backends"
   page and automation. It does not gate selection; the open does.

## 4. Failure scenarios

**KDE Plasma: the wrong `notes.txt`.** A `backup.tar` maintained with
`tar -r`. The proposition's planner lists with the Rust `tar` backend
(streaming, cheap) and shows two `notes.txt` rows. The user drags the second
to an `sftp:` folder in Dolphin; a scored planner that rewards platform
integration for a KIO destination picks the KDE-side backend, and KIO's
`tar:` worker is KArchive (kde.md §5.2). The entry can only be named to it
by path, the one key the two backends share, and `KTar` holds one
`notes.txt`, the *old* one. The user receives different bytes from the row
they chose, with no error anywhere. In my design the job is
`Pinned` to the Rust session and carries `ordinal: 1`; KIO appears only where
kde.md says it earns its place, as the sink.

**GNOME: reviewed one name, extracted another.** The user opens a
downloaded zip; the browser (Rust `zip`) shows `safe.txt`. "Extract" is a
whole-archive verb, so the proposition's planner may prefer the facility
that behaves like Files: libarchive, directly or under gnome-autoar
(gnome.md §4.2; I ran bsdtar, not autoar). libarchive 3.8.10 writes
`evil.txt`. Under my rules the default for a listed document
is the pinned backend; if a rule or the user picks the autoar delegate, its
output sits in staging and is reconciled against the seal before the rename,
so the divergence is a diagnostic and a prompt, not a surprise.

**Windows: preview from a solid 7z.** Double-click a 4 KB file at the end of
a 30 GB solid `.7z`. A per-format flag must say either "7z: random access"
(false for this file: 0008's planner, fed `Independent`, builds
`PerEntryFanOut`, and each worker decodes the block from its start) or "7z:
sequential" (false for every non-solid 7z, which then never fans out). With
session facts the worker reports `SolidBlocks` for this file and the plan is
`SequentialDecode`, with the reason shown.

**macOS: three files out of a Finder zip.** Per-backend "preserves resource
forks" gives the planner a backend that can select but not preserve (Rust
zip) and one that can preserve but not select (`ditto`). Yet the
`__MACOSX/._*` companions are ordinary zip entries any reader can hand over.
As an `ArchiveMetadataApplier` the merge, and quarantine propagation with
it, runs over whichever backend decoded.

## 5. Path and metadata model: amendments

I accept the superset model. Four changes:

```rust
pub enum ArchiveReported<T> { Reported(T), NotReportedByBackend, NotStoredByFormat }

pub struct ArchiveEntryName {
    pub stored: ArchiveReported<ArchiveStoredName>,   // exactly as in the archive
    pub also_stored: Vec<ArchiveAlternateName>,       // zip 0x7075 Unicode Path, pax `path`: which one won, and why
    pub path: ArchiveEntryPath,                       // decoded components + hazards (Absolute, ParentRef, Backslash, DriveLetter, Nul)
    pub decoding: ArchiveNameDecoding,                // encoding; basis: FormatMandates | FlagSaysUtf8 | ExtraField
}                                                     //   | Guessed { confidence } | DecodedByBackend; lossy: bool
pub enum ArchiveStoredName { Bytes(Vec<u8>), Wide(Vec<u16>) }

pub struct DestinationName { pub name: OsString, pub changes: Vec<DestinationNameChange> }
// ReservedDeviceName, TrailingDotOrSpace, ReservedCharacter(char), CaseFoldCollision, NormalisationCollision, LongPathPrefixed
```

- **"Raw bytes" is not universal.** 7z stores names as little-endian
  `wchar_t` (<https://raw.githubusercontent.com/ip7z/7zip/main/DOC/7zFormat.txt>);
  KArchive hands over only a `QString` (`NotReportedByBackend`,
  `DecodedByBackend`). Zip may carry two names for one entry (APPNOTE 4.6.9,
  <https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT>).
- **"Not stored by the format" differs from "this backend did not say"**;
  only the second is a reason to try another backend.
- **The entry path is not the destination name.** Mapping is a separate,
  per-platform, recorded step: on Windows `NUL.txt` is a device, names may not
  end in a dot or space, and `:` is reserved
  (<https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file>);
  on macOS two names may collide after normalisation (macos.md §6.2, medium
  confidence). Linux may write `stored` bytes verbatim when decoding was
  lossy.
- **"Preserves X" is three facts**: the format can store it, this session
  surfaces it (`ArchiveMetadataSurface`), the destination applier can apply
  it. Only the second belongs to a backend.

## 6. Rulings

No conflict with 0003 or 0008; this design leans on both (`BackendChoice` is
serde data, resolution happens in 0008's `Planning` state, staging and
commit stay the engine's; 0008's `BackendId` is `ArchiveBackendId` here, and
0003's `EntryTable` maps `EntryId` to `ArchiveEntryRef`). One refinement requested: `JobPlanFacts` should
take `EntryIndependence` from `ArchiveSessionFacts`, not from the format. A
File Roller D-Bus delegate would bring its own UI (`prompts: OwnUi`) and
touches 0008's "revisit if … a D-Bus service"; I would not ship it in v1.

## 7. What my side costs

- Each passed-over candidate costs a failed open. For zip that is a
  central-directory read; it is bounded and it is the evidence.
- Pinning forgoes "B would extract this faster than A" unless the verified
  hand-off or a re-list is used. I think that is the right default, not a
  free one.
- Three roles are more nouns than one `Backend`. Delegates can land after
  backends and appliers without changing either.
- The floor is not neutral: `zip` 9.10.1 silently collapsed the duplicate
  name. Reporting `anomalies` honestly may need our own central-directory
  walk.
- If many interchangeable entry-level backends with overlapping partial
  capabilities ever exist, scoring would earn its keep. Today's research
  shows two or three, and the proposition's planner can be added later over
  `ArchiveSessionFacts` without changing a trait.
