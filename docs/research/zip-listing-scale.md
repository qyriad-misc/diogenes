# Listing zips: a million entries, and other people's archives

As of 2026-12-25. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores, the
`rust-zip` backend as roadmap package M1.H left it. All of it verified by experiment.
Other builds were running at the same time (load average 4), so the times are upper
bounds; six runs each, lowest to highest.

## A million entries

*Run:* `cargo test --release -p diogenes-backend-rust-zip --test scale -- --ignored
--nocapture`, with `TMPDIR` on a tmpfs, so no disk is in these numbers. 10⁶ stored
files of 16 bytes with names of 48, 188 MB, counted by zip64.

| | |
|---|---|
| `open`: the whole directory, and every entry's own header | 172–200 ms |
| `list`: every `EntryRecord`, made and dropped | 393–447 ms |
| `record`: one entry by its reference | 11–22 µs |
| peak memory of the process, 3 MiB before | 35 MiB after the first run, 47 after three |

- **Compared with 0016's scratch backend** (496 ms, 171 ms, 112 MB, when it read
  every local header): opening is faster, because entries that lie close together
  share a read of 256 KiB; memory is lower, because 24 bytes are kept of an entry and
  the directory is read again to list it.
- **Listing is slower than the scratch backend's.** Timed alone, a million calls each:
  `entry_path_hazards` 172–219 ms, `decode_entry_name` 76–123 ms, `stored_name_hash`
  76–78 ms. So most of the time is in the functions that every backend shares, and
  the first, which goes over a name six times, is where to look if it matters. It
  is 0.4 µs an entry, on a worker; nothing says that it does.
- Where entries are large or out of order, `open` makes one read of 512 bytes for each.
  On a disk that seeks or a network share that is what it will cost (0016 Deferred 1).
  Not measured.

## Against archives found on this machine

*Run:* every `.zip`, `.jar`, `.whl` and the like on the machine, 493 files, listed by
this backend and by Python's `zipfile`: names, sizes and checksums, in order.
Python 3's `zipfile` opened 489. 486 were listed alike, 1 144 651 entries. The other
three are test files of Go's `archive/zip`:

| | Python | `rust-zip` |
|---|---|---|
| `utf8-osx.zip`: UTF-8 names without the flag | decodes as CP437 | `世界`, basis `ValidUtf8` |
| `comment-truncated.zip`: made to show different readers different files | lists one of them | refuses: the comment is cut off. Go refuses too |
| `test-badbase.zip`: the directory's length is wrong | lists 1 entry | refuses: a directory where it is said to start, and another going by its length. Go lists 2 |

- None of the 486 was flagged for something it does not have, apart from what is
  true and harmless: data before the first entry, in three test files.
- `comment-truncated.zip` was accepted at first. That is why an archive that ends twice,
  or in the middle of its comment, is refused now, and why the corpus has `two-ends.zip`
  and `cut-comment.zip`.

- **Looked at again the same day,** each byte by byte and with Go's reader and `unzip`. In the
  first the names are UTF-8 and Python is wrong. The other two contradict themselves and no answer is
  the right one; that they are refused is a choice (0022 item 2 and "Referred", 3).
- **Run again** after 0022's rulings, on 498 archives, JDK `.jmod` files among them: 495 alike in stored
  names, sizes and checksums; the two above refused; one that Python refuses too. The `.jmod`
  files are reported to have 4 bytes in front, which they have (`JM` and a version).

## Which directory other readers believe

*Run and read:* Go 1.27.5 `archive/zip/reader.go`, Python 3.13.18 `zipfile`, on fixtures of the corpus.

| | Go | Python |
|---|---|---|
| Place and length of the directory do not fit | takes the place, if a record is there (`readDirectoryEnd`, "just use a baseOffset of 0"); else the length | takes the length, and moves every offset by the difference |
| Number of entries | compared modulo 65536 | not looked at |
| Disk numbers in the end record | not looked at | not looked at |
| A digital signature in the directory | ends it: what follows is not shown | is an error, also where it is allowed |
| Which end record | the last; an error if its comment is cut off | the last |

## Hostile input

*Run:* `cargo fuzz` 0.13.2 (libFuzzer, coverage-guided) with a target that opens the bytes, lists them, fetches
the last entry again, and checks the seal, the hazards, that no more than 16 times the file is
read, and that the text handed out is at most 3 times the file. It works on the pinned stable compiler
as long as no sanitizer is asked for: `cargo fuzz build -s none`, outside the Nix shell, which has
no such tool. Seeds: the zips of `tests/corpus` and Go's test data; a dictionary of the
signatures; inputs up to 6000 bytes; two processes. 104 million inputs in 41 minutes: no
panic, no broken check, 1308 edges covered. One input was reported as taking over five seconds. Run by
itself, three times, it takes a few milliseconds; in the same minute the kernel killed another
process here for want of memory, which is the likely reason and not a proven one. After the last changes to
the backend, 8.8 million more from the same inputs, in 401 s: nothing.

The target is not checked in: it needs a crate of its own, and where that belongs is not ruled. What it
cannot find is what takes many entries, so that is in `crates/diogenes-backend-rust-zip/tests/hostile.rs`:
before 0022, 630 KB could make 786 MB of link targets, 1.8 MB could be read as 1.6 GB, and 3 MB took 7.6 s
to count compression methods in a release build.

*What the tests did not notice:* `cargo mutants`, one change at a time, over `rust-zip`, `entry_path.rs`,
`selection.rs`, `diogenes-job-engine` and `diogenes-job-host`; the engine was stopped before its last files
(`stage.rs` was done in a second run, half of `sniff.rs` was not done). The survivors that mattered have
tests now. Known to survive still: whether the backend's `self_test` can fail, which has no way to be handed
a wrong answer; sizes of reads and of tails, which cost time and change no answer; the
`Interrupted` retry of a read, which nothing here can provoke. The survivors were not all tried again
after the tests were written.

## Windows

*Run:* the tests of `diogenes-archive-model`, `diogenes-backend-rust-zip` and
`diogenes-archive-candidates`, built for `x86_64-pc-windows-gnullvm` with llvm-mingw
20261215 and run under Wine 11.0: all pass. Evidence about our code and Rust's `std`,
not about Windows.

## Not known

- macOS's Archive Utility is said to write archives over 4 GiB without zip64, with
  sizes and offsets cut to 32 bits. Such an archive would be listed here with
  `PrependedData` of a multiple of 4 GiB, and without data offsets for its first
  entries. Not checked; it wants an archive made on a Mac, before M2.E reads one.
