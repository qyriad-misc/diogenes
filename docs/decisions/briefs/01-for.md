# Brief 01 — FOR the proposition (form of the central definition, and when it is adapted)

**Summary.** The central definition should be a plain Rust *value* with no closures in it,
built by ordinary Rust in a crate with no platform dependencies, because that is the only
form in which "what is declared" and "what handles it" are the same names in the same
language, and the only form every consumer (four realisers, the artifact generator, the
tests) can link with no translator in between. Adaptation is two-stage because two parties
ask about the definition at two times: the operating system asks *before launch* through
files, and the toolkit asks *while running* through delegates, validation calls,
breakpoints and the user's own customisation. Sharpened so that each
platform's idiom rules are a pure, toolkit-free function from the definition to an
inspectable *plan*, the proposition also answers the genre's classic failure
(unpredictability) and lets the two frontends nobody here can run be checked on Linux.

Record on 2026-12-24: rulings 0003 and 0008 bind; `kde.md` and `gnome.md` do not exist yet.

## 1. What I changed in the proposition, and why

1. **The realiser is split into *idiom* and *realise*.** The motion's generator "links the
   same definition", but KXMLGUI's `.rc` is not a function of the definition alone: which
   menu `extract` sits in is a *KDE idiom decision*. So idiom rules must be linkable without
   Qt. Each platform gets a toolkit-free crate exporting
   `fn kde_plan(&AppDefinition, &KdeContext) -> KdePlan`; the realiser materialises the
   plan, and the generator serialises parts of it to files. This is not CAMELEON's
   "concrete UI" level, which the research calls baggage (prior-art §1.4): the four plans
   are different types in each platform's own nouns, sharing only `ActionId` and `IdiomRule`.
2. **Identifiers are closed enums owned by the app; `ActionId` is their wire name.** 0003
   fixes `Intent::ActionInvoked { action: ActionId, .. }`. Realisers keep that erased
   identity. At the typed edge, declaring and handling are both exhaustive `match`es over
   one enum. That is Crux's property that a new capability fails to compile until it is
   handled (prior-art §6(b)12), with no foreign-language boundary.
3. **No closures in the definition.** Enablement refers to a declared `Observable<bool>`
   (0003 D7.1); handlers live in `update`. The definition is therefore `Debug`, dumpable,
   diffable, and linkable into a generator that contains no app logic.
4. **Platform is a value, never a `cfg`.** Cargo warns that `cfg!` and `#[cfg]` in a build
   script "check the host machine (where the build script runs), not the target platform
   you’re compiling for" [C1]; the same is true of any host-side generator. A definition
   varying by `cfg(target_os)` could not be evaluated for macOS on Linux.
5. **Overrides are typed deltas on a plan, with a reason, checked for staleness** (§6).

## 2. The principle

**A definition is a value; everything else is a function of it.** Its consumers (four
realisers, the generator, conformance tests, `update`) are all Rust. A value in the
language of its consumers needs no parser, no schema, no generated mirror types, and no
second place where a name can be misspelt.

**Adaptation time is decided by who asks, not by taste.**

| Asked before launch, by another process, through a file | Asked while running, by the toolkit |
|---|---|
| `Info.plist` document types; the `.sdef` named by `OSAScriptingDefinition`; `Metadata.appintents` (macos.md §2.4, §3.1, §4.1) | `validateUserInterfaceItem(_:)`; `NSToolbarDelegate` is *asked* for default and allowed identifiers and for the item for an identifier [A1]; the user customises the toolbar |
| Package manifest: App Actions, the modern context menu and the execution alias need package identity (windows.md §4.3) | `CommandBar` moves primary commands to overflow "at breakpoints" (prior-art §5.1) |
| GSettings: a missing schema is `g_error("Settings schema '%s' is not installed")`, a key outside it "a programmer error" [G1]. D-Bus activation needs a service "activatable at the well-known name" matching the desktop file [F1] | `GAction` enablement; libadwaita breakpoints |
| KXMLGUI finds the `.rc` in `DATADIR/kxmlgui5/<component>/` or the Qt resource `:/kxmlgui5/<component>/` [K1] | KXMLGUI merges the user's edited copy; Configure Toolbars is standard in every KDE app (prior-art §2.4) |

Neither column can be moved into the other. What remains to choose is (a) Rust or a
foreign language as the source, and (b) an interpreter over data or generated code for the
right-hand column. §7 argues both.

**Three of the four native command systems already interpret placement data at run time.**
KXMLGUI builds menus from XML that names actions; GTK builds them from a `GMenuModel`;
`NSToolbar` builds itself from identifiers its delegate supplies. A run-time realiser
*participates in the toolkit's object model* (prior-art §6(a)14, the Ghostty lesson).

## 3. What it implies: crates and types

Names are provisional on Motion 09; platform-prefixed names are the canonical declarations.

```
diogenes-ui-model/        vocabulary. std only. No cfg(target_os); std::env and std::fs
                          denied in the manner of 0003 D2.6.
diogenes-idiom-{macos,windows,kde,gnome}/
                          toolkit-free: rule tables, <P>Context, <P>Plan, <P>Override,
                          and that platform's static emitters (plan/definition -> text).
diogenes-realise-{macos,windows,kde,gnome}/
                          the only crates that link a toolkit. Plan + StoreHandle -> widgets.
archiver-definition/      the app: its enums and `pub fn definition() -> AppDefinition`.
xtask/                    gen | gen --check | idiom explain <platform> <action> | idiom report
```

```rust
// diogenes-ui-model
pub trait ActionKey: Copy + Eq + Debug + 'static {
    const ALL: &'static [Self];
    fn id(self) -> ActionId;                  // 0003's identity: stable, appears in files
    fn declare(self) -> ActionDeclaration;    // an exhaustive match, in the app crate
}

#[derive(Debug, Clone)]
pub struct ActionDeclaration {
    pub id: ActionId,
    pub role: ActionRole,                     // Standard(StandardAction) | Custom { phrase, icon }
    pub importance: Importance,
    pub group: SemanticGroup,
    pub needs: ActionNeeds,                   // Nothing | MoreInput | Confirmation
    pub consequence: ActionConsequence,
    pub enabled_when: Observable<bool>,       // a declared store key; never a closure
    pub verb: Option<VerbDeclaration>,        // term, typed parameters, AppleEventCode, …
}

#[derive(Debug, Clone, Copy)]
pub struct Setting<T: SettingValue> { pub id: SettingId, value: PhantomData<T> }

// diogenes-idiom-gnome   (no GTK in its dependency closure)
pub fn gnome_plan(definition: &AppDefinition, context: &GnomeContext) -> GnomePlan;

#[derive(Debug, Clone)]
pub struct GnomePlacement { pub action: ActionId, pub surface: GnomeSurface,
                            pub label: GnomeLabel, pub because: IdiomRule }

/// Why. `source` is a URL or "verified by experiment: <what was run>".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdiomRule { pub id: &'static str, pub source: &'static str }
```

`because` answers prior-art §6(c)9 ("which rule put this action here?"; "nothing in the
prior art has one"). Rules are tables of documented defaults, like 0003's `StoreTuning`,
each row carrying its citation, so a moved target (prior-art §6(b)8) is a one-row diff.

## 4. Worked example: "Extract"

Declared once:

```rust
ArchiverAction::Extract => ActionDeclaration {
    role: ActionRole::Custom { phrase: phrase!("extract"), icon: SemanticIcon::Extract },
    importance: Importance::Primary,
    group: SemanticGroup::SelectionOperations,
    needs: ActionNeeds::MoreInput,                     // a destination
    enabled_when: observables::ARCHIVE_IS_LISTED,
    verb: Some(verb::<ExtractArguments>("extract", AppleEventCode(*b"DiogExtr"))),
    ..ActionDeclaration::new(self.id())
},
```

and handled once, in `update`: `ArchiverAction::Extract => vec![Effect::Prompt(..)]`, leading
to a 0008 `Extract` job. Delete either arm and the build fails (E0004; §9).

| | Build time (generator on the build host; platform is an argument) | Run time (realiser, from the same plan) |
|---|---|---|
| **macOS** | `<command name="extract" code="DiogExtr">` in the `.sdef`. Its `<cocoa class>` string comes from the function the realiser uses to register its `define_class!` class, so the two cannot disagree (the hazard in macos.md §3.2). A generated Swift struct whose `perform()` calls an exported C-ABI symbol where Xcode exists; a diagnostic where it does not (macos.md §4.2–4.3). | A menu-bar item (the HIG wants every toolbar item there too) and an `NSToolbarItem` returned from `toolbar(_:itemForItemIdentifier:willBeInsertedIntoToolbar:)`. Default identifiers and `visibilityPriority` follow `Importance`. Validation pulls `store.read(enabled_when)`. |
| **Windows** | App Action definition JSON and package-manifest entry; the DISPID table for `Diogenes.Application.Extract` (windows.md §4.2–4.3). | An `AppBarButton` in `CommandBar.PrimaryCommands`, in importance order; overflow is the control's own. Enablement pushed from `StoreTurn::changed`. |
| **KDE** | `<Action name="extract"/>` under a menu and `mainToolBar` in `diogenesui.rc`. `xtask gen` bumps the `version` attribute when the content changes: KXMLGUI picks the highest version among installed and user files and carries the user's toolbars and action properties into a newer installed one [K2]. D-Bus introspection XML and `.service`. | A `QAction` named `extract` in the `KActionCollection`. KXMLGUI places it, merged with `ui_standards.rc`; the user's Configure Toolbars edits win. |
| **GNOME** | `.desktop` with `DBusActivatable=true` and the matching `.service` [F1]. | `gio::SimpleAction` `win.extract`; a header-bar button at the start (prior-art §5.1); label "Extract…" because GNOME's ellipsis rule keys on `needs != Nothing` (§5.4). GApplication's "actions are also exported on the session bus" [G2]. |

The KDE row is why build time cannot be dropped even for *UI*: KXMLGUI's header warns, of
supplying a document in memory, that "Many code paths lead to reloading from the XML file
on disk. And editing toolbars requires that the result is written to disk anyway" [K1].
The macOS row is why run time cannot be dropped: AppKit asks what the toolbar holds, and
the user may have changed the answer.

## 5. Worked example: the "smart extract" setting and the Settings command

```rust
pub const SMART_EXTRACT: Setting<bool> = Setting::new("smart-extract");
// core:        if settings.get(SMART_EXTRACT) { … }   // type checked; key cannot be misspelt
// definition:  StandardAction::Preferences            // and nothing else about the command
```

| | Build time | Run time: the command (prior-art §5.2) | Run time: the scene (§5.2) |
|---|---|---|---|
| **macOS** | nothing demanded (unverified) | "Settings…", App menu, ⌘, | separate window, toolbar of panes |
| **Windows** | nothing demanded (unverified) | "Settings", no ellipsis, no standard shortcut; last navigation item or end of overflow | in-window page |
| **GNOME** | `gschema.xml`, compiled and installed, or the process aborts [G1] | "Preferences", primary menu, Ctrl+, | preferences window modal to the main one |
| **KDE** | nothing demanded (unverified) | `KStandardAction` `options_configure`: "&Configure %1…", in the Settings menu of `ui_standards.rc` [K3]; Ctrl+Shift+, | configuration pages; Switch if instant-apply, CheckBox otherwise |

Four labels, three shortcuts and one absence, four containers; the app wrote one enum
variant and one constant. A static artifact is emitted only where a platform *demands* one.

## 6. Overrides, without four definitions

There is one inventory. Platforms may differ only in *arrangement*, in four layers:

0. **Catalog and closed-role tables** (standard actions, dialog button roles). Nothing to
   override; "the one adaptation mechanism with decades of quiet success" (prior-art §6(a)4).
1. **Shared hints**: `Importance`, `SemanticGroup`, `ActionNeeds`, `ActionConsequence`.
2. **Typed per-platform deltas**, kept beside the definition in the app crate, in that
   platform's plan nouns (the idiom crates that define them are toolkit-free):

   ```rust
   overrides.gnome.push(GnomeOverride::Move {
       action: ArchiverAction::AddFiles.id(),
       from: GnomeSurface::HeaderStart, to: GnomeSurface::HeaderEnd,
       reason: "<why the rule is wrong here; cite the first-party app that shows it>",
   });
   ```

   A delta can move, relabel or withhold a declared thing on one surface; it cannot declare
   an action, setting or verb. It names the placement it disagrees with, so when the rule
   later agrees it is reported as stale (as `#[expect]` is for lints). Conformance
   properties (every action reachable on the platform's complete surface; a destructive
   action never the default) are checked after it, so an override cannot break them quietly.
3. **Hand-written regions.** Where prior art for semantic description is thin (content
   layout, prior-art §6(c)4), a scene slot is filled by platform code in the realiser, as
   0003 D9 already requires for collection adapters. The slot is still declared centrally.

`xtask idiom report` counts overrides per platform. That number is the experiment's
instrument: if it approaches the number of actions, the vocabulary (Motion 02) is wrong.

## 7. Objections

**"An external declarative language is neutral and diffable, and toolkits get the files
their tooling expects."** Neutrality has no consumer: every reader of the definition is
Rust. Diffability comes from committed snapshots of each platform's plan and artifacts
(`xtask gen --check` fails CI on drift), so review sees "Extract moved to overflow on
GNOME" as a diff of data. The toolkit-files premise fails on half the platforms: a
`.xib` needs `ibtool`, which is Xcode-only (macos.md §2.4), and a Rust WinUI app has no
XAML compiler, only `XamlReader::Load` strings at run time (windows.md §2.2–2.3). Where a
toolkit does demand a file (KXMLGUI), the proposition emits it. A new language is the cost
the field names first: "Programmers must also learn a new language for specifying the
models, which raises the threshold of use" (Myers et al., prior-art §1.2). And a DSL must
still reach Rust handlers, by strings or by generated Rust declared in `OUT_DIR`, which is
the "Compilers and editors display the declaration" problem CLAUDE.md names.

**"Generate code only: idiom decisions are visible as code, and there is no interpreter to
debug."** The run-time questions of §2 remain, so the generated code contains the rules
anyway, now written as templates and debugged by reading expansions. A procedural macro's
output is a token stream that replaces its invocation [R1]; `.sdef`, `.desktop` and `.rc`
are not Rust tokens, so a data-linking generator is needed regardless, and once the
definition exists as data, interpreting it is the design with one fewer artifact. A plan
with a `because` on every row shows idiom decisions better than emitted widget calls do.

**"Idiom is design work; share view-models and write each view by hand."** This is the
proven route (Transmission, HandBrake, Ghostty; prior-art §3). It is also the outcome the
owner's brief hopes to avoid ("ideally … the abstract UI as a whole is defined centrally
and adapted to each platform"); it invites parity drift (prior-art §6(b)12); and it still
needs the central inventory for the sdef, D-Bus, COM and App Intents surfaces, at which
point hand-written menus duplicate it. The proposition keeps
hand-writing where it is strong (layer 3) and declines it where all four platforms already
share the abstraction (the command; prior-art §2.1).

**"Model-based UI failed on unpredictability."** It failed with solvers, text heuristics
and XML rule languages; generation worked where "conventions were supplied as named
templates rather than inferred" (prior-art §1.3). Here: tables, not solvers; provenance
on every decision; snapshots; overrides at three granularities.

**"Ordinary Rust can do anything, so the definition will rot into a program."**
`definition()` takes no arguments, its crate is denied the environment and the file
system, and its result is compared against a committed snapshot.

## 8. Costs, and why they are worth paying

- **Four generic realisers are harder to write than four bespoke views.** The first
  platform will be slower than hand-writing it.
- **No vendor designers or previews**, and a definition change is a recompile.
- **A plan type per platform**, to be kept from growing into a shared second abstraction
  (prior-art §6(b)9): plans share only `ActionId` and `IdiomRule`.
- **Two stages can disagree** when an install is stale. Mitigation: a definition digest in
  each artifact and the binary; a mismatch at startup is a diagnostic naming the file.
- **Generated App Intents Swift** needs Xcode on a Mac; elsewhere it degrades with a message.
- **Startup cost of interpretation is unmeasured**; time it in the first realiser.

They are worth paying because the alternatives cost what the project exists to avoid: a
second language, or four UIs kept in step by hand.

## 9. Evidence

Verified by experiment, 2026-12-24, rustc 1.97.0, Linux sandbox, no toolkit:
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m01for/exp/main.rs` (one file, about
390 lines; the scratch directory may not survive).
`rustc --edition 2024 -O main.rs && ./main out`:

- one definition evaluated for all four platforms on one host, printing a placement table
  with the rule id behind every row. The rules are **toy rules**, not the real tables,
  and nothing was shown in any toolkit;
- a KXMLGUI `.rc`, a `.desktop`, a GSettings schema and an sdef fragment emitted from the
  same value. `xmllint --noout` accepts the `.rc` and sdef as well-formed;
  `glib-compile-schemas --strict --dry-run out` accepts the schema;
- a live override changed one GNOME placement; a stale one produced a diagnostic naming
  the action, both surfaces and the reason given;
- `rustc --cfg unhandled_action main.rs` (an enum variant with no handler arm) fails with
  ``error[E0004]: non-exhaustive patterns: `archiver::ArchiverAction::Rename` not covered``.

Not verified: any realiser; the version scheme against real KXMLGUI; the sdef against
Cocoa Scripting; that KConfig, `NSUserDefaults` and Windows app data demand no static file.

**Rulings.** No conflict. 0003's `ActionId`, centrally declared `Observable<T>` keys and
"never a closure" are assumed here, and the idiom/realise split extends 0003's own
reasoning (shared logic tested headless on Linux; less unverifiable code on macOS and
Windows) from state to placement. 0008's jobs and prompts stay nouns of the definition.

## Sources

Read raw today unless marked.

- [K1] `KXMLGUIClient` header, doc comments on `setXMLFile` and `setDOMDocument`:
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kxmlguiclient.h>
- [K2] `KXmlGuiVersionHandler` constructor:
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kxmlguiversionhandler.cpp>
- [K3] <https://raw.githubusercontent.com/KDE/kconfig/master/src/gui/kstandardactions_p.h>,
  <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/ui_standards.rc>
- [G1] `g_error` calls and "programmer error" doc comments:
  <https://raw.githubusercontent.com/GNOME/glib/main/gio/gsettings.c>
- [G2] class doc comment: <https://raw.githubusercontent.com/GNOME/glib/main/gio/gapplication.c>
- [F1] Desktop Entry Specification, "D-Bus Activation":
  <https://specifications.freedesktop.org/desktop-entry-spec/latest/dbus.html>
- [A1] `NSToolbarDelegate` (documentation JSON):
  <https://developer.apple.com/tutorials/data/documentation/appkit/nstoolbardelegate.json>
- [C1] Cargo reference, "Build Scripts", warning under "Inputs to the Build Script":
  <https://doc.rust-lang.org/cargo/reference/build-scripts.html>
- [R1] Rust Reference, "Procedural Macros":
  <https://doc.rust-lang.org/reference/procedural-macros.html>
- Research files, cited by section and not re-verified beyond the sources above:
  `docs/research/abstract-ui-prior-art.md`, `docs/research/macos.md`,
  `docs/research/windows.md`.
