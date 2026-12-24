# Motion 02 — brief AGAINST the proposition

**Summary.** The proposition has the right nouns for commands, jobs and settings, but it limits
every window to a closed list of archetypes owned by the library, and it has each platform
"decide" placement from inputs (one importance per action, a few semantic groups) that do not
determine the answer, so the decisions that make an app $platform-assed end up inside realisers
where the app author can neither read nor state them. I champion **open composition, resolved in
the open**: a scene is a set of role-typed *parts* joined by *relations* (the archetypes survive
as preset functions over them); an *operation* with typed parameters is declared once and is the
action, the question and the automation verb; and every idiom decision is made by a pure,
platform-free `resolve` function that returns a per-platform *plan* in that platform's own
nouns, with the rule and source behind each line, which the author reads, diffs in review and
patches by anchor. This stays intent-level, adds no layout vocabulary, and moves the decision
half of the two frontends that the agents building them cannot run (macOS, Windows) into code a
Linux test checks.

*As of 2026-12-24. Read: `VISION.md`, `CLAUDE.md`, the motion, the five research files, rulings
0003 and 0008, and the parts of 0006 that name this motion (it landed while this was being
written). I did not read `briefs/02-for.md`. "Research §n" is
`docs/research/abstract-ui-prior-art.md`. Sources and what I fetched myself are in §8.*

## 1. What the proposition gets right

- **Intent level; no abstract widget tree; no layout hints.** I do not defend the CAMELEON
  alternative. Research §6(b).4 says why: a vocabulary that concrete "is a widget toolkit and
  the platforms converge on the least common idiom".
- **A command registry with a standard-role catalogue; closed role enums resolved by tables;
  jobs and a settings schema as nouns; automation generated from the same definition.** Kept.
- **Questions, not dialogs,** for what a job asks while it runs. Ruling 0008 already types them.
- **"Document browser" is the right first shape to build.** Kept, as a function (§3.2).

The dispute is what a scene *is*, what an action *carries*, and *where idiom decisions live*.

## 2. Three defects

### 2.1 An archetype list puts the ceiling inside the library

"Scenes chosen from a small set of archetypes" is a closed enum in the abstraction crate. A
window that is not on the list cannot be said, and the list (browser, settings, about, progress)
is this app's windows as first imagined. The app already has a window that is none of the four
(§4 D). Each addition is a library change plus four realisers, and each archetype's realiser is
a hand-written window behind a variant name, which the app author cannot reach into.

The research does not support the bet. It finds prior art for semantic layout of a main window
"essentially absent" (§6(c).4), and calls the only precedents it found for documents and
settings as adaptable semantic objects, SwiftUI's `DocumentGroup` and `Settings`, "thin"
(§6(c).1). What developers report about SwiftUI is the missing trapdoor: of its menu bar, "you
can't actually tailor it to fit your app without nuking it and starting from scratch" [8.6].

The generation success the research credits to named conventions, PUC's Smart Templates (§1.3),
points the other way. A template there is an `is-a` attribute on a group inside an ordinary
composed specification: "Smart Templates extend the primitive types of the specification
language with high-level semantic information" [8.7]. The template *annotated* a composition.
It did not replace it.

### 2.2 "The platform decides" from inputs that do not decide

A platform with a menu bar "derives its menus from the groups"; one with a header bar "picks by
importance and overflows the rest". But importance is a property of an action *in a context*
(research §6(c).2 asks whether it is "stable across contexts (e.g. empty archive vs. selection
present)"; §4 B shows it is not), and groups named for what actions are about do not determine a
menu bar (§4 A). When inputs underdetermine outputs, realisers fill the gap with heuristics,
and that is the genre's classic failure: "because heuristics are often involved, the connection
between specification and final result can be quite difficult to understand and control" (Myers
et al., research §1.2). The proposition's remedy, "additive
annotations", addresses hints to a rule engine, not the outcome. The motion asks how an author
"finds out and controls" the result; the proposition's vocabulary has no answer.

### 2.3 One thing declared three times

As written, "Extract" is an action (with a hand-set flag, "opens a further prompt"), a prompt
("choose a destination"), and a verb in a separately listed automation model. Nothing carries
typed parameters between them. VISION says the action "is also a scriptable verb". Ruling 0008
already draws the line the proposition blurs: what a caller supplies *up front* (destination,
`JobConflictPolicy`, `JobPromptRoute`) versus what a job *asks mid-flight* (`JobPrompt`). The
proposition's "Prompts" merges three things that every platform realises differently:
gathering parameters, answering a running job, and confirming something destructive.

## 3. The alternative

### 3.1 Operations (execute) and actions (invoke)

```rust
/// What can be done, with everything it needs, and nothing about how a person is asked.
#[derive(Debug, Clone, Copy)]
pub struct AbstractOperation {
    pub id: OperationId,                     // also the verb: sdef command, D-Bus method, COM method, CLI subcommand
    pub target: OperationTarget,             // Application | Document | Entries
    pub params: &'static [AbstractParam],    // the automation signature AND the form
    pub reversibility: Reversibility,        // ReadOnly | ReversibleBy(OperationId) | NotReversible
}
#[derive(Debug, Clone, Copy)]
pub struct AbstractParam { pub id: ParamId, pub value: ParamType, pub default: ParamDefault }
// ParamType:    Destination | NewArchivePath | Flag | Choice(..) | Secret | Text
// ParamDefault: Required | Fixed(..) | FromSetting(SettingKey) | SmartRule(..)

/// One way of offering an operation to a person. Several actions may share an operation.
#[derive(Debug, Clone, Copy)]
pub struct AbstractAction {
    pub id: ActionId,                        // what `Intent::ActionInvoked` carries (0003 D3)
    pub operation: OperationId,
    pub role: Option<StandardActionRole>,    // supplies label, icon, shortcut; NOT placement (§4 A)
    pub phrase: ActionPhrase,
    pub bindings: &'static [(ParamId, ParamBinding)],   // Ask | Bound(..) | FromSelection | FromDocument
    pub enabled_when: Predicate,             // over Observable keys and SelectionSummary (0003 D2.4)
}
impl AbstractAction {
    /// Derived, never declared: does invoking this gather input before the operation runs?
    pub fn asks(&self) -> bool { self.bindings.iter().any(|(_, b)| *b == ParamBinding::Ask) }
}
```

"Extract Here" and "Extract To…" are two actions over one operation: one binds nothing and takes
the smart default, one asks for the destination. The D-Bus signature, the scripting command, the
CLI flags and the gathering UI all read `params`. Whether a label takes an ellipsis is computed
per platform from `asks()` plus whether that platform's plan confirms the operation first; the
three ellipsis rules in research §5.4 key on exactly those facts, so a centrally declared flag
cannot be right on all of them. Form controls for `ParamType` use the same mechanical mapping as the settings schema.

### 3.2 Parts, relations, offers

```rust
#[derive(Debug, Clone)]
pub enum AbstractPart {                      // closed in v1; realisers match exhaustively
    Collection  { id: PartId, collection: CollectionId, activation: ActionId, /* drag, presentations */ },
    Location    { id: PartId },              // where in a collection the view is
    Detail      { id: PartId, facts: FactSheetId },   // labelled typed values about a subject
    Filter      { id: PartId },
    Placeholder { id: PartId, when: Predicate, message: MessageId },
    Notice      { id: PartId, when: Predicate, message: MessageId },   // persistent state, e.g. read-only
    Form        { id: PartId, params: &'static [ParamId] },
    Native      { id: PartId, contract: NativePartContract },          // the labelled trapdoor
}
#[derive(Debug, Clone, Copy)]
pub enum AbstractRelation {                  // what a part is FOR; never where it goes
    Navigates { location: PartId, collection: PartId },
    Describes { detail: PartId, subject: DetailSubject },   // Document | SelectionOf(PartId)
    Narrows   { filter: PartId, collection: PartId },
}
/// Importance belongs to an offer in a context, not to an action.
#[derive(Debug, Clone, Copy)]
pub struct AbstractOffer { pub action: ActionId, pub about: OfferContext, pub weight: OfferWeight }
// OfferContext: Scene | SelectionOf(PartId) | Part(PartId);  OfferWeight: Primary | Regular | Minor

#[derive(Debug, Clone)]
pub struct AbstractScene { pub id: SceneId, pub parts: Vec<AbstractPart>,
                           pub relations: Vec<AbstractRelation>, pub offers: Vec<AbstractOffer> }

/// The proposition's archetype, kept as what it is: a convenience that expands to parts.
pub fn document_browser(spec: DocumentBrowserSpec) -> AbstractScene { /* Collection + Location + Detail + Filter */ }
```

There are no containers, sizes or order. `Native` names the data a hand-written part may read,
and each realiser must supply it or fail to compile, which is the parity guard research §6(b).12
asks for.

### 3.3 Resolution: decide in shared code, in the platform's nouns

```rust
// crate diogenes-ui-resolve: no toolkit, no I/O. One function per platform.
pub fn resolve_kde(app: &AbstractApp, rules: &KdeIdiomRules, patches: &[KdePlanPatch]) -> Resolved<KdePlan>;

#[derive(Debug)] pub struct Resolved<Plan> { pub plan: Plan, pub decisions: Vec<IdiomDecision> }
#[derive(Debug)] pub struct IdiomDecision {
    pub about: DecisionSubject, pub outcome: String,
    pub rule: IdiomRuleId, pub source: &'static str,     // HIG URL or first-party file the rule cites
    pub overridden_by: Option<PatchId>,
}
#[derive(Debug)] pub struct KdePlan { pub menubar: Vec<KdeMenu>, pub toolbars: Vec<KdeToolBar>,
                                      pub context_menus: Vec<KdeMenu>, /* docks, dialogs, confirmations */ }
#[derive(Debug)] pub enum KdePlanPatch {
    TitleMenu  { menu: KdeMenuName, text: Phrase, reason: &'static str },
    MoveAction { action: ActionId, to: KdeAnchor, reason: &'static str },
    /* ReplaceSurface { .. }: the per-surface escape */
}
```

- A plan is not the shared "concrete UI" level that research §1.4 rightly calls baggage. It is
  the per-platform value a realiser would otherwise compute implicitly between toolkit calls. `KdePlan` *is* the KXMLGUI `.rc`, which
  `kde.md` §1.2 says should be a real file, "not a string built at startup". `MacosPlan` is the
  `NSMenu` tree plus toolbar identifiers and `visibilityPriority`; `WindowsPlan` holds
  `CommandBar` primary and secondary lists; `GnomePlan` holds header-bar children and `GMenu`
  models. The toolkit's own overflow and customisation still run; the plan feeds them.
- Rules are Rust tables citing their source, per research §6(b).8.
- `plans/<platform>/<scene>.plan` is golden output, checked in. A change to the definition
  shows as a diff on four platforms in review, produced in the Linux sandbox. "Where is Extract
  on Windows?" is answered by reading a file; `diogenes explain kde find` prints the decisions.
- Control has three granularities: a patch moves an item; a patch replaces a surface; `Native`
  replaces a part. Each patch carries its reason, and the patch count measures how wrong the
  default rules are.
- Realisers apply plans. They decide nothing.

```
crates/diogenes-ui-abstract/   AbstractApp, operations, actions, parts, presets.rs
crates/diogenes-ui-resolve/    resolve_<platform>, <Platform>Plan, <Platform>PlanPatch, rules/<platform>.rs
crates/diogenes-ui-<platform>/ applies a plan to the live toolkit
app/definition/                operations.rs, scenes.rs, patches/<platform>.rs
plans/<platform>/*.plan        golden resolve output
```

This is compatible with either outcome of motion 01: `resolve` can run in a build script (the
`.rc`, the sdef) and at launch.

## 4. Failure scenarios

**A. KDE: the menus Ark actually has.** VISION's bar for KDE is "feels like Dolphin, Kate, Ark".
Ark's menu bar [8.1] is **Archive** (translator note: "Noun, not a verb. Top level menu item,
i.e. like File") holding New, Open, Extract All, Add, **Find**, Test Integrity, Properties, Quit
and more; then **File**, meaning the selected *entry*: Preview, Open, Rename, Remove, Extract,
**Cut, Copy, Paste**; then Settings and Help. Neither rc file places anything in Edit. KDE's standard skeleton puts `edit_find`, `edit_cut`,
`edit_copy`, `edit_paste` in Edit and `file_open`, `file_quit` in File [8.2]. Ark keeps the
standard actions' text, icon and shortcut (`KStandardAction::find`, `::cut`, …) and overrides
where they go. It also registers its New, Open and Quit standard actions under the names
`ark_file_new`, `ark_file_open` and `ark_quit`, which the skeleton does not know, and places
them itself [8.1].

*Proposition:* these are standard roles for which "the platform supplies … placement", so they
land in Edit. "Document lifecycle" derives a File menu; no group derives a top-level menu
titled File that means "the entry". An additive annotation on an action cannot create it,
because the thing to be described is a KDE menu and the vocabulary has no noun for one. Either
the KDE realiser grows an archive-manager special case or the app is not Ark-shaped.

*Alternative:* `resolve_kde` yields the `ui_standards` placement by default; six patches citing
Ark's rc give Ark's Archive/File split (run as a toy, §8). **macOS** has the same shape. Apple
tells the *author* to decide: custom menus go "between the View menu and the
Window menu" and should "reflect your app's hierarchy", and even for a standard role, "if your
app lets people search for files or other types of objects, Find menu items might be more
appropriate in the File menu" [8.3]. A `MacosPlanPatch` with that sentence as its reason is
where the decision lives.

**B. GNOME: importance has a context, and the mode is a choice.** With no archive open, File
Roller shows an `AdwStatusPage` "No Archive Opened" (`gnome.md` §1.8), where the HIG permits a
suggested-action button: Open is primary *there*. With an archive open, Extract is. With entries
selected, the HIG offers selection mode ("the header bar should show a cancel button and the
heading should indicate the number of selected items"; "an action bar should show available
actions for the selection") but only for "at least three" actions and where "intensive content
management is common"; otherwise acting through a context menu "will often be enough" [8.4].

*Proposition:* importance is one value per action, so Open is always in the header bar or never
the placeholder's button. Whether the window uses selection mode is settled inside the GNOME
realiser of the browser archetype, for every app that uses it, and the author learns the answer
by running the app; the HIG says it depends on the app. The archetype's slots (collection,
navigation, inspector) do not name the placeholder.

*Alternative:* `AbstractOffer { action: OPEN, about: Part(NO_ARCHIVE), weight: Primary }` and
`AbstractOffer { action: EXTRACT, about: SelectionOf(ENTRIES), weight: Primary }` state it. The
GNOME plan carries `selection idiom: context-menu [rule; HIG URL]`, and one patch flips it. That
is "expose real choices" (CLAUDE.md).

**C. Windows, KDE, macOS and D-Bus: one more parameter.** Extraction has a per-invocation
"show the result afterwards" option. Ark's dialog has "Open destination folder after
extraction" beside "Preserve paths when extracting" and "Automatically create subfolders" [8.1].
Explorer's Extract All wizard has "Show extracted files when complete" [8.5, secondary].
BetterZip's extraction presets include "Show extracted files in Finder" and take the destination
"in the standard panel with an accessory view" (`macos.md` §1.4); AppKit's accessory view
"appears just above the OK and Cancel buttons" of the panel [8.3].

*Proposition:* the prompt is "choose a destination" and answers with a path. The option is not a
setting (it is per invocation), not on the prompt list, and the verb is declared elsewhere.
Adding it touches three declarations nothing ties together, and each realiser must be taught
where a second answer goes.

*Alternative:* one `AbstractParam { id: REVEAL, value: Flag, default: FromSetting(..) }`. Each
plan places it (KDE: the dialog's options; macOS: the accessory view; Windows: a check box in
the extract dialog), and the D-Bus method, the scripting command and `--reveal` gain it in the
same commit because they read the same list. An automation caller supplies it up front, as 0008
requires of `JobConflictPolicy`.

**D. KDE, GNOME: the second window type is already here.** Ark has Archive ▸ Properties
(Alt+Return): sixteen labelled facts, from MIME type to SHA-256 [8.1]. GNOME lists Alt+Return
for properties among its standard accelerators (`gnome.md` §1.2). It is not a browser,
settings, about or progress. *Proposition:* a fifth archetype, or unsanctioned per-platform
code. *Alternative:* a scene of one `Detail` part with `Describes { subject: Document }`; the
fact-sheet realiser is the one the browser's info panel uses, and only the shell rule is new.

## 5. Answers to what the judge must decide

- **Primitive set.** Operations with typed parameters; actions as invocations; parts,
  relations and offers; jobs (0008); settings schema; standard-role and dialog-role enums.
  Automation is a projection of operations and the document/entry model, not a second registry.
- **Archetypes or compositions.** Compositions of a closed set of role-typed parts; archetypes
  are preset functions.
- **Finding out and controlling.** Read the checked-in plan; ask `explain`; patch by anchor
  with a reason; replace a part with `Native`.
- **Out of scope for v1.** Any layout vocabulary (sizes, regions, breakpoints) in the
  definition; more than one `Collection` per scene; custom-drawn parts; text editing; wizards
  and task ordering; a rule *language* (rules are Rust tables); undo as a core stack (only
  `Reversibility` is declared); narrow-width adaptation beyond what each plan's native
  constructs give.

## 6. Costs, stated plainly

- Realisers handle compositions, not one known shape. In v1 each need support only the
  compositions this app uses, and `resolve` must reject any other with a diagnostic naming it.
  Generality is unproven until scenario D works on two platforms.
- The plan is a second representation, and research §6(b).9 warns about those. It is derived,
  never authored, and produced by one function; patches live in the definition.
- Patches can pile up into four definitions. They are counted and each needs a reason. Under
  the proposition the same knowledge exists as uncounted special cases in realisers.
- There is more to learn than "pick an archetype". `document_browser(..)` keeps the short path.
- Each platform's shell rule (which parts become which panes) must still be written. The
  mapping problem is moved into testable code, not removed.

## 7. Rulings

No conflict found.

- **0003.** `Intent::ActionInvoked { action, context }` is unchanged. Gathering parameters is a
  store-state prompt answered by `Intent::PromptAnswered` ("Consequences"). Predicates read
  `Observable` keys and `SelectionSummary` only. Plans add no store state. 0003 lets this
  motion "add intents (navigation, for one)"; `Location` needs one.
- **0008.** Mid-job questions remain `JobPrompt`. An operation's parameters become the
  `JobSpec` fields a caller supplies up front.
- **0006.** It requires the document scene to declare content types and a commit policy, and
  each verb to have "a stable **string** id" and Apple event codes. Here those are a scene
  `subject` (not shown in §3.2) and fields of `AbstractOperation`, whose `OperationId` is that
  string. Its "macOS-realiser additions, not central actions" (Rename, Move To) are items a
  `MacosPlan` holds with no `AbstractAction` behind them, and its "generated menus" are that
  plan.

## 8. Sources and what was checked (all fetched 2026-12-24 unless marked)

1. Ark `master`, read raw: `app/arkui.rc`, `part/ark_part.rc`, `part/part.cpp`,
   `app/mainwindow.cpp`, `kerfuffle/extractiondialog.ui`, `kerfuffle/propertiesdialog.ui`,
   under <https://invent.kde.org/utilities/ark/-/raw/master/>.
2. <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/ui_standards.rc>, read raw.
3. Apple, read from the JSON endpoints: <https://developer.apple.com/design/human-interface-guidelines/the-menu-bar>;
   <https://developer.apple.com/documentation/appkit/nssavepanel/accessoryview>.
4. GNOME HIG source, read raw:
   <https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/containers/selection-mode.rst>
   (published at <https://developer.gnome.org/hig/patterns/containers/selection-mode.html>).
5. Windows: Microsoft's "Zip and unzip files" (<https://support.microsoft.com/en-us/help/14200>,
   via a summariser) says to select "Extract All..., and then follow the instructions"; it does
   not mention the check box. The check-box wording is **secondary** (search summary of
   <https://www.elevenforum.com/t/unzip-extract-files-from-zip-folder-in-windows-11.8261/>); I
   did not see the dialog.
6. Keren R. Bell, quoted in <https://mjtsai.com/blog/2026/05/08/building-shopie-for-mac-with-swiftui/>
   (update of 2026-05-12), read from the page text.
7. <https://www.cs.cmu.edu/~pebbles/v5/puc/specification.html>, read from the page text
   (`is-a`: "The Smart Template that represents this group and its children").
8. Myers et al. and the research-section quotations are taken from
   `abstract-ui-prior-art.md` as marked there; not re-fetched.

**Verified by experiment:** `/tmp/claude-0/s/696068242576/scratchpad/litigation/m02against/exp/sketch.rs`
(rustc 1.97.0, 226 lines; the directory may not survive). The declarations of §3 compile there
under the same names, with elided fields dropped and the small types as string newtypes. A toy
`resolve_kde` over a scene offering 15 actions, all of which Ark has, placed Find, Cut, Copy and
Paste under Edit by default; with six patches citing Ark's rc it put each of the 15 in the menu
Ark puts it in, Archive or File (membership only: not order, separators, or the Ark actions the
toy omits). A query printed both decisions for Find, the first marked as overridden, and
`asks()` returned exactly the two extract actions that bind `Ask`. The rules are toys. This
shows the shape is expressible, not that any rule is correct.

**Not verified:** anything on macOS or Windows; File Roller's and Explorer's dialogs by
inspection; whether current Nautilus uses selection mode; whether each toolkit accepts every
plan construct named in §3.3 from Rust.
