# Extraction: what several threads gain, what a job remembers, and what gets stuck

As of 2026-12-26. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores (Xeon, 2.1 GHz)
and 16 GB, the pipeline of roadmap package M2.B writing into the destination of M2.C, at
`2ca6081`. All of it verified by experiment unless it says otherwise.

**What these numbers are not.** They are one virtual disk and one tmpfs. Other agents' builds ran all
the while (load average 3 to 12 on 4 cores), so differences of less than a fifth mean nothing. The
table in 0008 §4 has to be measured on more kinds of disk (roadmap package M7.E; 0008 Deferred 4).

## Two real zips

*Run* at `3530425` (M2.E's reading), with the test added after it: `DIOGENES_MEASURE_ARCHIVE=<zip>
TMPDIR=<disk> cargo test --release -p diogenes-job-engine --lib throughput_of_the_archive --
--ignored --nocapture`. Whole jobs, the median of three. Deflated, by Python's `zipfile`, from random
words: 100 000 files of 4 KiB in 100 folders (257 MB), and 4 files of 256 MiB (499 MB). The archives
lay on tmpfs.

| | small, to ext4 | small, to tmpfs | large, to tmpfs, by the lane | large, to tmpfs, no lane |
|---|---|---|---|---|
| fan-out, 1 worker | 5.28 s | 4.10 s | 3.24 s | 3.77 s |
| 2 workers | 4.42 s | 2.60 s | 3.02 s | 1.71 s |
| 4 workers | 4.66 s | 2.92 s | 2.98 s | 2.28 s |
| 8 workers | 2.76 s | 3.04 s | 3.58 s | 3.09 s |
| in order, 1 writer | 3.88 s | 4.59 s | 3.87 s | |
| in order, 4 writers | 4.51 s | 5.32 s | 4.04 s | |

- **Fan-out helps with small files, by a factor of 1.2 to 1.9**, and two workers have most of it. The
  other cores were busy with other things.
- **"One lane at a time per job" (0008 §4) costs nearly half**: large entries, two at once and without
  the lane, take 1.71 s against 3.02 s. The lane by itself gains a seventh over one thread that does
  both. On a disk that seeks one at a time is right.
- **Four writers behind one decoder are no faster than one.**

What follows was measured before a zip could be read, with the toy format, whose "decoding" is a
checksum of one byte at a time and cheaper than inflating.

## Throughput with the toy format

*Run:* `TMPDIR=<disk> cargo test --release -p diogenes-job-engine --lib throughput -- --ignored
--nocapture --test-threads=1`. Whole jobs, from opening the archive to the removal of the staging
directory. The median of three; page cache warm, nothing synced.

100 000 files of 4 KiB in 100 folders:

| | ext4 | tmpfs |
|---|---|---|
| fan-out, 1 worker | 4.06 s | 2.46 s |
| 2 workers | 4.31 s | 2.13 s |
| 4 workers | 4.65 s | 1.57 s |
| 8 workers | 4.69 s | 1.66 s |
| read in order, 1 writer | 4.89 s | 3.24 s |
| read in order, 4 writers | 6.29 s | 2.51 s |
| no engine: the same files made, filled, closed and renamed, 1 thread | 2.10 s | 0.80 s |
| no engine, 4 threads | 2.27 s | 0.73 s |

- **On ext4 fan-out does not help here at all.** On tmpfs four workers are 1.6 times as fast as one.
  The last two rows say why it is not more: the file system itself gains nothing from more threads.
  Making and renaming files is a queue in the kernel, and what several threads can share is the
  rest. With a decoder that has work to do the rest is larger (above). Two earlier runs with the tests' stand-in for the destination, which makes files by
  path, had four workers 1.2 to 1.3 times as fast as one on ext4.
- **What a plan takes on this machine** is 2 workers, because the disk does not say whether it seeks.
- **Writers behind one decoder** gained a fifth on tmpfs and lost on ext4. Handing a small entry to
  another thread costs about as much as making its file. `min(W, 4)` should be measured with a slow
  decoder, where the writers are there to keep it from waiting.

4 files of 256 MiB:

| | ext4 | tmpfs |
|---|---|---|
| the stream lane | 1.65 s | 1.94 s |
| no lane, 1 worker | 1.88 s | 2.30 s |
| no lane, 2 workers | 1.15 s | 1.15 s |
| no lane, 4 workers | 0.97 s | 0.58 s |

- **The lane is a seventh faster than one thread that does both.** Writing into the page cache takes
  too little time to gain more by doing it beside the decoding.
- **Several large entries at once are up to three times as fast as one after another.** 0008 §4 has
  "one lane at a time per job". On a disk that seeks that is right. On one that does not it leaves
  the other cores without work, and more so the slower the decoder is. What the lane gives is
  bounded memory and progress by the chunk, and a worker of the fan-out has both as well.

## Memory

*Run:* `cargo test --release -p diogenes-job-engine --lib memory_with -- --ignored --nocapture`,
which reads `VmHWM`. An archive of 1 000 000 empty files with names of 14:

| | peak |
|---|---|
| `Test` | 299 MB |
| `Extract`, every file by itself | 401 MB, 112 of them there before |

Most of it is the toy backend's own index and its checksums, which are two allocations for each
entry. What the engine keeps of a file is its `EntryRef`, 96 bytes, and two hashes of its name (the
claim and the name given, 16 to 40 bytes each in their tables). To be measured again with `rust-zip`.

Whatever an archive says its entries' sizes are, nothing is allocated by it. A lane that is stuck
holds `chunk × depth` and reads no further:
`a_destination_that_stops_taking_bytes_stops_the_reading_too` counts it.

## Calls that never return

*Linux, verified* (`pipeline/extract/tests/stopping.rs`): opening a FIFO that nobody reads, and
writing to one that is full. `Stalled` names the call and the path; after a cancel the job ends when
`cancel_grace` is over and names the one thread that is stuck and none of those that wait for it;
the process then exits with status 0 although that thread never comes back
(`the_process_can_exit_with_a_thread_that_is_stuck` runs itself again to see it). On macOS the same tests run
on the hosted runner, if there is one.

*Windows, from the documentation unless it says that it was run*: the likenesses of a full FIFO are a write to a named pipe
whose buffer is full, which "will block until the data is read"
(<https://learn.microsoft.com/en-us/windows/win32/devnotes/nt-create-named-pipe-file>), and any call
on a network path whose server has gone.

- Every call the engine marks is covered by what the ladder is made of, whatever it waits for: rung 3
  does not need the system's help. That much is the same code as on Linux.
- Rung 2, `CancelSynchronousIo`, **works on the hosted runner** (`windows-latest`, 2026-12-26, run
  51887154817): a job that writes into an anonymous pipe that is full gets its thread back at half the
  grace period, abandons nothing and leaves nothing
  (`a_write_that_is_stuck_is_interrupted_or_given_up_on`). On a network path it has not been tried. "There
  is no guarantee that underlying drivers correctly support cancellation"; SMB 3 does
  (<https://learn.microsoft.com/en-us/windows/win32/fileio/canceling-pending-i-o-operations>,
  <https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelsynchronousio>).
- **It may not reach a rename.** The same page lists `MoveFileEx` and `ReplaceFile` among the functions
  that cannot be cancelled. An archive is replaced with the second. A file is committed with
  `NtSetInformationFile` (0008 A64), of which the page says nothing. So a commit that is stuck on a dead
  share may be given up on at rung 3 only, and its thread stays until the call returns or the process ends.
- To falsify any of this: a share on a machine that is unplugged while a job writes to it (0008
  Deferred 2).

## A close that fails

On Unix `close` can report an error of an earlier write, which on NFS is where a full disk or an
exceeded quota can show (<https://man7.org/linux/man-pages/man2/close.2.html>, "Dealing with error
returns from close()"). Rust's `File` drops such an error when it is dropped. The engine closes with
`rustix::io::try_close` and fails the entry. Not tried on NFS.
