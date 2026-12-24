# Motion 01 — What form does the central UI definition take, and when is it adapted?

## Question
VISION.md requires that "the abstract UI as a whole is defined centrally and
adapted to each platform (adaptation at build-time and/or adaptation at
runtime are both acceptable)". In what *form* is it defined, and where does
adaptation happen?

## Proposition
The central definition is **plain Rust data, built by ordinary Rust code** in
a crate with no platform dependencies (so it can be linked into build scripts,
tools, tests and all four frontends alike). Identifiers (actions, settings,
columns, scripting verbs) are Rust types, so the link between "what is
declared" and "what handles it" is checked by the compiler.

Adaptation is **two-stage from that single source**:
1. *Run time*: a per-platform **realiser** crate interprets the definition
   against the live toolkit, applying that platform's idiom rules (is this
   action a toolbar item, a menu item, a header-bar button, a context-menu
   entry, several of those?).
2. *Build time*: a generator links the same definition and emits only the
   static artifacts that platforms demand ahead of launch — e.g. AppleScript
   `.sdef`, `Info.plist` document types, `.desktop` + AppStream metainfo,
   D-Bus introspection XML and `.service` files, GSettings schema, KXMLGUI
   `.rc`, Windows manifest / type library / package manifest, and any
   unavoidable platform-language glue (App Intents Swift).

## Alternatives the opposition may champion
- **External declarative language** (KDL/RON/TOML/custom) compiled at build
  time into per-platform native artifacts and code (GTK `.ui`/Blueprint,
  KXMLGUI `.rc` + C++/QML, XAML, AppKit construction code). Toolkits get the
  static files their own tooling expects; the definition is language-neutral
  and diffable.
- **Rust proc-macro / build-time codegen only**: no runtime interpretation;
  each platform's UI code is generated and compiled, so idiom decisions are
  visible as code and there is no interpreter to debug.
- **Shared view-models, hand-written native views**: admit that idiom is
  design work, share state/logic (MVVM or Crux-style core + shells), and write
  each platform's view layer by hand in Rust against its toolkit.

## The judge must decide
The form, the adaptation time(s), and how per-platform *overrides* are
expressed without the central definition degenerating into four definitions.
