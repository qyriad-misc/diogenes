# Decision 0001: The definition is a `static` Rust value; idiom is resolved ahead of time into checked-in per-platform plans; realisers execute plans and hold no rules

## Status

Decided 2026-12-24; litigated.
Motion: `motions/01-definition-form.md`. Briefs: `briefs/01-for.md`, `briefs/01-against.md`.
Outcome: **synthesis**. The two briefs agree on more than they dispute: Rust data in a
platform-free crate, idiom rules as pure toolkit-free functions producing an inspectable
per-platform *plan*, typed overrides with reasons. On what they dispute, the *against* side
wins the adaptation time (rules run ahead of time, plans are checked in, a realiser cannot
make an idiom decision, run-time variation is a condition and not a rule) and the spelling
of the definition (a `static`). The *for* side wins the identifier design (app-owned closed
enums over erased stable ids, with exhaustive matches for declaring and handling), the
library/app split, and where overrides live (in the app, not in the idiom library).

Rulings 0003, 0006 and 0008 bind. 0003 and 0008 are not touched. 0006 (macOS frontend)
landed while this was being judged, after both briefs were filed; this record conforms to
it in one place where it would otherwise have ruled differently (generated App Intents
Swift is not committed, D6.1) and refines its wording in one place (D4.6). Both are
called out under "Consequences".

## Decision

Crate and file names are provisional on Motion 09. The dependency rules, the types' shapes
and the commands are not.

### D1. Form of the definition

1. The central definition is **one `static` value of an app-independent type**, in an app
   crate whose only dependency is the vocabulary crate:

   ```rust
   // archiver-definition            (deps: diogenes-ui-model, and the hints of D4.4)
   pub static ARCHIVER: AppDefinition = AppDefinition {
       component: "diogenes",
       actions: &ARCHIVER_ACTIONS,
       /* observables, settings, collections, scenes, prompts, verbs: Motion 02 */
   };
   const _: () = ARCHIVER.assert_well_formed();   // duplicate id, dangling reference: compile error
   ```

   `AppDefinition` and everything in it is `Debug`, built from `&'static [T]`,
   `&'static str`, `Copy` handles and enums. **No closures, no function pointers, no
   trait objects.** Behaviour is referred to by a declared key (`enabled_when:
   Observable<bool>`, per 0003 D7.1) and lives in `update`.
2. It is a `static`, not a builder function, because it is a fact fixed when the program
   is compiled and the spelling should say so. Library functions take
   `&'static AppDefinition` and do not care how the value came to exist; that is the
   additive door for a caller who must compute one.
3. **Platform is a value, never a `cfg`.** `Platform { Macos, Windows, Kde, Gnome }` and
   `PlatformSet` live in the vocabulary crate. The definition names a platform in exactly
   one place: `offered_on: PlatformSet` on a declared thing (default `PlatformSet::ALL`).
   A thing not offered on a platform does not exist there: no placement, no verb, no
   artifact entry. `update` still handles it (the match is exhaustive regardless).
4. The crates of D7 marked *pure* may not use `#[cfg]`/`cfg!` on any `target_*`, `unix` or
   `windows` predicate, `std::env`, `std::fs`, `std::net`, `std::time`, or iterate a
   `HashMap`/`HashSet`. Enforced in the manner of 0003 D2.6 (clippy
   `disallowed-methods`/`disallowed-types`) plus a source scan in `xtask plan --check`
   for the `cfg` forms.

### D2. Identifiers

1. Each identifier family (actions, settings, observables, columns; Motion 02 closes the
   list) has an **erased, stable wire id** in the vocabulary crate and a **closed enum
   owned by the app**:

   ```rust
   // diogenes-ui-model
   /// Stable. Appears in files users keep (KXMLGUI .rc, toolbar autosave, GAction names,
   /// D-Bus). Renaming a Rust variant must not change it, so it is written out, not derived.
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
   pub struct ActionId(pub &'static str);          // kebab-case

   // archiver-definition
   diogenes_ui_model::closed_keys! {
       /// Every action the archiver declares.
       #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
       pub enum ArchiverAction: ActionId {
           Extract     = "extract",
           TestArchive = "test-archive",
       }
   }
   // closed_keys! re-emits the enum exactly as written and adds:
   //   pub const ALL: &'static [Self];
   //   pub const fn id(self) -> ActionId;
   //   pub fn from_id(id: ActionId) -> Option<Self>;

   impl ArchiverAction {
       /// Exhaustive: a new variant does not compile until it is declared.
       pub const fn declaration(self) -> ActionDeclaration {
           match self {
               Self::Extract     => ActionDeclaration { /* … */ ..ActionDeclaration::new(self.id()) },
               Self::TestArchive => ActionDeclaration::new(self.id()),
           }
       }
   }
   const ARCHIVER_ACTIONS: [ActionDeclaration; ArchiverAction::ALL.len()] = /* const loop over ALL */;
   ```

2. `ActionId` is 0003's `Intent::ActionInvoked { action: ActionId, .. }`. Library code
   (store plumbing, plans, realisers) is **not generic over the app's enum**; it carries
   the erased id. At the typed edge, `update` does
   `match ArchiverAction::from_id(action) { Some(ArchiverAction::Extract) => …, None => <diagnostic> }`,
   exhaustively. Declared-but-unhandled and added-but-undeclared are both E0004.
3. Typed handles (`Setting<T>`, `Observable<T>`) are `Copy` consts carrying the value type
   in `PhantomData`; their erased declarations sit in the definition's tables. A dense
   index, where one is needed (0003's `ChangeSet` bitset), is the position in that table.
4. Generated code and files name things by wire id (`ActionId("extract")`), never by the
   Rust variant.

### D3. Adaptation happens once, ahead of time: resolved plans

1. For each platform there is a **pure, toolkit-free resolver**:

   ```rust
   // diogenes-idiom-gnome            (likewise resolve_macos / resolve_windows / resolve_kde)
   pub fn resolve_gnome(
       definition: &AppDefinition,
       rules: &GnomeIdiomRules,       // tables; every row carries its citation. GnomeIdiomRules::STANDARD is the default
       overrides: &[GnomeOverride],   // D5
   ) -> IdiomResolution<GnomePlan>;   // { plan, diagnostics: Vec<IdiomDiagnostic> }
   ```

   Rules are data (tables keyed by role, importance, group, consequence…), not solvers and
   not label heuristics. `rules` is a parameter so that a caller who knows better can pass
   altered tables.
2. A **plan** is the platform's UI structure written in that platform's own nouns
   (`MacosPlan`, `WindowsPlan`, `KdePlan`, `GnomePlan`; the prefixed name is the
   declaration). The four plan types share nothing but ids and provenance. They are not a
   common "concrete UI" layer. Shape rules for every plan type:
   - `Debug + Clone + PartialEq + Eq`; collections are `Cow<'static, [T]>` and computed
     strings `Cow<'static, str>`, so that one type is both built by the resolver
     (`Owned`) and written as a `static` (`Borrowed`);
   - every node that is the result of a decision carries `because: Because`;
   - every node that varies at run time carries a condition or a policy value (D4);
   - a plan names *everything idiomatic*: surface, order, grouping, label (the noun, the
     casing style, whether it has an ellipsis), shortcut, icon, emphasis, hide-or-disable,
     and the platform's automation surface. Verb ids and Apple event codes are *stated* in
     the central model (0006 D5.1) and carried through, not invented by a rule; the
     platform's shape for them (sdef classes, D-Bus interface, DISPIDs) is plan content.

   ```rust
   // diogenes-plan
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
   pub struct IdiomRuleId(pub &'static str);       // "<platform>.<surface>.<rule>"

   /// `cites`: a URL, a `docs/research/<file>.md` section, or "verified by experiment: <what was run>".
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum Because {
       Rule     { rule: IdiomRuleId, cites: &'static str },
       Override { supersedes: IdiomRuleId, reason: &'static str, cites: &'static str },
       Authored { reason: &'static str },          // a hand-written fragment or region (D5 layers 3, 4)
   }
   ```

3. `cargo xtask plan` is an ordinary host program. It resolves **all four platforms on
   any host** and writes, under `plans/<platform>/`:
   - `plan.rs`: `pub static GNOME_PLAN: GnomePlan = …;` and
     `pub const GNOME_PLAN_DIGEST: PlanDigest = …;`, formatted, one field per line;
   - that platform's static artifacts (D6), emitted from the same in-memory plan.

   These files are **generated, checked in, and never edited by hand**. The diff of
   `plans/` is the review surface for "what did this change do to each platform".
   Emission of `plan.rs` uses `databake` (derive on the plan types behind a feature that
   only `xtask` enables) and `prettyplease`; neither reaches a shipped binary.
4. Commands:

   | Command | Does |
   |---|---|
   | `cargo xtask plan --write` | resolve, run conformance checks, rewrite `plans/` |
   | `cargo xtask plan --check` | the same without writing; fails on any difference, any `IdiomDiagnostic`, any failed conformance property, any D1.4 violation. CI and `xtask package` run it |
   | `cargo xtask plan --explain <platform> <wire-id>` | every plan node for that id, with its `Because` |
   | `cargo xtask plan --report` | per platform: actions offered, placements, overrides, authored fragments |

5. **A stale plan cannot be built.** The crate that holds `plans/` has a build script that
   is a verifier, never a generator: it `include!`s each `plan.rs`, calls the resolver
   (a build-dependency; it runs on the host, and platform is a value, so it is the same
   check in a cross build) and compares with `==`. On a difference it fails with: which
   plan is stale, that the definition, rules or overrides changed since it was written,
   and the command to run. `DIOGENES_STALE_PLANS=warn` downgrades this to a
   `cargo::warning` for bisecting; `xtask package` refuses to proceed under it.
6. Conformance properties are checked on plans, in the sandbox, for all four platforms.
   Minimum set (Motion 02 may add): every id in a plan is declared and offered there;
   every offered action has at least one placement on that platform's complete,
   keyboard-reachable surface; every toolbar/header placement is also reachable elsewhere;
   a destructive action is never a default; every override applied and changed something.

### D4. Run time: a realiser executes a plan

1. ```rust
   // diogenes-realise-gnome          (the only GNOME crate that links GTK)
   pub fn realise_gnome(
       plan: &'static GnomePlan,
       definition: &'static AppDefinition,   // identity and typing facts only: see 4
       store: StoreHandle,
   ) -> GnomeRealisedApp;
   ```
   Frontend motions may add parameters (0003 D9's set, hand-written regions). None may be
   an input to an idiom decision.
2. **Run-time variation is a condition or a policy, not a rule.** Each platform has a
   closed `<P>PlanCondition` enum in `diogenes-plan`
   (e.g. `GnomePlanCondition::{ Always, WindowNarrowerThan { sp: u32 } }`, which is an
   `AdwBreakpoint`). The plan states policy for the toolkit's own machinery: default and
   allowed toolbar identifiers and `visibilityPriority` for `NSToolbar`; order for
   `CommandBar` overflow; the `.rc` that KXMLGUI merges with the user's copy. The realiser
   evaluates conditions and answers the toolkit's questions *from the plan*. This is how
   it participates in the toolkit's object model without deciding anything.
3. A run-time fact that should change the UI enters in one of two ways only: a new
   condition variant (every affected realiser must then match it), or a declared
   `Observable<bool>` in the definition that a placement's visibility refers to.
   There is no `<P>Context` argument to a resolver.
4. **A realiser cannot make an idiom decision**, mechanically:
   - `diogenes-realise-*` has no dependency on `diogenes-idiom-*` (checked from
     `cargo metadata`); no shipped binary has a normal dependency edge to an idiom crate
     or to the app's override crate;
   - the hint types the rules read (`Importance`, `SemanticGroup`, `ActionConsequence`, …;
     Motion 02 owns the list) live in their own crate, `diogenes-ui-hints`, not re-exported
     by `diogenes-ui-model`; realise crates may not depend on it directly, so they cannot
     name a hint to branch on. If a realiser seems to need a hint, the plan is missing a
     noun. (Motion 09 may substitute another mechanical check, not a review convention.)
5. Each realiser, at startup, compares `<P>_PLAN_DIGEST` with the digest carried by every
   installed artifact it loads itself (D6.3). A mismatch is a diagnostic naming the file,
   the digest found, the digest expected and what to reinstall; it is not fatal unless
   the platform would abort anyway.
6. **Items the platform supplies that are not central actions** (the standard Edit and
   Window menus; on macOS Rename and Move To, per 0006) are layer-0 catalog nodes that
   the platform's resolver puts in the plan with a `Because::Rule`. The toolkit implements
   them; the realiser instantiates them because the plan says so. They are in the diff
   like everything else.

### D5. Overrides, without four definitions

There is one inventory. Platforms differ only in arrangement, expressed in five layers,
tried in this order:

0. **Catalog and closed-role tables** in the idiom crates (standard actions, dialog button
   roles). Nothing for an app to override.
1. **Shared hints** in the central definition. Change a hint when all platforms should move.
2. **Typed per-platform overrides**, app-owned, in one file per platform in a separate
   app crate (`archiver-idiom/src/{macos,windows,kde,gnome}.rs`), so that
   `archiver-definition` stays free of platform nouns:

   ```rust
   // archiver-idiom/src/gnome.rs
   pub const GNOME_OVERRIDES: &[GnomeOverride] = &[
       GnomeOverride {
           action: ArchiverAction::AddFiles.id(),
           supersedes: IdiomRuleId("gnome.header.primary-at-start"),
           change: GnomeOverrideChange::Place(/* a GnomePlan noun */),
           reason: "<why the rule is wrong here>",
           cites: "<the first-party app, HIG page or research entry that shows it>",
       },
   ];
   ```

   `<P>Override` and `<P>OverrideChange` are declared in `diogenes-idiom-<p>`. An override
   may move, reorder, relabel, re-shortcut or withhold a declared thing *on a surface*. It
   may not declare anything, and it may not remove an offered action from the platform
   (that is `offered_on`, in the definition). It names the rule it supersedes.
   `IdiomDiagnostic::OverrideDidNotApply` (that rule did not decide that thing) and
   `IdiomDiagnostic::RedundantOverride` (the plan is the same without it) fail `--check`:
   overrides cannot rot silently. Conformance (D3.6) is checked after overrides.
3. **Authored plan fragments**: `<P>OverrideChange::Authored(<a plan fragment>)` replaces
   what the rules produced for one item, one surface or one window with a hand-written
   value of the plan type. Marked `Because::Authored`, visible in the same diff.
4. **Hand-written regions** for content layout, where semantic description has little
   prior art (0003 D9's collection adapters are the first). The slot is declared centrally
   and named in the plan with `Because::Authored`; the toolkit code lives in the
   per-platform *binary* crate and is handed to the realiser. It is never in the
   definition and never in the app-independent realiser.

`--report` prints the count per layer per platform. There is no hard budget; the count is a
"Revisit if" trigger.

### D6. Static artifacts

1. Every text artifact a platform wants before launch is emitted by a pure function in
   that platform's idiom crate (`&<P>Plan, &AppDefinition -> String`) and written by
   `xtask plan` beside `plan.rs`: `.sdef`, `Info.plist` fragment, the Objective-C class
   name list of 0006 D4; package-manifest fragment, App Action JSON, IDL; KXMLGUI `.rc`,
   `.desktop`, AppStream metainfo, D-Bus introspection XML and `.service`; GSettings
   schema. Each frontend motion fixes its own list. Whether a surface that *can* be built
   in code (GTK menus) is realised from an emitted toolkit file or constructed from the
   plan is that frontend motion's choice; either way it derives from the plan.

   **One exception, set by 0006 D6.1:** the generated App Intents Swift declarations are
   emitted "into the build directory and never committed". Their emitter is still a pure
   function in `diogenes-idiom-macos`, and its input is the checked-in `MACOS_PLAN` (the
   macOS build takes `archiver-plans` and the emitter as build-dependencies; nothing is
   re-resolved). What is reviewed is the plan's intents section, not the Swift.
2. Artifacts that need a platform tool (`Metadata.appintents`, `.tlb`, compiled schemas)
   are produced at build or package time from the plan or the checked-in text; where and
   whether their outputs are committed is 0006 (Swift) and Motion 09 (the rest).
3. Every emitted artifact carries the plan digest where its format has a place for it (an
   XML comment, a key).
4. **KXMLGUI `.rc`.** The `version` attribute lives only in the checked-in
   `plans/kde/<component>ui.rc`, not in the definition and not in `KdePlan`.
   `--write` sets it to the previous value + 1 whenever the body (version attribute
   excluded) differs from the file being replaced; it starts at 1. `--check` compares
   bodies. The realiser loads it with `setXMLFile` from the install location or a Qt
   resource, never `setXML`/`setDOMDocument` with a string.

### D7. Crates and dependency rules

| Crate | Contains | May depend on | Pure (D1.4) |
|---|---|---|---|
| `diogenes-ui-model` | vocabulary, `AppDefinition`, id newtypes, `Platform`, `closed_keys!` | `diogenes-ui-hints` | yes |
| `diogenes-ui-hints` | the hint enums the rules read | std | yes |
| `diogenes-plan` | modules `macos`, `windows`, `kde`, `gnome`: plan types, conditions; `Because`, `IdiomRuleId`, `IdiomDiagnostic`, `IdiomResolution`, `PlanDigest` | ui-model; `databake` behind a feature | yes |
| `diogenes-idiom-{macos,windows,kde,gnome}` | rule tables, `<P>Override`, `resolve_<p>`, artifact emitters | ui-model, ui-hints, plan | yes |
| `diogenes-realise-{…}` | executes a plan against the toolkit | ui-model, plan, store, the toolkit. **Not** idiom, **not** ui-hints | no |
| `archiver-definition` | the app's enums and `ARCHIVER` | ui-model, ui-hints | yes |
| `archiver-idiom` | the four override files | archiver-definition, idiom crates | yes |
| `archiver-plans` (`plans/`) | hand-written `Cargo.toml`, `build.rs`, `src/lib.rs`; generated `<platform>/plan.rs` and artifacts | plan, ui-model. Build-dependencies only (the verifier): those two plus archiver-definition, archiver-idiom, idiom crates | — |
| per-platform binary | composition root; hand-written regions | archiver-definition, archiver-plans, store, its realiser | no |
| `xtask` | `plan` | archiver-definition, archiver-idiom, idiom crates, `databake`, `prettyplease`. **Not** archiver-plans | — |

`xtask` not depending on `archiver-plans` is what lets `--write` run when the plans are
stale.

## Why

**Rust data, not an external language.** Both sides agree, for the same reasons: every
consumer of the definition is Rust; an external language needs its own type system for
verb parameters and re-imports the "new language" threshold the prior-art file records as
a main reason model-based UI stayed academic; and the toolkit-files premise fails on two
platforms (no `ibtool` off Xcode, no XAML compiler for a Rust WinUI app).

**Why the rules run ahead of time.** The motion's two stages cut through the idiom rules,
not around them: the KXMLGUI `.rc` *is* the answer to "toolbar or menu" on KDE, the `.sdef`
is the answer to "which verbs, under which names" on macOS. Those answers must exist as
files before launch, so the rules must be callable on a build host with no toolkit; the
*for* brief concedes this and splits idiom from realise itself. From there the question is
whether the rest of each platform's answer is computed again at run time or taken from the
same resolution. Taking it from the same resolution wins for this project because:

- Two of four frontends cannot be run by the agents building them. What is reviewed in
  the Linux sandbox should be *the value the macOS and Windows binaries embed*, not a
  value a second evaluation on another target is expected to equal.
- A binary that re-resolves has two sources of truth at run time (frozen files and a
  fresh plan) and stays consistent only while the rules are pure across host and target.
  One resolution feeding both leaves nothing to keep in step.
- It forces every platform's answer to be total over run-time contexts. A `<P>Context`
  argument means committed snapshots cover the contexts someone thought to snapshot;
  conditions in the plan put every variant in the diff.
- "The realiser decides nothing" becomes a Cargo dependency fact instead of a convention,
  and gives the unobservable platforms an oracle: an accessibility dump is compared with a
  plan.

It answers the genre's classic failure directly: the connection between specification and
result is a checked-in file with a reason on every node.

**Why a `static`.** The owner's rule is to use the spelling that says what is meant; a
definition is a fact, not a computation. The *for* brief's worry was losing the
exhaustive-match link between declaring and handling. It is not lost: `const fn
declaration(self)` over the app's enum keeps it (verified below).

**Why app-owned enums over erased ids, and overrides in the app.** VISION: the app is the
vector, the library is the experiment. The *against* brief's `enum ActionId { ExtractSelection, … }`
inside `diogenes-definition`, and its overrides inside `diogenes-idiom-macos`, put the
archiver's nouns into the library. An override that names a specific action is app
knowledge; the rule it supersedes is library knowledge; hence the rule id in the idiom
crate and the override in `archiver-idiom`. Wire ids are written out because they end up
in files users keep.

**Why a build-script verifier.** The honest cost of checked-in plans is that a stale one
makes the *app* wrong, not just the record. An agent who edits a rule and runs the app
should get a precise error, not an unchanged window. The verifier closes that hole on
every host for the price of compiling four small pure crates as build-dependencies.

## What was checked

All on 2026-12-24, in the Linux sandbox (rustc/cargo 1.97.0).

- **KXMLGUI version selection** (read raw,
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kxmlguiversionhandler.cpp>):
  `bestVersion` starts at 0 and a candidate wins only on `version > bestVersion`, so the
  first-listed file wins ties and a file with no or zero version never wins on its
  number; the debug lines are commented out, so nothing is logged. Only when a non-first
  file wins and the first is under the writable `GenericDataLocation` are the user's
  `ActionProperties` and toolbars carried into the newer document; user toolbars *replace*
  same-named shipped ones (`removeToolBars` then `insertToolBars`). Both briefs state
  this correctly. A consequence neither brief draws out: an action newly added to a
  toolbar never reaches a user who customised that toolbar, bump or no bump; only menus
  are sure to show it.
- **`KEditToolBar` skips a client with an empty `xmlFile()`** (`kedittoolbar.cpp`, the
  `for (KXMLGUIClient *client : clients)` loop), and `localXMLFile()` returns an empty
  string with the comment "setXMLFile not called at all, can't save" (`kxmlguiclient.cpp`).
  The "Many code paths lead to reloading from the XML file on disk" warning is on
  `setDOMDocument` (`kxmlguiclient.h`). As both briefs say.
- **Cargo**: "do not use the `cfg!` macro or `#[cfg]` attribute, these check the host
  machine (where the build script runs), not the target platform you're compiling for"
  (<https://doc.rust-lang.org/cargo/reference/build-scripts.html>, "Inputs to the Build
  Script"). As both briefs say.
- **GSettings**: `g_error ("Settings schema '%s' is not installed", schema_id)`
  (<https://raw.githubusercontent.com/GNOME/glib/main/gio/gsettings.c>).
- **`AdwBreakpoint`** is "a size threshold, specified by its condition, as well as one or
  more setters"
  (<https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.Breakpoint.html>): a
  plan condition maps onto it directly.
- **The advocates' experiments**, re-run. `m01for/exp/main` prints the four placement
  tables with a rule id per row, an applied override and a stale-override diagnostic, and
  writes its artifacts, as the brief says (toy rules, as it also says). `m01against/exp`
  is the host/target `cfg` workspace the brief describes (not rebuilt here; the Cargo
  documentation above is sufficient for the point). `m01against/exp2/sketch` runs and
  prints a plan with `Because` on each node, but its plan types hold `Vec`s: the brief's
  central mechanism, a generated `pub static …_PLAN` compiled back in, appears only in the
  brief's prose and was **not demonstrated** by its author. Experiment 1 below does it.
- **Experiment 1**,
  `/tmp/claude-0/s/696068242576/scratchpad/litigation/m01judge/exp` (may not survive): a
  four-crate workspace. A `static` definition with `const _: () = ARCHIVER.assert_well_formed();`
  compiles, and a duplicate id fails with `error[E0080]: evaluation panicked: duplicate
  ActionId in AppDefinition`. A resolver builds a `GnomePlan` with `Cow::Owned`
  collections; `databake` 0.2.1 (ICU4X's, <https://github.com/unicode-org/icu4x>, last
  published 2026-04-01) with `prettyplease` 0.2.37 writes it as a formatted
  `pub static GNOME_PLAN: model::GnomePlan = …` using `alloc::borrow::Cow::Borrowed(&[…])`;
  a binary `include!`s it and `assert_eq!(GNOME_PLAN, fresh_resolve)` passes. The
  including crate needs `extern crate alloc;`. `cargo tree -p app` shows no `databake`.
- **Experiment 1b**: a `build.rs` in that binary's crate that `include!`s the plan and
  compares it with a fresh resolve. Native build and
  `cargo check --target x86_64-pc-windows-gnu` both pass when current; after changing an
  importance without regenerating, the cross check fails in the build script with the
  intended message.
- **Experiment 2**, `…/m01judge/exp2/ids.rs`: a `macro_rules!` that re-emits a
  hand-written enum and adds `ALL`/`id`/`from_id`; an exhaustive
  `const fn declaration(self)`; the table assembled by a const loop into a `static`.
  Omitting a declaration arm, or a handler arm, each fails with E0004.
- **Not verified by anyone**: any plan executed against a toolkit; the `.rc` version
  scheme against a live Plasma session; whether a UI Automation or AX dump is regular
  enough to compare with a plan mechanically; `databake` against the full plan vocabulary.

## What the losing side got right

Of the **proposition and the *for* brief** (the first things to revisit if this goes badly):

- **Context is cheaper to read than to anticipate.** A resolver with a context argument
  can react to a run-time fact nobody planned for (libadwaita version, package identity,
  portal availability; `gnome.md` §7.1 lists exactly these as the advantage of building at
  run time). Under this ruling each such fact costs a condition variant in a shared type
  and a match arm in a realiser.
- **Run-time resolution cannot be stale.** A binary that resolves at startup always agrees
  with the definition it links. This ruling buys bit-identical review at the price of a
  staleness failure mode it then has to close with a verifier.
- **Less machinery.** A committed `{:#?}` snapshot plus `resolve()` at startup needs no
  Rust-literal emitter, no `Cow`-shaped plan types and no generated crate.
- **Toolkits ask at run time.** `NSToolbarDelegate`, validation calls, breakpoints and user
  customisation are real; the plan answers them with policy, and policy may prove too
  coarse.
- **A plain function is less austere than `const`**: no `Vec`, no trait calls, only
  `const fn` helpers.

Of the ***against* brief**, where it was not adopted:

- **Overrides beside the rules they supersede** let a platform reader see rule and
  exception in one place; here they are in two crates, joined by `IdiomRuleId`.
- **A hard `OVERRIDE_BUDGET`** makes vocabulary rot fail a check instead of waiting for
  someone to read a report.
- **Typed ids in generated plans** would make a plan naming a removed action fail to
  compile. Here that is caught by the verifier and `--check`, not by the type checker.

## Consequences for other areas

- **Motion 02 (vocabulary).** Every vocabulary type must be const-constructible
  (`&'static` slices, no heap, no closures). Hints go in the hints crate. Labels are
  resolved *in the plan* (noun, casing style, ellipsis), so the vocabulary must give the
  rules what they need to do that without label heuristics. Per-platform variation is
  `offered_on` plus D5; "additive annotations" on the central definition are not
  available. Motion 02 fixes the conformance property list and the hint list.
- **KDE frontend (Motion 04).** The `.rc` is a checked-in, versioned artifact loaded by
  file name. Toolbars are user-owned, so every action must also be in a menu or the
  command bar; the conformance check assumes it. If the ruling is QML/Kirigami instead,
  D3–D5 stand and the `.rc` clause is void.
- **Windows frontend (Motion 05).** No plan-derived XAML is required; the realiser builds
  from `WindowsPlan`. Verification on a real Windows machine is "UI Automation dump
  against the plan", which that motion must make scriptable.
- **Decision 0006 (macOS frontend).** Its "generator that writes `Info.plist` and the
  sdef [and] the list of names" is `xtask plan`; those three are checked in under
  `plans/macos/` and come from `MacosPlan`. Two points of contact:
  (a) 0006 D6.1 says generated intent declarations are never committed. Left to itself
  this record would have checked them in beside the sdef, for the same review reason. It
  conforms instead (D6.1); the cost is that an intents change is reviewed as plan data
  only. If that proves too blind, the remedy is to amend 0006, not to route around it.
  (b) 0006 calls Rename, Move To and the title-bar affordances "macOS-realiser additions,
  not central actions". Under D4.4 a realiser adds nothing on its own judgement; these
  are catalog nodes in `MacosPlan` (D4.6). They remain non-central and AppKit-implemented,
  so 0006's substance is unchanged.
  Also: toolbar item identifiers are wire ids and must stay stable across releases;
  0006's "stable string id per verb" is this record's wire id.
- **GNOME frontend.** Breakpoints come from plan conditions; the GSettings schema is an
  emitted artifact and its digest is checked at startup before `g_settings_new` can abort.
- **Motion 09 (layout, build).** D7's dependency rules, checked from `cargo metadata`;
  the D1.4 deny-list; `databake` and `prettyplease` as `xtask`-only dependencies;
  `plans/` as a crate with a verifying `build.rs`; `xtask package` runs `plan --check`
  first. Regenerating `plans/` reflects the *whole working tree*: an agent commits the
  regenerated plans with the definition, rule or override change that caused them, and
  resolves a conflict in `plans/` by regenerating, never by editing.
- **Decision 0003.** No conflict. `ActionId` is the erased wire id; `Observable<T>` keys
  are consts over the definition's table; enablement stays a declared key, never a
  closure. The scale test is unaffected.
- **Decision 0008.** No conflict. How a prompt or a job is presented becomes plan content.
- **Research.** This record was not permitted to write elsewhere. For `docs/research/kde.md`
  §1.2: the version rule can be raised from medium to high confidence, with the three
  details above (strict `>`, start at 1, user toolbars replace shipped ones).

## Deferred / open

1. **Can a plan be compared with an accessibility dump mechanically?** Experiment: for the
   first GNOME milestone, write `xtask verify gnome` that dumps AT-SPI and matches it
   against `GnomePlan`; then the same against KDE. Until it exists, verification is a
   screenshot and a dump read against `--explain` output by eye.
2. **KXMLGUI version behaviour on a live session.** Experiment (Xvfb, per `kde.md` §6):
   install version N, write a customised local copy, install N+1 with a new menu action
   and a new toolbar action, launch, dump menus and toolbars. Until then D6.4 as written.
3. **Labels and translation.** How a label resolved into a `static` plan meets
   gettext/Fluent/`.strings`/`.resw` at run time is Motion 02's. Until then a plan label is
   a phrase key plus a resolved style enum, and applying a style to a translated phrase is
   one shared pure function, not realiser code.
4. **`databake` on the real plan vocabulary.** If it cannot express a needed shape, replace
   it with a hand-written `PlanSource` trait in `diogenes-plan`; nothing else changes.
5. **Which binary artifacts are committed** (`.tlb`, compiled schemas): Motion 09. For the
   Swift artefacts 0006 D6.5 already says none yet.

## Revisit if

- Declared things can arrive at run time (plugins, KParts, per-format action sets that are
  more than enablement). The resolver is pure and target-independent, so linking it into
  the app is a dependency-rule change, not a redesign.
- A `<P>PlanCondition` enum grows boolean combinators, or passes about eight variants, or a
  realiser needs a run-time fact that neither a condition nor an observable can carry.
  Conditions are then a rule language in disguise: give resolvers a context argument and
  resolve at startup, keeping the checked-in plans as snapshots of named contexts.
- Stale or conflicted `plans/` become a routine cause of broken commits among concurrent
  agents (more than an occasional regenerate). Then stop compiling the checked-in plan:
  resolve at startup and keep `plans/` as review snapshots only (the *for* brief's design).
- Overrides plus authored fragments on any platform exceed a quarter of the actions
  offered there. The vocabulary (Motion 02) is missing a concept; fix it there, not with
  more overrides.
- The `static` form forces `Box::leak`, or macro-generated tables beyond `closed_keys!`,
  for more than a small part of the definition. Allow a builder behind
  `LazyLock<AppDefinition>`; D1.4 and the verifier still apply.
- A realiser is found re-deriving a decision (branching on an id, a label or a count to
  choose a surface). The plan vocabulary is missing a noun; add it rather than relax D4.4.
- The accessibility-dump comparison of open item 1 needs per-control special cases on two
  platforms. The "oracle" argument for this ruling is then weaker than claimed and the
  cost comparison with run-time resolution should be redone.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. Each item says what changed and names the ruling
and section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **D1.1, the `AppDefinition` listing.** The fields sketched here ("observables, settings,
   collections, scenes, prompts, verbs") are superseded by the full struct in 0002 D1.
   There is no `prompts` and no `verbs` field: prompts are derived or are `questions`
   (0002 D7), and verbs are the operations whose `scripting` is `Scripted` (0002 D2.4).
2. **D1.1, well-formedness.** `assert_well_formed` is extended, and the same checks also
   exist as `AppDefinition::problems()` with full diagnostics, run by `xtask plan --check`
   (0002 D10.5).
3. **D2.1, identifier families.** The list is closed by 0002 D1: `ActionId`, `OperationId`,
   `ParamId`, `ActionGroupId`, `SceneId`, `PartId`, `CollectionId`, `ColumnId`,
   `FactSheetId`, `FactId`, `QuestionId`, `ChoiceId`, `DocumentKindId`, `SettingsPageId`,
   `PhraseKey`, plus the typed handles `Observable<T>` and `Setting<T>`. The app owns a
   `closed_keys!` enum for actions, operations, questions and choices; other families may
   be plain consts.
4. **D2.2, where the exhaustive *handling* match is.** It moves from the app's action enum
   to the app's **operation** enum (0002 "Consequences", 0001 (b); 0002 D7.2). Store
   library code turns `Intent::ActionInvoked` into gather, consequence and an operation
   call; `update` matches `ArchiverOperation::from_id(..)` exhaustively. The sample line
   `match ArchiverAction::from_id(action) { … }` in D2.2 is therefore no longer what
   `update` does. Actions keep the exhaustive *declaring* match of D2.1.
5. **D3.4, commands.** `--explain <platform> <wire-id>` accepts an id of any family
   (0002 D10.1). `--report` also counts parts planned `NotRealisedHere` and plan items
   with no action behind them (0002 D10.3). `xtask package` running `plan --check` first
   is the `CheckPlans` build step (0009 D6, "Consequences", 0001).
6. **D3.6, conformance properties.** This record's five stand (0002 D10.4 calls them
   "0001's five"; read C1–C5 in the order D3.6 lists them). 0002 D10.4 adds C6–C12.
   0005 D5.5 adds three for Windows only (every offered action is in `classic_menu_bar`;
   standard editing chords have `yields_to_text_input`; no shared chord, and no shared
   access key within one surface).
7. **D4.1, realiser entry points.** `realise_kde` is as written here (0004 D5).
   `realise_windows` takes a fourth parameter `options: WindowsRealiseOptions` and returns
   `Result<WindowsRealisedApp, WindowsRuntimeProblem>` (0005 D5.3), as D4.1 allows.
8. **D4.4, the hint types.** `Importance`, `SemanticGroup` and `ActionConsequence` were
   placeholders. The list is 0002 D9. There is no importance on an action: prominence is
   stated per context as `ActionRelevance { action, prominence }` (0002 D4.1).
9. **D5.2, what an override names.** `<P>Override { action: ActionId, … }` becomes
   `<P>Override { subject: DeclaredRef, … }`, where `DeclaredRef` is
   `Action | Operation | Param | Group | Scene | Part | Question | Setting`
   (0002 "Consequences", 0001 (a); 0002 D10.2).
10. **D5, layer 4, and where collection adapters live.** The stock collection adapter of
    each platform is app-independent and lives in that platform's realiser crate; what the
    binary crate may hand in is a *different* one, through a slot (0005 D5.4, which records
    how this record's D5.4 and 0003 D9 are read together; 0004 D5.2 places
    `KdeCollectionAdapter` in `diogenes-realise-kde` likewise). The centrally declared slot
    for a hand-written region is `HandWrittenPart`; a platform on which one is offered and
    no code is registered fails at start-up, naming the part (0002 D5, D5.5).
11. **D6.1, each frontend's artifact list.** KDE: the `.rc`, the D-Bus introspection XML
    for the designed interface, `.desktop`, metainfo (0004 D1.3, D5.5, "Consequences").
    Windows: identity manifest extensions, App Actions definition, registry verbs, the
    automation DISPID table (0005 D9). macOS: as listed here. The reg-free WinRT class
    list is *not* a plan artifact; it is checked-in data written by
    `xtask stage-winappsdk --write` (0009 "Consequences", 0005).
12. **D6.4, the KDE `.rc`.** The conditional in "Consequences" ("If the ruling is
    QML/Kirigami instead … the `.rc` clause is void") did not fire: 0004 D1 rules
    QtWidgets + KXmlGui, so D6.4 stands. Two details are narrowed by 0004: the file is
    loaded by passing its **relative** name to `setupGUI` (0004 D1.3), and "or a Qt
    resource" is not available on KDE, because no Qt host tool runs in the build
    (0004 D2.2). The emitter must not place actions that `ui_standards.rc` already places
    (0004 "Consequences").
13. **D7, names and enforcement.** Every name is final (0009 D4). Locations:
    `crates/diogenes-*` for the library; `apps/archiver/definition` and
    `apps/archiver/idiom` for `archiver-definition` and `archiver-idiom`; `plans/` at the
    repository root for `archiver-plans`; `xtask/`. "per-platform binary" is
    `archiver-<platform>` in `apps/archiver/<platform>/`, whose Cargo bin target is named
    `archiver-<platform>` and is installed as `diogenes` at staging (0009 D4.1–D4.2).
    One app crate is added to the table: `archiver-core` (this app's state, `update`,
    effect wiring; 0009 D4). The rules of D7 and the bans of D4.4 are enforced by
    `cargo xtask layout --check` from `cargo metadata` and per-crate
    `[package.metadata.diogenes]` (0009 D4.4); D4.4's own mechanism is kept, not
    substituted.
14. **"Consequences", Decision 0006.** Both points of contact are recorded in 0006's
    amendments; nothing changes here.
15. **Deferred 3 (labels and translation)** is answered for v1 by 0002 D8 (English only;
    the catalogue is `AppDefinition::phrases`; `render_label` is the one shared function).
    **Deferred 5 (committed binaries)** is answered by 0009 D12.1.

### Provisional, pending a ruling

- **G2.** 0002 uses `SettingId` and `ObservableId` without listing them among the
  families of item 3. They are treated as wire-id families.
- **G5.** `DeclaredRef` (item 9) and `render_label` (item 15) have no ruled crate.
  Provisionally `diogenes-ui-model` and `diogenes-plan`.
- **C6.** How store library code reaches the app's `update` (item 4) has no ruled
  signature.

### Owed to research

`docs/research/kde.md` §1.2 has not yet been given the three details this record asked for
(strict `>`, start at 1, user toolbars replace shipped ones).

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

16. **D2.2, "library code … not generic over the app's enum"**, is read as being about ids,
    which stay erased. `AppState<A>` and `Store::new<A>` are generic over the application's
    *type*; no realiser, plan or `ChangeSink` signature gains a parameter (0011
    "Consequences", 0001; if that reading is rejected, 0011 "Revisit if" has the fallback).
17. **Item 4, "`update` matches `ArchiverOperation::from_id(..)` exhaustively", and item 13,
    "this app's state, `update`".** The one function named `update` is the library's. The
    app's half of it is `impl StoreApplication for ArchiverApplication` in `archiver-core`,
    and the exhaustive match is the first statement of its `perform` (0011 D1, D2). This
    settles **C6**.
18. **D1.1, "no closures, no function pointers, no trait objects".** Unchanged. The behaviour
    the definition may not contain is what the four methods of `StoreApplication` supply
    (0011 D2).

### 2026-12-25: by 0015

Appended after 0015 (gaps in the vocabulary) was decided. Numbering continues.

19. **D1.3, "a thing not offered on a platform does not exist there".** What refers to one:
    an entry in a list of references lapses there; a reference in a field must hold
    wherever the field exists, or the definition is ill-formed; what is declared inside
    another thing exists at most where that does (0015 D5).
20. **D1.1 and item 2, the compile error.** It names the offending id: it is the first
    problem's whole diagnostic (0015 D1).
21. **Item 3, the id families.** `MessageKey` is added (0015 D2).

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

22. **D6.1, GNOME's artifact list** (item 11 gives the other platforms'): `plan.rs`, the
    `.desktop` file, the D-Bus activation `.service`, the AppStream metainfo, the
    `.gschema.xml` and the introspection XML of the designed interface, and nothing else. A
    file is emitted only if something other than our own process reads it, so menus and
    widgets are built in Rust from the plan (0010 D1.2, D2.2, D8).
23. **D6.3, "an XML comment, a key".** For the GSettings schema it must be a key,
    `plan-digest`: a comment does not survive `glib-compile-schemas`, and the compiled file
    is what is installed (0010 D6.2).
24. **D4.5 and "Consequences", GNOME frontend.** What is looked for before `gio::Settings`
    is constructed is the schema itself. If it is missing the app runs on the definition's
    defaults, refuses writes and says what to reinstall (0010 D6.1).

### 2026-12-25: by 0017

Appended after 0017 (gaps in the store's contract) was decided. It changes nothing ruled here.

- **D1.3, `offered_on`** is also checked at run time, by the store, which is told its
  platform (0017 item 5).
- **D4.4, the hint types.** The store reads the one hint it needs at run time through
  `OperationDeclaration::is_destructive`, not by naming a hint (0017 item 3).

### 2026-12-25: by 0018

Appended after 0018 (gaps in the plan types) was decided. Numbering continues from item 24.

25. **D7, the row of `diogenes-ui-model`.** It may also depend on `databake`, behind a
    feature: a plan holds its ids, and the orphan rule lets no other crate derive `Bake` for
    them (0018 item 1).
26. **D6.1, the emitters' signature.** The KXMLGUI `.rc`'s has a third parameter, `version`
    (0018 item 3). An emitter whose artifact a realiser loads returns its text together with
    its digest (0018 item 5).
27. **D3.3, D4.5, D6.3, D7 and item 23, the plan digest.** It covers the text of one
    artifact, not the plan. Only the `.rc` and the GSettings schema carry one, and `plan.rs`
    has a constant for each in place of `<P>_PLAN_DIGEST` (0018 item 5).
28. **D6.4, "whenever the body (version attribute excluded) differs".** Compared by emitting
    with the checked-in file's version. A changed reason never changes the body
    (0018 items 3, 5).
29. **D3.2, "every node that is the result of a decision carries `because`".** The nearest one
    around a node speaks for it; and what a node's documentation says of all of its kind is
    part of the plan (0018 item 6).
30. **D7, a plan and the job vocabulary.** The edge stays closed. A plan has one field for each
    question a job can put (0018 item 4).

### 2026-12-25: by 0023

Appended after 0023 (gaps in the tooling; a single judge) was decided. Numbering continues.

31. **Deferred 1.** Answered for the first form: structure and words are compared by `cargo xtask
    verify`, looks are not (`docs/research/plan-against-accessibility.md`). A pass also stands for
    the picture, what the app prints, and Open and Quit over the free D-Bus surface (0023 item 1).

### 2026-12-25: by 0021

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

32. **D3.2, "the plans share ids, provenance and wording, and nothing else".** And one function,
    `place_document`, in `diogenes-plan`'s module `housing`: which window a new document takes. It is
    no common "concrete UI" type; it evaluates a datum of the plan, so that realisers go on holding no
    rules (0021 item 4).

### 2026-12-27: by M3.J

Appended after the whole of both Linux plans had been compared with the accessibility tree. Nothing above was changed. A report, and no ruling.

33. **Deferred 1 and the last item of "Revisit if".** The comparison is mechanical for structure, words, order, keys and whether a control can be used, by one matcher that does not know the plans' types.
    It needs special cases on both platforms, by kinds of thing and for no single control of the application: 46 on GNOME and 55 on KDE, of which 29 and 23 are conditions that a plan states only in the documentation of
    a type (item 29). Those are where the comparison is weak, and resolving at run time would not change them. They are listed, with the reasons and what was found, in
    `docs/research/plan-against-accessibility.md`, "The whole plan, by one matcher". Whether the cost comparison is to be redone is for a judge; M3.J's advice is that it need not be.

### 2026-12-27: by 0054, as built by M8.Both-a

34. **Item 29 is narrowed.** What a node's documentation says of all of its kind, **and that never varies**, is part of the plan. A condition on the store's state that picks among texts is data: an order over circumstances where several can hold (`PlanJobLineOrder`), and something for each case where they exclude each other (`PlanTold`).
35. **Item 32, a second function.** `PlanJobLineOrder::told` evaluates a datum of the plan as `place_document` does: what a job's line tells, of several things that are true of it.
36. **Item 33 and the last of "Revisit if" are answered.** The cost comparison is not redone (0054 section 9): to resolve at run time would carry the same conditions. The texts of a job's line and of a list without rows are no special cases of the comparison any more.

### 2026-12-27: by 0064 (not built: roadmap M3.AM)

37. **D3.2 and D4.4** hold for numbers as for everything else (0064, "Consequences"). A measure that something else determines is planned as that relation, one that is only a choice as a `PlanMeasure` with its own `because`; what is mechanism stays in the realiser and is marked there. The old text stands as history.
