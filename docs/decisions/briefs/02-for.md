# Brief 02 — FOR the proposition (the vocabulary of the abstraction)

**Summary.** The central definition should state *facts about the application* (what can be
done, to what, how much it matters, what it destroys, what must be asked, what is shown) in a
closed, typed vocabulary with scene archetypes, because every axis on which the four HIGs
disagree is one a widget or layout vocabulary makes the author decide once, wrongly, for three
platforms. Sharpened with a **pure, toolkit-free idiom planner per platform whose output names
the rule behind every decision**, the genre's classic failure (unpredictability) becomes a
reviewable test artefact, checkable for macOS and Windows in the Linux sandbox. The costs are
real (an app-shaped library, four rule tables, an archetype set a second app will bend), and
they are the experiment `VISION.md` asks for, not overhead on the way to it.

Record on 2026-12-24: rulings 0003 and 0008 bind. `docs/research/kde.md` did not exist, so
KDE facts come from `abstract-ui-prior-art.md` (cited *PA §n*, with its keys such as
`[G-header]`) and from Ark's source, fetched today. My own fetches are under "Sources".

## 1. What I changed in the proposition, and why

1. **Plan, then realise.** Each platform gets a pure function
   `plan(definition, context) -> RealisationPlan` in a crate with no toolkit dependency. Every
   decision carries a rule id and its source. The realiser executes the plan and decides
   nothing. *Why:* nothing in the prior art can answer "which rule put this action here?"
   (PA §6(c)9), and that question is the Myers critique (PA §1.2).
2. **No "confirm" prompt.** An action states its `ActionConsequence`; whether a question
   exists at all is the platform's decision. *Why:* "A central definition that says 'ask for
   confirmation' has already chosen the wrong idiom for two platforms" (PA §5.5).
3. **Actions take typed parameters; a prompt is how a missing one is gathered.** *Why:* this
   is the invoke/execute split (PA §2.4), and it makes the automation model the *same*
   registry and not a parallel one.
4. **Archetypes are structs of typed slots, closed for apps and open for the library**, each
   with a `BespokeRegion` trapdoor. *Why:* the missing trapdoor, not the semantic layer, is
   what SwiftUI's critics complain about (PA §2.2).
5. Smaller: a standard role may be "not an idiom here" (Windows has no standard Preferences
   or Quit, PA §2.1; GNOME has no Quit *item*, `[G-menus]`); labels are phrases, not strings
   (PA §5.4); overrides must give a reason; job prompts are 0008's `JobPromptQuestion`,
   embedded and not re-declared.

## 2. The principle

A vocabulary is right when the things it forces the author to say are the things only the
author knows, and the things it leaves unsaid are the things only a platform knows.

Only the author knows that *Extract* is what the window is for, that deleting from an archive
cannot be undone, that an entry has a size, that activating an entry means "open it". Only
the platform knows that the menu bar must list every command (`[A-menubar]`), that a header
bar takes "a small number of controls" (`[G-header]`), that selection mode pays at three or
more selection actions (`[G-selection]`), that Cancel comes first (`[G-dialogs]`) or last
(`[W-dialogs]`), that a utility pane toggles with F9 [S5].

An abstract widget tree asks the author for containment and control type: platform
knowledge. A layout-intent model asks for regions and breakpoints: platform knowledge. A
thinner model does not ask about windows at all, so the answers are written four times. The
owner's own example sets the level: "whether some action becomes a *button* at all versus
some other control might be different". What survives that sentence is the action and the
fact, never the control.

The platforms agree where it counts. All four have a native command mechanism (PA §2.1; on
AppKit it is target–action plus validation, not an object). And at the scene level their own
toolkits are archetype-shaped: `AdwAboutDialog` is a bag of properties [S2];
`KAboutApplicationDialog` is constructed from a `KAboutData` [S8];
`orderFrontStandardAboutPanel(options:)` takes a dictionary [S9]; `AdwPreferencesDialog`
"presents an application's preferences gathered into pages and groups" and makes them
searchable [S3]; `KConfigDialog` is built over a `KCoreConfigSkeleton` [S8]. A tree of
abstract containers reaches none of these; a schema reaches all of them.

## 3. The types

```rust
// crate diogenes-vocabulary: no platform dependencies. Every type is Debug.

/// The whole primitive set. Nothing else is central.
#[derive(Debug)]
pub struct AppDefinition {
    pub actions: Vec<ActionDefinition>,
    pub groups: Vec<ActionGroupDefinition>,   // document lifecycle, selection operations, ...
    pub scenes: Vec<SceneDefinition>,
    pub settings: SettingsSchema,             // keys, types, defaults, grouping
    pub automation: AutomationModel,          // application -> documents -> entries; verbs ARE actions
}

#[derive(Debug)]
pub struct ActionDefinition {
    pub id: ActionId,
    pub naming: ActionNaming,
    pub scope: ActionScope,                // Application | Document | Selection
    pub kind: ActionKind,                  // Command | Toggle(Observable<bool>) | Choice(..)
    pub importance: ActionImportance,
    pub group: ActionGroupId,              // what it is ABOUT; never "which menu"
    pub parameters: Vec<ActionParameter>,  // typed: what a script passes, what a prompt gathers
    pub continuation: ActionContinuation,  // ActsImmediately | GathersInput | OpensView
    pub consequence: ActionConsequence,
    pub enabled_when: EnablementPredicate, // small state + SelectionSummary only (0003 D2.4)
    pub overrides: Vec<ActionOverride>,    // additive; each names a platform and a reason
}

#[derive(Debug)]
pub enum ActionNaming {
    /// The platform supplies label, icon, shortcut and position, or says this role is not
    /// an idiom there.
    Standard(StandardActionRole),
    Named { phrase: ActionPhrase, icon: SemanticIcon, shortcut: Option<ShortcutIntent> },
}

#[derive(Debug)]
pub enum ActionImportance {
    /// A user would be surprised to have to open anything to find it.
    Primary,
    /// Used often, but the window makes sense without it on show.
    Secondary,
    /// Must be reachable; need not be visible.
    Tertiary,
}

#[derive(Debug)]
pub enum ActionConsequence { Benign, Destructive { reversal: Reversal } }
#[derive(Debug)]
pub enum Reversal { Undoable { by: ActionId }, RecoverableFromTrash, Irreversible }

#[derive(Debug)]
pub enum SceneDefinition {                 // realisers match exhaustively: parity by compile error
    DocumentBrowser(DocumentBrowserScene),
    Settings(SettingsScene),               // pages and groups over the SettingsSchema
    About(AboutFacts),
    Progress(ProgressScene),               // what a job says about itself (0008 §6: a view)
}

#[derive(Debug)]
pub struct DocumentBrowserScene {
    pub collection: CollectionDefinition,
    pub navigation: Option<NavigationSlot>,   // HierarchyOfTheCollection | Locations
    pub inspector: Option<InspectorSlot>,     // labelled typed facts about the selection
    pub empty_states: EmptyStates,            // no document | empty document | nothing matches
    pub bespoke: Vec<BespokeRegion>,          // the trapdoor: named here, hand-written per platform
}

#[derive(Debug)]
pub struct CollectionDefinition {
    pub id: CollectionId,
    pub shape: CollectionShape,               // Flat | Hierarchical
    pub columns: Vec<ColumnDefinition>,       // phrase, CellValue type, sort key, summable
    pub activation: ActionId,                 // what "open" means; the gesture is the platform's
    pub drag_out: Option<DragOutSemantics>,   // EntriesAsPromisedFiles
    pub drop_in: Option<DropInSemantics>,     // FilesInvoke(ActionId)
}

#[derive(Debug)]
pub enum PromptQuestion {
    ChooseDestination { for_parameter: ActionParameterId, options: Vec<PromptOption> },
    ChooseSources     { for_parameter: ActionParameterId, kinds: SourceKinds },
    NameSomething     { for_parameter: ActionParameterId, rule: NameRule },
    Job(JobPromptQuestion),                   // Conflict | Password | EntryFailed, from 0008
}
```

```rust
// crates diogenes-idiom-{macos,windows,gnome,kde}: pure Rust, build and test on every host.
pub fn plan_gnome(definition: &AppDefinition, context: &ContextOfUse) -> GnomeRealisationPlan;

#[derive(Debug, Serialize)]
pub struct IdiomDecision<Surface> {
    pub subject: DefinitionRef,             // an action, column, prompt or slot
    pub surface: Surface,                   // GnomeSurface::HeaderBarStart, ...
    pub rule: IdiomRuleId,                  // "gnome.selection-mode.when>=3-actions"
    pub source: &'static str,               // HIG URL or research anchor
    pub overridden_from: Option<Surface>,   // what the rule alone would have done
}
```

`ContextOfUse` is window width class, input modality, platform version and the user settings
a rule reads (KDE's click policy), per PA §1.4.

## 4. Worked examples

### 4.1 "Extract"

Declared once: `Named { phrase: "extract" }`, `Document` scope, `Primary`, group
`document-lifecycle`, parameters `destination: Directory` and `entries: SelectionOrAll`,
`GathersInput`, `Benign`.

| | Where it goes | How `destination` is gathered | Where the job shows (0008 §6) |
|---|---|---|---|
| macOS | Menu bar always; toolbar default set [S10]; `visibilityPriority` from importance, so the system's overflow takes lesser items first (PA §2.1, `[A-toolbars]`) | `NSOpenPanel` as a sheet on the document window; prompt options in an accessory view (`macos.md` §1.3, §1.4) | `NSProgress` published on the destination, Dock tile, in-window bar |
| Windows | `CommandBar.PrimaryCommands`, in importance order (`[W-cmdbar]`) | folder picker (`windows.md` §1.2) | in-window `ProgressBar`, `ITaskbarList3`, app notification when unfocused |
| GNOME | header bar start (`[G-header]`) | `GtkFileDialog` folder selection, portal-backed when sandboxed (`gnome.md` §1.2) | inline bar; `GNotification` when unfocused; no progress window (`gnome.md` §1.3) |
| KDE | merged into the menubar skeleton by group; main toolbar | Ark's shape: an extraction dialog, and a menu of recent destinations attached to the Extract action ("Quick Extract To…") [S1] | shim `KJob` on Plasma's tracker *and* a status-bar tracker, as Ark does (`part.cpp`, `registerJob`) [S1] |

Each platform renders the label by its own casing, mnemonic and ellipsis rules; the ellipsis
rules key on different facts (PA §5.4), hence three `ActionContinuation` values and not a
boolean. The same definition is the verb `extract(destination, entries)` on AppleScript,
D-Bus and COM; a script supplies the parameters, so no prompt is raised and the job runs
`JobPromptRoute::Unattended` (0008).

Ark's own `ark_part.rc` places actions by `group="archive_edit"` into `<DefineGroup>` points
of a skeleton [S1]: "semantic groups, not menus" is what the KDE realiser must emit anyway.

### 4.2 "Delete the selected entries"

Declared once: `Standard(StandardActionRole::Delete)`, `Selection` scope, `Secondary`,
`Destructive { reversal: Irreversible }` (rewriting an archive has no undo in v1).

- **macOS.** Irreversible, so an alert "in case they initiated the action accidentally", as a
  sheet on the document window (`macos.md` §1.3). But the user *chose* Delete, and for that
  case the HIG says the confirming button does **not** take the destructive style and Return
  may confirm it (its example is Empty Trash); the style is for destruction "people didn't
  deliberately choose" [S6]. A dialog vocabulary with a "destructive button" role gets this
  wrong; one that knows the question was derived from the invoked action can get it right.
- **Windows.** "For actions that can't be undone and have major consequences … a
  confirmation dialog": `ContentDialog`, do-it leftmost, safe choice rightmost and on Esc
  (`[W-cmd]`, `[W-dialogs]`).
- **GNOME.** Confirm only because undo is impossible: `AdwAlertDialog`, cancel first, the
  response given `ADW_RESPONSE_DESTRUCTIVE`, Return not bound to it (`[G-dialogs]`, [S4]).
  Three or more selection actions exist, so the planner's rule makes the collection eligible
  for selection mode with an action bar (`[G-selection]`).
- **KDE.** `KMessageBox` with `KStandardGuiItem::del()` and `Dangerous`. This is literally
  what Ark does, text included: "Deleting this file is not undoable." [S1]

Now change one field. If staged edits later make this `Undoable { by: undo_delete }`, then
with no other edit to the definition: macOS shows no alert and names the action under Edit ▸
Undo (`[A-alerts]`, `[A-undo]`); GNOME deletes at once and raises a toast with Undo
(`[G-toasts]`); KDE offers a non-modal inline undo (`[K-simple]`); Windows drops the dialog
for an undo command (`[W-cmd]`). A vocabulary whose primitive was "confirmation dialog", or a
tree with a dialog node in it, needs four rewrites for the same change.

### 4.3 The window itself

`DocumentBrowser` with a `Hierarchical` collection, a navigation slot and an inspector.
Ruling 0003 has *already* found that this is not one widget: until experiments say otherwise,
Windows presents folder-at-a-time in a `ListView`, macOS uses `NSTableView` when flat and
`NSOutlineView` only when hierarchical, KDE drives a `QAbstractItemModel` (0003 D9, Deferred
2 and 5). A vocabulary in which the author writes "tree view here" sits badly with that; one
that says "this collection is hierarchical" and leaves presentation to the platform is what
the ruling assumes.

The inspector slot becomes `NSSplitViewItem(inspectorWithViewController:)` with the system's
standard width [S7]; a GNOME utility pane on the trailing side ("subordinate to the main
view"), overlaying when narrow, toggled by F9 [S5]; on KDE a splitter panel with a "Show
Information Panel" toggle, as in Ark [S1]. (The Windows rule I have not sourced.) The author
wrote none of those words. With `HSplit(collection, panel)` the author would have written all
of them, once, for one platform.

## 5. How the author finds out, and stays in control

1. **`explain`.** A tool links the definition and the four idiom crates and prints each plan.
   From my throwaway (see "What I ran"), GNOME:
   `delete-entries -> SelectionActionBar because gnome.selection-mode.when>=3-actions [G-selection]`.
2. **Golden plans.** Each platform's plan for the real app is a checked-in file. A changed
   rule or definition is a reviewable diff for all four platforms from one `cargo test` on
   Linux. macOS and Windows cannot be launched in the sandbox; their *decisions* can be
   tested there.
3. **Conformance findings.** The planner checks the properties that must survive adaptation
   (plasticity, PA §1.4): every action reachable; every macOS toolbar action in the menu bar;
   no destructive default where that platform forbids one; neither role nor phrase is an error.
4. **Overrides at action, slot and scene granularity**, typed per platform (pin, suppress,
   reorder), each with a reason, each shown by `explain` beside `overridden_from`. A rule
   that most actions override is a wrong rule; the count makes that visible.

Rules themselves are tables over closed enums, the one adaptation mechanism with "decades of
quiet success" (PA §6(a)4). No label heuristics, no solver.

## 6. Costs, and why they are worth paying

- **The library is app-shaped.** `DocumentBrowser` assumes a document that is a collection; a
  second app will bend it. *Worth it* because the other shapes are a generic toolkit (ruled
  out by the owner) or four hand-written windows (not the experiment).
- **Every archetype costs four planners and four realisations.** There is no cheap archetype.
- **Three importance buckets will sometimes sort wrongly**, and overrides can pile up into
  "four definitions by annotation". §5.4 is a countermeasure, not a cure.
- **Translators carry more**: a phrase needs a title-style and a sentence-style form where a
  language distinguishes them, because casing cannot be computed (PA §5.4).
- **Anything truly novel goes through `BespokeRegion`**, written per platform. Sharing stops
  exactly there, visibly.
- **Past commands this is unproven** (PA §6(c)1). Rulings 0003 and 0008 have since made
  collection, selection, prompt and job central typed nouns; what remains novel is the scene
  archetype and schema-to-settings-UI, and both have schema-shaped native targets (§2).

## 7. The strongest objections

**"Archetypes will be wrong the first time a second window type appears" (thinner model).**
Probably, once. The damage is bounded: the thinner model's primitives are a strict subset of
this one, and `BespokeRegion` *is* the thinner model, per region. The other direction is not
bounded: hand-written window structure is where selection mode, the inspector, navigation and
empty states live, and where front ends drift (Transmission's GTK and Qt clients, PA §3). If
archetypes fail, that is a finding; a model that never tries cannot produce it.

**"A widget tree is more general" (CAMELEON AUI).** General in the wrong dimension: more
layouts, fewer idioms. LibreOffice's welding works and yields GTK-shaped dialogs everywhere
(PA §3.2); `winio` and `libui` stop at the common widget subset (PA §4.2). I keep the AIU
facets (trigger, choose-one, choose-many, edit-value) where widget choice *is* mechanical
(PA §1.4): settings rows and prompt options.

**"Leave less to rules the author cannot see" (thicker model).** The author can see them
(§5). Explicit layout intent makes the author keeper of four HIGs that move: Apple's SwiftUI
reference and HIG disagree today on which edge the primary action takes (PA §2.2); GNOME
introduced and retired the app menu inside a decade (PA §2.3). Those belong in versioned,
sourced rule tables, not in the app.

**"Four rule engines nobody can reason about" (the mapping problem, PA §1.2).** Action
placement for all four platforms, conformance checks included, is 86 lines of plain `match`
in my throwaway. Real rule sets will be several times that, and still tables with names.

## 8. Out of scope for v1

Free-form or canvas scenes; author-stated breakpoints; task sequencing and wizards; grid or
gallery presentations; tabs and split views of several documents; inline editing beyond
rename; an undo stack in the core (v1 uses `Irreversible` and `RecoverableFromTrash` only);
command customisation beyond what `NSToolbar` and KXMLGUI give unasked; phone-width layouts
beyond what libadwaita does itself.

## 9. Rulings

No conflict is forced. `EnablementPredicate` obeys 0003 D2.4; navigation adds an `Intent`, as
0003 D3 anticipates; `PromptQuestion::Job` is 0008's type; job surfaces are views (0008 §6).
One thing to keep straight: 0003 D9 has one collection adapter per item-view family, so "which
family shows a hierarchical collection" is a planner decision the adapter set must honour.

## What I ran

`/tmp/claude-0/s/696068242576/scratchpad/litigation/m02/plan.rs` (throwaway, std only;
`rustc --edition 2021 plan.rs -o plan && ./plan`, rustc 1.97.0, Linux): fifteen archive-manager
actions as data, one `plan(platform, &actions)` with named rules, one override, conformance
checks. It compiled and printed a plan per platform with no findings.

- The KDE rule "primary and secondary go on the toolbar" gave
  `open, extract, add-files, find, preview, open-entry, delete-entries`. Ark's `mainToolBar`
  is `extract, add, edit_find | preview, openfile, deletefile` [S1]: the same six in the same
  order, plus Open, which Ark keeps in its Archive menu. The order is my declaration order,
  so this shows the rule is plausible, not that it is right.
- The Windows rule "no menu bar" rests on a judgement `windows.md` §1.2 marks low confidence.
  The plan makes it a named, overridable rule and not a buried constant.

This shows the shape is expressible and inspectable. It does not show that the rules are
correct, and no toolkit was driven.

## Sources (fetched 2026-12-24)

- [S1] Ark: <https://raw.githubusercontent.com/KDE/ark/master/part/ark_part.rc>,
  <https://raw.githubusercontent.com/KDE/ark/master/app/arkui.rc>,
  <https://raw.githubusercontent.com/KDE/ark/master/part/part.cpp>
- [S2] <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.AboutDialog.html>
- [S3] <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.PreferencesDialog.html>
- [S4] <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.AlertDialog.html>,
  <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/enum.ResponseAppearance.html>
- [S5] <https://developer.gnome.org/hig/patterns/containers/utility-panes.html>
- [S6] <https://developer.apple.com/design/human-interface-guidelines/alerts>
- [S7] <https://developer.apple.com/documentation/appkit/nssplitviewitem/init(inspectorwithviewcontroller:)>
- [S8] <https://api.kde.org/kaboutapplicationdialog.html>, <https://api.kde.org/kconfigdialog.html>
- [S9] <https://developer.apple.com/documentation/appkit/nsapplication/orderfrontstandardaboutpanel(options:)>
- [S10] <https://developer.apple.com/documentation/appkit/nstoolbardelegate/toolbardefaultitemidentifiers(_:)>
- Keys in square brackets without an S (`[A-…]`, `[W-…]`, `[G-…]`, `[K-…]`) resolve in
  `docs/research/abstract-ui-prior-art.md` §5.10. Apple pages were read from their JSON
  endpoints, as that file describes.
