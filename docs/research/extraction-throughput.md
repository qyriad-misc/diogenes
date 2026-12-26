# Extraction: what several threads gain, what a job remembers, and what gets stuck

As of 2026-12-26. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores (Xeon, 2.1 GHz)
and 16 GB, the pipeline of roadmap package M2.B at `675d1c4`. All of it verified by experiment
unless it says otherwise.

**What these numbers are not.** No real archive was extracted and no real destination written:
`rust-zip` could not read contents yet (M2.E), and what makes files was M2.C's to write. The
archives are the toy format's, whose "decoding" is a checksum of one byte at a time, which is
cheaper than inflating; the destination is the tests' double, which makes files by path. Other
agents' builds ran all the while (load average 3 to 7 on 4 cores), so differences of less than
a fifth mean nothing. The table in 0008 §4 is not refuted or confirmed by this. It has to be
measured again with both real ends (roadmap package M7.E).

## Throughput

*Run:* `TMPDIR=<disk> cargo test --release -p diogenes-job-engine --lib throughput -- --ignored
--nocapture --test-threads=1`. Whole jobs, from opening the archive to the removal of the staging
directory. The median of three; page cache warm, nothing synced.

100 000 files of 4 KiB in 100 folders:

| | ext4 | tmpfs |
|---|---|---|
| fan-out, 1 worker | 3.65 s | 2.20 s |
| 2 workers | 3.04 s | 1.65 s |
| 4 workers (what the plan takes on a local disk here) | 2.75 s | 1.68 s |
| 8 workers | 2.31 s | 1.34 s |
| read in order, 1 writer | 5.03 s | 2.74 s |
| read in order, 4 writers | 4.30 s | 3.25 s |
| no engine: the same files made, filled, closed and renamed, 1 thread | 1.60 s | 0.74 s |
| no engine, 4 threads | 1.74 s | 0.72 s |

- **Fan-out helps little here**: 1.3 times as fast with four workers as with one, and not more
  because the file system itself gains nothing from more threads. That is what the last two rows
  say: making, filling and renaming files is a queue in the kernel. What is gained is the part of
  the work that is not that. With a real decoder that part is larger.
- **8 workers were no worse than 4** on 4 cores. An earlier run, in which the tests' double held a
  lock over each rename, had them half as slow again; that was the double.
- **Writers behind one decoder gain little or lose.** Handing a small entry to another thread costs
  about as much as making its file. Whether `min(W, 4)` is right for a solid archive should be
  measured with a decoder that is slow, where the writers are there to keep it from waiting.

4 files of 256 MiB:

| | ext4 | tmpfs |
|---|---|---|
| the stream lane | 1.60 s | 2.12 s |
| no lane, 1 worker | 1.75 s | 2.08 s |
| no lane, 2 workers | 1.62 s | 1.49 s |
| no lane, 4 workers | 1.27 s | 1.42 s |

- **The lane is hardly faster than one thread that does both**: by a tenth on ext4, in this run and
  in an earlier one while less else ran (1.67 s against 1.78 s), and not at all on tmpfs. Writing into the page cache takes too little time to be
  worth doing beside the decoding.
- **Several large entries at once are faster than one after another**: in that quieter run on ext4,
  0.53 s with four workers against 1.67 s through the lane; in the table, 1.27 s against 1.60 s, the
  other cores being busy with other things. 0008 §4 has "one lane at a time per
  job". On a disk that seeks that is right. On one that does not it leaves the other cores without
  work, and more so the slower the decoder is. What the lane does give is memory that is bounded
  and progress by the chunk, and a worker of the fan-out has both as well.

## Memory

*Run:* `cargo test --release -p diogenes-job-engine --lib memory_with -- --ignored --nocapture`,
which reads `VmHWM`. An archive of 1 000 000 empty files with names of 14:

| | peak |
|---|---|
| `Test` | 400 MB |
| `Extract`, every file by itself | 523 MB, 122 of them there before |

Most of it is the toy backend's own index and its checksums, which are two allocations for each
entry. What the engine keeps of a file is its `EntryRef`, 96 bytes, and two hashes of its name (the
claim and the name given, 16 to 40 bytes each in their tables). When this was measured the list was
also copied once, which it is not any more. To be measured again with `rust-zip`.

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

*Windows, from the documentation, not run*: the likenesses of a full FIFO are a write to a named pipe
whose buffer is full, which "will block until the data is read"
(<https://learn.microsoft.com/en-us/windows/win32/devnotes/nt-create-named-pipe-file>), and any call
on a network path whose server has gone.

- Every call the engine marks is covered by what the ladder is made of, whatever it waits for: rung 3
  does not need the system's help. That much is the same code as on Linux.
- Rung 2, `CancelSynchronousIo`, is type-checked for `x86_64-pc-windows-msvc` and has never run. "There
  is no guarantee that underlying drivers correctly support cancellation"; SMB 3 does
  (<https://learn.microsoft.com/en-us/windows/win32/fileio/canceling-pending-i-o-operations>,
  <https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelsynchronousio>).
- **It does not reach a rename.** The same page lists `MoveFileEx` and `ReplaceFile` among the functions
  that cannot be cancelled. So a commit that is stuck on a dead share is given up on at rung 3, and its
  thread stays until the call returns or the process ends.
- To falsify any of this: a share on a machine that is unplugged while a job writes to it (0008
  Deferred 2).

## A close that fails

On Unix `close` can report an error of an earlier write, which on NFS is where a full disk or an
exceeded quota can show (<https://man7.org/linux/man-pages/man2/close.2.html>, "Dealing with error
returns from close()"). Rust's `File` drops such an error when it is dropped. The engine closes with
`rustix::io::try_close` and fails the entry. Not tried on NFS.
