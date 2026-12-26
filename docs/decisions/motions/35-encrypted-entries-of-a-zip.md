# Motion 35 — Who reads the encrypted entries of a zip?

(The row of that name in the roadmap's "Provisional choices": "Needs a package". No package owns it. It touches `0007` D1, D3, D4 and
Deferred 1, `0008` Amendment 53, `0016` Deferred 3 and `0024` Amendment 30. The roadmap has nothing that waits for it. Proposed here: before M6.B, which may
otherwise answer it by accident, for Linux alone; and before the Windows app ships.)

## Question
*Somebody opens a zip that asks for a password. They know the password. On which platforms can we use it, whose code does it, and what do we say when it was the wrong one?*

What the code does on 2026-12-26 (read; the test named was run):

- `rust-zip` lists such an entry with its scheme (`ZipCrypto`, `WinZipAes`, or "PKWARE strong encryption"), and reading it is
  `Unsupported(Encryption(scheme))`, "And not `PasswordRequired`, which would ask a person for something of no use"
  (`crates/diogenes-backend-rust-zip/src/contents.rs`; test `what_cannot_be_read_here_says_which_method_or_encryption_it_is`). A person reads: "This entry is
  compressed or encrypted in a way that this app cannot read. Another app may be able to extract it."
- If the *directory* is encrypted the archive is refused, `EncryptedHeaders`; its offer has `encryption_read: Vec::new()`.
- It is the only backend there is. `libarchive`, `kde-kio-archive`, `gnome-autoar`, `macos-ditto` and `windows-tar-exe` are crates with a comment in them.
- **Everything behind it is built.** The engine sets locked entries aside and goes on with the others, asks one question at a time, tries an answer on all, and keeps what was given for the
  length of the job (`pipeline/extract/questions.rs`). The dialog is on both desktops. Nobody has seen it in the running app (`0041` item 12).
- **The engine takes `open_entry` succeeding for "this password fits".** With several known it uses the first for which it does (`secrets_for` in `pipeline/extract/entry.rs`). If the data then
  turns out wrong, `Damaged`, the staged file is discarded and the person is told: "This entry is damaged in the archive". If a *read* says `PasswordRequired`, the file is discarded too
  and the entry goes back to be asked about. In an archive read in order, that is too late: the entry fails.
- **No script can give a password.** No operation of the archiver has a `Secret` parameter, and `JobSpec` has no place for one (`0016` Deferred 3).

What the formats give, and when it is known:

| | ZipCrypto ("traditional PKWARE") | WinZip AES (method 99) |
|---|---|---|
| Needs | CRC-32 and three 32-bit keys: a page of code | AES in counter mode, HMAC-SHA1, PBKDF2 with 1,000 rounds |
| Known before any data | one byte of a 12-byte header. **1 wrong password in 256 passes** [1] | two bytes. "1 in 65,536" passes [2] |
| Known at the end | the CRC of what came out | 10 bytes of authentication code over the *encrypted* data. AE-1 has the CRC as well; AE-2 stores 0 for it [2] |
| A wrong password that passed | cannot be told from damage | cannot be told from damage; but it can be known **before anything is written**, by reading the entry's data once more |
| Worth as protection | "considered weak by today's standards" [1] | not looked into here |

[1] [APPNOTE](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT) 6.0.1 and 6.1.6. Where the sizes come after the data, the byte is of the entry's time and not of its CRC, as Info-ZIP
writes it; `libarchive` and the `zip` crate both know this. [2] [WinZip's specification](https://www.winzip.com/en/support/aes-encryption/), which also has WinZip 11 write AE-1 for most files and AE-2 for those under 20 bytes.

Tried on archives made with Info-ZIP's `zip -P`. In a **deflated** entry of 3.5 MB, 71 of 20,000 wrong passwords passed the byte, and for every one of them the decoder failed within 21 packed bytes. In a **stored** one of 4 MB, 14 of 3,000 passed, and
for the seven that were followed nothing said no before the CRC at the end. So for most ZipCrypto entries the first bytes settle it, and for a stored one nothing does. PBKDF2 took 0.8 ms for one entry (OpenSSL, through Python): a hundred thousand small entries are 80 s of processor time for one password, and an entry that is tried and then opened pays twice.

Who else can read them:

| | What was found | Checked |
|---|---|---|
| `libarchive` | reads both. Without a crypto library in the build, AES fails: "Decryption is unsupported due to lack of crypto library". Strong encryption and encrypted directories are refused ([source](https://github.com/libarchive/libarchive/blob/master/libarchive/archive_read_support_format_zip.c)) | source |
| `gnome-autoar` | asks by a signal and hands the answer to `libarchive` ([source](https://gitlab.gnome.org/GNOME/gnome-autoar/-/blob/master/gnome-autoar/autoar-extractor.c)) | source |
| KIO's archive worker | no. It has no password at all ([kio_archive.cpp, 26.12](https://invent.kde.org/network/kio-extras/-/blob/v26.12.0/archive/kio_archive.cpp)), and `KZip` never looks at the flag that says "encrypted" ([kzip.cpp, 6.33](https://invent.kde.org/frameworks/karchive/-/blob/v6.33.0/src/kzip.cpp)): by its source, a *stored* encrypted entry comes out as its ciphertext, without an error | source; not run |
| Ark | reads both and writes AES, by libzip ([libzipplugin.cpp, 26.12](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/plugins/libzipplugin/libzipplugin.cpp)) | source |
| Explorer, Windows 11 | "does not support operations on encrypted archive files" ([Microsoft Support](https://support.microsoft.com/en-us/windows/zip-and-unzip-files-8d28fa72-f2f9-712f-67df-f80cf89fd4e5)) | documentation |
| `tar.exe` | it is `bsdtar` ([Microsoft](https://learn.microsoft.com/windows/tar/)), whose manual has `--passphrase`, "unless you realize how insecure use of this option is": it is on the command line ([manual](https://github.com/libarchive/libarchive/blob/master/tar/bsdtar.1)) | **whether Microsoft's build decrypts: not verified** |
| macOS | `ditto --password` makes it "prompt for a password" ([manual](https://keith.github.io/xcode-man-pages/ditto.1.html)) | **which schemes, and what Archive Utility reads: not verified**; the reports found contradict each other on AES |

Pure Rust, by crates.io on 2026-12-26: [`zip`](https://crates.io/crates/zip) 9.10.1 (MIT, released on 2026-12-22) reads both, but keeps one entry for a name, which is why `0007` D3 does not use it. RustCrypto has the parts, each "MIT OR Apache-2.0":
[`aes`](https://crates.io/crates/aes) 0.9.4, [`ctr`](https://crates.io/crates/ctr) 0.10.1, [`hmac`](https://crates.io/crates/hmac) 0.13.0, [`sha1`](https://crates.io/crates/sha1) 0.11.0, [`pbkdf2`](https://crates.io/crates/pbkdf2) 0.13.0,
all released in 2026. For ZipCrypto alone no crate was found that is more than part of a zip reader. Both licences are permissive and ask for their notices to be kept; nobody has examined them against EUPL-1.2 for us.

Fixed and not to be reargued: the floor is pure Rust (`0009` D12.2); consent to a disputed reading does not travel down the chain (`0031`); a document's jobs run on the backend that listed it (`0007` D4.3); a dismissed password
stands for all locked entries (`0008` Amendment 53), and Escape means "Keep Locked" (`0028` item 8); a script is never asked (`0008` §3); a password is redacted in `Debug` and written nowhere that lasts (`0008` §3).

## Proposition (a strawman, written to be attacked)
**The floor reads both. One package, on every platform, and no other backend is ever needed for it.**

```rust
// diogenes-backend-rust-zip
encryption_read: vec![ZipCrypto, WinZipAes],
enum ZipUnlocking { Traditional(ZipCryptoKeys), Aes { cipher: /* aes + ctr */, authentication: /* hmac + sha1 */ } }

// diogenes-archive
pub enum ArchiveError { /* … */
    /// The password passed the format's first look, and the data is not what was listed.
    /// Either is possible, and nobody can say which.
    WrongPasswordOrDamaged { for_entry: Option<Box<EntryPath>>, what: String },
}
```

1. `open_entry` answers `PasswordRequired` if there is no password or the first look fails.
2. For AES the authentication code is checked over the whole entry *before* the first byte is given out. For ZipCrypto the start of a deflated entry is decoded before `open_entry` answers. What
   goes wrong after that is `WrongPasswordOrDamaged`.
3. The engine treats that as locked, once for each password: the staged file goes, and the question comes again with "This password did not open it, or the entry is damaged". After the same password twice, it is reported as damage.
4. Where several passwords are known, each is tried to the end of the entry and not to the end of `open_entry`.
5. PKWARE's strong encryption, and with it the encrypted directory, stays refused, by name: its document asks for "a separate, executed license agreement" (APPNOTE 10.1).
6. A password lives in the job that asked. It is overwritten in memory when the job ends, and the next job asks again.
7. A script gets `PasswordRequired` for each locked entry. An operation gains a `Secret` parameter with M4.B.

## What a ruling must decide
1. Who reads them: the floor, whichever library is there, or a chain in which the floor hands on. And for each scheme alone: AES could come without ZipCrypto, or the other way round.
2. What "select or mix" means for an archive that is locked in part. By `0007` D4.4 a hand-off is for a whole *job*, with its entries named; "extract all" names none, and `rust-zip` refuses entries and not the job.
3. How a wrong password is told from damage, by whom, and what the person reads. What the engine may conclude from `open_entry`.
4. Whether bytes may be staged before the entry is known to be right, for each scheme; and what happens where there is no staging, and in an archive that is read in order.
5. Where a password lives, how long, and whether a document may remember one from job to job (`0016` Deferred 3).
6. What a script is told, and by which way it may give a password: a parameter, never a command line.
7. Strong encryption and hidden names: refused for good, or until somebody asks.
8. The package: its number, what it needs, and whether M6.B, M6.F, M6.L and M6.M must decline locked entries.

## Things the advocates should weigh
- **For `libarchive`:** it exists, others maintain its cryptography, and the dialog is seen without a line of ours. But no rule of ours has it on Windows, and it may be absent on Linux; and it would
  have to list the archive too (D4.3), without the comparisons of `0024` and `0037`, or be handed the job.
- Cryptography in the floor is ours to answer for: a new kind of code to review and fuzz, and several more crates in the worker (not counted). Decrypting only means that no random numbers and no choice of parameters are ours. Writing (M5.A) would change that.
- Reading an AES entry twice doubles the I/O of a large one, for an accident of 1 in 65,536. The engine stages every file and discards it if it is wrong, so the second reading may buy only a better sentence.
- Most encrypted zips are made elsewhere, and Info-ZIP's `zip` writes ZipCrypto. To leave it out is to tell somebody with the right password that they cannot have their file.
- `KZip`'s silence means that a KIO backend in the chain would hand out ciphertext as a file. Whatever is ruled, somebody must check for the flag before it.
- AE-2 has no checksum in the listing (`NotStored`), so `EntryCheck` has one thing less by which a hand-off can prove that two backends mean the same entry.
- The bytes of a password are in no specification: we send UTF-8, an old tool on Windows used its code page. Whether to try a second encoding is a question of the same kind as names (`0007` Deferred 5).
- The corpus has archives that *say* they are encrypted, and none that is. Real ones, a wrong password that passes, and damage in each kind must be made by its generator.
- `JobPassword` and `ArchiveSecrets` redact their `Debug`, and serialise in clear, for the worker's pipe. Neither is overwritten when dropped, and copies are made as they are passed on. `zeroize` helps with what it holds, not with what a toolkit's text field kept.
