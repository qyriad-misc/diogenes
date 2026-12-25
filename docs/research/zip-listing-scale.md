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
| `test-badbase.zip`: the directory's length is wrong | lists 1 entry | refuses: 2 claimed, 1 found. Go lists 2 |

- None of the 486 was flagged for something it does not have, apart from what is
  true and harmless: data before the first entry, in three test files.
- `comment-truncated.zip` was accepted at first. That is why an archive that ends twice,
  or in the middle of its comment, is refused now, and why the corpus has `two-ends.zip`
  and `cut-comment.zip`.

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
