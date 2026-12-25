# The store's collections at a million entries

As of 2026-12-25. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores and 15 GiB,
`diogenes-store` as roadmap package M1.G left it. All of it verified by experiment; other
builds ran at the time, so times are upper bounds. No toolkit is in any number.

## What `update` costs

*Run:* `cargo test -p diogenes-store --test scale -- --nocapture`, and the same with
`--release`. 10⁶ entries listed in batches of 4096, the selection changed while they
arrive, select all, six orders over a selection of 500 000 rows, an edit during a sort,
every action invoked and answered. 319 `update`s, the store timing each.

| | slowest `update` | which |
|---|---|---|
| release, 3 runs | 0.24, 0.28, 0.28 ms | `SelectionEdited` |
| debug, 3 runs | 0.34, 0.34, 0.56 ms | `SelectionEdited` |

Runs while the machine was busier gave up to 0.56 ms in release and 0.72 ms in debug.

- **The budget of 2 ms holds in a debug build too**, so `[profile.test]` stays as it is
  (0013 Deferred 5).
- **The slow one is an edit of a scattered selection**: 500 000 rows in 1000 ranges are
  some 270 000 ranges after a sort (0003 "What was checked"), and an edit copies them,
  because the publication holds the same ones. With a `Vec<Range<_>>`, whose elements are
  not `Copy`, that took 1.1 ms in release and 2.8–3.5 ms in debug. As one `memcpy` it is
  the figure above.
- On the hosted CI runner the same test passes, in 20.7 s; its times are not printed.
- The test takes about 20 s in debug, nearly all of it making and sorting entries.

## What an entry costs

*Run:* the same; the report counts the capacity of every column.

| | bytes for each entry |
|---|---|
| the table (names of 43 letters) | 112 |
| – its name | 43, and 4 for where it ends |
| – its address for jobs: ordinal, name hash, size, CRC-32, data offset | 32 |
| – parent, kind and which facts are known | 5 |
| – a timestamp column | 12 |
| – a ratio column | 16 |
| a snapshot: order, places, folders, two prefix sums | 28 |
| the order by name that the worker keeps | 4 |

An `EntryRecord` is 720 bytes and its allocations. The size column is the size in the
address, and the name column the name, so neither is there twice. The two prefix sums are
12 of the 28 bytes (0003 Deferred 6).

## From a file to rows

*Run:* a test in a clean clone that is **not in the repository**, because no crate below
`archiver-core` may name both the store and a job host (`xtask layout --check`); M1.J's
tests can take its place. `InProcessJobHost` with `rust-zip`, `StoreInbox::observer`,
`DerivationWorkers`, and a loop that runs a turn for every wake. The zip of
`listing-job-scale.md`: 10⁶ empty files, 1000 to a folder. Release build.

| | in the archive's order | names shuffled |
|---|---|---|
| first rows shown | 0.18 s | 0.19 s |
| the job has ended | 0.95 s | 1.0 s |
| all rows shown | about 1 s | about 2 s |
| transitions | 4 | 4 |
| peak memory of the process, first listing | 235 MiB | 250 MiB |
| the same after three sorts with everything selected | 238 MiB | 262 MiB |
| a sort, all selected, until it is shown | 34–82 ms | 90–190 ms |

- Side by side and in folders differ little. In folders and shuffled, a transition has a
  splice for **every one of the 1000 folders**: an adapter must expect that many.
- The sizes in this zip are all 0 and the times all the same, so sorting by those is
  cheaper here than in life.
- A second listing in the same process peaked 30–130 MiB higher, and a fourth no higher
  than the third. Taken for the allocator keeping what threads freed; not looked into.
- The zips of `tests/corpus/` went the same way: 22 are shown and sealed and 12 refused,
  each with the names that `expected/rust-zip.txt` has.

## Not measured, and what could spoil it

- **A UI thread that stands still during a listing.** Batches wait in the store's inbox,
  which has no bound, at about 3 MB each and up to 250 in a second. A nested event loop
  that runs no turns would show it.
- Anything on Windows or macOS.
- Names in other than ASCII letters, whose sort keys take longer to make.

## One update over budget, on the hosted runner only

As of 2026-12-25. `archiver-core`'s scale session failed in CI in nearly every run from commit
11566a9 on, always in the same `update`: `Intent::PromptAnswered`, 3–5 ms in `perform` (`open`), where
this sandbox takes 0.07 ms. By experiment on `ubuntu-latest` (glibc 2.43, run 51818066490; two plain
runs of each of four commits, one run with each setting, listing updates over 0.2 ms):

| Setting | That update over 0.2 ms, at e063eda, 3c419a7, 735287b, 11566a9 |
|---|---|
| none | 0 of 2, 0 of 2, 2 of 2, 1 of 2 |
| `glibc.malloc.mxfast=0` | no, no, yes, no |
| `glibc.malloc.tcache_count=0` | no, no, no, no |
| `MALLOC_TRIM_THRESHOLD_=8000000000` | no, no, no, no (but something else was over 0.2 ms, not looked into) |

It began with 735287b, which adds two fields to a document's state and does nothing in that update but
set one of them. **What I take it for, not shown:** the allocator, handing back to the kernel (or
putting together) what the session freed on this thread before; which update pays for it depends on
the sizes of unrelated things. The session derives on the UI thread, which the app does not.
