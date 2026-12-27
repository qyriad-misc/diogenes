# The end of a job without an archive in it (M4.K; 0052)

2026-12-27. Qt 6.12.1, KDE Frameworks 6.33.0, debug builds. Every picture named here was opened and looked at.

## What was built

- `JobEnd`, `JobOutcome` and a `JobCommitReport` of four numbers are in `diogenes-job-model`. What an archive's job learnt stands beside the end in an `ArchiveJobReport`, in one message, up to the store's notice.
- The last line of `diogenes-job --events json-lines` has `Finished.outcome` and `Finished.archive`, with `own_headers`, its end, and the typed `error`.
- `cargo xtask layout --check` holds the KDE gallery to `JobEvent` and `JobObserver` of `diogenes-job-proto`.
- A kind of document states its `contents`; KDE's plan says from that where a file whose name is taken comes from. What the KDE realiser prints begins with the app's `component`.

What was filled in or found is in 0052 "Amendments".

## The gallery, looked at

In `verify` (`xtask/src/verify/kde_gallery.rs`), under `tools/headless-run --desktop kde`.

| What | Seen | Capture `kde-gallery-…` |
|---|---|---|
| "Lend to Nobody", which ends as `Failed` | KDE's error box over the window: "“north shore.csv”: Nobody wants to borrow a shell." and below it "Ask somebody who collects them." | `job-failed.png` |
| "Lend at High Tide", which ends as `WorkerDied` | the same box: "“north shore.csv”: The borrower was carried off by the tide, with the photographs." and "Lend again when the water is low." | `job-worker-died.png` |
| a name is taken | the source is "/var/tmp/diogenes…/periwinkle 2.jpg", in the accessibility tree whole, below `north shore.csv`. Nothing says "archive". **The size of the incoming file is gone,** which `../m3/kde-gallery-job-asks-name.png` still has, and KDE says "The files are different" (0052 amendment 7) | `job-asks-name.png` |

## No word has changed

The 65 failures that `crates/diogenes-job-proto/tests/failure.rs` makes were printed before and after, as a person reads them and as the log has them: the same bytes.

`cargo xtask verify kde` and `cargo xtask verify gnome`, whole, at `76fe89e`: 229 and 211 comparisons pass, and none differs or was left unchecked. For that KDE's list of known lines has the three things that the gallery prints now; without them `verify kde` was red from `c209887` on.
