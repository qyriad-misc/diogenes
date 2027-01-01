# Decision 0024: Contradictory archives — one set of files is opened and its false statements reported; two sets are refused until someone says which

## Status

Decided 2026-12-25; litigated (motion 14; briefs `briefs/14-for.md`, `briefs/14-against.md`). A
synthesis. It settles `0022` "Referred" 1–3, and amends `0007` D3 (`rust-zip`) and D4.2,
`0016` item 1, `0020` item 1 and `0022` item 2 (listed under "Consequences").

| Question | Outcome |
|---|---|
| What is refused by default | only an archive that leads to **two different directories**. That stops the chain, on every platform |
| What is opened with a remark | an archive with one directory and a wrong statement about it |
| The way past a refusal | `ArchiveOpenOptions::reading`; "Open Anyway" on the page; a parameter for scripts |
| Anomalies that can hold for every entry | four counts for the archive, four flags on the entry's record |
| An own header that disagrees, at extraction | the directory's word is used and its checksum must hold; only then does the entry fail |

## Decision

### 1. The line: how many places can the directory start at?

Both briefs put the line in the wrong place, one by refusing every wrong number and the other by
opening archives with two contents. `rust-zip` decides by counting **starts**.

1. **Which end records are followed.** The last one that leads somewhere (`0022` item 2). Also each
   earlier one in the tail whose comment reaches exactly to the end of the file; and, *if the last
   one's comment is cut off*, every earlier one in the tail.
2. **What each says.** The zip64 end records count (at the locator's place, and straight before the
   locator), and so do the old record's own fields where they are not all ones. Each names a start
   twice: by **place** (its offset; nothing is shifted) and by **length** (back from where the first
   of its end records begins; what the archive's offsets are short by is the shift, or 0 if they
   are too large).
3. **A start counts** if a directory record's signature is there, or if it is the directory's end
   (an empty archive). Two starts are the same if offset and shift are the same.
4. **A reading** is a start from which whole records, and at most a digital signature, reach exactly
   to the end records.

| Starts | Readings | Outcome |
|---|---|---|
| none | – | `Malformed`, or `NotThisFormat`, as today |
| one | none | `Malformed`, as today (`cut-directory`, `directory-too-short`, `entry-after-signature`) |
| one | one | **opened**. Each false statement about it is an `EndRecordWrong` |
| two or more | any number | **`Disputed`**: refused, and the chain stops |

- Counting stops at four starts, so at most four are walked.
- One start, and an end record that claims other volumes: `Unsupported(MultiVolume)`, as today. If
  there are several starts, it is a start like the others, and the archive is `Disputed`.
- Encrypted headers and `0022` item 1's bound are unchanged. The bound holds for the reading that is
  opened, whatever the options.

What this does to the fixtures (run, see "What was checked"):

| Was refused, now opened with a remark | Stays refused, now `Disputed` |
|---|---|
| `count-too-small`, `count-too-large`, `cut-comment`, `zip64-disagrees`, `zip64-lies`, `zip64-two-ends`, `directory-outside`, `directory-too-long`; Go's `test-baddirsz` | `two-ends`, `two-ends-one-split` (was `MultiVolume`), `two-directories`; Go's `test-badbase`, `comment-truncated` |

### 2. The types

```rust
// ---- diogenes-archive-model, format.rs -------------------------------------
pub struct ArchiveOpenOptions {
    pub name_encoding: Option<EntryNameEncoding>,
    pub reading: ArchiveReadingChoice,
}
/// What to do with an archive that leads to more than one directory.
#[derive(Default)]
pub enum ArchiveReadingChoice {
    /// Do not open it.
    #[default] Undisputed,
    /// Open the reading the backend's written rule prefers, and report the dispute.
    Preferred,
    /// Open this one: one of `ArchiveDispute::readings`.
    At(JobArchiveCentralDirectory),
}

// ---- diogenes-archive-model, session.rs ------------------------------------
pub struct ArchiveDispute {
    /// What leads where, with offsets. For the log and for scripts, not for a page.
    pub what: String,
    /// Those that can be opened, the preferred one first. At most 4; may be empty.
    pub readings: Vec<ArchiveReading>,
}
pub struct ArchiveReading { pub directory: JobArchiveCentralDirectory, pub entries: u64 }

pub enum ArchiveAnomaly {
    DuplicateNames { count: u64 },
    PrependedData { bytes: u64 },
    OpenedLeniently { refused_by: BackendCandidate, text: String },
    // new. `LocalNameDisagrees { ordinal }` is removed.
    /// Opened by `Preferred` or `At`, though it leads elsewhere too.
    Disputed(ArchiveDispute),
    /// At most one for each `about`.
    EndRecordWrong { about: ArchiveEndStatement, what: String },
    /// How many entries' own headers disagree with the directory, on each point.
    OwnHeadersDisagree { name: u64, size: u64, method: u64, checksum: u64 },
    TrailingData { bytes: u64 },
}
pub enum ArchiveEndStatement { EntryCount, DirectoryPlace, DirectoryLength, CommentLength, Volumes, Zip64 }

pub struct ArchiveSessionFacts { /* … */
    /// Whether this backend looks for contradictions at all. `false`: that
    /// `anomalies` names none means nothing.
    pub compares_descriptions: bool,
}
impl ArchiveSessionFacts {
    /// Whether another program may show other files: any of `Disputed`, `EndRecordWrong`,
    /// `OpenedLeniently`, or `OwnHeadersDisagree` with `name > 0`.
    pub fn others_may_show_different_files(&self) -> bool;
}

// ---- diogenes-archive-model, identity.rs -----------------------------------
pub struct EntryRecord { /* … */ pub own_header_disagrees: EntryOwnHeaderDisagreement }
#[derive(Default)]
pub struct EntryOwnHeaderDisagreement { pub name: bool, pub size: bool, pub method: bool, pub checksum: bool }

// ---- diogenes-archive, error.rs: the fourth that stops the chain ------------
BackendAttemptError::Disputed(Box<ArchiveDispute>)
// ---- diogenes-job-proto, error.rs -------------------------------------------
JobError::ArchiveDisputed { archive: JobWirePath, by: BackendCandidate, asked: ArchiveReadingChoice, dispute: Box<ArchiveDispute> }
// ---- diogenes-job-model, prompt.rs ------------------------------------------
pub struct JobFailure { /* … */ pub way_past: Option<JobFailureWayPast> }
pub enum JobFailureWayPast { OpenPreferredReading }
```

1. **The preferred reading**: the last end record's before an earlier one's; within a record zip64
   before the old fields, then place before length. The first *complete* one in that order. So
   `test-badbase` lists both its files, as Go does.
2. `Preferred` with no complete reading, or `At` naming one that is not there, is `Disputed` again.
   `At` naming the only reading of an undisputed archive opens it.
3. `Disputed` says that readers are led to different places. That there is nothing to choose
   (`readings` is empty) means that there is no way past.
4. **The seal** contains the option, as it does `name_encoding`; the fingerprint already says which
   directory was used. A `Pinned` job opens with its seal's options. `EntryCheck` and the listing's
   digest do **not** change: the flags describe an entry and do not identify it.
5. **The chain.** `Disputed` ends the job, like a wanted password. A backend that does not look for
   contradictions sets `compares_descriptions: false`, ignores `Undisputed` and `Preferred`, and refuses
   `At` with `Unsupported(Other(..))`. It can come first only through a rule or exclusion that is
   recorded. `Malformed` still continues the chain and is still recorded as `OpenedLeniently`.
6. **One default for everybody**: person, script, and a verb of the file manager. An archive that
   nobody listed is extracted with the same options (`0014` Deferred 5).

**What an own header's disagreement is.** Compared with the directory after zip64 fields and a valid
Unicode Path field are resolved. `size` is either size. With flag bit 3, a size or checksum of zero
is no statement; another value is. An entry with *no* header is not counted here: its missing
`data_offset` says so.

### 3. What a person sees

**Refused.** The page of `0020`, with one more action. `UnreadablePart` gains
`way_past: Option<ActionId>`, offered only if the failure's `way_past` is `Some`, which `failure.rs`
sets if `readings` is not empty.

> **Could Not Open Archive**
> This archive describes its contents in more than one way, and other apps may show different files.
> One description has 2 items, another has 1. *(only with two or more readings)*
> If it was downloaded or copied, get it again. If you know where it came from, you can open it anyway.
> [Open…] [Open Anyway]

Without a way past the last sentence is left out. No backend is named and no offset given; both are in the
log and in the typed error.

**Opened, and `others_may_show_different_files()`.** A standing notice over the list, as long as the
document is open: *"This archive describes its contents in more than one way. Other apps may show
different files."* It has no button. It is a new slot, because `NoticePart`'s observable has one value
for the whole app (`0017` motion A):

```rust
// diogenes-ui-model, scene.rs
/// Above contents that other programs may show differently. When, is the store's to say.
pub struct ContentsInDoubtPart { pub id: PartId, pub message: MessageKey, pub offered_on: PlatformSet }
BrowserSceneDeclaration::in_doubt: Option<ContentsInDoubtPart>
// diogenes-store
impl StoreView<'_> { pub fn is_in_doubt(&self, document: DocumentId) -> bool; }
```

| | Refused: "Open Anyway" | Opened: the notice |
|---|---|---|
| GNOME | a second, plain button on the status page, under the suggested one | `AdwBanner`, no button |
| KDE | a second action of the `KMessageWidget` (`Error`) | `KMessageWidget`, `Warning`, not closable |
| macOS | the alert's second, non-default button. If pressed, the window stays | the notice over the list |
| Windows | the `InfoBar`'s `ActionButton`; "Open" gives it up here, being on the command bar | `InfoBar`, `Warning`, `IsClosable=false` |

- "Open Anyway" performs the operation `OpenAnyway` on the failed document, which lists that document
  again with `Preferred`. Nothing remembers it: opening the file anew asks again.
- An action that is named only by a `way_past` is placed there and nowhere else. No menu, menu bar
  or toolbar owes it a place, and conformance must not ask for one.
- Duplicates, data before or after the archive, and own headers that differ in size, method or checksum raise
  **no** notice. They belong among the archive's properties, and with M2.E in the job's report.

**Scripts** get `ArchiveDisputed`, typed, with the readings. The open operation gains `reading`: a
`Choice` of `undisputed` (default) and `preferred`. The false statements are in the facts, so a
caller that wants to be stricter can be.

**A row** is marked by `CollectionSnapshot::is_in_doubt(entry) -> bool`, any of the record's four
flags. It is shown as an emblem on the kind's icon with an accessible description, never by colour alone.

### 4. Extraction (M2.E)

| The entry | What happens |
|---|---|
| Own header has another name | extracted under the listed name; a diagnostic |
| Own header has another size, method or checksum | decoded by the directory's method and sizes, checked against the directory's checksum. If it holds: extracted, with a diagnostic. If not: **that entry fails**, and the message has both claims |
| No own header where the directory says | that entry fails |
| Shares data with others | extracted, within the bound M2.E owes by `0022` item 1 |

`Undisputed` and `Preferred` do not differ in this.

### 5. Not named now

- **Bytes between entries.** No anomaly.
- **Entries that share data.** M2.E adds `EntriesShareData { entries: u64 }` with its bound, since only
  it computes the extents.

## Why

**One directory, wrong number: open.** If every end record leads to one start and the records from there
fill the space exactly, there is one set of files. We list all of it. A reader that believes the wrong
number shows the same files, fewer, or none; in the experiment no reader showed one that we would
not. So nothing is hidden from the person who looks, which is what the refusal was for. And the program's
purpose is to show what is in an archive: refusing three files because a number says one obstructs, where
saying so informs.

**Two starts: refuse.** Here the list itself is the danger. A list looks like an answer, entries can
be dragged from it, and a script has no banner to read. The *against* brief saw this and made refusal
the default for scripts and unlisted extraction only. One file would then open by a double click and
fail by "Extract Here", by a rule about who asked. One default is easier to state, to test and to
explain. It costs an honest person one click, and only one kind of file needs it.

**The chain must stop.** Both briefs show it. If it does not, "refused" is true on Windows alone, and
`libarchive` opens `two-ends-one-split.zip` with files that Go, Python and `unzip` do not show. Today
that would not even be recorded, because the refusal was `Unsupported`. The motion's idea of a
lenient second `rust-zip` fails for the reason both give: a policy would be spelled as a backend.

**A choice of reading and not a permission.** "The directory decides" does not answer which directory.
The person gets one button, because two lists cannot be judged from a page; whoever can judge gets `At`.
The rule for `Preferred` is written down because a seal must be reproducible.

**Starts, not only complete readings.** The *against* brief counts complete runs. By that
`two-directories.zip` has one, and would be shown without the file that Go shows. A start is where
some reader begins, whether or not it gets to the end. This is also the check the code makes now.

**Counts and flags, without the first eight ordinals.** The flags say which, for all of them. Eight ordinals
are a second and partial statement of the same thing.

**Extracting by the directory.** What was listed is what the directory says; data that has the listed
size and checksum is what was promised. Failing it because a duplicate field is wrong would withhold
sound data, and there is no other way to get it out.

**No word for gaps.** Nothing would follow from it. Signed APKs always have one, and since data
descriptors have no fixed length, the number would be a guess.

## What was checked

2026-12-25, Linux. Scratch work in
`/tmp/claude-0/s/696068242576/scratchpad/litigation/j14/` (will not persist).

- **The rule of item 1**, as a short Python script (not our Rust code), over the corpus and 494
  archives found on this machine: the tables above are its output. Of the 494, 488 open without a
  remark, three have trailing data, one has a wrong length, two are `Disputed`. **All six that are
  not plain are Go's test files.**
- **Readers** on 18 disputed or damaged fixtures: Go 1.27.5, Python's `zipfile`, `unzip` 6.00, and the
  system's libarchive **3.7.2** (the briefs used 3.8.10; same results where they overlap). On the
  fixtures the rule now opens, every reader listed the same files or gave an error. On `two-ends-one-split`,
  libarchive lists the first archive and the others the second. On `two-directories`, Go lists
  `first.txt`, Python and `unzip` `second-archive.txt`, libarchive fails. On `test-badbase`, Go lists 2,
  Python and `unzip` 1, libarchive fails. `cdlh.zip` is `evil.txt` to libarchive only.
- **A third honest file is refused today.** `test-baddirsz.zip` (directory length 16 too small)
  is listed by Go and `unzip`, not by Python. It is the archive "that Python refuses too" in
  `zip-listing-scale.md`. `comment-truncated.zip` does hold a second directory, listing `file`, behind an
  earlier end record; Go's test says older versions of Go extracted that one.
- **Own headers** against the directory, 152 307 entries in 493 archives: no difference in name, size,
  method or checksum. One entry, in `test-badbase`, has no header where Python looks.
- **uv** (<https://astral.sh/blog/uv-security-advisory-cve-2025-54368>): of 15 000 packages, three had such
  errors, "each of which is innocent"; there is an override, `UV_INSECURE_NO_ZIP_VALIDATION=1`. The *for*
  brief cites the three and leaves out "innocent".
- **PyPI** (<https://blog.pypi.org/posts/2025-08-07-wheel-archive-confusion-attacks/>): rejects trailing
  data, several end records and mismatched headers; 13 460 of 13 468 projects had no issue.
- **The parser study** (<https://www.usenix.org/system/files/usenixsecurity25-you.pdf>, §7.2) says what the
  *for* brief quotes, exceptions included. It speaks of a *service*, not of a viewer.
- **APK Signing Block** "immediately before the ZIP Central Directory":
  <https://source.android.com/docs/security/features/apksigning/v2>.
- **Widgets:** a banner is for "persistent states" and has one optional button
  (<https://developer.gnome.org/hig/patterns/feedback/banners.html>); `KMessageWidget` makes a button for
  each action (<https://api.kde.org/kmessagewidget.html>); `InfoBar` has one `ActionButton`, more only as
  custom content (<https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/infobar>). "Open
  Anyway" is Apple's label for overriding a security warning (<https://support.apple.com/en-us/102445>).
- **Code read:** `end.rs`, `session.rs`, `resolve.rs`, `failure.rs`. `OpenedLeniently` is added for
  `Malformed` only, as both briefs say.

**Not checked:** the Rust implementation of the rule, any of the UI, Explorer, Archive Utility, Ark, File
Roller, 7-Zip running, and how common such archives are elsewhere.

## What the losing side got right

Neither proposal stands as filed.

*For the proposition (refuse every contradiction).*
- A refusal comes before anything has used the wrong reading; a banner over a plausible list comes after.
  If people are fooled by an archive of item 1's third row, this is the argument to return to.
- PyPI and uv refuse wrong numbers too, and lost next to nothing by it.

*Against it (open the best reading, disclosed).*
- "Open Anyway" asks someone to accept a risk without seeing the files. The person at the window *is*
  looking, and the notice with a "Show the Other Contents" button would let them compare. That button is
  the first thing to add if the page proves to be a dead end.
- The danger is in acting without looking, not in looking. If the one default is felt to obstruct, let
  attended opens use `Preferred`: the types here allow it with one line in the store.
- 7-Zip and `unzip` open and say so. It is an established practice.

## Consequences for other areas

**Amended rulings** (each record's "Amendments" to be appended by whoever applies this):

| Record | What changes |
|---|---|
| `0007` D3 | `rust-zip` refuses two starts, not every disagreement of its end records |
| `0007` D4.2, `0016` item 1 | a fourth thing stops the chain: `Disputed` |
| `0020` item 1 | `UnreadablePart::way_past`; the slot `in_doubt` |
| `0022` item 2 | rows 1 and 3: `Disputed` if there are two starts. Row 2 (two zip64 records): refused only if they lead to two starts. Row 5: a flag and a count |

**Now, in M1's code:**
- *Archive model, archive, job model, job proto:* item 2's types, with wire samples.
- *`rust-zip`:* `end.rs` by item 1; the four comparisons in `session.rs`, whose headers are read already;
  `TrailingData`; the module documentation. The expected file changes for the fixtures of item 1.
- *Corpus:* the shapes of `test-badbase`, `test-baddirsz` and `comment-truncated`; an old end record and a
  zip64 one with two offsets, a directory at each.
- *Job engine:* the stop in `resolve.rs`. *`failure.rs`:* the words, `way_past`.
- *Store, definition, GNOME and KDE (idiom, plan, realiser):* `OpenAnyway`, `way_past`, `in_doubt`.

| Package | Carries |
|---|---|
| successors of M1.C and M1.D | the macOS and Windows nodes. Until then `0020` item 1.1: show the words, log the missing node |
| M2.E | item 4; `EntriesShareData` |
| M2.H | extraction of an unlisted archive uses the default options, or is told others |
| M3.A, M3.D–H | `CollectionSnapshot::is_in_doubt`, the row's emblem; the other anomalies among the properties |
| M4.B, M4.C | `reading` on the open operation; the facts and the dispute readable |
| M6.B | `compares_descriptions: false`; a test that a `Disputed` zip never reaches `libarchive` by the shipped rules |

- **M2.A.** `Planned` no longer grows with the number of entries through anomalies. `0014` Deferred 1 and
  `0016` Deferred 1 keep their other cases.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| Switching between readings in the window | someone who needed it, or M3's properties page: list the readings there with their counts | `At`, on the wire only |
| How a script names an `At` | M4.B; the number of the reading in the error's list is the obvious form | `preferred` |
| `Malformed` zips open leniently on three platforms and not on Windows | M6.B: run the corpus's `Malformed` files through `libarchive` and see if any opens. The version run here opened none of the three | as `0007` has it |
| `split.zip`, refused as `MultiVolume`, is opened by `libarchive` with no anomaly (run), so Windows and the others differ | M6.B: whether a last volume listed alone deserves a word of its own | `passed_over` says it |
| Archive Utility's archives over 4 GiB, whose offsets are cut to 32 bits | one made on a Mac, before M2.E (`zip-listing-scale.md`) | listed with `PrependedData` |

## Revisit if

- A reader is found that shows a file we do *not* list for an archive opened with `EndRecordWrong`.
  Then that kind of statement leads somewhere, and must count as a start.
- An honest archive that is not a test file is `Disputed`, or two people report "Open Anyway" as a
  nuisance: then attended opens should disclose instead.
- A common tool turns out to write wrong end records, so that the notice is seen often enough to be ignored.
- An extraction that passed the directory's checksum is shown to have delivered other data than a
  common reader does, in a way that hurt someone.
- A backend for another format finds two contents in one file: `At` names a zip's directory, and would
  need a more general key.

## Amendments

### 2026-12-25: by whoever built items 1 and 2

Written while building the first four bullets of "Now, in M1's code". Nothing above was changed. The tables of item 1
came out as they stand there. These are the places where the text was silent, or could not be built as written, and
what was done; each can be overruled without touching the others.

*Item 1, the starts.*

1. **An encrypted directory is a start too.** "Encrypted headers … are unchanged" does not say what happens if one end
   leads to an encrypted directory and another to a plain one; the code before this opened the plain one and said
   nothing. It counts like any start and can never be a reading. Alone it is `Unsupported(EncryptedHeaders)`, as before,
   now also where only the place leads to it.
2. **A zip64 locator is a sign of a real end**, by 0022 item 2, also if nothing that end says leads anywhere. Then it is
   the last end record that is followed, and the archive is `Malformed`, unless an earlier one's comment is whole. The
   script that made the tables passed over such an end.
3. **A locator without a zip64 record** is the first of that end's records, so the directory ends before it. What the
   old record says counts, and the missing record is an `EndRecordWrong(Zip64)`. It is one as well if the locator
   gives another place than the one where the record is.
4. **An old record that leaves one of its two fields to zip64** is read field by field, as Go does. So the place of one
   and the length of the other can be a start.
5. **All bits set, and no zip64 record:** leads nowhere, and is a false place or length.
6. **A start after the end records** counts, since a signature is there, and is never a reading.
7. **One start that several ends lead to** has its directory's end looked for, once: it is where the records reach the
   first record of one of them.

*Item 2, the types.*

8. **Two starts that differ in the shift alone** have one `JobArchiveCentralDirectory`, so `At` cannot tell them apart.
   `readings` has the preferred one, and `what` has both.
9. **"Those that can be opened"** are those whose directory is whole. 0022 item 1's bound is seen only when one is opened.
   A reading that breaks it is `Malformed` then, and the chain goes on to the next candidate, recorded as
   `OpenedLeniently`. So "Open Anyway" can end in a refusal, or, once there is a second candidate, in that one's
   listing.
10. **`At` with a place that is not there, on an archive that leads to one:** `Disputed` with that one reading, as item
    2.2 says. The words for a person, that it describes its contents in more than one way, are not true of it. Only
    a script can ask for this, and it has the typed error.
11. **Under a dispute, `EndRecordWrong`** is about the reading that was opened, by the end that led there. What the other
    ends say is about other directories. There are at most six remarks; if hundreds of ends say one false thing, the
    first is given and the others are counted.
12. **The own header** is compared by its own flag bit 3 and not the directory's. The method of an entry of WinZip's AES
    is compared inside its field too.
13. **`reading` may be left out** of options that are written by hand (JSON), as `name_encoding` may.

*Item 3, the words.*

14. **All sentences of all failures** are without names of backends and offsets, and so without a backend's own text,
    which may hold either. That costs a person some detail ("the compression method …" is still told, being typed).
    One free text is passed on: the reason for which someone excluded a candidate. `JobEnd::diagnosis` has the
    rest.
15. **"Both are in the log"** had nothing behind it: `Disputed` is not a refusal, so no `BackendPassedOver` says it, and the
    store dropped the typed end. The store now writes `StoreDiagnostic::JobFailed`, for every failure.

**What is left.** The last bullet: `OpenAnyway`, `UnreadablePart::way_past`, `in_doubt`. It was held back because another
package was changing the same files; it is roadmap package M1.S. Until it is done the page says "you can open it
anyway" and has no button for it, and an archive that was opened with an `EndRecordWrong` has no notice; seen on both
desktops.

**What was checked.** The Rust code against the script of "What was checked", on 45 000 archives made by changing the
fixtures at random: where they differ, it is by items 2, 3, 6 and 7, or the script compares only one end's numbers. More
in `docs/research/zip-listing-scale.md`.

### 2026-12-25: by whoever built the last bullet (roadmap package M1.S)

Nothing above was changed; "What is left" above is done, on GNOME and KDE. Where item 3 was silent:

16. **Whether the action is enabled.** It is `When` a new observable of the document, `ARCHIVE_CAN_BE_OPENED_ANYWAY`: the listing
    failed with nothing listed and the failure has a `way_past`. A D-Bus client can invoke an action that no button shows, and
    0024 does not say what then. Now the store refuses it, and the operation refuses it by itself too.
17. **`JobWorkKind::List` has the field `reading`**, since the store starts the job and only the executor knows the options.
18. **The operation `open-anyway` is not scripted**, and says why: a script gets `reading` on the open operation (M4.B).
19. **The action and both parts are offered on KDE and GNOME only**, until macOS and Windows have nodes. "Show the words, log
    the missing node" is for their realisers, and there is none yet on either. Their conformance now fails (C10) if either
    part is offered there; before, an `unreadable` offered on macOS would have passed.
20. **`is_in_doubt` is `false` where nothing could be listed.** The notice is about what is shown.
21. **A refusal that was overcome** kept its row among GNOME's jobs, because a failed job's row stays until the window closes
    (0020 item 5). `StoreView::is_overtaken_listing` says that the document was read again since, and the row goes. This holds
    for an archive that was put right and opened again as well.
22. **On KDE** the action is in the window's collection, so "Configure Keyboard Shortcuts" and "Configure Toolbars" list it: every action is
    there. No menu and no toolbar has it.
23. **On GNOME** the two buttons are as wide as the wider, 12 px apart.

### 2026-12-25: by 0026

24. **Amendment 9** (a preferred reading that breaks the bound goes on to the next candidate) is referred to litigation, since item 2.5
    has the chain stop at a dispute (0026 "Referred", 2). Before M6.B.
25. **Amendment 14.** The sentences of all failures were read once more, as whoever opened the file: 0026 item 6. The words of
    item 3 for a disputed archive are unchanged.

### 2026-12-26: by M2.J, on KDE

26. **Item 3, the table's KDE row, changes.** "Open Anyway" is not a second action of the `KMessageWidget` but takes the place of the one that opens another archive,
    as on Windows, and for the same reason: KDE's toolbar has "Open", with its words, right above the message. With both there were three
    things called "Open" in sight, of which two meant another archive. Now the toolbar's is about another one and the message's about this one. Without a way past, the
    message has its "Open…" as before (0020 item 1). The words are the definition's and stay. Built in the plan (`KdeUnreadablePlan::way_past`); the realiser shows
    both until M2.M.

### 2026-12-26: by M2.E

Appended by the package that wrote item 4, in `rust-zip`. 27 and 32 fill in what item 4 left open; the others fill gaps.

27. **Item 4, "a diagnostic".** There is none for a single entry that was extracted although its own header differs. `JobDiagnostic` has no variant for it,
    a backend may not `note` once for each entry (0008 §3), and it does not know whether the entry was written. What the job says is
    `OwnHeadersDisagree`, with its counts, in the facts of its `Planned`; which entries they are is in the listing's records. If a report
    is to name them, that is a variant in `diogenes-job-proto` and one line in the pipeline, by the limit that its notes have.
28. **Item 4, "the message has both claims".** `ArchiveError::Damaged` has them: what the directory says, what the data was, and what the entry's own header says,
    if that is something else. The pipeline words a person's sentence itself (item 3: no offsets, no backends) and keeps nothing of the other, so today
    the claims are in no log. That is the engine's to pass on.
29. **"If it holds"** is: exactly as many bytes as listed come out, and they have the listed checksum. That the packed size leads beyond the end that
    deflated data has, or that the end is missing though all bytes came, is not held against the entry. Data that goes on after the listed size is.
30. **An entry that is encrypted, or packed by another method** than "stored" or deflate (0007 Deferred 1), is `Unsupported`, and not `PasswordRequired`, which
    would have a person asked for something of no use.
31. **A link whose target cannot be told** (encrypted, damaged, impossibly long) fails, and is not made into a file with a path in it. A deflated target is
    listed if it is at most four times as long as the record and the data that hold it: no path packs better, and a megabyte of links could otherwise be listed
    with a gigabyte of targets.
32. **Item 5, the bound.** Entries that share data unpack, together, to at most 1032 times the length of the file: the most that a file of that length can
    hold without sharing, as deflate makes at most 1032 bytes of one. Sizes that cannot be true count for what is possible. The entries are taken in the
    directory's order, and those with which the sum would be exceeded are listed and fail with `Damaged`. This is settled when the archive is opened, so that it does not matter
    who reads first. It holds for one entry alone, too: an entry beyond the bound cannot be opened by itself. `EntriesShareData` counts all that share, also within
    the bound, and does not mean that others may show different files.
33. **An archive over 4 GiB of Archive Utility's**, whose offsets are cut to 32 bits, was still not to be had. By the code, its entries behind the first 4 GiB, or
    before the last, have no header where the directory says, and fail one by one.

### 2026-12-26: by 0032

34. **Amendment 27** is confirmed: `OwnHeadersDisagree` in the job's `Planned` is item 4's "a diagnostic".
35. **Amendment 28** is settled: `JobDiagnostic::EntryFailed` has a `diagnosis`, which holds both claims, for the log (0032 item 17).

### 2026-12-26: by 0031

36. **Amendment 9** is replaced, and **amendment 24** settled: a reading is offered only if it was tried and opens, and after a dispute there is no refusal (0031 items 1 and 2). In **item 2.1**, "the first *complete* one" is the
    first that opens.
37. **Item 3**, `ContentsInDoubtPart` has two messages, and `StoreView::is_in_doubt(document)` is `contents_doubt(document)`, which gives the reason (0031 item 3.2).

### 2026-12-26: by 0037 and 0041

Appended after both were decided. Items 38 and 39 are not built: roadmap M3.N, and M3.A for the rows.

38. **Items 2 and 4, and amendments 27 and 34.** `OwnHeadersDisagree` is no anomaly any more, nor are the flags in the record. A listing says which entries disagree in `OwnHeaders` events after `Listed`, and every job says in `JobCommitReport::own_headers` what
    it compared and how that came out (0037 items 1, 3 and 5).
39. **Item 3, the notice** can come over rows that are there already, once, and stays (0037 item 4.2).
40. **Amendment 26**, on KDE "Open Anyway" in the place of "Open…", is confirmed (0041).

### 2026-12-26: by M3.N

41. Amendments 38 and 39 are built, but for the rows, which are M3.A's: it takes the ordinals from `JobEvent::OwnHeaders`, where the store counts them and lets them go (`job_flow/listed.rs`).

### 2026-12-26: by M3.C

42. **Item 3, "They belong among the archive's properties".** Names that are there twice, data that files share, and data before and after the archive are facts of its sheet, each there only if it is so. Own headers are the fact "Contradictions", by 0037 item 4.5. A false end record and a dispute are not repeated there:
    the notice stands over the list for as long as the archive is open. Scripts have them, in the session facts.

### 2026-12-26: by M3.A

43. **Item 3, "A row", is built in the store.** `CollectionSnapshot::is_in_doubt(entry)`: any of the four, or no header at all (0037's `absent`). The rows are where they were and arrive as `CellsChanged`, which names every column, because in which one the emblem stands is the platform's. A folder is in doubt for its own header and not
    for what is in it. The emblem is M3.G's and M3.H's.

### 2026-12-27: by M3.D

44. **Item 3, "A row", in GNOME's plan** (`GnomePlan::row_in_doubt`): the theme's warning sign over the corner of the row's icon, with "This archive says two different things about this item". **Files puts its emblems after the name**, dimmed and in a row (`nautilus-name-cell.blp`, `emblems_box`, read 2026-12-27), and never on an icon: at 16 pixels there is hardly room
    for one on another. Built as ruled. M3.G should look at both, and whoever confirms this may prefer Files' place.

### 2026-12-27: by M3.E

45. **Item 3, "A row", in KDE's plan** (`KdePlan::row_in_doubt`): the emblem `emblem-warning` over the lower right corner of the row's icon, by `KIconUtils::addOverlays`, with the same words as GNOME's as the cell's tool tip and accessible description. **The doubt of item 44 is not one here:** Dolphin draws its emblems just there, at 8 pixels on a small icon, and Breeze has
    them made for that size.

### 2026-12-27: by M3.F, on macOS and Windows

46. **Amendment 19 is done with.** Both plans have nodes for the refusal and for the doubt, so "Open Anyway" and both parts are offered on all four platforms, and the constant that told them apart is gone.
47. **macOS:** an archive that cannot be read is an alert, whose first button is "OK" and whose second is the way past. "Open…" is no button there, since an alert that offers another file answers nothing; it is in File. **Windows:** an `InfoBar`, which has one button: "Open anyway" where there is a way past, and "Open…" otherwise.
48. **Item 3, "A row":** the warning sign over the item's icon, with the same words as on the other two. It is ruled so and was seen on neither. Finder and Explorer both use that corner for the arrow of an alias or a shortcut, ~~as remembered~~. (Sources: amendment 53.)

### 2026-12-27: by M3.G, on item 44

49. **The emblem was looked at** on a 16 pixel icon, 10 pixels wide, in the lower trailing corner. It can be seen at a glance and hides about a quarter of the icon; what it is, a triangle, can be told, and the mark in it hardly. Built as ruled. Whether Files' place after the name is better is for whoever confirms item 44.

### 2026-12-27: by M3.H, on item 45

50. **Built as ruled, and looked at,** on a 16 pixel icon: KDE draws the triangle over the lower right quarter, as it does in Dolphin. A tool tip and the accessible description of the cell say it in words, and the dump of the accessibility tree has them.

### 2026-12-27: by 0050

Built with roadmap M3.V.

51. **Item 3, "A row", now reads:** "**A row** is marked by `CollectionSnapshot::is_in_doubt(entry)`. It is shown as a mark on the row with an accessible description, never by colour alone. Where on the row, is each platform's rule." On GNOME it stands after the name, and no longer over the icon
    as amendments 44 and 49 have it; the other three keep their places.

### 2026-12-27: by 0051

52. **Item 3, "A row", its sentence** is "This item is described in two different ways." on all four platforms, in place of the words in amendment 44 and in the plans of the others. It is the platform's, and so may not say "archive".

### 2026-12-27: by the second reading of M3

53. **Amendment 48, the corner.** For Windows it is documented: "Icon overlays are small images placed at the lower-left corner of the icon", and "a commonly used icon overlay is the small arrow that indicates that a file or folder icon represents a shortcut"
    ([Microsoft](https://learn.microsoft.com/windows/win32/api/shlobj_core/nn-shlobj_core-ishelliconoverlay), read 2026-12-27). For macOS only books and tutorials say lower left; nothing of Apple's was found.
54. **What amendment 48 leaves out: a link in doubt.** An item of a Windows list has one overlay, and both plans put the mark where a link has its arrow. Which of the two such a row shows is said nowhere. M8.Mac-b and M8.Win-c look at a file, a folder and a link in doubt at 16 points, and it is litigated only if one of them cannot be read.

### 2026-12-31: by 0071 (built by M3.AO)

55. **Item 3, "A row", as amendment 51 has it:** the accessible description can have two sentences. The one on doubt comes first, and then the name spelled out, if something is hidden in it (0071 section 4). Where the sentence on doubt is the row's tool tip, the spelled form is a line of its own below it.
    *2027-01-01 (third reading):* on GNOME there can be three, and the sentence on doubt is not the first where a search found the row: the place of the find comes before it (`0071` amendment 1).
