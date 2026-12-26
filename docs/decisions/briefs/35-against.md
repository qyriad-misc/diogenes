# Motion 35, against: prove the password once, and do not ask about damage

**Summary.** The floor should read both schemes, on every platform; that half of the proposition is right, and I do not contest it.
What is wrong is its account of a wrong password. It judges each entry alone, so it reads every AES entry twice, asks a person about damage, and forgets a password that has just been shown to be right.
I propose that a password is **proved** on one small entry, to that entry's end, before it is used on the rest; after that, damage is damage, nothing is read twice, and the open document keeps what was proved.

## What I concede

- **`rust-zip` reads ZipCrypto and WinZip AES.** The floor is pure Rust (`0009` D12.2), Windows has nobody else in the chain for zip (`0007` D4), and a document's jobs run on the backend that listed it (D4.3).
- Strong encryption and encrypted directories stay refused, by name (item 5).
- `open_entry` succeeding must stop meaning "this password fits". That is a real fault in today's engine.
- A script gives a password by a `Secret` parameter with M4.B, never on a command line.
- For an archive with a **single** locked entry, wrong and damaged cannot always be told apart, and saying so is right.

## The mistake: "nobody can say which"

The motion says that a wrong password which passed the first look "cannot be told from damage". For one entry that is true. For an archive it mostly is not, because an archive has more than one witness.
If a password decodes one entry to its end and the CRC-32 or the authentication code agrees, a wrong password would have had to match by chance: about 1 in 2⁴⁰ for a ZipCrypto entry of four bytes or more (the header's byte and the CRC),
and 1 in 2⁹⁶ for AES (two bytes and ten). When entry 3,412 then fails under that password, the sentence is "this entry is damaged", and no question is needed.

I ran it (`/tmp/claude-0/s/696068242576/scratchpad/litigation/35a/exp.py`): 200 files of 0.2 to 3 KB in one archive by Info-ZIP's `zip -P`, 100 deflated and 100 stored, against 2,000 wrong passwords.

| Of 2,000 wrong passwords | |
|---|---|
| pass the first look of at least one of the 200 entries | **1,046** (52 %) |
| pass that of at least one *stored* entry, which nothing contradicts before its end | **645** (32 %) |
| pass the first look of the smallest entry | 3 |
| also survive decoding that entry, 33 packed bytes, to its end | **0** |

So "1 in 256" is the figure for one entry. In an ordinary archive an ordinary typing mistake passes *somewhere* half the time. The proposition handles each such pass by itself, after the fact. One small entry settles all of them, before.

## Where the proposition goes wrong

### 1. GNOME or KDE: one bad entry among 5,000, and the person is asked about it

Somebody extracts an encrypted zip of 5,000 photos to a new folder, types the right password and goes for coffee. One photo was damaged in the download.

*Proposition:* the entry is `WrongPasswordOrDamaged`, which by item 3 the engine "treats … as locked", so "the question comes again". The work list is finished only when nothing is set aside (`work_list.rs`, `take`), and a new folder is
committed as one, after that (`StagedRoot`; `commit_the_root` in `extract/mod.rs`). So **4,999 sound photos stay in the staging directory until somebody answers a question that has no right answer.** If they type the password
again, they learn it was damage. If they press "Keep Locked", the entry goes the way of locked ones, `needs_a_password`, and the report says `NeedsPassword` (`0033`): false, and the advice that follows from it is useless.
A script cannot answer, so it gets the wrong cause every time.

This also collides with a rule that binds us. `0008` amendment 54: "**Damage** … is reported and **not asked about**", with a test, `a_damaged_entry_is_reported_and_not_asked_about`. The proposition amends that for every encrypted
archive and does not say so.

*Alternative:* the password was proved by the first entry. The damaged photo is `Damaged`, reported with the others at the end, and the folder is there when the person comes back.

### 2. Windows: a 40 GB AES entry on a hard disk or a share

Item 2 reads the whole entry for its authentication code before the first byte is given out. At 150 MB/s that is about four and a half minutes more (reckoned, not measured), inside `open_entry`, whose signature has nothing to report progress with.
`VISION.md` names "extracting very large files" on a slow disk as one of the two things this app is to be good at.

What it buys is a sentence, for 1 wrong password in 65,536. The bytes are safe without it: the engine stages the file and discards it. libzip, which Ark uses, reads once and
compares the code when it gets to the end ([zip_source_winzip_aes_decode.c](https://github.com/nih-at/libzip/blob/main/lib/zip_source_winzip_aes_decode.c), `verify_hmac`). Item 4 multiplies the cost: "each is tried to the end of the entry" reads a large one once for every password that passes.

*Alternative:* one pass. The code is checked at the end, as the CRC of an unencrypted entry is today.

### 3. KDE and GNOME: opening five documents from one archive

Preview and open-in-place are `Extract` jobs of their own (`JobKind::Extract`'s own comment; `0008` §1.4). By item 6 a password "lives in the job that asked … and the next job asks again". Five double clicks are five password dialogs.

The apps we are to be measured against do not do that:

- **Ark** keeps it in the archive's interface object (`m_password`, [archiveinterface.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/archiveinterface.cpp)) and uses it at the start of the next extraction:
  "Password already known. Setting…" ([libzipplugin.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/plugins/libzipplugin/libzipplugin.cpp)).
- **File Roller** keeps it in the window, asks only `if (archive_is_encrypted (…) && (private->password == NULL))`, and clears it in `fr_window_archive_close` ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c)).

(Read in source, not run. I did not check what first-party apps on macOS or Windows do.) `VISION.md`'s test is that a long-time user cannot tell. A KDE user could, at the second double click.

### 4. A destination that cannot stage

Where nothing can be staged, files are written under their final names (`InPlaceBestEffort`). Item 2 protects AES there. For a *stored* ZipCrypto entry it protects nothing: a mistyped password that passes the byte writes
noise under the real name until the CRC at the end, and a crash leaves it there. With a proof first, a wrong password never reaches the other entries.

## The alternative: a password has a standing

Two packages. The first is engine only, and the toy format, which has locked entries already, can test it. The second is the decoder. Neither needs a new `ArchiveError`.

```rust
// diogenes-archive: the backend says what it saw, and draws no conclusion.
pub enum ArchiveSecrets {
    NotAsked,
    /// The likeliest first. The reader takes the first whose first look passes, so a key is
    /// derived once for each password tried and not again on opening.
    Passwords(Vec<JobPassword>),
    Declined,
}
pub struct ArchiveOpenedEntry<'r> {
    pub data: Box<dyn Read + Send + 'r>,        // checked at its end, in one pass
    pub unlocking: ArchiveUnlocking,
}
pub enum ArchiveUnlocking {
    NotLocked,
    /// Passed the format's first look. No more than that is claimed.
    FirstLookPassed { password: usize, first_look: EvidenceBits, at_the_end: EvidenceBits },
}
pub struct EvidenceBits(pub u16);               // ZipCrypto: 8, then min(32, 8 × size). AES: 16, then 80.

// diogenes-job-engine
pub(crate) enum JobPasswordStanding {
    /// Typed, and nothing has been read to its end with it.
    Unproven,
    /// `by` was decoded to its end and was what the archive says, with at least 32 bits of evidence.
    Proven { by: EntryRef },
}

/// Pure, and a table test: what a failure under a password means.
fn what_a_bad_ending_means(standing: &JobPasswordStanding, others_left: bool) -> BadEnding {
    match (standing, others_left) {
        (_, true) => BadEnding::TryTheNextPassword,                              // for this entry only
        (JobPasswordStanding::Proven { .. }, false) => BadEnding::Damaged,       // reported, not asked (0008 A54)
        (JobPasswordStanding::Unproven, false) => BadEnding::AnotherWitness,     // and if there is none: Undecided
    }
}
```

**How a proof is made.**

1. The entry that the question names is the smallest locked one that gives 32 bits. All other locked entries stay set aside, as now.
2. An answer releases **that entry alone**. Its ordinary extraction *is* the proof, so nothing is read for the proof's sake. (Where nothing can be staged it is first read without writing, and it is the smallest.)
3. Sound: the password is `Proven`, and everything set aside goes back.
4. Refused at the first look: up to 15 more get a first look, smallest first, since the engine is to find out "by trying which entries it opens" (`0018` amendment 6). One that passes is read to its end. If none is sound, the question comes
   again. For AES that is at most 16 derivations for a wrong password, 13 ms by the motion's figure of 0.8 ms, and not the 80 s that a hundred thousand entries would take.
5. Passed, and bad at the end: the next witness decides. If that one is sound, the first was damaged.
6. **No witness left** (a single locked entry, or all of them bad): `Undecided`. Here the proposition's sentence is right, "This password did not open it, or the entry is damaged", and so is its rule that the same password twice means damage.

An entry that a *proven* password does not open at the first look is locked by another one, and is asked about, as today. That leaves one residue, and it should be written down: an entry locked by another password that happens to
pass the byte (1 in 256 for ZipCrypto) is called damaged. The diagnosis in the log says so. The person's sentence need not.

**The document keeps what was proved.**

```rust
// Engine → host. The number of the question and not the password, which the host sent itself.
JobEvent::PasswordProven { prompt: JobPromptId }

// diogenes-store: in memory, never in saved state, gone when the document closes, reloads or is told to forget.
pub struct ArchiveDocumentSecrets { proven: Vec<JobPassword>, keep: ArchivePasswordKeeping }   // WhileOpen (default) | AskEachTime

// diogenes-job-proto: settles 0016 Deferred 3. A script's `Secret` parameter arrives the same way.
pub struct JobSpec { /* … */ pub passwords: Vec<JobPassword> }
```

Only a proven password is kept, so a typing mistake is never remembered. `0008` §3 holds: the journal has its own record (`JournalRecord`), which does not contain the spec; a test should pin that. `JobPassword` already redacts its `Debug`.

**Other backends.** "No other backend is ever needed for it" should not be ruled. By `0007` D4 the order is data that a person can override, and `CLAUDE.md` says that a default is no ceiling. Rule this instead: every backend's `encryption_read` is backed by a fixture,
and **a backend that cannot see the flag refuses a zip that has it**. That is M6.F's acceptance test, because of `KZip`; a delegate declines locked entries unless its own fixture shows that it reads them. The proposition is silent on a hazard that the motion itself names.

## What it costs, honestly

- After an answer, the other locked entries wait for one small one. If the smallest locked entry is 4 GB, they wait for 4 GB. Entries that are not locked go on, as now.
- `open_entry`'s signature changes, in one real backend and the test ones.
- A password stays in memory for longer than a job. Someone at an unlocked desk could open more files from a window that is already open. `AskEachTime` is for them. The proposition's overwriting at the end of the job is worth having too, but the motion concedes that it does not reach what a toolkit's text field kept.
- One more state in the engine. The proposition has one as well ("once for each password", "the same password twice"), spread over entries.

## What would show me wrong

- Archives with a password for each entry are common. Then proofs do not carry over, and each group is asked about in turn.
- Most encrypted archives that people open hold one file. Then the proof decides less, though the single pass and the remembered password still stand.

## Rulings asked for

1. The floor reads both schemes. The rule order stays overridable, and `encryption_read` is backed by fixtures for each backend.
2. A backend reports a first look and never concludes. No `WrongPasswordOrDamaged` in `ArchiveError`.
3. A password is proved by one entry read to its end before it is used on the rest. After that a bad ending is damage, and `0008` amendment 54 stands.
4. One pass over the data, for both schemes.
5. A document keeps proven passwords until it closes, in memory only; `JobSpec` carries them.
