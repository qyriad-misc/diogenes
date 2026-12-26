# A listing as a job: a million entries, a stuck disk, and what signatures say

As of 2026-12-25. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores, the
job engine and `InProcessJobHost` as roadmap package M1.I left them. All of it
verified by experiment.

## A million entries, from file to observer

*Run:* `cargo test --release -p diogenes-job-host --test scale -- --ignored
--nocapture`, with `TMPDIR` on a tmpfs, so no disk is in these numbers. 10⁶ empty
files with names of 48, counted by zip64, listed by `rust-zip` through
`InProcessJobHost::start` to an observer that looks at each batch and keeps none.
Twelve listings, in two runs, while other builds ran (load average 2 to 4), so the
times are upper bounds.

| | |
|---|---|
| `start` returns after | 42–122 µs |
| first batch of entries at the observer | 147–249 ms |
| the job has ended | 0.79–1.1 s |
| batches; progress snapshots | 245; 8–11 |
| peak memory of the process | 36 MiB after the first listing (3 before it), 47 after six |

- **Nothing collects entries.** The peak is what `rust-zip` alone reaches
  (`zip-listing-scale.md`: 35 and 47 MiB). A batch of 4096 records is about 3 MB, and
  at most four exist at once: one being filled, two on their way, one being
  delivered.
- **What the engine adds** is the second digest, a clock reading for each entry and
  the way between two threads. The backend's own `open` and `list` took 0.77 s in the
  same minutes, on its own similar archive.
- **The first batch comes when the archive is open**, not when it is listed: `rust-zip`
  reads the whole directory and every local header first (0016 Deferred 1). That is the
  number to look at if a large archive feels slow to appear.
- **Since 0037**, 2026-12-26, twelve listings under both hosts, on ext4: `Listed` after 1.0–1.2 s and the end after 1.2–1.3, with the first batch after 160–300 ms. That
  is no faster for this archive: its headers lie so close that reading ahead served thousands with one read. Where entries are large it is another matter (`zip-reading.md`).
- The observer gets `&JobEvent`. One that keeps a batch has to copy it, 4096 records
  and their text. Not measured.

## A call that never returns

*Run:* `cargo test -p diogenes-job-host --test in_process an_open -- --nocapture`:
the archive is a FIFO nobody writes to, so `open(2)` blocks.

- `Stalled` arrives, naming `Open` and the path. A cancel is acknowledged
  (`Cancelling`) after 20 ms, which is how often the control thread looks for
  commands, and the job ends when `cancel_grace` (200 ms in the test, 3 s by default)
  is over, naming the thread and the call.
- The thread stays until the call returns. On a dead network mount that may be never.
  Not tried on one.

## Signatures

*Run:* the first bytes that `crates/diogenes-job-engine/src/sniff.rs` looks for,
followed by zeros, given to `file` 5.45.

- Recognised for what `sniff.rs` takes them for: zip (also empty, also spanned), 7z,
  rar, cab, xar, ar, cpio (`070701`, `070702`, `070707`), lha (`-lh5-` at 2), ISO 9660
  (`CD001` at 32769), gzip, bzip2, xz, zstd, lz4, lzip, compress.
- `ustar` at 257 was not: `file` also wants a tar header's checksum to be right. The
  signature itself is POSIX's (`pax`, "ustar Interchange Format").
- Cpio's old binary form (`c7 71`) was called text. It is two bytes, so `sniff.rs` goes
  by the file's name there.
- A tar from before `ustar` has no signature, nor has a raw `.lzma` stream: by name too.

## Windows

*Run:* the tests of `diogenes-job-engine` and `diogenes-job-host`, built for
`x86_64-pc-windows-gnullvm` with llvm-mingw 20261215 and run under Wine 11.0: all
pass, except the FIFO one, which is Unix's. Evidence about our code and Rust's `std`,
not about Windows. The engine also type-checks for `aarch64-apple-darwin`.
