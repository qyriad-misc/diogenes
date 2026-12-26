# Decision 0046: The floor reads both zip encryptions, and a password is proved on one entry before it is used on the rest

## Status

Decided 2026-12-27; litigated. Motion: `motions/35-encrypted-entries-of-a-zip.md`. Briefs: `briefs/35-for.md`, `briefs/35-against.md`.

A synthesis. Who reads is the brief for's (the brief against concedes it). What a wrong password means is mostly the brief against's.
It narrows `0024` Amendment 30, changes signatures of `0007` D3, settles `0016` Deferred 3, adds to `0012` C5.2 and `0033`, and leaves `0008` Amendments 53 and 54 as they are.

## Decision

### 1. Who reads

1. **`rust-zip` reads ZipCrypto and WinZip AES** (AE-1 and AE-2; 128, 192 and 256 bits), on all four platforms: `encryption_read: vec![ZipCrypto, WinZipAes]`. No rule or order of `0007` D4 changes, and a person can still override them.
2. **PKWARE's strong encryption and encrypted directories stay refused, by name**, until somebody has the licence that APPNOTE 10.1 asks for.
3. **No backend or delegate hands out a locked entry that it cannot decrypt.**
   - A backend offers only the schemes in `encryption_read` for which it has a fixture. Any other locked entry is `Unsupported(Encryption(scheme))`. One that cannot see the flag looks for it itself or does not offer zip.
   - Before a delegate starts on an archive, the engine looks at `ArchiveSessionFacts::encryption`. Unless that is `Reported(NoEntries)`, the delegate is passed over with a recorded refusal and `otherwise` is used (`0007` D4.5). A delegate is exempt once a fixture shows that it decrypts *and* it takes a password through us, not by a prompt or a command line.

### 2. What a backend says

It reports what it saw and draws no conclusion. `ArchiveError` gets no new variant.

```rust
// diogenes-archive
pub enum ArchiveSecrets {
    NotAsked,
    /// Never empty, the likeliest first. The reader uses the first whose first look passes, and after
    /// them the one that the session was opened with (0016 item 1.3).
    Passwords(Vec<JobPassword>),
    Declined,
}

pub struct ArchiveOpenedEntry<'r> { pub data: Box<dyn Read + Send + 'r>, pub unlocking: ArchiveUnlocking }
pub struct ArchiveNextEntry<'r>   { pub record: EntryRecord, pub data: &'r mut dyn Read, pub unlocking: ArchiveUnlocking }

pub enum ArchiveUnlocking {
    NotLocked,
    /// `Declined`, in an archive read in order: `data` fails with `PasswordRequired`, as today.
    StaysLocked,
    /// The format's own quick check agrees. Nothing more is claimed.
    FirstLookPassed {
        by: ArchiveUnlockedBy,
        /// Whether a sound end would prove the password: by chance it would come at most once in 2^32 wrong ones.
        /// `false` for ZipCrypto of fewer than 3 bytes.
        proves_at_its_end: bool,
    },
}
pub enum ArchiveUnlockedBy { Given(usize), TheSessionsOwn }

fn open_entry(&mut self, entry: &EntryRef, secrets: &ArchiveSecrets) -> Result<ArchiveOpenedEntry<'_>, ArchiveError>;
fn next_entry(&mut self, secrets: &ArchiveSecrets) -> Result<Option<ArchiveNextEntry<'_>>, ArchiveError>;
```

`PasswordRequired` means: no password given passes the first look. A bad end is `Damaged`, as without a password. What it *means* is the engine's to say, by section 4.

### 3. In `rust-zip`

New module `src/unlock.rs`, between `read_some` and the decoder.

- **One pass over the data, for both schemes.** Every read gives bytes at once. The last one, before it says 0, checks the length, then the authentication code (AES) and the CRC-32 (ZipCrypto and AE-1; not AE-2, which stores 0).
- **The code covers all of the packed data.** What follows the end of a deflated stream is therefore read up to the packed size under AES, and handed to the code only. Checkpoint in that loop too.
- **First look.** ZipCrypto: the last of the 12 header bytes is the CRC's high byte, or, if flag bit 3 is set, the high byte of the DOS time. AES: the two verification bytes, compared after PBKDF2-HMAC-SHA1 with 1,000 rounds. Flags, time, CRC, method and strength are the *directory's* (`0024` item 4).
- **Malformed is `Damaged`, before anybody is asked:** a packed size below 12 (ZipCrypto) or below salt + 12 (AES), a missing or short `0x9901` field, an unknown version or strength. An inner method that we cannot read is `Unsupported(Method)`, also before anybody is asked.
- **The bound on shared data (`0024` item 5) counts the inner method.** `sharing.rs` gives a method it does not know a bound of 0, and an AES entry's method is 99: decrypting without changing that lets AES entries past the bound.
- **A locked link stays unread.** It is `Unsupported(Other("a locked link"))` and asks for no password. Without this, `contents_of` would call it `Damaged`, which is false, and a listing could take ciphertext for a target.
- Passwords are used as UTF-8 bytes.
- Crates: `aes`, `ctr`, `hmac`, `sha1`, `pbkdf2` (no default features, with `hmac`), and `zeroize`. ZipCrypto is written here.

### 4. In the engine: a password has a standing

```rust
// diogenes-job-model
pub enum JobPasswordStanding {
    /// Given, and no entry of this archive has been read to a sound end with it.
    Unproven,
    Proven,
}
pub struct JobGivenPassword { pub password: JobPassword, pub standing: JobPasswordStanding }

pub enum JobPasswordDoubt { DidNotFit, DidNotFitOrDamaged }
JobPromptQuestion::Password { for_entry: Option<JobItemLabel>, attempt: u32, last: Option<JobPasswordDoubt> }   // `None` the first time

// diogenes-job-engine, `pipeline/extract/password.rs` (new): pure, and a table test
enum BadEnding { TryTheNext, Damaged, AnotherWitness }
fn what_a_bad_ending_means(standing: JobPasswordStanding, others_left: bool) -> BadEnding
//  others left              → TryTheNext      (for this entry only, with the passwords behind the one that was used)
//  Proven,   none left      → Damaged         (reported, never asked about: 0008 Amendment 54)
//  Unproven, none left      → AnotherWitness
```

The session's own password is `Proven`: it opened the directory.

**Witnesses.** While entries are gathered, the engine keeps the 16 smallest locked files of the selection that are at least 3 bytes long, smallest first. If there are none that long, it takes the smallest there are.
The question names the first of them that is still locked.

**The trial of an unproven password.** All other locked entries stay set aside. Entries that are not locked go on.

1. The witnesses are tried one after another. The first look refuses: the next one. It passes: the entry is extracted in the ordinary way, so nothing is read for the trial's sake. (Where nothing can be staged, a witness is first read to its end without writing.)
2. **A sound end** stops the trial, and everything set aside goes back to the workers. If `proves_at_its_end`, the password is `Proven`, and witnesses that ended badly before are `Damaged` without being read again. Otherwise it stays `Unproven` and is used all the same.
3. **No sound end.** The doubt is `DidNotFitOrDamaged` if every witness passed its first look and ended badly, else `DidNotFit`. The question comes again with it. The password is dropped.
4. **The same password given again:** witnesses that ended badly under it are given up, with the two-sided sentence of section 5. The question goes on about what is left, if anything is.
5. **"Keep Locked"** (`Dismissed`) gives up all: a witness that ended badly at any time with the two-sided sentence, the rest as `NeedsPassword`.

**Afterwards.** An entry whose first look refuses every known password is locked with another one. It is asked about as today, with witnesses taken from what is still locked. An unproven password that is in use and meets a bad end gives the two-sided sentence.

**Unattended jobs.** A password that came with the job is tried in the same way. If the trial ends without a sound end, nobody can be asked, so it is tried on every locked entry. What it opens is extracted; the others fail with the two-sided sentence or with `NeedsPassword`, whichever is true.

**An archive read in order** has no trial, since an entry comes by once. The question comes at a first look that refuses. The first sound end that proves makes the password `Proven`; until then a bad end gives the two-sided sentence.

`secrets_for` no longer opens an entry to find out which password fits: it passes them all. That ends the second key derivation for each entry.

### 5. What a person reads

| When | Words |
|---|---|
| `last: DidNotFit` | as the four plans have it today |
| `last: DidNotFitOrDamaged` | "That password did not open “{locked}”, or the file is damaged in the archive. If you are sure of the password, enter it again, and the file is left out." |
| an entry given up, and nobody can say why | what: "This entry could not be unlocked: the password is wrong, or the entry is damaged in the archive." Remedy: "Check the password. If the archive was downloaded or copied, get it again." |
| an entry that ends badly under a proven password | today's sentence for a damaged entry |

The second row is a second message in each of the four plans, shown where `DidNotFit` is shown. The third has a cause of its own in the account, `JobAccountCause::WrongPasswordOrDamaged`, class `LeftOut`: neither `Damaged` nor `NeedsPassword` would be true.
The diagnosis in the log says which password was used by its number, never what it was, and that an entry called damaged *could* have another password.

### 6. Where a password lives

```rust
// diogenes-job-proto
pub struct JobSpec { /* … */ pub passwords: Vec<JobGivenPassword> }      // the likeliest first
JobEvent::PasswordProven { prompt: JobPromptId }                         // the number, not the password: the host sent that itself

// diogenes-store, in the live record of a document
pub struct DocumentPasswords { proven: Vec<JobPassword>, keeping: DocumentPasswordKeeping }
pub enum DocumentPasswordKeeping { WhileOpen /* default */, AskEachTime }
```

1. **A document keeps its proven passwords until it closes**, in memory only, and gives them to each later job as `Proven`. A mistyped one is never kept.
2. When the archive is listed again because it changed, they stay and are given as `Unproven`.
3. They are in no snapshot, saved state, setting, journal or log. A test pins that an encoded `JournalRecord` and a saved session do not contain one.
4. `keeping` is set by whoever composes the app. A setting for it, or a system keychain, waits until somebody asks.
5. `cx.ask` for a password (`ArchiveBackend::open`, encrypted headers) is answered from `JobSpec::passwords` first, each once, and then by a person. This settles `0016` Deferred 3 for later formats.
6. `JobPassword` and the derived keys are overwritten when dropped (`zeroize`). The documentation says what that leaves: the toolkit's text field, the pipe's buffers, the serialiser's copies.

### 7. Scripts

A script gives a password by a `Secret` parameter whose default is `Absent` (`0042`), added in M4.B. It becomes one `Unproven` entry of `JobSpec::passwords`, reaches the worker by its standard input, and is never on a command line. It does not become the document's. Without it, each locked entry fails as `NeedsPassword`; nothing is asked.

### 8. Packages

| Package | Holds | Needs | Done when |
|---|---|---|---|
| **M6.O Password standing** | sections 2, 4, 5; `JobSpec::passwords` and the event; the second message in the four plans and in both realisers | M3.M (the account), M3.R (same files) | with the toy format, which gains a first look that wrong passwords can pass: the tests below |
| **M6.P Decryption in `rust-zip`** | sections 1.1, 1.2, 3; the corpus and its generator; `tools/fuzz` | M6.O | archives by Info-ZIP, libarchive, 7-Zip and WinZip are read, or it is written down which could not be had; the fuzz target `zip` has run on it; `cargo check` for Windows and macOS; **both desktop dialogs have been seen in the running app** (closes `0041` item 12 for the password) |
| **M6.Q A document keeps its password** | section 6 items 1 to 4, in the store | M6.O | two extractions from one open document ask once; after closing it, again |

All three before M6.B and before the Windows app ships.

Tests of M6.O: (1) one damaged entry among many, right password: no second question, a new folder is committed, the entry is `Damaged`. (2) The *smallest* entry is damaged, right password: the same. (3) A single damaged entry: `DidNotFitOrDamaged`; the same password again ends it.
(4) A wrong password that passes one witness's look and no other's: `DidNotFit`, and no other entry was opened. (5) Two passwords, two groups: two questions, everything extracted. (6) Unattended, a password for the larger group only. (7) Nothing staged: a wrong password that passes leaves no file. (8) `Dismissed` after a bad end.

## Why

**The floor.** `0007` D4 gives Windows no other backend for zip, and Explorer says that it does not do this. Elsewhere `libarchive` may be missing or barred, and by D4.3 it would have to list the archive too, without what `0024` and `0037` find. It has the same one-byte check, so the hard part would remain. Both schemes, because GNOME's and KDE's own archivers write AES and Info-ZIP writes ZipCrypto.

**A trial on one entry.** This decided the case. "Wrong or damaged, nobody can say" is true of an entry and seldom of an archive. A password that has decoded one entry to a sound end is right, and a later failure is then damage.
Both briefs arrived there; the difference is *when* the proof is made. The brief for proves by the way, whenever some entry happens to end well, while all the others are tried. Then:

- a wrong password is tried on everything: about half of all wrong ones pass the first look of some entry among 200, and a hundred thousand AES entries cost some 50 s of processor time to refuse one typing mistake;
- whether a damaged entry raises a question depends on which thread was faster.

With the trial a wrong password costs at most 16 derivations, about 10 ms, and the outcome does not depend on threads. The price is that locked entries wait for one small one.

**One pass.** Both briefs dropped the strawman's second reading. The engine stages and discards, so it would buy a sentence, for one wrong password in 65,536.

**No first piece looked at in `open_entry`.** The brief for's rule catches nearly all wrong ZipCrypto passwords early. After the trial there is little left for it to catch, and it is a second place that decides what a failure means.

**No `WrongPasswordOrDamaged` from a backend.** Whether that is so depends on what other entries did, and a backend does not know.

**Kept with the document.** Ark and File Roller both do it. A person who opens five files from one archive and is asked five times can tell that this is not that desktop's own app.

## What was checked

| Claim | Found |
|---|---|
| Explorer and encrypted zips | "does not support operations on encrypted archive files" ([Microsoft Support](https://support.microsoft.com/en-us/windows/zip-and-unzip-files-8d28fa72-f2f9-712f-67df-f80cf89fd4e5)) |
| Strong encryption needs a licence | APPNOTE 10.1, as quoted ([PKWARE](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)) |
| `libarchive` stops at the byte for ZipCrypto | true, "The passphrase is OK" ([source](https://github.com/libarchive/libarchive/blob/master/libarchive/archive_read_support_format_zip.c)) |
| GNOME writes AES-256 | `zip:encryption=aes256` in `autoar-compressor.c`. The brief's link is dead; the branch is [`main`](https://gitlab.gnome.org/GNOME/gnome-autoar/-/blob/main/gnome-autoar/autoar-compressor.c) |
| Ark's default is AES-256; it keeps the password | both true ([JSON](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/plugins/libzipplugin/kerfuffle_libzip.json.cmake), [plugin](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/plugins/libzipplugin/libzipplugin.cpp)). Read, not run |
| File Roller keeps it until the archive closes | true ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c)). Read, not run |
| libzip reads once and checks at the end | true, `verify_hmac` ([source](https://github.com/nih-at/libzip/blob/main/lib/zip_source_winzip_aes_decode.c)) |
| `KZip` never looks at the flag | the word "encrypt" is nowhere in [kzip.cpp 6.33](https://invent.kde.org/frameworks/karchive/-/blob/v6.33.0/src/kzip.cpp). Not run |
| Versions and licences | as the motion has them; `zeroize` 1.9.2, "Apache-2.0 OR MIT" (crates.io) |
| Damage is not asked about | `0008` Amendment 54, and its test |
| The journal has no job in it | `JournalRecord` holds a number, a process, a build and places |

Run here (`/tmp/claude-0/s/696068242576/scratchpad/litigation/35judge`):

- **The brief for's decoder**, rebuilt: with the right password it reads its Info-ZIP archive's five entries and libarchive's three AES ones. Its table of wrong passwords came out the same. PBKDF2 0.50 ms an entry, AES 2.96 GB/s, HMAC 0.93, ZipCrypto 0.11.
- **What it had not tried:** three wrong AES passwords that pass the two bytes, found by search, were all refused by the code; so was one flipped bit under the right password.
- **The brief against's experiment**, with another seed and archive: of 3,000 wrong passwords 1,596 (53 %) pass the first look of one of 200 entries (their 52 % holds), 171 that of one of 16, and **none** came to a sound end. Of 199 entries with a damaged byte, all pass the look and end badly under the right password.

**Misstatements.** None that decided anything. The brief against argues much of its first case against the strawman; the sharpened proposition already reports damage once a password has proved itself. The brief for does not say that this then depends on the order of the threads.

**Found by neither:** the bound on shared data does not count method 99, and a locked link would be called damaged (section 3).

**Not checked:** archives by 7-Zip and WinZip, AES-128 and 192, whether an AES decoder of ours runs correctly on Windows or macOS, what `ditto` and Microsoft's `tar.exe` decrypt, Apple's rule about declaring cryptography.

## What the losing side got right

Of the brief for:

- **All of who reads, and why.** Adopted.
- **`has_proved_itself`** is the same idea as a standing, found independently. If the trial turns out to be too much machinery, theirs is the fallback: use a password on everything at once, and hold back every doubtful entry until the rest is done.
- **The first piece.** For one large *deflated* ZipCrypto entry it would settle a wrong password inside `open_entry`. If in-order reading or writing in place becomes common, it is the thing to add.
- **The doubt is data in the question**, not something for a realiser to guess from `attempt`. Adopted.
- **An entry with a second password that passes by chance** will be called damaged here (1 in 256 for ZipCrypto). Their two-sided sentence would be true there and is vaguer everywhere else.
- **Cryptography is ours to answer for** from now on, and an App Store build may have to declare it.

Of the brief against, not adopted: evidence counted in bits. One threshold is used, so a `bool` says it.

## Consequences for other areas

- **`0007` D3:** the signatures of section 2. **D4.5:** delegates are passed over for locked archives, which narrows the shipped `macos-ditto` rule without a new predicate.
- **`0024` Amendment 30** now covers strong encryption and unknown methods only. **Amendment 31** stands, with the words of section 3 for a locked link.
- **`0033` / M3.M:** one more cause. **M3.D–F:** one more message in each plan.
- **M4.B:** the `Secret` parameter of `extract` and `test`.
- **M5.A:** carrying a locked entry over needs no password. *Writing* encryption is not decided here: it brings random numbers and a choice of strength.
- **M6.B:** may offer both schemes if its build decrypts, by a fixture; `by` and `proves_at_its_end` come from the same rules. **M6.F:** looks at the flag, or does not offer zip. **M6.L, M6.M:** section 1.3. **M6.H** (7z) uses sections 4 and 6 as they are.
- **M8.W, M8.Mac:** the password dialog gets its second message; nothing else is theirs.
- **M9:** an App Store submission checks Apple's export rule first. Notices of the new crates are shipped with the others.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. Locked links** (`zip -y -P`) | the first report, or M6.G. The target is only known after unlocking, so the engine would have to make a link from an entry's data | left out, as something the app cannot do |
| **2. A password in another encoding** (old Windows tools) | an archive with a non-ASCII password by such a tool; then a second attempt with the encoding chosen for names (`0007` Deferred 5) | UTF-8 only |
| **3. What `ditto` and `tar.exe` decrypt** | the hosted runners, in M6.L and M6.M | both are passed over |
| **4. Whether the crates' licences fit EUPL-1.2 for what we ship, and Apple's export rule** | somebody who answers for it, before a release (M9) | permissive licences, notices kept |

## Revisit if

- Archives with many passwords turn out to be common, or people are asked about small entries they do not care about: then choose witnesses across the archive and not by size.
- The smallest locked entry is often large, and people see everything wait for it.
- Somebody is told "damaged" about an entry that only had another password.
- A flaw is found in our assembly of the primitives, or the RustCrypto crates stop being maintained: then `libarchive`, where it is, becomes the first to read locked archives, and Windows needs an answer.
- Keeping a password while a document is open is reported as a surprise: then `AskEachTime` gets a setting.
