# Workspace tooling: Cargo, clippy and CI facts the skeleton rests on

As of 2026-12-25. Checked with cargo 1.97.0 (c980f4866 2026-06-30) and clippy
0.1.97 (2d8144b788 2026-07-07), the toolchain `rust-toolchain.toml` pins, on
the Linux sandbox outside the Nix dev shell (no GTK, no Qt installed).
Written by roadmap package M0.1 (the workspace skeleton). Every entry is
"verified by experiment" unless it says otherwise, and says what was run so
that it can be run again.

## Clippy's deny-lists

1. **Clippy reads one `clippy.toml`: the nearest at or above the crate. Files
   are not merged.** `crates/diogenes-store/clippy.toml` therefore *replaces*
   the root `clippy.toml` for the store and for nothing else.
   *Run:* a function calling `std::env::var`, `std::fs::read_to_string`,
   `Instant::now`, `thread::sleep`, `Path::exists` and `HashMap::keys` was
   appended to `diogenes-ui-model` (pure), `diogenes-store` and
   `diogenes-job-engine`, then `cargo clippy -p <crate>`. The pure crate
   reported all but `thread::sleep` (root list); the store reported
   `read_to_string`, `sleep` and `Path::exists` only (its own list; nothing
   from the root list); the engine crate reported nothing.

2. **A lint level in a crate-root attribute overrides `[workspace.lints]`.**
   `[lints]` in a manifest is all-or-nothing: `workspace = true` or a table of
   its own, never both. So "this lint for these crates only" is spelled as
   `allow` in `[workspace.lints.clippy]` plus `#![deny(…)]` at the crate root
   of each crate it applies to. That is how the purity list (0001 D1.4) and
   the store's list (0003 D2.6) apply to the crates they name while every
   crate still inherits the workspace's lints. The attribute covers the
   library target only: a crate's `tests/` and `examples/` are separate
   crates and are not held to the list.
   *Run:* as in 1; the engine crate, which has no attribute, stayed silent
   under the same root `clippy.toml`.

   **The same pair confines a list to one module of a crate** (0011 D8.5).
   `apps/archiver/core/clippy.toml` is a copy of the store's list, and only
   `src/application.rs` begins `#![deny(clippy::disallowed_methods,
   clippy::disallowed_types)]`.
   *Run:* `std::thread::sleep` and `std::fs::read` appended to
   `application.rs`, and `std::thread::sleep` to a function in the crate's
   `lib.rs`; `cargo clippy -p archiver-core` reported the two in
   `application.rs` with the store's reasons and nothing in `lib.rs`.
   A crate has one `clippy.toml`, so the copy is the only way to give the
   app's module the store's list; `cargo xtask layout --check` compares the
   two files byte for byte.

3. **`disallowed-methods` and `disallowed-types` take paths to items, not to
   modules.** "No `std::fs`" has to be spelled item by item, and an item std
   gains later is not banned until it is listed. Source: the lint's
   configuration documentation,
   <https://doc.rust-lang.org/clippy/lint_configuration.html#disallowed-methods>.

4. **Clippy checks that each listed path exists.** A mistyped path is a
   warning (`… does not refer to a reachable function`, pointing into
   `clippy.toml`), so under `-D warnings` a stale list fails CI instead of
   silently banning nothing.
   *Run:* `std::env::var` in the root `clippy.toml` changed to
   `std::env::no_such_function`; `cargo clippy -p diogenes-ui-hints`.

5. **`for … in &map` over a `HashMap` is not a call `disallowed-methods` can
   name**, so banning `HashMap::iter` alone leaves the commonest spelling
   open. `clippy::iter_over_hash_type` (a `restriction` lint, off by default)
   catches the loop and needs no list.
   *Run:* as in 1; the loop was reported as "iteration over unordered
   hash-based type", the `.keys()` call by the list.
   Neither sees `map.into_iter()`, `vec.extend(map)` or a `collect()` from a
   hash container (not run; from reading both lints' documentation). That
   is left to the source scan of `xtask plan --check`.

   **`disallowed-macros` bans `env!` under the path `std::env`** (and
   `option_env!` as `std::option_env`), with `clippy::disallowed_macros`.
   *Run:* `env!("CARGO_PKG_NAME")` appended to `diogenes-plan`;
   `cargo clippy -p diogenes-plan` reported "use of a disallowed macro
   `std::env`". Constants (`std::env::consts::OS`) cannot be listed by any
   of the three lints.

6. **A re-exported type is matched whichever path names it.** `Duration` is
   listed as `std::time::Duration` and its declaration is in `core`; uses
   written `std::time::Duration` were reported. Not checked: a use written
   `core::time::Duration`.

## Cargo

7. **`cargo metadata --no-deps` is enough for dependency rules about our own
   crates, and needs neither the network nor a lock file.** Each package
   lists its declared dependencies with `kind` (`null`, `"build"`, `"dev"`),
   `target` (the predicate of a `[target.'…'.dependencies]` table, as
   written) and `optional`. `workspace_default_members` is in the output.
   **It does not expose `[lints]`**; `cargo xtask layout --check` reads each
   manifest with the `toml` crate for that one fact.
   *Run:* `cargo metadata --no-deps --format-version 1` at the repository
   root, read by `xtask/src/layout/graph.rs`.

8. **A project under the workspace root that is not a member must be in
   `exclude`, or have a `[workspace]` of its own.** `tools/smoke/gnome` and
   `tools/smoke/kde` have neither; without `exclude = ["tools", …]` Cargo,
   run inside them, refuses ("current package believes it's in a workspace
   when it's not"; source: <https://doc.rust-lang.org/cargo/reference/workspaces.html#the-exclude-field>).
   *Run:* with the exclusion in place, `cargo metadata --no-deps` inside
   `tools/smoke/gnome` answers for that package alone. The refusal without
   it was not reproduced here; it is the documented behaviour.

9. **An empty `cdylib`, and a library that is entirely
   `#![cfg(target_os = "…")]`-ed out, both build on the wrong OS.**
   *Run:* `cargo check --workspace --all-targets` and
   `cargo clippy --workspace --all-targets -- -D warnings` on Linux with the
   macOS and Windows crates in the workspace: clean.

10. **A product binary's wrong-OS behaviour can be tested from its own
    crate** with `env!("CARGO_BIN_EXE_<name>")` in `tests/`. Product binaries
    are not default members (0009 D4.6), so a bare `cargo test` does not run
    these; CI runs `cargo test -p archiver-macos` and `-p archiver-windows`,
    one invocation each (0009 D7.2).

11. **`rustup toolchain install <channel>` does not read the profile or the
    components of `rust-toolchain.toml`**: naming a toolchain installs that
    toolchain with the profile given on the command line. CI therefore reads
    the channel from the file and passes `--profile minimal --component
    clippy` itself. Source: `rustup toolchain install --help`; not separately
    verified beyond CI being green with it.

## What a bare host can and cannot check

12. **Today the whole workspace builds on a bare Linux host**, because no
    crate links a system library yet. That stops being true the moment
    `diogenes-realise-gnome` depends on `gtk4` or the KDE binding compiles
    its Qt units: both are `target_os = "linux"`, so a bare *Linux* host is
    the one host on which 0009 D4.5's "whole-workspace check is clean on any
    host" cannot hold without the SDK. The default members stay green
    regardless (0009 D4.6); CI's whole-workspace clippy step will need an
    `--exclude` per Linux toolkit crate at that point, and says so in a
    comment.

## GitHub Actions

13. **Results are read through REST from the sandbox**, as
    `docs/research/hosted-runners.md` ("Reading results from the sandbox")
    describes; `gh run view` does not work here.
    `gh api 'repos/qyriad-misc/diogenes/actions/runs?per_page=5'` lists runs;
    `…/actions/runs/<id>/jobs` gives each step's conclusion;
    `…/actions/jobs/<job-id>/logs` gives the log as text.

14. **`ci.yml` uses a YAML anchor** to state once the list of paths that
    cannot affect the product workspace, for both `push` and `pull_request`.
    GitHub's workflow parser accepts anchors.
    *Run:* the push of the commit that added `ci.yml` started run
    51763504683, which parsed and passed. Merge keys (`<<:`) are said not to
    be accepted (GitHub's changelog of 2025-09-18); not verified here.

15. **The bare-host job took about a minute** at the start (now: item 25), from a cold cache (run
    51763504683: started 09:31:57Z, finished 09:33:02Z on 2026-12-25, of
    which `cargo test` compiled for 22 s).

## Working in the shared tree

16. **`git pull --rebase origin main` refuses when another agent has
    uncommitted changes in the tree**, which with several agents in one
    working tree is most of the time ("Please commit or stash them").
    CLAUDE.md now rules `git fetch origin && git rebase --autostash
    origin/main` for a rejected push.
    *Run:* 2026-12-25, with `spikes/windows/` modified by another agent: the
    plain pull refused; later, after a rejected push, the fetch and
    `rebase --autostash` rebased two commits, the push went through, and
    `git stash list` was empty afterwards.

17. **Uncommitted work may be absent for a moment while someone else
    rebases with `--autostash`.** Not verified, a hypothesis for one
    observation: once, `cargo run --locked -p archiver-windows` exited 101
    directly after the same command for `archiver-macos` had passed; six
    repetitions all passed. At that moment `Cargo.lock` held an uncommitted
    change, and `--locked` fails if the lock file on disk does not match
    the manifests. If another agent's autostash had put the old lock file
    back for an instant, this is what it would look like. Either way:
    commit before running anything long, and treat a one-off failure of a
    `--locked` command in this tree as worth one retry before believing it.

18. **`DOCS_RS=1` checks the GTK crates without GTK** (2026-12-25, `gtk4` 0.11.5, `glib` 0.22.11,
    `libadwaita` 0.9.2). It answers item 12: no `--exclude` is needed. Every `-sys` crate of
    gtk-rs returns from its build script at once if that variable is set
    ("prevent linking libraries to avoid documentation failure"), and the Rust bindings are
    checked in. So the bare-host command for the whole workspace is now

    ```sh
    DOCS_RS=1 DIOGENES_KDE_DECLARATIONS_ONLY=1 cargo clippy --workspace --all-targets -- -D warnings
    ```

    Without it the failure names `glib-2.0.pc`. Tests, examples and programs that use GTK do not
    link this way: they need the dev shell.
    *Run:* that command on the sandbox outside the dev shell, whose own GLib is 2.80: clean.
    Then, with the same target directory, a build inside the shell: it linked, and
    ran. The shell sets other `RUSTFLAGS`, which gives its artefacts other names, so the two do not
    reuse each other's build-script results. Without such a difference they might, and a link would
    then fail for want of `-lgtk-4`; not tried.

## Staging, and what a build takes from its surroundings

Added 2026-12-25 by the review of M1.P and M1.E. Same toolchain; Nix shell of `flake.lock` at that
day.

19. **`CARGO_BUILD_TARGET` moves the executable even if it names the host's own triple.** With it,
    or a `build.target` in any Cargo configuration above the workspace, Cargo writes to
    `<target-dir>/<triple>/debug/` and leaves what an earlier build put in `<target-dir>/debug/`.
    Who works the path out by hand installs the old one. Cargo says where it is: the
    `executable` of a `compiler-artifact` message
    (<https://doc.rust-lang.org/cargo/reference/external-tools.html>), with
    `--message-format json-render-diagnostics`, which still prints errors for people.
    *Run:* the GNOME realiser with Open on the wrong side, `CARGO_BUILD_TARGET=x86_64-unknown-linux-gnu
    cargo xtask verify gnome`: 16 pass before `stage` asked Cargo, 4 differences after.

20. **A Nix dev shell puts a directory of the checkout first on every binary's `RUNPATH`.** Nixpkgs'
    stdenv adds `-rpath $out/lib` to what it links (`_addRpathPrefix` in
    <https://github.com/NixOS/nixpkgs/blob/master/pkgs/stdenv/generic/setup.sh>), and in `nix develop`
    `$out` is `outputs/out` under the directory it was entered in. The loader looked there for
    `libadwaita-1.so.0` and every other library before the store (`strace`). Nothing is in that
    directory, so nothing broke. `NIX_NO_SELF_RPATH=1` in the shell's environment turns it off, and
    `stage` refuses a `RUNPATH` that leads into the checkout.

21. **The staged apps need nothing of the repository.** *Run:* in a mount namespace of its own, the
    staged tree and `tools/` copied to `/opt`, the clone and `/home/user` hidden under empty file
    systems, `XDG_DATA_DIRS` pointing at the copy; `headless-run` for both desktops with `plain.zip`.
    Both showed what `verify` had seen, KDE with the menus of the installed `.rc`. The only paths
    into the checkout in an `strace` of file names were those of item 20. What the dev shell still
    stands in for is the *desktop*: themes, fonts, plugins, schemas, the Nix store itself.
    Missing of an installed app, and known: the `.desktop` file, the D-Bus activation file and the
    metainfo (M4.H), GNOME's GSettings schema (M3.D), the worker (M2.A). Seen of it today: Qt cannot
    register the app with the portal ("App info not found for 'me.qyriad.Diogenes'").

22. **An older fontconfig cannot read a newer one's rules.** The shell of the oldest Qt links
    fontconfig 2.17.1 and was given `conf.d` of 2.18.4: a warning for nearly every line of
    `48-guessfamily.conf` ("invalid attribute 'xsi:nil'", "invalid constant used"). It has the
    rules of its own version now.

    **A session's runtime directory has to be short.** A Unix socket's path may have 107 bytes
    (`unix(7)`, `sun_path`), and `<TMPDIR>/diogenes-verify-…/runtime/` with KIO's own
    `diogenesXXXXXX.N.kioworker.socket` after it was longer on the hosted runner, whose TMPDIR
    is `/home/runner/work/_temp`. KDE's file dialog then came up empty, and the only sign was
    `kf.kio.core: ConnectionServer::listenForRemote failed` in what the app printed (run
    51840877066). `headless-run` now makes the directory under `/tmp`. *Run:* `verify kde` with a
    TMPDIR of 40 bytes: no session at all before, 29 pass after.

## The bare suite on the other two systems

23. **It passes on hosted Windows and macOS runners**, `cargo test`, clippy over the workspace,
    `layout --check` and `plan --check`, since 2026-12-25
    (runs 51838761205 and 51839294606 of `ci`; now the workflow `other hosts`).
    On Windows six tests failed at first, all for one reason: `actions/checkout` made the line ends
    `\r\n`, and the tests compare files with generated text or edit dumps they were compiled with.
    `.gitattributes` at the root now asks for `\n` everywhere. No path, lock or clock was in the way.

24. **From Linux, `cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc`, and the
    same for `aarch64-apple-darwin`, are clean**, with nothing installed but `rustup target add`.
    No build script and no `cfg` in the workspace mistakes the host for the target so far. It says
    nothing of linking.

## Where CI's time goes

25. Public repository, so standard runners cost nothing
    (<https://docs.github.com/en/billing/concepts/product-billing/github-actions>); what is scarce is
    concurrent macOS jobs, 5 on most plans, and
    the runners themselves: a job that none has taken after 15 minutes is cancelled, "due to capacity
    constraints", and the run is red (51842986721). **A cancelled macOS job says nothing of the commit**;
    look at the job, not at the run. In seconds, 2026-12-25:

    | Job | Whole | Of which |
    |---|---|---|
    | bare Linux | 120–160 | tests 70, clippy 14, all `xtask` checks 5, restoring the cache 13 |
    | bare Windows | 240 | tests 159, clippy 46; no cache |
    | bare macOS | 160 | tests 111, clippy 28; no cache |
    | GNOME, KDE in the Nix shell | 290, 220 | downloading the shell 77, the toolchain 21, `verify` 100–115 (most of it compiling), GNOME's tests 70 |
    | KDE on its oldest Qt | 310 | the shell 74, the toolchain 21, tests 84, `verify` 119 |
    | `kde-bindings --check` | 140 | the check 118: one thread of an unoptimised bindgen |

    **The one cache cannot serve a stale result.** Its key is the toolchain and `Cargo.lock`, it is
    never restored for another key, and a checkout gives every file a new modification time, so Cargo
    compiles each crate of ours again and reuses crates.io's only. The Nix jobs cache nothing.

## Is anything here in the way of cross-compiling?

26. An assessment of `diogenes-build-model` and `xtask` as of 2026-12-25, not an experiment beyond
    item 24. **Nothing found is expensive to undo**, because the model has a target where the host is
    another thing, and the executor is one file. What assumes that they are the same:

    | Where | What it assumes | To undo |
    |---|---|---|
    | `resolve_build(host: BuildHostOs, …)` | a host is a system without a processor, so "Linux x86_64 → Linux aarch64: Delegated" (0009 D10) cannot come out; `stage` compares processors itself | the function's signature and its two callers. Cheap now, dearer with each platform's rows: 0023 refers it to litigation |
    | `Staging::compile` | no `--target`: the compiler's own triple, which `stage` now checks against the file's | pass `rust_triple`. Then the shell's `CARGO_TARGET_<HOST>_RUSTFLAGS` no longer reaches build scripts' links, which is right |
    | `Staging::compile` | Cargo is told no SDK (0009 D2's `DIOGENES_KDE_SDK`, `PKG_CONFIG_LIBDIR`, `SDKROOT`, linker): the shell's environment is the SDK | M9.B, as planned. The build scripts read these already or ask `pkg-config`, which does |
    | `stage` | every target needs the dev shell, whatever its inputs are | match on the inputs' pins |
    | `write_provenance` | `built_by: Native`, inputs from the shell | take the route from the resolution |
    | `linked_closure` | ELF, and libraries in absolute directories of this machine | a root for the target's libraries, and Mach-O and PE beside ELF (0009 D7.4). The rules themselves know nothing of the format |
    | `StagedProduct::program`, `InstalledPath::under_prefix`, `InstallDirKind::directory` | a Unix prefix, `bin/diogenes` | an arm per platform; `under_prefix` takes the platform already |
    | `verify` | runs what it staged | by nature. `VerifiedByRunning` is a hole of a cross build |

    `archiver-plans`' build script runs on the host with platform as a value, and was seen to do so
    with two foreign targets (`plan-vocabulary.md`). The KDE binding's asks for
    `CARGO_CFG_TARGET_OS` and not for a `cfg`.
