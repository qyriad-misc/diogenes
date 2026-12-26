# Brief for motion 35: the floor reads both schemes

**Summary.** `rust-zip` should read ZipCrypto and WinZip AES itself, on all four platforms, in one package, because it is the only zip reader that a ruling gives Windows, and because handing a locked archive to another backend is what `0007` D4 mostly forbids.
I keep the strawman's core and change four details: the second reading of an AES entry goes, `open_entry` checks what its first piece holds, a password that has already proved itself is not doubted again, and the question tells the person which of two things went wrong.
I built the decryption as a throwaway and ran it against archives by Info-ZIP and libarchive: it reads both, the ZipCrypto part is 37 lines, and in those runs the new check let no wrong password through except in large *stored* ZipCrypto entries.

## 1. The proposition, sharpened

| Strawman | Now | Why |
|---|---|---|
| 2: AES is authenticated over the whole entry before the first byte | **One reading.** The code is checked at the end, before `read` says 0. An entry of up to 128 KiB packed is checked whole before `open_entry` answers | The backend reads in pieces of 128 KiB anyway (`PACKED_CHUNK`), so for small entries it costs no I/O. For large ones the second reading guards against 1 wrong password in 65,536, and the engine discards a staged file whose reading fails |
| 2: the start of a deflated ZipCrypto entry is decoded first | **One rule for both schemes: the first piece is looked at, and what it holds whole is checked whole.** At most 64 KiB is unpacked for it | It also settles small *stored* entries, for which the strawman had nothing |
| 1: `PasswordRequired` "if the first look fails" | `PasswordRequired` only if the format's own check value differs. If that fits and the piece makes no sense: `WrongPasswordOrDamaged`, already from `open_entry` | Otherwise the right password for a damaged entry is refused for ever |
| 3: ask once more for each password | Not if that password has read another entry of this archive to a verified end. Then the entry is reported, not asked about | A damaged entry among a hundred good ones is the ordinary case of damage. Asking again there suggests that the person mistyped |
| 3: the words | The question carries the doubt as data | Today's GNOME text, "That password does not open “{locked}”", would be a claim that nobody can make |
| 4: each known password is tried to the end | The same, and the session keeps the last entry's derived keys | See "Costs", 1 |

Items 1 (otherwise), 5, 6 and 7 stand.

```rust
// diogenes-backend-rust-zip/src/unlock.rs (new)
#[derive(Clone)]                      // Debug by hand: says which, never a key
enum ZipUnlocking {
    Traditional(ZipCryptoKeys),       // [u32; 3]
    Aes(ZipAesUnlocking),             // cipher (aes + ctr), authentication (hmac + sha1), the ten bytes expected
}
/// Of the entry unlocked last, so that trying a password and then reading with it derives its keys once.
struct ZipLastUnlocked { ordinal: u64, password: JobPassword, unlocking: ZipUnlocking }

// diogenes-archive
pub enum ArchiveError { /* … */
    /// The password passed the format's own check, and the data is not what was listed.
    /// Nobody can say which of the two is wrong.
    WrongPasswordOrDamaged { for_entry: Option<Box<EntryPath>>, what: String },
}

// diogenes-job-model
JobPromptQuestion::Password { for_entry: Option<JobItemLabel>, attempt: u32, last: Option<JobPasswordDoubt> }
pub enum JobPasswordDoubt { DidNotFit, DidNotFitOrDamaged }

// diogenes-job-engine: state of the questions
struct KnownPassword { password: JobPassword, has_proved_itself: bool }   // read some entry to a verified end
```

The decrypting reader sits between `read_some` and the decoder in `contents.rs`; sizes, bound, checksum and cancel stay as they are. One new duty: today what follows the end of deflated data is not read. Under AES it must be, up to the entry's
packed size, because the authentication code covers it.

**What the engine may conclude (the motion's point 3).** `open_entry` succeeding means "worth reading with", no more. Only the end of a reading proves a password. When a reading fails with `WrongPasswordOrDamaged`, the staged file goes and the next known password is tried. If
none is left: a proven password means a report, "This entry is damaged, or locked with another password than the rest"; an unproven one means the question, with `DidNotFitOrDamaged`; the same password given twice means a report.

## 2. Why the floor

**Windows has nobody else.** `0007` D4's table for zip on Windows is `rust-zip` and nothing after it. Explorer "does not support operations on encrypted archive files"
([Microsoft Support](https://support.microsoft.com/en-us/windows/zip-and-unzip-files-8d28fa72-f2f9-712f-67df-f80cf89fd4e5)). VISION: "Windows correctness is a requirement, not best-effort." Any ruling that relies on a discovered library is a ruling that Windows gets nothing.

**Elsewhere the library may be absent, or barred.** Linux may lack `libarchive`. App Store builds exclude it (D4, note 1), and a sandboxed macOS build runs jobs in-process, where foreign code refuses (`0007`, "Consequences", 0006).

**The chain cannot get there anyway.** `rust-zip` opens an encrypted archive without trouble, so the chain ends at it. By D4.3 its listing pins every later job to it. By D4.4 a hand-off needs named entries, which "extract all" does not have. So
`libarchive` would have to list every partly locked zip in place of the floor. That gives up the raw names, the disputes of `0024` and the comparisons of `0037` for exactly the archives that a stranger sent with a password.

**`libarchive` does not solve the hard part.** For ZipCrypto it compares the same single byte and stops: "The passphrase is OK"
([source](https://github.com/libarchive/libarchive/blob/master/libarchive/archive_read_support_format_zip.c), `init_traditional_PKWARE_decryption`). A wrong password that passes is, there too, an error in the data much later. And after a wrong one there is "no way to retry on the same handle" (`0016`, M6.B). `WrongPasswordOrDamaged` is needed whoever decrypts.

**Both schemes, because both are being made today.**

- GNOME's Files passes the password for "Encrypted ZIP" to `gnome-autoar`, which sets `zip:encryption=aes256`
  ([autoar-compressor.c](https://gitlab.gnome.org/GNOME/gnome-autoar/-/blob/master/gnome-autoar/autoar-compressor.c); [nautilus-file-operations.c, 50.5](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-operations.c)).
- Ark's default for a zip is AES-256 ([its plugin's description, 26.12](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/plugins/libzipplugin/kerfuffle_libzip.json.cmake)).
- Info-ZIP's `zip` writes ZipCrypto (the motion).

ZipCrypto alone would mean that our GNOME app cannot open what GNOME's own file manager made a minute ago. AES alone would refuse every archive of the third kind to somebody with the right password. That ZipCrypto is weak argues against *writing* it. Reading it exposes nothing that the archive had not exposed already.

## 3. What was run

A throwaway in Rust with the motion's crates, in this machine's scratch directory; release build, load average about 2, a processor with SHA instructions.

ZipCrypto, archive by Info-ZIP `zip -P`, 20,000 wrong passwords for each entry:

| Entry | Refused by the byte | Refused by the first piece | Still fits |
|---|---|---|---|
| stored, 2 bytes | 19,911 | 89 | **0** |
| stored, 60 kB | 19,906 | 94 | **0** |
| deflated, 10 kB packed | 19,935 | 65 | **0** |
| deflated, 3.9 MB packed | 19,904 | 96 | **0** |
| stored, 4 MB | 19,927 | 0 | **73** |

So the residue is one class: ZipCrypto, stored, over 128 KiB. There 1 wrong password in 256 is noticed only at the end, by the CRC.

AES: an archive written by libarchive 3.7.2 with `zip:encryption=aes256`, the option that GNOME sets. It has three entries, two AE-1 and one AE-2. All were read, their authentication codes were right, the two CRCs matched, and one wrong password was refused for each.

| Cost | Measured |
|---|---|
| Deriving the keys, AES-256, 1,000 rounds | 0.55 ms an entry |
| AES-256 in counter mode; HMAC-SHA1 | 2.75 GB/s; 0.85 GB/s, one thread |
| ZipCrypto, written plainly | 0.10 GB/s, one thread |
| Crates added, everything counted | 19 with `zeroize`; all "MIT OR Apache-2.0" |

It also passes `cargo check` for `x86_64-pc-windows-gnu`. **Not run:** Windows, macOS, archives by WinZip or 7-Zip, AES-128 and AES-192, damaged AES data.

## 4. Worked examples

**A. "Extract All" on a zip that GNOME's Files made: 200 photographs, AES-256, one password. The person mistypes once.**

The listing shows the names, since the directory is not encrypted. The job's workers set the locked entries aside, and one question comes. The typo fails the two-byte check: `PasswordRequired`, `attempt: 2`, `DidNotFit`. The right one opens all 200.

| | Shown by | With the proposition | Without it |
|---|---|---|---|
| GNOME | `AdwAlertDialog` "Password Required"; then "That password does not open “…”. Try another one." | extracted | 200 failures, for an archive that the desktop itself made |
| KDE | `KPasswordDialog`; then "Incorrect password, please try again." | extracted, as Ark does | Ark can, and we cannot |
| Windows | the prompt with a `PasswordBox`, "Enter the password for “…”" | extracted, which Explorer's own support page says it cannot do | nobody in the chain |
| macOS | an `NSAlert` with a field, "Enter the password for “…”." | extracted | depends on a library that the App Store build must not load |

The bytes, the errors and the number of questions are the same on all four. Only the dialog is the platform's, which is the division VISION asks for. (The macOS and Windows columns are by their plans; no such dialog has been seen there.)

**B. A backup by `zip -P`: a stored video of 700 MB and forty documents. The download damaged the video.**

The person types the right password. The documents are read to their ends, so the password has proved itself. The video passes the byte and fails its CRC. Its staged file is discarded, no second question comes, and the job ends with a remark on one entry: "This entry is damaged, or locked with another password than the rest."
On every platform it is the same sentence in that platform's place for a job's remarks.

If the video is the *only* entry, nothing is proved. The question returns: "This password did not open “video.mp4”, or it is damaged in the archive." The same password again ends it as a report. The person was asked twice, and never told something false.

Where there is no staging, the file is written in place and removed on failure, as for any damaged entry today, and `make_file_in_place` leaves a file that was to be replaced alone until the new one is complete. An archive read in order has no second try: such an entry fails with the same two-sided
sentence. The planner does not choose that for a zip, whose entries are independent (`default_planner.rs`); only an override does.

**C. A script on any platform.** Until M4.B it gets `PasswordRequired` for each locked entry and never a dialog. With M4.B the operation has a `Secret` parameter whose default is `Absent` (`0042`), and `JobSpec` a field for it, sent over the worker's standard input. It is never on a command line.

## 5. Costs, and why they are worth paying

1. **Key derivation is per entry, by the format.** A hundred thousand small entries are 55 s of processor time, divided among the workers. Today's engine would double that: `known_secrets` always appends a last resort, so `secrets_for` tries and then opens even with a single password. The kept keys remove the second derivation. The first is the format's price, and every reader pays it.
2. **ZipCrypto at 100 MB/s is slower than our deflate** (650–700 MB/s, `zip-reading.md`). It cannot be split within an entry, as each byte's keys depend on the one before. My version is untuned. A slow extraction is better than none.
3. **Cryptography becomes ours to answer for.** The primitives are RustCrypto's; ours is the assembly: offsets, key sizes, counter order, the comparison. We only decrypt, so there is no random number, salt or choice of strength to get wrong. Each mistake I can think of ends in a failed
   check. The new code joins `tools/fuzz`' target `zip`. `aes` contains `unsafe`; so does `zlib-rs`, accepted because hostile data is decoded in the worker.
4. **19 crates.** `diogenes-backend-rust-zip` has two external ones now. They are pure Rust, so `0009` D12.2 holds and no target needs a C toolchain. The licences ask for notices, as our present dependencies' do; nobody has examined them against EUPL-1.2.
5. **An App Store build carries its own cryptography**, about which Apple may want a declaration on export. I could not verify the present rule. M6 must, before a submission. It touches one distribution, and leaves the other three platforms alone.
6. **Each job asks again.** Ark keeps a password while the archive is open; opening five files from a locked zip here means five questions. That is worse, and `0016` Deferred 3 owns it. It should follow as soon as `JobSpec` has its field. It is not a reason to delay reading.
7. **Overwriting in memory is a partial promise.** `zeroize` covers `JobPassword` and the keys, not the toolkit's text field, the pipe's buffers or the serialiser's copies. In a worker process, exit ends the rest. The record should say this much and no more.

## 6. Objections

**"Backends are discovered, not assumed: use `libarchive` where it is there."** VISION's next sentence is "Native-Rust archive backends are the floor; platform archive facilities are … used where they are present, working, **and better**." For this it is not better: the same byte check, no way to try again on one handle, no comparison of headers. It stays in the chain, selectable, and M6.B may offer
`encryption_read` when its build has a crypto library. Nothing waits for it.

**"Then mix: the floor lists, `libarchive` reads the locked ones."** D4.4 allows that for a whole job with named entries, each proved by its `EntryCheck`. An AE-2 entry has no checksum to prove it by. Building per-entry hand-off for one format, to save the code above, on two or three platforms of four, is the larger design.

**"Authenticate before use; you hand out bytes first."** The rule protects a reader who trusts the bytes. Ours does not: `Read` in this crate already gives bytes before the CRC is known, and an error at the end condemns them all. Zip data is hostile input with or without a password, and is decoded in the worker.
A caller that acts on bytes before the end is wrong today too. Whatever fits in one piece is authenticated first regardless.

**"One more error variant for 1 in 256."** Without it, somebody who mistyped is told "This entry is damaged … get it again", and downloads a sound archive a second time. CLAUDE.md: error messages are a feature, and channels that carry meaning are not collapsed.

**"A proven password may still be the wrong one for this entry."** Yes, if entries have different passwords and this wrong one passed the check: 1 in 256 for a large stored ZipCrypto entry, 1 in 65,536 for a large AES one. The report therefore names both causes, and extracting that entry alone asks for its password.

## 7. What a ruling should say

1. The floor reads both, by section 1. `0024` Amendment 30 is narrowed: `Unsupported` remains for strong encryption and other methods.
2. Strong encryption and encrypted directories stay refused by name, until somebody brings a licence: implementing them "requires a separate, executed license agreement from PKWARE" ([APPNOTE](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT) 10.1).
3. **No backend or delegate gets a locked entry unless it has said that it reads the scheme.** KIO's worker reports no encryption at all, and by its source gives ciphertext for a stored entry (the motion). So M6.F looks at the flag itself or does not offer zip. M6.L and M6.M decline an archive with locked
   entries. The shipped `macos-ditto` rule gains the predicate "no entry is encrypted", or `ditto` would ask on its own terms.
4. Passwords are sent as UTF-8. A second encoding is `0007` Deferred 5's question.
5. One package, before M6.B and before the Windows app ships. Done when: archives by Info-ZIP, libarchive, 7-Zip and WinZip are read, or it is written down which could not be had; the corpus generator makes a wrong password that passes and damage of each kind, for both schemes; the fuzz target has run; and both desktop dialogs have been seen in the running app, which closes `0041` item 12 for the password.
