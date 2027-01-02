# Decision 0002: The vocabulary — operations and the actions that offer them, prominence stated per context, scenes as typed shapes built from shared parts, and three kinds of question

## Status

Decided 2026-12-24; litigated.
Motion: `motions/02-abstraction-vocabulary.md`. Briefs: `briefs/02-for.md`, `briefs/02-against.md`.
Outcome: **synthesis**.

- The *against* side wins what an action is: an **operation** (execute: typed parameters,
  consequence, the automation verb) is declared once and **actions** (invoke) offer it;
  "does it ask first" is derived, never declared; **importance belongs to a context, not to
  an action**; "prompt" is three different things and only one of them is declared; and a
  second window type (Properties) is in the vocabulary from the first day.
- The *for* side wins what a scene is: a **closed set of typed shapes**, matched
  exhaustively by every planner, not an open list of parts. It also wins: About and
  Settings are fact bags handed whole to a platform facility; semantic groups stay; a
  standard role may be "not an idiom here"; an operation states its consequence and never
  "confirm".
- The *against* side's parts survive inside the *for* side's shapes: a shape is a struct
  whose slots are **shared, role-typed parts**, so one part realiser serves every shape
  that has that part.

Rulings 0001, 0003, 0005, 0006, 0007 and 0008 bind. 0001, 0005 and 0007 landed after both
briefs were written. 0001 settles, before argument, the thing both briefs spent most words
on and agreed about: idiom is resolved by pure per-platform functions into checked-in plans
with a reason on every node, overrides are typed values in platform nouns in the app's
idiom crate, and a realiser decides nothing. 0001 also disposes of the *for* brief's
`ContextOfUse` (there is no context argument; 0001 D4.3) and of overrides attached to
actions (0001 "Consequences").
This record uses 0001's names (`AppDefinition`, `ActionDeclaration`, `resolve_<p>`,
`<P>Plan`, `<P>Override`, `Because`, `diogenes-ui-model`, `diogenes-ui-hints`) and asks two
explicit amendments of it and one of 0003; they are listed under "Consequences", not
routed around.

## Decision

Everything in D1–D8 lives in `diogenes-ui-model` unless marked *(hint)*, in which case it
lives in `diogenes-ui-hints` (D9). Every type derives `Debug, Clone, Copy, PartialEq, Eq`
and is const-constructible (0001 D1.1). Every `…Declaration` and every part also carries
`offered_on: PlatformSet` (0001 D1.3) and has a `const fn new(id)` with defaults; both are
left out of the listings.

### D1. The primitive set

```rust
pub struct AppDefinition {
    pub component:   &'static str,
    pub identity:    AppIdentityDeclaration,              // D6: the About facts
    pub phrases:     &'static [PhraseDeclaration],        // D8
    pub observables: &'static [ObservableDeclaration],    // 0003 D7.1 small state
    pub documents:   &'static [DocumentKindDeclaration],
    pub collections: &'static [CollectionDeclaration],
    pub fact_sheets: &'static [FactSheetDeclaration],
    pub operations:  &'static [OperationDeclaration],     // D2
    pub groups:      &'static [ActionGroupDeclaration],   // D4
    pub actions:     &'static [ActionDeclaration],        // D3
    pub app_actions: &'static [ActionRelevance],          // D4: relevant whenever the app runs
    pub scenes:      &'static [SceneDeclaration],         // D5
    pub questions:   &'static [QuestionDeclaration],      // D7
    pub settings:    SettingsDeclaration,                 // D6
    pub automation:  AutomationDeclaration,               // D2.4
}
```

Nothing else is central. There is no container, no layout hint, no size, no breakpoint, no
"dialog", no "confirm", no "menu", no "toolbar" and no "progress scene" in this crate.

**Identifier families** (closing 0001 D2.1's list). Wire ids, kebab-case `&'static str`
newtypes: `ActionId`, `OperationId`, `ParamId`, `ActionGroupId`, `SceneId`, `PartId`,
`CollectionId`, `ColumnId`, `FactSheetId`, `FactId`, `QuestionId`, `ChoiceId`,
`DocumentKindId`, `SettingsPageId`, `PhraseKey`. Typed handles: `Observable<T>`,
`Setting<T>`. The app owns a `closed_keys!` enum for actions, operations, questions and
choices; the other families may be plain consts.

```rust
pub struct DocumentKindDeclaration {
    pub id: DocumentKindId,
    pub noun: NounPhrase,                                 // { one: PhraseKey, many: PhraseKey }: "archive"
    pub content_types: &'static [ContentTypeDeclaration], // yields CFBundleDocumentTypes, MimeType=, file associations
    pub commit_policy: DocumentCommitPolicy,              // 0006 D1.2
}
pub struct CollectionDeclaration {
    pub id: CollectionId,
    pub item: NounPhrase,                                 // "file": counts, status text, the title of a menu about items
    pub shape: CollectionShape,                           // (hint) Flat | Hierarchical
    pub columns: &'static [ColumnDeclaration],
    pub default_sort: (ColumnId, SortDirection),
}
pub struct ColumnDeclaration {
    pub id: ColumnId, pub title: PhraseKey,
    pub value: CellValueType,                             // names 0003's CellValue variants
    pub alignment: ColumnAlignment,                       // Leading | Trailing (0005)
    pub sort: ColumnSort,                                 // NotSortable | ByValue | ByCollatedText
    pub summable: bool,
    pub standing: ColumnStanding,                         // (hint) Identifying | ShownByDefault | AvailableOnRequest
}
pub struct FactSheetDeclaration { pub id: FactSheetId, pub facts: &'static [FactDeclaration] }
pub struct FactDeclaration { pub id: FactId, pub label: PhraseKey, pub value: CellValueType }
```

Exactly one column per collection is `Identifying`: it carries the item's icon, is the
tree column where there is a tree, and is what type-select matches. Fact values are 0003
small state; a fact whose value is absent is not shown.

### D2. Operations (execute)

```rust
/// What can be done, with everything it needs, and nothing about how a person is asked.
pub struct OperationDeclaration {
    pub id: OperationId,                 // THE verb: sdef command, D-Bus method, COM method, CLI subcommand, App Intent
    pub target: OperationTarget,         // Application | Document(DocumentKindId)
    pub params: &'static [ParamDeclaration],
    pub consequence: OperationConsequence,   // (hint)
    pub runs: OperationRuns,             // InUpdate | AsJob { activity: PhraseKey }   ("Extracting")
    pub scripting: OperationScripting,   // Scripted { apple_event: AppleEventCode, in_shortcuts: bool } | NotScripted { reason: &'static str }
}
pub struct ParamDeclaration { pub id: ParamId, pub label: PhraseKey, pub value: ParamType, pub default: ParamDefault }
pub enum ParamType {
    ExistingFiles { many: bool },        // an archive to open, sources to add
    DestinationDirectory,
    NewFile { kind: DocumentKindId },    // where a new archive goes
    Entries { of: CollectionId },        // "as DATA" (0008): built off the UI thread from a SelectionRef (0003 D1.3)
    Flag,
    Choice(&'static [ChoiceDeclaration]),   // ChoiceDeclaration { id: ChoiceId, label: PhraseKey }
    Number { min: i64, max: i64 },
    Text(TextRule),                      // EntryName | Identifier | FreeText
    Secret,                              // its run-time value has a redacting Debug
}
pub enum ParamDefault { Required, Fixed(ParamConstant), FromSetting(SettingId), Computed }

// (hints)
pub enum OperationConsequence { Benign, Destructive { reversal: OperationReversal } }
pub enum OperationReversal { RecoverableFromTrash, Irreversible }
```

1. `Computed` means `update` computes the value (smart extract's destination). The rule
   that computes it is a heuristic in the sense of CLAUDE.md: overridable, with its
   reasoning written down. It is app logic, not vocabulary.
2. `OperationReversal` has no undo variant in v1. It is added by the decision that
   implements undo, as 0006 D1.2 does for staged commit. Planners match the enum
   exhaustively, so adding it is a compile error in four places, on purpose.
3. A person or a script that omits a non-`Required` parameter gets its default. A script
   that omits a `Required` one gets an error naming the parameter. A script is never asked
   anything (0008's `JobPromptRoute::Unattended`).
4. `AutomationDeclaration` holds the object model only: classes (application, one per
   document kind, one per collection's item), their properties (drawn from declared
   observables, columns and facts), the element relations between them, and each one's
   stable name and Apple event code (0006 D5.1). **It has no verb list.** The verbs are the
   operations whose `scripting` is `Scripted`; their signatures are `params`.

### D3. Actions (invoke)

```rust
/// One way of offering something to a person. Several actions may perform one operation.
pub struct ActionDeclaration {
    pub id: ActionId,                    // what Intent::ActionInvoked carries (0003 D3)
    pub naming: ActionNaming,
    pub group: ActionGroupId,            // what it is ABOUT (D4); never "which menu"
    pub effect: ActionEffect,
    pub enabled: ActionAvailability,     // Always | When(Observable<bool>)   (0001 D1.1, 0003 D2.4)
}
pub enum ActionNaming {
    /// The platform supplies label, icon, shortcut, access key and default position,
    /// or its plan says this role is not an idiom there.
    Standard(StandardActionRole),        // (hint)
    Named { phrase: PhraseKey, icon: SemanticIcon, shortcut: Option<ShortcutIntent> },   // (hints)
}
pub enum ActionEffect {
    /// Runs an operation. Parameters bound `Ask` are gathered first, in the platform's idiom.
    Performs { operation: OperationId, bindings: &'static [ParamBindingEntry] },
    /// Brings a scene, or a platform-supplied template, into view.
    Presents(Presentable),               // Scene(SceneId) | Settings | About
    Toggles(Observable<bool>),
    /// Only with `Standard`, for roles whose effect is fixed: Close, Quit, OpenRecent,
    /// SelectAll, Find (reveal and focus the front scene's filter part), Help.
    RoleDefined,
}
pub struct ParamBindingEntry { pub param: ParamId, pub binding: ParamBinding }
pub enum ParamBinding { Ask, Default, Fixed(ParamConstant), CurrentSelection }

impl ActionDeclaration {
    /// Derived, never declared: does invoking this gather input before anything happens?
    pub const fn asks(&self) -> bool;
}
```

1. "Extract Here" and "Extract To…" are two actions over the operation `extract`: one
   binds nothing, one binds `destination: Ask`. Scripts see one verb.
2. **No ellipsis, "opens a prompt" or "continuation" flag is declared.** A planner derives
   it per platform from `asks()`, from `Presents`, and from whether *that platform's plan*
   asks before a destructive operation: the three ellipsis rules key on different ones of
   those (prior-art §5.4).
3. Enablement belongs to the action. Hide-versus-disable belongs to each surface and is
   plan content. The definition cannot say "hidden".
4. A plan may contain items with no action behind them (macOS Rename and Move To per 0006,
   KDE's Configure Toolbars and Configure Shortcuts, GNOME's Keyboard Shortcuts). They are
   0001 D4.6's catalog nodes, each with `Because::Rule`. They are not central actions.
5. `StandardActionRole` in v1: `New, Open, OpenRecent, Close, Quit, Preferences, About,
   Help, Cut, Copy, Paste, SelectAll, Find, Delete, Rename, Properties`. `Rename` is the
   selected item, not the document's file. Each idiom crate's role table maps every member
   to "supplied, like this" or "not an idiom here, because …".

### D4. What an action is about, and how prominent it is where

```rust
pub struct ActionGroupDeclaration { pub id: ActionGroupId, pub about: ActionGroupAbout, pub noun: Option<PhraseKey> }

// (hints)
pub enum ActionGroupAbout {
    /// The app itself, whatever is open: settings, about, quit.
    Application,
    /// Bringing a document into being or into view, and letting it go: new, open, close.
    DocumentLifecycle,
    /// The document as a whole and what it holds: extract all, add, test, properties.
    DocumentContent,
    /// The items currently selected in a collection.
    Selection,
    /// How things are shown, changing nothing in the document.
    Presentation,
    /// Where in the document the view is.
    Navigation,
    Help,
}
pub enum ActionProminence {
    /// A user would be surprised to have to open anything to find it.
    InView,
    /// Used often, but the window makes sense without it on show.
    InViewIfRoom,
    /// Must be reachable; need not be visible.
    Reachable,
}

/// "In this context, this action matters this much."
pub struct ActionRelevance { pub action: ActionId, pub prominence: ActionProminence }
```

1. **An action has no importance of its own.** Prominence is stated where the action is
   relevant, and the contexts are positions in the definition, not an enum:
   `AppDefinition::app_actions` (whenever the app runs), a scene's `actions` (while that
   scene is in front), a `CollectionPart::selection_actions` (what one does *to* the
   selection), a `PlaceholderPart::way_out` and a `NoticePart::remedy` (single actions).
   One action may appear in several with different prominence.
2. **Order carries meaning.** Within one relevance list, earlier is more important. This is
   what feeds `CommandBar` order, `NSToolbarItem.visibilityPriority`, a header bar's pick
   and a context menu's order.
3. Every action belongs to exactly one group. Groups are declared in the order a complete
   surface should list them, and a group's members stay adjacent, in declaration order,
   wherever a surface lists several of them. Groups must be complete enough to yield a
   whole menu bar (0005). `noun` is what the group's actions are about in the user's words
   ("Archive", "File"); a platform whose rules make app-specific menus titles them from it.
4. Default precedence a planner follows for a *complete* surface (menu bar, primary menu,
   command palette): the role's anchor in the platform skeleton, else the group's `about`
   through that platform's table, else an override. For a *prominence-ranked* surface
   (toolbar, header bar, command bar, context menu): the relevance lists.

### D5. Scenes: typed shapes built from shared parts

```rust
pub enum SceneDeclaration {              // planners match exhaustively
    Browser(BrowserSceneDeclaration),
    FactSheet(FactSheetSceneDeclaration),
}

/// A window whose purpose is one collection of a document.
pub struct BrowserSceneDeclaration {
    pub id: SceneId,
    pub document: DocumentKindId,
    pub collection: CollectionPart,
    pub location: Option<LocationPart>,
    pub filter: Option<FilterPart>,
    pub detail: Option<DetailPart>,
    pub placeholders: &'static [PlaceholderPart],
    pub notices: &'static [NoticePart],
    pub hand_written: &'static [HandWrittenPart],
    pub actions: &'static [ActionRelevance],
}
/// Labelled facts about one document, and nothing else (Properties).
pub struct FactSheetSceneDeclaration {
    pub id: SceneId, pub document: DocumentKindId,
    pub detail: DetailPart,
    pub actions: &'static [ActionRelevance],
}

/// The entries of a collection, to be browsed, selected and acted on.
pub struct CollectionPart {
    pub id: PartId, pub collection: CollectionId,
    pub activation: ActionId,                             // what "open this" means; the gesture is the platform's
    pub selection_actions: &'static [ActionRelevance],
    pub drag_out: Option<DragOutDeclaration>,             // { performs: OperationId, destination: ParamId, entries: ParamId }
    pub drop_in: Option<DropInDeclaration>,               // { performs: OperationId, sources: ParamId }
}
/// Where in a hierarchical collection the view is, and the means to go elsewhere.
pub struct LocationPart { pub id: PartId }
/// A text narrowing of the collection (0003's FilterSpec).
pub struct FilterPart { pub id: PartId }
/// Labelled typed facts about a subject.
pub struct DetailPart { pub id: PartId, pub describes: DetailSubject, pub facts: FactSheetId }
pub enum DetailSubject { Document, Selection, SelectionElseDocument }   // (hint)
/// What stands in for content when there is none, and the way out.
pub struct PlaceholderPart {
    pub id: PartId, pub shown_when: Observable<bool>,
    pub heading: PhraseKey, pub explanation: Option<PhraseKey>, pub icon: SemanticIcon,
    pub way_out: Option<ActionId>,
}
/// A lasting condition the user should know about (read-only archive). Not an event.
pub struct NoticePart { pub id: PartId, pub shown_when: Observable<bool>, pub message: PhraseKey, pub remedy: Option<ActionId> }
/// A region written by hand per platform (0001 D5 layer 4). The labelled trapdoor.
pub struct HandWrittenPart {
    pub id: PartId, pub purpose: &'static str,
    pub reads: &'static [ObservableId], pub invokes: &'static [ActionId],
}
```

1. **Scenes are archetypes; parts are shared.** An app picks a shape and fills typed slots.
   It cannot compose a scene the library has no shape for. A new shape is a library change:
   one enum variant, and the compiler then names every planner that must handle it. The
   part types are the unit of reuse: `DetailPart` in a `Browser` (an inspector, an info
   panel) and in a `FactSheet` (a properties dialog) is the same declaration, and each
   realiser has one piece of code that shows a fact sheet.
2. There are no relations to declare. In a `Browser` the location navigates *the*
   collection, the filter narrows it, and the detail's subject is a field. A part without
   its relation cannot be written.
3. A `Browser` whose collection is `Hierarchical` **must** declare a `LocationPart`
   (well-formedness). No platform may be required to show a tree (0005); a plan presents
   the collection as an outline or folder-at-a-time, and a platform that shows an outline
   plans the location part as "not realised here".
4. Every part of every offered scene has a node in every plan: realised as something in
   that platform's nouns, or `NotRealisedHere` with its `Because`. Silence is not allowed.
5. A `HandWrittenPart` may read only the observables and invoke only the actions it lists.
   Its toolkit code lives in the per-platform binary (0001 D5.4). A platform on which the
   part is offered and no code is registered for its `PartId` fails at start-up with a
   message naming the part and the file that should register it.
6. Added to 0003 D3: `Intent::LocationRequested { collection: CollectionId, parent: Option<EntryId> }`.

### D6. Things that are not scenes

1. **About** is `AppDefinition::identity` (`AppIdentityDeclaration`: display name,
   reverse-DNS id, version, summary, website, issue tracker, licence as an SPDX id,
   copyright, credits). Each platform hands it whole to its own facility. The same facts
   feed AppStream metainfo, `Info.plist` and the package manifest.
2. **Settings** is a schema, and the schema yields both storage and UI:

   ```rust
   pub struct SettingsDeclaration { pub pages: &'static [SettingsPageDeclaration] }
   pub struct SettingsPageDeclaration { pub id: SettingsPageId, pub title: PhraseKey, pub icon: SemanticIcon, pub groups: &'static [SettingsGroupDeclaration] }
   pub struct SettingsGroupDeclaration { pub title: Option<PhraseKey>, pub settings: &'static [SettingDeclaration] }
   pub struct SettingDeclaration { pub id: SettingId, pub label: PhraseKey, pub explanation: Option<PhraseKey>, pub value: SettingType, pub default: ParamConstant }
   pub enum SettingType { Flag, Choice(&'static [ChoiceDeclaration]), Number { min: i64, max: i64 }, Directory, Text }
   ```

   Which control shows a `SettingType`, whether changes apply at once, and whether settings
   are a window, a dialog or a page are plan content.
3. **Jobs** are 0008's. The vocabulary adds only `OperationRuns::AsJob { activity }`. Where
   a job shows (in the window, Dock, taskbar, Plasma's tracker, a notification) is plan
   content, and every plan must also say where a job shows when no scene of its document
   is open (an extract started from the file manager). There is no progress scene.

### D7. Questions: three kinds, one of them declared

```rust
// declared
pub struct QuestionDeclaration {
    pub id: QuestionId, pub heading: PhraseKey, pub body: Option<PhraseKey>,
    pub choices: &'static [QuestionChoiceDeclaration],
    pub if_dismissed: ChoiceId,                           // must not be ProceedDestructively
}
pub struct QuestionChoiceDeclaration { pub id: ChoiceId, pub label: PhraseKey, pub role: QuestionChoiceRole }
pub enum QuestionChoiceRole { Proceed, ProceedDestructively, Alternative, Decline, Cancel }   // (hint)

// store state (0003's crate; not const data)
#[derive(Debug)]
pub enum PromptQuestion {
    /// Parameters an invoked action bound `Ask`. Derived from the action.
    Gather      { action: ActionId, asking: Vec<ParamId>, initial: Vec<(ParamId, ParamValue)> },
    /// A person invoked a Destructive operation. Whether anyone is asked is each plan's decision.
    Consequence { action: ActionId, operation: OperationId, affects: SelectionSummary },
    /// 0008's question, verbatim.
    Job         { job: JobId, prompt: JobPromptId, question: JobPromptQuestion },
    /// One of the app's declared questions.
    Declared    { question: QuestionId, arguments: PhraseArguments },
}
#[derive(Debug)]
pub enum PromptAnswer { Gathered(Vec<(ParamId, ParamValue)>), Proceed, Job(JobPromptAnswer), Chose(ChoiceId), Dismissed }
```

1. There is **no author-written prompt for gathering parameters and none for confirming**.
   The first is derived from an operation's `params` and an action's `Ask` bindings; the
   second from `OperationConsequence`. Adding a parameter to an operation changes the
   gathering UI on four platforms, the D-Bus signature, the scripting command and the CLI
   in one edit.
2. Flow, the same on every platform: `ActionInvoked` → library code in the store looks up
   the declaration → if it `asks()`, raise `Gather`; when answered, or at once if it does
   not ask, and the operation is `Destructive` and the invocation is a person's, raise
   `Consequence` → then call the app's operation handler. Each plan says, per action, how
   `Gather` is put (which parameter is the platform's file dialog, where the rest go) and,
   per destructive action, either how `Consequence` is asked or
   `ProceedWithoutAsking { because }`, in which case the realiser answers `Proceed` and
   shows nothing. The store's behaviour is therefore identical on four platforms and is
   tested once.
3. `Dismissed` is always the least destructive outcome (0008's rule, extended): nothing is
   gathered, the destructive thing is not done, a declared question resolves to
   `if_dismissed`.
4. Prompts are data (0005): a realiser is never handed a view.
5. Added to 0003 D3: `Intent::OperationRequested { operation: OperationId, document: Option<DocumentId>, arguments: Vec<(ParamId, ParamValue)> }`,
   which is what an automation endpoint sends through `StoreInbox::request`. It raises
   neither `Gather` nor `Consequence`.

### D8. Phrases

```rust
pub struct PhraseDeclaration {
    pub key: PhraseKey,
    pub title_style: &'static str,       // "Extract To"
    pub sentence_style: &'static str,    // "Extract to"
    pub access_key: Option<char>,        // a hint (0005); the plan resolves clashes
    pub note: &'static str,              // for translators: what it is, where it appears
}
```

1. A phrase carries **no ellipsis, no mnemonic marker, no trailing punctuation**
   (well-formedness). Both casings are written out, in every locale; nothing computes one
   from the other. Arguments are named (`{archive}`) and are supplied as typed values that
   the realiser formats with its platform's formatters (0003 D5.5).
2. A plan label is: a phrase key *or* an entry of the platform's own catalogue (a
   `KStandardAction`, a role-table string), plus casing style, ellipsis, access key,
   shortcut and icon, all resolved (0001 D3.2). `render_label(&label, &catalogue) -> String`
   is one shared pure function.
3. v1 is English only and the catalogue is `AppDefinition::phrases`. See Deferred 3.

### D9. The hint list (`diogenes-ui-hints`)

`StandardActionRole`, `ActionGroupAbout`, `ActionProminence`, `OperationConsequence`,
`OperationReversal`, `QuestionChoiceRole`, `DetailSubject`, `CollectionShape`,
`ColumnStanding`, `SemanticIcon` (a closed enum of icon intents, each mapped per platform
by table), `ShortcutIntent` (`{ primary: bool, shift: bool, alternate: bool, key: ShortcutKey }`,
where `primary` is Command on macOS and Control elsewhere). These are what 0001 D4.4 calls
`Importance`, `SemanticGroup`, `ActionConsequence`, "…": rules read them, realisers cannot
name them.

### D10. How an author finds out, and stays in control

0001 D3–D5 is the answer and is not repeated here. This ruling adds:

1. `cargo xtask plan --explain <platform> <wire-id>` accepts an id of **any** family
   (action, operation, parameter, group, scene, part, question, setting).
2. An override names any declared thing, not only an action (amendment to 0001 D5.2 under
   "Consequences"). In particular a group is a declared thing: "this group is its own
   top-level menu, titled so" is an override on the group.
3. `--report` also counts, per platform, parts planned `NotRealisedHere` and plan items
   with no action behind them.
4. **Conformance properties** (0001 D3.6 delegated the list). 0001's five stand. Added,
   each checked for all four platforms in the sandbox and each a `--check` failure:
   - C6. Every offered action is relevant somewhere (a relevance list, an `activation`, a
     `way_out`, a `remedy`) on every platform where it is offered.
   - C7. Every action that `Performs` binds every `Required` parameter of its operation;
     every `Ask` binding has a gathering node in every plan.
   - C8. Every action that performs a `Destructive` operation has a consequence node in
     every plan.
   - C9. Every operation is `Scripted` and appears under a name in every plan's automation
     section, or is `NotScripted` with a reason. The scripted verb set is the same on all
     four platforms unless `offered_on` says otherwise.
   - C10. Every part of every offered scene has a plan node (D5.4).
   - C11. Every `AsJob` operation has its job surfaces in every plan, including the
     no-scene case (D6.3).
   - C12. Every declared question's choices can be laid out by the platform's button-role
     table, and no destructive choice is the default.
5. Well-formedness is 0001's `const _: () = ARCHIVER.assert_well_formed();` extended to:
   ids unique within a family; every reference resolves; D5.3; `RoleDefined` only for the
   roles D3 lists; exactly one `Identifying` column; D8.1; `if_dismissed` not destructive.
   A const panic cannot compose a message, so the same checks also exist as
   `AppDefinition::problems() -> impl Iterator<Item = DefinitionProblem>` with full
   diagnostics (what, where, what to do), run by `xtask plan --check`.

### D11. Out of scope for the first version

Any layout vocabulary (containers, regions, sizes, author-stated breakpoints). More than
one collection per scene. Scene shapes beyond `Browser` and `FactSheet`. Grid or gallery
presentations. Tabs or several documents per window. Inline editing beyond rename. Wizards
and task ordering. Radio-choice actions (an `ActionEffect::Chooses`). Undo in the core.
A rule language (rules are Rust tables, 0001 D3.1). Command customisation beyond what
`NSToolbar` and KXMLGUI provide unasked. Locales other than English. Narrow-window
adaptation beyond what each plan's native constructs give.

## Why

**The level.** Neither side defended an abstract widget tree or layout intent, and VISION
names the level itself: what survives "whether some action becomes a *button* at all" is
the action and the facts about it. The test both briefs converge on is the right one: the
definition asks the author for what only the author knows and leaves unsaid what only a
platform knows.

**Operation and action are two things because the platforms and the scripts treat them as
two things.** Ark has Extract, Extract All and "Quick Extract To…" over one extraction;
its dialog adds four per-invocation options. A script wants one verb with parameters. 0008
already separates what a caller supplies up front from what a job asks mid-flight. With
parameters on the operation, the *against* brief's scenario C (one more parameter) is one
edit; under the motion's text it is three declarations that nothing ties together. The
*for* brief reached typed parameters too; what it kept, and what loses, is a declared
`continuation` flag, because whether a destructive action "asks" is decided per platform
and so cannot be declared once.

**Prominence per context, because one value per action is contradicted by the reference
app.** Ark's toolbar is `extract, add, find | preview, open, delete`; its context menu is
`preview, open, open with | rename, delete, extract | cut, copy, paste | add`. Extract is
first in one and sixth in the other; Add is second in one and last in the other. Open is
the suggested button of GNOME's empty state and not otherwise prominent. An `importance`
field on the action cannot say any of this, so a planner would fill the gap with a
heuristic, which is the genre's failure. Making the contexts *positions in the definition*
(a scene's list, a collection's selection list, a placeholder's way out) instead of the
*against* brief's `OfferContext` enum removes dangling references and reads as what it is.

**Typed shapes, not a part list.** This is the one point on which the two briefs propose
incompatible types, and the *against* brief's own cost section decides it: in v1 "each [realiser]
need support only the compositions this app uses, and `resolve` must reject any other with
a diagnostic". An open list whose implementations are closed is a closed set that the types
do not show. My first sketch of the part-list form (below) needed a shape recogniser, a
check for parts that relate to nothing, and a diagnostic for compositions no rule knows;
the typed form needs none of them, and a planner's `match` over `SceneDeclaration` gives
the parity guard the prior art asks for (§6(b).12) at compile time. The owner's rule is to
use the spelling that says what is meant: a window that *is* a browser should say so, and
should also say what it is made of. A struct with part-typed slots says both.
What the *against* side is right about is kept: the archetype list in the motion was too
short on day one (its scenario D, Properties, is verified: Ark binds it to Alt+Return and
GNOME lists Alt+Return as a standard accelerator), so `FactSheet` is a shape now, and it is
built from the same `DetailPart` as the browser's info panel, which is the reuse the part
model promised.

**About, Settings and jobs are not scenes** because the platforms' own facilities for them
take facts, not structure (`AdwAboutDialog`, `KAboutData`, the standard About panel;
`AdwPreferencesDialog` "presents an application's preferences gathered into pages and
groups"), and because 0008 §6 already made job facilities views. This is PUC's Smart
Template idea used where it actually fits: a named convention supplied whole.

**No "confirm".** Verified in both directions: Apple reserves the destructive button style
for actions "people didn't deliberately choose"; GNOME prefers undo and confirms only when
undo is impossible; Ark confirms with "Deleting this file is not undoable". A definition
that says "ask" has chosen for all four. One that says `Destructive { Irreversible }` lets
each plan choose and show its reason.

**Groups stay** because three consumers need them: macOS must list every command in the
menu bar, 0005's classic chrome reuses that menu bar, and KXMLGUI's own format places
actions by named group (`<DefineGroup>` in Ark's rc). The *against* brief is right that
groups do not *determine* a menu bar (Ark puts Find in Archive and Cut/Copy/Paste in a menu
titled File that means "the entry"); that is what the group's `noun` and 0001's overrides
on a declared thing are for.

**Predictability** is settled by 0001. Both briefs proposed its mechanism independently,
which is some evidence it is the right one.

## What was checked

All on 2026-12-24.

- **Ark's structure** (read raw from `https://invent.kde.org/utilities/ark/-/raw/master/`:
  `app/arkui.rc`, `part/ark_part.rc`, `part/part.cpp`, `app/mainwindow.cpp`,
  `part/infopanel.cpp`, `kerfuffle/extractiondialog.ui`, `kerfuffle/propertiesdialog.ui`).
  Confirmed, as the *against* brief says: a top-level `&Archive` menu with the translator
  note "Noun, not a verb. Top level menu item, i.e. like File"; a second menu `ark_file`
  titled `&File` holding preview, open, open with, rename, delete, extract, cut, copy,
  paste; `edit_find` placed in the Archive menu's `archive_props` group; nothing in Edit;
  the standard New/Open/Quit actions registered as `ark_file_new`, `ark_file_open`,
  `ark_quit`; Properties on `Qt::ALT | Qt::Key_Return`; sixteen labelled rows in the
  properties dialog; four option check boxes in the extraction dialog. Confirmed, as the
  *for* brief says: actions placed by `group="…"` into `<DefineGroup>` points; the main
  toolbar order; `KMessageBox` with `KStandardGuiItem::del()` and `Dangerous` and the text
  "Deleting this file is not undoable"; "Quick Extract To…"; jobs registered with both
  KIO's tracker and a local one. Additionally: the info panel falls back to the archive
  when nothing is selected (`updateWithDefaults`), which is `SelectionElseDocument`.
- **KXMLGUI's skeleton** (`https://invent.kde.org/frameworks/kxmlgui/-/raw/master/src/ui_standards.rc`):
  `edit_cut`, `edit_copy`, `edit_paste`, `edit_find` are in Edit and `file_open`,
  `file_quit` in File, as the *against* brief says. Ark departs from the skeleton it ships on.
- **GNOME HIG, selection mode** (`https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/containers/selection-mode.rst`):
  "typically only worthwhile when intensive content management is common. In other cases,
  being able to act on content items individually (such as through a context menu) will
  often be enough", and "at least three" actions. The three-action threshold is
  *necessary*, not sufficient. See "facts corrected" below.
- **GNOME HIG**, same repository: utility panes ("If it is subordinate to the main view,
  place it on the right"; "assign the F9 key"), `reference/keyboard.rst` (Properties,
  Alt+Return), `patterns/feedback/placeholders.rst` (the suggested button style "can be
  appropriate"). As cited by the briefs and `gnome.md`.
- **Apple HIG**, read from the JSON endpoints
  (`https://developer.apple.com/tutorials/data/design/human-interface-guidelines/{the-menu-bar,alerts,toolbars}.json`):
  "if your app lets people search for files or other types of objects, Find menu items
  might be more appropriate in the File menu"; custom menus "between the View menu and the
  Window menu"; "reflect your app's hierarchy in app-specific menus"; the destructive style
  is for an action "people didn't deliberately choose" (the Empty Trash example); "Make
  every toolbar item available as a command in the menu bar". Both briefs quote accurately.
- **libadwaita** (`https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.PreferencesDialog.html`):
  the "pages and groups … searchable" sentence, as the *for* brief says.
- **PUC specification** (`https://www.cs.cmu.edu/~pebbles/v5/puc/specification.html`):
  `is-a` is an optional attribute on groups and appliance objects, "The Smart Template that
  represents this group and its children". The *against* brief's reading is accurate. What
  it annotates is a tree of functional groups, not a composition of window parts, so it
  supports "name the convention inside a declared structure" and is neutral on this
  record's actual dispute.
- **The SwiftUI menu-bar quotation** (`https://mjtsai.com/blog/2026/05/08/building-shopie-for-mac-with-swiftui/`):
  present as quoted.
- **Both advocates' experiments, rebuilt from source and re-run** (rustc 1.97.0). `m02/plan.rs`
  (205 lines) prints the four placement tables with rule names and no findings, and its KDE
  toolbar list matches Ark's plus Open, as its author says; the order is declaration order,
  as its author also says. `m02against/exp/sketch.rs` (226 lines) prints the default and
  patched KDE plans, both decisions for Find, and the derived `asks()` list, as claimed.
  Both are toys by their authors' own account.
- **Experiment A**, `/tmp/claude-0/s/696068242576/scratchpad/litigation/m02judge/exp/ruling.rs`
  (may not survive): the part-list form with relations folded into parts, relevance per
  context, a toy `plan_kde` with patches. It compiled and reproduced Ark's Archive/File
  split with three patches, rejected a stale patch, and derived `asks()`. It also showed
  the cost of the open list: I could write a scene of `[Filter, Notice]` whose filter
  narrows a part that does not exist, and catching that took a recogniser and a diagnostic.
- **Experiment B**, same directory, `ruling2.rs`: the declaration types of D2–D5 as one
  `static AppDefinition` under 0001's rules (`&'static` slices, `Copy`, `Observable<bool>`
  handles, no heap), with a `const` well-formedness check that walks into scenes, and a
  planner-side exhaustive `match` over `SceneDeclaration`. It compiles and runs; `asks()`
  evaluates in a `const` assertion; a misspelt action id in a selection list fails the
  build with `error[E0080]: evaluation panicked: a relevance entry names an undeclared
  action`. That message cannot name the id, hence D10.5.
- **Not verified by anyone**: any of this driven against a toolkit; anything on macOS or
  Windows; whether current Nautilus uses selection mode; Explorer's "Show extracted files
  when complete" check box (the *against* brief marks it secondary, correctly); whether
  three prominence levels plus order are enough for real toolbars; `databake` over these
  types.

**Facts corrected.**

- The *for* brief states that GNOME's selection mode "pays at three or more selection
  actions" and its toy rule `gnome.selection-mode.when>=3-actions` fires on the count
  alone. The HIG makes three a floor and makes the mode depend on whether "intensive
  content management is common", which is a judgement about the app. The *against* brief
  reads it correctly. The GNOME rule must default to the context-menu idiom and be moved
  by an override, not by a count.
- The *against* brief says "the app already has a window that is none of the four". Ark
  has it and GNOME reserves a shortcut for it; this app does not exist yet. The point
  stands as a requirement, not as an observation.
- The *against* brief says the proposition's archetype has no placeholder. True of the
  motion's text; the *for* brief (which its author had not read) adds `empty_states`.
- Both briefs give planners an input that 0001 has since removed (`ContextOfUse`; a
  `rules`-and-`patches` signature differing from `resolve_<p>`). 0001's signature governs.

## What the losing side got right

Of the ***against* brief**, on scenes (the first thing to revisit if this goes badly):

- **The ceiling is in the library.** An app cannot say a window the library has no shape
  for, and the motion's four archetypes were already one short. A second app will find the
  next gap. Under this ruling each gap costs a library change; under the part list it
  would cost a recogniser rule per platform and no vocabulary change.
- **VISION says "their relationships".** The part list with `Navigates`, `Describes`,
  `Narrows` states relationships as first-class values. Here they are implied by slot
  position, which is only true while a scene has one collection.
- **Archetypes as preset functions** would make the short path a convenience and not the
  only path. If two shapes turn out to be the same parts in different numbers, this is the
  design to move to.
- **Generation succeeded where templates annotated a declared structure** (PUC), not where
  a template replaced it.

Of the ***for* brief**, where it was not adopted:

- **One importance per action is less to write and less to keep consistent.** Relevance
  lists can drift into "placement by another name": if authors start ordering them to get
  a particular toolbar, the lists have become four toolbars' worth of opinion in one place.
- **A declared three-valued `continuation`** is visible in the definition; the derived
  form must be looked up in a plan.
- **`Undoable { by }` shows what the vocabulary is for** better than anything else in
  either brief: change one field and four platforms drop their confirmation for an undo.
  It is deferred, not rejected.
- **Context of use** (width class, input modality, user settings as planner inputs) is
  real; 0001 answers it with conditions, and 0001 records what that costs.
- **`BespokeRegion` on every archetype** as an always-present trapdoor. Here only
  `Browser` has `hand_written`; a `FactSheet` that needs one is a vocabulary change.

Of the **alternatives nobody championed**: a thicker model (regions, emphasis,
breakpoints) would let an author predict a window without reading a plan. 0001's
checked-in plans are the substitute; if reading plans proves too indirect, this is the
direction that was not tried.

## Consequences for other areas

- **Decision 0001. Two amendments asked.** (a) D5.2 shows `<P>Override { action: ActionId, … }`.
  Overrides must be able to name any declared thing: replace the field with
  `subject: DeclaredRef` (`Action | Operation | Param | Group | Scene | Part | Question | Setting`).
  Its own text already says "a declared thing". (b) D2.2 puts the exhaustive *handling*
  match on the app's action enum. It moves to the app's **operation** enum: store library
  code turns `ActionInvoked` into gather, consequence and an operation call (D7.2), and
  `update` matches `ArchiverOperation::from_id(..)` exhaustively. The property is kept
  (declared-but-unhandled is E0004); actions keep the exhaustive *declaring* match.
  Otherwise: the hint list is D9; the conformance list is D10.4; Deferred 3 of 0001 is
  answered by D8 as far as v1 goes.
- **Decision 0003.** Add `Intent::LocationRequested` (D5.6) and
  `Intent::OperationRequested` (D7.5). `PromptQuestion`/`PromptAnswer` are D7's. The
  action-to-operation plumbing of D7.2 is store library code and falls under the
  `UPDATE_BUDGET`; resolving `CurrentSelection` to data stays off the UI thread (0003 D1.3).
  `CellValue`'s variants are named by `CellValueType`. Fact values are small state.
- **Decision 0005.** What it asked of this motion is met: groups yield a whole menu bar
  (D4.3); actions carry a shortcut intent and an access-key hint (D3, D8); prompts are
  data (D7.4); columns declare value type and alignment and the identifying one carries
  the icon (D1); no platform is required to show a tree (D5.3). `WindowsPlan` must
  additionally be able to say: a gathering node per asking action, a consequence node per
  destructive action, a node per scene part, and job surfaces including the no-scene case.
- **Decision 0006.** "The document scene declares content types and a commit policy" is
  met through `BrowserSceneDeclaration::document` → `DocumentKindDeclaration`. Each verb's
  stable string id is its `OperationId`; Apple event codes are in `OperationScripting` and
  `AutomationDeclaration`; `in_shortcuts` marks App Intents. Rename and Move To are plan
  items with no action behind them (D3.4).
- **Decision 0008.** No change. `JobPromptQuestion` is embedded, not re-declared. An
  operation's non-`Ask` parameters and `JobConflictPolicy` are what a caller supplies up
  front. Job facilities remain views; the plan names them.
- **Motion 04 (KDE) and the GNOME realiser.** Each plan vocabulary must be able to say
  everything D10.4 checks. KDE: a group as its own titled top-level menu, so that Ark's
  Archive/File shape is an override on two groups and three actions and not an authored
  menu bar. GNOME: the selection idiom is a rule that defaults to extended selection plus
  a context menu, with selection mode available by override; the placeholder's `way_out`
  is the one place a suggested-action button is planned.
- **Backends and the UI.** Per-archive capability (can this archive be modified, does it
  carry a comment) reaches the UI as declared `Observable<bool>`s that actions are
  `enabled` by and notices are `shown_when`. Content types per document kind come from
  0007's declared format table.
- **Decision 0007 (backends).** Its asks are met in kind: "backend", "backend rule" and
  "name encoding" are `SettingDeclaration`s and automation properties, and a per-job
  backend override is a `ParamDeclaration` of type `Text(Identifier)` on the scriptable
  operations, validated against the probe report at run time. Its "backends" settings
  page is **not** expressible yet: see Deferred 8.
- **Motion 09 (build and layout).** No new crates. `diogenes-ui-hints` holds D9.
  `PromptQuestion`, `PromptAnswer` and `ParamValue` live with the store.
- **Research.** This record was not permitted to write elsewhere. For `docs/research/kde.md`
  §1.3: Ark's menu bar is Archive / File(=entry) / Settings / Help, with Find in Archive
  and nothing in Edit, and its info panel falls back to the archive. For
  `docs/research/gnome.md` §1.2: the selection-mode note should carry the "intensive
  content management" condition beside the threshold.

## Deferred / open

Each with what settles it and what to do until then.

1. **Are two shapes sharing parts enough, or is a part list needed?** Settled in the
   sandbox: build `FactSheet` on GNOME and KDE *after* `Browser`, and measure how much of
   each realiser's fact-sheet code is shared between the info panel and the properties
   window. If it is not the same function on both platforms, parts are not the unit of
   reuse this ruling says they are. Until then: as ruled.
2. **Are three prominence levels plus order enough?** Settled by `xtask plan --report`
   after the GNOME and KDE frontends exist: count overrides whose subject is an action on a
   prominence-ranked surface. Until then: three levels; no numeric priority.
3. **Translation.** Where non-English phrases are stored (gettext, Fluent, or each
   platform's own tables) and how a role table's platform wording is translated where the
   toolkit has no catalogue (GNOME, macOS, Windows). Settled by a decision taken with the
   first second-locale milestone. Until then: English, `AppDefinition::phrases`, and D8's
   shape, which every candidate backend can fill.
4. **Access keys.** The hint is on the phrase. Whether KDE's plan resolves them or leaves
   them to `KAcceleratorManager`, and how clashes are resolved on Windows and GNOME, is for
   the frontend motions. Until then: a plan resolves clashes deterministically (the hint,
   else the first unused letter) and the result is visible in `plans/`.
5. **Undo.** `OperationReversal::UndoneBy(OperationId)` and what each platform does with
   it arrive with 0006's Deferred 1 (staged commit). Until then: every destructive
   operation is `Irreversible` or `RecoverableFromTrash`.
6. **Gathering more than a file dialog can hold** (create archive: path, format, level,
   password, split size). The vocabulary states the parameters; the plan nouns for a
   gathering form are each frontend's. Settled by the first frontend to build "New
   Archive". Until then: one file-dialog parameter plus the platform's option area.
7. **Does a Windows archive window have a menu bar?** A Windows rule citing a judgement
   (`windows.md` §1.2, low confidence). The vocabulary supports both. Settled by the owner
   or by a Windows run; 0005 D5.1 holds meanwhile.

8. **A setting whose value is an ordered subset of a set discovered at run time** (0007's
   backend order, with enable and clear-quarantine). `SettingType` has no such member, and
   inventing one before the page is designed would be a guess. Settled by the decision
   that builds that page: either a `SettingType` variant every platform can show, or a
   hand-written settings region. Until then: backend order and enablement are stored
   settings of type `Text`, reachable through automation and the CLI, and no page shows
   them.

## Revisit if

- A third scene is wanted that is the existing parts in a new combination, or two shapes
  are found to differ only in which optional slots are filled: move to the *against*
  brief's part list with preset functions, keeping the part types.
- A scene needs two collections. Slot position then stops implying relations; relations
  must become values.
- Relevance lists are being ordered to obtain one platform's toolbar and then overridden
  on the others (Deferred 2's count is more than a quarter of the actions on any
  platform): prominence is the wrong hint, or needs a per-context ordinal.
- A planner needs to branch on an `ActionId`, a phrase or a count of actions to place
  something: a hint is missing from D9; add it instead.
- Any platform's plan marks more than two parts of the `Browser` `NotRealisedHere`: the
  shape is one platform's window described in general words.
- An action needs an effect that is none of `Performs`, `Presents`, `Toggles`,
  `RoleDefined` twice: the effect enum is too small (radio choices are the likely first).
- A `HandWrittenPart` appears on all four platforms for the same purpose: it is a part the
  vocabulary should have had.
- An author asks "what will this do?" and the honest answer is "regenerate and read four
  files" more often than the plan diff answers it unasked: reconsider the thicker model
  for the surfaces concerned.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. Each item says what changed and names the ruling
and section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **Names.** `diogenes-ui-model` and `diogenes-ui-hints` are final, and no crate is added
   for the vocabulary. `PromptQuestion`, `PromptAnswer` and `ParamValue` live in
   `diogenes-store` (0009 D4; this record's "Consequences", Motion 09).
2. **Conformance.** 0005 D5.5 adds three Windows-only properties beside C1–C12.
3. **Settings on KDE.** No `.kcfg` and no `.ui` exist (0004 D2.2), so everything a
   `KConfigSkeleton` item needs (group, key, type, default) must be derivable from the
   settings declarations, and every dialog is built from plan data (0004 "Consequences",
   0002; 0004 D5.6). No vocabulary change follows: group and key are `KdePlan` content
   derived from the declared ids.
4. **The intents 0006 left to this motion to name.** 0006 D1.3 said this motion "names
   them finally". This record named none, so `Intent::OpenRequested`,
   `Intent::CloseRequested`, `Intent::QuitRequested` and `Message::DocumentFile` stand as
   0006 wrote them, and `DocumentLocation` gained no variant here.
5. **Deferred 7 (a Windows menu bar)** is unchanged: 0005 D5.1 holds.

### Requests this record made, and where they are recorded

- The two amendments asked of 0001 (overrides name any declared thing; the exhaustive
  handling match is on operations): 0001 "Amendments" items 9 and 4.
- The additions asked of 0003 (`Intent::LocationRequested`, `Intent::OperationRequested`,
  the prompt types, the action-to-operation plumbing): 0003 "Amendments".
- What `WindowsPlan` must additionally say: 0005 "Amendments".
- The deferral of 0007's "backends" page (Deferred 8): 0007 "Amendments".

### Provisional, pending a ruling

- **G2.** `SettingId` (D2 `ParamDefault::FromSetting`, D6 `SettingDeclaration::id`) and
  `ObservableId` (D5 `HandWrittenPart::reads`) are used but are not in D1's list of
  identifier families. They are treated as wire-id families: the erased ids under
  `Setting<T>` and `Observable<T>` (0001 D2.3).
- **G3.** Types this record names without giving a shape (`ObservableDeclaration`,
  `ParamConstant`, `ContentTypeDeclaration`, `AppIdentityDeclaration`,
  `AutomationDeclaration`, `NounPhrase`, `TextRule`, `ShortcutKey`, `PhraseArguments`,
  `CellValueType`, `ColumnSort`, `DragOutDeclaration`, `DropInDeclaration`) get the
  smallest shape their one-line description allows when the seam types land, each marked
  as not fixed by a ruling.
- **C6.** D7.2's "the app's operation handler" has no ruled signature.
- **C7.** D7.5's `Intent::OperationRequested` and 0006 D1.3's `Intent::OpenRequested`
  can both carry "open this, asked by automation".

### Owed to research

`docs/research/kde.md` §1.3 (Ark's Archive / File(=entry) menu bar; the info panel's
fallback) and `docs/research/gnome.md` §1.2 (the "intensive content management" condition)
have not yet been updated as this record asked.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

6. **D7.5, `Intent::OperationRequested`** gains `origin: RequestOrigin`. "Raises neither
   `Gather` nor `Consequence`" stands for every origin, so a file manager's verb may be an
   operation only if it is `Benign` and supplies every `Required` parameter; otherwise it is
   an action (0012 C7, C7.5). This settles **C7**.
7. **D7.2, "the app's operation handler"** is `StoreApplication::perform`; 0011 D4 places
   each crossing in D7.2's flow. This settles **C6**.
8. **D2.1, "`update` computes the value"** is `update` calling
   `StoreApplication::compute_param` (0011 D2, "Consequences", 0002).
9. **D7, `Gather::initial`** is each asked parameter's default, `Computed` included
   (0011 D4.1b).
10. **D7, `PromptQuestion::Job` "0008's question, verbatim"** stands; `JobPromptQuestion` is
    now a type of `diogenes-job-model`, made of presentation values (0012 C5.2–C5.3).
11. **D3, `ActionEffect::Toggles`, and `ObservableDeclaration` (G3).** An observable a
    `Toggles` names is stored by the library; every other declared one is derived by the
    app. The declaration must let the library tell them apart (0011 D5.3).
12. **D2.3, "a script is never asked anything".** Whether a person is there follows from the
    request's origin alone, not from its having arrived as `OperationRequested`
    (0012 C7.3).

### 2026-12-25: by 0015

Appended after 0015 (gaps in the vocabulary) was decided. Numbering continues the list under
"By later rulings".

13. **D10.5, "a const panic cannot compose a message".** It cannot format one, but it can
    print a string a `const fn` assembled, and does: the compile error names the id.
    `problems()` stays because a compile error reports only the first (0015 D1). The remark
    "That message cannot name the id" under "What was checked" is of that experiment only.
14. **D8, phrases.** A phrase is what something is *called*. What the user is *told*, in
    whole sentences, is a `MessageDeclaration` in `AppDefinition::messages`, under a
    `MessageKey`. `QuestionDeclaration::body`, `PlaceholderPart::explanation`,
    `SettingDeclaration::explanation` and `NoticePart::message` (D5–D7) name one (0015 D2).
15. **D8.1, "no trailing punctuation"** stands for phrases, but for a question's heading,
    which ends in its question mark, in both casings, where it is worded as a question
    (0015 D2.4).
16. **D2.4, what automation properties are drawn from:** declared observables, columns,
    facts *and settings*. One that reads a setting is on the application's class and can be
    set by a script; no other can (0015 D3).
17. **D6.2, `SettingsDeclaration`** gains `without_page`, for Deferred 8's "no page shows
    them" (0015 D3.4).
18. **D1, `CellValueType` (G3)** is `Text`, `ByteCount`, `Timestamp`, `Kind`, `Count`,
    `Ratio`, `Flag`, and is also the type of an `ObservableDeclaration` (0015 D4).
19. **D10.5, well-formedness** also covers `offered_on`: an action may not be offered where
    its operation is not, and so for every reference in a field (0015 D5). The checks the
    implementation adds beyond the rulings are listed in 0015 "Consequences".
20. **Deferred 6, gathering for "New Archive"**, waits also on 0015 Deferred 2: a parameter
    can be neither absent nor dependent on another.

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

21. **D5, `drag_out`: what the operation must do.** The operation a drag performs must place
    entries relative to the folder shown, so that dragging `a/b/c.txt` out of `a/b` yields
    `c.txt`. This holds on every platform that offers a drag (0010 "Consequences").
22. **D5, `drag_out` on GNOME** is realised twice, as a drag and as a "Copy" in the
    collection's context menu, both performing the declared operation. The "Copy" is a
    catalog node of the plan; the app still declares no `Copy` action, and a ruling on the
    clipboard (0015 Deferred 5) replaces it (0010 D5, D5.9).

### 2026-12-25: by 0017

Appended after 0017 (gaps in the store's contract) was decided. Numbering continues.

23. **D7.2, "the operation is `Destructive`"** is read by the store from
    `OperationDeclaration::is_destructive` (0017 item 3).
24. **D3, `Presents` and `RoleDefined`.** The store checks the action and passes it to the
    platform as `StorePlatformRequest::CarryOut`; the plan's node says what is done
    (0017 item 4).
25. **D5.6, `Intent::LocationRequested`** also carries `document: DocumentId` (0017 item 1).
26. **D1, "fact values are 0003 small state".** Who gives them, and of which document, waits
    for a motion; until then no detail part is declared (0017 items 2, 4).

### 2026-12-25: by 0020

Appended after 0020 (gaps found by the first realiser) was decided. Nothing above was changed.

27. **D5, `BrowserSceneDeclaration`** gains `unreadable: Option<UnreadablePart>`: what stands in for a
    document's contents that could not be read. Its condition is the store's and its explanation the
    failure's (0020 item 1).

### 2026-12-25: by 0021

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

28. **D11, tabs and several documents in a window.** No longer out of scope. No layout vocabulary
    follows: a document kind says whether its documents may share a window (`window_sharing`), and
    each plan says how it houses them (0021 items 1, 2).
29. **D10.4** gains C13: the window plan of every browser scene has a housing node, and a fact
    sheet's has none (0021 item 2).
30. **D2, `ExistingFiles { many: true }`**, in an operation that an action of the role Open performs,
    means one document each (0021 item 1.3).

### 2026-12-25: by 0025 and 0024

Appended after both were decided and built. Nothing above was changed.

31. **D3, `ActionAvailability`** gains `InADocument`: wherever there is a document to do it to. `When` is read for that document.
32. **D5, `PlaceholderPart::shown_when`** is a `PlaceholderCondition`: `NoDocument`, or `While` an observable holds (0025 item 1).
33. **D5** gains `UnreadablePart::way_past` and the slot `BrowserSceneDeclaration::in_doubt` (0024 item 3).
34. **D10.4** gains C14: what waits for a document is in no place that has none. **C2 and C6** ask for no menu for an action that
    is named only as a way past a refusal; it has its button.
35. **D10.5** gains `ObservableOfAnotherScope`, `WayOutNeedsADocument`, and `OfferedWithoutItsDocument` (0025 amendment 1).
    `FactOutsideDocument` comes with M3.C.

### 2026-12-26: by 0027

Appended after 0027 (jobs that outlive their windows) was decided. Nothing above was changed.

36. **D2, `OperationRuns::AsJob`** gains `serves: OperationJobServes`, without a default: whether the job is wanted by whoever looks at the
    document, or by the person wherever they look (0027 item 1). Built by M2.G.
37. **D10.4** gains C15: a job that serves the person has a visible place without a window, and an action that ends the process has
    its question (0027 items 3, 5). Built with M2.I–K.

### 2026-12-26: by 0028

Appended after 0028 (answers to a job's question) was decided. Nothing above was changed.

38. **D7.3** now reads: "`Dismissed` is always the least destructive outcome: nothing is gathered, the destructive thing is not done, a declared question resolves to `if_dismissed`.
    **A person who leaves a running job's question has not dismissed it**: that is `Intent::JobQuestionSetAside`, or the button called "Cancel" if the dialog has one (0028)."

### 2026-12-26: by 0030

39. **D10.4** gains C16: what is said of a refusal tells and does not ask, says what was not done and why, and is headed as a job that failed (0030 section 4 and amendment 6).

### 2026-12-26: by 0042

40. **D2, `ParamDefault`.** `Computed` has a required field, `described`: a sentence that says what whoever leaves the parameter out will get. New: `Absent { means }`, for a parameter whose absence is a complete answer.
41. **D2, `ParamConstant`** (amendment G3's) gains `Everything`, for `Entries`. It is the one exception to "files, folders, items and secrets cannot".
42. **D2, `OperationDeclaration`** gains `verb`, for the accepting button of a dialog that gathers for an action with a name of its own.
43. **D10.5** gains `VerbMissing`, `EverythingByDefaultDestroys`, `AbsentDoesNotFit`, `AskedMayBeAbsent` and `DescriptionHasArguments`. Built by M3.T.

### 2026-12-26: by M3.C, the archiver's whole window

What the archiver's definition made of D5 to D7. Each fills a gap; none changes what was ruled.

44. **D5.3.** The collection is `Hierarchical` and has its `LocationPart`, on every platform. Whether entries *are* in folders is also asked of whoever puts the app together (`EntryPresentation::arrangement`), and on GNOME the archiver says no until its realiser leads out of a folder.
45. **D5, parts that a realiser lacks.** `offered_on` holds them back there, one constant for each reason in `content.rs`, as `UnreadablePart` was before: a planned command would be on the screen and do nothing. The plans of GNOME and KDE so lack the filter, the facts, the settings and the notice, and
    `xtask/tests/nothing_held_back.rs` resolves all four with nothing held back.
46. **D5.1, "the same declaration".** The part beside the list and the one in Properties are of one type and show two sheets. The first is about one thing in an archive as often as about the archive, and is short; the second has everything there is to say of an archive. Facts that both have are one `FactId`.
    Deferred 1, whether each realiser has one function for both, is not touched by that.
47. **D5, `NoticePart`.** That an archive is read-only, the example there, is not declared: this app can change no archive before M5.A, so it would stand over every one and tell nothing. The first notice is that some files cannot be extracted, being encrypted or packed by a method that is not known.
48. **D6.2.** Preferences presents the settings. It is held back likewise.
49. **D10.5** has `FactOutsideDocument` (0025 item 1).

### 2026-12-27: by 0048, as built by M3.P

50. **D9** has `StandardSettingRole`, with one member, and **D6** `SettingDeclaration::role`. **D10.5** has `SettingRoleTaken` (a role is on one setting at most, wherever each is offered) and `SettingRoleDoesNotFit` (`FoldersBeforeFiles` is on a `Flag`). `group-folders-first` has no role until the owner has answered 0048 section 6.

### 2026-12-27: by 0044, as built by M4.J

51. **D2, `OperationTarget`** gains `DocumentOrFiles`: a document of that kind, open or not. **D10.5** gains `AnswersForEachOfFiles` and `DestroysInFiles`.

### 2026-12-27: by 0048, as built by M3.D

52. **D10.4** gains C17: the plan says of every setting that is offered on its platform, and of no other, what it is until somebody sets it, once, and a person could set it to that.

### 2026-12-27: by M3.K, two entries under "Deferred" measured

Both fill a gap: each entry says what settles it, and this is what was found (`docs/research/vocabulary-measured.md`, at commit `f61108c`). Nothing that was ruled changes.

53. **Deferred 1 is settled: parts are the unit of reuse.** On GNOME and on KDE one function makes the rows of a fact sheet and one fills them, for the pane and for Properties (`GnomeFactRows`, `KdeFactRows`). They and what goes with them are 13 % and 25 % of the lines about facts; the rest is about the two places. macOS and Windows have not been asked.
54. **Deferred 2 is settled for this app: three levels and order stay.** Of 11 actions on each platform, one has overrides: two, on KDE (18 %, where more than a quarter would reopen it), and both change words. None on any platform places, orders or withholds an action. The line under "Revisit if" stands, to be counted again when M5.D adds its actions and when macOS and Windows have been looked at.

### 2026-12-27: by 0051, as built by M3.W

55. **D2, `OperationRuns::AsJob`** gains `doubts`, required: whether its job may ask if it is to go on, and what the button for that is called. `activity` stands alone or before a name in quotation marks, and never inside a sentence. **D10.5** resolves `go_on` as it does `activity`.
56. **D8.1, two casings and no third.** The one place that wanted a small first letter, the question before quitting on macOS and Windows, has it no longer (0027, amendment 45).

### 2026-12-27: by 0054, as built by M8.Both-a

57. **D10.4** gains C20: whatever can be true of a job that has not ended has one step in the plan's order, is told with words or not told for a reason, and what is passed over stands last; and where a plan has nothing for a list without rows it says why.

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

58. **D10.4** gains C21: every text of the platform's own takes the arguments of its slot, all that it needs and no other (0065 section 3). What C12, C16 and the platforms' own checks said only of a missing argument goes there.

### 2026-12-31: by 0067 (built on KDE by M3.AI; not on the others: roadmap M3.AM)

59. **D10.4** gains C22: no column asks for the widest text of a value that has none (0067 section 1). Which values have one is said by `has_a_widest_text` in `diogenes-plan`, and not by the vocabulary, which knows nothing of widths.
