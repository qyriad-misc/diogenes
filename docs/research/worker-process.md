# The worker process: what it costs, how it dies, and who owns what it leaves

As of 2026-12-26. rustc 1.97.0, postcard 1.2.0. Measured on Linux 6.18 in a virtual machine with 4 cores,
while other builds ran (load average 5 to 8), so times are upper bounds. "Hosted runners" are GitHub's
`windows-latest` (Windows Server 2025) and `macos-latest` (macOS 26, arm64), run 51878854240.

## What starting a job costs the UI thread

*Run:* `cargo test --release -p diogenes-job-host --test scheduling starting -- --nocapture`: a thousand
extractions, one after the other, on one thread.

| | |
|---|---|
| all thousand | 1.7–7.0 ms |
| the middle one | 1.7–2.3 µs |
| the slowest | 0.07–2.8 ms (the scheduler's thread is started with the first; the machine was busy) |

One start is a few allocations and a send into a channel. Before this, `InProcessJobHost` started a thread for each
job there: 42–122 µs for a first one (`listing-job-scale.md`), and with a thousand of them a thousand threads at once.

## A million entries through a pipe

*Run:* `cargo test --release -p diogenes-job-host --test scale -- --ignored --nocapture`, `TMPDIR` on a tmpfs. Six listings
each, one host.

| | in the app | in a worker |
|---|---|---|
| the job has ended | 0.94–1.1 s | 1.1–1.5 s |
| first batch at the observer | 183–298 ms | 189–208 ms |
| peak memory of the *app* | 49 MiB, 87 once | 16 MiB more than before |

- A batch of 4096 records is 440 kB as `postcard`. Encoding takes 0.5 ms and decoding 1.6 ms, on two processes' threads.
- A process is not felt in the time to the first batch. 0008 measured 1.6 ms for spawn, exit and wait.
- 700 000 scattered `EntryRef`s are more than 16 MiB, and arrive (`a_selection_that_fills_more_than_a_frame_arrives`).

## Process groups and job objects

- **Linux, macOS (hosted runner), Windows (hosted runner):** a program that the worker started ends when the worker crashes, when it
  is killed because it did not stop, and when the *app* is killed. Verified by experiment: the program holds a file lock, and the
  test waits until the lock is free (`tests/worker_process.rs`, `tests/host_death.rs`). The worker there is a test's, with the real
  one's own code for holding its children together (`crates/diogenes-job/src/children.rs`).
- On Unix a group's number stays its own as long as its leader has not been waited for. So the host asks whether the worker has ended with
  `waitid(…, WNOWAIT)`, ends the group, and only then reaps the leader.
- On Windows the worker puts *itself* into a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. "By default any child processes it creates […] are
  also associated with the job", and "closing the last job object handle terminates all associated processes"
  (<https://learn.microsoft.com/windows/win32/procthread/job-objects>). The handle closes with the worker, by whatever death.
  A process that closes that handle *itself* ends there and then, with exit code 0: a refused worker reported success on the hosted runner
  (run 51885585070), and one that panicked would have. So the handle is given up and left to the system.
- A child of the worker inherits its standard streams. One that lived on with the worker's standard output would keep the host waiting for the end of
  the events; one that read standard input would take the host's commands. So the worker moves both away first.

## File locks as proof of life

- `std::fs::File::lock_shared` and `try_lock` are `flock` on Linux and macOS and `LockFileEx` on Windows. A lock goes with the process that has it.
  Two shared locks of two processes and one attempt at an exclusive one behave as the journal needs on all three systems (same tests, hosted runners).
- **Windows:** a shared lock "denies all processes write access to the specified region of the file, including the process that first locks the region"
  (<https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-lockfileex>). So a journal is written first and locked then, under another name until both
  are done. And after a process has died, "the time it takes for the operating system to unlock these locks depends upon available system resources":
  a sweep in that moment finds the journal in use, and leaves it to the next launch.
- *Not checked:* a home on NFS or SMB. By Linux's `flock(2)`, NFS clients emulate it with byte-range locks on the whole file, for which an exclusive lock needs
  the file open for writing; it is.

## Where state is kept

- `$XDG_STATE_HOME`, else `~/.local/state`, is for "state data that should persist between (application) restarts", and a relative path there is to be ignored
  (XDG Base Directory Specification 0.8, <https://specifications.freedesktop.org/basedir/latest/>).
- Flatpak sets it since 1.13.1 (<https://lists.freedesktop.org/archives/flatpak/2022-March/002228.html>). An older one does not, and what is written to
  `~/.local/state` in its sandbox is gone afterwards, journals too. *Not tried.*
- macOS sets `APP_SANDBOX_CONTAINER_ID` in a sandboxed app. No documentation of it was found; a helper may lack it
  (<https://developer.apple.com/forums/thread/799357>). A build for the sandbox should set `JobHostConfig::isolation` itself. *Not tried.*

## On the staged apps

*Run:* `cargo xtask verify gnome` and `kde` in the Nix shell, then each app once more under `tools/headless-run` with a script in the place of the staged worker
that notes who called it and becomes the worker.

- The GNOME app started `bin/../libexec/diogenes-job`, the KDE one `bin/../lib/libexec/diogenes-job`, and each listed `plain.zip`.
- The KDE app was given a journal of a job that nobody owns. It removed the staging that the journal named, and the journal, and said so on standard error.

## The same job under both hosts

*Run:* `cargo test -p diogenes-job-host --test equivalence`, on Linux, under Wine 11.0 and on the hosted runners (run 51897108012): each archive of both corpora listed, tested and
extracted whole and in part, and the odd cases, 0.3 to 1.3 minutes in all. No difference was found but those of 0008, amendment 73. Twenty more runs on Linux, four at a time,
found two that a test has to know of:

- A job that is started right after another has ended may be told that it is queued, if that one had the last place: its end is told a moment before the place is free.
- A job that was paused before it began says `BackendAttempting` or not before it stops. The engine starts its thread and looks for commands afterwards.

An app that is killed takes a job in its own process with it. Half a file and the journal stay, and the next start of an app removes both (`tests/host_death.rs`, same runs).

**Under Wine.** The tests ask Cargo for the worker, and there is no Cargo for Windows here. A stand-in for it, named by `CARGO`, that prints
`{"executable": "Z:\\…"}` for a worker that was built before does. `WINEPATH` has to name llvm-mingw's `x86_64-w64-mingw32/bin`, for `libunwind.dll`, and `LC_ALL` a UTF-8 locale, or no folder with an `ä` in its name can be made.

## What the worker loads

*Run:* the test `the_worker_loads_no_gui_library` of `xtask`, which prints it (`observed:`).

| | |
|---|---|
| Linux (Debian's kin) | `libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, the loader |
| Windows Server 2025 runner, `msvc` (run 51899245913) | `kernel32`, `ntdll`, `advapi32`, `bcryptprimitives`, `vcruntime140`, API sets for synchronisation and the C runtime |
| macOS 26 runner (same run) | `libSystem.B`, `libiconv.2`, `CoreFoundation`, `IOKit` |
| Windows, cross-built for `gnullvm` | `kernel32`, `ntdll`, `advapi32`, `bcryptprimitives`, API sets for synchronisation and the C runtime, `libunwind.dll` |

None is a GUI library. A worker with `gtk4` linked in for the purpose was refused with `libgtk-4.so.1`, `libX11.so.6` (through GTK), `libxcb.so.1` and `libwayland-client.so.0`; one for Windows that calls
`GetForegroundWindow`, with `user32.dll`.

## Not checked

A worker on a real dead mount, or one that no signal ends. Windows 11 with a virus scanner. macOS notarised or sandboxed. A document portal.
