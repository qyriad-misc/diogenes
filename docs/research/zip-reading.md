# Reading zips: what one entry costs, how fast it goes, and hostile data

As of 2026-12-26. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores and 16 GB, `rust-zip` as roadmap
package M2.E left it, with flate2 1.1.11 over zlib-rs 0.6.10. All of it verified by experiment. Other agents' builds ran at the
same time (load average 3 to 17), so times are upper bounds and small differences mean nothing.

## What it costs to open one entry of a large archive

Nearly all of it is `open`, which reads the directory and the header in front of every entry, because how many of those
disagree is a fact that has to be known when an archive is open (0016 Deferred 1). Every job pays it, also one that
wants a single file.

| | `open` | then that entry's record | then its contents |
|---|---|---|---|
| 1 000 000 entries of 16 bytes, 188 MB, on tmpfs | 226–293 ms | 13–15 µs | 10 µs |
| 20 000 entries of 64 KiB, 1.3 GB, ext4, in the page cache | 36 ms | | 42 µs, all 64 KiB |
| the same, not in the page cache | 0.9 and 1.1 s | | 0.4 and 6 ms |

*Run:* `TMPDIR=… cargo test --release -p diogenes-backend-rust-zip --test scale -- --ignored --nocapture --test-threads=1`.
The archive is dropped from the page cache by `dd oflag=nocache`.

- **The third row is the one to worry about**: 45 to 55 µs for each entry whose header lies far from the last. That is a virtual
  disk on solid state. A disk that seeks takes some 10 ms for each (not measured), which would be **minutes** for these 20 000, for a double
  click on one file, and a network share is of the same kind. If opening left the headers alone, and read only that of the entry
  wanted, it would be the directory (1.8 MB here) and one read.
- So this is a reason for the motion of 0016 Deferred 1, and for a zip the saving is in one fact, `OwnHeadersDisagree`. Two more things
  that opening works out need the place of every entry's data, which is behind its own header: `PrependedData`, and which entries share data. The
  second could take the header's place for it, at the price of not being exact.

## How fast

*Run:* `… --test scale reading_speed …`, on tmpfs, one thread, decoded and checked and thrown away. Text of random numbers, which packs to a
sixth in large files.

| | one by one | in one pass |
|---|---|---|
| 256 MiB in one entry, stored | 2.6–2.9 GB/s | 2.8–3.7 GB/s |
| the same, deflated | 650–700 MB/s | 920 MB/s |
| 100 000 of 4 KiB, stored | 5 µs each | 2–3 µs |
| the same, deflated | 11–13 µs each | 9 µs |
| 500 000 of 100 bytes, deflated | 3.7 µs each | 1.7 µs |

- **zlib-rs against miniz_oxide**, flate2's other decoder in Rust, by changing the feature: 587 MB/s in place of about 700 for the large entry, 7.6 µs in place of 3.7 for the
  smallest. miniz_oxide has no `unsafe` and zlib-rs does. What decides for the faster one is that a decoder of hostile data runs in the worker (0008 §1.3).

Whole jobs, from `diogenes-job --spec-json - --events json-lines` starting to its end, release build, the median of three, archives
by Python's `zipfile`:

| | tmpfs | ext4 |
|---|---|---|
| one file of 1 GiB, stored | 0.39 s, 2.8 GB/s | |
| the same, deflated | 1.27 s, 850 MB/s | 1.15 s, 940 MB/s |
| 50 000 of 4 KiB, stored: 1, 2, 4 workers | 1.72, 1.17, 0.87 s | |
| the same, deflated | 1.67, 1.25, 0.86 s (58 000 files a second) | 2.33, 1.84, 1.68 s (30 000) |

Making the files is what takes the time: decoding 4 KiB is 11 µs, and a file is 34 µs of one worker on tmpfs and 47 on ext4. More of the same, by M2.B, is in
`extraction-throughput.md`.

## Other people's archives

*Run:* a `Test` job on every `.zip`, `.jar`, `.whl`, `.jmod`, `.nupkg`, `.docx`, `.egg` and `.apk` on the machine, by size and name once each: 496, 519 MB. **494 are whole**, every
entry read and its checksum right. Two are `Disputed`, Go's `test-badbase.zip` and `comment-truncated.zip`, as before (`zip-listing-scale.md`). None came near the bound for entries
that share data.

## Hostile data

- **By overlap** (<https://www.bamsoftware.com/hacks/zipbomb/>): `tests/hostile.rs` builds both forms, one piece of data that every entry points to, and entries that hold each other's headers
  as text. 24 KB of the first claims 131 MB, and 24 MB of it can be read, by whoever reads and in whatever order.
- **Data that makes nothing:** five megabytes of empty deflate blocks is a single `read` without a byte to show for it. The backend looks for a cancel between pieces of 128 KiB by itself
  (`a_cancel_is_heard_inside_a_single_read`).
- **Fuzzing.** `cargo fuzz` 0.13.2 without a sanitizer, as in `zip-listing-scale.md`, with a target that reads every entry of every reading, by a clone in pieces of 700 bytes and in one
  pass in pieces of 4096, and checks that no more comes out than was listed, that what ends well has the listed size and checksum, that an end stays one, that both ways agree, and that all of it
  together is within twice the bound. In the first minute it found that the text of an error depended on the size of the buffer. After that was mended: two processes, 20 minutes, 22.2 million inputs of up to
  6000 bytes, 2375 edges covered, and nothing. The target is not checked in, for the reason given there: where such a crate belongs is not ruled.

- **Broken on purpose:** 31 changes, one at a time, in `contents.rs`, `sharing.rs`, `session.rs` and `record.rs`. One survived and has a test now
  (`what_comes_after_the_end_of_compressed_data_is_not_read`). Two more survive because they change no answer: they ask whether data that *touches* shares, and between the data of two
  entries there is always a header.

## What is missed on Windows: Deflate64

Not run; from others' reports. Windows' Explorer compresses with Deflate64 (method 9) when what it zips is over 2 GB. Microsoft's own article says so of Vista and Server 2008
(copy at <https://mskb.pkisolutions.com/kb/301325>); for today's Windows there are people whose Explorer-made archives other programs cannot read, Ark among them
(<https://bugs.kde.org/show_bug.cgi?id=506685>, <https://github.com/ITISFoundation/osparc-simcore/issues/2843>). By 0007 Deferred 1 the floor reads "stored" and deflate, so we
list such an entry and cannot extract it, and on Windows no other backend is in the chain. To falsify: zip a file of 3 GB in Explorer on Windows 11 and look at its method.

## Not known

- Anything about a disk that seeks, or a share: the numbers above for them are reckoned.
- Archives over 4 GiB by macOS' Archive Utility (`zip-listing-scale.md`, "Not known").
