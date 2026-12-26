# Reading zips: what one entry costs, how fast it goes, and hostile data

As of 2026-12-26. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores and 16 GB, `rust-zip` as roadmap
package M2.E left it, where nothing else is said, with flate2 1.1.11 over zlib-rs 0.6.10. All of it verified by experiment. Other agents' builds ran at the
same time (load average 3 to 17), so times are upper bounds and small differences mean nothing.

## Opened from the directory: how long until the seal, and until all is compared

As of 2026-12-26, with decision 0037 built (roadmap M3.N). ext4 on a virtual disk, load average 1 to 5, one run of the test before the change and one after, two values each. "Before" is the commit before, whose `open` read the header in front of every entry. The numbers in brackets are reads of the file.

*Run:* `TMPDIR=… cargo test --release -p diogenes-backend-rust-zip --test scale until_the_seal -- --ignored --nocapture`. The archive is dropped from the page cache by `dd oflag=nocache`.

| | until the seal, before | after | the comparison that follows |
|---|---|---|---|
| 100 000 entries of 16 bytes, 18 MB, in the page cache | 70, 89 ms (398) | 56, 61 ms (175) | 11 ms (304) |
| the same, dropped from it | 102, 133 ms | 62, 63 ms | 19 ms |
| 1 000 000 of 16 bytes, 188 MB, in the page cache | 840, 845 ms (3632) | 559 ms (1471) | 103, 110 ms (2890) |
| the same, dropped | 936, 940 ms | 580, 592 ms | 169, 185 ms |
| 20 000 of 64 KiB, 1.3 GB, in the page cache | 60, 63 ms (20 072) | 11 ms (63) | 28, 35 ms (20 034) |
| the same, dropped | **1.2, 1.3 s** | **14, 16 ms** | 1.0 s |
| 100 000 of 33 KiB, 3.4 GB, in the page cache | 205, 258 ms (100 180) | 52, 55 ms (175) | 124, 158 ms (100 086) |
| the same, dropped | **5.9, 6.1 s** | **60, 62 ms** | 2.2, 2.5 s |

And with a millisecond added to each read, which imitates a share by sleeping and is no measurement of one:

| | until the seal, before | after | the comparison that follows |
|---|---|---|---|
| 100 000 of 16 bytes | 0.58 s | 0.26 s | 0.37 s |
| 1 000 000 of 16 bytes | 5.2 s | 2.4 s | 3.5 s |
| 20 000 of 64 KiB | **25 s** | **0.09 s** | 23 s |
| 100 000 of 33 KiB | **135 s** | **0.27 s** | 114 s |

- One entry's contents after that, not in the page cache: 0.5 to 0.7 ms before, 0.5 to 0.9 after, for the read of its header; with the millisecond, 14 ms and 22.
- **What it costs.** Each entry that is read has its header read just before: 3.7 µs became 5.8 for 4 KiB stored, 1.9 became 4.0 in one pass, 1.4 became 3.5 for 100 bytes deflated (`reading_speed`, tmpfs, both on one evening). Before, `open` had paid 0.1 to 1.2 µs for each. Making the file takes 34.
- The rest of the time until the seal is going through the directory twice, once to open and once to list. For a million entries that is most of it.
- **The rule that decides whether any header has to be read** (`sharing.rs`) was held against the headers on 2 000 000 random archives with lying and nested headers (`DIOGENES_RANDOM_ARCHIVES=2000000 cargo test --release -p diogenes-backend-rust-zip --lib`, 12 s): in 668 513 nothing overlapped by the directory, and by the real extents no entry was beyond the bound in any; in 28 873 of them entries did share data, which is no longer reported.
  Of the 1 331 487 others 298 666 had entries beyond it, the same as before.
- **Not known:** a real share, a disk that seeks, and whether the comparison disturbs an extraction beside it on either.

## What a disputed archive costs

As of 2026-12-26, on the same machine, with decision 0031 built: every reading of a disputed archive is tried before it is offered. `/dev/vda` says that it does not rotate; ext4; load average 1.4 to 1.8.

*Run:* `TMPDIR=… cargo test --release -p diogenes-backend-rust-zip --test scale the_readings -- --ignored --nocapture`. One archive, then the same one with an end that leads to two places in its directory, then to
four. Each reading is all of the entries but at most the first three, so this is the dearest form for its size. "Refused" is `Undisputed`, "opened" is `Preferred`; both do the same reading. Two runs of the test, four values each:

| | one reading | two | four |
|---|---|---|---|
| 100 000 entries of 16 bytes, in the page cache | 17–21 ms | 43–47 ms | 79–97 ms |
| the same, dropped from it | 29–50 ms | 52–82 ms | 90–117 ms |
| 20 000 of 64 KiB, in the page cache | 27–35 ms | 59–69 ms | 116–134 ms |
| the same, dropped | 1.1–1.6 s | 1.3–1.5 s | 1.4–2.2 s |
| 100 000 of 33 KiB, 3.4 GB, in the page cache | 138–167 ms | 303–361 ms | 581–631 ms |
| the same, dropped | 6–9 s | 6–11 s | 7–14 s |

The dropped rows of the second and third archive in the first of the two runs were printed to the second only.

- **In memory each reading costs about one `open`**, as expected, and a little for walking the directory once to find its end.
- **Out of memory, four cost hardly more than one if the entries are large.** What takes the time then is fetching each header, and these readings share their headers, so all but the first find them in the page cache. The spread between two runs
  of one thing is wider than the difference. Two archives in one file with headers of their own share nothing, but then the headers together are no more than a file of that length can hold: the cost goes with
  what is in the file, and not with four times that. (That second case is by reasoning and was not measured.)
- **Since 0037** each reading is its directory. The same test, later on the same day, one run, for one, two and four readings: 13–14, 37–40, 73–75 ms for the first archive in the page cache and 25–26, 47–55, 78–88 dropped from it; for the 20 000 of 64 KiB 3, 7–8, 12–14 ms
  and dropped 6, 11–14, 18–20; for the 100 000 of 33 KiB 14–15, 36–39, 69–73 ms and dropped 22–37, 46–63, 82–92. So the seconds are gone, and four readings cost about four directories, as 0037 says. The points above explain the table and hold no longer.
- That `dd oflag=nocache` did drop it: the same `open` takes 40 times as long after it.
- **Not known:** a disk that seeks, and a share that nothing is cached of. There it would be the sum of the readings.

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

- **Fuzzed again with 0031**, by `tools/fuzz`' target `zip`, which now accepts no refusal of a disputed zip and has every reading that is offered open: one process, 15 minutes, 3 764 435 inputs of up to 6000 bytes, 2492 edges covered,
  and nothing. With `rust-zip` changed so that a reading that breaks the bound is a refusal, the seeds alone fail it (`two-ends-last-piled-up.zip`).

- **Fuzzed again with 0037**, one process each, 4 cores, all three at once: `zip`, which now also compares the own headers and holds what that says of an entry to what reading it says, 16 minutes, 3 769 834 inputs of up to 6000 bytes, 2732 edges covered; `extract`, 16 minutes, 133 989 whole jobs, 5764 edges; `wire`, 11 minutes, 41 487 306 inputs, 6830 edges. Nothing.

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
