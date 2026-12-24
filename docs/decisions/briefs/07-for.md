# Motion 07 — brief FOR: probed providers, narrow honest traits, a planner that explains itself

**Summary.** Archive facilities on the four platforms are *partial* and *different-shaped* (KIO's archive workers cannot write, gnome-autoar cannot list, `ditto` cannot select, libarchive cannot edit), so the only design that is honest about them is one where each provider states per format what it can do, proves it with a self-test, and is driven through traits no wider than what it really is. Selection is then a small pure function over that data (hard capability filter, then ordered rules that each carry a written reason) whose whole deliberation is recorded in the job, which is what "intelligently select (or mix)" and "never swallow a fallback" jointly require. I sharpen the proposition in six places, chiefly by handing isolation to Decision 0008, adding the trait shape the motion forgot (whole-archive operators), and defining the backend-neutral entry identity without which "mixing" is unsound; an experiment below shows that two real backends disagree about order, entry set and names for the same ZIP.

## What binds, and what I changed

Decision 0008 binds: backend traits are blocking; backends run inside `run_job`, so in the worker process by default; motion 07 "must not add a second, per-backend helper protocol that carries payload"; entry metadata, identity, selection and `BackendChoice` are `serde` data; identity survives re-opening; `JobEnd::WorkerDied { backend, .. }` feeds health; self-tests that load non-Rust code run under the job host. Decision 0003 binds: listings arrive as `JobEntryBatch`es and the store's `EntryTable` maps `EntryId` to "whatever entry reference a `JobSpec` carries".

1. **Isolation is withdrawn from this motion.** The proposition's "isolated (dlopen / D-Bus / helper process)" becomes: a backend is ordinary blocking code in the worker; *how it reaches its facility* (dlopen, D-Bus call, running the facility's own CLI) is its private business. Why: 0008 already decided it, with better reasons. This also disposes of the "out-of-process for all" alternative: it is the law already, native backends included.
2. **Four trait shapes, not three.** The reader splits into *indexed* and *sequential*; a *whole-archive operator* is added. Why: 0008's plan already needs `EntryIndependence` as a fact, and several platform facilities (gnome-autoar, `ditto`, File Roller's D-Bus service) can only do whole operations: no listing, no entry streams (gnome.md §4, macos.md §6.1). Without a fourth shape they must either be excluded or lie.
3. **"Scored preference" becomes ordered rules with reasons.** A number (Ark's `cli7z` 180 vs `clizip` 160, kde.md §5.3) cannot answer "why?". A rule with a `because` can. Still data, still overridable.
4. **"Update-in-place" splits** into *carry-over rewrite* (copy unchanged entries without recompressing, into a staged archive) and *mutate-in-place*. Why: 0008 makes Add/Delete always `WholeArchive`; true in-place mutation is only legal under `InPlaceBestEffort`, loudly.
5. **Entry identity is specified**, because mixing depends on it (experiment below).
6. **"Not reported" gets a sibling, "not applicable"**: the format has no place for a fact, versus this backend did not tell us. They mean different things.

Two points for the judge to confirm rather than conflicts. (a) 0008's `JobKind` (`List | Extract | Add | Delete | Test`) has no kind for the self-test it says must run under the job host; I add `JobKind::ProbeBackends`. (b) A backend that runs `ditto` or `tar.exe`, or calls File Roller over D-Bus, talks to a process that is not ours. I read 0008's prohibition as aimed at *our own* second protocol; a facility's native interface is not one, and payload flows facility → staging directory, never through a pipe of ours. If the judge reads 0008 more strictly, the CLI/D-Bus delegates go and the rest stands.

## Evidence: backends disagree about the same bytes

Verified by experiment today (script under the litigation scratchpad, `m07for/exp/mk_and_list.py`): a 5-entry stored ZIP whose central directory was rewritten in reverse order, containing `__MACOSX/._a.txt` and one Shift-JIS name without the UTF-8 flag; listed with the `zip` crate 9.10.1 and with system libarchive 3.7.2 through `ctypes`, in the C locale.

| | `zip` 9.10.1 | libarchive seekable | libarchive seekable + `zip:mac-ext=1` |
|---|---|---|---|
| Order | central directory (reversed) | local-header offset | local-header offset |
| Entries | 5 | 5 | **4** (`__MACOSX/._a.txt` folded into `a.txt`) |
| Shift-JIS name | `name()` = `"ô·û{îΩ_____.txt"` (CP437), `name_raw()` = the bytes | `pathname` = the bytes, `pathname_utf8` = NULL; correct UTF-8 once given `zip:hdrcharset=SHIFT_JIS` | same as left |
| Offset | `header_start()` = 224, 188, 78, 42, 0 | `archive_read_header_position` = 0, 35, 77, 124, 223 (not the local-header offsets 0, 42, 78, 188, 224) | — |

The source agrees: the seekable reader keys its tree on `local_header_offset` (`cmp_node`), and `mac-ext` defaults on where `HAVE_COPYFILE_H` is defined, i.e. on macOS [L1]. APPNOTE 6.3.11 says names "SHOULD conform to the original ZIP character encoding" (CP437) unless bit 11 declares UTF-8 [P1]; the `zip` crate says of `name_raw` "The encoding of this data is currently undefined" [Z1]. So: an ordinal is not an identity; the entry *set* is backend-dependent; a decoded name is a guess. Any design that hides these behind one `Vec<Entry { name: String }>` has chosen a liar.

## Types

Names provisional on motion 09. Everything below is `Debug + Clone + Serialize + Deserialize` except the trait objects, which are `Debug`.

```rust
// ---- capability vocabulary (data) ------------------------------------------
pub struct BackendId(pub String);            // "rust-zip", "libarchive", "karchive", "kio-archive",
                                             // "gnome-autoar", "ditto", "apple-archive", "tar-exe", "shell-namespace"
pub struct ArchiveFormat { pub container: ArchiveContainer, pub filters: Vec<ArchiveStreamFilter> } // tar + [zstd]

pub struct BackendFormatCapabilities {
    pub format: ArchiveFormat,
    pub list: Option<BackendListCapability>,      // { raw_paths: bool, entry_set: Native | FoldsAppleDouble, cost: IndexOnly | FullDecode }
    pub read: Option<BackendEntryAccess>,         // Independent | SolidBlocks | SequentialOnly  (feeds 0008's JobPlanFacts)
    pub create: Option<BackendCreateCapability>,  // methods, levels, zip64, deterministic order
    pub rewrite_carrying_over: bool,              // raw-copy unchanged entries into a new archive
    pub mutate_in_place: Option<BackendInPlaceOps>,   // append / hide-entry; only under InPlaceBestEffort
    pub whole_archive: Option<BackendWholeOps>,   // { extract_all, compress, brings_own_ui, progress: PerEntry | Bytes | None }
    pub encryption: BackendEncryptionSupport,     // per scheme: { detect, read, write }; encrypted headers separately
    pub name_encoding_override: bool,             // can be told "names are Shift-JIS"
    pub fidelity: BackendFidelity,                // per facet, { read, write }: unix modes, symlinks, hardlinks, xattrs,
                                                  // AppleDouble/resource forks, NTFS streams + DOS attrs, timestamp precision
    pub locators: Vec<EntryLocatorKind>,          // which identities it can resolve
}
pub enum BackendHealth {
    Healthy   { tested: BackendSelfTestReport },                  // fixture round-trip actually ran, in the worker
    Degraded  { failed: Vec<BackendSelfTestFailure> },            // e.g. "tar+xz: liblzma not linked"
    Absent    { probe: BackendProbeFailure },                     // dlopen error text, missing D-Bus name, exit status, HRESULT
    Quarantined { strikes: Vec<BackendStrike> },                  // from JobEnd::WorkerDied { backend, .. }
    Untested,                                                     // presence known, self-test not yet run: never "Healthy"
}

// ---- traits (blocking; live in the worker) ----------------------------------
pub trait Backend: Debug + Send + Sync {
    fn id(&self) -> BackendId;
    fn probe(&self, cx: &BackendProbeContext) -> BackendProbeReport;      // capabilities + health, per format
    fn open_indexed(&self, src: &ArchiveSource, o: &BackendReadOptions) -> Result<Box<dyn BackendIndexedReader>, BackendError>;
    fn open_sequential(&self, src: &ArchiveSource, o: &BackendReadOptions) -> Result<Box<dyn BackendSequentialReader>, BackendError>;
    fn begin_write(&self, dst: &ArchiveSink, o: &BackendWriteOptions) -> Result<Box<dyn BackendArchiveWriter>, BackendError>;
    fn begin_rewrite(&self, src: &ArchiveSource, dst: &ArchiveSink) -> Result<Box<dyn BackendArchiveRewriter>, BackendError>;
    fn whole_archive(&self) -> Option<&dyn BackendWholeArchiveOperator>;
}   // every method defaults to Err(BackendError::NotOffered { .. }); a backend overrides what it is.

pub trait BackendIndexedReader: Debug + Send {           // zip; 7z non-solid
    fn list(&mut self, sink: &mut dyn FnMut(ArchiveEntryRecord) -> ControlFlow<()>) -> Result<(), BackendError>;
    fn open_entry(&mut self, at: &EntryLocator, secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, BackendError>;
    fn try_clone(&self) -> Result<Box<dyn BackendIndexedReader>, BackendError>;   // 0008 PerEntryFanOut: a handle per worker
}
pub trait BackendSequentialReader: Debug + Send {        // tar.*, solid 7z, anything through libarchive's streaming API
    /// The previous entry's data becomes unreadable when this is called. That is the format, stated in the signature.
    fn next_entry(&mut self) -> Result<Option<(ArchiveEntryRecord, &mut dyn Read)>, BackendError>;
}
pub trait BackendArchiveWriter: Debug + Send {
    fn add(&mut self, meta: &ArchiveEntryMetadata, data: &mut dyn Read) -> Result<BackendWrittenEntry, BackendError>;
    fn finish(self: Box<Self>) -> Result<BackendWriteReport, BackendError>;   // report lists every facet it could not store
}
pub trait BackendArchiveRewriter: BackendArchiveWriter { // rust-zip: ZipWriter::raw_copy_file
    fn carry_over(&mut self, at: &EntryLocator) -> Result<(), BackendError>;
}
pub trait BackendWholeArchiveOperator: Debug + Send + Sync {
    /// `into` is always 0008's staging directory; the engine, not the facility, commits.
    fn extract_all(&self, src: &ArchiveSource, into: &Path, cx: &JobStageContext) -> Result<BackendWholeReport, BackendError>;
    fn compress(&self, inputs: &[PathBuf], dst: &ArchiveSink, cx: &JobStageContext) -> Result<BackendWholeReport, BackendError>;
}

// ---- identity and metadata ---------------------------------------------------
pub struct EntryLocator { pub path: EntryPathRaw, pub occurrence: u32, pub anchor: Option<EntryAnchor> }
pub enum   EntryAnchor  { ZipLocalHeader { offset: u64 }, TarHeader { offset: u64 }, SevenZ { folder: u32, index: u32 } }
// `(raw path bytes, nth occurrence in local-offset order)` is resolvable by every lister and survives re-opening;
// the anchor is an accelerator for backends that list `locators` containing its kind.

pub enum Reported<T> { Value(T), NotReported, NotApplicable }
pub struct EntryPath {
    pub raw: EntryPathRaw,                    // Bytes(Vec<u8>) | Utf16(Vec<u16>) | NotReported (backend gave only a string)
    pub decoded: String,                      // for display and matching; never fed back to a backend
    pub decoding: EntryPathDecoding,          // { encoding, source: DeclaredByFormat | Guessed { confidence } | UserOverride
}                                             //   | DecodedByBackend, lossy: bool }
pub struct ArchiveEntryMetadata {
    pub path: EntryPath,
    pub kind: Reported<EntryKind>,            // File | Directory | Symlink { target: EntryPath } | Hardlink { .. } | Special
    pub size: Reported<u64>,  pub packed_size: Reported<u64>,
    pub modified: Reported<EntryTimestamp>,   // { seconds, nanos, precision: TwoSeconds | Second | HundredNanos | Nanos,
    pub created:  Reported<EntryTimestamp>,   //   zone: Utc | Unspecified }        (DOS time: 2 s, no zone: [P1] 4.4.6)
    pub unix: Reported<EntryUnixAttributes>,  pub dos_attributes: Reported<u32>,
    pub encryption: Reported<EntryEncryption>, pub checksum: Reported<EntryChecksum>,
    pub mac: Reported<EntryMacMetadata>,      pub xattr_count: Reported<u32>,  pub ntfs_stream_count: Reported<u32>,
}

// ---- planning (pure; no I/O; one crate linked by UI process and engine) ------
pub struct BackendPreferenceRule {
    pub when: BackendRuleCondition,           // platform, format, operation, facts ("archive has AppleDouble", "selection < all")
    pub effect: BackendRuleEffect,            // Require(id) | Forbid(id) | PreferOver(id, id) | PreferFirst(id)
    pub because: String,                      // mandatory; shown verbatim in "why this backend?"
    pub origin: BackendRuleOrigin,            // CallerOverride > UserSetting > HealthDemotion > BuiltIn { platform }
}
pub struct BackendChoice {
    pub chosen: BackendId, pub role: BackendRole, pub fallbacks: Vec<BackendId>,
    pub considered: Vec<(BackendId, BackendVerdict)>,   // Eligible { decided_by: Vec<RuleRef> } | Rejected(BackendRejection)
}
pub enum BackendRejection { Absent(..), SelfTestFailed(..), Lacks(BackendCapabilityName), ForbiddenBy(RuleRef),
                            Quarantined(..), CannotResolveLocators { listed_by: BackendId } }
pub fn plan_backend(req: &BackendPlanRequest, registry: &BackendRegistrySnapshot, rules: &[BackendPreferenceRule]) -> BackendChoice;
```

How it meets 0008 and 0003: the UI process calls `plan_backend` against the *cached* registry snapshot (the product of a `ProbeBackends` job, keyed by each library's identity so launch does not re-test) to fill `JobSpec.backend`, and to derive small state for enablement ("can delete", "opening an entry costs a full pass"). The engine re-runs the same function in `Planning` after sniffing the real format, and says so in `JobEvent::Planned` plus a `JobDiagnostic` if the answer changed. Runtime fallback to `fallbacks[0]` is allowed only before anything is committed and only for a `BackendError` classed as *backend* failure (not "archive corrupt", not I/O), and is always a `JobDiagnostic::BackendFellBack { from, to, error }`. The `EntryTable` stores one `EntryLocator` per `EntryId`. A *mixed* plan is legal only if the second backend lists a locator kind the first produced; otherwise it is `Rejected(CannotResolveLocators)`, visibly.

**Paths at the destination are not a backend concern.** One engine module turns an `EntryPath` into a destination name per target filesystem and records each change as a diagnostic: Windows reserved names including `NUL.txt`-style and the superscript-digit forms, trailing dot or space, reserved characters, `\\?\` for length [M1]; macOS names that are not valid UTF-8 (APFS "accepts only valid UTF-8 encoded filenames for creation") and collisions under normalisation- and case-insensitive comparison [A1]; `..`, absolute paths and symlink traversal refused everywhere. Delegates extract into staging and the engine vets the staged tree before commit, because delegates have had to learn this individually (gnome-autoar CVE-2020-36241, CVE-2021-28650; gnome.md §4.1).

## Worked example 1: a Finder-made `Photos.zip` with `__MACOSX/` and a legacy-encoded name; open, preview one, extract all

*List (all four platforms).* `rust-zip` wins by built-in rule "listing requires `raw_paths` when any backend offers it, because re-decoding names must not re-read the archive". The row for the Shift-JIS file shows the detector's guess with `decoding.source = Guessed`; "Reopen names as…" re-decodes from `raw` in the store. `considered` records, per platform:

| | Also considered for List | Verdict |
|---|---|---|
| KDE | `kio-archive` (`zip:`) | Eligible, below: `Lacks(raw_paths)` soft rule. `karchive`: same. |
| GNOME | `libarchive` (dlopen) | Eligible, below. `gnome-autoar`: `Rejected(Lacks(list))`. GVfs `archive://`: `Absent` on GVfs ≥ 1.61.1 (deprecated, off by default; gnome.md §4.3). |
| macOS | system libarchive | `ForbiddenBy("macos.libarchive-is-private": no SDK headers; an App Store submission was flagged, macos.md §6.1)` in store builds; eligible otherwise. Note it would return a *different entry set* (`mac-ext` on). |
| Windows | `shell-namespace` | Eligible if the bind probe succeeded; below. `tar-exe`: `Lacks(raw_paths)`. |

*Preview one entry.* An `Extract` job to a temporary destination; `rust-zip`, `Independent`, anchor `ZipLocalHeader`: one seek.

*Extract all.* GNOME, KDE, Windows: `rust-zip`, `PerEntryFanOut`; `__MACOSX/` entries are extracted as the files they are, with a diagnostic that AppleDouble data was not applied (`fidelity.apple_double.write = false` on those filesystems). macOS: the built-in rule "whole-archive extract of a ZIP with AppleDouble companions prefers `ditto`, because it is Apple's own merge of `__MACOSX` (macos.md §6.1)" selects the `ditto` whole-archive operator into the staging directory; the engine then applies quarantine and commits. Its cost is in the data (`progress: None`, no per-entry conflict prompts), so the same sentence that explains the choice explains the indeterminate progress bar; a user who prefers progress pins `rust-zip` in settings or `with backend "rust-zip"` in AppleScript, and gets the engine's own AppleDouble merge. Extracting a *selection* on macOS rejects `ditto` with `Lacks(select_entries)`: listing by one backend and extracting by another is the motion's "mixing", and here it is sound because both resolve path-plus-occurrence.

## Worked example 2: `scans.rar`, then a crash

There is no Rust floor for RAR (licensing; windows.md §5), so this is where discovery earns its keep.

- **KDE:** `libarchive` (present wherever Ark is: it is Ark's one required backend, kde.md §5.3; it reads rar and rar5, gnome.md §4.2) is dlopened in the worker; the RAR5 fixture round-trips; `read: SequentialOnly`. The window opens with small state "entry access is sequential", so the KDE realiser can say what a double-click on the last entry will cost. `kio-archive`: `Rejected(Lacks(format))` — `archive.json` declares zip, tar, sevenz, ar only.
- **GNOME:** the same via `libarchive.so.13` from the host or the Flatpak runtime; `gnome-autoar` is eligible for extract-all only (`application/vnd.rar` is in its list).
- **Windows:** `tar-exe` (bsdtar in System32 since 1803) is probed by `tar --version` and then by actually extracting the fixture; whether this build's libarchive reads RAR5 is the self-test's answer, not ours. `shell-namespace` is tried by bind; whether Explorer exposes RAR to third-party callers is recorded as unknown in windows.md §5, which is exactly what a probe is for.
- **macOS:** `/usr/bin/tar` likewise, or the private dylib where permitted.
- **Nowhere healthy:** the error is the `considered` list: what was looked for, where, and why each was rejected.

Now the archive is hostile. libarchive's RAR readers have had double frees in each of the last two years (CVE-2025-5914, CVE-2026-14164), and Microsoft's own libarchive shipped two RCEs within months of arriving in Windows (CVE-2024-20696, CVE-2024-20697) [C1]. The worker dies; the host reports `WorkerDied { backend: "libarchive", last_entry, .. }`; the health ledger records a strike against (backend, format, archive fingerprint); that archive is `Quarantined` for that backend at once, the format after strikes on distinct archives. The next plan shows `Rejected(Quarantined)` and offers the fallback or nothing. The user can read the ledger and clear it. Nothing was "smart"; everything was written down.

## Costs, and why they are worth paying

- **`Reported<T>` everywhere is verbose.** Yes. The alternative is mode `0` meaning both "no permissions" and "ZIP made on DOS", and 1980-01-01 meaning both a date and its absence. Defaults destroy information the extraction path needs.
- **Claims need a conformance corpus.** Every capability a backend claims maps to a fixture test it must pass on every platform it exists on; an untested claim is a bug. This is real, recurring work. It is also the only way platform facts stop being folklore, which CLAUDE.md asks for.
- **Platform backends add little function.** The research is frank: KArchive offers "nothing a user would notice" over Rust; on Windows the facilities are "weaker than a native Rust backend". The owner asked for discovery as the experiment, not for function. The design makes each platform backend *cheap to add and safe to be wrong*: one struct, an honest capability table, a fixture. A first milestone needs only the Rust floor, libarchive by dlopen, and one whole-archive operator.
- **Mixed plans can disagree.** Hence locators, the fingerprint 0008 already carries, and refusing a mix that cannot resolve identities.

## The alternatives

**libarchive everywhere.** It "exists on all four platforms" only as: a private dylib on macOS, a CLI plus an undocumented in-Explorer copy on Windows, and a per-distro build on Linux whose codecs vary (gnome.md §4.5: "a libarchive built without liblzma loads fine and fails on `.tar.xz`"). Making it *the* backend therefore means vendoring a C parser of untrusted input into four cross-compiled closures, against VISION's "native-Rust backends are the floor" and the cross-compilation goal, or else needing exactly the per-format probing proposed here. Its API is streaming, it cannot carry entries over without recompressing, and its name handling depends on options the caller must know to set (table above). Under the proposition libarchive can still win most Linux rows; it simply has to say what it is.

**A VFS.** The platforms' own archive VFSes are the evidence against: all four KIO archive protocols declare `writing: false` (kde.md §5.2), and GVfs's `archive://` is read-only, has no seek, and is deprecated and off by default. A tree of handles promises that `open(last entry)` and `write` are ordinary operations; for tar.zst and for ZIP mutation they are not, and the abstraction has nowhere to say so. Decision 0003 already builds the tree in the store from batches, and 0008 already owns staging and commit, which a handle model cannot express. A VFS *view* can be layered over these traits later; the reverse is not possible.

**No planner.** The fixed priority list survives as the built-in rule table. What "planner" adds is three things the project's rules already demand: the capability filter (without it KIO is asked to write and fails), health, and the recorded verdict list ("never swallow an error into a fallback without recording that it happened"; "heuristics must be overridable … and the reasoning written down"). It is a pure function over data, table-testable with no platform present. Ark ships the same idea with numbers and a settings page; this version replaces the numbers with reasons.

## Sources

- [L1] libarchive `archive_read_support_format_zip.c` (master, 3.9.0dev): `cmp_node`, `process_mac_extensions`, `hdrcharset`. <https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive_read_support_format_zip.c>; `archive.h`: <https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive.h>
- [P1] PKWARE APPNOTE 6.3.11 (revised 2026-11-06), 4.4.6, 4.4.17, Appendix D. <https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT>
- [Z1] `zip` 9.10.1: `ZipFile::name_raw`, `header_start`; `ZipWriter::raw_copy_file`, `new_append`, `hide_file`. <https://docs.rs/zip/9.10.1/zip/read/struct.ZipFile.html>, <https://docs.rs/zip/9.10.1/zip/write/struct.ZipWriter.html>. `tar` 0.4.47 `Archive::entries` ("each entry … in sequence"): <https://docs.rs/tar/0.4.47/tar/struct.Archive.html>
- [M1] "Naming Files, Paths, and Namespaces". <https://learn.microsoft.com/windows/win32/fileio/naming-a-file>
- [A1] Apple File System Guide, FAQ (retired document). <https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html>
- [C1] CVE records: <https://cveawg.mitre.org/api/cve/CVE-2025-5914>, <https://cveawg.mitre.org/api/cve/CVE-2026-14164>, <https://cveawg.mitre.org/api/cve/CVE-2024-20696>, <https://cveawg.mitre.org/api/cve/CVE-2024-20697>
- Platform facility facts are from `docs/research/{kde,gnome,macos,windows}.md` at the sections cited inline. Not verified by me: that Apple's or Microsoft's bsdtar builds read RAR5; that `ditto` reports nothing usable as progress.
