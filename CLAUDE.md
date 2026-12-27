# Working in this repository

**Read `VISION.md` first.** It is short, and everything here assumes it.
Then read `ARCHITECTURE.md`, the map of what was decided and how the crates
fit together, and find your work in `docs/roadmap.md`.
Then read whichever of `docs/decisions/*.md` touch the area you are working
in (including each record's appended "Amendments"): those decisions were litigated (advocate for, advocate against, neutral
judge) and are not to be silently contradicted. If you think one is wrong,
say so explicitly and say why; do not quietly route around it.

## The owner's standing preferences

The project owner is Qyriad (a plural system; "they/we"). Deep systems
background: build tooling, linkers, Rust, C/C++, Nix; fluent on Windows,
Linux (NixOS, KDE Plasma) and macOS. These preferences apply to all work here.

- **Intent over correctness.** The most important property of code is that it
  expresses what it is *for*. Code that is currently broken but states its
  intent carries its own repair manual; code that works but hides its intent
  does not. Prefer names, types, and structure that say why.
- **Do not collapse channels that carry meaning.** If there are two ways to
  write something and they say different things, use the one that says what
  you mean. Do not reformat existing code into uniformity: blank-line grouping
  and multi-line layout are deliberate signals. No blanket `cargo fmt` over
  files you did not otherwise need to touch.
- **Names that survive tooling.** When parallel families of types exist
  (abstract/realised, raw/rich, per-platform variants), the *distinct,
  prefixed* name is the canonical declaration and any short name is a
  re-export. Compilers and editors display the declaration, not the alias.
- **Every type implements `Debug`**, including private types, test helpers
  and unit structs. Derive it or write it by hand.
- **Expose real choices; make convenience additive.** A good default is a
  default, not a ceiling. Heuristics (backend selection, smart extract,
  platform idiom rules) must be overridable by a caller who knows better, and
  the reasoning behind them written down.
- **Error and diagnostic messages are a feature.** Say what happened, to
  what, and what the user can do. Never swallow an error into a fallback
  without recording that it happened.
- **Windows is a first-class target.** Paths, encodings, long paths, file
  locking, reserved names: handled on purpose, not by accident.
- **Argue from principle.** "That is how it is usually done" is not a reason.
  Give the reason.
- **Cite sources** for claims about platforms, toolkits, HIGs and file
  formats. Search to verify even when confident; platform facts go stale.

## Research files

Platform behaviour is the heart of this project and most of it is folklore.
When you learn something about a platform — a HIG rule, a toolkit quirk, a
binding limitation, a thing that only works packaged, a thing first-party
apps do — it goes in `docs/research/<topic>.md`:

- dated (`as of YYYY-MM-DD`), with the toolkit/OS versions it was checked on;
- sourced (URL, or "verified by experiment: <what was run>");
- honest about confidence ("I don't know" is an acceptable entry);
- written so the next reader can falsify it.

A scar that lives only in a commit message or a chat transcript is lost.

## How work is done here

- **Use subagents liberally.** If you are handed a high-level goal, break it
  down and delegate the concrete code changes; keep your own context for the
  shape of the thing. Give every subagent the path to this file and
  `VISION.md`.
- **Litigate real design decisions.** For anything with lasting shape (type
  design, crate layout, a binding strategy, a platform idiom rule): one agent
  argues for, one argues against, one neutral agent judges on the written
  arguments. Record the outcome in `docs/decisions/NNNN-<slug>.md` with the
  losing argument's strongest points preserved.
- **Verify by running.** A frontend change is not done until the app has been
  launched on that platform (headless is fine) and looked at: screenshot,
  accessibility-tree dump, or driven through its automation interface. Say
  exactly what you ran and what you saw. If you could not verify, say that
  instead of implying you did.
- **The shared tree may not build.** Other agents' half-written crates sit in
  this working tree, so a workspace-wide `cargo` command here can fail for
  reasons that are not yours. While working, build and test your own crates
  (`cargo test -p <crate>`). Before saying a package is done, verify what you
  pushed on a clean clone of `origin/main` in a scratch directory, and say
  that is what you ran.
- **Disk is finite and shared.** A clean clone plus its `target/` is several
  gigabytes, and this machine has filled up from abandoned ones. Keep scratch
  work in one directory of your own under the session scratchpad, and delete
  its build output (clones, `target/` directories) when your package is done.
  Never delete a directory you did not create.
- **Enter the Nix shell as `nix develop`, never as `path:`.** From inside the
  repository, `nix develop` (or `nix develop .#kde-floor`) takes only what git
  tracks. A flake written as `path:/…/diogenes` or `path:.` is copied whole
  into the Nix store before anything starts, `target/` included, and that
  filled this machine's disk for every agent at once on 2026-12-27. The same
  holds for a scratch clone that has a `target/` in it.
  (<https://discourse.nixos.org/t/flakes-without-git-copies-entire-tree-to-nix-store/10743>)
- **Do not weaken the experiment to make it pass.** If the native route is
  hard (a binding is missing, a toolkit wants its own language), the answer is
  a small generic shim or a recorded limitation — not a web view, not a
  custom-drawn widget, not a generic cross-platform toolkit.
- **Commits** are atomic and explain intent: what changed and why, in the
  body, not just what. Other agents work in this tree at the same time and
  share its index: `git add` only the paths you changed (never `git add -A`),
  and commit with the paths named (`git commit -F msg -- <paths>`) so that you
  do not sweep up files someone else has staged. Push with
  `git push origin main` after committing. If the push is rejected because the
  remote moved: `git fetch origin && git rebase --autostash origin/main`, then
  push again. The tree usually holds other agents' uncommitted edits, so never
  run `git stash`, `git checkout .`, `git restore .`, `git reset --hard` or
  `git clean`; they would destroy someone else's work in progress. End every
  commit message with trailers that say truthfully who wrote it, in this
  order:

  1. a `Co-Authored-By:` line naming **the model you actually are**. Take it
     from your own session's attribution instructions; do not copy another
     agent's line and do not guess.
  2. if you are a subagent, a second `Co-Authored-By:` line for the model of
     the session that directed you (omit it when it would repeat line 1);
  3. the `Claude-Session:` line.

  For the session that began on 2026-12-24, lines 2 and 3 are:

  ```
  Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01YLpNXW3axwP5MioiEK8a6T
  ```

  (Commits before about 10:40 UTC on 2026-12-25 carry only those two lines whichever
  model wrote them; the owner asked for the per-model line after that.)

  No model identifiers anywhere else (code, comments, docs).
