# macOS spikes for decision 0006

Throwaway experiments, not product code. Decision 0006
(`docs/decisions/0006-macos-frontend.md`) rules how the macOS frontend is to
be built and lists three things nobody had run on a Mac: S1, S2 and S3. These
are those runs. What they found is in `docs/research/macos-spikes.md`.

This directory is its own Cargo workspace on purpose, so that nothing here is
ever picked up by the product workspace.

## What each spike asks

| Spike | Question | Crate | Driver |
|---|---|---|---|
| S1 | Is an `NSDocument` subclass that is never dirty and never does I/O, declared in Rust with `objc2`, a usable file-identity shell? Open Recent without a nib, title bar and proxy icon, what AppKit does when a worker replaces the file by rename, a cancelled open, which thread each override runs on, close order, restoration, a cross-volume move. | `s1-document` | `scripts/s1.sh`, then `s1-panels.sh` and `s1-move-panel.sh` for what it left open |
| S2 | Can Cocoa Scripting be driven from classes declared with `define_class!` plus an sdef? `name of front document`, a `whose` query over entries, custom verbs (one of which suspends until a job ends), errors; and what Automation consent does to `osascript` on a machine nobody is sitting at. | `s2-scripting` | `scripts/s2.sh` |
| S3 | Is an App Intents action discoverable when it lives in a Swift static library, built outside Xcode's build system, linked into a Rust executable? Everything short of looking at Shortcuts by eye. | `s3-intents` (+ `s3-intents/swift/`), and `s3-control`, an ordinary Xcode app to compare with | `scripts/build-s3.sh`, `scripts/s3.sh` |

`spike-support` is what the three apps share: a log that names the thread of
every line, a table of which override ran on which thread, and a main-thread
pump that reads commands from a file and reports when the main thread stalls.
The spikes are driven through that command file instead of through Apple
events or the Accessibility API wherever possible, because whether those are
permitted on the test machine is itself one of the questions.

## Running them

### On the hosted runner (how the recorded runs were made)

`.github/workflows/spike-macos.yml` is manual. From a machine with `gh`:

```sh
gh api -X POST repos/qyriad-misc/diogenes/actions/workflows/spike-macos.yml/dispatches \
    -f ref=main -f 'inputs[spike]=all'        # or any of: s1 panels move s2 s3
```

The run uploads one artifact, `spike-macos-evidence`: screenshots,
accessibility dumps, the apps' logs, the probe transcripts, and the built
bundles (`bundles.tgz`).

### On a Mac

Needs Rust (through `rustup`; the repository's `rust-toolchain.toml` picks the
version) and full Xcode. S3 needs Xcode itself, not just the Command Line
Tools, because `appintentsmetadataprocessor` ships only with Xcode.

```sh
cd spikes/macos
scripts/build.sh            # or: scripts/build.sh s3
open build/DiogenesSpikeS3.app
```

The bundles land in `build/`, evidence in `out/`.

`scripts/s1.sh` and `scripts/s3.sh` drive the apps through System Events and
take screenshots; on a personal Mac the terminal you run them from will be
asked for Accessibility, Automation and screen recording consent, and they
create and delete files under `~/diogenes-spike-fixtures` and
`~/Downloads/diogenes-spike-downloaded.zip`. Looking at the apps by hand is
usually the better use of a real Mac: see "For the owner" in
`docs/research/macos-spikes.md`.

`scripts/s2.sh` edits the TCC database when consent for Apple events is
missing. That only works with System Integrity Protection off (hosted
runners), and is not something to do to a Mac you use: run it there with
`S2_GRANT=never` and answer the consent prompt yourself.

## Type-checking without a Mac

```sh
rustup target add aarch64-apple-darwin
cargo check --target aarch64-apple-darwin
```

This checks all the `objc2` code on Linux with no SDK and no linker. It does
not check the Swift, and it does not check that an override's signature
matches AppKit's: `objc2` checks that when the class is registered, in debug
builds, which is why the bundles are debug builds.

## Layout

```
Cargo.toml             the spike workspace
spike-support/         log, override table, command pump
s1-document/           S1: NSDocument shell
s2-scripting/          S2: Cocoa Scripting classes and command
s3-intents/            S3: Rust executable with the C entry point …
s3-intents/swift/      … and the Swift that calls it (a generic runtime, the intent declarations, a C header)
bundle/                Info.plist for each app, and the sdef for S2
scripts/               build, drive, collect
```
