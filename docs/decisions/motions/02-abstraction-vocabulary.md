# Motion 02 — What is the vocabulary of the abstraction?

## Question
What are the primitives of the central definition? How much structure does it
state, and how much does it leave to each platform's idiom rules? See
`docs/research/abstract-ui-prior-art.md`.

## Proposition
The vocabulary is **intent-level, with scene archetypes rather than free
composition**:

- **Actions**: a registry of commands, each with an identity, a *standard
  role* where one exists (Open, Close, Quit, Preferences, Select All, Find,
  Delete, Undo… — the platform supplies label, icon, shortcut and placement
  for these), otherwise a label, semantic icon, shortcut *intent*, scope
  (application / document / selection), kind (command / toggle / choice),
  importance (primary / secondary / tertiary), flags (destructive, opens a
  further prompt), and an enablement predicate over declared state.
- **Semantic groups**, not menus: actions are grouped by *what they are about*
  (document lifecycle, selection operations, presentation, navigation, help).
  A platform with a menu bar derives its menus from the groups; a platform
  with a header bar picks by importance and overflows the rest.
- **Scenes** chosen from a small set of archetypes — document browser (a
  hierarchical or flat **collection** with declared columns, sort keys,
  activation and drag semantics, plus optional navigation and inspector
  slots), settings, about, progress — instead of a tree of abstract
  containers.
- **Prompts** as questions, not dialogs: "choose a destination", "confirm
  this destructive thing (or offer undo)", "resolve this conflict", "enter a
  password". The platform decides sheet vs dialog vs toast-with-undo vs
  inline banner.
- **Jobs**: long-running work with progress, cancellation and outcome; the
  platform decides where it shows (in-window, Dock, taskbar, Plasma
  notifications, system notification on completion).
- **Settings schema**: keys, types, defaults, grouping; yields both storage
  (NSUserDefaults, GSettings, KConfig, Windows app data) and settings UI.
- **Automation model**: an object model (application → documents → entries)
  and verbs; yields the scripting dictionary, D-Bus interface, COM object
  model, Shortcuts actions and the CLI.
- **Per-platform overrides** are additive annotations on these, never a
  parallel definition.

## Alternatives the opposition may champion
- **Abstract widget tree** (CAMELEON-style Abstract UI of containers and
  abstract interaction objects: trigger, choice-of-one, choice-of-many, text
  entry, collection, group) with layout hints; more general, less app-shaped.
- **Thinner model**: only actions + data sources + prompts are central;
  window structure is written per platform by hand, because archetypes will
  be wrong the first time a second app (or a second window type) appears.
- **Thicker model**: add explicit layout intent (regions, emphasis, adaptive
  breakpoints) so that less is left to platform rules that the app author
  cannot see or predict.

## The judge must decide
The primitive set; whether scenes are archetypes or compositions; how an app
author finds out and controls what a platform will do with their definition
(predictability is the classic failure of this genre); and what is explicitly
out of scope for the first version.
