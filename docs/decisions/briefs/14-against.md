# Motion 14 — brief against the proposition

**Position.** An archive whose contents can be listed should be listed by default, on all four platforms alike, under a standing notice that names the disagreement and offers the other reading; refusal is kept for what cannot be listed, and for *acting* on such an archive when nobody has looked at it.
The proposition's "refusal by default" would hold only on Windows, because on the other three platforms 0007's chain passes the refused file to `libarchive`, which opens most of these files by rules of its own; and its lenient mode, `DirectoryDecides`, does not say *which* directory, which is the whole question.
I champion **a named reading**: `ArchiveOpenOptions::reading`, defaulting to "the best one, disclosed", with `Undisputed` as the strict option and `At(directory)` for the person who knows better.

Experiments were run on 2026-12-25 on `tests/corpus/zip` and on Go 1.27.5's test data, with libarchive 3.8.10 (default options, zip reader only), Python 3.13.18 `zipfile`, UnZip 6.00 (Debian) and Go 1.27.5. The scripts are in `/tmp/claude-0/s/696068242576/scratchpad/litigation/a14/` and will not persist. Our `libarchive` backend is still a stub (M6.B), so what I say about the chain is 0007's ruled order and today's `resolve.rs`, combined with what the library itself does.

## What the proposition gets right

- The choice belongs in `ArchiveOpenOptions` and so in the seal. A second `rust-zip` candidate would be a policy dressed as a backend, and `BackendId` would stop meaning "whose code".
- A fact that can hold for every entry must not be a list. A count and a mark on the record is the right shape.
- Contradictory archives are rare: 2 of 498 here, both made to be wrong (`zip-listing-scale.md`). Neither side can claim that users meet this daily.
- Refusing is right at a gate. PyPI rejects uploads with trailing data, several end records or mismatched headers (<https://blog.pypi.org/posts/2025-08-07-wheel-archive-confusion-attacks/>). But PyPI distributes to machines that will not look. A person opening a file in an archive manager *is* looking.

## 1. The refusal is not the default on three platforms

0007 D4 continues the chain on any `BackendRefusal`. For zip the shipped order is `rust-zip`, `libarchive` on GNOME, KDE and macOS, and `rust-zip` alone on Windows. This is what follows the refusal:

| Fixture | `rust-zip` | libarchive 3.8.10 | `unzip` | Python |
|---|---|---|---|---|
| `two-ends` | refused | lists the later archive | the same | the same |
| `cut-comment` | refused | lists 3 | the same 3, "caution" | the same 3 |
| `count-too-large`, `count-too-small` | refused | lists 3 | the same 3, "error" | the same 3 |
| `zip64-disagrees` | refused | lists 3 | the same 3 | the same 3 |
| `comment-truncated` (Go's) | refused | lists `FILE` | the same | the same |
| `two-ends-one-split` | refused | **lists the *first* archive** | the second | the second |
| `two-directories`, `test-badbase` (Go's) | refused | refused | lists 1 | lists 1 |

(Go sides with refusal more often: it lists `two-ends`, `two-ends-one-split`, `zip64-disagrees`, `two-directories` and
`test-badbase`, and refuses the others in this table.)

So the proposition's default gives one file three outcomes: opened by another reader's rules on Linux and macOS, refused on Windows, and refused in an App Store build, where `libarchive` is excluded. The motion does not mention this. If the judge repairs it by stopping the chain, the refusal becomes real, and what 0007 relied on for leniency is gone everywhere.

**The recovery is also worse than what was refused.** After the hand-over, `libarchive` decides, and it does not go by the directory: for `cdlh.zip` it lists `evil.txt`, where `rust-zip`, Python, Go and `unzip` list `safe.txt`. A reader that knows the rules, and could state the contradiction exactly, refuses in favour of one that does neither.

## 2. `DirectoryDecides` answers a question nobody asked

It "lists what the central directory it chose says". The archives in dispute are those with a choice of directories. For `test-badbase.zip`:

- by its length, the directory starts at 1032 and holds one entry (Python and `unzip` list that one);
- by its stated place, it starts at 954 and holds two (Go lists both).

Both runs of records end exactly at the end record. "Open Anyway" would pick one, by a rule the proposition leaves unwritten, and could not offer the other. The person "who knows better" is given a switch that means "proceed", not a way to say what they know.

## 3. The alternative: a named reading

```rust
// diogenes-archive-model, format.rs
pub struct ArchiveOpenOptions {
    pub name_encoding: Option<EntryNameEncoding>,
    pub reading: ArchiveReadingChoice,
}
/// Which description to go by, if an archive has more than one.
#[derive(Default, /* Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize */)]
pub enum ArchiveReadingChoice {
    /// The backend's best reading. What disagrees is in the facts.
    #[default] Disclosed,
    /// No listing unless every description of the whole agrees.
    Undisputed,
    /// This directory and no other: one of `ArchiveDispute::other_readings`.
    At(JobArchiveCentralDirectory),              // exists: { offset, len }
}

// session.rs; a field of ArchiveSessionFacts
pub dispute: Option<ArchiveDispute>,
/// The archive describes itself in more than one way. Bounded: a zip has few end records worth following.
pub struct ArchiveDispute {
    pub contradictions: Vec<ArchiveContradiction>,   // at most 8
    pub other_readings: Vec<ArchiveReading>,         // at most 3; may be empty
    pub not_listed: u32,                             // how many more of either
}
pub struct ArchiveReading { pub directory: JobArchiveCentralDirectory, pub entries: u64 }
pub enum ArchiveContradiction {
    EndsTwice, CommentCutOff,
    EntryCount { claimed: u64, found: u64 },
    DirectoryPlace { by_place: u64, by_length: Option<u64> },
    TwoZip64Ends, Zip64Disagrees { what: String }, ClaimsOtherVolumes,
}
```

**The rule for "best"**, to be written in `rust-zip`'s documentation beside its other rules: take the last end record. A candidate directory is a run of whole records from where the end record says it starts, by place or by length, *exactly up to the end records*. If both are, the one with more records wins, since the shorter is a tail of the longer. If none is, the archive is `Malformed` as today. Disk numbers that claim other volumes are believed, as today, unless the run is complete *and* there is a local header in this file at every place the directory gives. I ran the rule for runs as a script, reading only the old (not the zip64) end record, over these refused fixtures:

- `test-badbase` gives 2 entries, as Go does.
- `two-directories` gives `second-archive.txt`: the run from the stated place stops short of the end.
- `count-too-large`, `count-too-small`, `cut-comment`, `zip64-disagrees`, `zip64-lies` and `directory-outside` give their 3 entries.
- `directory-too-short`, `cut-directory` and `entry-after-signature` stay refused: no run reaches the end.

An other reading is any other complete run, including one from an earlier end record. In `comment-truncated.zip` that finds `file` beside `FILE`, which is what the file was made to hide.

**Seal and identity.** The option is in the seal, as the proposition wants. Which directory was used is there already: `JobArchiveFingerprint::zip_central_directory` holds its offset and length. The same build, bytes and options give the same ordinals, so 0007 D5 stands. An `EntryRef` cannot cross readings.

**The chain.** Under `Disclosed`, `rust-zip` opens the file, so no weaker reader is reached. Under `Undisputed` the refusal must stop the chain, or `libarchive` undoes it. 0016 anticipates this ("Revisit if: a candidate wants to stop the chain for a fourth reason"):

```rust
BackendAttemptError::Disputed(ArchiveDispute)       // stops, like PasswordRequired
JobError::ArchiveDisputed { archive: JobWirePath, dispute: ArchiveDispute }
```

`OpenedLeniently` stays as it is for real `Malformed` refusals.

**Looking is free; acting blind is not.** This is where the danger is, so it is where refusal belongs.

| Request | Default |
|---|---|
| A person opens it (any `Attended` origin) | `Disclosed`: listed, with the notice |
| A job on a listed document (`Pinned`) | goes ahead, on the reading the person sees |
| Extraction with no listing (a file manager's verb) | `Undisputed`: fails with "Open it to see what it contains." |
| A script (`RequestAttendance::Unattended`) | `Undisputed`; it can pass `Disclosed` or `At`, and read `dispute` from the error |

`RequestOrigin::attendance()` already makes the last distinction, in one place.

## 4. What the user sees

Heading: **"This archive describes its contents in more than one way"**. Text: "Other apps may show different files." With another complete reading, one action: **"Show the Other Contents"**, which lists again with `At(..)`. If there are several, it asks which, by number of files.

| Platform | Place |
|---|---|
| GNOME | an `AdwBanner` over the list |
| KDE | a `KMessageWidget` of type `Warning` over the list |
| Windows | an `InfoBar` of severity `Warning`, not closable |
| macOS | the notice over the list |

These are the "some was read" column of 0020 item 1, so each platform has already been assigned the widget. No backend is named; the exact claims and offsets go to the archive's properties and the log.

*A cost I concede.* `NoticePart::shown_when` is an observable with one value for the whole app until 0017's motion A is decided. Until then this has to be a slot of the browser scene that the store fills for each document, as `UnreadablePart` is. The proposition pays as much: `UnreadablePart::way_out` is "the one action", the GNOME and KDE plans have one button, and the archiver's is already "Open". An "Open Anyway" beside it is a new field in the vocabulary and in four plans. On macOS, 0020 has that failure as an alert whose dismissal closes the document.

## 5. Facts about every entry

```rust
pub struct EntryRecord { /* … */ pub own_header: EntryOwnHeader }     // a bit set: NAME | SIZE | METHOD | CHECKSUM
ArchiveAnomaly::OwnHeadersDisagree { name: u64, size: u64, method: u64, checksum: u64 }   // replaces LocalNameDisagrees
ArchiveAnomaly::AppendedData { bytes: u64 }
ArchiveAnomaly::EntriesShareData { entries: u64 }
```

- **No `first: [ordinal; ≤8]`.** The mark on the record already says which, for all of them; eight ordinals are a second, partial statement of it. The anomaly is then four counts for any archive. A list shows the mark as a cell state, and a filter can find it.
- Where general-purpose bit 3 is set, sizes and checksum in the own header are zero by design, and are not a disagreement.
- **Not "unreferenced bytes between entries"** as an anomaly that is announced. Android's APK Signing Block lies "immediately before the ZIP Central Directory" (<https://source.android.com/docs/security/features/apksigning/v2>), where no entry points. The proposition would flag every APK signed that way. If it is wanted, it is a number among the properties.
- None of these raises the notice of section 4 by itself, except a disagreeing name, for which some readers do show another file.

**Extraction (M2.E).** The proposition fails an entry "whose own header disagrees". That rejects sound data over a wrong duplicate. Better: decode by the directory's method and sizes and check against the directory's checksum. If the data verifies, the entry is extracted and the mark reported. If not, it fails, and the message gives both claims. A *name* that disagrees never fails an entry: in the corpus, `flag-disagrees.zip` is one harmless `über.txt`, and under the proposition's wording as I read it ("an entry whose own header disagrees") it could not be extracted.

## 6. Two scenarios

**A. The same attachment on Windows and on KDE.** A colleague's tool writes a wrong entry count (`count-too-small.zip`). libarchive, Python and `unzip` all list the same three files.

- *Proposition.* On Windows 11 the window says that the archive could not be opened, and offers "Open Anyway", a phrase that asks the person to accept a risk without saying which. On Plasma the same file opens through `libarchive`. Two "peer" platforms disagree about whether a file is an archive.
- *Alternative.* The three files are listed on both, by the same code, under the same sentence.

**B. A crafted archive on GNOME.** `two-ends-one-split.zip` has two archives in it. `rust-zip` refuses it, but as `Unsupported(MultiVolume)`, not as `Malformed`. `libarchive` then lists `folder/`, `folder/stored.txt`, `deflated.txt`, where Go, Python and `unzip` list `the-other-archive.txt`.

- *Proposition.* The window shows the contents that no other tested reader shows. And `resolve.rs` adds `OpenedLeniently` only for `Malformed`, so **no anomaly is recorded**; the only trace is in `passed_over`. This is exactly the attack `0022` set out to stop, let through by the refusal. On Windows the file is refused as a multi-volume archive, which is not a contradiction in the proposition's terms, so "Open Anyway" need not even appear.
- *Alternative.* The last end record claims other volumes, but its directory is a complete run, and at the place it gives for its entry there is a local header (that of `folder/`, so the entry also gets the `NAME` mark). `rust-zip` lists `the-other-archive.txt`, names `ClaimsOtherVolumes` and `EndsTwice`, and offers the other three files.

## 7. The strongest objections

**"People ignore banners."** Some will. They will also click "Open Anyway", with less information, since that page can show no files. And refusal sends them to a tool with a different rule. Two that I checked do speak up, so the motion's "say nothing" is too strong: `unzip` lists `two-directories.zip` with "125 extra bytes at beginning or within zipfile (attempting to process anyway)", and 7-Zip's handler has `HeadersError` as a flag *of an opened archive*, set for instance when the claimed count exceeds the items found (<https://github.com/ip7z/7zip/blob/main/CPP/7zip/Archive/Zip/ZipIn.cpp>, `ZipHandler.cpp`; read, not run). Opening and saying so is an existing practice, and ours can say it better.

**"A safe default is a default, not a ceiling."** Agreed, and the preference cuts both ways: `Undisputed` is there for whoever wants it, and is what scripts get. The question is which default expresses the intent of a program whose job is to show what is in an archive.

**"More code in the parser."** Yes: following two candidate runs instead of one, within the tail already read and the directory itself. The bound of `0022` item 1 applies to each reading separately, and another reading is counted when the archive is opened, not listed.

## 8. What changes

- **Now (M1):** the `reading` option, `ArchiveDispute`, `Disputed` as a fourth stop, the rule in `end.rs`, `own_header` and the counts, `AppendedData`; expected files for the refused fixtures; `test-badbase`'s shape added to the corpus.
- **M1/M2 idiom packages:** the slot and its four plan nodes. Until a platform has its node, the realiser shows the words and logs the missing node, as 0020 item 1.1 has it.
- **M2.E:** extraction as in section 5; `EntriesShareData`.
- **M4.A–C:** `reading` as a parameter of the scripted open, `dispute` as a property.
- **M6.B:** test that a disputed zip never reaches `libarchive` by default.

## Not checked

Windows Explorer's own zip folders, Archive Utility, Ark and File Roller were not run on these files. How often contradictory archives occur beyond this machine's 498 is unknown.
