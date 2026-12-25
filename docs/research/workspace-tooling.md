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

15. **The bare-host job takes about a minute** from a cold cache (run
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
