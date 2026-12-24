# Motion 01 — brief AGAINST the proposition

*As of 2026-12-24. Rulings 0003 and 0008 exist and are respected (§7). Sources and
what I ran are in §8.*

**Summary.** The proposition is right that the central definition is typed Rust data in
a platform-free crate, and wrong about where adaptation happens: it puts each platform's
idiom rules inside a realiser that "interprets the definition against the live toolkit",
so the project's central question (what did this intent become on this platform, and
why?) can only be answered by launching four toolkits, two of which the agents who build
them cannot launch. Its own artifact list (KXMLGUI `.rc`, `.sdef`, App Intents glue)
already needs idiom decisions made before launch, so those rules have to be callable
without a toolkit anyway. I champion **resolved plans**: the definition is a `const`
value; each platform's idiom rules are a pure, toolkit-free function, run ahead of time,
that turns it into a *plan* written in that platform's own nouns and checked in, every
node naming the rule or override that produced it; static artifacts and the running UI
are both made from that plan by code that contains no rules; and overrides are typed,
reasoned patches that live beside the rules they supersede.

## 1. What the proposition gets right

- **Rust, not an external language.** A KDL/XML definition would need its own type
  system for action parameters and re-imports the "new language" threshold that the
  research file records as a main reason model-based UI stayed academic. Kept.
- **Identifiers are Rust types; the definition crate has no platform dependencies.** Kept.
- **One source for both the running UI and the static artifacts.** Kept, and tightened.
- **Some adaptation is inherently run-time** (window width, user toolbar edits). Kept, as
  *conditions* (§3.4), not as rules.

The disagreement: *where the idiom rules run*, *whether their output is ever written
down*, and *where an override lives*. The proposition is silent on the third.

## 2. Where it goes wrong

**2.1 Its two stages cut through the idiom rules, not around them.** Stage 1 says the
realiser decides at run time "is this action a toolbar item, a menu item…". Stage 2 lists
KXMLGUI `.rc` as a build-time artifact. But the `.rc` *is* the answer to "toolbar item or
menu item" on KDE. The same holds for which verbs enter the `.sdef`, which actions get
generated App Intents Swift, which appear under `.desktop` `Actions=`. So the line
between the stages is "which decisions some platform happens to want as a file", and the
rules must run in a host tool, which in a cross-build cannot link the target's toolkit.
Once the rules are pure and toolkit-free for that reason, running them ahead of time for
*every* surface and keeping the output costs nothing extra, and buys everything below.

**2.2 It maximises the unverifiable part.** `CLAUDE.md` says a frontend change is not
done until the app was launched and looked at. Ruling 0003 notes that two frontends
"(macOS, Windows) cannot be run by the agents who build them" and chose the design with
"the larger share of shared code and the smaller share of unverifiable code".
`windows.md` §0: "WinUI 3 cannot be tested without real Windows (Wine does not run it)".
A realiser that both *decides* and *drives* puts the decisions (the folklore-heavy,
judgement-heavy half) behind the one barrier the agents cannot cross. Split them and
every idiom decision for all four platforms is a diffable value in the Linux sandbox;
only the mechanical half needs the real machine, and it now has an oracle: an
accessibility-tree dump can be compared against the plan, mechanically.

**2.3 It rebuilds the failure the research file warns about first.** Myers et al.:
"because heuristics are often involved, the connection between specification and final
result can be quite difficult to understand and control." The research file asks that
idiom rules be "versioned data owned by the adapter … with their source cited — not
constants scattered through code" (§6(b)8), and leaves open whether to require an answer
to "which rule put this action here?" ("nothing in the prior art has one", §6(c)9) and a
mechanical conformance test (§6(c)10). An interpreter gives none of these unless a debug
surface is bolted on per platform. A plan gives all three by being data.

**2.4 "Built by ordinary Rust code" says the wrong thing.** A definition is a fact about
the program, fixed when it is compiled. A builder function says "this is computed", and
ordinary code can read the environment or the clock. `CLAUDE.md`: if two spellings say
different things, use the one that says what you mean. A `const` does not forbid `cfg!`;
F2's defence is the checked-in plan. This is the smallest of my four points, and the
first I would trade.

## 3. The alternative, concretely

### 3.1 Layout and dependency rules

```
crates/
  diogenes-definition/         const DIOGENES: AppDefinition; ActionId, …   deps: none
  diogenes-plan/               MacosPlan, WindowsPlan, KdePlan, GnomePlan;
                               Because, IdiomDecision                       deps: definition
  diogenes-idiom-{macos,windows,kde,gnome}/
      rules.rs  overrides.rs  resolve.rs  emit.rs                           deps: definition, plan
  diogenes-realise-{macos,windows,kde,gnome}/                               deps: definition, plan,
                               executes a plan; holds no rules                    store, the toolkit
xtask/                         `plan --write | --check | --explain <action>`
plans/                         generated, checked in, never edited by hand
  macos/    plan.rs  Diogenes.sdef  Info.plist.in  AppIntents.swift
  windows/  plan.rs  AppxManifest.in.xml  diogenes.idl
  kde/      plan.rs  diogenesui.rc  org.….desktop  org.….metainfo.xml  dbus/*.xml
  gnome/    plan.rs  menus.ui  shortcuts-dialog.ui  org.….gschema.xml
```

Two dependency rules, in the manner of ruling 0008 §2, to be checked from
`cargo metadata`: `diogenes-idiom-*` links no toolkit; `diogenes-realise-*` does not
depend on `diogenes-idiom-*`. A realiser *cannot* make an idiom decision.

`cargo xtask plan` is an ordinary host program, not a `build.rs`: it resolves all four
platforms on any host, so a cross-build runs no generator and copies checked-in files
(App Intents still needs Apple's tools, `macos.md` §4). CI runs `--check`.

### 3.2 Types (shape compiled and run in the sandbox, §8; vocabulary is Motion 02's)

```rust
// ---- diogenes-definition ----------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionId { ExtractSelection, ExtractAll, AddEntries, DeleteSelection, TestArchive }

#[derive(Debug, Clone, Copy)]
pub struct ActionSpec {
    pub id: ActionId,
    pub phrase: Phrase,
    pub importance: Importance,
    pub consequence: Consequence,
    pub enabled_when: PredicateId,     // 0003: reads small state and SelectionSummary only
    pub offered_on: PlatformSet,       // a platform-only facility is *data*, never `cfg`
    pub parameters: &'static [ParameterSpec],
}

/// A value, not a program.
pub const DIOGENES: AppDefinition = AppDefinition {
    component: "diogenes",
    actions: &[
        ActionSpec { id: ActionId::ExtractSelection, importance: Importance::Primary,
                     enabled_when: PredicateId::HasSelection, ..ActionSpec::DEFAULT },
        ActionSpec { id: ActionId::TestArchive, ..ActionSpec::DEFAULT },
        // …
    ],
};
const _: () = DIOGENES.assert_well_formed();   // a duplicate id is a compile error

// ---- diogenes-plan: each platform's own nouns --------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Because {
    Rule     { id: IdiomRuleId, cites: &'static str },
    Override { supersedes: IdiomRuleId, reason: &'static str, cites: &'static str },
    Authored { reason: &'static str },         // a hand-written plan fragment (§3.3)
}

#[derive(Debug)]
pub struct MacosPlan {
    pub main_menu: &'static [MacosMenuPlan],
    pub toolbar: MacosToolbarPlan,     // default + allowed identifiers, visibilityPriority
    pub scripting: MacosScriptingPlan, // → Diogenes.sdef AND the NSScriptCommand class table
    pub document_types: &'static [MacosDocumentTypePlan],          // → Info.plist
}
#[derive(Debug)]
pub struct MacosToolbarItemPlan {
    pub identifier: &'static str,      // stable: the autosaved toolbar configuration outlives a release
    pub action: ActionId,              // a stale plan naming a removed action fails to compile
    pub visibility_priority: i32,
    pub because: Because,
}

// ---- diogenes-idiom-macos: pure; runs on any host ----------------------------------
pub fn resolve_macos(
    definition: &AppDefinition,
    rules: &MacosIdiomRules,           // tables, each row citing its HIG source
    overrides: &[MacosOverride],
) -> Resolved<MacosPlan>;              // plan + Vec<IdiomDecision> + Vec<IdiomDiagnostic>

// ---- diogenes-realise-macos: links AppKit; no rules --------------------------------
pub fn realise_macos(plan: &'static MacosPlan, store: StoreHandle) -> MacosRealisedApp;
```

`plans/<platform>/plan.rs` is a generated `pub static MACOS_PLAN: MacosPlan = …;`: plain
Rust a reviewer can read, no parser at run time, and type-checked against `ActionId`, so
the Crux property the research file asks for (§6(b)12) holds: remove an action and every
stale plan stops compiling.

### 3.3 Overrides, without four definitions

```rust
// diogenes-idiom-macos/src/overrides.rs   (the content is illustrative; the shape is the point)
pub const MACOS_OVERRIDES: &[MacosOverride] = &[
    MacosOverride {
        action: ActionId::TestArchive,
        supersedes: IdiomRuleId("macos.menu.document-verbs-in-file"),
        place: MacosPlacement::Menu { menu: MacosMenuId::Archive, after: Some(ActionId::ExtractAll) },
        reason: "whole-archive verbs get their own menu once there are more than two",
        cites: "<the HIG page or research entry that justifies it>",
    },
];
```

- The central definition names no platform except in `offered_on`.
- An override names the rule it supersedes. If that rule did not fire for that action the
  resolver reports `OverrideDidNotApply`; if the rule would have decided the same,
  `RedundantOverride`. Both fail `--check`. Overrides cannot rot silently.
- `xtask plan` prints the override count per platform against an `OVERRIDE_BUDGET` (a
  documented default, changeable with a reason). A growing count is the measurable form
  of "the vocabulary is missing a concept".
- The ceiling is high: `Because::Authored` lets a whole item, surface or window be a
  hand-written plan fragment. The escape hatch is the plan type itself, so it is typed,
  visible in the same diff, and still not a branch in the definition.

### 3.4 Run-time context is a condition, not a rule

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomePlanCondition { Always, WindowNarrowerThan { sp: u32 } }  // → AdwBreakpoint
```

The plan states *policy*: priorities for `NSToolbarItem.visibilityPriority` and
`CommandBar` overflow, breakpoint variants for libadwaita, the default and allowed sets
that KXMLGUI and `NSToolbar` let the user edit. The realiser evaluates conditions from a
closed enum and hands the rest to the toolkit's own machinery. A context nobody
anticipated is a new variant, which every affected realiser must then match.

## 4. Failure scenarios

**F1 — KDE Plasma: "Test Archive" is added to the definition.** KXMLGUI finds the
candidate `diogenesui.rc` files (the user's copy under `kxmlgui5/` in the writable data
location, system copies, the Qt resource), and takes the one with the highest integer
`version`, by strict `>`, the user's file scanned first. Only when the shipped file wins
does it carry the user's shortcuts and toolbars across. KDE's tutorial: "Change the
'version' attribute of the `<gui>` tag if you changed the .rc file since the last
install". Nothing warns when that is forgotten: the version scan emits no diagnostic and the
user's copy simply wins.

- If the proposition's realiser decides at run time and calls `setXML(string)`:
  `xmlFile()` is empty, `localXMLFile()` returns nothing ("setXMLFile not called at all,
  can't save"), and `KEditToolBar` skips the client. *Configure Toolbars…* cannot edit
  the app's toolbars, which the research file calls "not optional" on KDE. (Writing a
  file at run time and passing its path restores editing and leaves the version problem
  below untouched.)
- If its generator emits the `.rc` (as listed), the KDE rules ran at build time, which
  concedes §2.1, and a stateless generator cannot know that the body changed. Either the
  version is not bumped, and every user who ever edited a toolbar or shortcut keeps a
  stale file that shadows the new one, so "Test Archive" never reaches their Archive
  menu; or the integer moves into the central definition, which is KDE bookkeeping in the
  platform-neutral file. (Deriving it from a release number fixes releases, not review.)
- Under resolved plans `plans/kde/diogenesui.rc` is checked in. `--check` regenerates it;
  a changed body with an unchanged `version` fails, naming the actions that moved, and
  `--write` sets the next integer. The number lives in KDE's artifact, and a KDE reader
  sees `<Action name="archive_test"/>` appear in the pull request.

**F2 — macOS built on Linux: the app disagrees with its own scripting dictionary.**
"Reveal in Finder" is macOS-only. In ordinary Rust the short spelling is
`if cfg!(target_os = "macos") { … }`, and it works in every native build. The
proposition's generator is host code; the Cargo book warns that there `cfg!` and `#[cfg]`
"check the **host** machine … not the **target** platform". I reproduced it: checking a
two-crate workspace for `x86_64-pc-windows-gnu` from Linux, the host-built generator
wrote an artifact with two actions while the target build of the same crate held three.
On macOS the bundle would ship a `.sdef` (and App Intents metadata, which is only
produced at build time) without a verb the binary registers, or with it on another host.
Nothing fails until a user's script does. Under resolved plans the platform is an
argument and never a `cfg`; the `.sdef` and the table from which the realiser registers
its `NSScriptCommand` classes (whose names "must match the sdef exactly", `macos.md`
§3.2) are the same checked-in `MacosScriptingPlan`, so the shipped app cannot disagree
with itself on any host; and the pull request that added the verb shows no change under
`plans/macos/`, which is where a reviewer catches it.

**F3 — Windows 11: an importance changes and nobody can look.** `TestArchive` goes from
`Secondary` to `Primary`. Under the proposition the WinUI realiser's rules move it into
`CommandBar.PrimaryCommands`, and in a narrow window overflow now evicts something else.
Whether that is right is visible only on a Windows machine. Under resolved plans the pull
request carries the diff of all four `plan.rs` files; `--explain test-archive` prints the
rule and its citation per platform; conformance properties (every action reachable from
a keyboard-reachable surface, every toolbar action reachable elsewhere, no destructive
default) are tested on the plans in the sandbox; and the hosted Windows run has one
mechanical job: UI Automation dump equals plan.

## 5. Why not the listed alternatives as they stand

External language: §1. Hand-written views: VISION asks for the UI "defined centrally and
adapted", and the research file records parity drift between Transmission's front ends. Pure code generation:
generated imperative toolkit code is unreadable as a decision record and proc-macro
output is not a declaration tooling can show. Resolved plans keep that alternative's
virtue (decisions visible, no interpreter) and generate *data*.

## 6. Costs, stated plainly

- **Four plan vocabularies become public types.** The research file calls a concrete-UI
  layer "baggage" because it "would be a second abstract layer". A plan is not that
  layer: it is not toolkit-independent and shares nothing across platforms. It is the
  final UI's structure written down, which every design computes and the proposition
  throws away.
- **Checked-in generated files** conflict when agents work concurrently. Resolution is
  regeneration, as with a lockfile; it is still noise.
- **Conditions must be anticipated**; an interpreter could simply read a new context.
- **`const` is austere**: slices and `..DEFAULT`, no `Vec`, no closures.
- It does nothing for content-area layout or behavioural depth, where SwiftUI actually
  fails. Neither does the proposition; that is Motion 02.

## 7. What I ask the judge to rule

1. **Form:** as proposed, plus: the definition is a `const` value and names platforms
   only in `offered_on`.
2. **Time:** idiom rules are pure and toolkit-free, run ahead of time by `xtask`, and
   their per-platform plans are checked in. Static artifacts and the running UI are both
   derived from the plan. At run time a realiser evaluates conditions, never rules; the
   dependency rule in §3.1 enforces it.
3. **Overrides:** §3.3.
4. If run-time interpretation is kept regardless, the minimum to salvage: rules pure and
   toolkit-free, their output snapshot-tested for all four platforms in the sandbox.

No conflict with 0003 (a realiser still supplies D9's set; predicates stay central) or
0008 (how a prompt is presented becomes a plan table). Revisit if actions can arrive at
run time (plugins): the resolver is toolkit-free, so linking it into the app then is a
dependency-rule change, not a redesign.

## 8. Sources and what was checked (2026-12-24)

- **KXMLGUI** (`master`, read raw): version scan and carry-over,
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kxmlguiversionhandler.cpp>
  (candidate order: `QStandardPaths` lists the writable location first,
  <https://doc.qt.io/qt-6/qstandardpaths.html>);
  `localXMLFile()`, `setXMLFile()`,
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kxmlguiclient.cpp>;
  `KEditToolBar` skipping clients with an empty `xmlFile()`,
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kedittoolbar.cpp>; shortcuts
  written to the local file, `…/src/kactioncollection.cpp`. Tutorial quotation:
  <https://develop.kde.org/docs/getting-started/kxmlgui/using_actions/> (Markdown source
  on invent.kde.org). Not run against a live Plasma session.
- **Cargo:** <https://doc.rust-lang.org/cargo/reference/build-scripts.html>, warning under
  "Inputs to the Build Script" (read raw). **AppKit:** autosaved toolbar configuration,
  <https://developer.apple.com/documentation/appkit/nstoolbar/autosavesconfiguration>.
- **GNOME static resources** (why `menus.ui` and `shortcuts-dialog.ui` are plan outputs;
  both can also be built in code): <https://docs.gtk.org/gtk4/class.Application.html>,
  <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.Application.html>.
- **Myers, Hudson & Pausch** and every "research file" reference:
  `docs/research/abstract-ui-prior-art.md` §1.2, §1.4, §2.4, §6;
  <https://www.cs.cmu.edu/~amulet/papers/futureofhci.pdf>. macOS and Windows statements:
  `docs/research/macos.md` §3–4, `docs/research/windows.md` §0.
- **Experiment 1** (rustc 1.97.0, Linux x86-64):
  `/tmp/claude-0/s/696068242576/scratchpad/litigation/m01against/exp`,
  `cargo check --target x86_64-pc-windows-gnu`. The build script, linking the definition
  crate as a build-dependency, wrote `[ExtractSelection, TestArchive]`; a `const`
  assertion in the target build that the same crate sees three actions passed. The
  Windows binary was not run (no Wine here).
- **Experiment 2:** `…/m01against/exp2/sketch.rs`, `rustc --edition 2021`. A `const`
  definition with compile-time validation, a pure `resolve_macos` with one override and
  `Because` on every node, and a `resolve_kde` plus `.rc` emitter, compiled and run on
  Linux; it printed the macOS plan and a KXMLGUI document. The scratch directory may not
  survive.
- **Not verified:** any plan executed against a real toolkit; whether a WinUI or AppKit
  accessibility dump is regular enough to diff against a plan without per-control
  special cases.
